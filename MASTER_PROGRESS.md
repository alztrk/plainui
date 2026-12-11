# MASTER_PROGRESS.md — verified status (source-audited)

This file records what is **actually implemented in source**, audited
against `ROADMAP.md`. It supersedes the earlier "v1.0.0 complete"
claim: several areas are partial or foundation-only (below). Runtime
behaviour is owner-verified; compile + headless-check (windowless,
`--features headless-check`, `PLAINUI_HEADLESS_CHECK=1`) verification
is agent-run. A headless PASS is **not** GPU/native-window/performance
verification. Last audit: 2026-12-09 (4 parallel source audits).

Status key: **COMPLETE** real implementation · **PARTIAL** real but
narrower than the roadmap wording · **FOUNDATION-ONLY** types/config/
vendor code without end-to-end behaviour · **BLOCKED** external host
or upstream limit.

## GPU / Glass / Effects / Motion

- fx capture/composite, 2-level nesting, procedural gradients,
  custom HLSL shaders (DirectX, ≤32 pipeline cache, multi-texture),
  blend modes (capture path), masks, device-loss hardening:
  **COMPLETE (Windows/DirectX)**.
- Blade/WGSL fx: **PARTIAL** (single capture target, no blend, no
  custom shaders; unverified on Linux/macOS hosts).
- Metal fx: **BLOCKED** (batches skipped by design).
- CPU fallback for non-default gradient interpolation: **COMPLETE**
  (pixels correct; not the GPU shader path).
- Mesh gradients: **PARTIAL** (≤9×9, texture-space interpolation).
- Glass Engine presets + real shader optics (blur/refraction/CA/
  grain/Fresnel/specular/AO), reduced-transparency, TOML, lerp:
  **COMPLETE (DirectX)**; pointer-responsive reflections recipe-only;
  luminance-adaptive contrast and OS backdrops **MISSING by design**.
- Effects: shadows/gradients/borders **COMPLETE**; inner
  shadow+glow simultaneously **PARTIAL** (shadow wins); `apply_effect`
  styled-path parity **PARTIAL** (advanced effects need the wrapper).
  `EffectCapabilities::for_window` under-reports scale/rotate —
  doc/capability drift, rendering itself works on fx.
- Motion: easings/springs/keyframes/triggers/handles/reduced-motion/
  scroll-linked **COMPLETE**; scale/rotate only via fx capture,
  FLIP paint-translation only, PresenceView opacity+translate only:
  **PARTIAL**. Named preset library (fade/slide/pulse/shine…):
  **MISSING as named constructors** (composition mechanism complete,
  TOML presets work).

## Components & headless behaviours

- Core set **COMPLETE** (actions/forms/display/navigation/data/
  overlays) on shared headless behaviors (toggle/range/selection/
  pressable/expandable/overlay-trigger), semantic actions, pointer
  capture, focus scopes/trap/spatial nav. No stubs anywhere.
- Controlled-only (no uncontrolled handle): Tabs, Radio, Select,
  SplitButton open state, DataGrid selection/sort: **PARTIAL**.
- DataGrid: string cells, single-row selection, mouse-only sort,
  no editing/resize/pagination: **PARTIAL** (as scoped).
- ScrollArea/Scrollbar/Toast: no keyboard focus: **PARTIAL**.
- Label (no control association), ButtonGroup (no toolbar semantics),
  Avatar (no image fallback), Separator decorative flag: **PARTIAL**
  (decorative wiring fixed 2026-12-09).
- Legacy `*State` headless helpers: **FOUNDATION-ONLY** (superseded
  by `*Behavior` types).
- Keyboard drag&drop: **MISSING** (GPUI 0.3.0 limit, documented).
- Recipes-only by policy (not core gaps): Breadcrumb, Pagination,
  Sidebar, Combobox, DatePicker, TreeView, Stepper, Carousel, Toolbar.

## App / data / platform / DevTools

