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

## Trigger geometry

The layer records the trigger hitbox during prepaint, including its
scroll offset. Handlers share the mounted layer's state across frames.
Select, MultiSelect, ComboBox, Autocomplete and top-level dropdown menus
use the measured trigger width. Submenus anchor to the entire parent row.
A context menu opens at the pointer and dismisses on an outside press
or Escape. A right-click on the trigger can move an open menu.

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
| `Select` | click / keyboard | shared layer: auto/preferred/fixed/custom placement, flip/shift, outside-click + Escape dismissal, typeahead, disabled options |
| `Toast` + `ToastHost` | programmatic/inline | 4 s, pause-on-hover, max-visible queue |
| `Tooltip` (existing) | hover/focus | unchanged public API, integrated placement engine |

Menus share one item model (`MenuItem`: value/label/icon/description/
shortcut/disabled/destructive/checkbox/radio/submenu/separator/header)
with roving arrows, Home/End/PageUp/PageDown, Enter/Space, and
typeahead. Submenus anchor to their row and nest in the stack.
Context menus anchor at the cursor point and auto-flip at viewport
edges.

Hover intent is shared layer machinery: `OverlayConfig::hover_delay`
dwells before a hover-triggered surface opens (leaving cancels),
`hide_delay` graces closing, and a safe triangle from the last
trigger/content pointer position toward the content prevents the
hide timer while crossing the trigger→content gap. Menu submenus
use the same timers (`MenuConfig::submenu_open_delay` /
`submenu_close_delay`, defaults 150/300 ms; click and keyboard
always open immediately).

Drawer/Sheet gesture support (`DrawerConfig::drag_dismiss /
resizable / drag_threshold_px`, full control via
`plainui::DragSpec`): drag the panel toward its docked edge to
dismiss (distance or velocity threshold, `DismissReason::Swipe`),
or drag the inner edge to resize (min/max + snap points). TOML:
`[drawers.*] drag_dismiss/resizable/drag_threshold_px/
drag_velocity_px_per_ms/min_size/max_size`.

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
`[drawers.*]` (side/width/height/modal/drag_*), `[menus.*]`
(incl. `submenu_open_delay_ms`/`submenu_close_delay_ms`),
`[hover_cards.*]` (delays), `[selects.*]`, `[notifications]`,
`[overlays]`/ `[overlays.defaults]`
(padding/gap/placement/collision/dismiss), and
`[components.popover|dialog|drawer|dropdown_menu|hover_card|select] preset = "…"`.
References resolve at load; unknown presets are validation errors.

## Known partials (honest)

- Drawer drags track the pointer without GPUI pointer capture:
  releasing outside the window mid-drag leaves the drag state to
  the next press/release cycle (offset snaps back on release).
- RangeValue-style step modelling does not exist for drawers;
  resize settles on release (with snap points), no live callback.
- Backdrop blur uses the fx capture path (DirectX/Blade); on Metal
  backdrops render tint-only.
