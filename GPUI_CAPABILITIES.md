# GPUI Capabilities — Research Record for PlainUI Phase 0

> Status: research baseline, 2026-12-07. This document describes what was
> verified in source code, what was not found in the inspected source, and
> what PlainUI therefore still has to build. It is **not** a promise that
> any PlainUI feature below exists — in Phase 0, none of them do yet.

## 1. Method and baselines

Two GPUI baselines were inspected:

| Baseline | Identifier | How it was inspected |
| --- | --- | --- |
| **Pinned (used by PlainUI Phase 0)** | `gpui = "=0.2.2"` from crates.io (released 2025-10-22) | The published crate source in the local Cargo registry (`gpui-0.2.2`), including `src/elements/`, `src/platform.rs`, `src/style.rs`, `src/color.rs`, `src/input.rs`, `src/window.rs`, and `examples/input.rs`. Compiled and test-linked successfully on Windows with rustc 1.95.0. |
| **Current upstream `main` (not used)** | `zed-industries/zed@fb4fcc2084f0fe9015d68f2abac6b162c85bfd93` | A sparse, depth-1 clone restricted to `crates/gpui*`, inspected directly. **Not adopted**: that revision's `rust-toolchain.toml` requires rustc **1.100.0**, and its `gpui_macros` uses the unstable `trim_prefix_suffix` feature, so it does not compile with the available stable 1.95.0 toolchain. |

Key consequence: several capabilities that exist on `main` (physical
springs, `container_query`, `App::reduce_motion`, the split
`gpui_platform` crate, AccessKit-based accessibility roles) are **absent
from the pinned 0.2.2**. Every verdict below therefore distinguishes:

- **Native in pinned 0.2.2** — verified in the published source.
- **Main only** — verified on `main` at the rev above, absent in 0.2.2;
  usable only after a deliberate GPUI upgrade (see §12).
- **Not found in GPUI (inspected)** — no implementation was found in the
  inspected files; PlainUI must provide it, or GPUI upstream must.
  Wording is deliberately “not found in the inspected source”, not a
  universal claim about every GPUI-adjacent crate.
- **Partial** — a mechanism exists, but there is no ready-made,
  component-level feature; application/example code assembles it.

Upstream references point at GitHub paths on `main` unless marked
“(0.2.2)”. Line numbers drift quickly in GPUI; symbol names are the
stable reference.

## 2. Architecture and rendering model

| Area | Verdict | Evidence / notes |
| --- | --- | --- |
| Hybrid immediate + retained model | Native in pinned 0.2.2 | GPUI's own README (0.2.2 and `main`): state lives in entities (`Entity<T>`), each frame rebuilds the element tree from `Render::render`, and elements go through `request_layout → prepaint → paint` (`crates/gpui/src/element.rs`). PlainUI must design for rebuild-per-frame: cheap, allocation-light element construction matters. |
| GPU-accelerated rendering, no WebView/browser engine | Native in pinned 0.2.2 | GPUI renders directly to the GPU per platform (Metal on macOS, Direct3D/DirectWrite on Windows, wgpu on Linux) and never embeds a browser. This directly satisfies PlainUI's “no HTML/CSS/JS/WebView” constraint. |
| Platform implementations inside the `gpui` crate | Native in pinned 0.2.2; **changed on main** | In 0.2.2, `current_platform()` in `src/platform.rs` selects `MacPlatform`/`WindowsPlatform`/Linux internally and `Application::new()` needs no extra crate. On `main` the backends were split into `gpui_macos`, `gpui_windows`, `gpui_linux`, `gpui_wgpu`, `gpui_web`, fronted by a new `gpui_platform` crate (`gpui_platform::application()`). PlainUI's upgrade path must absorb this split. |
| Custom low-level elements | Native in pinned 0.2.2 | The `Element` trait (`request_layout`/`prepaint`/`paint`) plus `canvas` (`src/elements/canvas.rs`, `pub fn canvas`) allow fully custom painting. This is the escape hatch PlainUI effects (glow, shine, ripple) will need where no style primitive exists. |
| Scene-graph painting primitives | Native in pinned 0.2.2 | `Window::paint_quad`, `paint_path`, `paint_shadows`/`paint_drop_shadows` (main), `Fill`, `Bounds`, `Path` etc. in `src/window.rs` / `src/scene.rs`. |

## 3. Layout