- Reactive signals/forms, command engine, routing+persistence,
  shell window/menubar (no native tray/OS menus: **MISSING by
  design**), drag&drop sessions, virtualization math + GPUI lists,
  assets/fonts/i18n subsets, DevTools snapshot/panels: **COMPLETE**
  as scoped (see ROADMAP items 9–15, 19–20 for exact scopes).
- Router guards now apply to back/forward too (fixed 2026-12-09);
  command TOML overrides re-apply on config reload for the global
  registry (fixed 2026-12-09; scoped registries not reached).
- DataGrid UIA Grid pattern: **FOUNDATION-ONLY end-to-end** (vendor
  IGridProvider exists but is unreachable: PlainUI never sets spans
  and cells nest under GridRow). Roles/control-types emitted.
- Fonts: registration + family listing **COMPLETE**; filesystem
  discovery **MISSING** (no GPUI API). i18n: no ICU/dates/currency.
- macOS/Linux screen-reader bridges: **BLOCKED / MetadataOnly**
  (honest; variants never returned). Linux/macOS GPUI support:
  **BLOCKED on verification hosts** (item 22).

## Text / canvas / charts / layout / accessibility / icons / recipes

- Text engine: grapheme editing, IME, index mapping (password/
  collapse/case/ellipsis), typography completion: **COMPLETE**.
  Smooth caret **MISSING**; full bidi **BLOCKED** (GPUI).
- RichText/CodeBlock/Callout/TextLink: **COMPLETE as scoped**;
  per-span font size/family **MISSING** (GPUI contract), CodeBlock
  syntax highlighting **MISSING**, markdown parsing excluded by policy.
- Canvas: paint helpers + VectorPath **COMPLETE**; hit-testing/
  transforms/clip/dash/gradient/image helpers **MISSING by design**.
- Charts: bar/line/area/pie + axes/legend **COMPLETE**; hover/
  keyboard interaction, tooltips, scatter/donut/log/animation
  **MISSING** (documented future work).
- Layout (flex/grid/fixed/sticky/z-index/units/intrinsic/inline),
  responsive viewport rules, observers: **COMPLETE**; container
  queries **PARTIAL** (previous-frame convergence; definite sizes
  exact on frame one).
- Accessibility: semantic tree (42 roles), Windows UIA patterns
  (Invoke/Toggle/SelectionItem/Value/RangeValue/Text/Scroll/
  SelectionItem + snapshot-diff events) **COMPLETE (compile-verified,
  owner runtime pending)**. Docs in `GPUI_CAPABILITIES.md` §11 and
  `accessibility/queries.rs` lag the implementation (stale denials).
- Icons: 9 packs behind features, generated indexes/blobs, semantic
  mapping, original core set: **COMPLETE**.
- Recipes: 7 showcase compositions **COMPLETE as demos** (Theme
  Builder density slider missing); standalone copyable recipe files:
  **MISSING**; radial menu / node editor / typography picker:
  **MISSING (acknowledged candidates)**.

## Blockers (real, external)

1. Linux/macOS verification hosts absent (item 22; Blade/Metal fx).
2. GPUI 0.3.0 pin: springs/container-query/AccessKit now native;
   bidi, smooth caret, keyboard drag still bounded by upstream.
3. Windows runtime verification (UIA interop with real screen
   readers, IME, GPU visual output) is owner-run by policy outside
   the headless-check exception.

## Recent stack-size work (2026-12-09)

`PlainUIConfig` shrank 398,704 → 3,144 bytes (boxed per-component
config fields; boxed `EffectConfig` in component configs;
`TextInputState` 19,856 → 3,480 via boxed `StyleProps`/`EffectConfig`;
builder stores boxed overrides). The showcase no longer needs a
stack-reserve override in release (PE reserve back to the 1 MiB
default, verified); `crates/showcase/build.rs` reserves 8 MiB for
debug builds only. Headless check: 64/64 PASS.
