# PlainUI Roadmap

> Phase 0 is complete with this foundation. Every later phase starts only
> after the previous phase's exit criteria are met and reviewed. Phases are
> ordered by dependency (tokens before components, primitives before
> effects), not by visual appeal. No calendar dates are promised; order and
> exit criteria are the commitment.

## Current main roadmap (2026 consolidation)

The list below is the current product plan. The historical phase
sections follow unchanged as the delivery record. Status words:
**delivered** = implemented and compile-verified in this repository
(runtime behaviour is owner-verified manually — agents never run
tests, benchmarks or the showcase); **planned** = not started.

1. **Foundation & Core** — ✅ delivered (Phases 0–2, 6 below).
2. **Core Architecture & Accessibility Closure** — ✅ delivered:
   shared overlay layer incl. Select, structural identity, custom
   variants (visual + typed structural/behavioral, `extends`),
   transformed text/IME, spatial navigation, hover intent, drawer
   gestures, **Unified Semantic Action Engine**
   (`SEMANTIC_ACTIONS.md`), **Pointer Capture Engine**
   (`POINTER_CAPTURE.md`), Windows UIA finalization (direct
   semantic-action patterns; Text/Scroll/Selection patterns;
   runtime ids; bounding-rectangle property; snapshot-diff
   events; Grid/Table accessibility *foundation* only).
3. **Built-in Icon Packs & Unified Icon API** — ✅ delivered:
   nine pinned packs behind independent Cargo features, typed
   consts, pack styles, `svg!` macro, semantic mapping + TOML
   `[icons]` (`ICONS.md`, `THIRD_PARTY_ICONS.md`).
