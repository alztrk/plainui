# PlainUI

PlainUI is an open-source, fully customisable **native UI library for
[GPUI](https://gpui.rs)** (the GPU-accelerated Rust UI framework behind the
Zed editor), written from scratch in Rust. It borrows Tailwind CSS's
utility/responsive ideas, shadcn/ui's customisable-component philosophy and
modern animation libraries — as original design, built directly on GPUI's
native rendering, layout, text and event systems. There is **no HTML, CSS or
JavaScript, no WebView or browser engine, no runtime CSS parser, and no
dependency on any other UI component library.**

## Status

**PlainUI is API-stabilized (current release 1.1.0).** The design system, components, layout and
responsive engines, motion/effects/glass engines, accessibility (Windows UI
Automation), overlays, DataGrid/charts/rich-text/canvas, seven built-in design
systems and the recipes gallery all ship in the single `plainui` crate.
Remaining limits are platform-bound: Linux/macOS bridges are metadata-only
until verified hosts exist, and fx capture/composite is DirectX (Windows)
only in this tree — no Blade renderer is vendored, so Linux reports fx
capability unavailable (fx batches skipped) until one is vendored/patched.

The crate is **not yet published to crates.io** (owner gate) — consume it
from this repository for now. Runtime behaviour is verified manually by the
owner in the native showcase; CI gates format, check and test on Windows.

## Quick start

Prerequisites: Rust. The declared baseline is **rustc 1.100.1 on Windows**
(`rust-version = "1.100"`, edition 2024; `rust-toolchain.toml` pins it).
Windows is the primary development platform; macOS/Linux are designed for
but not yet verified in CI.

```sh
git clone https://github.com/alztrk/plainui.git
cd plainui
cargo run -p plainui-showcase            # component gallery showcase
cargo run --example hello_world -p plainui
cargo run --example form_demo -p plainui  # minimal form (input + checkbox + button)
```

`plainui-showcase` is a non-published binary that uses the library exactly
like a user would (one page per component, live theming/search). On Windows
you can also package it as a single file:

```powershell
cargo build --release --locked -p plainui-showcase
New-Item -ItemType Directory -Force dist/showcase | Out-Null
Copy-Item target/release/plainui-showcase.exe "dist/showcase/PlainUI Showcase.exe" -Force
```

Once published to crates.io, downstream usage will be a single dependency:

```toml
[dependencies]
plainui = "<version>"
```

PlainUI re-exports `gpui` (`plainui::gpui`) because GPUI types appear in its
public signatures; this guarantees one GPUI version in your dependency graph.

PlainUI leaves GPUI desktop defaults to the application and uses image buffers
without requesting codecs. GPUI still enables its own image formats. Disable
PlainUI default features to use programmatic configuration without TOML.

## Features

- **Design system** — original OKLCH colour system (15 families × 50–950,
  gamut-mapped conversions, WCAG contrast helpers), type-safe tokens and 38
  semantic colour roles, light/dark/system themes, accents and density
  profiles, and a styling bridge onto GPUI's `Styled`/`StyleRefinement`.
- **Components** — full widget set (actions, forms, display, navigation,
  overlays, data): label-only builders (`Button::new("Save")`, or
  `Button::with_id` for duplicates) via `use plainui::prelude::*;`,
  uncontrolled handles for Checkbox/Switch/ToggleButton, resizable
  textareas, colour controls, FileInput/Dropzone, TransferList, DataGrid,
  charts, rich text and canvas/vector. See
  [`COMPONENTS.md`](docs/components/COMPONENTS.md).
- **Layout & responsive** — Flex/Grid/stacks/spacers/containers on GPUI's
  engines, viewport breakpoints and container queries evaluated at layout
  time, scoped themes.
- **Overlays** — Popover, menus, Dialog/AlertDialog, Drawer/Sheet, Toast,
  HoverCard and adaptive Tooltips on one shared layer (stack manager,
  collision-aware placement, focus traps, typed dismissal).
- **Motion** ([`MOTION.md`](docs/engines/MOTION.md)) — easings, analytic
  springs, keyframes, style-property transitions, animation handles,
  stagger, enter/exit presence and reduced-motion policy; one shared system
  for every component, idle when nothing animates.
