# PlainUI Architecture

> Phase 1 baseline. This document records the architecture and the
> decisions made so far. Implemented in Phase 1: `colors`, `tokens`,
> `semantic`, `theme`, `styling`, and the `showcase` binary. Remaining
> modules are shown as a map for future phases — they have no code yet,
> and no placeholder files are shipped for them.

## 1. Overview

PlainUI is a native UI library for Rust built **on** GPUI — not a fork of
it, and not a layer that replaces GPUI's renderer, layout engine, text
system, windowing, or event dispatch.

```text
┌───────────────────────────────────────────────────────────────┐
│  User application (Rust binary)                               │
│  depends on ONE crate: plainui                                │
├───────────────────────────────────────────────────────────────┤
│  plainui (this repository, crates/plainui)                    │
│                                                               │
│  components ──► primitives ──► interaction/focus/cursor       │
│       ▲              ▲                    ▲                   │
│       │              │                    │                   │
│  styling/tokens/theme/utilities    events (GPUI actions)      │
│       ▲              ▲                    ▲                   │
│  colours         typography/text-selection   motion/effects   │
│       ▲              ▲                    ▲                   │
│  layout/responsive/container-queries ─────────────────────   │
├───────────────────────────────────────────────────────────────┤
│  GPUI 0.2.2 (pinned, =0.2.2)                                  │
│  Application/App/Window · Entity state · Element tree         │
│  Taffy layout (flex/grid/block) · TextSystem · GPU rendering  │
│  keymap/actions · focus/tab-stops · clipboard · IME protocol  │
├───────────────────────────────────────────────────────────────┤
│  OS backends (inside GPUI 0.2.2): Win32+DirectWrite/D3D11,    │
│  Metal/CoreText, Wayland/X11+wGPU                             │
└───────────────────────────────────────────────────────────────┘
```

Design rule implied by the diagram: **PlainUI adds the design system,
component behaviour, and missing interaction semantics; GPUI keeps owning
pixels, layout solving, text shaping, platform windows, and low-level
input.** Anything GPUI already does well (layout, shaping, cursor kinds,
clipboard, IME protocol, action/keymap dispatch, capture/bubble
propagation) is reused, not reimplemented. The detailed evidence is in
[`GPUI_CAPABILITIES.md`](GPUI_CAPABILITIES.md).

## 2. Workspace and crate structure

Phase 0 deliberately creates **one library crate**. Fragmenting every
subsystem into its own crate now would multiply versioning, feature-flag,
and circular-dependency problems (theme ↔ components ↔ styling are tightly
coupled) for zero current benefit.

```text
plainui/                         workspace root (virtual manifest)
├─ Cargo.toml                    workspace.package/dependencies/lints/profiles
├─ Cargo.lock                    committed: reproducible --locked builds
├─ crates/
│  └─ plainui/                   THE library — the only published crate
│     ├─ src/lib.rs              entry point (Phase 0: docs + `pub use gpui`)
│     ├─ tests/foundation.rs     dependency-wiring tests
│     └─ examples/hello_world.rs GPUI smoke example
└─ .github/workflows/ci.yml
```

Rules:

1. **One public dependency for users**: `plainui`. GPUI is re-exported as
   `plainui::gpui` so GPUI types in public signatures resolve to the same
   version PlainUI itself was built against.
2. **No per-subsystem crates** unless a subsystem later proves it needs
   independent release/versioning (e.g. a proc-macro crate for utilities,
   if macro-based utilities are ever justified — not before).
3. **Showcase is not the library.** The GPUI showcase is a separate
   *non-published* binary crate (`crates/showcase`, `publish = false`)
   depending on `plainui` like a user would; a minimal Phase 1 version
   exists and grows into the full playground in its roadmap phase.
4. Internal modules may be split by file (`src/theme.rs`, …) as phases
   land; the public API stays curated through `lib.rs`. Module files are
   added **with** their implementation, never before.

## 3. Planned module map (inside the single `plainui` crate)

Each planned system from the project vision maps to exactly one primary
module home. “Depends on” is the allowed direction (upper → lower);
cycles are avoided by keeping tokens/colours at the bottom and
components at the top.