4. CSS & Utility Feature Completion — 🚧 in progress (parent
   phase NOT complete). Delivered so far: typed lengths
   (px/percent/rem/explicit-auto), logical properties, visibility
   modes, insets/positioning, flex completion (wrap-reverse,
   baseline, PlainUI-level `child_ordered`), grid named areas
   (validated, translated to GPUI lines, responsive), typography
   fields (white-space/clamp/overflow/transform/indent),
   user-select gating, group/data conditional styles
   (`StyleScope`), scroll snap + smooth-scroll driver,
   resize/visibility observers, TOML keys + grid/scroll presets,
   Showcase Utilities page, `.dev/docs/research/CSS_COVERAGE.md` / `UTILITIES.md` /
   `LAYOUT.md`.
   **Native Layout Engine Completion subpackage — ✅
   implementation-complete (compile-verified):** real fixed &
   sticky positioning (`POSITIONING.md`), z-index & stacking
   contexts with a shared layer policy (`STACKING.md`),
   viewport units and container units, intrinsic sizing via
   measured roots, LTR/RTL logical-property completion, grid
   dense-flow audit (Taffy-native, already mapped), and the
   flex/grid coverage audit (matrix in `.dev/docs/research/CSS_COVERAGE.md`).
   **Typography Completion, Interaction & Conditional Styles,
   and Native Layout Follow-up subpackages — ✅
   implementation-complete (compile-verified):** letter/word
   spacing in shaping, whitespace modes (pre/pre-wrap/pre-line/
   break-spaces with collapse), decoration completion
   (overline, line kinds), font-fallback exposure, text shadow,
   inline content layout (`Inline`), independent
   paint/hit/focus/a11y ordering, negative-z semantics, cqi/cqb,
   first-frame container resolution for definite containers,
   raw-GPUI + viewport sticky contexts, raw intrinsic sizing,
   grid `justify-items` + RTL grid, real pointer-events-none,
   peer/structural/combined conditions, focus-within, style
   unset/inheritance contract, scroll padding/margin/overscroll,
   scroll-linked motion, observer clipping/lifecycle — see
   `TYPOGRAPHY.md`, `CONDITIONAL_STYLES.md`, `.dev/docs/research/CSS_COVERAGE.md`.
   Remaining parent-phase work: bidi base-direction
   override (GPUI 0.3.0 shapes bidi runs natively on
   Windows, verified in source; direction stays
   content-derived with no `SetReadingDirection`
   exposure, and macOS/Linux remain unverified), GPUI-text
   collapsing-mode selection index deviation (documented),
   elastic overscroll (not a Windows behaviour). (Standard-
   component migration to shared behaviours landed in item
   5's finalization subpackage below.)
5. Headless UI & Component Composition — 🚧 in progress (parent
   phase NOT complete). Delivered so far: shared
   pressable/toggleable/selectable state machines
   (`PressableState`, `ToggleableState`, `SelectableState`),
   `InteractionHandlers`, slots, `StyleScope` conditions, a
   static component metadata registry (`metadata` module),
   `DesignSystem` theme bundles, and Showcase Compositions
   examples.
   **Headless Completion subpackage — ✅ implementation-complete
   (compile-verified):** full behaviour contract
   (`ToggleBehavior`, `ExpandableBehavior`, `RangeBehavior`,
   `SelectionBehavior` with typeahead/multi, `PressableBehavior`
   with loading, `OverlayTriggerBehavior`, `EditableConfig`
   over `TextInputState`), controlled/uncontrolled semantics
   unified across behaviours, semantic-action handling on every
   behaviour, typed context propagation (`context` module),
   slot state factories + `SlotContext`, expanded metadata
   (category/description/slots/headless per component), scoped
   design-system config, and composition examples proving
   custom toggle/selection/expandable/range built purely from
   behaviours (`HEADLESS.md`).
   **Headless Integration & Core Architecture Finalization
   subpackage — ✅ implementation-complete (compile-verified):**
   standard components migrated onto the shared behaviours as
   the single authoritative state (public APIs preserved):
   Checkbox/Switch/ToggleButton → `ToggleBehavior`; Button
   core → `PressableBehavior` gating; Slider/ProgressBar →
   `RangeBehavior`; Radio/Tabs/Select → `SelectionBehavior`
   (roving/typeahead); Select/SplitButton + overlay semantic
   paths → `OverlayTriggerBehavior`/`ExpandableBehavior`;
   independent `TextEditingEngine` extracted from
   TextInput/Textarea (+ SelectableText) and
   `TextIndexMap` source-to-rendered mapping wired into
   mouse/IME/UIA; automatic peer publishing (`.peer_id(..)`)
   on the standard component set with generation-swept peer
   lifecycle and change-driven invalidation; `Inline`
   shaped-token cache; container `known_size` first-frame
   resolution (explicit + min==max derivation); negative-z
   paint-behind-parent-background completion (vendored
   split-phase paint); `DesignSystem` presentation layer
   (name, palette/typography presets, config-preserving
   derivations); TOML `[styles.*.conditions.*]` typed
   peer/structural conditions + `[behaviors.*]` validated
   presets (`BehaviorPreset`); metadata completion
   (ButtonGroup/SplitButton, honest headless flags);
   Showcase peer-styling + preset-driven demos.
   **CSS & Headless Definitive Closure subpackage — ✅
   implementation-complete (compile-verified):** structural
   variants (Button icon placement/alignment, Checkbox/Switch
   label placement, Tabs orientation) and behavioural variants
   (loading activation, tri-state/read-only policies, selection
   wrap/typeahead, slider drag policy) wired through the
   shared behaviours; `[variants.button.*.structure/.behavior]`
   TOML + named variant builders; `.behavior_preset(..)` on
   standard components; DropdownMenu/ContextMenu roots on the
   shared trigger contract (layer keeps live open state);
   Toast audited as manager-owned queue (trigger behaviour
   N/A) with semantic dismiss; headless-editable public APIs
   (`TextEditingEngine` marking/selection, public
   `wrap_lines`/`PaintLine`) proven by a showcase custom
   editor; `TextIndexMap` extended with whitespace-collapse,
   case-transform, and ellipsis mapping wired into
   TextInput/SelectableText display+selection paths;
   parent-constrained auto containers resolve first-frame via
   measured layout (true circular cases keep previous-frame
   fallback, documented); negative-z regression audit (no
   change needed); Inline cache key completed with font
   fallbacks/features; metadata `variants` +
   `semantic_actions` descriptors; component coverage matrix
   in `HEADLESS.md`/`CUSTOM_VARIANTS.md`.
   Remaining: menu item navigation internals staying
   layer-owned by design. (Slider vertical orientation
   delivered with item 8 below.)
   Specialized designs remain
   Recipes built from these primitives (`.dev/docs/policies/COMPOSITION.md` /
   `.dev/docs/roadmaps/RECIPES_ROADMAP.md`), not core components.
6. **Advanced GPU Graphics — ✅ implementation-complete
   (compile-verified).** Multi-texture/multi-sampler custom
   shaders (`t2..t4`/`s1..s3`, back-compat), typed uniforms +
   reusable `ShaderMaterial`/instances with named parameter
   blocks, CSS blend modes + isolation groups on the fx
   capture path, alpha/gradient/image masks via a built-in
   mask shader, gradient interpolation modes + hue policies
   and bounded mesh-gradient foundation, device-loss cache
   hardening with generation/feature-level/adapter capability
   APIs, `[graphics]`/`[samplers.*]`/`[materials.*]` TOML
   presets with memory budgets, resource diagnostics
   (estimates), and a Showcase GPU Playground. Remaining by
   design: blend modes are content-capture-path only,
   gradient interpolation modes apply to the CPU rasterizer
   (GPU gradient shader stays OKLCH), no dirty-region
   rendering (GPUI full-frame present), DirectX-only shader/
   blend paths (capability-gated elsewhere). See
   `.dev/docs/architecture/GPU_ARCHITECTURE.md`.
   **GPU closure follow-up — ✅ implementation-complete
   (compile-verified):** W3C Color/Luminosity blend formulas
   fixed in the vendor HLSL; depth-indexed (2-level) fx capture
   targets so nested captures no longer clear the outer target,
   parent-target restore, sprite-SRV hazard unbinds, and
   region-clamped separable blur viewports (vendor patches);
   non-default gradient interpolation/hue settings route to the
   honoring texture rasterizer instead of silently using the
   GPU shader's OKLCH (`gpu_exact()`); per-edge border widths on
   both effect paths + TOML; gradient meshes rasterize only
   their ≤9x9 control colours with GPU bilinear filtering.
   Remaining by design: capture nesting deeper than 2 aliases
   the deepest level, no cross-frame capture retention or
   dirty-region rendering (GPUI full-frame present), Blade
   blend modes composite as normal.
7. **Independent Glass Engine — ✅ implementation-complete
   (compile-verified).** OpenTaskbar upstream audit done first
   (MIT, pinned `v0.3.5-stable` @ `c061e77`; OS-acrylic +
   Direct2D bevel/sheen design language only, no code copied —
   see `GLASS.md` §Provenance). `glass` module: Liquid/Frosted/
   Clear/Acrylic/Smoked/Prismatic presets + custom materials on
   the fx backdrop custom-shader path — multi-tap blur, SDF edge
   refraction, chromatic aberration, saturation/contrast, tint,
   grain, Fresnel edge light, specular/sheen, thickness AO —
   never a blur+opacity fake. Capability-honest degradation
   (DirectX optics / Blade fx blur / Metal tint), reduced-
   transparency resolves, TOML `[glass.*]`, animated materials
   via `lerp`, Showcase Glass Engine page. Remaining by design:
   pointer-responsive reflections are recipe-level (animated
   `specular_dir`), contrast grading is fixed (not luminance-
   adaptive), OS window backdrops stay separate. See `GLASS.md`
   and `.dev/docs/roadmaps/GLASS_ROADMAP.md`.
8. General-purpose Component Collection — ✅
   implementation-complete (compile-verified): **vertical
   Slider** (orientation-aware paint/pointer/keyboard, TOML
   `components.slider.orientation`), **Collapsible** and
   **Accordion** (single/multiple, controlled + uncontrolled
   handles, ExpandableBehavior + semantic Expand/Collapse),
   **ListBox** (SelectionBehavior, single/multiple, typeahead,
   per-row semantic selection), and **NumberInput** (entity on
   TextInputState + RangeBehavior, steppers, captured Up/Down,
   invalid-text contract). All metadata-registered with
   Showcase pages — see `COMPONENTS.md`. Composition-first
   stands: specialized editors are Recipes, not core components
   (`.dev/docs/policies/COMPOSITION.md`, `.dev/docs/roadmaps/RECIPES_ROADMAP.md`).
9. **Reactive State & Form Engine — ✅ implementation-complete
   (compile-verified).** `reactive` module: `Signal<T>` with
   bounded droppable subscriptions, push-derived signals with
   lifetime-correct forwarding, `batch()` notification
   coalescing, `bind_view`/`setter_for` GPUI adapters.
   `forms` module: `FormField<T>` (signal-backed, touched,
   named validators computed on demand, parse-error channel),
   text-input two-way binding, `Form` aggregation with
   validate-all/errors/reset/submit. Showcase Reactive page —
   see `REACTIVE.md`.
10. **Command & Interaction Engine — ✅ implementation-complete
    (compile-verified).** `command` module: scoped/global
    `CommandRegistry` (upsert registration, typed
    `CommandError`s, runtime enablement), one GPUI payload
    action (`InvokePlainUiCommand`) for all dynamic
    keybindings with validated `bind_keys`, global action
    listener, `command_button` with semantic Invoke dispatch,
    fuzzy palette `query()`, TOML `[commands.<id>]` overrides
    (dotted ids supported). See `COMMAND.md`.
11. **Application Shell & Native Platform — ✅
    implementation-complete (compile-verified).** `shell`
    module: `ShellConfig` → `WindowOptions` mapping +
    `open_shell_window`/`close_window` helpers, data-driven
    `MenuBar`/`MenuDef`/`MenuItemDef` composing the shared
    dropdown menus with live registry enablement/shortcut
    hints (submenus included), and `PlatformInfo` capability
    snapshots (OS/arch, reduced-motion, high-contrast,
    renderer facts). See `SHELL.md`. Native tray/OS-menu
    integration beyond GPUI remains future work (documented
    there, not faked).
12. **Routing & Persistence — ✅ implementation-complete
    (compile-verified).** `routing`: pattern matching
    (`:param`, `*`, query parsing, percent decoding) + history
    `Router` (back/forward/replace, guards) publishing the
    current path as a signal. `persistence`: `PersistStore`
    contract with `MemoryStore` and atomic `FileStore`,
    `persist_signal`/`persist_router` bindings with retained
    errors, codec-closure typed helpers + feature-gated TOML
    helpers. See `ROUTING.md`.
13. **Drag & Drop Engine — ✅ implementation-complete
    (compile-verified).** `dragdrop` module: `DragSession<T>`
    (reactive payload/hover signals), `DragSource<T>` (typed
    payload, text/view/fn ghosts, Pointer Capture ownership),
    `DropTarget<T>` (`can_drop` type+predicate gating,
    session-driven hover highlight, drop handlers) on GPUI's
    native drag sessions. See `DRAGDROP.md`. Keyboard drag
    equivalents remain recipe-level (no GPUI support in 0.3.0,
    documented).
14. **Virtualization & Data Engine — ✅ implementation-complete
    (compile-verified).** `virtualization` module: headless
    `FixedWindow`/`VariableWindow` windowing math (measured
    prefix cache, binary-search indexing) plus `VirtualList`
    (GPUI `uniform_list`) and `VariableVirtualList` (GPUI
    `list` + owned `ListState`) components with programmatic
    scroll helpers. See `VIRTUALIZATION.md`.
15. **Advanced Data Components — ✅ implementation-complete
    (compile-verified).** `DataGrid`: sortable headers (owner
    sort state + `sort_rows` helper, plus a keyboard sort
    cursor: Left/Right + Enter/Space), custom cell renderer,
    single-row selection via mouse/keyboard/semantic Select,
    virtualized uniform rows, and Grid/GridRow/GridCell
    accessibility roles (new `SemanticRole` variants with UIA
    control-type mapping 50029/50028; grid indices emitted on
    every node — the vendored provider implements the full
    UIA Grid *pattern*: `IGridProvider` row/column counts and
    `IGridItemProvider` row/column/span topology). See
    `VIRTUALIZATION.md`.
16. **Chart & Visualization Engine — ✅ implementation-complete
    (compile-verified).** `charts` module: bar/line/area/pie
    `Chart` on GPUI canvas (`paint_path`/`paint_quad`), div
    axis/legend labels, theme semantic color cycle, pure
    `LinearScale`/`nice_ticks` scale math. Hover/keyboard chart
    interaction is documented future work (not faked). See
    `CHARTS.md`.
17. **Advanced Text & Content Engine — ✅
    implementation-complete (compile-verified).** `richtext`
    module: `RichText` styled-span paragraphs on GPUI
    `StyledText` highlights (color/weight/italic/background/
    decorations; size is paragraph-level per GPUI contract),
    `measure_text` single-line measurement, `TextLink`
    (click/keyboard/semantic activation), `CodeBlock`
    (language label, line numbers, copy-to-clipboard), and
    `Callout` variants. No markdown parsing (policy) — spans
    are built in Rust. See `RICHTEXT.md`.
18. **Native Canvas & Vector Graphics — ✅
    implementation-complete (compile-verified).** `canvas`
    module: `CanvasView` paint-callback canvas (real bounds in
    prepaint/paint), `CanvasPainter` local-coordinate helpers
    (rects, circles, arcs, polylines, dots), and `VectorPath`
    (`move_to`/`line_to`/`quad_to`/`cubic_to`/`arc_to`/`close`
    + rect/polyline/circle constructors) on GPUI
    `paint_path`/`paint_quad`. See `CANVAS.md`.
19. **Assets, Fonts & Internationalization — ✅
    implementation-complete (compile-verified).** `assets`:
    Embedded/Memory/Directory (traversal-guarded)/Chained
    `AssetSource` implementations. `fonts`: `FontStack`
    (family+fallbacks onto `TextStyle`, from typography
    tokens), runtime registration from bytes via GPUI text
    system, family discovery. `i18n`: locale parsing +
    fallback chains, `StringTable` with `{placeholder}`
    interpolation and `_one`/`_other` plurals, reactive
    `Translator`, locale number grouping. See `ASSETS.md`.
20. **Developer Experience & DevTools — ✅
    implementation-complete (compile-verified).** `devtools`
    module: `diagnostics_lines` snapshots (platform facts,
    window-scoped renderer capabilities, estimated resources,
    registry counts, recent samples), `measure`/`perf_samples`
    bounded (128) wall-clock sampling, `tree_summary`/
    `tree_node_count`, `metadata_lines` browser snapshot over
    the shared metadata registry, plus `DiagnosticsPanel` and
    `AccessibilityTreeView` inspector components. Showcase
    DevTools page + `examples/devtools.rs`. See `DEVTOOLS.md`.
21. **Windows Functional Stabilization — ✅
    implementation-complete (compile-verified; runtime checks
    owner-run).** Source audit: no TODO/stubs/panic paths in
    library sources (guarded expects converted to flow
    control), panic-free Win32 settings queries (reduced
    motion/high contrast), fx estimate corrected to 4
    targets, DPI-consistent fx scaling verified in source.
    Full owner runtime checklist (DPI scaling, device loss,
    UIA patterns on new components, OS toggles) recorded in
    `.dev/audits/WINDOWS_STABILIZATION.md`.
22. Linux & macOS GPUI Support — 🚧 **blocked on verification
    hosts (documented, not faked).** Bridges remain
    `MetadataOnly`; Blade fx is source-reviewed with known
    gaps (single capture target: nested captures alias; blend
    codes composite as normal; custom shaders absent). Entry
    conditions recorded in `.dev/docs/research/PLATFORM_SUPPORT.md`:
    a Linux/macOS host that compiles `--locked --all-targets`
    and runs the showcase, then Blade capture-level parity +
    WGSL blend modes land against that verified baseline.
    No blind cross-platform code is written from the Windows
    host.
23. **Multi-Design System Implementation — ✅
    implementation-complete (compile-verified).** `design_systems`
    module: seven built-in presets (Plain Modern, Material,
    Fluent, Cupertino, Minimal, Retro, Headless) as
    token/theme/bundled-config packages over the shared
    engines — accent recoloring, density, radius scaling,
    typography tokens, button radius defaults — with
    `DesignSystem::preset`/`preset_dark`/`preset_named`/
    `all_presets` and scoped application. Community systems
    use the same public extension points. See `DESIGN_SYSTEMS.md`.
24. **Complete Visual Refinement — ✅ implementation-complete
    (compile-verified; visual runtime owner-verified).**
    Token-consistency pass over the new surfaces: CodeBlock/
    Callout radii now resolve via radius tokens (accent-bar
    micro-radius intentionally stays literal), DataGrid gained
    config-level motion/effect wrapping like every other
    component, focus-visible rings verified present on all new
    interactive components (ListBox, DataGrid, TextLink,
    MenuBar triggers via Button), and all new components style
    exclusively through semantic colors/tokens (no hardcoded
    theme colors outside documented drag-ghost/chip constants).
    Deliberately kept last among functional work; further
    pixel tuning is owner review in the showcase.
25. **Recipes & Composition Gallery — ✅
    implementation-complete (compile-verified).** Delivered
    as public-API compositions in the Showcase Recipes
    Gallery (never core components): Color Picker, Gradient
    Editor, Glass Editor, Easing Editor, Shadow Editor,
    Theme Builder, and Floating Dock — all live-previewed
    from uncontrolled slider handles. Radial menu/node-editor
    recorded as designed candidates (not faked). See
    `RECIPES.md`.
26. **Native Showcase & GitHub Pages — ✅ sources prepared
    locally (compile-verified N/A — docs only; deployment is
    an owner gate).** `docs/` contains the static site
    (landing + generated component index from the metadata
    registry + shared stylesheet, minimal JS, light/dark),
    `scripts/generate_pages.py` regenerates the guide copies
    and component table from the single metadata source of
    truth (owner-run), and `docs/README.md` records the
    deployment procedure and honesty rules. No remote, push
    or Pages deployment was performed. The native Showcase
    remains the rendering reference. See `.dev/docs/roadmaps/DOCUMENTATION_ROADMAP.md`.
27. **API Stabilization & PlainUI v1.0 — ✅ delivered
    (workspace version 1.0.0, 2026-12-08).** Public API audited
    (prelude completeness, metadata registry parity, doc-link
    hygiene in new modules), crate version bumped to 1.0.0 with
    lockfile, README/lib status rewritten to the v1.0 reality,
    CHANGELOG carries the 1.0.0 record. Remaining documented
    limits (items 4/5 remainders, item 22 platform bridges,
    UIA Grid pattern) are explicit in their items above — v1.0
    freezes the API surface, not those future capabilities.
    crates.io publication remains a separate owner gate.
28. PlainUI Studio — separate future project (`.dev/docs/roadmaps/STUDIO_ROADMAP.md`),
    not part of the library.

Cross-cutting constraints for every item above: performance/memory
policy (`.dev/docs/policies/PERFORMANCE_POLICY.md`), minimum-dependency policy
(`.dev/docs/policies/DEPENDENCY_POLICY.md`), MIT + third-party attribution hygiene,
compile-only agent verification with owner-run manual checks, and
no GitHub Release/installer distribution (library-consumption model).

## Phase 0 — Project Foundation ✅

Scope: repository, workspace, research, and documentation only. No
components, colour palette, animation engine, or responsive engine.

- [x] GPUI research against source (pinned 0.2.2 **and** current `main`)
      recorded in `.dev/docs/research/GPUI_CAPABILITIES.md`, including
      layout, styling, rendering, text, events, focus, cursors, animation,
      selection, clipboard, responsive/container-query, and accessibility
      support — with “not found in inspected source” wording where a
      capability could not be verified.
- [x] Git repository on branch `main`; Cargo workspace with one library
      crate (`crates/plainui`); GPUI pinned exactly (`=0.2.2`), lockfile
      committed.
- [x] Shared workspace metadata, lints, rustfmt/Clippy/EditorConfig/
      `.gitignore`, and GitHub Actions (format, Clippy, check, test).
- [x] Minimal compilable library entry point (`pub use gpui` re-export)
      plus foundation tests and a GPUI-wiring smoke example.
- [x] Architecture, design principles, roadmap, contributing, and agent
      guidance documents.
- [x] `cargo fmt`, `cargo clippy`, `cargo check`, and `cargo test` pass on
      Windows/rustc 1.95.0; initial foundation commit created locally
      (no GitHub repository, no push).

**Exit criteria (met):** workspace builds green from a clean checkout with
`--locked`; docs describe the real state without claiming unimplemented
features. The licence decision was subsequently made by the owner: **MIT**
(`LICENSE` file and `license = "MIT"` metadata).

### Phase 0 redo — source architecture reorganisation ✅ (post-v1.0)

After v1.0, the whole repository and Rust source architecture was
reorganised by responsibility (single crate, public API preserved
via re-export shims; see `.dev/audits/FAZ0_REORG.md` for the full
record):

- Library top-level modules grouped under `core`, `headless`,
  `layout_engine`, `text`, `graphics`, `state`, `app`, `platform`,
  `data`, plus single-engine directories (`accessibility`, `motion`,
  `icons`, `glass`, `config`, `styling`); every historical
  `plainui::<leaf>` path still resolves.
- Components grouped under `actions`, `forms`, `display`,
  `navigation`, `overlay_components`, `data` (+ root
  `focus_watcher`); flat `components::*` re-exports and leaf paths
  preserved.
- Oversized files split into logical submodules (effects, layout,
  motion, responsive, interaction, accessibility, style, config,
  config_schema helpers, icons, button, text_input, scrollbar,
  overlays, overlay_layer, tooltip, select); `from_toml_str`
  orchestrator kept intact in `config/schema/mod.rs`.
- Duplicate `path_key` helpers (3 copies) consolidated into the
  single canonical `crate::lifecycle::path_key`.
- Showcase split: thin `main.rs` + `app.rs` + `custom_editor.rs` +
  categorised `pages/` (64 page functions, dispatch unchanged).
- Repo hygiene: restored verbatim heroicons/radix license texts and
  hardened the icon generator to fail loudly on missing licenses;
  `.gitignore` completed (generated Pages copies, Python/tooling
  noise, temp/backup files, nested `target/`); dead internal-doc
  links unwrapped in public docs; Pages generator no longer
  overwrites the hand-maintained `docs/README.md`.
- **Markdown organisation:** the six project files (`README.md`,
  `ROADMAP.md`, `CHANGELOG.md`, `AGENTS.md`, `CONTRIBUTING.md`,
  `MIGRATION.md`) stay at the repository root; the 36 topic guides
  now live canonically under `docs/<category>/` (`foundation`,
  `layout`, `components`, `engines`, `data-text`, `app-platform`,
  `recipes`) instead of duplicated root copies. Internal documents
  are grouped under `.dev/docs/<architecture|policies|research|
  roadmaps>/`. `scripts/generate_pages.py` treats the category
  folders as canonical sources, copies only the root project
  files into `docs/`, reports stale root copies as drift, and
  regenerates `docs/components.html` from path-bearing metadata
  entries (`components/...`, `data-text/...`). `docs/index.html`,
  `README.md`, component metadata and all `.dev/docs/...`
  references were updated to the new paths; the local-link audit
  over root + `docs/` + `.dev/` Markdown/HTML reports 0 broken
  targets.

**Verification (compile-only, Windows/rustc 1.95.0):**
`cargo fmt --all --check` ✅, `cargo check --locked --all-targets`
✅ (includes `plainui` lib test target compilation; tests
themselves not executed — owner-run), `cargo build --release
--locked -p plainui-showcase` ✅ (packaged exe refreshed at
`dist/showcase/PlainUI Showcase.exe`), `python
scripts/generate_pages.py --check` ✅ (exit 0, no drift — copies
regenerated after doc edits). Two split regressions were caught
by these checks and fixed before completion: icon pack module
paths after nesting (`icons/packs.rs` re-exports the names the
generated files reference via `super::`, cfg imports in
`core.rs`/`lookup.rs`) and split test-module imports
(`super::super::*` + explicit GPUI imports).

**Open decisions carried into Phase 1 (blockers, not Phase 0 work):**

1. **GPUI upgrade gate** — re-evaluate pinning GPUI `main` (or a newer
   release) once it builds with an acceptable toolchain; smoke-test the
   `gpui_platform` split, springs, container queries, reduced motion, and
    accessibility on Windows. *(Resolved 2026-12-12: migrated to
    `gpui = "=0.3.0"`, which carries springs, container queries, reduced
    motion, and AccessKit natively; the core is vendored at `vendor/gpui`
    with the Windows siblings. See `.dev/docs/research/GPUI_CAPABILITIES.md`
    §12 and `.dev/docs/research/GPUI_0_3_0_MIGRATION.md`.)*
2. **Public repository** — owner decision on GitHub organisation/name and
   only then: remote creation/push (explicitly forbidden in Phase 0; the
   repository is not shared publicly yet). Licence was decided by the
   owner after Phase 0: **MIT**.

## Phase 1 — Design System Foundation ✅

Goal: the minimum, real design-system core everything else composes on.
**Completed** (see the crate docs in `crates/plainui/src/`):

- [x] Original colour system: OKLCH authoring (conversion to/from GPUI
  `Rgba`/`Hsla`, HEX and OKLab), chroma-reduction gamut mapping, shared
  lightness ladder + chroma profile, 15 families × steps 50–950 (cool/
  warm/neutral neutrals + Scarlet…Bloom), black/white/transparent,
  custom families, compile-time palette constants with runtime-generation
  equivalence tests, opacity/mix/tint/shade/lighten/darken/saturate/
  desaturate/contrast helpers.
- [x] Design tokens: spacing/density, typography (sizes, weights, line
  heights, letter spacing — token only, upstream GPUI has no Styled setter),
  radii, border widths, shadows, opacity roles, icon/control sizing,
  layer convention, durations/delays/easing, breakpoints (pure
  evaluation), container sizes, cursor roles. All fields public defaults.
- [x] Semantic colours: 38 roles (`SemanticColor` + `SemanticColors`),
  light/dark built-ins with WCAG AA text-pair tests, hover/pressed as
  composite overlays, custom-role extension map.
- [x] Theme engine: light/dark/system (`App::window_appearance`), custom
  themes, `ThemeOverrides` inheritance for scoped/component-level use,
  accent + primary-family recolouring, density. Themes are plain data;
  the application owns storage/notify (one normal GPUI frame per change).
- [x] Styling bridge: tokens/themes → GPUI `Styled`/`StyleRefinement`
  (`TokenStyleExt`), leaving raw GPUI fully accessible via
  `plainui::gpui`. Conditional state *engines* (hover/focus-visible/…)
  remain later phases by design.
- [x] Cursor exposed faithfully over GPUI `CursorStyle`.
- [x] Native GPUI showcase (`crates/showcase`, non-published): Colors
  (click-to-copy), Semantic Colors, Typography, Spacing, Radius,
  Shadows, Themes (apply + accent switching), Tokens (live density/
  spacing). Verified: release build runs on Windows and closes cleanly.

Exit criteria (met): colour/token/theme logic covered by 34 unit tests
(+ gamut/contrast/round-trip invariants) and bridge behaviour verified
against real GPUI style structs; showcase renders token→style→pixels
end-to-end; no runtime parsing, no new dependencies (GPUI only).

## Phase 2 — Core components & component gallery (revised plan)

> **Plan change (owner directive):** the layout/responsive/grid/flex/
> container-query/utility/animation-engine work below is **deferred** and
> kept as later-phase tasks. Phase 2 instead builds the core UI components
> on the Phase 1 design system and redesigns the showcase into a sade,
> docs-style native component gallery (left navigation + search, per-
> component pages, light/dark). GPUI's own flex layout is used as the
> rendering mechanism; no flex/grid/responsive/container/utility/animation
> *engine* is built in this phase.

Goal: real, working, fully customisable components — Button family, Input,
Textarea, Label, Checkbox, Radio (+Group), Switch, Slider, Select, Badge,
Avatar, Card, Separator, Progress, Spinner, Skeleton, Tabs, Tooltip —
plus SelectableText, with variants/sizes/states, GPUI-native events,
controlled + uncontrolled patterns, keyboard/focus support, and a
redesigned showcase with a page per component and foundation pages kept.

**Completed** (exit criteria met):

- [x] All listed components implemented on the Phase 1 design system with
  shared cores (button family), visual/size/state variants, colour and
  GPUI-level overrides, disabled gating, and focus-handle keyboard support.
- [x] Input/Textarea: real editing (selection, clipboard, IME protocol,
  caret blink, undo/redo, password/readonly/disabled/validation);
  SelectableText with drag/double-click selection; Label (+required).
- [x] Input/Textarea extras: empty-input caret blink regression-tested;
  multiline inputs scroll long content (GPUI overflow + `ScrollHandle`)
  and keep the caret line visible; `Scrollbar`/`ScrollArea` components
  (drag/track-click, Auto/Always/Hidden visibility) on GPUI handles.
- [x] Developer-experience pass: `plainui::prelude`, label-only
  `Button::new` + `color_role`, uncontrolled `Checkbox`/`Switch`/
  `ToggleButton` handles, showcase migrated to the ergonomic API.
- [x] Unified styling engine (`style` module): const `Style` bags,
  palette `Color` consts, semantic references resolved per theme,
  conditional hover/focus/active/disabled styles on all interactive
  components, deterministic precedence.
- [x] Configuration engine: zero-config defaults, `plainui.toml`
  discovery (explicit > env > cwd > exe-adjacent), schema-v1
  validation, atomic reload, named presets (styles/tooltips/
  themes/button variants/layouts), scoped theme/config stacks.
  See `CONFIGURATION.md`.
- [x] Component config & custom variants (`ButtonConfig`,
  custom variant styles from Rust consts or TOML), text-input
  leading/trailing slot views.
- [x] Layout engine: Flex (responsive rules at layout time), Grid
  (counts-only, per upstream GPUI limits), Stack/HStack/VStack,
  Center, Spacer, Wrap, Split, Box, scoped Container.
- [x] Responsive engine + container queries: viewport conditions
  (size/orientation/scale, named breakpoints), measured ancestor
  containers with bucketed previous-frame evaluation (no feedback
  loops).
- [x] Icon engine: 38 original stroke icons via GPUI AssetSource/
  SVG pipeline, `IconConfig`, custom asset paths.
- [x] Unified events: focus/blur watcher elements, mouse
  enter/leave, key-down on the button family; text-input focus
  listeners. All runtime behaviour: compile-verified, owner manual
  verification pending.
- [x] Shared overlay engine (`overlay` module) + adaptive Tooltip:
  measured trigger/content/viewport placement, Auto/Preferred/Fixed/
  Custom modes, 12 placements, flip/shift collision handling,
  `const TooltipConfig`, `.tooltip(..)` extension trait. Runtime
  behaviour pending owner manual verification (compile-verified).
- [x] Behaviour verified by GPUI test-context simulations (typing,
  navigation, undo/redo, readonly, drag-copy, button/checkbox/switch/
  radio/slider/select/tabs clicks); unit + foundation + doctest suites
  green at the last full run.
- [x] Showcase redesigned as a docs-style gallery (left nav + live search,
  header theme switching, Foundation + Components pages, event line);
  release build runs and was visually verified; packaged at
  `dist/showcase/PlainUI Showcase.exe` (gitignored build output).

## Deferred — Layout, responsiveness & engines (later phases)

Goal: layout ergonomics and size-adaptive behaviour on GPUI/Taffy.

- Ergonomic layout wrappers (flex/grid/block, stacks, gaps) over GPUI
  styles without hiding them.
- Window breakpoints from `viewport_size()`; DPI/scale-factor handling.
- Container queries via a bounds-reading element (or GPUI's native
  `container_query` if the upgrade gate passed).

Exit criteria: breakpoint/container behaviour tested at multiple sizes
and scale factors; no per-frame allocation regressions in benchmarks/
render-loop tests chosen for this phase.

## Phase 3 — Interaction, focus & primitives (headless core) — deferred

Goal: behaviour before visuals — the headless layer.

- Event layer: click/double-click, pointer down/up/move/enter/leave,
  hover, scroll, drag/drop, keyboard, focus/blur — mapped onto GPUI
  capture/bubble, actions/keymap, `stop_propagation`/`propagate`.
- Focus system: tab-order ergonomics, focus-visible policy, focus rings.
- Primitives: pressable/toggleable/selectable cores with separable
  visual hooks.

Exit criteria: interaction/focus behaviour tested headlessly with GPUI
test contexts, including propagation cancellation and keyboard-only
operation.

## Phase 4 — Styled components: button family

Goal: first user-facing components, proving Phases 1–3 together.

- Text, icon, and icon+text buttons; button group; split button; toggle
  button — composable from primitives.
- Visual/structural/functional/dimensional/behavioural variants; every
  visual and behavioural property overridable by the user.

Exit criteria: components render via the theme system, expose semantic
states (disabled/loading/focus-visible…), and can be fully restyled
without forking; accessibility labels/roles wired as far as the pinned
GPUI allows (keyboard operability mandatory).

## Phase 5 — Typography & text editing

Goal: text that users can read, select, copy, and edit.

- Typography styles from tokens; selectable and non-selectable text.
- Character/word selection, keyboard navigation, clipboard
  copy/cut/paste, Unicode/grapheme awareness.
- Editable text: caret rendering + blink, smooth caret (easing-based on
  pinned GPUI), selection painting, IME via `EntityInputHandler`.

Exit criteria: selection/editing tested at the geometry and behaviour
levels (incl. multi-byte/Unicode fixtures); IME paths at least
protocol-tested per platform available in CI.

## Phase 6 — Motion & effects ✅

Goal: motion as a designed system, not per-component hacks.

- Animation presets (fade, slide, scale, spring-like easing, pulse,
  shine, shimmer, ripple, lift, glow, shake…) composable from GPUI
  `with_animation`; user-definable animations and effects.
- State-transition interpolation (hover/active/focus changes animate
  rather than snap, where parameters say so).
- Reduced-motion support end-to-end (settings detection on pinned GPUI;
  native `App::reduce_motion` after any upgrade).

Exit criteria: every effect has a paint-cost sanity check and a
reduced-motion/static fallback; no animation work scheduled at idle.

**Delivered:** shared `motion` module (easings incl.
cubic-bezier/steps, analytic springs, keyframes, target animations,
`AnimationHandle`, stagger, `PresenceView`, `TransitionDriver`/
OKLCH style transitions, reduced-motion policy with documented
`System` fallback) and shared `effects` module (linear gradients,
≤4-layer shadows, glass/glow/elevation, capability-gated
transforms/filters via `EffectCapabilities`), integrated through
blanket `MotionExt`/`EffectExt` traits, `ButtonConfig`, and the
full TOML schema (`[motion]`, `[easings/springs/transitions/
animations/stagger/gradients/effects/transforms/filters.*]`),
with Motion/Effects showcase pages. **Deferred/blocked by GPUI
0.3.0 upstream:** rendered scale/rotation (computed only), blur/backdrop
blur, radial gradients, colour filters, and FLIP layout animation
(paint translation only) — see `.dev/docs/research/RENDERING_CAPABILITIES.md`.
Runtime feel is owner-verified in the showcase.

**Follow-up (P0 fixes + Native Rendering Engine):** owner manual
checks found scrollbar/tooltip regressions whose root cause was
frame scheduling from inside draw (`Window::refresh()` is a no-op
while drawing in GPUI 0.3.0) plus a stateless-trigger layout-skip
dead end — fixed at the root (request_animation_frame, layout-time
activity checks, AutoHide scrollbar mode, definite ScrollArea
sizing). SplitButton junction notches were fixed properly via the
new shared `connected` geometry (chevron rebuilt as a joined
button-core segment). The `rendering` module adds the capability
registry, affine transform math, and bounded LRU texture caches.
Subtree transforms/blur/backdrop sampling then shipped for real
via the owner-approved minimal vendored-GPUI fx patch (ordered
capture compositing + transformed hit-testing on DirectX/Blade;
Metal remains capability-gated), followed by procedural GPU
gradients, blur quality modes, inner shadow/glow, `GridConfig`
presets with responsive rules, a coalesced frame scheduler with
frame-generation lifecycle sweeps, FLIP measurement, component
motion/effect config completion for every component, and the
Windows native reduced-motion query — see
`.dev/docs/research/RENDERING_CAPABILITIES.md` for the per-capability matrix.

**Core Architecture Finalization + Accessibility + Advanced Overlay
Engine (delivered):** structural component identity (vendored
generated element ids; positional default, `.key(..)` for dynamic
lists) ending label-derived collisions; ComponentConfig completion
(motion/effect/accessibility on every component config, global
defaults at construction); custom visual variants for all remaining
components with TOML registries; unified `InteractionHandlers` +
`Slot` factory APIs; transformed-input pointer localization via
captured paint transforms; Accessibility Engine (typed roles,
window-scoped live tree + inspector, focus-visible via vendored
input-modality tracking, focus manager/scopes/trap, high-contrast
queries); Advanced Overlay Engine (shared anchored
layer + stack manager + adaptive collision placement + typed
dismissal) powering Popover, Dropdown/Context menus, Dialog,
AlertDialog, Drawer/Sheet, HoverCard, Toast/Notification manager,
with Tooltip integrated; user custom fragment shaders on DirectX
(runtime HLSL compile + pipeline cache, capability-gated elsewhere); GPU pooling
already in place (window-sized pooled fx targets, LRU gradient
cache + `texture_budget_mb`). See `OVERLAYS.md`, `ACCESSIBILITY.md`,
`FOCUS.md`, `COMPONENT_IDENTITY.md`, `SHADERS.md`,
`.dev/docs/research/PLATFORM_SUPPORT.md` for per-feature status and coverage matrices.

**Closure package (delivered):** Select migrated onto the shared
anchored layer (placement/collision/dismissal/typeahead/disabled
options, `[selects.*]` presets); Windows UI Automation provider in
the vendored GPUI (fragment tree + Invoke/Toggle/SelectionItem/
ExpandCollapse/Value/RangeValue over synthetic input, no UIA
events) fed by live per-component state wiring; custom-variant
`extends` inheritance with cycle validation (+ memoised base
resolution fixing styles/variants base-consumption); transformed
IME caret bounds + candidate-window anchoring (PlainUI + vendor
composition-position refresh); spatial keyboard navigation
(`Direction`/`NavigationConfig`/`spatial_focus`, `[focus]` TOML);
shared hover intent (show/hide delays, safe triangle, submenu
timers); drawer drag-to-dismiss/resize (`DragSpec`, TOML);
shader diagnostics (`ShaderConfig::validate_with`,
`Window::validate_custom_shader`, bounded pipeline cache).
Remaining honestly-reported partials: UIA events and
macOS/Linux bridges and Blade/Metal custom shaders remained
partial at that point (see the 2026 consolidation above for the
follow-up closure).

## Phase 7 — Accessibility completion & icons

Goal: close the gaps the pinned GPUI leaves open.

- Full semantic accessibility (roles, labels, descriptions, states,
  actions) — Windows UIA bridge delivered (see closure note above)
  and finalized in the 2026 consolidation: direct semantic-action
  patterns, Text/Scroll/ScrollItem/Selection patterns, runtime
  ids, bounding-rectangle property, snapshot-diff events (focus/
  property/structure/selection/text), stale-node handling; the
  Grid/Table patterns are implemented end-to-end (see item 15).
  Remaining:
  macOS/Linux bridges and the upstream AccessKit path if GPUI is
  ever upgraded (§11 of `.dev/docs/research/GPUI_CAPABILITIES.md`).
- Icon system: ✅ delivered in the 2026 consolidation — nine
  built-in packs behind Cargo features, typed consts, pack
  styles, semantic mapping, `svg!` macro (`ICONS.md`).

Exit criteria: components operable and describable by assistive tech on
verified platforms; icon API handles missing/invalid assets by
falling back honestly (empty box / validation errors), owner-verified
manually in the showcase (agents compile only — never run).

## Phase 8 — Showcase completion & playground

Goal: grow the Phase 1 minimal showcase (already a separate binary crate:
colour/token/theme inspection with live density/spacing/accent editing)
into the full native GPUI showcase/playground.

- Live previews of every component/token/theme/effect.
- Customisation playground: edit theme tokens/variants at runtime and
  see components update; export the resulting configuration as Rust code.

Exit criteria: showcase runs on Windows (then macOS/Linux as verified);
it exercises the public API exactly as a user would — if the showcase
needs a private shortcut, the library API is wrong.

## Phase 9 — Hardening & publication readiness

- Performance audit (allocations in render paths, idle behaviour,
  large-list scrolling), API ergonomics review, docs/book completion,
  semver policy for a pre-1.0 library, MSRV verification matrix.
- MIT licence file/metadata verified consistent before any publication;
  crates.io publication and release process only on explicit owner
  approval (separate gate — agents never publish/push). No GitHub
  Releases, installers, or end-user packages: PlainUI is consumed as a
  Cargo dependency. Changelog discipline applies to local history.

Exit criteria: a stranger can depend on `plainui`, restyle a component,
and build their own — using only the documented public API.

## Explicitly out of scope (all phases)

- HTML/CSS/JS, WebView, or any browser engine; runtime CSS parsing.
- Copying Tailwind's palette/class names as a compatibility layer, or
  forking GPUI (upstream fixes go upstream; PlainUI wraps GPUI).
- Mobile/web targets until GPUI's own support and PlainUI's desktop
  phases are proven — desktop (Windows → macOS/Linux) first.