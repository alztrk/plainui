# PlainUI

PlainUI is an open-source, modern, and fully customisable **native UI library for
[GPUI](https://gpui.rs)** (the GPU-accelerated Rust UI framework behind the Zed
editor), written from scratch in Rust.

PlainUI takes inspiration from Tailwind CSS's utility/responsive approach,
shadcn/ui's customisable component philosophy, and modern animation libraries —
but it is an original design, built directly on GPUI's native rendering,
layout, text, and event systems. There is:

- **no HTML, CSS, or JavaScript,**
- **no WebView or browser engine,**
- **no runtime CSS parser,**
- **no dependency on any other UI component library.**

## Status: v1.0 (API stabilized)

> **PlainUI 1.0 is API-stabilized** — the full roadmap through
> multi-design systems and the recipes gallery is delivered
> (compile-verified; runtime behaviour
> is owner-verified manually in the native showcase — agents
> never run tests or the showcase). Foundation & core components,
> CSS/layout/typography completion, headless behaviours, the
> advanced GPU renderer (fx capture/composite, custom shaders,
> masks/blend/refraction), the independent Glass Engine, reactive
> state & forms, commands, routing/persistence, drag & drop,
> virtualization + DataGrid, charts, rich text, canvas/vector,
> assets/fonts/i18n, DevTools, seven built-in design systems and
> the recipes gallery all ship behind the one published crate.
> Documented remaining limits are platform-bound (Linux/macOS
> bridges are metadata-only until verified hosts exist; Blade
> capture parity is foundation-only).
> The crate is not yet published to crates.io (owner gate);
> consume it from this repository.

Implemented today (foundation + core, summarised):

- A Cargo workspace whose only published crate is `plainui`, depending only
  on GPUI (`plainui-showcase` is a non-published binary that uses it as a user).
- Original OKLCH colour system: 15 families × 11 perceptual steps (50–950),
  gamut-mapped conversions (RGB/RGBA/HEX/HSL/OKLab/OKLCH), manipulation and
  WCAG contrast helpers, custom families.
- Type-safe, fully customisable design tokens and 38 semantic colour roles
  with built-in light/dark themes (text pairs verified WCAG AA by test),
  system-theme following, custom themes, overrides/scoping, accents, density.
- A styling bridge onto GPUI's `Styled`/`StyleRefinement` (no reimplemented
  styling engine; raw GPUI remains available via `plainui::gpui`).
- Ergonomic builders: `use plainui::prelude::*;` for one-line imports,
  label-only `Button::new("Save")` (plus `Button::with_id` for duplicates),
  `color_role(..)` shortcuts, an opt-in global theme default
  (`theme::set_global_theme`, explicit `.theme(..)` still wins), and
  uncontrolled `Checkbox`/`Switch`/`ToggleButton` handles. Textarea
  scrolls long content and tracks the caret line.
