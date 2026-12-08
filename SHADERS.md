# Custom Shaders (DirectX)

User HLSL fragment shaders compiled at runtime through the vendored
GPUI DirectX renderer and composited like the built-in fx passes.
DirectX (Windows) only in this series: Blade/Metal report
`custom_shaders_supported() == false` and PlainUI falls back to the
built-in fx pipeline (or plain painting) — platform limits are
reported, never faked.

## Quick start

```rust
use plainui::prelude::*;

const INVERT: &str = r#"
float4 custom_fragment(
    float4 position : SV_Position,
    float2 src : TEXCOORD0,
    uint quad_id : TEXCOORD1) : SV_Target
{
    CustomQuad q = custom_quads[quad_id];
    float2 uv = src / global_viewport_size;
    float4 base = t_sprite.Sample(s_sprite, uv);
    float amt = q.uniforms[0].x;
    return float4(lerp(base.rgb, 1.0 - base.rgb, amt) * base.a, base.a);
}
"#;

let fx = EffectConfig::new().custom_shader(
    ShaderConfig::new(INVERT).uniform(0, [0.85, 0.0, 0.0, 0.0]),
);
panel.effect("panel-shader", fx);
```

## Binding contract

PlainUI prepends `CUSTOM_QUAD_PRELUDE` (also exported) declaring:

- `cbuffer GlobalParams : register(b0)` — `global_viewport_size`,
  gamma ratios.
- `Texture2D<float4> t_sprite : register(t0)` — the captured
  content (backdrop region for `paint_custom_quad`, captured
  subtree for capture composites), full-window sized.
- `SamplerState s_sprite : register(s0)`.
- `Texture2D<float4> t_user : register(t2)` +
  `SamplerState s_user : register(s1)` — optional user texture
  (see Lifecycle & safety). Per-quad `texture_hash_lo/hi` +
  `sampler_packed` fields identify the binding.
- `StructuredBuffer<CustomQuad> custom_quads : register(t1)` —
  per-quad bounds/transform/opacity plus `float4 uniforms[8]`
  (read via `custom_quads[quad_id].uniforms[i]`, `i < uniform_count`).

Entry point: `custom_fragment(SV_Position, src : TEXCOORD0,
quad_id : TEXCOORD1) : SV_Target`, target `ps_5_0`. `src` is pixel
coordinates in the capture texture (divide by
`global_viewport_size` for UVs). Output is **premultiplied** alpha
(the pipeline blend state is premultiplied, matching fx).

## Validation & diagnostics

- `ShaderConfig::validate()` — static checks: non-empty source,
  `custom_fragment` entry point present, uniform slots contiguous
  from 0 (a gap would silently truncate at resolve).
- `ShaderConfig::try_uniform(i, v)` — checked slot assignment
  (`ShaderError::UniformOutOfRange` instead of a dropped value;
  the const `uniform(..)` keeps its lenient contract).
- `ShaderConfig::validate_with(window)` — static checks plus a
  real HLSL compile check (`Window::validate_custom_shader`,
  DirectX `D3DCompile`); returns `ShaderError::Compile(msg)` with
  the compiler diagnostic, or `ShaderError::Unsupported`.
  Call this at startup/config load instead of discovering
  failures in the log.

## Lifecycle & safety

- Compilation is lazy per distinct source (content-hash cache in
  the renderer, bounded to 32 pipelines — the cache clears rather
  than growing without limit); failures log once and skip the quad
  (cached negatively — no per-frame compile retries). No per-frame
  shader compilation, no file loading: sources come from code/TOML only
  (TOML loading never reads arbitrary paths; `[shaders.<name>]
  source = """…"""`).
- Uniforms: at most 8 `float4` per quad (`ShaderConfig::uniform`,
  `plainui::shaders::MAX_UNIFORMS`).
- One user texture is bound at `t_user` (register `s1`) via
  `EffectConfig::custom_shader_texture(ShaderTextureBinding::
  with_sampler(image, SamplerConfig::new().wrap()))`. The binding
  is Copy config (image id + sampler); images live in a bounded
  16-entry registry (`register_shader_texture`), GPU copies are
  cached per image id (bounded 16) with sampler states cached by
  packed config (bounded 16). Dimensions over 16384px or truncated
  data are `ShaderError`s, surfaced by
  `EffectConfig::validate_shader_resources(window)` — never
  silently dropped. The binding is unbound after each custom-quad
  draw, so later quads never sample a stale texture; the capture
  texture itself is never sampled while it is a render target
  (compositing happens after the target switch).
- This is **not** a sandbox: your HLSL runs on the GPU with the
  fixed bindings above. Keep shaders cheap; pathological shaders
  can stall the GPU like any other shader.

## TOML

```toml
[shaders.invert]
source = """
float4 custom_fragment(...) : SV_Target { ... }
"""
uniforms = [[0.85, 0.0, 0.0, 0.0]]

[effects.glassy]
custom_shader = "invert"
backdrop_blur = 12
```

## Platform coverage

| Backend | Custom shaders |
| --- | --- |
| Windows DirectX | Implemented (runtime `D3DCompile`, pipeline cache); owner-verified at runtime |
| Linux Blade/WGSL | Not implemented (capability-gated; WGSL user compile is future work) |
| macOS Metal | Not implemented (capability-gated) |
| Test/headless | Not supported |

`RendererCapabilities::custom_shader` reflects this
(`true` only on Windows builds).
