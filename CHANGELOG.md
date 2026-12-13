# Changelog

All notable changes to PlainUI are recorded here. PlainUI is published
from this repository (current release 1.1.0, API-stabilized since 1.0);
it is not yet on crates.io.
Dates are commit dates; runtime behaviour is owner-verified manually
and compile verification is reported per change.

## Unreleased

- Fixed the `Elevation::Panel` layer mapping: it now maps to
  `Layer::Overlay` (40) instead of `Layer::Popover` (60), so a panel
  no longer paints above `Elevation::Modal` (`Layer::Modal`, 50). The
  full order is Dock `Base` (0) <= Raised `Raised` (10) <= Flyout
  `Dropdown` (30) <= Panel `Overlay` (40) < Modal `Modal` (50);
  `Layer::Popover` (60) stays reserved for anchored popovers.
- Added token-driven surface elevation: `Elevation` (Dock, Raised,
  Flyout, Panel, Modal), `ElevationProfile`, `Tokens::elevations`
  (`ElevationTokens` / `ElevationSpec`), the animated
  `ElevationTransition`, and `GlassSurface::elevation`,
  `GlassSurface::transition` and `GlassSurface::reduced_transparency`.
  `Tokens` gains the public `elevations` field; code that builds
  `Tokens` with a struct literal needs `..Tokens::default()`.
- `Select`, `Combobox` and `MultiSelect` popups are virtualized
  through GPUI `uniform_list`: an open panel builds only the rows in
  view (plus the measured row, no extra overscan) and scrolls to the
  keyboard highlight when it moves.
  - Every row now takes the first option row's height: long labels
    are ellipsized instead of wrapping, and `item_renderer` content
    must be uniform in height.
  - Off-screen options are no longer in the accessibility tree; each
    panel is a `ListBox` node reporting the total option count.
  - `Select::empty_text` / `MultiSelect::empty_text` (default
    "No options"); Escape now closes an empty `Select`.
  - `Combobox` arrow keys start from the highlight the panel shows
    (the selected option when no explicit highlight is set).
  - Showcase: a 5,000-entry demo on the Select page.

## 1.1.0 - 2026-12-12

### GPUI 0.3.0 migration (vendored core + Windows siblings)

- Migrated the GPUI pin from `=0.2.2` to `=0.3.0` (rustc 1.100.1,
  edition 2024). The platform-agnostic 0.3.0 core is vendored at
  `vendor/gpui` with the Windows siblings, unified via
  `[patch.crates-io]`; PlainUI patches remain separate `gpui-patch:`
  commits (inventory in `vendor/gpui/README-PLAINUI.md`). 0.3.0 brings
  natively what was `main`-only before: springs, `container_query`,
  `App::reduce_motion`, AccessKit roles, focus-visible and
  `gpui_platform`. All PlainUI capabilities are preserved; the public
  API moved to 0.3.0 idioms (`gpui_platform::application()`,
  `TaskExt::detach_and_log_err`, `FocusHandle::focus(window, cx)`, …).
- Bidi/RTL is native on 0.3.0 (Windows, DirectWrite); base direction
  stays content-derived. macOS/Linux unverified.

### Post-migration roadmap rounds

- DataGrid keyboard sort cursor: Left/Right move a sort cursor
  over the sortable columns in display order (wrapping at both
  ends); Enter/Space sorts by the focused column with
  header-click semantics (uncontrolled handle write + `on_sort`);
  the focused header shows an inset focus ring and a "Sort
  focus" accessibility description.
- Direction-aware `start` text alignment for RTL paragraphs:
  the editable family (TextInput/Textarea/SelectableText —
  per-line paragraph direction resolved through the
  display->source index map; caret/selection/IME geometry
  follows the shifted line origin) and RichText (right-anchored
  default when the resolved direction is RTL and no explicit
  `text_align` is set). `SelectableTextState` gained
  `paragraph_direction` / `set_paragraph_direction` /
  `resolved_direction`.

### Repository & source reorganisation (Faz 0 redo, post-1.0.0)

- Library modules grouped by responsibility (`core`, `headless`,
  `layout_engine`, `text`, `graphics`, `state`, `app`, `platform`,
  `data`, single-engine directories) and components grouped
  (`actions`, `forms`, `display`, `navigation`,
  `overlay_components`, `data`); all historical public paths
  preserved via re-export shims — no API break.
