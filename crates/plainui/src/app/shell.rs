//! Application Shell & native platform info: window
//! configuration helpers, a data-driven menu bar composing the
//! shared overlay menus with the Command engine, and honest
//! platform capability snapshots.
//!
//! The shell does not fork GPUI windowing: [`ShellConfig`]
//! maps to `gpui::WindowOptions`, [`open_shell_window`] is a
//! thin typed wrapper over `App::open_window`, and
//! [`MenuBar`] renders the existing `DropdownMenu` components
//! with items bound to [`CommandRegistry`] ids (enablement and
//! shortcut hints resolve live from the registry).

use crate::command::CommandRegistry;
use crate::components::button::{Button, ButtonVariant};
use crate::components::menus::{DropdownMenu, MenuItem};
use gpui::{
    AnyElement, App, Bounds, ElementId, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions, div, px,
    size,
};
use std::rc::Rc;

/// Static application-shell window configuration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShellConfig {
    /// Window title (titlebar), when set.
    pub title: Option<&'static str>,
    /// Initial window size in logical px (default 1024x768).
    pub size: Option<(f32, f32)>,
    /// Minimum window size in logical px.
    pub min_size: Option<(f32, f32)>,
    /// Desktop-environment app id (grouping).
    pub app_id: Option<&'static str>,
    /// Whether the user may move the window (default true).
    pub movable: bool,
    /// Whether the user may resize the window (default true).
    pub resizable: bool,
    /// Whether the user may minimize the window (default true).
    pub minimizable: bool,
}

impl Default for ShellConfig {
    fn default() -> ShellConfig {
        ShellConfig {
            title: None,
            size: None,
            min_size: None,
            app_id: None,
            movable: true,
            resizable: true,
            minimizable: true,
        }
    }
}

impl ShellConfig {
    /// Empty shell configuration (gpui defaults + 1024x768 centered).
    #[must_use]
    pub const fn new() -> ShellConfig {
        ShellConfig {
            title: None,
            size: None,
            min_size: None,
            app_id: None,
            movable: true,
            resizable: true,
            minimizable: true,
        }
    }

    /// Window title.
    #[must_use]
    pub const fn title(mut self, title: &'static str) -> ShellConfig {
        self.title = Some(title);
        self
    }

    /// Initial size in logical px.
    #[must_use]
    pub const fn size(mut self, width: f32, height: f32) -> ShellConfig {
        self.size = Some((width, height));
        self
    }

    /// Minimum size in logical px.
    #[must_use]
    pub const fn min_size(mut self, width: f32, height: f32) -> ShellConfig {
        self.min_size = Some((width, height));
        self
    }

    /// Desktop-environment app id.
    #[must_use]
    pub const fn app_id(mut self, app_id: &'static str) -> ShellConfig {
        self.app_id = Some(app_id);
        self
    }

    /// Whether the user may move the window.
    #[must_use]
    pub const fn movable(mut self, movable: bool) -> ShellConfig {
        self.movable = movable;
        self
    }

    /// Whether the user may resize the window.
    #[must_use]
    pub const fn resizable(mut self, resizable: bool) -> ShellConfig {
        self.resizable = resizable;
        self
    }

    /// Whether the user may minimize the window.
    #[must_use]
    pub const fn minimizable(mut self, minimizable: bool) -> ShellConfig {
        self.minimizable = minimizable;
        self
    }

    /// Map to GPUI window options (centered initial bounds).
    #[must_use]
    pub fn window_options(&self, cx: &mut App) -> WindowOptions {
        let (width, height) = self.size.unwrap_or((1024.0, 768.0));
        let bounds = Bounds::centered(None, size(px(width.max(1.0)), px(height.max(1.0))), cx);
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: self.title.map(|title| TitlebarOptions {
                title: Some(title.into()),
                appears_transparent: false,
                traffic_light_position: None,
            }),
            focus: true,
            show: true,
            kind: gpui::WindowKind::Normal,
            is_movable: self.movable,
            is_resizable: self.resizable,
            is_minimizable: self.minimizable,
            display_id: None,
            window_background: gpui::WindowBackgroundAppearance::Opaque,
            app_id: self.app_id.map(ToString::to_string),
            window_min_size: self
                .min_size
                .map(|(w, h)| size(px(w.max(1.0)), px(h.max(1.0)))),
            window_decorations: None,
            tabbing_identifier: None,
            ..WindowOptions::default()
        }
    }
}

