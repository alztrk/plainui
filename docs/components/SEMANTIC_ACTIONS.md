# Unified Semantic Action Engine

One activation contract shared by mouse, keyboard, accessibility
(Windows UIA patterns) and programmatic dispatch:

```text
Mouse / Keyboard / Touch / UIA / Programmatic
        -> Semantic Action Dispatcher
        -> Component Action Handler
        -> State update / user callback
```

Activation never depends on synthetic pointer coordinates: UIA
Invoke/Toggle/Select/SetValue/Expand/Scroll calls dispatch typed
actions to the component's own handler through GPUI's input
pipeline (`PlatformInput::SemanticAction`).

## Actions

`SemanticAction`: `Invoke`, `Toggle`, `Select`, `AddToSelection`,
`RemoveFromSelection`, `SetValue(f64)`, `Increment`, `Decrement`,
`Expand`, `Collapse`, `Focus`, `ScrollTo { horizontal_percent,
vertical_percent }`, `ScrollIntoView { target_automation_id }`,
`SetTextSelection { start, end }` (UTF-8 byte offsets at this
layer; UIA converts UTF-16 at the provider edge), `SetText(String)`,
`Dismiss`, `Custom(&'static str)`.

`ActionError`: `NotRegistered` (stale/unknown node), `Disabled`,
`ReadOnly`, `Unsupported`, `InvalidValue` — mapped to HRESULTs at
the UIA boundary.

## Registration

Components register handlers automatically during paint via
`AccessibleElement` (generation-swept with the frame lifecycle;
unmounted components' handlers disappear within a frame and stale
dispatch is rejected). No manual setup is needed for built-in
components. Integrated components: Button, IconButton,
ToggleButton, Checkbox (incl. indeterminate), Switch, RadioButton,
Slider (direct value + step), Select (trigger + per-option rows),
Tabs (per-tab), TextInput/Textarea (set text/selection), SelectableText
(selection), ProgressBar (read-only range), menus (per-item),
Popover/Dialog/Drawer/HoverCard roots (dismiss/expand/collapse),
ScrollArea (scroll-to/reveal).

Custom components use the same public surface:

```rust
AccessibleElement::new(child, info, focus)
    .semantic_action(|action, bounds, window, cx| { /* ... */ Ok(()) })
```

or `wrap_accessible_with_actions(element, info, focus, handler)`.
Programmatic dispatch:

```rust
plainui::semantic_actions::dispatch(window, cx, automation_id, SemanticAction::Invoke)?;
plainui::semantic_actions::dispatch_to_path(window, cx, &path, SemanticAction::Toggle)?;
```

`Focus` is served generically from the registered focus handle.

## Safety properties

- Dispatch clones the handler `Rc` out of the registry before
  invoking it — handlers may re-dispatch reentrantly.
- Disabled/read-only checks happen inside handlers (same code
  paths as pointer input use), so accessibility can never bypass
  component policy.
- Controlled components only *request* changes through their
  existing callbacks (`on_change`/`on_select`/`on_open_change`);
  uncontrolled handles update exactly like clicks do.
- The registry is window-scoped and generation-swept; a removed
  element's automation id stops resolving (`NotRegistered`), which
  UIA surfaces as element-not-available.

## Threading

UIA pattern calls arrive on the UI thread (providers are created
in `WM_GETOBJECT` and marshalled by UIAutomationCore to that
thread). The provider dispatches through GPUI's normal input
callback — never touching app state from a foreign thread and
never holding registry borrows across handler invocation.