- Oversized engine/component files split into logical submodules;
  duplicate `path_key` consolidated; Showcase split into thin
  `main.rs` + `app.rs` + categorised `pages/`.
- Restored verbatim heroicons/radix license texts; icon generator
  now fails loudly instead of writing empty licenses; completed
  `.gitignore`; fixed stale paths/links in public docs and the
  Pages generator. See `ROADMAP.md` (Phase 0 redo) for details.
- Markdown organised by responsibility: project files stay at the
  repository root; topic guides moved from duplicated root copies
  to canonical `docs/<category>/` folders (`foundation`, `layout`,
  `components`, `engines`, `data-text`, `app-platform`, `recipes`);
  internal documents grouped under ``. Pages links, component metadata
  paths and internal references updated; link audit clean.

## 1.0.0 — 2026-12-08

First API-stabilized release. The complete roadmap (items 1–27)
is delivered except documented platform-bound limits: items 4/5
remainders are GPUI-boundary behaviors (full bidi embedding,
menu navigation internals), item 22 (Linux/macOS bridges)
remains MetadataOnly pending verification hosts, and the full
UIA Grid pattern / Blade capture parity are foundation-only.
See `ROADMAP.md` for per-item delivery notes.

### Documentation site preparation

- Prepared local GitHub Pages sources under `docs/`: landing
  page, generated component index (from the metadata
  registry), shared stylesheet, deployment/honesty README,
  and `scripts/generate_pages.py` (owner-run regeneration +
  drift check). No remote, push or deployment was performed;
  publication remains an explicit owner gate.

### Recipes & Composition Gallery

- Showcase Recipes Gallery page with live public-API
  compositions: Color Picker, Gradient Editor, Glass Editor,
  Easing Editor, Shadow Editor, Theme Builder (scoped
  previews) and a Floating Dock — editors, not core
  components. Root `RECIPES.md` documents each recipe, its
  inputs, accessibility notes and honest limits (radial
  menu/node-editor recorded as candidates, not faked).

### Visual Refinement

- Token-consistency pass: `CodeBlock`/`Callout` corner radii
  resolve via radius tokens; `DataGrid` gained config-level
  motion/effect wrapping matching the other components;
  focus-visible rings audited present on all new interactive
  components; new surfaces style through semantic
  colors/tokens throughout (documented constants only for
  the drag ghost chip).

### Multi-Design Systems

- New `design_systems` module: seven built-in design-system
  presets (Plain Modern, Material, Fluent, Cupertino,
  Minimal, Retro, Headless) as token/theme/bundled-config
  packages — accent recoloring, density, radius scaling,
  typography tokens, button-radius defaults — via
  `DesignSystem::preset`/`preset_dark`/`preset_named`/
  `all_presets`, applied scoped or installed globally. No
  per-system behaviour forks. See `DESIGN_SYSTEMS.md`.

### Developer Experience & DevTools

- New `devtools` module: `diagnostics_lines` snapshots
  (platform facts, window-scoped renderer capabilities,
  estimated resource usage, registry counts), bounded
  `measure`/`perf_samples` wall-clock sampling (128-sample
  ring), `tree_summary`/`tree_node_count`,
  `metadata_lines`, plus `DiagnosticsPanel` and
  `AccessibilityTreeView` inspector components. Showcase
  DevTools page and `examples/devtools.rs`. See `DEVTOOLS.md`.
- `resource_diagnostics` fx byte estimate corrected to the
  2-level × (capture+blur) target count (4 targets).

### Assets, Fonts & i18n

- New `assets` module: `EmbeddedAssets`, `MemoryAssets`,
  traversal-guarded `DirectoryAssets`, and first-match
  `ChainedAssets` GPUI `AssetSource` implementations.
- New `fonts` module: `FontStack` (family + fallbacks applied
  to text styles, derived from typography tokens), runtime
  font registration from bytes, and family discovery helpers.
- New `i18n` module: locale parsing/fallback chains,
  `StringTable` with placeholder interpolation and
  `_one`/`_other` plurals, reactive `Translator`, and locale
  number grouping. See `ASSETS.md`.

### Native Canvas & Vector Graphics

- New `canvas` module: `CanvasView` paint-callback canvas,
  `CanvasPainter` local-coordinate helpers (rects, circles,
  arcs, polylines, dots, path fill/stroke) and `VectorPath`
  builder (move/line/quad/cubic/arc/close + rect/polyline/
  circle constructors) on GPUI's native canvas/path APIs.
  See `CANVAS.md`.