- Adaptive tooltips on the shared overlay engine: `.tooltip("…")`,
  `.tooltip(TOOLTIP_CONFIG)` (a `const TooltipConfig`), or
  `.tooltip(Tooltip::text("…"))` on components and raw GPUI elements;
  Auto/Preferred/Fixed/Custom placement, 12 placements, 8px default
  gap, flip/shift collision handling, never covering the trigger.
  Per-trigger runtime state lives in GPUI element state (keyed by
  the trigger's element identity), with configurable hover/hide
  delays and keyboard-focus triggering.
- Unified styling engine: one const-friendly `Style` bag (spacing,
  sizing, typography, borders, semantic/palette colours) shared by
  all components, with deterministic conditional states
  (focus < hover < active) and reusable `const` presets.
- Configuration engine: zero-config defaults, optional
  `plainui.toml` (discovery + atomic reload, feature
  `toml-config`), programmatic `PlainUIConfig`, named presets
  (styles, tooltips, themes, button variants, layouts), scoped
  themes/config via `Container`. See [`CONFIGURATION.md`](docs/app-platform/CONFIGURATION.md).
- Layout & responsive systems: `Flex`/`Grid`/stacks/center/spacer/
  split/box/container on GPUI flex+grid, viewport breakpoints and
  container queries evaluated at layout time, scoped themes.
- Icon engine: an original 38-kind stroke set served through GPUI's
  asset pipeline (`Icon::Search`, custom SVG paths welcome), plus
  a unified event API (`on_focus`/`on_blur`, mouse enter/leave,
  key-down) across interactive components.
- Motion Engine (`motion`): one shared system for every component —
  easings (incl. cubic-bezier/steps), analytic springs, keyframe and
  target animations, style-property `Transition`s, programmatic
  `AnimationHandle`s, stagger, enter/exit presence, and
  reduced-motion policy. Time is monotonic elapsed time; frames are
  requested only while animating. See [`MOTION.md`](docs/engines/MOTION.md).
- Visual Effects Engine (`effects`): two-stop linear gradients plus
  advanced multi-stop/radial/elliptical/conic gradients (procedural
  GPU evaluation where supported, bounded LRU texture fallback
  elsewhere), up-to-16-layer shadows (configurable resolve
  budget), glass/glow/elevation compositions, borders/radii/
  opacity/translation, and animated effect transitions
  (`TransitionView`) for any element, with real GPU
  blur (low/medium/high-separable qualities)/backdrop-blur/
  colour-filter/subtree-transform/inner-shadow via the vendored
  GPUI fx capture patch (DirectX/Blade), honestly
  capability-reported elsewhere. See [`EFFECTS.md`](docs/engines/EFFECTS.md)
  and `RENDERING_CAPABILITIES.md`.
- Independent Glass Engine (`glass`): optical materials
  (Liquid/Frosted/Clear/Acrylic/Smoked/Prismatic) with real
  backdrop blur, edge refraction, chromatic aberration,
  Fresnel/specular terms, quality tiers, reduced-transparency
  resolves, and TOML `[glass.*]` presets — capability-honest
  per platform (see [`GLASS.md`](docs/engines/GLASS.md)).
- Native Rendering Engine layer (`rendering` + `connected`):
  renderer capability registry, affine `Transform2D` math
  (compose/inverse/origin), bounded paint-resource caches, and
  shared connected-component geometry (SplitButton/ButtonGroup:
  square junctions, one shared border).
- Accessibility Engine (`accessibility` + `focus`): typed semantic
  roles, accessible names/states, a live window-scoped tree with
  inspector API, keyboard-modality focus-visible indicators, focus
  scopes/trapping/restoration, high-contrast + reduced-motion
  system queries, and WCAG contrast helpers. On Windows the live
  tree is bridged to UI Automation (fragment provider + Invoke/
  Toggle/SelectionItem/ExpandCollapse/Value/RangeValue/Text/Scroll
  patterns via the Semantic Action Engine, runtime ids, diffed
  events); other platforms are metadata-only
  (see `ACCESSIBILITY.md`, `SEMANTIC_ACTIONS.md`).
- Unified Semantic Action Engine + Pointer Capture Engine: one
  typed activation contract for mouse/keyboard/UIA/programmatic
  input, and owned native capture with loss cleanup for drags
  (`SEMANTIC_ACTIONS.md`, `POINTER_CAPTURE.md`).
- Built-in icon packs (optional Cargo features): Lucide, Tabler,
  Phosphor, Fluent, Heroicons, Material Symbols, Iconoir,
  Bootstrap, Radix — typed consts, pack styles, semantic mapping,
  `svg!` macro (`ICONS.md`, `THIRD_PARTY_ICONS.md`).
- Advanced Overlay Engine (`overlay` + `components::overlays`/
  `menus`/`toast`): Popover, Dropdown/Context menus, Dialog,
  AlertDialog, Drawer/Sheet, Toast notifications, HoverCard, and
  Tooltip sharing one layer (stack manager, adaptive collision
  placement, typed dismissal, focus traps, portal-style deferred
  painting). See `OVERLAYS.md`.
- The native showcase (`cargo run -p plainui-showcase`) includes
  multi-open accordions, overlapping avatar groups and virtual lists
  with draggable scrollbars. Bind a variable-height list and
  `Scrollbar::vertical_list` to clones of the same GPUI `ListState`.
- `TextInputState::multiline(cx, 4).resize_rows(2, 12)` enables vertical
  resizing in whole rows. Use `.resize_width(px(420.0), px(200.0)..=px(720.0))`
  for horizontal resizing in logical pixels. Combine both builders for a
  two-axis corner grip. Each axis stays fixed unless enabled.
  `auto_grow(min, max)` grows with content (manual drag wins afterwards);
  `character_limit(n)` truncates edits (not `set_value`) at grapheme
  boundaries, and the counter supports remaining-mode
  (`counter_shows_remaining(true)`) plus a warning threshold
  (`counter_warning_threshold(k)`).
- Form composition and selection families: `Field`/`FieldGroup`
  (label + control + description/error), `SearchField` (icon, clear,
  loading), `TagsInput` (chip tags, Enter/delimiters, limits),
  `PinInput` (masked OTP boxes), `FileInput`/`Dropzone` (native
  dialog + external drops; paths only, nothing is uploaded),
  `EditableText`, `HotkeyInput` (focus-scoped shortcut capture),
  `TreeSelect`, `TransferList`, colour controls (`ColorSwatch`,
  `ColorPalette`, `ColorInput`, `ColorPicker` + hex helpers),
  `CircularProgress`, and region-scoped `LoadingOverlay`.
  `Slider::marks(..)`/`value_format(..)`/`inverted(..)` (plus
  PageUp/PageDown page-step on both sliders),
  `RangeSlider::min_distance(..)`/`max_distance(..)`,
  `MultiSelect::max_selections(..)`, and `Select::group(..)`/
  `disabled_group(..)` option groups complete the
  range/selection families. The showcase gives every component a dedicated page
  with normalized search (see sidebar groups).
- Overlay stack contract: identity is the layer's element path
  with GPUI's per-frame generated segments removed (explicit ids
  and entity views are stable, so same-id controls under
  different stable parents stay distinct; reusable containers
  should carry a stable id or be entity views); topmost means
  most recently *activated* (render generation never reorders
  the stack); closing a layer cascades the pop to overlays
  activated inside it, owners pop unmounted child layers
  (`stack_pop_key` for menu submenus), and cleanup runs from
  `App::on_window_closed` — never `on_window_should_close`,
  whose single Windows slot belongs to the host application
  (e.g. an unsaved-changes guard).
