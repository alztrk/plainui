# PlainUI Configuration

PlainUI is **zero-config**: with no file and no calls, every system
uses its built-in defaults. Configuration only changes what you
explicitly set — missing fields inherit. The same schema is
available programmatically (`PlainUIConfig` builders) and as
`plainui.toml`; file values and programmatic overrides merge
field-wise (programmatic wins).

## Initialization & discovery

```rust
use plainui::prelude::*;

// Defaults + discovery (recommended):
let _ = PlainUI::init(cx);

// Explicit file (must exist, must be valid):
let _ = PlainUI::init_with_config("assets/plainui.toml", cx);

// Customized:
let _ = PlainUI::builder()
    .auto_discover(false)
    .overrides(PlainUIConfig::default().radius(Radius::Md, 12.0))
    .init();
```

Discovery order (first found wins):

1. Explicit path (`init_with_config`, builder `.config_path(..)`)
2. `$PLAINUI_CONFIG` environment variable
3. `./plainui.toml` in the working directory
4. `plainui.toml` next to the executable
5. Built-in defaults

Rules: an explicitly requested or env-pointed missing file is an
error; a found-but-invalid file is an error (never silently fall
through to the next candidate); no recursive scanning; the library
never creates or modifies config files. Automatic discovery can be
disabled with `.auto_discover(false)`.

TOML support is the default-on `toml-config` cargo feature (a small
the standard \	oml\ crate). Disable
the feature to exclude it entirely; programmatic config still works.

Reloading is explicit and atomic: `PlainUI::reload(cx)` parses and
validates the new file completely before swapping it in, so a bad
file leaves the working config untouched. Nothing is read or parsed
during rendering.

## Precedence

Lowest to highest:

1. Built-in defaults
2. `plainui.toml` (discovered file)
3. Programmatic `PlainUIConfig` overrides (`PlainUI::builder().overrides(..)`)
4. Scoped config (`Container`/`Flex` `.config(..)` / `.scoped_config(..)` for children built afterwards)
5. Scoped theme, then explicit per-component `.theme(..)`
6. Per-component builders (`.variant(..)`, `.style(..)`, …) in call order

Style resolution within components: variant (built-in) → reusable
styles (`.style(..)`, merged in call order) → disabled merge →
focus → hover → active (mirrors GPUI's own refinement order, so
simultaneous states are deterministic).

## Schema v1

Top-level optional `schema = 1` (other versions are an error).

