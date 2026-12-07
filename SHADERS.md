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
- Extra texture/sampler inputs beyond the captured sprite are
  **not** supported in this series (no user-texture uploads);
  shaders that need them must bake data into uniforms/source.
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
