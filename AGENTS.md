# AGENTS.md — working in the PlainUI repository

Instructions for AI coding agents (and humans acting as such) in this
repository. If any instruction here conflicts with `.dev/docs/policies/DESIGN_PRINCIPLES.md`
or `.dev/docs/research/GPUI_CAPABILITIES.md`, stop and surface the conflict instead of
picking silently.

## Project in one paragraph

PlainUI is an original, native Rust UI library built **on GPUI** (pinned
`gpui = "=0.3.0"`, vendored at `vendor/gpui` together with the Windows
`gpui_renderer_d3d11` / `gpui_platform_windows` siblings, with minimal
separately-committed renderer patches), inspired by Tailwind CSS utilities/responsive design,
shadcn/ui's customisable components, and modern animation libraries —
with no HTML/CSS/JS, no WebView/browser engine, no runtime CSS parser, and
no dependence on other UI component libraries. The design system
(tokens/semantic colours/theme/styling bridge), core components, layout/
responsive/container engines, Motion and Effects engines, the Native GPU
Renderer (fx capture/composite, procedural gradients, custom shaders on
DirectX), the Accessibility Engine (semantic tree + Windows UI
Automation bridge; other platforms metadata-only), and the Advanced Overlay Engine
(popover/menus/dialog/drawer/toast/hover-card on one shared layer) all
exist; the Semantic Action Engine (`semantic_actions`) and Pointer
Capture Engine (`pointer_capture`) are the shared activation/drag
infrastructure, Windows UIA is bridged from the same semantic tree,
and nine optional built-in icon packs sit behind Cargo features
(`ICONS.md`); the showcase is a docs-style gallery exercising the
public API. Component builders are exported via `plainui::prelude`;
keep simple construction 1–3 lines (label-only `Button::new`,
uncontrolled handles) and preserve explicit escape hatches. Read
`README.md`,
`.dev/docs/architecture/ARCHITECTURE.md`, `.dev/docs/policies/DESIGN_PRINCIPLES.md`, `ROADMAP.md`, and
`.dev/docs/research/GPUI_CAPABILITIES.md` before changing anything substantive.

## Hard scope rules

1. **Stay in the assigned package.** Do not implement later-phase systems
   beyond the current package's scope, and never create placeholder/stub
   versions of them. No empty module files, no dummy APIs, no dead code
   presented as working. Unsupported capabilities must be reported as
   such (capability flags, docs), never faked.
2. **No subagents** unless the user explicitly asks for them in the
   current task.
3. **No external publication actions** without explicit user approval:
   do not create a GitHub repository, push, publish to crates.io, or
   create releases. Local git commits on `main` are expected only when
   the task's completion criteria include them.
4. **The licence is MIT** (selected by the project owner; see `LICENSE`
   and `README.md`). Do not change it, remove it, or re-open the
   MIT/Apache-2.0 evaluation without explicit owner approval. Sharing or
   publishing the repository/crate is a separate owner decision — never
   publish or push without explicit approval.
5. **GPUI is vendored with minimal, separately-committed patches;
   never float its version.** The pin is exact (`=0.3.0`) for
   reproducibility; patches land as individual `gpui-patch:` commits
   (see `vendor/gpui/README-PLAINUI.md` inventory) only when a
   capability cannot be built on public GPUI APIs. Any version bump
   requires the project owner's approval, updated source research in
   `.dev/docs/research/GPUI_CAPABILITIES.md`, and a full green check run.
   The 0.3.0 core is platform-agnostic: PlainUI vendors it plus the
   Windows siblings `gpui_renderer_d3d11` and `gpui_platform_windows`
   and unifies the graph via `[patch.crates-io]` (one `gpui` in the
   tree). 0.3.0 needs rustc 1.100.0 (edition 2024) and brings
   `gpui_platform`, springs (`with_spring`), `container_query`,
   `App::reduce_motion`, and AccessKit accessibility. Never write code
   or docs that assume a newer-GPUI API without recording the upgrade
   decision first.

