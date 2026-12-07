# Visual Effects Engine

PlainUI's shared effects system lives in
`crates/plainui/src/effects.rs` (public module `plainui::effects`,
re-exported through the prelude). One engine for every component
and raw GPUI element: gradients, layered shadows, glass/glow
compositions, borders/radii/opacity/translation — plus honestly
capability-gated transform and filter types for missing GPUI APIs.

The golden rule: **unsupported capabilities are skipped and
reported, never faked.** A config may *carry* scale/rotation/
blur/filter values (so TOML and code stay forward-compatible),
but rendering ignores the unsupported parts and
[`EffectCapabilities::current()`] says so in machine-readable form.
The full matrix is in [`RENDERING_CAPABILITIES.md`](RENDERING_CAPABILITIES.md).

| Capability | Rendered? | Notes |
| --- | --- | --- |
| Linear gradient (2-stop) | Yes | GPUI `linear_gradient(angle_deg, stop, stop)`; angle clockwise from top |
| Advanced gradients (multi-stop linear, radial, elliptical, conic, repeating) | Yes (texture path) | PlainUI rasterizes to a bounded cached texture (≤256px longest side by default, GPU bilinear upscale, OKLCH stops); wrapper path only — `apply_effect` on `Styled` uses a documented two-stop fallback |
| Multiple box shadows | Yes | GPUI `box_shadow` list; PlainUI cap: 8 layers per effect (paint-cost policy: one scene primitive per layer) |
| Solid background / border / radius | Yes | theme-resolved `StyleColor`s |
| Opacity | Yes | clamped 0..1 at resolve |
| Paint translation | Yes | element offset at prepaint |
| Scale / rotation / skew | Yes (fx capture) | vendored-GPUI capture composite on DirectX/Blade; computed-only fallback elsewhere. Affine math (`Transform2D`) also powers inverse hit-testing data |
| Blur / backdrop blur | Yes (fx capture) | subtree/backdrop captured offscreen and gaussian-blurred in the composite shader (Windows/Linux); skipped on Metal |
| Colour filters | Yes (fx capture) | 4x4 colour matrix in the composite shader (deterministic order, see `ColorFilterConfig`); skipped on Metal |

## Quick API

```rust
use plainui::prelude::*;

// Wrap any component/element (id = element identity, unique among siblings)
card.effect("card-lift", EffectConfig::elevation(ShadowLevel::Lg));
button.effect("cta-glow", EffectConfig::glow(
    StyleColor::Semantic(SemanticColor::Primary)));

// Named preset from config/TOML ([effects.<name>])
panel.effect_preset("panel-fx", "lifted");

// Raw GPUI `Styled` elements (divs, component roots built from divs):
let surface = apply_effect(div().p(px(16.0)), &effect_cfg, &theme);
```

`EffectExt` is blanket-implemented for every `IntoElement`
(all PlainUI components and raw elements). For `Styled` elements,
`apply_effect` writes directly into the element's own style
(background/shadows/border/radius/opacity) without a wrapper.

## EffectConfig

```rust
EffectConfig::new()
    .gradient(GradientConfig::new(from, to)        // theme colours
        .direction(GradientDirection::ToBottomRight)
        .from_stop(0.0).to_stop(1.0))
    .background(StyleColor::Semantic(SemanticColor::Surface)) // if no gradient
    .shadow(ShadowConfig::elevation(ShadowLevel::Md))         // up to 4 layers
    .shadow(ShadowConfig::new().offset(0.0, 8.0).blur(24.0))
    .opacity(0.95)
    .radius(10.0)
    .border(StyleColor::Semantic(SemanticColor::Border), 1.0)
    .translate(0.0, -2.0)
```

- Colours are `StyleColor` references (semantic/palette/custom),
  resolved against the active theme at apply time — a shared const
  follows theme switches.
- `ShadowConfig::elevation(level)` resolves through the theme's
  shadow tokens; explicit shadows take offset/blur/spread geometry
  (spread and offsets may be negative; blur is clamped ≥ 0).
- `merged(other)` composes field-wise (later set fields win,
  shadows append up to the cap) — this is how config defaults,
  component-config effects, and explicit effects layer.
- Gradient wins over solid `background` when both are set.

## Advanced gradients (texture engine)

```rust
AdvancedGradientConfig::radial((0.5, 0.5), 0.7, from, to)
AdvancedGradientConfig::new(GradientShape::Conic {
        center: (0.5, 0.5), start_angle_deg: 0.0 })
    .stop(from, 0.0).stop(mid, 0.5).stop(to, 1.0)
    .repeating(false)
```

Shapes: `Linear { angle_deg }`, `Radial { center, radius }`,
`Elliptical { center, radius_x, radius_y }`,
`Conic { center, start_angle_deg }`; up to 8 stops, positions
0..1, interpolated in OKLCH (shortest-path hue). Rendering: the
Native Rendering Engine rasterizes the gradient once per
(definition, size bucket) into a bounded thread-local texture
cache (FIFO, `rendering.gradient_cache_entries`) and paints it
through GPUI's image pipeline with the effect's corner radius —
GPU bilinear scaling covers bounds larger than the texture cap
(`rendering.gradient_texture_max`, default 256px). This is a
texture, not per-frame rectangle strips. Animated gradient
parameters re-rasterize per frame *while animating* (cache churn
bounded by the same cap); see `TransitionView` below.

## Animated effects: TransitionView

`TransitionView` animates an `EffectConfig` between two states
with a `Transition` (retargets mid-flight from the current
interpolated effect — no jump; frames only while running):

```rust
TransitionView::new("card-fx", card, rest_effect, hover_effect,
        Transition::new().duration(300).easing(Easing::EaseOut))
    .active(hovered)
```