| Area | Verdict | Evidence / notes |
| --- | --- | --- |
| Flexbox, CSS-grid-style layout, block layout | Native in pinned 0.2.2 | GPUI depends on **Taffy** (0.2.2: `taffy = "=0.9.0"` in its `Cargo.toml`; main: `taffy` with `flexbox`, `grid`, `block_layout` features, `src/taffy.rs`). `Style` (`src/style.rs`) exposes `display`, flex direction/wrap/grow/shrink/basis, alignment, gaps, `grid_cols`/`grid_rows`/`grid_location`, min/max size, aspect ratio. PlainUI should expose/map these, not reimplement layout. |
| Percentage / relative sizes, min/max constraints | Native in pinned 0.2.2 | `Length`, `DefiniteLength`, `relative()` in `src/geometry.rs` / `src/style.rs`. |
| Absolute positioning, inset | Native in pinned 0.2.2 | `Position`, `inset` edges in `Style`. |
| Overflow, scrolling containers | Native in pinned 0.2.2 | `Overflow` (`Visible`/`Hidden`/`Scroll`/`Auto`-style variants in `src/style.rs`), `scrollbar_width`, `allow_concurrent_scroll`; `uniform_list` and `list` elements for virtualised scrolling (`src/elements/uniform_list.rs`). |
| Tracked scrolling (`ScrollHandle`) | Native in pinned 0.2.2 | `StatefulInteractiveElement::overflow_y_scroll` / `overflow_x_scroll` / `track_scroll(&handle)` (`src/elements/div.rs`); `ScrollHandle::{offset,set_offset,max_offset,bounds}` — offset is ≤ 0, `-offset` is the scrolled amount. PlainUI uses this for `ScrollArea` scrollbars and Textarea caret tracking (verified by tests against the pin). |
| Responsive breakpoints (window-width-driven styles) | **Not found in GPUI (inspected)** | GPUI offers the inputs — `Window::viewport_size()` and `Window::scale_factor()` (`src/window.rs`) — but no breakpoint/query system. PlainUI must build breakpoint evaluation on top of viewport size; this is a core planned subsystem. |
| Container queries | **Main only** (absent in 0.2.2) | `main` adds `container_query` (`crates/gpui/src/elements/container_query.rs`): a render callback receiving the laid-out `Size<Pixels>` of the element itself. Note its documented limitation: children cannot influence the element's own size. If PlainUI stays on 0.2.2, container queries must be implemented in PlainUI (e.g. via a custom `Element` that reads its bounds in `prepaint` — the exact mechanism GPUI's own element uses, so it is feasible without forking). |
| Deferred overlay measurement/painting | Native in pinned 0.2.2 (pattern) | Custom `Element`s can measure children via `window.layout_bounds(layout_id)` in `prepaint` and paint at computed offsets with `window.with_element_offset`; `deferred(...)` elements paint after the main tree, outside parent clipping. This is the exact mechanism GPUI's own `anchored` element uses (`src/elements/anchored.rs`: absolute-style layout, child-bounds measurement, offset prepaint). PlainUI's overlay engine builds on it (source-verified; runtime behaviour owner-verification pending). |
| Per-element persistent state | Native in pinned 0.2.2 | `Window::with_element_state(global_id, …)` (`src/window.rs`): state keyed by `(GlobalElementId, TypeId)` survives across frames only while the element keeps being rendered (`accessed_element_states` carry-over); dropping out of the tree drops the state. `GlobalElementId` is the ancestor element-id path, assigned when `Element::id()` returns `Some` — stateless elements receive `None` (`with_optional_element_state` exists for them). PlainUI tooltips key runtime state this way (source-verified; runtime owner-verification pending). |
| Timers/tasks from elements | Native in pinned 0.2.2 | `App::spawn` / `Window::spawn` with `AsyncApp`/`AsyncWindowContext`; `BackgroundExecutor::timer(Duration)`; dropping a `Task` cancels it immediately unless detached (`src/executor.rs`). `FocusHandle::is_focused(window)` reports keyboard focus (no focus-visible distinction in 0.2.2). Used for tooltip hover/hide delays and focus triggering (source-verified). |
| Grid template tracks | **Not found in pinned 0.2.2** | `Style` exposes only `grid_cols`/`grid_rows` counts (`src/style.rs`) plus `Display::Grid`; no template/fr sizing (Taffy supports it, GPUI does not surface it). PlainUI `Grid` is honest about counts+gaps only. |
| SVG icons / assets | Native in pinned 0.2.2 | `gpui::svg()` element + `AssetSource::{load,list}` (`src/elements/svg.rs`, `src/assets.rs`); register via `Application::with_assets`. GPUI rasterizes/caches SVGs itself. PlainUI serves its icon set this way (source-verified). |
| Focus/blur element events | Partial in pinned 0.2.2 | No element `on_focus`/`on_blur` callbacks; entity-level `Context::on_focus/on_blur/on_focus_in` listeners exist (`src/app/context.rs`) returning subscriptions. PlainUI element components observe `FocusHandle::is_focused` transitions in prepaint instead. No focus-visible distinction. |
| Viewport size / scale at layout | Native in pinned 0.2.2 | `Window::viewport_size()` and `Window::scale_factor()` are available during `request_layout`/`prepaint`, enabling layout-time responsive evaluation without timers. |
| DPI / scale factor | Native in pinned 0.2.2 | `Window::scale_factor()`, device-pixel rounding helpers in `src/util.rs` (main). Layout internally rounds to device pixels. PlainUI's responsive/DPI work should consume `scale_factor()` rather than tracking`) platform windows itself. |
| Window resize notification | Native in pinned 0.2.2 | Platform windows report `on_resize(Size<Pixels>, scale)` (`src/platform.rs`, wired in `src/window.rs`); `viewport_size()` reflects the new size on the next frame. There is no element-level “resize event” callback — size is read during layout/prepaint. PlainUI breakpoint/container logic must therefore be evaluated during render, not via resize callbacks. |
| Fixed / sticky positioning | *pinned 0.2.2 + PlainUI patch* (PlainUI engine) | Upstream `Position` (`src/style.rs`) has only Relative/Absolute; the patch adds `Fixed`/`Sticky` variants mapped to absolute/relative for Taffy (`src/style.rs` `From<Position>`, `src/taffy.rs`). True pinning is PlainUI prepaint work (`Fixed`/`Sticky` elements, `POSITIONING.md`) using the patch's `Window::with_cleared_content_mask`, `Window::parent_layout_bounds` (element-path→layout recording in `src/element.rs` + `src/taffy.rs`), and `Window::with_element_offset`. |
| Z-index / stacking order | *pinned 0.2.2 + PlainUI patch* | Patch adds `Style::z_index` (`src/style.rs`, refinable), per-node recording in `TaffyLayoutEngine` (`src/taffy.rs`), `Window::z_index_for_layout`, stable sibling iteration ordering in `Div` prepaint/paint (`src/elements/div.rs`), and split-phase paint (`Style::paint_split` / `Interactivity::paint_split` in `src/style.rs`/`src/elements/div.rs`) so negative-z children paint behind the parent's background. Layout unaffected; paint + hit-test order follow z. See `STACKING.md`. |
| Viewport / container units | *pinned 0.2.2 + PlainUI patch* | Patch adds `DefiniteLength::Viewport{Width,Height,Min,Max}` / `Container{Width,Height,Min,Max}` (`src/geometry.rs`, constructors `vw/vh/vmin/vmax/cqw/cqh/cqmin/cqmax`), resolved during Taffy conversion (`src/taffy.rs`) against the window viewport (passed through `Window::request_layout`) and a push/pop container-context stack (`Window::push_container_context`). No container active ⇒ viewport fallback. |
| Intrinsic box keywords (min/max/fit-content) | *pinned 0.2.2 + PlainUI patch* | Patch adds `Length::{MinContent,MaxContent,FitContent}` (`src/geometry.rs`); Taffy 0.9 `Dimension` itself has no intrinsic keywords, so conversion starts at auto and `TaffyLayoutEngine::compute_layout` re-measures flagged subtrees under min/max-content available space, pins measured sizes via `set_style`, and recomputes the root once (only when intrinsic sizes are used). PlainUI's `Intrinsic` wrapper remains for measured-root composition. |
| Pointer-events hit transparency | *pinned 0.2.2 + PlainUI patch* | Patch adds `Style::pointer_events` (`PointerEvents::{Auto,None}`, `src/style.rs`), styled helper, inheritance stack in `Div::request_layout`, `HitboxBehavior::Transparent` skipped by hit-testing (`src/window.rs`), and scroll-context recording (`Window::scroll_contexts`) for sticky resolution. |
| Letter/word spacing, whitespace modes, text shadow, overline | *pinned 0.2.2 + PlainUI patch* | Patch adds `TextStyle::{letter_spacing,word_spacing,overline,text_shadow,word_break}`, `WhiteSpace::{Pre,PreWrap,PreLine,BreakSpaces}`, `DecorationLineStyle`, cluster-wise spacing adjustment in the line-layout cache (`src/text_system/line_layout.rs`), collapse transformation in `shape_text`, and overline/shadow/line-kind painting in `text_system/line.rs`. |