### Advanced Text & Content

- New `richtext` module: `RichText` styled-span paragraphs
  (GPUI `StyledText` highlights with theme-resolved span
  styles), `measure_text` single-line measurement helper,
  `TextLink` (click/keyboard/semantic activation),
  `CodeBlock` (language label, line numbers, copy button),
  and `Callout` variants. See `RICHTEXT.md`.

### Charts & Visualization

- New `charts` module: bar/line/area/pie `Chart` painted on
  GPUI canvas (`paint_path`/`paint_quad`) with div axis tick
  labels, category labels and legends, theme semantic color
  cycle, empty-data handling, and accessible data summaries;
  pure `LinearScale`/`nice_ticks` scale math exported for
  custom renderers. See `CHARTS.md`.

### Virtualization & Data

- New `virtualization` module: headless `FixedWindow` /
  `VariableWindow` windowing math (measured prefix-sum cache,
  binary-search indexing, visible ranges with overdraw) and
  `VirtualList` / `VariableVirtualList` components wrapping
  GPUI's `uniform_list`/`list` primitives with programmatic
  scroll helpers.
- New `DataGrid` component: virtualized uniform rows,
  sortable headers with owner sort state (`sort_rows`
  helper), custom cell renderer, single-row selection by
  mouse/keyboard/semantic Select, and Grid/GridRow/GridCell
  accessibility roles (new `SemanticRole` variants, UIA
  control types 50029/50028, grid indices on every node).
  See `VIRTUALIZATION.md`.

### Drag & Drop

- New `dragdrop` module: `DragSession<T>` (reactive payload +
  hover signals), `DragSource<T>` (typed payloads, text/view/
  closure ghosts, Pointer Capture Engine ownership) and
  `DropTarget<T>` (type+predicate `can_drop` gating,
  session-driven hover highlighting, drop handlers) on GPUI's
  native drag sessions, plus `cancel_drag`. See `DRAGDROP.md`.

### Application Shell

- New `shell` module: `ShellConfig` → `WindowOptions`
  mapping with `open_shell_window`/`close_window` helpers;
  data-driven `MenuBar`/`MenuDef`/`MenuItemDef` composing the
  shared dropdown menus with live command-registry
  enablement and shortcut hints (direct handlers and nested
  submenus supported); `PlatformInfo` capability snapshots
  (OS/arch, reduced motion, high contrast, renderer facts)
  with `about_lines()`. See `SHELL.md`.

### Routing & Persistence

- New `routing` module: `match_route` pattern matching
  (`:param` captures, trailing `*`, query parsing, percent
  decoding) and a history `Router` (navigate/back/forward/
  replace, guards) publishing the current path as a signal.
- New `persistence` module: `PersistStore` string-store
  contract with `MemoryStore` and atomic `FileStore`
  implementations, `persist_signal`/`persist_router` bindings
  (load-on-bind, save-on-change, retained last error),
  explicit-codec typed helpers and feature-gated TOML
  serialization helpers. See `ROUTING.md`.

### Command Engine

- New `command` module: `CommandRegistry` (scoped + global
  instances, upsert registration, typed dispatch errors,
  runtime enablement), single GPUI payload action
  `InvokePlainUiCommand` for dynamic keybindings with
  validated `bind_keys` (invalid specs are skipped, not
  panics), `install_global_listener`, `command_button` with
  semantic-action dispatch, fuzzy palette `query()`, and TOML
  `[commands.<id>]` metadata overrides (dotted ids supported).
  See `COMMAND.md`.

### Reactive State & Forms

- New `reactive` module: `Signal<T>` (bounded droppable
  subscriptions, `set`/`set_if_changed`), push-derived signals
  with lifetime-correct forwarding subscriptions, `batch()`
  notification coalescing, `bind_view` view binding and
  `setter_for` handler adapter.
- New `forms` module: `FormField<T>` (signal-backed value,
  touched state, named validators computed on demand, parse
  errors, reset), built-in validators
  (`required_validator`, `min_length_validator`,
  `range_validator`), text-input two-way binding
  (`text_on_change` + `bind_text_input`), and `Form`
  aggregation (`errors`/`is_valid`/`validate_all`/`reset`/
  `submit`). Showcase Reactive State & Forms page; see
  `REACTIVE.md`.

