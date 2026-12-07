# Rendering capabilities (pinned GPUI 0.2.2)

What the pinned GPUI 0.2.2 **public** API can and cannot render,
as used by PlainUI's Motion and Effects engines. Baseline tag for
every row: *pinned 0.2.2* (verified in the vendored 0.2.2 source
under `vendor/gpui/src/`, file references per row; rows marked
"vendored patch" describe PlainUI's minimal patch commits on top
of that snapshot). `GPUI_CAPABILITIES.md` remains the deep capability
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
| Multiple box shadows | Real | `Style.box_shadow: Vec<BoxShadow>` (`style.rs`: colour/offset/blur/spread) | `ShadowConfig` — capacity 16 stored layers, truncated at resolve by `rendering.max_shadow_layers` (default 12) |
| Pattern slash fill | Real (unused) | `pattern_slash` (`color.rs`) | not exposed as an effect (no use case yet) |
| Textured quads (`paint_image`) | Real | `Window::paint_image(bounds, corner_radii, Arc<RenderImage>, frame, grayscale)` (`window.rs`); `Image::from_bytes` + `use_render_image` asset pipeline (`platform.rs`) | Advanced-gradient texture fallback (`AdvancedGradientConfig` rasterized to BMP, bounded LRU cache, GPU bilinear upscale) on renderers without fx |
| Advanced gradients (multi-stop linear, radial, elliptical, conic) | **Real via vendored patch** (DirectX + Blade; texture fallback elsewhere) | patch adds procedural `GradientQuad` primitive + `Window::paint_gradient_quad` evaluated in HLSL/WGSL (OKLCH stops, shortest-path hue); GPUI `Background` itself stays two-stop linear (`color.rs`) | `AdvancedGradientConfig` + `GradientStop` (≤8 stops, OKLCH interpolation, repeating wrap) |
| Inner shadow / inner glow | **Real via vendored patch** (DirectX + Blade) | patch extends `FxQuad`/`FxCapture` with `inner_kind/inner_color/inner_params`; SDF falloff in the fx composite shaders | `InnerShadowConfig` via `EffectConfig.inner_shadow`/`inner_glow` |
| User-registered custom shaders | **Real via vendored patch** (DirectX only) | patch adds `Window::paint_custom_quad`/`fx_end_capture_custom` with runtime `D3DCompile` (ps_5_0) + per-hash pipeline cache; Blade/Metal report unsupported | `ShaderConfig` via `EffectConfig::custom_shader` + `[shaders.*]` presets; `RendererCapabilities::custom_shader` true on Windows builds only |
| Input modality (focus-visible) | **Real via vendored patch** | patch tracks last input kind in `Window` (`input_modality()`/`shows_focus_visible()`) | `.focus_visible(..)` indicators on interactive components |
| Frame scheduling from inside draw | Real via `request_animation_frame` | `Window::refresh()` is a **no-op while drawing** (`window.rs`: invalidator gate); `request_animation_frame`/`on_next_frame` is the in-draw mechanism (GPUI's own `AnimationElement` uses it, `elements/animation.rs`) | Motion/Tooltip/Scrollbar/Presence follow-up frames |
| Affine transform math (compose/inverse/origin) | Real (math) | PlainUI-side (`rendering::Transform2D`); GPUI has no transform stack (row below) | `TransformConfig::to_matrix`, inverse hit-testing data |
| SVG (monochrome) | Real, single-colour only | `Window::paint_svg` → `MonochromeSprite` (`window.rs`) — one tint colour, alpha shape only | icons (existing); **not** usable for multi-colour gradients |
| Element-state persistence | Real | `Window::with_element_state::<S, R>(global_id, …)` (`window.rs`); state keyed `(GlobalElementId, TypeId)`, dropped with the element | `AnimatedView`, `PresenceView` runtime state |
| Animation-frame scheduling | Real | `Window::refresh()` / `request_animation_frame()` (`window.rs`); `AnimationExt::with_animation` (`elements/animation.rs`) | engine requests frames only while running |
| Hover/focus/press state | Real | `InteractiveElement::on_hover`, `on_mouse_down/up/up_out` (`elements/div.rs`); `FocusHandle::is_focused(window)` | scrub triggers in `AnimatedView` |
| Scale / rotation / skew transforms of subtrees | **Real via vendored patch** (DirectX + Blade) | upstream 0.2.2 has no transform stack (`elements/div.rs` `Styled` has no setters); PlainUI patch adds capture-scene compositing (`Window::fx_begin_capture`/`fx_end_capture`, `FxQuad` primitive) applied in `directx_renderer.rs`/`blade_renderer.rs` + HLSL/WGSL fx shaders. Metal: ignored (capability-gated) | `TransformConfig` (incl. skew) renders whole subtrees; hit-testing follows the transform (inverse hitboxes + event localization); layout bounds remain untransformed (documented v1 limit) |
| Springs (`with_spring`) | **Absent** (main only) | `elements/animation.rs` in 0.2.2 has `Animation`+easings only; `SpringConfig` is main-only | analytic `SpringConfig` in `motion.rs` |
| Reduced-motion query | **Partial** (Windows native; env/config elsewhere) | no `reduce_motion` symbol in 0.2.2 `src/`; main adds `App::reduce_motion`. PlainUI queries Win32 `SPI_GETCLIENTAREAANIMATION` on Windows | `MotionPreference::System` → native query (Windows) or `PLAINUI_REDUCED_MOTION` env override (everywhere, wins) |
| Blur / backdrop blur | **Real via vendored patch** (DirectX + Blade) | upstream `Style` has no blur field; patch adds capture-from-frame (`paint_fx_quad`) + capture-scene compositing with gaussian blur in the fx shaders (device px). Patch v2 adds quality modes: Low 5-tap, Medium 13-tap, High separable two-pass (ping-pong texture) | `EffectConfig.blur/backdrop_blur` + `BlurQuality` (per-effect override, `rendering.blur_quality` default, radius-based Auto), `GlassConfig`, render for real where `Window::fx_supported()`; Metal falls back to translucent composition |
| Radial / conic gradients | **Real via vendored patch** | `BackgroundTag` = Solid \| LinearGradient \| PatternSlash only (`color.rs`); patch `GradientQuad` shapes 1–3 (radial/elliptical/conic) cover them | `AdvancedGradientConfig` shapes; two-stop linear remains the `Styled`-path fallback |
| Colour filters | **Real via vendored patch** (DirectX + Blade) | upstream has no filter primitive; patch applies a per-instance 4x4 colour matrix in the fx composite shader (straight-alpha space) | `ColorFilterConfig` (brightness/contrast/saturate/grayscale/sepia/invert/hue-rotate/tint) renders where fx is supported |
| FLIP / layout animation | **Partial** (PlainUI-side) | no layout-animation API in `window.rs`/`elements/` (0.2.2); layout recomputes from style each frame (`request_layout`) | `AnimatedView::layout_flip`/`flip_layout()` measure before/after bounds and animate paint translation + scale; sizes themselves snap next frame (no GPUI layout tween exists to inherit) |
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