## 4. Styling

| Area | Verdict | Evidence / notes |
| --- | --- | --- |
| Tailwind-style fluent styling on elements | Native in pinned 0.2.2 | The `Styled` trait (`src/styled.rs`) plus proc-macro-generated helpers (`style_helpers!`, margin/padding/position/cursor/border/box-shadow method macros in `gpui_macros`). GPUI itself is already Tailwind-inspired; PlainUI's utility system must extend, not duplicate, this. |
| Style refinement / conditional composition | Native in pinned 0.2.2 (mechanism) | `StyleRefinement` (derive-`Refineable`, `src/style.rs`) selectively overrides fields of a `Style`; interactivity applies refinements for states (below). A general-purpose “conditional style if …” combinator beyond GPUI's `when`-style builders and state refinements is a PlainUI responsibility. |
| Backgrounds: solid, two-stop linear gradient, patterns | Native in pinned 0.2.2 | `Fill::Color(Background)`; `Background` (`src/color.rs`) supports solid, `linear_gradient(angle, from, to)` with two `LinearColorStop`s, `pattern_slash`, `checkerboard`. Multi-stop (>2) gradients were **not found** in the inspected `Background` (fixed `[LinearColorStop; 2]`). |
| Gradient interpolation colour space | Native in pinned 0.2.2 | `ColorSpace::{Srgb, Oklab}` (`src/color.rs`, 0.2.2 and main) — gradients can interpolate in Oklab. This is interpolation support, **not** a public Oklch colour type: no `Oklch` type or conversion API was found in the inspected `color.rs`. |
| Box shadows (incl. inset, blur, spread) | Native in pinned 0.2.2 | `Style.box_shadow: Vec<BoxShadow>` with `BoxShadow::new(...).blur_radius(...).spread_radius(...).inset()` (`src/style.rs`); painted in `src/window.rs`. |
| Border width/style/radius, opacity | Native in pinned 0.2.2 | `border_widths`, `border_style`, `corner_radii`, `opacity` on `Style`; generated builder macros in `gpui_macros`. |
| Backdrop blur / CSS-style filters | **Not found in GPUI (inspected)** | No `backdrop_blur`/filter style was found in `src/style.rs`/`src/styled.rs` in either baseline. (Shadow *blur radius* exists and is unrelated.) PlainUI glow/blur-style effects will need `canvas`/custom `Element` painting; true backdrop blur may be impossible without GPUI support — treat as unverified until prototyped. |
| Element transforms (translate/rotate/scale as style) | **Not found in GPUI (inspected)** | No `rotate`/`scale`/transform style helper was found in `src/style.rs`/`src/styled.rs` in either baseline. Scale/lift effects must be approximated via layout size/position changes, custom elements, or a future GPUI upgrade. This is a flagged risk for the effects roadmap (§10). |
| Semantic/design tokens, themes | **Not found in GPUI** | GPUI has raw colours (`Rgba`, `Hsla`) and no token/theme system. Like breakpoint logic, theming is entirely a PlainUI layer (planned; see `ARCHITECTURE.md`). GPUI's own Zed `ui` crate themes are not part of the `gpui` crate. |

## 5. Colour

| Area | Verdict | Evidence / notes |
| --- | --- | --- |
| `Rgba` (float RGBA) with `rgb()`/`rgba()` hex constructors | Native in pinned 0.2.2 | `src/color.rs`: `rgb(hex)`, `rgba(hex)`, `Rgba { r, g, b, a }`. |
| `Hsla` (float HSLA) | Native in pinned 0.2.2 | `src/color.rs`: `Hsla { h, s, l, a }` with conversions to/from `Rgba`. |
| Opacity / alpha manipulation, blending | Native in pinned 0.2.2 | `Rgba::alpha()`, `Rgba::opacity()`, `Rgba::blend()`; `Hsla::alpha()`, `Hsla::opacity()`, `Hsla::blend()`; `Background::opacity()`; `LinearColorStop::opacity()`. |
| Perceptually-uniform colour definition (OKLCH-based palette authoring) | **Not found in GPUI (inspected)** | Only gradient Oklab interpolation exists (above). PlainUI's own original, perceptually-balanced palette will need its own colour math (e.g. OKLCH definitions converted to `Rgba`/`Hsla` at the boundary). No third-party palette is imported or copied. |
| CSS colour parsing (`#rrggbb` strings) | Native in pinned 0.2.2 | `Rgba` implements string (de)serialisation for `#rrggbb[aa]` (`src/color.rs`), but GPUI has no runtime CSS parser — consistent with PlainUI's no-CSS rule. |