6. **Library distribution model.** PlainUI is a native UI *library*
   consumed as a Cargo dependency by other Rust projects — not an
   end-user application. Do not create GitHub releases, installers, or
   end-user distribution packages. Public API, crate structure,
   manifest, dependency management, feature flags, and docs must suit
   library consumption. The showcase is only the library's reference
   application, documentation surface, and the owner's manual-test
   environment: it must use the public PlainUI API like a user would,
   and must never host component implementations that belong in the
   library (missing capability → build it in the library first).
7. **Testing is owner-run.** Agents must not write or run tests of any
   kind (unit, integration, regression, doctests, UI automation
   *for testing*, benchmarks, test scripts, headless-check harnesses),
   and during component-development missions must not run release
   builds, update `dist/`, or modify the showcase. The
   `headless-check` feature in the showcase is owner-run tooling;
   agents leave it untouched unless the owner explicitly re-authorizes
   it for a task. Developing the Windows
   UI Automation *product bridge* is feature work, not test
   automation, and is expected. Existing tests stay in the tree; when an
   API change breaks their compilation, fix the compilation without
   changing what they assert, but never execute them. All manual
   testing is performed by the project owner. Report compile results
   honestly and list runtime behaviour as owner-to-verify — never
   present untested behaviour as verified.

## Permanent policies (all packages)

- **Performance & memory are design-time criteria**
  (`.dev/docs/policies/PERFORMANCE_POLICY.md`): event-driven rendering via the shared
  frame scheduler, no idle timers/polling/background loops, dirty
  tracking over recomputation, borrowed/static data first, every
  cache bounded (entries and/or bytes), lazy initialization of
  optional engines/packs, window/component lifecycle cleanup.
  Never present unmeasured numbers (exe size, RAM, FPS) as results.
- **Dependencies are minimized** (`.dev/docs/policies/DEPENDENCY_POLICY.md`):
  stdlib → GPUI APIs → PlainUI engines → existing deps → small
  local implementation → justified new dependency (purpose,
  license, alternatives, direct + transitive cost). Heavy/optional
  capability goes behind Cargo features.
- **Composition-first** (`.dev/docs/policies/COMPOSITION.md`): core holds general
  primitives/engines; specialized designs (editors, pickers,
  docks, players, dashboards) are Recipes built from public API
  (`.dev/docs/roadmaps/RECIPES_ROADMAP.md`), never core components and never recipe-specific
  hacks. If a recipe needs a private shortcut, fix the core API.
- **One activation contract**: mouse/keyboard/accessibility/
  programmatic input all funnel through the Semantic Action Engine
  (`SEMANTIC_ACTIONS.md`); drags use the Pointer Capture Engine
  (`POINTER_CAPTURE.md`). Never add coordinate-synthetic activation
  or per-component drag/capture mechanisms.
- **Icons** (`ICONS.md`, `THIRD_PARTY_ICONS.md`): packs are pinned
  upstream snapshots behind features; license texts and the
  manifest are part of the change; regenerate with
  `scripts/generate_icon_packs.py`, never hand-edit generated
  indexes/blobs. PlainUI's MIT license never covers third-party
  pack assets.
- **Windows-first implementation, deferred platforms**: Linux/macOS
  bridges stay honestly reported (`MetadataOnly`, capability
  flags) until their roadmap phases; do not start broad Linux/macOS
  work inside Windows packages.

## Engineering rules

- **Reuse GPUI's systems**: Taffy layout (flex/grid/block), `Styled`/
  `StyleRefinement`, text shaping, `CursorStyle` + `cursor_*` helpers,
  `InteractiveElement` events, actions/keymap capture-bubble dispatch +
  `stop_propagation`, `FocusHandle`/tab stops, clipboard,
  `EntityInputHandler` (IME), `AnimationExt::with_animation`. Check
  `.dev/docs/research/GPUI_CAPABILITIES.md` verdicts before building anything new; respect
  its “not found in inspected source” wording — do not upgrade
  unverified claims into facts, and do not downgrade verified ones.