- Design System 2.0: semantic colours (canvas/surface/elevated/
  sunken, foreground tiers, subtle/default/strong borders, error,
  focus, success/warning/info), `Theme::with_accent` accent
  families, `Density::{Compact, Comfortable, Spacious}` profiles
  (plus `Custom`), and the token typography/spacing/radius scales.
  The built-in dark theme is a cool neutral (no yellow/brown tint).
- `Spinner::new("loading").variant(SpinnerVariant::Dots)` selects dots.
  Other variants are `Spokes` and `Bars`. Both `Spinner` and `Skeleton`
  accept `.duration(std::time::Duration::from_millis(1200))`.
  A zero period or reduced motion stops the built-in loop.
- GPUI pinned exactly (`gpui = "=0.3.0"`, vendored core + Windows
  platform/renderer siblings) with a committed `Cargo.lock` — see
  “GPUI version” below for why.
- Rustfmt, Clippy, EditorConfig, `.gitignore`, and GitHub Actions CI
  (format/lint/build/test; Windows is the required gate, macOS/Linux are
  best-effort until their native dependencies are verified).
- Public guides under `docs/`: configuration
  ([`CONFIGURATION.md`](docs/app-platform/CONFIGURATION.md)), motion
  ([`MOTION.md`](docs/engines/MOTION.md)), effects
  ([`EFFECTS.md`](docs/engines/EFFECTS.md)), glass
  ([`GLASS.md`](docs/engines/GLASS.md)), accessibility
  ([`ACCESSIBILITY.md`](docs/components/ACCESSIBILITY.md)), the component
  catalogue ([`COMPONENTS.md`](docs/components/COMPONENTS.md)), and icons
  ([`ICONS.md`](docs/app-platform/ICONS.md),
  [`THIRD_PARTY_ICONS.md`](docs/app-platform/THIRD_PARTY_ICONS.md)).
  See [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`AGENTS.md`](AGENTS.md)
  for the development rules.

