# Application Shell & Native Platform

Thin composition over GPUI windowing (`plainui::shell`): window
configuration, a data-driven menu bar on the Command engine,
and honest platform capability snapshots. Nothing here forks
windowing, menus, or platform detection — GPUI keeps owning
those; the shell composes them.

## Window configuration

```rust
let config = ShellConfig::new()
    .title("My App")
    .size(1100.0, 760.0)          // centered initial bounds
    .min_size(640.0, 480.0)
    .app_id("com.example.myapp")
    .resizable(true);

open_shell_window(cx, &config, |_window, cx| {
    cx.new(|_cx| RootView::default())
})?;
```

`ShellConfig::window_options(cx)` maps to
`gpui::WindowOptions` (movable/resizable/minimizable
pass-through; GPUI 0.2.2 has no maximizable flag, so none is
offered). `close_window(window)` delegates to
`Window::remove_window`.

## Menu bar

```rust
MenuBar::new("main-menu", registry.clone())
    .menu(
        MenuDef::new("menu-file", "File")
            .item(MenuItemDef::new("Increment").command("demo.increment"))
            .item(MenuItemDef::separator())
            .item(MenuItemDef::new("Reset").command("demo.reset")),
    )
    .menu(
        MenuDef::new("menu-help", "Help")
            .item(MenuItemDef::new("About").on_select(|_w, _cx| { /* ... */ })),
    )
```

- Rendering composes the shared `DropdownMenu` machinery
  (anchored overlay layer, roving keyboard navigation,
  typeahead, hover-intent submenus) — no second menu engine.
- Command-bound items resolve enablement and shortcut hints
  live from the registry at render (`registry.is_enabled` /
  `keybinding_of`); direct `on_select` handlers run instead of
  command dispatch. Submenus nest via `MenuItemDef::submenu`.
- Menu/trigger element ids come from `MenuDef::new(id, label)`
  (unique among siblings, like every other component).

## Platform info

`PlatformInfo::current()` snapshots OS/arch, resolved
reduced-motion preference, system high-contrast (when the
platform reports it), and renderer capability facts (custom
shaders / backdrop sampling / blend modes). `about_lines()`
renders them for About dialogs and logs. Facts are reported,
never assumed: e.g. high contrast is `None` (“unreported”) on
platforms without a query, and renderer flags mirror
`RendererCapabilities` exactly.

Native OS integration beyond this (system tray, native
titlebars/menus, single-instance) stays with GPUI/`gpui`
platform APIs — recorded as future work in the roadmap, not
faked here.