/// Open a shell window for root view `V` under `config`.
///
/// Returns GPUI's window-opening task (0.3.0 made `App::open_window`
/// asynchronous); resolve it to obtain the [`WindowHandle`].
pub fn open_shell_window<V>(
    cx: &mut App,
    config: &ShellConfig,
    build_root: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> gpui::Task<gpui::Result<WindowHandle<V>>>
where
    V: Render + 'static,
{
    let options = config.window_options(cx);
    cx.open_window(options, build_root)
}

/// Close `window` (clears PlainUI per-window accessibility, pointer
/// capture, lifecycle, carousel, and chart hover registries before
/// delegating to GPUI; root entity ownership stays with the caller).
pub fn close_window(window: &mut Window) {
    let window_id = window.window_handle().window_id();
    crate::accessibility::clear_window(window_id);
    crate::pointer_capture::forget(window_id);
    crate::lifecycle::clear_window(window_id);
    crate::components::carousel::clear_window(window_id);
    crate::charts::clear_window(window_id);
    window.remove_window();
}

/// Honest platform snapshot (capability facts, never assumed).
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // independent platform capability flags
pub struct PlatformInfo {
    /// `std::env::consts::OS` (`"windows"`, `"macos"`, `"linux"`, …).
    pub os: &'static str,
    /// `std::env::consts::ARCH`.
    pub arch: &'static str,
    /// Whether the system prefers reduced motion (resolved now).
    pub reduced_motion: bool,
    /// System high-contrast preference, when the platform reports it.
    pub high_contrast: Option<bool>,
    /// Renderer is the vendored DirectX fx path (custom shaders).
    pub custom_shaders: bool,
    /// Renderer provides fx backdrop sampling.
    pub backdrop_sampling: bool,
    /// CSS blend modes composite on this renderer.
    pub blend_modes: bool,
}

impl PlatformInfo {
    /// Snapshot for the current process/platform.
    #[must_use]
    pub fn current() -> PlatformInfo {
        let caps = crate::rendering::RendererCapabilities::current();
        PlatformInfo {
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            reduced_motion: matches!(
                crate::motion::MotionPreference::System.effective(),
                crate::motion::MotionPreference::Reduced
                    | crate::motion::MotionPreference::Disabled
            ),
            high_contrast: crate::accessibility::system_high_contrast(),
            custom_shaders: caps.custom_shader,
            backdrop_sampling: caps.backdrop_sampling,
            blend_modes: caps.blend_modes,
        }
    }

    /// Snapshot scoped to a concrete window (queries the window's live
    /// [`RendererCapabilities`](crate::rendering::RendererCapabilities)).
    #[must_use]
    pub fn for_window(window: &Window) -> PlatformInfo {
        let caps = crate::rendering::RendererCapabilities::current_for(window);
        PlatformInfo {
            os: std::env::consts::OS,
            arch: std::env::consts::ARCH,
            reduced_motion: matches!(
                crate::motion::MotionPreference::System.effective(),
                crate::motion::MotionPreference::Reduced
                    | crate::motion::MotionPreference::Disabled
            ),
            high_contrast: crate::accessibility::system_high_contrast(),
            custom_shaders: caps.custom_shader,
            backdrop_sampling: caps.backdrop_sampling,
            blend_modes: caps.blend_modes,
        }
    }

    /// Human-readable about lines (menus, dialogs, logs).
    #[must_use]
    pub fn about_lines(&self) -> Vec<String> {
        vec![
            format!(
                "PlainUI on GPUI 0.3.0 (vendored) - {} / {}",
                self.os, self.arch
            ),
            format!(
                "Reduced motion: {} · High contrast: {}",
                if self.reduced_motion { "on" } else { "off" },
                match self.high_contrast {
                    Some(true) => "on",
                    Some(false) => "off",
                    None => "unreported",
                }
            ),
            format!(
                "Renderer: custom shaders {}, backdrop sampling {}, blend modes {}",
                yes_no(self.custom_shaders),
                yes_no(self.backdrop_sampling),
                yes_no(self.blend_modes)
            ),
        ]
    }
}

fn yes_no(value: bool) -> &'static str {
    if value { "available" } else { "unavailable" }
}