| Module (planned path) | Responsibility | Depends on | GPUI foundation it builds on |
| --- | --- | --- | --- |
| `core` | Shared newtypes/ids, `Entity`/config plumbing, common traits | GPUI | `App`, `Window`, `Context`, `Element` |
| `colors` | Original perceptually-balanced palettes, colour math (OKLCH authoring), opacity/blend helpers | core | `Rgba`, `Hsla`, `ColorSpace::Oklab` gradient interpolation |
| `tokens` | Design tokens (spacing, radii, typography scale, motion durations…) | colors, core | `Pixels`, `Rems`, lengths in `style.rs` |
| `theme` | Global/scoped/component/custom themes resolving tokens → concrete values | tokens, colors | `StyleRefinement`, `TextStyleRefinement` |
| `styling` | Static type-safe utilities; conditional/state modifiers (hover, active, focus, focus-visible, selected, checked, disabled, loading, validation) composing `StyleRefinement`s | theme, tokens | `Styled`, `StyleRefinement`, GPUI state refinements (`hover`, `active`, `focus`) |
| `utilities` | Small composable helpers (spacing/sizing/typography utilities in Tailwind spirit, generated from tokens — no CSS parsing) | styling | `Styled` builder macros |
| `layout` | Ergonomic flex/grid/block/stack wrappers and constraints | styling | Taffy via GPUI `Style` (`display`, flex/grid props) |
| `responsive` | Window breakpoints + DPI/scale handling | layout | `Window::viewport_size()`, `Window::scale_factor()` |
| `container_queries` (in `responsive`) | Size-driven child rendering per element bounds | layout | custom `Element` reading prepaint bounds (GPUI `main` mechanism, reimplemented for 0.2.2) |
| `primitives` | Headless behaviour-only building blocks (focusable/toggleable/selectable-pressable cores) with **no** visual opinion | interaction, focus, styling hooks | `InteractiveElement`, `Focusable`, actions |
| `components` | Styled composites built on primitives: button family (text, icon, text+icon, group, split, toggle) first | primitives, theme, styling | `div`, `Render`, `Stateful` elements |
| `events` | Uniform event surface mapped to GPUI dispatch; propagation/cancellation semantics preserved | core | `DispatchPhase`, `stop_propagation`/`propagate`, `on_action`, keymap |
| `interaction` | Pointer/hover/press/drag state machines shared by primitives | events | mouse handlers, drag/drop typed payloads in `div.rs` |
| `focus` | Focus-visible detection, tab-order ergonomics, focus rings policy | interaction, styling | `FocusHandle`, tab stops, `focus` refinement (focus-visible is main-only in GPUI) |
| `cursor` | Faithful mapping to GPUI cursor kinds | core | `CursorStyle`, `cursor_*` helpers (complete already) |
| `typography` | Type scale/styles mapped to `TextStyleRefinement` | tokens, theme | `TextStyle`, text runs |
| `text_selection` | Selectable/non-selectable text, char/word selection, caret paint+blink, keyboard navigation, clipboard, IME glue | typography, events, focus | `EntityInputHandler`, `ShapedLine` geometry, clipboard (`App::read/write_to_clipboard`) |
| `motion` | Animation presets & user-definable animations; reduced-motion gating | core, styling | `AnimationExt::with_animation` + easings (springs are GPUI-main-only → easing-based until upgrade) |
| `effects` | glow/lift/scale/ripple/shine/shimmer/pulse/fade/slide/shake… as composable paint/layout effects | motion, styling | `canvas`/custom elements, gradients, shadows, opacity |
| `accessibility` | Roles/labels/descriptions/state exposure; keyboard operability now, screen-reader tree after GPUI upgrade | primitives, events, focus | keymap/focus now; AccessKit API is GPUI-main-only |
| `icons` | Typed icon set + loading | core | GPUI `svg` element / SVG renderer |
| `platform` | OS specifics PlainUI genuinely needs (settings such as reduced-motion detection on pinned GPUI, DPI edge cases) | core | GPUI platform traits — kept minimal; no windowing reimplementation |
| `showcase` (future separate binary crate) | Native GPUI showcase + customisation playground | plainui (as a user) | full library |

Remarks on specific boundaries:

- **Style vs behaviour separation** is architectural, not cosmetic:
  primitives own state/behaviour (focus, press, toggle, selection);
  components own the default *look* by applying theme + styling to a
  primitive. Users can bypass components entirely and drive primitives
  with their own styles, or restyle components variant-by-variant.
- **Events**: PlainUI presents a coherent event vocabulary (click,
  double-click, pointer down/up/move/enter/leave, hover, scroll, drag,
  drop, keyboard, focus, blur, change, input, submit, resize-as-render)
  but dispatches exclusively through GPUI's capture/bubble + actions
  system. `change`/`input`/`submit` are component-level concepts built
  on actions/callbacks; GPUI has no form semantics.
- **Responsive/container queries** evaluate during layout/render from
  real bounds (GPUI has no resize-callback-per-element). Breakpoints use
  `viewport_size()`; container queries use the element's own prepaint
  bounds. Both must be allocation-light and only re-render on real
  change (GPUI already rebuilds the element tree per frame; PlainUI work
  is in *not* doing expensive recomputation inside it).
- **Text editing** is the deepest subsystem: GPUI provides shaping, the
  IME protocol (`EntityInputHandler`), and clipboard; selection geometry,
  caret painting/blinking, grapheme/word navigation, and undo-adjacent
  editing state are PlainUI's. Idle caret blink must use timers/
  animation frames, never a busy loop.

## 4. Public API shape (intent, not implemented surface)

- Single crate, single entry point. A curated `plainui::prelude`
  re-exports the main component builders, entity text types, theme
  helpers, and semantic roles in one import line; everything else
  stays under its full module path.
- Builders follow GPUI's fluent style (`div().flex().gap_2()…`) so
  PlainUI utilities feel native to GPUI users.
- Variants are explicit and composable (visual / structural / functional /
  dimensional / behavioural) rather than a single mega-enum; users can
  override any visual or behavioural property, and define their own
  components, variants, themes, effects, and utilities on the same
  primitives.
- No stringly-typed styling, no runtime parsing. Theme scope travels
  explicitly by default (context/parameters), so the same component
  can render under different themes in different subtrees; an opt-in
  process-wide default (`theme::set_global_theme`) exists only as a
  fallback — resolution order is explicit `.theme(..)` > global >
  light default, never the reverse.

### Overlay positioning (shared system)

Floating content (tooltips now; popovers, dropdowns, selects, and
context menus later) shares one placement core, `overlay`:
pure geometry over real trigger bounds, real content size, and the
window viewport. Modes are `Auto` (adaptive flip/shift by available
space), `Preferred` (requested placement first, may flip/shift),
`Fixed` (placement never changes), and `Custom` (manual offsets,
flip/shift off unless enabled). Twelve placements cover
side × Start/Center/End alignment. Invariants: an overlay never
paints over its trigger (it shrinks to the available space or hides
instead), positioning is recomputed from fresh measurements every
frame (scroll/resize/DPI/movement/content changes are picked up
automatically), and rendering goes through GPUI's deferred overlay
path so parent clipping cannot affect it. Attachments are data-first:
static `Copy` configs (usable as `const`) carry no runtime state;
hover/timer/positioning state is per-trigger, keyed by element id. Tooltip runtime state
(hover/focus activity, pending show/hide timer tasks) lives in
GPUI's own element-state store (`Window::with_element_state`),
keyed by the layer's `GlobalElementId` — the trigger's element-id
path — so state is independent per trigger instance, stable across
frames, and dropped (timers cancelled) when the trigger leaves the
tree. Measurement and placement happen in the same frame via a
bounds-recording layer element plus a deferred bubble clipped to
the computed frame: nothing paints before a valid measurement, and
there is no one-frame-late size budget.

### Configuration, layout, responsive, icons, events

- **Configuration** (`config`): zero-config defaults; optional
  `plainui.toml` (default-on `toml-config` feature; standard
  `toml` crate parsing) discovered at init (explicit > env > cwd >
  exe-adjacent > defaults), fully validated, applied atomically on
  reload. File and programmatic config share one schema
  (`PlainUIConfig`); token/colour overrides apply inside theme
  resolution. See `CONFIGURATION.md` for the schema and precedence.