| Section | Fields | Notes |
| --- | --- | --- |
| `theme` | `default` = `light`\|`dark`\|`system` | `system` applies via `Theme::system(window)` in your root view (no window exists at init time). |
| `colors.light` / `colors.dark` | `<role> = "#RRGGBB[AA]"` | All 38 semantic roles by snake_case name. |
| `radius` | `none\|xs\|sm\|md\|lg\|xl\|2xl\|full` = px ≥ 0 | Token overrides. |
| `border` | `none\|hairline\|thin\|medium\|thick` = px ≥ 0 | Token overrides. |
| `spacing` | `unit` = px > 0 | Spacing scale unit. |
| `typography` | `font_family` (string), `font_size` (px > 0), `line_height` (multiplier > 0, × base size), `font_weight` (name or 100–900; applied by Label/text inputs at construction) | |
| `shadow` | `opacity` (multiplier ≥ 0) | Scales the theme shadow colour alpha. |
| `tooltip` | `placement`, `gap`, `padding`, `hover_delay`/`hide_delay` (ms ≥ 0), `auto_flip`, `auto_shift` | Defaults for tooltips that leave the field at its built-in default. |
| `scrollbar` | `width` (px > 0), `style` (`classic`\|`overlay`), `visibility` (`auto`\|`always`\|`hidden`) or `auto_hide` (bool; not both) | |
| `components.button` | `variant`, `size` (`xs\|sm\|md\|lg\|xl`), `radius` (token name), `motion`, `effect` | Applied at construction; later builders win. |
| `components.badge` | `variant`, `size` (`sm\|md`), `dot` | Applied at construction. |
| `components.card` | `elevated`, `padding_steps`, `background` (colour) | Applied at construction. |
| `components.checkbox` / `components.switch` | `checked`, `indeterminate` (checkbox), `disabled` | Applied via `.config(..)`-equivalent defaults at construction where applicable. |
| `components.slider` | `disabled`, `step` (> 0) | |
| `components.separator` | `orientation`, `decorative`, `role` | |
| `components.progress` | `indeterminate`, `show_label`, `height_steps` | |
| `components.label` | `size`, `weight`, `required` | |
| `components.avatar` | `size` (`xs\|sm\|md\|lg\|xl`) | |
| `components.spinner` | `size` (px > 0), `duration_ms`, `color` | |
| `components.skeleton` | `shape` (`block\|circle\|text`), `lines` | |
| `components.tabs` | `variant` (`underline\|segmented` or custom name) | |
| `components.select` | `placeholder`, `disabled` | |
| `components.radio` | `disabled` | |
| `components.input` | `placeholder`, `disabled`, `readonly`, `password` | |
| `components.<any>` (all fifteen) | `motion`, `effect` | Animation/effect preset references (validated at load; motion resolves with mount trigger). |
| `typographies.<name>` | `font_family`, `font_size`, `line_height` | Named presets (`typography_named`). |
| `shadows.<name>` | `level`, `opacity` | Named presets (`shadow_named`). |
| `palettes.<name>.light/.dark` | `<role> = "#hex"` | Named palettes (`palette_named`, `apply_palette`). |
| `container_queries.<name>` | `min_width`, `max_width`, `min_height`, `max_height` | Named `ContainerCondition` presets. |
| `icons.<name>` | `size`, `color`, `opacity` | Named `IconConfig` presets. |
| `responsive.<name>` | `min_width`, `max_width`, `min_height`, `max_height`, `orientation`, `min_scale`, `max_scale` | Named `ResponsiveCondition` presets. |
| `variants.badge.<name>` / `variants.tabs.<name>` | style keys | Custom variant payloads for Badge/Tabs. |
| `styles.<name>` | style keys (below), `extends = "<name>"`, subtables `.hover` / `.focus` / `.active` / `.disabled` | Cyclic `extends` is an error. |
| `tooltips.<name>` | `text`, `placement`, `gap`, `padding`, `hover_delay`, `hide_delay`, `auto_flip`, `auto_shift` | Look up via `TooltipConfig` registry. |
| `themes.<name>` | `mode` (`light`\|`dark`), `colors.<role>` | Named custom themes. |
| `variants.button.<name>` | style keys | Custom button variant payloads. |
| `layouts.<name>` | `direction`, `wrap`, `align_items`, `justify`, `align_content`, `gap`, `row_gap`, `column_gap`, `padding` | Named `LayoutConfig` presets. |
| `grids.<name>` | `cols`, `rows`, `column_template`/`row_template` (track-string arrays), `auto_columns`/`auto_rows`, `auto_flow`, `gap`, `row_gap`, `column_gap` | Named `GridConfig` presets; track strings are CSS-like (`"120px"`, `"1fr"`, `"25%"`, `"minmax(120px, 1fr)"`, `"repeat(auto-fit, minmax(180px, 1fr))"`). |
| `accessibility` | `enabled`, `high_contrast` (`system\|on\|off`), `reduced_motion` | Global accessibility defaults; `reduced_motion` feeds `[motion] preference`. |
| `focus` | `restore_on_close`, `keyboard_navigation`, `focus_visible` | Focus behaviour defaults. |
| `overlays` / `overlays.defaults` | `viewport_padding`, `anchor_gap` / `placement`, `collision` (`flip-shift\|flip\|shift\|none`), `dismiss_on_escape` | Global overlay placement/collision defaults. |
| `popovers.<name>` | `placement`, `gap`, `dismiss_on_escape`, `dismiss_on_outside_click` | Named `PopoverConfig` presets. |
| `dialogs.<name>` | `modal`, `focus_trap`, `restore_focus`, `backdrop_alpha`, `backdrop_blur`, `backdrop_effect` (effect preset), `enter_animation`/`exit_animation`, `max_width`, `max_height` | Named `DialogConfig` presets. |
| `drawers.<name>` | `side`, `width`, `height`, `modal` | Named `DrawerConfig` presets. |
| `menus.<name>` | `placement`, `gap`, `dismiss_on_escape`, `dismiss_on_outside_click`, `typeahead`, `close_on_select` | Named `MenuConfig` presets. |
| `hover_cards.<name>` | `placement`, `gap`, `show_delay_ms`, `hide_delay_ms` | Named `HoverCardConfig` presets. |
| `notifications` | `position`, `duration_ms` (0 = persistent), `max_visible`, `pause_on_hover` | Toast defaults. |
| `shaders.<name>` | `source` (required HLSL), `uniforms` (array of `[x,y,z,w]`, max 8) | Named `ShaderConfig` presets (DirectX). |
| `components.popover/dialog/drawer/dropdown_menu/hover_card` | `preset` | Default overlay preset per component kind. |
| `variants.<component>.<name>` | style keys | Generic custom variants (checkbox/switch/slider/separator/progress/label/avatar/spinner/skeleton/select/radio/input); `[components.<name>] variant = "…"` selects one. |
| `breakpoints` | `<name>` = px > 0 | Built-ins: sm 640, md 768, lg 1024, xl 1280, 2xl 1536. |