/// Menu-bar item selection handler (direct override; runs instead
/// of command dispatch).
pub type MenuItemSelectHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// One menu-bar item definition (data; rendering composes the
/// shared dropdown menus).
#[derive(Clone)]
pub struct MenuItemDef {
    /// Display label (ignored for separators).
    pub label: String,
    /// Command id dispatched on selection, when bound.
    pub command_id: Option<&'static str>,
    /// Direct handler override (runs instead of command dispatch).
    pub on_select: Option<MenuItemSelectHandler>,
    /// Explicit shortcut hint (registry keybinding wins when set).
    pub shortcut: Option<String>,
    /// Disabled state (registry enablement wins when bound).
    pub disabled: bool,
    /// Destructive styling.
    pub destructive: bool,
    /// Separator row.
    pub separator: bool,
    /// Submenu definition, when nested.
    pub submenu: Option<Box<MenuDef>>,
}

// Debug summarises handler/submenu presence instead of printing them.
#[allow(clippy::missing_fields_in_debug)]
impl std::fmt::Debug for MenuItemDef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuItemDef")
            .field("label", &self.label)
            .field("command_id", &self.command_id)
            .field("has_handler", &self.on_select.is_some())
            .field("disabled", &self.disabled)
            .field("separator", &self.separator)
            .field("has_submenu", &self.submenu.is_some())
            .finish()
    }
}

impl MenuItemDef {
    /// New item bound to a command id.
    #[must_use]
    pub fn new(label: impl Into<String>) -> MenuItemDef {
        MenuItemDef {
            label: label.into(),
            command_id: None,
            on_select: None,
            shortcut: None,
            disabled: false,
            destructive: false,
            separator: false,
            submenu: None,
        }
    }

    /// Horizontal separator row.
    #[must_use]
    pub fn separator() -> MenuItemDef {
        MenuItemDef {
            label: String::new(),
            command_id: None,
            on_select: None,
            shortcut: None,
            disabled: true,
            destructive: false,
            separator: true,
            submenu: None,
        }
    }

    /// Bind to a registry command id (enablement + shortcut
    /// hint resolve live from the registry at render).
    #[must_use]
    pub fn command(mut self, id: &'static str) -> MenuItemDef {
        self.command_id = Some(id);
        self
    }

    /// Direct handler (runs instead of command dispatch).
    #[must_use]
    pub fn on_select(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> MenuItemDef {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Explicit shortcut hint text.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> MenuItemDef {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> MenuItemDef {
        self.disabled = disabled;
        self
    }

    /// Destructive styling.
    #[must_use]
    pub fn destructive(mut self, destructive: bool) -> MenuItemDef {
        self.destructive = destructive;
        self
    }

    /// Nested submenu.
    #[must_use]
    pub fn submenu(mut self, menu: MenuDef) -> MenuItemDef {
        self.submenu = Some(Box::new(menu));
        self
    }
}

/// One top-level menu definition.
#[derive(Clone, Debug)]
pub struct MenuDef {
    /// Trigger element identity (unique among menu-bar siblings).
    pub id: ElementId,
    /// Trigger label.
    pub label: String,
    /// Items.
    pub items: Vec<MenuItemDef>,
}

impl MenuDef {
    /// New menu.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: impl Into<String>) -> MenuDef {
        MenuDef {
            id: id.into(),
            label: label.into(),
            items: Vec::new(),
        }
    }

    /// Append an item.
    #[must_use]
    pub fn item(mut self, item: MenuItemDef) -> MenuDef {
        self.items.push(item);
        self
    }
}

/// Data-driven application menu bar: one ghost dropdown per
/// [`MenuDef`], items dispatching registry commands (or direct
/// handlers) through the shared overlay menu machinery.
pub struct MenuBar {
    id: ElementId,
    menus: Vec<MenuDef>,
    registry: CommandRegistry,
    theme: Option<crate::theme::Theme>,
}

impl std::fmt::Debug for MenuBar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MenuBar")
            .field("menus", &self.menus.len())
            .finish_non_exhaustive()
    }
}