`interpolate_effect(from, to, transition, elapsed)` is the pure
function behind it (also exported for owners computing effects
per frame). Blur/backdrop-blur values interpolate as data and
remain capability-gated at render.

## Presets: glass, glow, elevation

- **`EffectConfig::glass()`** — translucent surface
  (white @ 55% alpha) + light border + soft shadow + 12px radius.
  This is a *composition*, not a backdrop blur: GPUI 0.2.2 has no
  blur or backdrop-blur, so content behind a glass surface stays
  sharp. Naming it "glass" describes the surface treatment, and
  the docs/showcase say so explicitly.
- **`GlassConfig`** — structured frosted glass: backdrop blur +
  saturation feed the fx backdrop path (real GPU blur on
  DirectX/Blade), tint/opacity/radius/border/highlight/shadow
  render everywhere. `GlassConfig::new().backdrop_blur(20.0)
  .to_effect()` is the same config on both paths; only the
  backdrop sampling differs by platform capability.
- **`EffectConfig::glow(color)`** — three layered same-colour
  shadows (tight/medium/wide blur). The halo is ordinary GPUI
  box-shadow blur, which is real; there is no separate glow pass.
- **`EffectConfig::elevation(level)`** — one theme-token shadow.

## Transforms and filters (capability-gated data)

```rust
element.transform("shifted", TransformConfig::new()
    .translate(10.0, 0.0)   // rendered
    .scale(1.25)            // stored/computed — NOT rendered
    .rotate(12.0));         // stored/computed — NOT rendered
```

`TransformConfig` translation and opacity render; scale/rotation
are carried in the config (and, for animations, reported through
`AnimationHandle::progress()`) but produce no pixels.
`EffectCapabilities::supports_transform(..)` answers before you
rely on them.

`ColorFilterConfig` (brightness/contrast/saturate/grayscale/
sepia/hue-rotate/invert) has the same status: it round-trips
through code and TOML, `is_identity()` detects the no-op case,
and rendering skips it. GPUI 0.2.2 exposes no filter primitive;
a filter string silently doing nothing while looking supported
would be a fake API, so PlainUI does not do that.

## Capability query

```rust
let caps = EffectCapabilities::current();
caps.linear_gradient && caps.multiple_shadows; // true on GPUI 0.2.2
caps.scale || caps.blur || caps.color_filter;  // false on GPUI 0.2.2
caps.supports_transform(my_transform);
caps.supports_filter(my_filter);
```

Field set: `linear_gradient`, `multiple_shadows`, `opacity`,
`translate`, `scale`, `rotate`, `blur`, `backdrop_blur`,
`radial_gradient`, `color_filter`.

## Integration & precedence

- `EffectExt::effect(id, cfg)` / `.effect_preset(id, name)` /
  `.transform(id, cfg)` on any element.
- `Button` integrates through config:
  `ButtonConfig::effect(cfg)` / `.effect_preset(name)`, and
  `[components.button] effect = "<preset>"` in TOML (resolved at
  construction). Other components use `EffectExt` directly —
  same engine, same configs.
- Precedence (lowest → highest): built-in defaults (none) → TOML
  (`[effects.*]`, `[gradients.*]`, `[transforms.*]`,
  `[filters.*]`, `[components.button] effect`) → programmatic
  `PlainUIConfig` presets → component config → explicit
  `.effect(..)` builders. `EffectConfig::merged` composes
  partial stacks instead of replacing wholesale where layers are
  meant to add (shadows append).
- Disabled/loading: effects are surface data. Button's configured
  effect still applies as surface styling while disabled (the
  *motion* wrapper is what gets suppressed; see `MOTION.md`).

## TOML schema (summary)

Full reference: [`CONFIGURATION.md`](CONFIGURATION.md#motion--effects-schema).

```toml
[gradients.brand]
from = "#2563EB"              # hex or semantic role name
to = "#7C3AED"
direction = "to-right"        # to-bottom | to-bottom-right | to-right |
                              # to-top-right | to-top | to-bottom-left |
                              # to-left | to-top-left
# angle = 45                  # free degrees (overrides direction)

[effects.lifted]
gradient = "brand"            # reference into [gradients.*]
radius = 10
opacity = 0.95
# background = "surface"      # solid alternative to gradient
# border_color = "border"
# border_width = 1
# translate_x = 0
# translate_y = -2

[[effects.lifted.shadows]]
level = "lg"                  # theme shadow token level
# explicit geometry instead:
# color = "#00000033"
# offset_x = 0
# offset_y = 8
# blur = 24
# spread = 0

[transforms.shifted]
translate_x = 10
scale = 1.25                  # stored; not rendered (GPUI 0.2.2)
rotate = 12                   # stored; not rendered

[filters.dimmed]
brightness = 0.8              # stored; not rendered (GPUI 0.2.2)
contrast = 1.0
saturate = 1.0
```

Unknown fields and dangling references (`effects.x.gradient =
"missing"`) are validation errors at load. More than 4 shadow
layers in one effect is a validation error (the builder cap made
explicit).

## Known limitations (owner-verification notes)

- GPUI's native `Background` gradient stays two-stop linear;
  multi-stop/radial/elliptical/conic go through the texture
  engine (wrapper path). On the `Styled` path (`apply_effect`)
  advanced gradients reduce to a two-stop linear fallback
  (documented at the call site).
- A wrapper-applied gradient paints the *wrapper's* surface;
  if the wrapped child is fully opaque it covers the gradient
  (the gradient shows at the wrapper's edges/padding and behind
  transparent children). For full-bleed surfaces on raw divs,
  prefer `apply_effect`.
- Glass has no backdrop blur (above). Glow is shadow layers.
- Visual results (gradient banding, shadow softness, glass over
  busy backgrounds) are **owner-verified** in the showcase;
  compilation is not runtime verification.