### Components (roadmap item 8, in progress)

- Slider gained vertical orientation (`.orientation(..)`,
  `SliderConfig::orientation`, TOML
  `components.slider.orientation`): upward fill, axis-aware
  pointer/drag/thumb hit-testing, same keyboard/semantic contract.
- New `Collapsible` and `Accordion` components on the shared
  `ExpandableBehavior` (ghost header button + chevron,
  controlled/uncontrolled handles, single/multiple accordion
  modes, semantic Expand/Collapse/Invoke, TOML
  `components.collapsible` / `components.accordion` defaults,
  metadata entries, Showcase Accordion page).
- New `COMPONENTS.md` documentation.
- New `ListBox` component (SelectionBehavior; single selection
  follows focus, multiple toggles with Space, typeahead,
  per-row semantic selection, `ListBoxHandle` uncontrolled state).
- New `NumberInput` entity component (text field + steppers on
  `RangeBehavior`: typed commits are range/step-normalized,
  invalid text never commits, captured Up/Down stepping,
  semantic SetValue/Increment/Decrement). `TextInputState`
  gained `set_placeholder(..)`.

### Glass Engine

- New `glass` module: optical glass materials
  (Liquid/Frosted/Clear/Acrylic/Smoked/Prismatic + custom) on
  the fx backdrop custom-shader path — multi-tap backdrop blur,
  SDF edge refraction, chromatic aberration, saturation/
  contrast grading, tint, grain, Fresnel edge light,
  specular/sheen, thickness occlusion; quality tiers;
  reduced-transparency opaque resolves; TOML `[glass.*]`
  presets; `.glass(..)` / `.glass_preset(..)` attachment;
  animated materials via `lerp`. Capability-honest degradation
  (DirectX optics / Blade fx blur / Metal tint). Showcase
  Glass Engine page. Upstream OpenTaskbar audit recorded in
  `GLASS.md` (MIT, design language only, no code copied).
- Legacy `GlassConfig::saturation` now actually renders (fx
  colour filter); stale glass capability docs corrected.

### GPU closure

- Vendor: fixed W3C Color/Luminosity blend-mode formulas
  (modes 14/15 were identical).
- Vendor: depth-indexed (2-level) fx capture/blur targets —
  nested captures no longer clear the outer target; parent
  render-target restore fixes; sprite-SRV hazard unbinds;
  separable blur now rasterizes only a viewport clamped to the
  tapped region instead of the whole window.
- Advanced gradients with non-default interpolation/hue
  settings now take the texture rasterizer path that honours
  them (`AdvancedGradientConfig::gpu_exact()`), instead of
  silently using the GPU shader's OKLCH interpolation.
- `EffectConfig` gained per-edge border widths
  (`border_widths(..)`, TOML `border_width_top/right/bottom/left`).
- Gradient meshes now rasterize only their ≤9x9 control colours;
  bilinear interpolation between control points is GPU texture
  filtering.

### Repository organization

- Internal technical documents (architecture, policies, capability
  research, coverage matrices) moved from the repository root to the
  local, gitignored `` directory. Public documentation,
  the Rust doc comments, `README.md`, `AGENTS.md`, `ROADMAP.md`,
  `CONTRIBUTING.md`, `LICENSE`, and third-party notices stay
  tracked at the root; references to moved documents were updated.

### Delivered foundation (see `ROADMAP.md` items 1–6)

- Design system: OKLCH colour system, tokens, semantic colours,
  theme engine, unified const `Style` bags, and `plainui.toml`
  configuration.
- Core components on shared headless behaviours, the shared
  overlay engine (Popover, menus, Dialog, Drawer, Toast, HoverCard,
  Tooltip, Select), the Semantic Action Engine, and the Pointer
  Capture Engine.
- Accessibility Engine with a Windows UI Automation bridge
  (other platforms metadata-only).
- Nine optional built-in icon packs behind Cargo features.
- CSS/layout/typography completion on GPUI/Taffy (positioning,
  stacking, container/viewport units, grid/flex completion,
  conditional styles, observers).
- Motion and Effects engines; the vendored-GPUI DirectX fx
  capture/composite renderer (procedural GPU gradients, masks,
  blend modes, custom shaders, refraction) with capability-gated
  fallbacks on other platforms.
- Native showcase gallery at `crates/showcase`, packaged locally
  under `dist/showcase/` (gitignored build output).