Style keys (TOML): `background`, `foreground`/`text_color`,
`border_color` (hex or semantic role name), `border_width`,
`radius`, `padding`, `padding_x/y/top/right/bottom/left`,
`margin*` (same shape), `gap`, `row_gap`, `column_gap`, `width`,
`height`, `min_width`, `min_height`, `max_width`, `max_height`,
`opacity` (0..=1), `font_family`, `font_size`, `line_height` (px),
`shadow` (level name), `underline`, `strikethrough`, `visible`.

Placement names: `auto`, `top`, `top-start`, `top-end`, `bottom`,
`bottom-start`, `bottom-end`, `left`, `left-start`, `left-end`,
`right`, `right-start`, `right-end` (`_` also accepted).

Unknown fields, bad colours, negative measures, unknown variants /
roles / presets, and cyclic preset inheritance are all validation
errors with the offending path named — nothing is silently ignored.

Parsing uses the standard `toml` crate (full TOML syntax:
multi-line arrays, inline tables, nested tables, all string
forms). Schema mapping/validation is PlainUI's own layer on top;
syntax errors report the parser's line/context message.

Known schema notes:

- `typography.font_weight` sets the construction-time default
  weight for Label and text inputs (there is no global weight
  token); per-component weights otherwise come from variants.
- Named tooltip `text` and style `font_family` values are runtime
  strings bridged into the `&'static str` config types at load
  time (one small allocation per named definition, at init/reload
  only — never during rendering).

## Motion & effects schema

All keys optional. Name references (`easing`, `spring`, `gradient`,
`animation`) must resolve to a defined preset or a built-in name;
dangling references are validation errors naming the path.
Unknown fields are errors (the general rule above). See
[`MOTION.md`](../engines/MOTION.md) and [`EFFECTS.md`](../engines/EFFECTS.md) for
semantics and capability gates. Glass materials use
`[glass.<name>]` tables (`kind`, `tint`, `blur_radius`,
`saturation`, `contrast`, `opacity`, `radius`, `border_color`,
`border_width`, `refraction_px`, `thickness_px`,
`chromatic_px`, `noise`, `fresnel`, `specular`, `sheen`,
`edge_width_px`, `specular_dir_x/y`, `quality`,
`reduced_transparency`) — see [`GLASS.md`](../engines/GLASS.md).