## Project structure

```text
.
├─ Cargo.toml                 # workspace: shared metadata, lints, GPUI pin
├─ Cargo.lock                 # committed for reproducible resolution (--locked)
├─ crates/
│  ├─ plainui/                # the library (single published crate)
│  │  ├─ Cargo.toml
│  │  ├─ examples/
│  │  │  └─ hello_world.rs    # GPUI-wiring smoke example (not a component demo)
│  │  ├─ src/                # lib.rs entry point (re-exports `gpui`), plus
│  │  │                      #   core/, components/, layout_engine/, headless/,
│  │  │                      #   graphics/, glass/, motion/effects/accessibility…,
│  │  │                      #   icons/ + icon_packs/ (generated, feature-gated)
│  │  └─ tests/
│  │     └─ foundation.rs     # dependency-wiring tests
│  └─ showcase/               # native GPUI showcase binary (not published)
│     └─ src/                 # gallery pages exercising the public API
├─ vendor/                    # vendored GPUI 0.3.0 core + Windows siblings
│                             #   (see vendor/gpui/README-PLAINUI.md)
├─ docs/                      # public guides (see docs/README.md)
├─ examples/plainui.toml      # example configuration (schema v1)
├─ scripts/generate_icon_packs.py  # regenerate icon packs (do not hand-edit)
├─ .github/workflows/ci.yml
├─ README.md / AGENTS.md / CONTRIBUTING.md / CHANGELOG.md / LICENSE
├─ rustfmt.toml / clippy.toml / .editorconfig / .gitignore
```

Future systems (colours, tokens, theme, styling, layout, responsive,
primitives, events, focus, cursor, typography, motion, effects,
accessibility, icons, platform, showcase) are planned as **modules inside
the single `plainui` crate** — not as a fragmented crate per subsystem — so
users keep one dependency and one coherent public API. The dependency
rules are summarized in `AGENTS.md` and `CONTRIBUTING.md`.

## Quick start (Phase 0 reality check)

Prerequisites: a stable Rust toolchain. The GPUI 0.3.0 migration was
verified with **rustc 1.100.1 on Windows**; that is the declared baseline
(`rust-version = "1.100"`) until CI proves lower versions. Windows is the
primary development platform; macOS and Linux are supported by design but
not yet verified in CI (see `GPUI_CAPABILITIES.md` §12).

```sh
git clone <this-repository>
cd plainui
cargo test
cargo run -p plainui-showcase            # component gallery showcase
cargo run --example hello_world -p plainui
```

Packaged showcase executable (single file, Windows):

```powershell
cargo build --release -p plainui-showcase
New-Item -ItemType Directory -Force dist/showcase | Out-Null
Copy-Item target/release/plainui-showcase.exe "dist/showcase/PlainUI Showcase.exe" -Force
# then open: dist\showcase\PlainUI Showcase.exe
```

On macOS/Linux the binary is `target/release/plainui-showcase` (no `.exe`);
copy it to `dist/showcase/` the same way. `dist/` is gitignored — build
outputs are never committed.

The example is a plain GPUI “Hello, World!” reached through PlainUI's
`gpui` re-export. It proves the single-dependency wiring — it is **not** a
PlainUI component showcase:

```rust
use plainui::gpui::{
    App, Application, Bounds, Context, SharedString, Window, WindowBounds,
    WindowOptions, div, prelude::*, px, rgb, size,
};

// ... a GPUI `Render` view using `div()` ...
fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| HelloWorld { text: "World".into() }),
        )
        .unwrap();
        cx.activate(true);
    });
}
```

Downstream usage (once published) will be a single dependency:

```toml
[dependencies]
plainui = "<version>"
```

PlainUI re-exports `gpui` (`plainui::gpui`) because GPUI types will appear
in PlainUI's public signatures; this guarantees one GPUI version in your
dependency graph instead of a second, independently-versioned one.

## GPUI version

PlainUI pins GPUI **exactly** (`=0.3.0`, the latest crates.io release)
because GPUI is pre-1.0 and still has breaking changes between versions.
The 0.3.0 core is platform-agnostic, so PlainUI vendors the core
(`vendor/gpui`) plus the two Windows siblings it renders through
(`gpui_renderer_d3d11`, `gpui_platform_windows`) and unifies the graph
with `[patch.crates-io]`; PlainUI's renderer/layout/typography/UIA
patches live in those vendored trees. 0.3.0 requires rustc 1.100.0
(edition 2024), which is the toolchain baseline. It also brings the
capabilities PlainUI previously tracked on `main` — physical springs,
container queries, `App::reduce_motion`, an AccessKit accessibility
tree, and the split `gpui_platform` crate. The full, source-verified
comparison is in `GPUI_CAPABILITIES.md`. Do not float
GPUI with `version = "*"` in your own projects if you depend on this pin.

## Design commitments

Summarised from `DESIGN_PRINCIPLES.md`:

1. Native GPUI rendering and events only — reuse GPUI's layout (Taffy),
   text, windowing, and event systems instead of reimplementing them.
2. Original, perceptually-balanced colours and tokens — inspired by, never
   copied from, Tailwind or any other palette.
3. Visual style and component behaviour are separable (headless
   primitives); users can restyle, extend, and build their own components,
   variants, themes, effects, and utilities.
4. Static, type-safe Rust APIs — no runtime style parsing.
5. Performance by default — avoid needless allocation/cloning/rendering,
   stay idle-friendly (no busy CPU/GPU when nothing changes), avoid
   unnecessary `unsafe`.
6. Accessibility and reduced motion are design inputs, not afterthoughts —
   upstream GPUI 0.3.0 adds an AccessKit accessibility tree and
   `App::reduce_motion`; PlainUI also carries its own semantic tree and a
   Windows UIA bridge in the vendored patch series (see
   `GPUI_CAPABILITIES.md` §11 and `ACCESSIBILITY.md`).
7. Evolve in verified phases — no placeholder APIs, dummy components, or
   dead code shipped as if it worked.

## License

PlainUI is licensed under the **MIT License** — see the
[`LICENSE`](LICENSE) file in this repository. The project owner selected
MIT from the options evaluated during Phase 0 (MIT, Apache-2.0, and
MIT OR Apache-2.0); change the licence only with owner approval.

The crate is not yet published to crates.io: licensing and crates.io
publication are separate decisions, and no crates.io release will be
created until the owner explicitly approves it. Until then, consume
PlainUI from this repository (see “Quick start” above).

## Contributing

See `CONTRIBUTING.md` for setup, the required checks
(format, Clippy, check, test), and the Phase 0 scope guardrails.
Contributors and AI coding agents should also read `AGENTS.md`.

## Documentation map

| Document | Purpose |
| --- | --- |
| [`README.md`](README.md) | Overview, quick start, feature summary |
| [`docs/README.md`](docs/README.md) | Index of the public guides under `docs/` |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Developer setup and quality gates |
| [`CHANGELOG.md`](CHANGELOG.md) | Notable changes per release |
| [`AGENTS.md`](AGENTS.md) | Instructions for AI agents working in this repository |
| [`LICENSE`](LICENSE) | MIT licence text (PlainUI); vendored GPUI is Apache-2.0, see `vendor/` |