## 6. Text, typography, selection, editing

| Area | Verdict | Evidence / notes |
| --- | --- | --- |
| Text shaping/layout (font fallback, wrapping, truncation, alignment) | Native in pinned 0.2.2 | `TextSystem` (DirectWrite on Windows, CoreText/macOS font stack, font-kit/cosmic-text-family on Linux) in `src/text_system.rs`; `TextStyle`/`TextStyleRefinement`, `WhiteSpace`, `TextOverflow`, `TextAlign` in `src/style.rs`; `text` element with runs, decorations, wrapping (`src/elements/text.rs`, `examples/text.rs`, `examples/text_layout.rs`, `examples/text_wrapper.rs`). |
| Rich text runs with per-run style, underline/strikethrough | Native in pinned 0.2.2 | `TextRun`, highlighted runs in the text element (`src/elements/text.rs`). |
| Selectable text as a ready-made component | **Partial — not provided** | The text element supports `on_click`/`on_hover` (0.2.2 `src/elements/text.rs`), and GPUI's `examples/input.rs` implements mouse selection, caret movement, and clipboard actions **in example code** (`is_selecting`, `selected_range`, `last_layout: ShapedLine`). There is no built-in “selectable text” widget in either baseline inspected. PlainUI must build selectable text itself on top of shaped-line geometry (index ↔ x mapping) — feasible, as the example proves, but it is real PlainUI work, including grapheme/word boundaries and Unicode handling. |
| Text input (caret, selection, editing) | Partial — framework hooks only | `EntityInputHandler`/`InputHandler` (`src/input.rs`): `text_for_range`, `selected_text_range`, `marked_text_range`, `replace_text_in_range`, `replace_and_mark_text_in_range`, `bounds_for_range` — i.e. the OS text-input (IME) protocol surface. Caret rendering, blinking, mouse selection, and key handling are **application/example responsibilities**: see `examples/input.rs` (0.2.2) and `examples/view_example/example_editor.rs` (main), which implement caret/selection painting with `ShapedLine`. Zed's editor additionally has a `BlinkManager` (`crates/editor/src/blink_manager.rs`, **not** part of the `gpui` crate) — PlainUI must implement its own caret blink; `Window::request_animation_frame`-style scheduling and timers exist, but no blink primitive was found in `gpui` itself. |
| IME / marked text | Native in pinned 0.2.2 (protocol) | `marked_text_range`, `replace_and_mark_text_in_range`, `unmark_text` on `InputHandler` (`src/input.rs`); platform IME handling in `src/platform/windows/events.rs`, macOS and Linux window code. Correctness on each OS still needs PlainUI-level end-to-end verification when the text-input subsystem is built. |
| Clipboard (read/write, string entries) | Native in pinned 0.2.2 | `App::read_from_clipboard()` / `App::write_to_clipboard(ClipboardItem)` (`src/app.rs`); `ClipboardItem { entries }`, `ClipboardEntry` in `src/platform.rs`. Used by `examples/input.rs` for copy/cut/paste actions. |
| Smooth/animated caret | **Not in pinned 0.2.2; main-editor only** | Zed's editor gained an optional smooth-cursor animation (`crates/editor/src/cursor_animation.rs`, spring-based, opt-in, respects reduced motion) — that is editor code, not `gpui`, and it is also `main`-only. PlainUI must design its own caret motion on the pinned version. |

## 7. Events and interaction

| Area | Verdict | Evidence / notes |
| --- | --- | --- |
| Click, mouse down/up (per-button and any-button, capture & bubble) | Native in pinned 0.2.2 | `InteractiveElement`/`StatefulInteractiveElement` in `src/elements/div.rs`: `on_mouse_down`, `on_mouse_up`, `on_click` (`ClickEvent`, includes click count), `capture_*` variants, `on_mouse_down_out`/`on_mouse_up_out`. |
| Hover enter/leave, hover style, group hover | Native in pinned 0.2.2 | `on_hover(bool)` listener, `hover(|style| …)` and `group_hover(name, …)` style refinements, `HoverListenerMode` (main adds `hoverable_tooltip`). Enter/leave are expressed via the boolean hover callback and `on_mouse_exit` (main). |
| Mouse move, drag move, drag & drop (typed payloads, `can_drop`, drag-over styles) | Native in pinned 0.2.2 | `on_mouse_move`, `on_drag_move<T>`, `on_drag`, `on_drop<T>`, `can_drop`, `drag_over`/`group_drag_over` in `src/elements/div.rs`; `DragMoveEvent<T>`, `AnyDrag` in `src/interactive.rs`. Platform file drag (`FileDropEvent`) exists on main (`on_file_drop_exit`). |
| Scroll wheel / scroll events, pinch gestures | Native in pinned 0.2.2 | `on_scroll_wheel` in 0.2.2 (renamed `on_scroll` on main), `on_pinch`/`capture_pinch` (main). |
| Keyboard: raw key down/up, modifiers-changed | Native in pinned 0.2.2 | `on_key_down`, `on_key_up` in `src/elements/div.rs`; `KeyDownEvent`/`KeyUpEvent`, `ModifiersChangedEvent` in `src/platform.rs` / `src/interactive.rs`. |
| Actions & keymap (keystroke → logical action, key contexts, multi-stroke bindings) | Native in pinned 0.2.2 | `actions!` macro, `Action` trait, `KeyContext`, `Keymap`, key dispatch with capture/bubble phases (`src/key_dispatch.rs`, `src/keymap.rs`, docs `crates/gpui/docs/key_dispatch.md`). This is GPUI's application-level keyboard model; PlainUI components should expose *actions* and let apps bind keys, rather than hard-coding keystrokes. |
| Event propagation control (capture/bubble, stop, propagate) | Native in pinned 0.2.2 | `DispatchPhase::{Capture, Bubble}` (`src/window.rs`); `App::stop_propagation()` / `App::propagate()` (`src/app.rs`); actions can be captured before normal dispatch (`capture_action`, main; `on_action` in 0.2.2). This is the backbone PlainUI's event layer must reuse rather than re-invent. |
| Pointer enter/leave as distinct named events | Partial | Mouse-enter is the `true` case of `on_hover`; explicit `on_mouse_exit` exists on main. PlainUI can present a uniform enter/leave surface over these primitives. |
| Form-level events (change/input/submit) | **Not found in GPUI** | GPUI has no form semantics; value-change events are PlainUI component responsibilities built on actions/callbacks. |
| Window events (resize, focus/blur of window) | Native in pinned 0.2.2 (platform level) | `on_resize` (above), window activation/focus handling in `src/window.rs`; element focus/blur via `FocusHandle` (§8). |
| Touch / gesture events beyond pinch | Partial / main | `src/gestures.rs` (main) implements gesture recognition; depth of parity across platforms was not verified in Phase 0. PlainUI should not promise touch-specific behaviour until verified per platform. |

