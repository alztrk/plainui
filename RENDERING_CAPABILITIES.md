# Rendering capabilities (pinned GPUI 0.2.2)

What the pinned GPUI 0.2.2 **public** API can and cannot render,
as used by PlainUI's Motion and Effects engines. Baseline tag for
every row: *pinned 0.2.2* (verified in the vendored 0.2.2 source
under `~/.cargo/registry/src/.../gpui-0.2.2/src/`, file references
per row). `GPUI_CAPABILITIES.md` remains the deep capability
record; this file is the short rendering matrix the motion/effects
docs point at.

Verdicts: **Real** = rendered by GPUI from PlainUI config.
**Computed** = PlainUI computes/reports the value, GPUI cannot
paint it. **Absent** = no public API; PlainUI models the data and
skips rendering.

| Capability | Verdict | GPUI 0.2.2 source evidence | PlainUI surface |
| --- | --- | --- | --- |
| Opacity | Real | `Style.opacity: Option<f32>` (`style.rs`); `Styled::style()` refinement writes (`elements/div.rs`) | `AnimSample.opacity`, `Style.opacity`, `EffectConfig.opacity`, `TransformConfig.opacity` |
| Paint translation | Real | `Window::with_element_offset(Point, FnOnce)` (`window.rs`); used by `elements/deferred.rs`/anchored overlays | `AnimSample.translate_x/y`, `EffectConfig.translate_*`, `TransformConfig.translate_*` |
| Linear gradient (2-stop) | Real | `linear_gradient(angle, from, to) -> Background`, `linear_color_stop` (`color.rs`); `BackgroundTag::LinearGradient` | `GradientConfig`, `EffectConfig.gradient` |
| Solid background, border colour/width, corner radii | Real | `Style.background: Option<Fill>`, `border_color`, `border_widths`, `corner_radii` (`style.rs`) | `apply_effect`, `EffectView`, `Style` |
| Multiple box shadows | Real | `Style.box_shadow: Vec<BoxShadow>` (`style.rs`: colour/offset/blur/spread) | `ShadowConfig` ×4, `EffectConfig.shadows` |
| Pattern slash fill | Real (unused) | `pattern_slash` (`color.rs`) | not exposed as an effect (no use case yet) |
| Textured quads (`paint_image`) | Real | `Window::paint_image(bounds, corner_radii, Arc<RenderImage>, frame, grayscale)` (`window.rs`); `Image::from_bytes` + `use_render_image` asset pipeline (`platform.rs`) | Advanced gradient textures (`AdvancedGradientConfig` rasterized to BMP, bounded cache, GPU bilinear upscale) |
| Advanced gradients (multi-stop linear, radial, elliptical, conic) | Real (texture path) | composed from the row above; GPUI `Background` itself stays two-stop linear (`color.rs`) | `AdvancedGradientConfig` + `GradientStop` (≤8 stops, OKLCH interpolation, repeating wrap) |
| Frame scheduling from inside draw | Real via `request_animation_frame` | `Window::refresh()` is a **no-op while drawing** (`window.rs`: invalidator gate); `request_animation_frame`/`on_next_frame` is the in-draw mechanism (GPUI's own `AnimationElement` uses it, `elements/animation.rs`) | Motion/Tooltip/Scrollbar/Presence follow-up frames |
| Affine transform math (compose/inverse/origin) | Real (math) | PlainUI-side (`rendering::Transform2D`); GPUI has no transform stack (row below) | `TransformConfig::to_matrix`, inverse hit-testing data |
| SVG (monochrome) | Real, single-colour only | `Window::paint_svg` → `MonochromeSprite` (`window.rs`) — one tint colour, alpha shape only | icons (existing); **not** usable for multi-colour gradients |
| Element-state persistence | Real | `Window::with_element_state::<S, R>(global_id, …)` (`window.rs`); state keyed `(GlobalElementId, TypeId)`, dropped with the element | `AnimatedView`, `PresenceView` runtime state |
| Animation-frame scheduling | Real | `Window::refresh()` / `request_animation_frame()` (`window.rs`); `AnimationExt::with_animation` (`elements/animation.rs`) | engine requests frames only while running |
| Hover/focus/press state | Real | `InteractiveElement::on_hover`, `on_mouse_down/up/up_out` (`elements/div.rs`); `FocusHandle::is_focused(window)` | scrub triggers in `AnimatedView` |
| Scale / rotation / skew transforms of subtrees | **Real via vendored patch** (DirectX + Blade) | upstream 0.2.2 has no transform stack (`elements/div.rs` `Styled` has no setters); PlainUI patch adds capture-scene compositing (`Window::fx_begin_capture`/`fx_end_capture`, `FxQuad` primitive) applied in `directx_renderer.rs`/`blade_renderer.rs` + HLSL/WGSL fx shaders. Metal: ignored (capability-gated) | `TransformConfig` (incl. skew) renders whole subtrees; `Transform2D` inverses available for hit-testing. Layout/hit bounds remain untransformed (documented v1 limit) |
| Springs (`with_spring`) | **Absent** (main only) | `elements/animation.rs` in 0.2.2 has `Animation`+easings only; `SpringConfig` is main-only | analytic `SpringConfig` in `motion.rs` |
| Reduced-motion query | **Absent** (main only) | no `reduce_motion` symbol in 0.2.2 `src/`; main adds `App::reduce_motion` | `MotionPreference::System` → env/config fallback (documented) |
| Blur / backdrop blur | **Real via vendored patch** (DirectX + Blade) | upstream `Style` has no blur field; patch adds capture-from-frame (`paint_fx_quad`) + capture-scene compositing with gaussian blur in the fx shader (single-pass 13-tap cross, device px) | `EffectConfig.blur/backdrop_blur`, `GlassConfig` render for real where `Window::fx_supported()`; Metal falls back to translucent composition |
| Radial / conic gradients | **Absent** | `BackgroundTag` = Solid \| LinearGradient \| PatternSlash only (`color.rs`) | two-stop linear only |
| Colour filters | **Real via vendored patch** (DirectX + Blade) | upstream has no filter primitive; patch applies a per-instance 4x4 colour matrix in the fx composite shader (straight-alpha space) | `ColorFilterConfig` (brightness/contrast/saturate/grayscale/sepia/invert/hue-rotate/tint) renders where fx is supported |
| FLIP / layout animation | **Absent** | no layout-animation API in `window.rs`/`elements/` (0.2.2); layout recomputes from style each frame (`request_layout`) | `layout_animation` = paint translation; sizes snap next frame |
| CSS-style transitions on hover refinements | **Absent** | `hover`/`active`/`focus` refinements in `elements/div.rs` switch discretely; no transition interpolation in 0.2.2 | `TransitionDriver` computes interpolated styles for owners that sample per frame; `MotionExt` scrubs opacity/translate |

## Consequences (how PlainUI behaves at each gap)

- **Computed-only values stay observable**: animation
  scale/rotation progress is visible through
  `AnimationHandle::progress()`/`state()` and `AnimSample`, so
  owners can drive their own canvas/custom elements with it.
- **Gated config is forward-compatible**: TOML/code may carry
  `scale`, `rotate`, blur-adjacent filter values today; when a
  future GPUI upgrade provides the primitive, the same configs
  start rendering without schema changes (upgrade gate itself is
  tracked in `GPUI_CAPABILITIES.md` §12 — registries are not
  silently redefined).
- **No fake rendering**: nothing in PlainUI maps an unsupported
  capability onto a look-alike (e.g. no "blur" via translucent
  overlay stacks pretending to blur, no scale via font-size
  tricks). Glass/glow are named compositions of real primitives
  and documented as such.
