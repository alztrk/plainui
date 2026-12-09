# Icons: Built-in Packs & Unified Icon API

PlainUI ships an original core stroke set plus nine optional
third-party packs, all behind independent Cargo features. Disabled
packs cost nothing: neither their asset bytes nor their generated
index/const tables are compiled into the binary.

| Feature | Pack | License | Styles |
| --- | --- | --- | --- |
| — (core) | PlainUI original set (38) | MIT (own work) | — |
| `lucide` | Lucide | ISC | regular |
| `tabler` | Tabler Icons | MIT | outline, filled |
| `phosphor` | Phosphor | MIT | thin, light, regular, bold, fill, duotone |
| `fluent` | Fluent UI System Icons | MIT | regular, filled (24px) |
| `heroicons` | Heroicons | MIT | outline (24), solid (24), solid-20 |
| `material` | Material Symbols | Apache-2.0 | outlined, rounded, sharp (static 24px, wght400/grad0/fill0) |
| `iconoir` | Iconoir | MIT | regular, solid |
| `bootstrap` | Bootstrap Icons | MIT | regular |
| `radix` | Radix Icons | MIT | regular |
| `icons-all` | all of the above | — | — |

Provenance (pinned commits, counts, blob sizes) is recorded in
`crates/plainui/assets/icons/manifest.json` and
[`THIRD_PARTY_ICONS.md`](THIRD_PARTY_ICONS.md); license texts live
in `crates/plainui/assets/licenses/`.

## Typed usage

```rust
use plainui::prelude::*;
use plainui::icons::lucide::*;

Icon::new(Search)                       // core kind (always available)
Icon::new(lucide::Search)               // pack icon const
Button::new("Save").icon(Save)          // PackIcon is IntoElement
Badge::new("Success").icon(Check)
Icon::new(Heart.size(20.0))             // PackIcon -> IconConfig styling
Icon::new(phosphor::Heart.bold())       // pack style wrappers
Icon::new(heroicons::Home.solid())
Icon::new(material::Settings.rounded())
Icon::new(fluent::Search.filled())
```

Pack icons are `PackIcon { pack, name, style }` consts. The wrapper
newtypes (`PhosphorIcon`, `HeroIcon`, `MaterialIcon`, `FluentIcon`)
exist so style selectors only exist where the upstream pack really
has those styles — there are no invented styles (e.g. Phosphor
`duotone` is the upstream duotone artwork; Material variable-font
axes are *not* static styles and are not offered).

## Custom SVG

```rust
const LOGO: IconSource = svg!("assets/logo.svg");
Icon::new(LOGO)
Button::new("Home").icon(LOGO)
```

`svg!` is a `macro_rules!` over `include_str!` (caller-relative,
compile-time embedding, no proc-macro, no runtime I/O). Syntax is
not validated at compile time; GPUI's SVG pipeline reports parse
failures at render. Runtime-loaded SVG must go through the app's
own `AssetSource` (`Icon::custom("path.svg")`).

## Semantic mapping

Components and apps should prefer semantic roles over hard-coded
pack icons:

```rust
Icon::semantic(SemanticIcon::ChevronDown)
PlainUIConfig::new().icons(IconPack::Lucide)
```

Resolution precedence: explicit icon → TOML/programmatic semantic
override → active pack mapping → core fallback. Disabled features
and unknown icon names in TOML are load-time validation errors.

```toml
[icons]
pack = "lucide"
size = 18
stroke = 1.5        # only where the pack/style is stroke-based

[icons.semantic]
search = "tabler:search"
close = "lucide:x"
settings = "phosphor:gear:bold"
spinner = "core:Clock"
```

## Styling & capabilities

`IconConfig` (const-friendly) carries size, color (semantic or
palette), opacity, stroke-width, rotation, and horizontal flip.
Stroke-width overrides apply only to stroke-based artwork
(`IconSource::supports_stroke()` reports capability honestly;
fill-based styles ignore it). Rotation/flip use GPUI's SVG
transformation. Theme-aware colors resolve through the same
theme/semantic system as components.

## Assets & performance

Each pack is one concatenated blob (`assets/icons/<pack>.blob`,
byte-exact — see `.gitattributes`) plus a sorted static index
(`src/icon_packs/<pack>.rs`, generated). Lookup is a binary search
over the index and a borrowed byte slice — no per-icon allocation,
no startup parsing, no registry HashMaps. GPUI's own SVG raster
cache then handles repeat renders. Regenerate with
`python scripts/generate_icon_packs.py` after updating pinned
upstream checkouts (workflow in `THIRD_PARTY_ICONS.md`).