## 8. Focus and keyboard navigation

| Area | Verdict | Evidence / notes |
| --- | --- | --- |
| Focus handles, focus/blur, programmatic focus | Native in pinned 0.2.2 | `FocusHandle`, `Focusable` trait, `Window::focus(&FocusHandle, cx)`, `is_focused` (`src/window.rs`); `track_focus(&handle)` on `InteractiveElement`. |
| Tab order / tab stops | Native in pinned 0.2.2 | `tab_stop(bool)`, `tab_index(isize)`, `tab_group()` (`src/elements/div.rs`); tab-stop collection in `src/tab_stop.rs`. |
| Focus / focus-visible styling | Focus: pinned 0.2.2. Focus-visible: **main only** | 0.2.2: `focus(f)` style refinement when the tracked handle is focused. `main` adds `focus_visible(f)` — applied only for keyboard navigation, explicitly modelled on CSS `:focus-visible` (`src/elements/div.rs`, `examples/focus_visible.rs` on main). On the pinned version PlainUI must detect keyboard-vs-mouse focus itself (e.g. via key/action listeners + focus events) to reproduce `:focus-visible` semantics. |
| Active/pressed styling | Native in pinned 0.2.2 | `active(f)` on `StatefulInteractiveElement` (mouse-down state), plus `group_active` (main). |
| Disabled / checked / selected / loading / validation states | **Not found in GPUI** | GPUI knows focus/hover/active/drag-over. Semantic component states are PlainUI design responsibilities (modelled as state → style-refinement mappings). |

## 9. Cursors (pointer shapes)

| Area | Verdict | Evidence / notes |
| --- | --- | --- |
| Cursor kinds: arrow/default, pointer, text (I-beam), grab/grabbing, crosshair, move/closed-hand, not-allowed, wait-class, resize ×8+, vertical-text, alias/copy/context-menu | Native in pinned 0.2.2 | `CursorStyle` enum (`src/platform.rs`, 0.2.2 lines ~1408+; identical set on main): `Arrow`, `IBeam`, `Crosshair`, `ClosedHand` (grabbing), `OpenHand` (grab), `PointingHand` (pointer), `ResizeLeft/Right/LeftRight/Up/Down/UpDown/UpLeftDownRight/UpRightDownLeft/Column/Row`, `IBeamCursorForVerticalLayout`, `OperationNotAllowed`, `DragLink`, `DragCopy`, `ContextualMenu`. Note: there is no dedicated “wait/busy” variant in the inspected enum; `IBeamCursorForVerticalLayout` and drag variants cover most planned needs. Per-platform mappings verified in source: Windows (`gpui_windows/src/util.rs::load_cursor`, collapsing some variants onto shared `HCURSOR`s), macOS (`gpui_macos/src/window.rs` NSCursor mapping), Linux Wayland (`gpui_linux/src/linux/wayland.rs::to_shape`) and X11 (`gpui_linux/src/linux/x11/client.rs`). Some variants share OS cursors on Windows — a platform-faithfulness nuance PlainUI docs must not overpromise. |
| Per-element cursor (`cursor_*` helpers) | Native in pinned 0.2.2 | `cursor_style_methods!` macro (`gpui_macros`) generates `cursor()`, `cursor_pointer()`, `cursor_text()`, `cursor_grab()`, `cursor_grabbing()`, `cursor_move()`, `cursor_not_allowed()`, `cursor_crosshair()`, resize helpers, etc., setting `Style.mouse_cursor`. `Window::set_cursor_style` applies it from the hovered hitbox. **PlainUI does not need to build cursor selection — only expose/map it.** |

## 10. Motion, animation, effects