```toml
[motion]
enabled = true                       # master switch
preference = "system"                # system|full|reduced|disabled
default_duration = 200               # ms
default_easing = "ease-out"          # built-in or [easings.*] name

[easings.standard]                   # exactly one form per easing:
cubic_bezier = [0.2, 0.0, 0.0, 1.0]  # [x1, y1, x2, y2], x clamped 0..1
# steps = 4
# curve = "ease-out"                 # any built-in easing name

[springs.bouncy]
mass = 1.0                           # > 0
stiffness = 300                      # > 0
damping = 12                         # >= 0
rest_displacement = 0.001            # >= 0
rest_speed = 0.001                   # >= 0

[transitions.press]
duration = 120                       # ms
delay = 0                            # ms
easing = "standard"                  # preset or built-in name
# spring = "bouncy"                  # instead of duration/easing
properties = "background, opacity"   # comma list; unlisted jump instantly

[animations.fade-up]
duration = 450
delay = 0
easing = "ease-out"
# spring = "bouncy"
repeat = "once"                      # once|forever (or repeat_count = 3)
direction = "normal"                 # normal|reverse|alternate|alternate-reverse
fill = "forwards"                    # none|forwards|backwards|both
speed = 1.0                          # > 0
opacity = 0.6                        # 0..=1 (target mode)
# scale = 1.1                        # rendered via fx capture where supported
translate_x = 0                      # px, may be negative
translate_y = 12                     # px, may be negative
# rotate = 15                        # degrees; rendered via fx capture where supported

[[animations.fade-up.keyframes]]     # array of tables; offset required 0..=1
offset = 0.0
opacity = 0.0
translate_y = 12
# easing = "ease-out"                # segment easing (optional)

[[animations.fade-up.keyframes]]
offset = 1.0
opacity = 1.0
translate_y = 0

[stagger.cards]
delay = 90                           # ms per rank
order = "forward"                    # forward|reverse|center-out
animation = "fade-up"                # reference into [animations.*]

[gradients.brand]
from = "#2563EB"                     # hex or semantic role
to = "#7C3AED"
direction = "to-right"               # to-bottom|to-bottom-right|to-right|
                                     # to-top-right|to-top|to-bottom-left|
                                     # to-left|to-top-left
# angle = 45                         # free degrees (wins over direction)
# from_stop = 0 / to_stop = 1        # 0..=1

[rendering]
gradient_cache_entries = 32          # bounded LRU texture cache (entries)
gradient_cache_max_bytes = 67108864  # bounded LRU texture cache (bytes, 64 MiB)
gradient_texture_max = 256           # longest-side texel cap (GPU scales up)
max_shadow_layers = 12               # shadow layers resolved per effect
blur_quality = "auto"                # auto|low|medium|high (default blur algorithm)
texture_budget_mb = 64               # optional MiB cap (0 = bytes-only derivation)

[effects.lifted]
gradient = "brand"                   # reference into [gradients.*]
# blur = 8                           # GPU content blur (fx capture; Windows/Linux)
# blur_quality = "high"              # auto|low|medium|high
# backdrop_blur = 20                 # GPU backdrop blur (fx capture; Windows/Linux)
# [effects.lifted.inner_shadow]      # SDF inner shadow (or inner_glow)
# color = "#000000"
# blur = 10
# offset_x = 0
# offset_y = 4
# intensity = 0.85                   # 0..=1
# filter = "dimmed"                  # [filters.*] reference (colour matrix)
# background = "surface"             # solid alternative
radius = 10
opacity = 0.95                       # 0..=1
# border_color = "border"
# border_width = 1
# translate_x / translate_y          # px, may be negative

[[effects.lifted.shadows]]           # max 16 stored layers (rendering.max_shadow_layers truncates)
level = "lg"                         # theme shadow level, or:
# color = "#00000033"                # hex or semantic role
# offset_x = 0 / offset_y = 8        # px, may be negative
# blur = 24                          # >= 0
# spread = 0                         # px, may be negative

[transforms.shifted]
translate_x = 10                     # rendered
# scale = 1.25                       # rendered via fx capture where supported
# rotate = 12                        # rendered via fx capture where supported

[filters.dimmed]
brightness = 0.8                     # rendered via fx capture where supported
# contrast / saturate / grayscale / sepia / invert >= 0
# hue_rotate                         # degrees, may be negative

[components.button]
motion = "fade-up"                   # [animations.*] reference (validated)
effect = "lifted"                    # [effects.*] reference (validated)
# every [components.<name>] accepts the same motion/effect references

[grids.gallery]
cols = 3
gap = 12
# column_template = ["repeat(auto-fit, minmax(180px, 1fr))"]
# auto_flow = "row-dense"
```

Notes:

- References resolve backwards only (easings/springs → transitions/
  animations → stagger; gradients → effects), so reference cycles
  are impossible by construction; unknown names still error.
- `repeat` and `repeat_count` are mutually exclusive.
- Keyframe `offset` is required; other keyframe fields optional.
  `opacity` must be 0..=1; `offset` must be 0..=1.
- More than 16 `[[effects.*.shadows]]` entries is a validation
  error (the storage capacity, made explicit);
  `rendering.max_shadow_layers` (default 12) truncates further
  at resolve time.
- `[components.<any>] motion/effect` are validated against the
  registries and resolved at construction (mount trigger for
  motion) for every component; see `MOTION.md` Integration.

## Programmatic configuration

```rust
let config = PlainUIConfig::default()
    .radius(Radius::Md, 12.0)
    .font_family("Segoe UI")
    .light_color(SemanticColor::Primary, hsla_color)
    .style_preset("primary", StylePreset::new().style(PRIMARY_STYLE))
    .tooltip_preset("save", TooltipConfig::new("Save"));

let _ = PlainUI::builder().overrides(config).init();
```

Lookups at runtime: `PlainUI::config()`, then
`style_preset_named(..)`, `tooltip_named(..)`, `theme_named(..)`,
`button_variant_named(..)`, `layout_named(..)`,
`breakpoint_width(..)`, `easing_named(..)`, `transition_named(..)`,
`spring_named(..)`, `animation_named(..)`, `stagger_named(..)`,
`gradient_named(..)`, `effect_named(..)`, `transform_named(..)`,
`filter_named(..)`, and the global `motion` defaults field.

## Examples

See `plainui.toml` in the repository root (defaults-equivalent,
commented) and the showcase's Configuration page.
