# Custom Variants

Built-in variants stay; users compose reusable visual variants on
every component through one mechanism, in Rust or TOML.

## Categories

- **Visual** (every component): `custom_variant: Option<Style>` in
  the component config + `.custom_variant(style)` builder on config
  and component. The style merges **under** explicit `.style(..)`
  overrides (deterministic precedence: built-in variant → custom
  variant → conditional state styles → explicit style). Covers
  colours, typography, borders, radius, shadows, effects.
- **Structural**: expressed through existing typed config fields
  (padding steps, sizes, density, layout prefs, slot visibility) —
  e.g. `CardConfig.padding_steps`, `DrawerConfig.width`,
  `DialogConfig.max_width`, `MenuConfig` placement. There is no
  free-form structural-variant bag because structure is typed.
- **Behavioral**: typed config options (disabled/checked/loading,
  dismiss behaviour, focus trap, close-on-select, …). Invalid
  combinations are prevented by the type system (e.g. you cannot
  set a "non-dismissable modal" via a style string); free-form
  behavioral variant names are deliberately not supported.

Badge/Tabs/Button additionally accept **named** custom variants
(`[variants.badge.<name>]` etc. resolved against their variant
enums); all other components accept named variants through the
generic registry below.

## Rust API

```rust
const DANGER: Style = /* const style bag */;

let delete = Button::new("Delete").custom_variant(DANGER);
let agree = Checkbox::new("agree", false)
    .custom_variant(Style::new().bg(StyleColor::Semantic(SemanticColor::Primary)));
let card = Card::new().config(CardConfig::new().custom_variant(raised_style()));
```

Components can be composed from several presets: config merge is
field-wise (only explicitly set fields override:
`ComponentConfigMerge::merged` / `AccessibilityConfig::merged` /
`EffectConfig::merged` / `LayoutConfig::merge`…).

## TOML

```toml
[variants.checkbox.danger]
background = "destructive"
border_color = "destructive"

[variants.checkbox.danger-soft]
extends = "danger"        # same-registry inheritance (cycle-validated)
background = "muted"

[components.checkbox]
variant = "danger"        # resolves [variants.checkbox.danger]
# motion/effect/accessible_label work the same way for every component
```

`extends` inside any `[variants.<component>.<name>]` table (and
`[variants.button.<name>]`) inherits from another variant in the
**same registry**; cycles and unknown bases are load-time
validation errors. Base resolution is memoised, so a base variant
keeps its own keys when also resolved standalone. Precedence is
deterministic everywhere: built-in variant → custom variant →
conditional state styles → explicit `.style(..)` overrides.

Unknown variant names are load-time validation errors naming the
path. Variant registries: `variants.button.*`, `variants.badge.*`,
`variants.tabs.*` (dedicated fields) and
`variants.<component>.*` for checkbox/switch/slider/separator/
progress/label/avatar/spinner/skeleton/select/radio/input
(generic `component_variants` registry,
`PlainUIConfig::custom_variant_named(component, name)`).

## Coverage matrix

| Component | Visual custom variant | Structural knobs | Behavioral knobs |
| --- | --- | --- | --- |
| Button | ✓ (typed + named) | size, full-width, icon slots | disabled/loading, motion trigger |
| Badge | ✓ (typed + named) | size, dot, icon slot | — |
| Tabs | ✓ (typed + named) | variant style | disabled, keyboard |
| Card | ✓ | padding steps, elevated | — |
| Checkbox/Switch | ✓ | — | checked/indeterminate/disabled |
| Radio | ✓ | — | disabled, selected |
| Slider | ✓ | step snapping | disabled |
| Separator | ✓ | orientation, role | decorative |
| ProgressBar | ✓ | height steps, label | indeterminate |
| Label | ✓ | size/weight/required | selectable backing |
| Avatar | ✓ | size, content slot | — |
| Spinner/Skeleton | ✓ | size/shape/lines | duration |
| Select | ✓ | placeholder, placement (auto/preferred/fixed/custom) | open/disabled/keyboard, dismiss policy, disabled options |
| ScrollArea | ✓ (styles/config) | orientation, scrollbar style/visibility/thickness | scroll behaviour via handle/programmatic scroll |
| TextInput | ✓ | font size, slots | readonly/password/disabled/IME |
| Popover/Dialog/Drawer/Menu/HoverCard/Toast | via effect/motion configs + slots | placement/side/size/max, drawer drag/resize | dismiss/trap/modal/close-on-select, trigger mode, submenu hover-intent delays, drawer drag-dismiss |

Overlay `[components.*]` defaults (placement/gap/delays/dismiss,
dialog modal/backdrop/max-size, drawer side/size/drag, menu
typeahead/submenu delays) parse from TOML and merge under named
presets at construction; programmatic equivalents are
`PlainUIConfig::{popover,dialog,drawer,menu,hover_card}_defaults(..)`.