| Area | Verdict | Evidence / notes |
| --- | --- | --- |
| Time-based element animation (`with_animation`) | Native in pinned 0.2.2 | `AnimationExt::with_animation`/`with_animations` (`src/elements/animation.rs`): `Animation { duration, oneshot, easing: Rc<dyn Fn(f32)->f32> }`, `.repeat()`, chained animations, animator closure `Fn(Self, f32) -> Self`. Re-renders happen on animation frames driven by the platform loop. |
| Easing functions | Native in pinned 0.2.2 (small set) | `linear`, `quadratic`, `ease_in_out`, `ease_out_quint()`, and combinator `bounce(easing)` (`src/elements/animation.rs`). Custom easings are trivially possible (`with_easing(impl Fn(f32)->f32)`), which is how PlainUI will add cubic-bezier-style curves if needed. |
| Physical spring animation (`with_spring`, `SpringConfig`) | **Main only** (absent in 0.2.2) | Main adds `SpringConfig { stiffness, damping, mass }` with an analytic damped-harmonic-oscillator step (`crates/gpui/src/spring.rs`) and `AnimationExt::with_spring` preserving velocity across retargets; `examples/animation.rs` (main) demos it. On pinned 0.2.2, PlainUI spring effects must be implemented either as easing functions or as custom animated state — a known gap that argues for the GPUI upgrade gate (§12). |
| Animation frame scheduling / `max_fps` caps / step easing | Main only (partially) | Main's `Animation` adds `synced` (shared-clock repeat), `max_fps`, and `steps` (CSS `steps()`-like). Absent in 0.2.2. |
| Reduced motion | **Main only** (absent in 0.2.2) | Main: `App::reduce_motion()`/`set_reduce_motion(bool)` (`src/app.rs`); `AnimationExt` automatically renders a static end/start state and schedules no frames when set (`src/elements/animation.rs` doc comment + tests); animated SVG/GIF elements also check it. In 0.2.2 no `reduce_motion` symbol was found. PlainUI on the pinned version must query OS settings itself and gate its own animations — and cannot rely on GPUI doing it. |
| Effects: glow, lift, ripple, shine, shimmer, pulse, shake… | **Not in GPUI** (composable from primitives) | GPUI provides the building blocks — opacity, shadows, gradients, `canvas` custom painting, animation closures — but no named effects. E.g. pulse/shimmer = repeating animation over opacity/gradient; shake = animation over inset/translation-via-layout; ripple/shine/glow need canvas or layered elements. All are PlainUI designs; none should be assumed cheap — each needs a paint-cost check (see `DESIGN_PRINCIPLES.md`, performance). |
| Hover-triggered transitions between styles | Partial | GPUI state refinements (`hover`, `active`, `focus`) switch styles discretely per frame; there is no built-in CSS-transition interpolation between the refinement and the base style in the inspected source. Smooth state transitions are a PlainUI motion-layer responsibility (interpolate the animated property values explicitly). Unverified further: whether any implicit transition exists for specific properties — flag for implementation-phase prototyping. |
| Element-state persistence + paint offset (PlainUI motion runtime) | Native in pinned 0.2.2 | `Window::with_element_state` (`src/window.rs`, keyed `(GlobalElementId, TypeId)`, state dropped with the element) and `Window::with_element_offset` (element-offset painting; also used by `src/elements/deferred.rs`/`anchored.rs`). GPUI's own `AnimationElement` (`src/elements/animation.rs`) advances state in `request_layout` from `Instant` start + `request_animation_frame`. PlainUI's Motion Engine builds on exactly these: opacity at layout (previous sample), translation at paint (current sample). |
| Linear gradients + shadows (effects primitives) | Native in pinned 0.2.2 | `linear_gradient(angle, from, to)` / `linear_color_stop` / `Background` (`src/color.rs`; `BackgroundTag::LinearGradient`); `BoxShadow { color, offset, blur_radius, spread_radius }` list in `Style.box_shadow` (`src/style.rs`). Two-stop linear only. |
| Scale/rotation transforms, blur, backdrop blur, radial gradients, colour filters | **Not in upstream 0.2.2; real via PlainUI vendored patch** | Upstream has no setters/fields (see previous verdict evidence); the patch adds capture-scene + fx-quad compositing (ordered by draw order, transformed hit-testing) to the DirectX (`directx_renderer.rs`, HLSL) and Blade (`blade_renderer.rs`, WGSL) renderers, plus procedural `GradientQuad` gradients, blur quality modes (incl. separable high), inner shadow/glow, user custom fragment shaders (runtime HLSL compile, DirectX only), structural generated element ids for id-less elements, input-modality tracking for focus-visible, and a `FocusHandle::focus_id` accessor. Metal ignores fx/gradient/custom primitives (capability-gated). Grid templates were patched the same way (`Style::grid_template_*`). See `RENDERING_CAPABILITIES.md` and `vendor/gpui/README-PLAINUI.md`. |
| PlainUI analytic springs | PlainUI-implemented on pinned 0.2.2 | `SpringConfig::eval` solves the damped oscillator analytically per regime in `motion.rs` (GPUI's own `with_spring` remains main-only, row above). Velocity-continuous retargeting is provided for style transitions via `TransitionDriver` (samples current interpolated style); `AnimatedView` springs follow the from-rest analytic trajectory by elapsed time. |
| Frame scheduling from inside draw | Native in pinned 0.2.2 (with a trap) | `Window::refresh()` (`src/window.rs:1367`) checks `invalidator.not_drawing()` — **a no-op during draw**; in-draw scheduling is `request_animation_frame` → `on_next_frame` (notify current view), the mechanism GPUI's own `AnimationElement` uses from `request_layout` (`src/elements/animation.rs:176`). Panels that called `refresh()` in `prepaint` silently froze on idle windows (fixed across PlainUI by audit). |
| Textured quads / image pipeline | Native in pinned 0.2.2 | `Window::paint_image(bounds, corner_radii, Arc<RenderImage>, frame_index, grayscale)` (`src/window.rs:3129`); `Image::from_bytes(ImageFormat, Vec<u8>)` + `use_render_image` asset pipeline (`src/platform.rs:1702`); sprite atlas dedups by content hash, GPU bilinear-scaled. PlainUI's advanced-gradient texture engine builds on this. |
| CSS blend modes (group compositing) | *pinned 0.2.2 + PlainUI patch* | `FxQuad.pad2` carries the blend code; the DirectX fx composite shader (`fx_quad_fragment` in `src/platform/windows/shaders.hlsl`) evaluates the W3C formula against a backdrop copy in the blur texture (`t_blend`). Content-capture path only; Blade ignores the code (normal composite). See `GPU_ARCHITECTURE.md`. |
| Device generation / feature level / adapter | *pinned 0.2.2 + PlainUI patch* | `Window::fx_device_generation` (increments on device-loss recovery), `fx_feature_level` (raw `D3D_FEATURE_LEVEL`), `fx_adapter_name`; device-loss recovery clears PlainUI custom pipeline/texture/sampler caches. Defaults on `PlatformWindow` return 0/empty elsewhere. |
| Scene readback / render-to-texture / custom shaders / transform stack | **Not found in inspected source** (pinned 0.2.2 upstream) | `Scene` primitives are inserted via `Window` paint methods only (`src/scene.rs`, `src/window.rs:2782+`); no public capture, shader registration, or matrix stack exists in the 0.2.2 public surface. The vendored patch adds capture *compositing* (not CPU readback), fixed pipelines, and user custom fragment shaders on DirectX (row above; `Window::validate_custom_shader` compile diagnostics via `PlatformWindow::validate_custom_shader` in `src/platform.rs`, `compile_hlsl` in `directx_renderer.rs`, pipeline cache bounded at 32). |

## 11. Accessibility

| Area | Verdict | Evidence / notes |
| --- | --- | --- |
| Accessibility tree based on AccessKit | **Main only** (absent in 0.2.2) | Main adds `_accessibility.rs` (a full guide: roles, labels, descriptions, actions, synthetic text-node children) and `StatefulInteractiveElement::{role, accessibility_id, aria_label, …}` (`src/elements/div.rs`), backed by the `accesskit` crate. The pinned 0.2.2 `src/` contains no `_accessibility.rs` and no `role()`/`aria_label()` API (verified by directory listing and grep). |
| Consequence for PlainUI | — | On pinned 0.2.2 PlainUI **cannot** offer screen-reader semantics through GPUI. Options, in order: (1) treat a11y as blocked-on-upgrade and design component APIs so roles/labels can be attached later without breaking changes; (2) upgrade GPUI (needs rustc 1.100 toolchain, §12). Phase 0 records this as the single largest capability gap of the pinned baseline. Keyboard operability (focus, tab order, actions) *is* available now and must not regress. |
| Windows UIA provider (PlainUI vendored patch) | *pinned 0.2.2 + patch* | `vendor/gpui/src/platform/windows/uia.rs` (`UiaProvider`, `IRawElementProviderSimple/Fragment/FragmentRoot`, `WM_GETOBJECT` in `platform/windows/events.rs`, snapshot store `WindowsWindowState::uia_snapshot`, `Window::set_uia_snapshot` in `src/window.rs`, `UiaSnapshotNode` in `src/platform.rs`). Patterns: Invoke/Toggle/SelectionItem/ExpandCollapse/Value/RangeValue via synthetic `PlatformInput` mouse events through `callbacks.input`. Not implemented (reported honestly): UIA events, Text/Scroll/Grid patterns, runtime ids, safearray `BoundingRectangle` property. Compile-verified on Windows; runtime owner-to-verify. |
| IME candidate anchoring under transforms | *pinned 0.2.2 + patch* | Upstream `handle_ime_position` (`platform/windows/events.rs`) positions composition/candidate windows from `InputHandler::bounds_for_range` at `WM_IME_STARTCOMPOSITION` only. Patch: `handle_ime_composition` re-runs `handle_ime_position` on every composition update. PlainUI's `TextInputState::bounds_for_range` forward-maps through the captured paint transform. |

## 12. Platform support and the GPUI version decision

| Platform | Pinned 0.2.2 status | Notes |
| --- | --- | --- |
| Windows (primary for PlainUI) | Builds and links with rustc 1.95.0 (verified Phase 0: `cargo check`, `cargo test`) | Win32 windowing, DirectWrite text, Direct3D11 rendering (via `blade` in 0.2.2; `gpui_windows` crate on main). No extra features needed for `gpui` itself. |
| macOS | Not compiled in Phase 0 (no Mac host available) | 0.2.2 requires Xcode/Metal toolchain per its README. CI job is best-effort only. |
| Linux (Wayland/X11) | Not compiled in Phase 0 | Needs system windowing/font libraries; CI job is best-effort with a provisional package list. |

**Decision:** PlainUI Phase 0 pins `gpui = "=0.2.2"` (exact) from
crates.io, with `Cargo.lock` committed.

Rationale:

1. It is the latest published release and builds reproducibly with the
   tested stable toolchain (rustc 1.95.0) on the primary platform.
2. Current `main` (fb4fcc2) requires rustc 1.100.0 — not the available
   stable — and therefore cannot be the Phase 0 baseline without
   changing the project's toolchain story.
3. An exact pin plus a committed lockfile makes the pre-1.0 dependency
   reproducible instead of floating behind `version = "*"`, which
   GPUI's own README suggests but which would silently pull breaking
   API changes.

**Upgrade gate (must be revisited before Phase 1 implementation):**
re-evaluate pinning a `main` revision (or a newer crates.io release)
once (a) it builds with a toolchain PlainUI is willing to require, and
(b) the `gpui` → `gpui_platform` split and other main-only APIs
(springs, container queries, reduced motion, accessibility) have been
smoke-tested on Windows. Until then, PlainUI designs must not depend on
main-only APIs. Aspects deliberately designed to be upgrade-friendly:
headless primitives over styled components, GPUI-event reuse, and an
internal style/state model that maps onto `StyleRefinement`.

Known upstream constraints accepted with this pin: GPUI is pre-1.0, API
breaks are expected between releases, and some `main` fixes/features
(accessibility, springs, container queries, reduced motion) will not
arrive until PlainUI upgrades.

### Phase 1 re-evaluation (2026-12-07): pin retained

The gate above was re-checked at the start of Phase 1:

- `git ls-remote https://github.com/zed-industries/zed.git HEAD` still
  resolves to `fb4fcc2084f0fe9015d68f2abac6b162c85bfd93` — upstream `main`
  has not moved since the Phase 0 research, and its `rust-toolchain.toml`
  still requires **rustc 1.100.0**. Phase 0 already demonstrated that this
  revision does not compile with the project's verified stable toolchain
  (rustc 1.95.0): `gpui_macros` uses the unstable `trim_prefix_suffix`
  feature (`crates/gpui_macros/src/derive_inspector_reflection.rs`).
- crates.io (`max_version`/`newest_version`) still reports **0.2.2** as
  the latest published GPUI release; there is no newer stable to upgrade
  to. The crate metadata timestamp changed without a new version.
- The attractive `main`-only changes (analytic spring stepping, native
  `container_query`, `App::reduce_motion`, AccessKit roles, the
  `gpui_platform` backend split) remain **unreleased and moving**; no
  performance comparison against them was possible or is claimed. Moving
  to them now would mean requiring a bleeding-edge toolchain and tracking
  an unreleased API — exactly what the gate forbids (“do not move merely
  because it is newer”).

**Decision: stay on `gpui = "=0.2.2"` for Phase 1.** Phase 1 systems are
designed against pinned APIs (notably `App::window_appearance()` for
system-theme following, which exists in 0.2.2) and must not depend on
main-only APIs. The gate re-opens when either a newer crates.io release
exists or `main` builds with a toolchain PlainUI is willing to require.

## 13. What PlainUI must add (summary)

Derived strictly from the gaps above. Status after Phase 2: items 1–3
(colours/tokens/themes/styling bridge), 6–9 (events/focus/cursor/text)
and 13 (showcase, minimal gallery) are implemented; item 4 (layout
helpers/responsive/container queries) and the utility engine remain
deferred; item 5 is implemented as components with behaviour-first
internals (separate headless primitive crates were deliberately not
created); item 10 is partially implemented (spinner/skeleton/progress
pulses via GPUI `with_animation`, no animation engine); item 11 remains
blocked on the GPUI upgrade (AccessKit is main-only); item 12 (icons)
is content slots only, no icon system yet:

1. **Colour system** — original perceptually-balanced palette (authored
   in a perceptually-uniform space, converted to `Rgba`/`Hsla`), semantic
   tokens, opacity/manipulation helpers on top of GPUI's primitives.
2. **Design tokens & theming** — global/scoped/component-level/custom
   themes resolving to concrete styles; no GPUI equivalent exists.
3. **Styling/utilities** — a static, type-safe utility layer composing
   `StyleRefinement`s, conditional-on-state modifiers
   (hover/active/focus/focus-visible/selected/checked/disabled/loading/
   validation), building on GPUI's `hover`/`active`/`focus` refinements
   and supplying the missing semantic states itself.
4. **Layout helpers** — ergonomic wrappers over GPUI/Taffy flex/grid/
   block; **responsive engine** — window breakpoints from
   `viewport_size()`/`scale_factor()`, and **container queries** via a
   bounds-reading custom element (GPUI-main mechanism, reimplemented
   for 0.2.2 if still pinned).
5. **Primitives & components** — headless, behaviour-first primitives
   (focus, events, keyboard actions) with separable visuals; a button
   family (text/icon/text+icon/group/split/toggle) as composites.
6. **Events/interaction layer** — uniform event surface (click,
   double-click via click-count, pointer down/up/move/enter/leave,
   hover, scroll, drag/drop, keyboard, focus/blur, change/input/submit
   as component-level events) mapped onto GPUI's capture/bubble +
   stop/propagate + actions keymap, never replacing it.
7. **Focus system** — focus-visible detection (keyboard vs pointer) on
   pinned 0.2.2, tab-order ergonomics over GPUI tab stops.
8. **Cursor mapping** — thin, faithful mapping to `CursorStyle`
   (already complete in GPUI; see §9 for Windows cursor-sharing nuance).
9. **Typography & text editing** — selectable (non-)editable text with
   character/word selection, clipboard via GPUI, Unicode/grapheme-aware
   navigation, IME via `EntityInputHandler`, caret rendering + blink +
   optional smooth caret; all application-level work GPUI does not do.
10. **Motion & effects** — animation presets (fade/slide/scale/spring-
    like easing/pulse/shine/shimmer/ripple/shake…) over `with_animation`
    and custom elements; user-definable animations/effects; explicit
    reduced-motion handling on pinned 0.2.2.
11. **Accessibility layer** — API designed now so semantic roles/labels
    can light up after the GPUI upgrade; keyboard operability from day
    one. Screen-reader tree support is blocked on GPUI main upstream
    (§11); PlainUI additionally ships a vendored-patch Windows UIA
    provider (§11 patch row) so Windows has a real bridge today.
12. **Icons** — GPUI renders SVG (`svg` element, `examples/svg`); an
    icon system is PlainUI packaging/typing work, not new rendering.
13. **Showcase** — a native GPUI showcase/playground application (later
    phase, separate binary crate; not part of the published library).

## 14. References

- GPUI 0.2.2 published source (crates.io): `src/platform.rs`
  (`CursorStyle`, clipboard, platform windows), `src/elements/div.rs`
  (`InteractiveElement`, `StatefulInteractiveElement`), `src/styled.rs`,
  `src/style.rs`, `src/color.rs`, `src/elements/animation.rs`,
  `src/input.rs`, `src/window.rs`, `src/key_dispatch.rs`,
  `examples/input.rs`, `examples/hello_world.rs`.
- Zed `main` @ `fb4fcc2084f0fe9015d68f2abac6b162c85bfd93`:
  `crates/gpui/src/elements/container_query.rs`,
  `crates/gpui/src/spring.rs`, `crates/gpui/src/elements/animation.rs`,
  `crates/gpui/src/_accessibility.rs`, `crates/gpui_platform/`,
  `crates/gpui_windows/`, `crates/gpui_linux/`, `crates/gpui_macos/`,
  `crates/gpui/examples/animation.rs`, `crates/gpui/examples/input.rs`,
  `rust-toolchain.toml` (rustc 1.100.0).
- GPUI website / docs: <https://gpui.rs> and the GPUI README in both
  baselines (“hybrid immediate and retained mode, GPU accelerated”,
  pre-1.0 warning, platform feature notes).
- Editor-level (not `gpui` crate) prior art consulted for gap analysis
  only: Zed `crates/editor/src/blink_manager.rs` (caret blink) and
  `crates/editor/src/cursor_animation.rs` (smooth caret, main only).
  Nothing from Zed's editor/UI crates is copied; PlainUI is original.
