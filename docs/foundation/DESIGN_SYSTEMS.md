# Multi-Design Systems

Named design systems as token/theme/variant packages over the
shared behaviour engines (`plainui::design_systems`). Runtime
visuals are owner-verified in the Showcase **Design Systems**
page.

## Rules (inherited from the roadmap)

- No per-system Button/Slider/Select behaviour engines: a
  system needing different *behaviour* contributes a general
  engine/primitive to core and a theme to itself.
- Visual differences live in tokens, themes and variants
  (custom variants, bundled component-config defaults), never
  in component forks.
- Every system passes the same accessibility contract
  (semantic tree + UIA patterns, keyboard contracts) —
  visuals never gate semantics.

## Built-in presets

| Kind | Accent | Density | Radii | Font token | Button radius |
| --- | --- | --- | --- | --- | --- |
| `PlainModern` | (base theme) | Comfortable | 1.0× | (base) | (base) |
| `Material` | purple 263° | Comfortable | 1.5× | Roboto | Lg |
| `Fluent` | blue 207° | Compact | 0.7× | Segoe UI | Sm |
| `Cupertino` | blue 211° | Custom 1.15× | 2.0× | SF Pro Text | Full |
| `Minimal` | neutral gray | Compact | 0.35× | (base) | None |
| `Retro` | amber 36° | Comfortable | 0× (square) | Courier New | None |
| `Headless` | (base theme) | Comfortable | 1.0× | (base) | (base) |

Values are original token choices *inspired by* the named
families, not copies of their proprietary palettes or assets.
Font tokens are preferences — GPUI falls back when a family
is unavailable on the host.

## Usage

```rust
let system = DesignSystem::preset(DesignSystemKind::Fluent);
// or: DesignSystem::preset_named("cupertino"), DesignSystem::preset_dark(kind)

system.with_scoped(|| {
    // build UI: components resolve the scoped theme/config
    // at conversion time
});

system.install_global(); // process-wide default theme
```

Presets derive from `Theme::light()`/`Theme::dark()` and apply
accent (contrast-safe foregrounds via `with_accent`), density,
radius scaling (the `Full` pill sentinel intentionally stays),
typography family, and a bundled `PlainUIConfig` with the
system's button radius. Derive further per-app:
`.with_accent(..)`, `.with_density(..)`, `.with_overrides(..)`,
`.with_config(..)` — derivations preserve name/config.

**Headless** is a contract preset: Plain Modern tokens with an
explicit no-visual-opinion stance. Consumers restyle through
`StyleProps`, custom variants and scoped config; what stays
guaranteed is the behaviour/semantics surface (headless
behaviours in `interaction.rs`, semantic actions, focus,
accessibility). There is no separate unstyled component fork.

Community systems use the same public extension points
(tokens, themes, semantic colors, variants, bundled config)
without forking components.
