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
built-in subset parser — no external parser dependency). Disable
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
| `typography` | `font_family` (string), `font_size` (px > 0), `line_height` (multiplier > 0, × base size) | |
| `shadow` | `opacity` (multiplier ≥ 0) | Scales the theme shadow colour alpha. |
| `tooltip` | `placement`, `gap`, `padding`, `hover_delay`/`hide_delay` (ms ≥ 0), `auto_flip`, `auto_shift` | Defaults for tooltips that leave the field at its built-in default. |
| `scrollbar` | `width` (px > 0), `style` (`classic`\|`overlay`), `visibility` (`auto`\|`always`\|`hidden`) or `auto_hide` (bool; not both) | |
| `components.button` | `variant`, `size` (`xs\|sm\|md\|lg\|xl`), `radius` (token name) | Applied at construction; later builders win. |
| `styles.<name>` | style keys (below), `extends = "<name>"`, subtables `.hover` / `.focus` / `.active` / `.disabled` | Cyclic `extends` is an error. |
| `tooltips.<name>` | `text`, `placement`, `gap`, `padding`, `hover_delay`, `hide_delay`, `auto_flip`, `auto_shift` | Look up via `TooltipConfig` registry. |
| `themes.<name>` | `mode` (`light`\|`dark`), `colors.<role>` | Named custom themes. |
| `variants.button.<name>` | style keys | Custom button variant payloads. |
| `layouts.<name>` | `direction`, `wrap`, `align_items`, `justify`, `align_content`, `gap`, `row_gap`, `column_gap`, `padding` | Named `LayoutConfig` presets. |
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

Parser subset notes: sections, dotted keys, strings (`"..."` with
escapes, `'...'` literal), integers, floats, booleans, and
single-line scalar arrays. Multi-line arrays and inline tables are
outside the subset and produce a parse error stating so.

Known schema notes:

- `typography.font_weight` is not part of v1 (there is no global
  font-weight token); per-component weights come from variants.
- Named tooltip `text` and style `font_family` values are runtime
  strings bridged into the `&'static str` config types at load
  time (one small allocation per named definition, at init/reload
  only — never during rendering).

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
`breakpoint_width(..)`.

## Examples

See `plainui.toml` in the repository root (defaults-equivalent,
commented) and the showcase's Configuration page.