- **Effects & Glass** ([`EFFECTS.md`](docs/engines/EFFECTS.md),
  [`GLASS.md`](docs/engines/GLASS.md)) — multi-stop/radial/conic gradients,
  layered shadows, borders/radii, real GPU blur/backdrop-blur/filters/
  subtree transforms/inner shadows via the vendored GPUI fx capture patch
  (DirectX on Windows only in this tree; other platforms report fx
  unavailable and skip/degrade), and optical glass materials — all
  capability-reported honestly per platform.
- **Accessibility** ([`ACCESSIBILITY.md`](docs/components/ACCESSIBILITY.md))
  — typed semantic tree with inspector API, focus scopes/trapping,
  focus-visible indicators, high-contrast/reduced-motion queries; on
  Windows the tree is bridged to UI Automation through the same Semantic
  Action Engine that serves mouse/keyboard/programmatic input (drags use
  the Pointer Capture Engine).
- **Configuration** ([`CONFIGURATION.md`](docs/app-platform/CONFIGURATION.md))
  — zero-config defaults, optional `plainui.toml` (discovery + atomic
  reload, feature `toml-config`; see `examples/plainui.toml`), programmatic
  `PlainUIConfig`, named presets and scoped themes via `Container`.
- **Icons** ([`ICONS.md`](docs/app-platform/ICONS.md)) — an original 38-kind
  stroke set plus nine optional built-in packs (Lucide, Tabler, Phosphor,
  Fluent, Heroicons, Material Symbols, Iconoir, Bootstrap, Radix) behind
  Cargo features, with semantic mapping and the `svg!` macro. Licences:
  [`THIRD_PARTY_ICONS.md`](docs/app-platform/THIRD_PARTY_ICONS.md).

## Project structure

Everything lives in the one published crate (`crates/plainui`) — no
per-subsystem crates — so users keep a single dependency and API.

```text
.
├─ Cargo.toml / Cargo.lock       # workspace; lock committed for --locked builds
├─ crates/
│  ├─ plainui/                   # the library (src/: core, components,
│  │                             #   layout_engine, headless, graphics, glass,
│  │                             #   motion/effects/accessibility, icons…)
│  └─ showcase/                  # native gallery binary (not published)
├─ vendor/                       # vendored GPUI 0.3.0 + Windows siblings
│                                #   (patch inventory: vendor/gpui/README-PLAINUI.md)
├─ docs/                         # public guides (index: docs/README.md)
├─ examples/plainui.toml         # example configuration (schema v1)
└─ .github/workflows/ci.yml
```

## GPUI version

PlainUI pins GPUI **exactly** (`gpui = "=0.3.0"`) because GPUI is pre-1.0
and GPUI 0.3.0 requires rustc 1.100 (edition 2024). The 0.3.0 core is
platform-agnostic, so the core and the Windows platform/renderer siblings
are vendored under `vendor/` and unified with `[patch.crates-io]`; PlainUI's
renderer/layout/typography/UIA patches live in those trees. Do not float
GPUI with `version = "*"` if you depend on this pin, or you will get a
second GPUI in your graph.

## Design commitments

1. **Native GPUI only** — reuse GPUI's layout (Taffy), text shaping,
   windowing and events; never reimplement them.
2. **Original design** — palettes, themes and APIs inspired by, never copied
   from, Tailwind/shadcn/Zed.
3. **Style and behaviour are separable** — headless primitives; restyle and
   extend into your own components, variants and themes.
4. **Static, type-safe Rust APIs** — no runtime style parsing.
5. **Performance by default** — no needless allocation/cloning/rendering, no
   idle timers or frames, no unnecessary `unsafe` (denied workspace-wide).
6. **Accessibility and reduced motion are design inputs**, not afterthoughts.
7. **No placeholders** — no stub APIs or dead code shipped as if it worked.

## Documentation

| Document | Purpose |
| --- | --- |
| [`docs/README.md`](docs/README.md) | Index of the public guides under `docs/` |
| [`CONTRIBUTING.md`](CONTRIBUTING.md) | Developer setup and quality gates |
| [`CHANGELOG.md`](CHANGELOG.md) | Notable changes per release |
| [`AGENTS.md`](AGENTS.md) | Rules for AI agents working in this repository |
| [`SECURITY.md`](SECURITY.md) | How to report vulnerabilities |

## License

PlainUI is licensed under the **MIT License** — see [`LICENSE`](LICENSE).
(Vendored GPUI is Apache-2.0; icon packs carry their own licences, see
`docs/app-platform/THIRD_PARTY_ICONS.md`.) Change the licence only with
owner approval. Publishing to crates.io is a separate owner decision.