impl MenuBar {
    /// New menu bar bound to `registry`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, registry: CommandRegistry) -> MenuBar {
        MenuBar {
            id: id.into(),
            menus: Vec::new(),
            registry,
            theme: None,
        }
    }

    /// Append a menu definition.
    #[must_use]
    pub fn menu(mut self, menu: MenuDef) -> MenuBar {
        self.menus.push(menu);
        self
    }

    /// Theme for triggers/menus.
    #[must_use]
    pub fn theme(mut self, theme: crate::theme::Theme) -> MenuBar {
        self.theme = Some(theme);
        self
    }

    fn build_items(&self, defs: &[MenuItemDef]) -> Vec<MenuItem<String>> {
        let mut items = Vec::with_capacity(defs.len());
        for def in defs {
            if def.separator {
                items.push(MenuItem::separator());
                continue;
            }
            let value = def
                .command_id
                .map_or_default(std::string::ToString::to_string);
            let mut item = MenuItem::new(value, def.label.clone());
            let enabled = match def.command_id {
                Some(id) => self.registry.is_enabled(id) && !def.disabled,
                None => !def.disabled,
            };
            if !enabled {
                item = item.disabled(true);
            }
            if def.destructive {
                item = item.destructive(true);
            }
            let shortcut = def.shortcut.clone().or_else(|| {
                def.command_id
                    .and_then(|id| self.registry.keybinding_of(id))
            });
            if let Some(shortcut) = shortcut {
                item = item.shortcut(shortcut);
            }
            if let Some(submenu) = &def.submenu {
                // Submenu items carry their own values; selection
                // of a submenu row itself never dispatches.
                let sub_definitions = &submenu.items;
                let sub_items = self.build_items(sub_definitions);
                let mut sub_menu = DropdownMenu::new().items(sub_items);
                if let Some(theme) = &self.theme {
                    sub_menu = sub_menu.theme(theme.clone());
                }
                item = item.submenu(sub_menu);
            }
            items.push(item);
        }
        items
    }
}

impl IntoElement for MenuBar {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let registry = self.registry.clone();
        let mut bar = div()
            .id(self.id.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(crate::gpui::px(2.0));
        // Direct handlers need lookup at select time; snapshot
        // the defs (menu trees are small, rebuilt per frame
        // like every element).
        let all_defs: Vec<MenuItemDef> = self
            .menus
            .iter()
            .flat_map(|menu| menu.items.clone())
            .collect();
        for menu in &self.menus {
            let items = self.build_items(&menu.items);
            let select_registry = registry.clone();
            let select_defs = all_defs.clone();
            let mut dropdown =
                DropdownMenu::new()
                    .items(items)
                    .on_select(move |value: String, window, cx| {
                        if let Some(handler) = find_handler_in(&select_defs, &value) {
                            handler(window, cx);
                        } else if !value.is_empty() {
                            let _ = select_registry.dispatch(&value, window, cx);
                        }
                    });
            if let Some(theme) = &self.theme {
                dropdown = dropdown.theme(theme.clone());
            }
            let trigger_id = menu.id.clone();
            let mut trigger =
                Button::with_id(trigger_id, menu.label.clone()).variant(ButtonVariant::Ghost);
            if let Some(theme) = &self.theme {
                trigger = trigger.theme(theme.clone());
            }
            let dropdown = dropdown.trigger(trigger);
            bar = bar.child(dropdown);
        }
        bar.into_any_element()
    }
}

fn find_handler_in(defs: &[MenuItemDef], value: &str) -> Option<MenuItemSelectHandler> {
    for def in defs {
        if def.submenu.is_none() {
            let matches_value = match def.command_id {
                Some(id) => id == value,
                None => def.label == value,
            };
            if matches_value && let Some(handler) = &def.on_select {
                return Some(handler.clone());
            }
        }
        if let Some(submenu) = &def.submenu
            && let Some(handler) = find_handler_in(&submenu.items, value)
        {
            return Some(handler);
        }
    }
    None
}
