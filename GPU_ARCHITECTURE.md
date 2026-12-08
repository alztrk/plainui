# GPU Architecture (Advanced GPU Graphics)

PlainUI renders through the vendored GPUI 0.2.2 DirectX renderer
(Windows) plus the fx capture/composite patch series. There is
one device, one scene, and one compositing pipeline; effects,
custom shaders, gradients, and masks all enter through it.

## Pipeline

1. **Scene** — GPUI primitives plus PlainUI patches: `FxQuad`
   (captured-region composite), `CustomQuad` (user HLSL),
   `GradientQuad` (procedural gradients), `FxCapture` /
   `CustomCapture` (offscreen sub-scenes composited in paint
   order).
2. **Capture** — `fx_begin_capture`/`fx_end_capture[_custom]`
   render a subtree into the window-sized capture texture;
   backdrop quads copy the current frame region first. Blend
   modes additionally copy the dest region into the blur
   texture as the blend backdrop (`t_blend`).
3. **Composite** — the fx pixel shader applies blur (separable
   at high quality), the colour matrix, inner shadow/glow, and
   optional CSS blend formulas (`fx.pad2`); custom captures
   run the user fragment shader instead. All output is
   premultiplied-alpha with the fx blend state.

## Resources & lifecycle

- Window-sized capture/blur targets are reused; user textures
  and samplers are cached per renderer (bounded, 16 entries,
  plus the PlainUI-side byte budget), compiled pipelines are
  cached by source hash with negative caching of failures.
- Device loss recreates device/resources/pipelines and
  **clears every PlainUI custom cache** (pipelines, textures,
  samplers, instance buffer); the device generation increments
  (`Window::fx_device_generation`). CPU-side shader sources
  and configs survive and recompile lazily; no retry loops
  beyond the vendor recovery attempts.
- Capability facts are captured once per device:
  `Window::fx_feature_level()` (raw D3D_FEATURE_LEVEL),
  `fx_adapter_name()`, and `gpu_specs()`; see
  `RendererCapabilities::current_for`.

## Budgets (estimates, not measurements)

`RenderingConfig` bounds the gradient texture cache by entries
and bytes (LRU), shadow layers, and the user-texture registry
by estimated decoded bytes (`shader_cache_budget_mb`).
`resource_diagnostics(window)` reports entries/estimated bytes
per category; driver overhead is not measured and never
presented as exact VRAM.

## Shaders & materials

- Bindings: `t0/s0` captured sprite, `t1` custom-quads buffer,
  `t2/s1` primary user texture, `t3/s2` + `t4/s3` extra user
  textures, `b0` globals. See `crate::shaders`.
- `ShaderUniform` packs typed values into `float4` slots
  (row-major matrices); `ShaderMaterial`/`ShaderMaterialInstance`
  provide named parameters resolved at build time — animation
  changes values only, never recompiles.
- Built-in mask shader (`MASK_FRAGMENT`) implements alpha/
  luminance/inverted masks from texture or procedural gradient
  sources through the same composite pass.

## Limitations (honest)

- Custom shaders + blend compositing: DirectX only
  (capability-reported; Metal/Blade fall back to normal
  compositing / built-in fx).
- Blend modes apply on the **content-capture** path
  (isolated groups); backdrop-filter quads composite normally.
- Gradient interpolation modes apply to the CPU rasterizer;
  the vendor GPU gradient shader always interpolates in OKLCH.
- No partial/dirty-region rendering: GPUI presents full
  frames (event-driven — idle windows cost no frames).
- GPU shader compile errors surface via `ShaderError` and
  `validate_custom_shader`; failed shaders are skipped with a
  one-time log, never faked.