- **Styling** (`style`): one const-friendly `Style` bag for all
  components; colour fields are references (semantic/palette)
  resolved against the active theme at apply time, never baked
  colours. Conditional states mirror GPUI refinement order.
- **Layout** (`layout`): Flex/Grid/stacks/center/spacer/wrap/split/
  box/container over GPUI flex+grid. GPUI 0.2.2 grid is counts-only
  (no template tracks) — documented, not faked.
- **Responsive** (`responsive`): viewport conditions evaluated in
  `request_layout` (real window size/scale, no polling); container
  queries read previous-frame measurements published by measured
  ancestors (bucketed sizes, so no same-frame feedback loop).
- **Scoped themes/config**: conversion-time stacks
  (`theme::with_scoped_theme`, `config::with_scoped_config`) pushed
  by `Container`/`Flex`/`Box`/`Grid` while converting children —
  children built inline afterwards inherit transparently.
- **Icons** (`icons`): unified `IconSource` model — original core
  stroke set plus nine optional built-in packs (Lucide, Tabler,
  Phosphor, Fluent, Heroicons, Material Symbols, Iconoir,
  Bootstrap, Radix) behind independent Cargo features, served
  through GPUI `AssetSource` from static blob+index tables
  (generated, pinned, license-preserved — `ICONS.md`,
  `THIRD_PARTY_ICONS.md`). Semantic roles resolve explicit >
  override > pack mapping > core fallback.
- **Events**: GPUI-native handlers everywhere; focus/blur for
  elements via a prepaint transition watcher (GPUI 0.2.2 has no
  element focus callbacks), entity listeners for text inputs.
- **Semantic Action Engine** (`semantic_actions`): one typed
  activation contract (Invoke/Toggle/Select/SetValue/Expand/
  Scroll/Text/Dismiss…) registered per element path during paint
  and generation-swept; mouse, keyboard, UIA patterns and
  programmatic dispatch all execute the same component handlers —
  no synthetic coordinates anywhere (`SEMANTIC_ACTIONS.md`).
- **Pointer Capture Engine** (`pointer_capture`): native capture
  ownership (one owner per window) over GPUI's capture-on-mousedown
  behaviour, with expected-release tracking and unexpected-loss
  cleanup routed through a vendored `WM_CAPTURECHANGED` patch
  (`POINTER_CAPTURE.md`).

### Motion and effects engines

- **Motion** (`motion`): one shared engine for all components —
  const `AnimationConfig`/`Transition`/`SpringConfig`/`Keyframe`
  data plus an `AnimatedView` element whose runtime state lives in
  GPUI element state keyed by element id (same config, independent
  playback per instance). Timing is monotonic elapsed time
  (`Instant`, frame-dt clamped), frames requested only while
  running; opacity applies at layout from the previous frame's
  sample, translation at paint from the current sample via element
  offset. Analytic springs (GPUI 0.2.2 has no `with_spring`),
  cubic-bezier/steps easings, `AnimationHandle` programmatic
  control, stagger, `PresenceView` enter/exit hosting, and
  `TransitionDriver`/`interpolate_style` for style-property
  transitions (OKLCH colour interpolation) are all in this module.
  Scale/rotation are computed and reported but not rendered (no
  public transform API in GPUI 0.2.2). See `MOTION.md`.
- **Effects** (`effects`): `EffectConfig` stacks (two-stop linear
  gradient, up to 4 box-shadow layers, solid background, border,
  radius, opacity, paint translation) applied either directly to
  `Styled` elements (`apply_effect`) or via the `EffectView`
  wrapper (`EffectExt`) for arbitrary components. Glass/glow are
  documented compositions of real primitives (no backdrop blur
  exists in GPUI 0.2.2). `TransformConfig` scale/rotate and
  `ColorFilterConfig` are capability-gated data;
  `EffectCapabilities::current()` is the machine-readable matrix
  (`RENDERING_CAPABILITIES.md`). See `EFFECTS.md`.
- **Integration/precedence**: `MotionExt`/`EffectExt` are blanket
  traits over every `IntoElement`; `ButtonConfig` carries
  motion/effect fields applied by the button root (motion
  suppressed while disabled); TOML `[motion]`, `[easings.*]`,
  `[springs.*]`, `[transitions.*]`, `[animations.*]`,
  `[stagger.*]`, `[gradients.*]`, `[effects.*]`, `[transforms.*]`,
  `[filters.*]` and `[components.<any>]` motion/effect references
  feed the same registries (`PlainUIConfig`); every component's
  reusable config carries motion/effect fields applied through one
  shared wrap helper.

