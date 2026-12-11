# Vendored GPUI 0.3.0 — PlainUI renderer patches

This directory is a verbatim copy of the crates.io `gpui 0.3.0`
release (`src/`, `resources/`, `build.rs`, `Cargo.toml`,
`LICENSE-APACHE`, `README.md` from the published package), plus
this file. It is consumed by PlainUI as a path dependency
(workspace root `Cargo.toml`), so every consumer of the PlainUI
repository gets the patched GPUI automatically — no manual
`[patch]` step (which Cargo does not propagate to downstream
workspaces anyway).

GPUI 0.3.0 split the old monolithic crate into a platform-agnostic
core (`gpui`, vendored here) plus sibling crates for the concrete
platform and renderer. Two of those siblings are vendored alongside
this core and carry their own PlainUI patches (grep `PlainUI patch`
in each):

- `vendor/gpui_renderer_d3d11` — the DirectX 11 renderer
  (fx capture/composite, procedural gradients, custom shaders,
  blend modes, device-loss hardening).
- `vendor/gpui_platform_windows` — the Windows platform
  (window, events, IME, DirectWrite, Windows UI Automation
  provider in `src/uia.rs`).

The remaining siblings (`gpui_platform` selector, `gpui_macros`,
`scheduler`, `shared_string`, …) stay on crates.io; the root
`[patch.crates-io]` unifies every registry edge onto the vendored
core so the graph holds exactly one `gpui` (verified with
`cargo tree`).

Patch policy:

- The pristine snapshot is the first commit that adds this
  directory. Every subsequent change here is a PlainUI renderer
  patch in its own commit, diffable against upstream 0.3.0 with
  plain `git log -p vendor/gpui`.
- Patches are minimal and additive where possible: new public
  `Window` APIs in a `plainui_fx` namespace style, new scene
  primitive kinds, blade-renderer composite passes. Existing
  behavior is unchanged when no fx primitives are used.
- Upstream license: Apache-2.0 (`LICENSE-APACHE`, authors: the
  Zed team). PlainUI's own MIT license does not relicense GPUI.
- Re-sync procedure: replace contents with a newer crates.io
  gpui release, re-apply patches commit-by-commit (they are
  small), and record the new baseline in `GPUI_CAPABILITIES.md`.
- Vendoring adaptations (not patches): `[[example]]`/`[[test]]`/
  `[[bench]]` target tables removed from `Cargo.toml` (targets
  are not vendored); everything else is byte-identical upstream
  except the documented patch commits.

Patch inventory (each its own `gpui-patch:` commit; grep
`PlainUI patch` in `src/` for the markers). Items marked
*(renderer)* live in the vendored `gpui_renderer_d3d11` sibling and
*(windows)* in `gpui_platform_windows`; the rest are in this core:

- Grid template styles (`Style::grid_template_*`).
- fx capture/composite (DirectX + Blade), ordered compositing,
  transformed hit-testing, procedural `GradientQuad`, blur
  quality modes, inner shadow/glow.
- Structural generated element ids for id-less elements.
- Input-modality tracking (`Window::shows_focus_visible`),
  `FocusHandle::focus_id`, `GlobalElementId: Clone`.
- *(renderer)* User custom fragment shaders (runtime HLSL compile on
  DirectX, pipeline cache bounded at 32, `Window::validate_custom_shader`
  diagnostics).
- Windows UI Automation provider (vendored sibling
  `gpui_platform_windows/src/uia.rs`: `WM_GETOBJECT` fragment tree
  + control patterns over the `UiaSnapshotNode` snapshot;
  `Win32_UI_Accessibility` feature).
- IME: composition/candidate window position refresh on every
  `WM_IME_COMPOSITION` update (sibling `gpui_platform_windows/src/events.rs`).
- Typography completion: letter/word spacing in shaping
  (cluster-wise, cache-keyed), whitespace modes
  (Pre/PreWrap/PreLine/BreakSpaces + collapse in `shape_text`),
  word-break modes, overline + decoration line kinds
  (solid/double/dotted/dashed/wavy), offset text shadow with
  bounded multi-tap blur. (`TextStyle`/`TextRun`/`FontRun`
  gain fields; zero values keep upstream behaviour.)
- Independent ordering + pointer transparency:
  `HitboxBehavior::Transparent`, per-hitbox stacking levels
  sorted at frame finish (pre-deferred range only; prepaint,
  focus, and accessibility registration stay structural),
  `Style::pointer_events` with inheritance in `Div`,
  scroll-context recording (`Window::scroll_contexts`) for
  raw-GPUI sticky resolution, element-path layout recording
  already above.
- Grid: `Style::justify_items`/`justify_self`, `grid_rtl`
  (column-track reversal in conversion — explicit/named/auto
  placements mirror through Taffy itself).
- *(renderer)* Multi-texture custom shaders: `CustomQuad` gains
  `texture2/3_hash + sampler2/3_packed` (mirrored in the HLSL
  prelude); renderer binds `t3/s2`, `t4/s3`, unbinds after;
  primary user texture moved to its documented `t2` slot
  (was overwriting the `t1` structured buffer).
- *(renderer)* Device-loss hardening: recovery clears PlainUI custom
  pipeline/texture/sampler caches + instance buffer and bumps
  a device-generation counter; `Window::fx_device_generation`
  / `fx_feature_level` / `fx_adapter_name` expose capability
  facts captured at device creation.
- *(renderer)* CSS blend modes: `FxCapture.blend_mode` + `FxQuad.pad2`;
  backdrop region copied to the blur texture as `t_blend`,
  W3C formulas in `fx_quad_fragment` (DirectX only).
- Negative z-index paint phase: `Style::paint_split` +
  `Interactivity::paint_split` (callback runs pre-background
  and for content); `Div::paint` paints negative-z children
  after shadows, before its own background (CSS semantics),
  inside the same opacity/mask/text-style contexts.
  `Interactivity::paint` signature/behaviour unchanged.
- `Window::request_animation_frame` outside a rendered view (event
  handlers) falls back to a full window refresh instead of unwrapping
  an empty `rendered_entity_stack` in `current_view()` (which aborted
  the process across the platform callback boundary on popover open).
- Layout engine completion (Native Layout Engine package):
  `Style::z_index` (recorded per layout node; `Div` and PlainUI
  containers paint/hit-test in stable ascending z order),
  `Position::Fixed`/`Position::Sticky` (Taffy-mapped to
  absolute/relative; true pinning is PlainUI prepaint work),
  viewport/container length units (`DefiniteLength::Viewport*` /
  `Container*`, `vw/vh/vmin/vmax/cqw/cqh/cqmin/cqmax` constructors,
  resolved against the window viewport / a push-pop container
  context stack during Taffy conversion),
  `Window::with_cleared_content_mask` (fixed content inside scroll
  containers), element-path→layout recording +
  `Window::parent_layout_bounds` (sticky containing-block
  constraints).
