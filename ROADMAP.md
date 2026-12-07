# PlainUI Roadmap

> Phase 0 is complete with this foundation. Every later phase starts only
> after the previous phase's exit criteria are met and reviewed. Phases are
> ordered by dependency (tokens before components, primitives before
> effects), not by visual appeal. No calendar dates are promised; order and
> exit criteria are the commitment.

## Phase 0 — Project Foundation ✅

Scope: repository, workspace, research, and documentation only. No
components, colour palette, animation engine, or responsive engine.

- [x] GPUI research against source (pinned 0.2.2 **and** current `main`)
      recorded in [`GPUI_CAPABILITIES.md`](GPUI_CAPABILITIES.md), including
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
features; license decision explicitly deferred to the owner.

**Open decisions carried into Phase 1 (blockers, not Phase 0 work):**

1. **License** — owner approval of MIT / Apache-2.0 / MIT OR Apache-2.0
   (evaluation in `README.md`) plus the corresponding `LICENSE`(s) files
   and `license` metadata before any publication.
2. **GPUI upgrade gate** — re-evaluate pinning GPUI `main` (or a newer
   release) once it builds with an acceptable toolchain; smoke-test the
   `gpui_platform` split, springs, container queries, reduced motion, and
   accessibility on Windows. Until then, no main-only APIs.
3. **Public repository** — owner decision on GitHub organisation/name and
   only then: remote creation/push (explicitly forbidden in Phase 0).

## Phase 1 — Core styling foundation

Goal: the minimum, real design-system core everything else composes on.

- Original colour infrastructure: perceptually-uniform authoring space,
  conversion to GPUI `Rgba`/`Hsla`, opacity/blend/manipulation helpers.
  (Palette *values* are designed here from perceptual criteria; Tailwind
  colour codes are never copied.)
- Design tokens (spacing, radii, sizes, typography scale, motion) with
  semantic naming.
- Theme model: global/scoped/component-level/custom themes resolving
  tokens to concrete values; user's own themes as first-class data.
- Styling/utilities: static, type-safe utility builders composing
  `StyleRefinement`s; conditional state modifiers — hover, active,
  focus, focus-visible (incl. keyboard-detection on pinned GPUI),
  selected, checked, disabled, loading, validation.
- Cursor mapping exposed faithfully over GPUI `CursorStyle`.

Exit criteria: utilities/themes covered by unit + `#[gpui::test]`
behaviour tests; a rendered smoke view (inside tests/examples, not a
showcase) proving token→style→pixels end-to-end; no runtime parsing.

## Phase 2 — Layout & responsiveness

Goal: layout ergonomics and size-adaptive behaviour on GPUI/Taffy.

- Ergonomic layout wrappers (flex/grid/block, stacks, gaps) over GPUI
  styles without hiding them.
- Window breakpoints from `viewport_size()`; DPI/scale-factor handling.
- Container queries via a bounds-reading element (or GPUI's native
  `container_query` if the upgrade gate passed).

Exit criteria: breakpoint/container behaviour tested at multiple sizes
and scale factors; no per-frame allocation regressions in benchmarks/
render-loop tests chosen for this phase.

## Phase 3 — Interaction, focus & primitives (headless core)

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

## Phase 6 — Motion & effects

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

## Phase 7 — Accessibility completion & icons

Goal: close the gaps the pinned GPUI leaves open.

- Full semantic accessibility (roles, labels, descriptions, states,
  actions) — requires the GPUI upgrade for the AccessKit tree (§11 of
  `GPUI_CAPABILITIES.md`); API shaped earlier so this is additive.
- Icon system: typed set bundled/loaded as SVG through GPUI rendering,
  with sizing/colour theming.

Exit criteria: components operable and describable by assistive tech on
verified platforms; icon API tested for missing/invalid asset handling.

## Phase 8 — Showcase & playground

Goal: a native GPUI showcase application (separate binary crate).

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
- License files/metadata finalised (owner decision from Phase 0 gate),
  crates.io publication, release process, changelog discipline.

Exit criteria: a stranger can depend on `plainui`, restyle a component,
and build their own — using only the documented public API.

## Explicitly out of scope (all phases)

- HTML/CSS/JS, WebView, or any browser engine; runtime CSS parsing.
- Copying Tailwind's palette/class names as a compatibility layer, or
  forking GPUI (upstream fixes go upstream; PlainUI wraps GPUI).
- Mobile/web targets until GPUI's own support and PlainUI's desktop
  phases are proven — desktop (Windows → macOS/Linux) first.
