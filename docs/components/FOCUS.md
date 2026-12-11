# Focus Management

GPUI owns actual focus (`FocusHandle`, tab stops, keyboard dispatch).
PlainUI adds a window-scoped management layer on top — scopes,
history, trapping, restoration, and shared roving-navigation math —
without creating a second, unsynchronized focus state.

## Focus-visible

- Input modality is tracked in the vendored GPUI `Window`
  (`input_modality()` / `shows_focus_visible()`, patch): keyboard
  events → `Keyboard`, pointer events → `Pointer`.
- `.focus_visible(|style| ...)` on interactive components paints an
  indicator **only** for keyboard focus. Pointer focus behaviour
  stays component-defined (e.g. inputs keep their caret/selection
  visuals regardless).
- `[focus] focus_visible = false` / `FocusConfig` gates the
  PlainUI-side policy helpers; GPUI's own `.focus(..)` refinements
  on components remain always-on by design (they are component
  styling, not modality indicators).

## Manager (`plainui::focus`)

- `track(window, handle)`: record focus (called from paint-time
  focus checks in accessibility registration). History capped (64).
- `push_scope(window, name, handles)` / `pop_scope(window)`:
  nested scopes for modals; pop returns the previously focused
  handle for restoration (`FocusConfig::restore_on_close`).
- `cycle(window, forward)`: Tab-trap cycling within the top scope.
- `focus_index(window, i)`: initial focus placement.
- `last_focused(window)`, `scope_depth(window)`, `clear_window(id)`:
  introspection + window-close cleanup. State is keyed by
  `WindowId` and generation-swept; windows never interfere.

## Focus trap (modals)

`FocusTrapConfig { enabled, restore_on_close, initial_index }` +
`Dialog`/`Drawer` `focus_handles(..)`: on open the layer pushes a
scope and focuses the configured index; Tab/Shift+Tab cycle inside
(capture-phase listener, propagation stopped); on close the scope
pops and previous focus is restored when configured. Handles are
snapshotted at scope creation — disabled items should be filtered
by the caller when building the handle list.

## Keyboard navigation

Shared helpers (`focus::roving_index`): arrows wrap, Home/End jump,
PageUp/PageDown step by ten. Used by tabs, radio groups, select, and
menus (menus add typeahead + Enter/Space activation). Text inputs
keep their own key handling (actions/keymap); overlay shortcuts
(Escape, trap Tab) run in capture phase and stop propagation only
when they actually handle the key, so typing in inputs is never
consumed by background overlays.

Directional (spatial) navigation is opt-in: `focus::spatial_next`
(pure bounds scoring — primary-axis gap + double-weighted
perpendicular distance, edge wrap), `focus::spatial_focus` (moves
focus, filtered to the active focus scope when one is pushed), and
`focus::handle_directional_key` (reads the `[focus]`
`directional_navigation` / `wrap_navigation` TOML switches).
`NavigationConfig` carries the same policy in Rust. The app
supplies measured `(handle, bounds, enabled)` candidates — bounds
may be transformed screen bounds; scoring is geometry-only.
Disabled candidates are skipped. Text-editing components keep
their own arrow behaviour by handling keys first (or not calling
the helper), so caret movement is never hijacked.

## Partial/unverified

- Spatial navigation requires the app to supply candidate bounds
  (no auto-discovery of focusable geometry in GPUI 0.3.0).
- Focus restoration when the original trigger was unmounted while a
  modal was open falls back to no-restore (GPUI drops the handle);
  the modal does not resurrect dead handles.
- Runtime focus behaviour is owner-verified in the showcase
  (Accessibility page: Tab through buttons; Overlays page: dialog
  trap/restore).