- **Original design only.** No copying Tailwind palettes/classes,
  shadcn/ui code, or Zed editor/UI crate code. Inspiration in approach
  is fine; transcription is not.
- **Performance**: GPUI rebuilds the element tree each frame. No
  needless allocation/cloning/formatting in render paths, no idle
  timers/frames, no full-surface repaint effects without justification.
  Scheduling follow-up frames from inside draw (`prepaint`/
  `request_layout`) must use `Window::request_animation_frame` —
  GPUI 0.3.0's `Window::refresh()` is a no-op while drawing
  (verified in `window.rs`), which silently freezes state flips
  on idle windows. Wrapper elements (motion/effects/tooltip/
  presence) must preserve child hover, hit-testing, event
  propagation, and element-state identity; verify by reading the
  GPUI phase rules before adding layout-skip optimizations —
  hidden-subtree layout skips need a same-frame activity check
  plus a stateless-trigger fallback (see tooltip/scrollbar P0
  fixes in git history).
- **`unsafe` is denied** workspace-wide (`unsafe_code = "deny"`). Do not
  add blanket allows. A narrow, commented exception needs explicit
  justification in the change description.
- **No new dependencies** by default. GPUI is the only Phase 0
  dependency; additions must clear the bars in `.dev/docs/architecture/ARCHITECTURE.md` §5.
- **One published crate.** Future subsystems are modules inside
  `crates/plainui`, added only with their real implementation. The
  showcase, when its phase comes, is a separate non-published binary.
- **Windows first, but never Windows-only.** Verify on Windows/rustc
  1.100.1; keep OS specifics out of the library core; label macOS/Linux
  status as verified or unverified truthfully.

## Documentation rules

- Documentation is in English. Update the affected doc in the same change
  as the code (`.dev/docs/architecture/ARCHITECTURE.md`, `ROADMAP.md`, `.dev/docs/research/GPUI_CAPABILITIES.md`,
  `.dev/docs/policies/DESIGN_PRINCIPLES.md`, `README.md`).
- Preserve facts and commitments when rewriting existing docs; a warmer
  or shorter rewrite must not invent new promises, owners, or deadlines.
- `.dev/docs/research/GPUI_CAPABILITIES.md` entries need source references (crate/module/
  symbol) and a baseline tag: *pinned 0.3.0*, *newer than pin*, *partial*, or
  *not found in inspected source*.

## Verification (required before declaring done)

Compilation only — tests are owner-run (hard scope rule 7); never run
`cargo test` or any test/automation script. Run, and report the actual
results of:

```sh
cargo fmt --all --check
cargo check --locked --all-targets
cargo build --release --locked -p plainui-showcase
```

When the showcase changes, also refresh the packaged executable at
`dist/showcase/PlainUI Showcase.exe` from the release build. Fix every
compilation error before declaring done; runtime behaviour that was
not exercised must be reported as owner-to-verify, never as verified.

Environment note: if a machine-local `sccache` wrapper in
`~/.cargo/config.toml` makes every compilation fail inside the wrapper,
re-run with the wrapper disabled **for that invocation only**
(`RUSTC_WRAPPER=""` in bash/sh; `$env:RUSTC_WRAPPER = ""` in pwsh). Do
not commit wrapper overrides to fix a local machine.

When the task requires a foundation commit: commit only after all checks
pass, on branch `main`, with a message describing the verified state —
and never push or create remotes without explicit approval.

## Final report checklist

When finishing assigned work, report: what was done, the resulting tree/
structure, architectural decisions and their rationale, exact
compile-check results (including toolchain and platform), public API
examples, GPUI gaps found that affect later phases, upgrade decisions
still pending, and the next phase's entry conditions. Runtime
behaviour is owner-verified (hard scope rule 7): list the behaviours
the owner should check manually, and distinguish clearly between
*compile-verified*, *verified in source*, and *unverified* — never
report untested behaviour as verified.
