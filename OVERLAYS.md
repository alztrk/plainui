# Advanced Overlay Engine

One layer machinery for every floating surface — Popover, Dropdown
Menu, Context Menu, Dialog, AlertDialog, Drawer/Sheet, Toast,
HoverCard, and Tooltip — instead of per-component overlay engines.
Placement geometry lives in `overlay` (`compute_overlay`); painting,
stacking, dismissal, focus, and lifecycle live in
`components::overlay_layer`.

## Architecture

- **`AnchoredLayer`** (custom element): measures the trigger
  (transform-aware), builds content per frame through a builder
  closure (`LayerContext`: theme, close/open/menu actions, opacity),
  and paints it through GPUI's deferred path clipped to the
  engine-computed frame. Parent clipping/layout never affects it.
- **`OverlayStackManager`** (window-scoped, `overlay.rs`): stack of
  open overlays keyed by element path. Escape and outside-click act
  only on the topmost overlay; nested overlays (dialog → popover,
  menu → submenu) stack correctly. Entries are generation-swept.
- **Collision**: modes Auto (roomiest side), Preferred (requested →
  opposite → rest), Fixed (never flip; shrink/hide), Custom (exact
  offsets, safety-hide on trigger overlap). `auto_flip`/`auto_shift`,
  gap, padding, and fallback placements are honoured; sizes come
  from real layout measurements every frame (no fixed estimates).
- **Lifecycle/dismissal** (`DismissConfig` + `DismissReason`):
  escape, outside click (with propagate toggle), focus-outside,
  scroll policies (Reposition/Close/KeepOpen/HideWhenAnchorLeaves),
  timeouts, action/trigger/programmatic closes. Controlled
  (`open` + `on_open_change`) and uncontrolled modes both supported;
  the opening pointer event never immediately re-closes its overlay.
- **Modal**: backdrop hitbox blocks background pointer events,
  Tab cycles inside the focus scope, focus restores on close,
  background scroll is locked by the backdrop hitbox. Nested modals
  stack; Escape closes only the top.

## Components

| Component | Trigger | Defaults |
| --- | --- | --- |
| `Popover` | click (configurable) | auto placement, escape+outside dismissal |
| `DropdownMenu<V>` | click | bottom-start, typeahead, close-on-select |
| `ContextMenu<V>` | right-click / Shift+F10 / Menu key | same menu engine, point-anchored |
| `Dialog` | trigger slot or controlled `open` | modal, trap, restore focus |
| `AlertDialog` | controlled/button | strict dismissal (outside-click off), destructive confirm styling |
| `Drawer`/`Sheet` | controlled | right edge, modal, backdrop blur optional |
| `HoverCard` | hover/focus (400/150 ms delays) | interactive content, safe travel grace |
| `Toast` + `ToastHost` | programmatic/inline | 4 s, pause-on-hover, max-visible queue |
| `Tooltip` (existing) | hover/focus | unchanged public API, integrated placement engine |

Menus share one item model (`MenuItem`: value/label/icon/description/
shortcut/disabled/destructive/checkbox/radio/submenu/separator/header)
with roving arrows, Home/End/PageUp/PageDown, Enter/Space, and
typeahead. Submenus anchor to their row and nest in the stack.
Context menus anchor at the cursor point and auto-flip at viewport
edges.

Toasts: `notify_toast(cx, ToastData::success("Saved"))` queues on the
active window (`ToastHost` renders); `ToastHandle::update/dismiss`
mutate in place; dedup keys replace; timers pause on hover; hosts
enforce max-visible (overflow stays queued). Standalone `Toast`
elements render directly without a host.

Portal semantics: content paints through the deferred path outside
parent clipping while keeping the owner's theme/config/accessibility
scope (builders resolve under the owner's theme). There is no
separate native-window portal.

## TOML presets

`[popovers.*]`, `[dialogs.*]` (modal/focus_trap/restore_focus/
backdrop_effect/enter_animation/exit_animation/max sizes),
`[drawers.*]` (side/width/height/modal), `[menus.*]`, `[hover_cards.*]`
(delays), `[notifications]`, `[overlays]`/ `[overlays.defaults]`
(padding/gap/placement/collision/dismiss), and
`[components.popover|dialog|drawer|dropdown_menu|hover_card] preset = "…"`.
References resolve at load; unknown presets are validation errors.

## Known partials (honest)

- `Select` keeps its existing anchored popup (below-trigger,
  keyboard-native, Escape/selection dismissal). It does **not** yet
  use the shared layer: no flip/collision, no outside-click dismissal.
  Migrating it is tracked work; its public API is unchanged either way.
- Drawer drag-to-dismiss/resize: not implemented (no pointer-capture
  drag surface in GPUI 0.2.2 for this path); edge panels resize only
  via config/window.
- Submenu hover intent is immediate (no open delay); close grace comes
  from the parent menu's lifetime. `submenu_delay_ms` was considered
  and deliberately not exposed as a fake field.
- Backdrop blur uses the fx capture path (DirectX/Blade); on Metal
  backdrops render tint-only.