### Native Rendering Engine (`rendering` + `connected`)

Decision record for where GPUI ends and PlainUI begins (full
matrix: `RENDERING_CAPABILITIES.md`). Alternatives assessed
against GPUI 0.2.2 sources: (1) public paint API — quads, paths,
text, images, content masks, element offset, element state:
**sufficient for gradients-as-textures, shadows, opacity,
translation, masks**; (2) custom Element/paint — same ceiling
(the paint callbacks emit into GPUI's scene; no readback);
(3) Scene integration — `Scene` is crate-internal in 0.2.2
(`src/scene.rs` primitives are pub(crate)-consumed via `Window`
methods only); (4) renderer extension / custom shaders —
`blade`/D3D11/Metal pipelines are internal modules, no public
registration point in 0.2.2; (5) GPU textures/surfaces —
drawable only via `paint_image` of decoded assets, no
render-to-texture of scene content; (6) offscreen passes —
none public; (7) isolated GPU backend — would mean a second
device/context fighting GPUI's present loop (rejected);
(8) backporting main-only features — main needs rustc 1.100
(upgrade gate, §12 of GPUI_CAPABILITIES); (9) minimal GPUI
renderer patch (scene readback + transform stack + blur pass)
— **the identified path for backdrop blur / subtree transforms,
requires explicit owner approval** (fork/patch policy), scoped
in `GPU_EXTENSION_PROPOSAL` terms below; (10) full fork —
rejected.

Shipped on the public API: `rendering` module (capability
registry, `Transform2D` affine math incl. inverse hit-testing,
bounded LRU texture/paint caches keyed by immutable config
hashes, BMP gradient rasterizer fallback feeding GPUI's image
pipeline), advanced gradients (multi-stop/radial/elliptical/
conic) procedurally on fx renderers with the cached-texture
fallback elsewhere, a coalesced frame scheduler
(`request_animation_frame` from inside draw; `Window::refresh()`
is a no-op there in 0.2.2), frame-generation lifecycle sweeps
for path-keyed registries, FLIP layout-flip measurement in
`AnimatedView`, `TransitionView` animated effects, `GridConfig`
presets with CSS-like track parsing (`[grids.*]` TOML) and
responsive grid rules evaluated at layout time, and `connected`
geometry (shared outer shape for grouped segments;
SplitButton/ButtonGroup consume it).

**Implemented via vendored GPUI patch** (owner-approved; GPUI
0.2.2 is vendored at `vendor/gpui` and consumed as a path
dependency so downstream consumers need no manual patching —
Cargo `[patch]` does not propagate, hence the in-repo vendor;
each patch lands as its own `gpui-patch:` commit):
`Window::fx_begin_capture`/`fx_end_capture` (detached sub-scene
capture), `Window::paint_fx_quad` (backdrop capture composite),
`Window::fx_supported()`, transformed hit-testing
(`Hitbox.inverse_transform`, `Window::with_transformed_hitbox`,
event-position localization), ordered fx compositing (captures
flush in paint order before later batches in both renderers),
an `FxQuad` scene primitive with transform + gaussian blur
(quality modes: low/medium/separable-high) + 4x4 colour matrix
+ inner shadow/glow, and a procedural `GradientQuad` primitive
(`Window::paint_gradient_quad`), implemented in both the
DirectX (Windows, HLSL `fx_quad_*`/`gradient_quad_*`) and Blade
(Linux/macOS-blade, WGSL) renderers; the Metal renderer ignores
fx primitives (capability-gated at runtime — no Metal fx by
design in this patch series). Capture/blur textures are
window-sized pooled resources recreated on resize. Still gated
(assessed, not faked): CPU scene readback and user-registered
custom shaders — 0.2.2 has no public registration/readback
point and the patch adds fixed pipelines only, so
`RendererCapabilities::custom_shader` stays `false`.

### Accessibility Engine (`accessibility` + `focus`)

Semantic model separated from visual structure: typed `SemanticRole`s,
accessible name/description/relationships, and live state on every
component (merged from reusable `AccessibilityConfig`s + component
semantics), registered during paint into a window-scoped tree keyed by
element path with transformed bounds (`accessibility_tree(window_id)`
snapshot API; generation-swept lifecycle). Registration is
allocation-free when unchanged. `focus` adds window-scoped scopes,
history, trap cycling, and roving-index math on top of GPUI
`FocusHandle` (no parallel focus state); focus-visible uses vendored
input-modality tracking (`Window::shows_focus_visible`). System
preferences: Windows high-contrast (`SPI_GETHIGHCONTRAST`) and
reduced-motion (`SPI_GETCLIENTAREAANIMATION`) queries with env/config
fallbacks. **Windows screen-reader bridge implemented**
(`AccessibilityPlatform::current() == WindowsUiAutomation` on Windows
builds): the tree is published per frame as a `UiaSnapshotNode`
snapshot to a vendored-GPUI UI Automation fragment provider
(navigation + Invoke/Toggle/SelectionItem/ExpandCollapse/Value/
RangeValue via synthetic input; no UIA events). Other platforms
remain `MetadataOnly` and never report metadata as screen-reader
support (see `ACCESSIBILITY.md`, `PLATFORM_SUPPORT.md`).

### Advanced Overlay Engine (`overlay` + `components::overlay_layer`)

One anchored-layer element powers Popover, Dropdown/Context menus,
Dialog, AlertDialog, Drawer/Sheet, HoverCard, Toast, and Tooltip:
deferred painting clipped to engine-computed frames (parent clipping
cannot affect overlays), a window-scoped stack manager (topmost-only
Escape/outside dismissal, nested ownership), adaptive collision
placement from the shared `compute_overlay` geometry, typed dismissal
reasons, modal backdrop hit-testing (tint + fx backdrop blur), focus
trap/restore via the focus manager, and enter/exit transitions through
the existing Motion/Presence machinery (no second animation engine).
Content builders receive a `LayerContext` (theme + close/open/menu
actions, drawer drag/resize state) during layout, so interactive
content rebuilds with fresh handlers per frame while state lives in
GPUI element state. Tooltip was integrated in place (public API
unchanged; deferred-bubble prepaint drive fixed during audit).
`Select` runs on the same layer (public API unchanged; placement/
collision/dismissal/typeahead/disabled options via
`SelectConfig::overlay/dismiss`). Hover intent (show/hide delays +
safe triangle), submenu open/close timers, and drawer
drag-to-dismiss/resize are layer-level behaviours, not
per-component engines (`OVERLAYS.md`).

### Phase 1 status of the map above

- **Implemented:** `colors` (+ compile-time palette data), `tokens`,
  `semantic`, `theme`, `styling`, `showcase` (minimal binary). The styling
  bridge writes into GPUI `StyleRefinement`s so future responsive /
  container-query / conditional-modifier systems plug in without touching
  token→GPUI conversions.
- **Phase 2 (complete, owner-revised order):** core components
  (`components` module: button family, text inputs/selectable text/label,
  form controls, display/feedback/navigation, scrollbar/scroll-area)
  built on the Phase 1 styling bridge, and the showcase redesigned as a
  docs-style gallery with a page per component. A developer-experience
  pass added the `prelude`, label-only `Button::new`, `color_role`,
  global-theme fallback, uncontrolled checkbox/switch/toggle handles,
  and scrolling textareas. Layout/responsive/container/utility
  engines were completed in the core-engine package; the shared
  Motion and Effects engines (`motion`/`effects` modules) shipped
  in the following package (see MOTION.md / EFFECTS.md).
- **Not yet implemented (later phases):** `core` plumbing beyond the entry
  point, `utilities` (beyond token conversions), `layout` ergonomics,
  `responsive`/`container_queries` engines (tokens + pure breakpoint
  evaluation exist), `events`/`interaction`/
  `focus` engines (cursor *tokens* exist; cursor rendering is GPUI's),
  `typography` beyond tokens, `text_selection`, `accessibility` beyond
  keyboard-ready design, `platform` specifics. (Motion/effects
  engines, icons, layout, and responsive now exist — see above.)

## 5. Cross-cutting policies

- **Performance**: construct elements cheaply (they are rebuilt every
  frame); avoid `String`/`Vec` allocation and clones in render paths;
  cache shaped text/layout results where GPUI lets us; schedule frames
  only for real animation/blink work; never spin at idle.
- **Safety**: `unsafe_code = "deny"` workspace-wide. Exceptions require
  a local, documented justification and an `#[allow]` at the narrowest
  scope — expected to be rare to nonexistent.
- **Platforms**: Windows first for development/verification; no
  architecture decisions that block macOS/Linux (no Win32-only APIs in
  the library core; OS specifics isolated in `platform` and, mostly,
  left to GPUI itself).
- **Dependencies**: GPUI only, in Phase 0. New dependencies must clear
  three bars: GPUI-unavailable functionality, measurable benefit, and
  maintenance cost. “Convenience” is not a bar.
- **GPUI upgrades**: pre-1.0 breakage is assumed. The pinned-version
  comparison and upgrade gate live in `GPUI_CAPABILITIES.md` §12;
  designs avoid main-only APIs until the gate is passed.

## 6. Phase 0 decisions (ADR-style record)

| # | Decision | Rationale (summary) |
| --- | --- | --- |
| D1 | Workspace with a single library crate `crates/plainui` | One user dependency; avoid premature crate fragmentation |
| D2 | Pin `gpui = "=0.2.2"` (crates.io, exact) + commit `Cargo.lock`, build with `--locked` | Reproducible on the tested stable toolchain; `main` needs rustc 1.100.0 (see GPUI_CAPABILITIES §12) |
| D3 | Re-export GPUI as `plainui::gpui` | Single-version guarantee for GPUI types in public signatures |
| D4 | Edition 2024; `rust-version = "1.95"` as the tested baseline | Honest MSRV: only the verified toolchain is claimed |
| D5 | License is MIT (`LICENSE` file + `license = "MIT"` metadata) | Selected by the project owner from the Phase 0 evaluation (MIT / Apache-2.0 / MIT OR Apache-2.0); publication/sharing remains a separate owner decision |
| D6 | Workspace lints: `unsafe_code = deny`, curated Clippy (incl. pedantic as warn-by-default, CI `-D warnings`) | Baseline quality gate without inventing per-crate lint drift |
| D7 | CI: format/lint one required Windows check-clippy-test job; macOS/Linux best-effort (`continue-on-error`) | Windows is verified; the other platforms' native deps are not — CI must not fake green |
| D8 | No placeholder modules/APIs for future systems | Phase 0 ships only working code; the module map above is documentation, not stubs |
| D9 | Default branch `main`; initial commit only after fmt/clippy/check/test pass locally | Foundation must be green before it is history |
| D10 | Phase 1 systems are modules in the single `plainui` crate; showcase is a non-published binary crate | One user dependency; showcase must exercise the public API like a user |
| D11 | Built-in palette values are compile-time constants generated from published OKLCH parameters | Static colours avoid runtime computation (const float math is unavailable on stable); tests assert constants == runtime generation |
| D12 | GPUI pin re-evaluated at Phase 1 and retained (`=0.2.2`) | Upstream `main` unchanged (fb4fcc2, still rustc 1.100.0); no newer crates.io release — see GPUI_CAPABILITIES §12 |

## 7. Testing strategy (forward-looking)

- **Foundation (Phase 0–1):** integration tests proving the pinned GPUI
  resolves, links, and is reachable via `plainui::gpui`; unit tests for
  colour math/gamut/contrast, token conversions, theme overrides, and
  styling-bridge writes into real GPUI `StyleRefinement`s (41 tests total
  at Phase 1 completion: 34 unit + 3 foundation + 4 doctests).
- **Per subsystem:** unit tests for pure logic (colour math, token/theme
  resolution, breakpoint evaluation, selection geometry) that needs no
  window; GPUI `#[gpui::test]`/`TestAppContext` for interaction, focus,
  and rendering-behaviour tests once components exist.
- **Visual:** screenshot/pixel assertions only where GPUI's test-support
  makes them deterministic; never as a substitute for behavioural tests.
- **Platform:** Windows required in CI; macOS/Linux promoted from
  best-effort only after a verified native-dependency setup.
