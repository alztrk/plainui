# Migration notes

PlainUI has not been published yet, so breaking changes are made
only toward the cleaner long-term API. This file records them.

## Button construction (Phase 2 DX pass)

```rust
// Before
Button::new("save-button", "Save")

// After (id derived from the label)
Button::new("Save")

// Duplicate labels: keep the explicit id
Button::with_id("save-2", "Save")
```

## Tooltip placement (`TooltipPlacement` → overlay placements)

`TooltipPlacement` still exists as a type alias of
`overlay::OverlayPlacement`, so `TooltipPlacement::Bottom` keeps
working. New code should use the 12 placements
(`OverlayPlacement::BottomEnd`, `::LeftStart`, …) and the placement
modes (`Auto` default, `Preferred`, `Fixed`, `Custom`) via
`Tooltip::placement(..)` / `.fixed(..)` / `TooltipConfig`.

## Tooltip attach API (`.tooltip(..)`)

```rust
// Name-space style (still supported):
Tooltip::new("tip", "Save").child(Button::new("Save"))

// Ergonomic (preferred):
Button::new("Save").tooltip("Save changes")
Button::new("Save").tooltip(SAVE_TOOLTIP)        // const TooltipConfig
Button::new("Save").tooltip(Tooltip::text("…"))  // instance / custom content
```

## Button element type (`Stateful<Div>` → `AnyElement`)

`Button`'s `IntoElement::Element` changed from `Stateful<Div>` to
`gpui::AnyElement` so configured motion/effects can wrap the
button root (see `MOTION.md` Integration). Code that named the
concrete element type must switch to `AnyElement` (or avoid
naming it — `.child(Button::new(..))` and friends are unaffected).

## Motion & effects (additive)

`[motion]`, `[easings.*]`, `[springs.*]`, `[transitions.*]`,
`[animations.*]`, `[stagger.*]`, `[gradients.*]`, `[effects.*]`,
`[transforms.*]`, `[filters.*]`, and `[components.button]
motion/effect` are additive schema-v1 additions: existing files
remain valid unchanged. See `CONFIGURATION.md`.

## Scrollbar `auto_hide` semantics + `AutoHide` visibility

`scrollbar.auto_hide = true` now maps to the new
`ScrollbarVisibility::AutoHide` (visible while scrolling/hovered,
fades after ~0.8s idle) instead of `Auto`. `visibility =
"auto-hide"` is also accepted. Matching exhaustively on
`ScrollbarVisibility` needs the new variant arm. `Hidden` now
actually hides (it previously fell through and painted).

## EffectConfig shadow layers (4 → 8 → 16)

`EffectConfig.shadows` widened from `[Option<ShadowConfig>; 4]`
to `[…; 8]`, then to `[…; 16]` (documented paint-cost policy).
Code constructing the array literally must update the length;
TOML validation allows up to 16 `[[effects.*.shadows]]` entries,
and resolve truncates to `rendering.max_shadow_layers`
(default 12).

## Component element types (`Div`/`Stateful<Div>` → `AnyElement`)

Badge, Card, Separator, Label, Avatar, Checkbox, Switch,
Slider, Tabs, Select, RadioButton and RadioGroup changed their
`IntoElement::Element` to `gpui::AnyElement` so config-level
motion/effects can wrap the whole component (same migration as
Button above). Code that named the concrete element type must
switch to `AnyElement`; builder chains (`.child(..)`) are
unaffected. Id-less components gained label/text-derived wrapper
identity plus explicit `.id(..)` overrides.

## IconButton element type + overlay element identity (`Stateful<Div>` → `AnyElement`)

`IconButton`'s `IntoElement::Element` changed from `Stateful<Div>`
to `gpui::AnyElement` for the same reason as Button's (accessibility
wrapping). Id-less components (Badge, Card, Separator, Label,
Avatar, Tabs, RadioGroup, TextInput) now use **structural**
(positional) identity for config-level motion/effects instead of
identity derived from label/text content: duplicate labels are
independent, content changes don't move identity, and dynamic
lists should set `.key(..)`/`.id(..)`. See `COMPONENT_IDENTITY.md`.

## Custom variants everywhere (additive)

Every component config gained `custom_variant` (visual style merged
under explicit styles) plus `.custom_variant(..)` builders, and
`[variants.<component>.<name>]` TOML registries with
`[components.<name>] variant = "…"` selection. Existing files are
unaffected. EffectConfig shadow capacity is now 16 stored layers
(see above) with `rendering.max_shadow_layers` truncation.

## Accessibility + overlays (additive)

`[accessibility]`, `[focus]`, `[overlays]`, `[notifications]`,
`[popovers.*]`, `[dialogs.*]`, `[drawers.*]`, `[menus.*]`,
`[hover_cards.*]`, `[shaders.*]`, and `[components.*] preset` are
additive schema-v1 sections. `EffectConfig` gained
`custom_shader` (DirectX). `RenderingConfig` gained
`texture_budget_mb`. See `CONFIGURATION.md`.

## Vendored GPUI (path dependency)

PlainUI now consumes GPUI from `vendor/gpui` (a pristine
crates.io gpui 0.3.0 snapshot plus minimal, separately-committed
renderer patches: grid templates, fx capture/composite). The
workspace `Cargo.toml` pins `gpui = { version = "=0.3.0", path =
"vendor/gpui" }` — consumers of this repository get the patched
GPUI automatically. Consequence: publishing PlainUI to crates.io
requires publishing the vendored GPUI (fork crate) or switching
to a git dependency first; until then the crate is consumed from
this repository. Upstream GPUI remains Apache-2.0 (see
`vendor/gpui/LICENSE-APACHE`); PlainUI stays MIT.

## EffectConfig per-edge border widths (additive fields)

`EffectConfig` gained `border_width_top/right/bottom/left`
(`Option<f32>`, default `None`) plus the `border_widths(..)`
builder. Code constructing `EffectConfig` with a struct literal
must add the new fields (or use `EffectConfig::new()` +
builders, which is the recommended form).

## Style colours

`Style::bg(..)` takes a `StyleColor` (semantic role, palette entry,
or concrete colour). For const-friendly palette/semantic shortcuts
use `.bg_palette(Color::AZURE_600)` / `.bg_semantic(SemanticColor::Primary)`
(and `text_*` / `border_*` equivalents); `Color` converts into
`StyleColor` with `.into()` at runtime call sites.
