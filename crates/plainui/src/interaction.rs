//! Unified interaction handlers: one reusable config for pointer,
//! keyboard, and focus callbacks, applied to any element through
//! [`InteractionExt::interaction`].
//!
//! Only handlers explicitly set are registered (unset slots cost
//! nothing), and handlers compose: the wrapper div sits around the
//! element, GPUI's capture/bubble dispatch still applies, and
//! `cx.stop_propagation()` from any handler behaves exactly as in
//! raw GPUI. Component-native builders (`.on_click(..)` on Button,
//! etc.) remain the preferred path where a component owns the
//! event semantically; this config is for cross-cutting wrappers
//! (overlay triggers, custom composites).

use gpui::{
    App, ClickEvent, Div, InteractiveElement, IntoElement, KeyDownEvent, KeyUpEvent,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, StatefulInteractiveElement,
    Window, div,
};
use std::rc::Rc;

/// Click handler.
pub type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// Double-click handler.
pub type DoubleClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// Mouse-down handler.
pub type MouseDownHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
/// Mouse-up handler.
pub type MouseUpHandler = Rc<dyn Fn(&MouseUpEvent, &mut Window, &mut App)>;
/// Mouse-move handler.
pub type MouseMoveHandler = Rc<dyn Fn(&MouseMoveEvent, &mut Window, &mut App)>;
/// Mouse-enter/leave and focus/blur handler (no event payload).
pub type SimpleHandler = Rc<dyn Fn(&mut Window, &mut App)>;
/// Key-down handler.
pub type KeyDownHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;
/// Key-up handler.
pub type KeyUpHandler = Rc<dyn Fn(&KeyUpEvent, &mut Window, &mut App)>;

/// Reusable interaction handler set (runtime closures; never in
/// const configs). Unset slots register nothing.
#[derive(Clone, Default)]
pub struct InteractionHandlers {
    /// Master switch: when `false`, no handlers are registered.
    pub enabled: bool,
    /// Click.
    pub on_click: Option<ClickHandler>,
    /// Double click.
    pub on_double_click: Option<DoubleClickHandler>,
    /// Pointer down.
    pub on_mouse_down: Option<MouseDownHandler>,
    /// Pointer up.
    pub on_mouse_up: Option<MouseUpHandler>,
    /// Pointer move.
    pub on_mouse_move: Option<MouseMoveHandler>,
    /// Pointer enter.
    pub on_mouse_enter: Option<SimpleHandler>,
    /// Pointer leave.
    pub on_mouse_leave: Option<SimpleHandler>,
    /// Key down (needs a focus handle on the wrapped subtree to
    /// receive keyboard events).
    pub on_key_down: Option<KeyDownHandler>,
    /// Key up.
    pub on_key_up: Option<KeyUpHandler>,
}

impl InteractionHandlers {
    /// Empty config (disabled handlers, enabled switch on).
    #[must_use]
    pub fn new() -> InteractionHandlers {
        InteractionHandlers {
            enabled: true,
            on_click: None,
            on_double_click: None,
            on_mouse_down: None,
            on_mouse_up: None,
            on_mouse_move: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_key_down: None,
            on_key_up: None,
        }
    }

    /// Master switch.
    #[must_use]
    pub fn enabled(mut self, value: bool) -> InteractionHandlers {
        self.enabled = value;
        self
    }

    /// Click handler.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Double-click handler.
    #[must_use]
    pub fn on_double_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_double_click = Some(Rc::new(handler));
        self
    }

    /// Pointer-down handler.
    #[must_use]
    pub fn on_mouse_down(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_mouse_down = Some(Rc::new(handler));
        self
    }

    /// Pointer-up handler.
    #[must_use]
    pub fn on_mouse_up(
        mut self,
        handler: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_mouse_up = Some(Rc::new(handler));
        self
    }

    /// Pointer-move handler.
    #[must_use]
    pub fn on_mouse_move(
        mut self,
        handler: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_mouse_move = Some(Rc::new(handler));
        self
    }

    /// Pointer-enter handler.
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_mouse_enter = Some(Rc::new(handler));
        self
    }

    /// Pointer-leave handler.
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_mouse_leave = Some(Rc::new(handler));
        self
    }

    /// Key-down handler.
    #[must_use]
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_key_down = Some(Rc::new(handler));
        self
    }

    /// Key-up handler.
    #[must_use]
    pub fn on_key_up(
        mut self,
        handler: impl Fn(&KeyUpEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_key_up = Some(Rc::new(handler));
        self
    }

    /// Whether any handler slot is set (and enabled).
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.enabled
            && (self.on_click.is_some()
                || self.on_double_click.is_some()
                || self.on_mouse_down.is_some()
                || self.on_mouse_up.is_some()
                || self.on_mouse_move.is_some()
                || self.on_mouse_enter.is_some()
                || self.on_mouse_leave.is_some()
                || self.on_key_down.is_some()
                || self.on_key_up.is_some())
    }
}

/// Headless press behaviour: pointer/key activation semantics
/// shared by buttons and custom pressable compositions. Pure
/// state — wire the events from any element (or
/// [`InteractionHandlers`]) into the `pointer_*`/`key_*` methods.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PressableState {
    hovered: bool,
    pressed: bool,
    focused: bool,
    disabled: bool,
}

impl PressableState {
    /// Idle state.
    #[must_use]
    pub const fn new() -> PressableState {
        PressableState {
            hovered: false,
            pressed: false,
            focused: false,
            disabled: false,
        }
    }

    /// Whether the pointer is over the element.
    #[must_use]
    pub const fn is_hovered(self) -> bool {
        self.hovered
    }

    /// Whether the element is currently pressed.
    #[must_use]
    pub const fn is_pressed(self) -> bool {
        self.pressed
    }

    /// Whether the element has keyboard focus.
    #[must_use]
    pub const fn is_focused(self) -> bool {
        self.focused
    }

    /// Whether interaction is disabled.
    #[must_use]
    pub const fn is_disabled(self) -> bool {
        self.disabled
    }

    /// Pointer entered/left.
    pub fn set_hovered(&mut self, hovered: bool) {
        self.hovered = hovered;
    }

    /// Focus changed.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.pressed = false;
        }
    }

    /// Disabled changed (clears any in-flight press).
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled {
            self.pressed = false;
        }
    }

    /// Pointer pressed. Returns whether the press was accepted.
    pub fn pointer_down(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.pressed = true;
        true
    }

    /// Pointer released. Returns `true` when this release
    /// activates (press started here and not disabled).
    pub fn pointer_up(&mut self) -> bool {
        let activate = self.pressed && !self.disabled;
        self.pressed = false;
        activate
    }

    /// Pointer cancelled (dragged away, capture lost, …).
    pub fn pointer_cancel(&mut self) {
        self.pressed = false;
    }

    /// Key-down activation (`Enter`/`Space` while focused).
    /// Returns `true` on activation; Space repeats are ignored
    /// after the first (`key_up` releases).
    #[must_use]
    pub fn key_down(self, key: &str) -> bool {
        !self.disabled && self.focused && (key == "enter" || key == "space")
    }

    /// Key-up activation for `Space` (button convention: Space
    /// activates on release, Enter on press).
    #[must_use]
    pub fn key_up(self, key: &str) -> bool {
        !self.disabled && self.focused && key == "space"
    }
}

/// Headless toggle behaviour (checked/disabled) for switches,
/// checkboxes, and custom toggles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToggleableState {
    checked: bool,
    disabled: bool,
}

impl ToggleableState {
    /// Unchecked, enabled state.
    #[must_use]
    pub const fn new() -> ToggleableState {
        ToggleableState {
            checked: false,
            disabled: false,
        }
    }

    /// State with an initial checked value.
    #[must_use]
    pub const fn checked(value: bool) -> ToggleableState {
        ToggleableState {
            checked: value,
            disabled: false,
        }
    }

    /// Whether toggled on.
    #[must_use]
    pub const fn is_checked(self) -> bool {
        self.checked
    }

    /// Whether disabled.
    #[must_use]
    pub const fn is_disabled(self) -> bool {
        self.disabled
    }

    /// Disabled changed.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    /// Set the checked value (no-op while disabled when
    /// `value` would change it). Returns the current value.
    pub fn set_checked(&mut self, value: bool) -> bool {
        if !self.disabled {
            self.checked = value;
        }
        self.checked
    }

    /// Toggle. Returns the new value, or `None` while disabled.
    pub fn toggle(&mut self) -> Option<bool> {
        if self.disabled {
            return None;
        }
        self.checked = !self.checked;
        Some(self.checked)
    }
}

/// Headless single-selection behaviour (tabs, radio groups,
/// listboxes, menus) with optional disabled items and wrapping.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectableState {
    selected: Option<usize>,
    count: usize,
    wrap: bool,
    disabled: Vec<bool>,
}

impl SelectableState {
    /// Empty selection over `count` items.
    #[must_use]
    pub fn new(count: usize) -> SelectableState {
        SelectableState {
            selected: None,
            count,
            wrap: true,
            disabled: vec![false; count],
        }
    }

    /// Currently selected index.
    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    /// Item count.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.count
    }

    /// Whether navigation wraps at the ends.
    #[must_use]
    pub const fn wrap(&self) -> bool {
        self.wrap
    }

    /// Enable wrapping navigation.
    pub fn set_wrap(&mut self, wrap: bool) {
        self.wrap = wrap;
    }

    /// Whether item `index` is disabled.
    #[must_use]
    pub fn is_disabled(&self, index: usize) -> bool {
        self.disabled.get(index).copied().unwrap_or(true)
    }

    /// Disable/enable an item (selecting another item if the
    /// current selection becomes disabled).
    pub fn set_disabled(&mut self, index: usize, disabled: bool) {
        if index >= self.count {
            return;
        }
        if self.disabled.len() < self.count {
            self.disabled.resize(self.count, false);
        }
        self.disabled[index] = disabled;
        if disabled && self.selected == Some(index) {
            self.selected = self.first_enabled_from(index + 1);
        }
    }

    /// Resize the item set (selection clamps to enabled items).
    pub fn set_count(&mut self, count: usize) {
        self.count = count;
        self.disabled.resize(count, false);
        if let Some(selected) = self.selected {
            if selected >= count || self.is_disabled(selected) {
                self.selected = self.first_enabled_from(0);
            }
        }
    }

    /// Select `index`. Returns whether the selection changed.
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.count || self.is_disabled(index) {
            return false;
        }
        let changed = self.selected != Some(index);
        self.selected = Some(index);
        changed
    }

    /// Clear the selection.
    pub fn clear(&mut self) {
        self.selected = None;
    }

    /// Move to the next enabled item. Returns the new selection.
    pub fn move_next(&mut self) -> Option<usize> {
        let start = match self.selected {
            Some(index) => index + 1,
            None => 0,
        };
        self.selected = self.first_enabled_from(start).or_else(|| {
            if self.wrap {
                self.first_enabled_from(0)
            } else {
                None
            }
        });
        self.selected
    }

    /// Move to the previous enabled item.
    pub fn move_previous(&mut self) -> Option<usize> {
        let Some(current) = self.selected else {
            return self.move_last();
        };
        let mut index = current;
        loop {
            if index == 0 {
                if !self.wrap {
                    return self.selected;
                }
                index = self.count;
            }
            index -= 1;
            if index >= self.count {
                continue;
            }
            if !self.is_disabled(index) {
                self.selected = Some(index);
                return self.selected;
            }
            if index == 0 {
                return self.selected;
            }
        }
    }

    /// Select the first enabled item.
    pub fn move_first(&mut self) -> Option<usize> {
        self.selected = self.first_enabled_from(0);
        self.selected
    }

    /// Select the last enabled item.
    pub fn move_last(&mut self) -> Option<usize> {
        let mut index = self.count;
        while index > 0 {
            index -= 1;
            if !self.is_disabled(index) {
                self.selected = Some(index);
                return self.selected;
            }
        }
        self.selected = None;
        None
    }

    fn first_enabled_from(&self, start: usize) -> Option<usize> {
        (start..self.count).find(|index| !self.is_disabled(*index))
    }
}

/// Apply an [`InteractionHandlers`] to any element.
pub trait InteractionExt: Sized {
    /// Wrap this element in a plain div carrying the configured
    /// pointer/key handlers (mouse down/up/move, key down/up —
    /// the handlers a stateless `Div` supports). For click,
    /// double-click, and mouse enter/leave (stateful-div
    /// handlers), use [`InteractionExt::interaction_id`].
    /// Inactive configs return the element unchanged.
    fn interaction(self, config: InteractionHandlers) -> gpui::AnyElement
    where
        Self: IntoElement;

    /// Like [`InteractionExt::interaction`] but wraps in a
    /// stateful div keyed by `id`, enabling click, double-click,
    /// and mouse enter/leave handlers.
    fn interaction_id(
        self,
        id: impl Into<gpui::ElementId>,
        config: InteractionHandlers,
    ) -> gpui::AnyElement
    where
        Self: IntoElement;
}

impl<E> InteractionExt for E
where
    E: IntoElement,
{
    fn interaction(self, config: InteractionHandlers) -> gpui::AnyElement
    where
        Self: IntoElement,
    {
        if !config.is_active() {
            return self.into_any_element();
        }
        apply_interaction(div().child(self.into_any_element()), &config)
    }

    fn interaction_id(
        self,
        id: impl Into<gpui::ElementId>,
        config: InteractionHandlers,
    ) -> gpui::AnyElement
    where
        Self: IntoElement,
    {
        if !config.is_active() {
            return self.into_any_element();
        }
        apply_interaction_stateful(id, self.into_any_element(), &config)
    }
}

/// Apply the stateless-`Div` handler subset to an existing `Div`.
pub(crate) fn apply_interaction(
    mut element: Div,
    config: &InteractionHandlers,
) -> gpui::AnyElement {
    if !config.enabled {
        return element.into_any_element();
    }
    if let Some(handler) = &config.on_mouse_down {
        let handler = handler.clone();
        element = element.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_up {
        let handler = handler.clone();
        element = element.on_mouse_up(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_move {
        let handler = handler.clone();
        element = element.on_mouse_move(move |event, window, cx| handler(event, window, cx));
    }
    if let Some(handler) = &config.on_key_down {
        let handler = handler.clone();
        element = element.on_key_down(move |event, window, cx| handler(event, window, cx));
    }
    if let Some(handler) = &config.on_key_up {
        let handler = handler.clone();
        element = element.on_key_up(move |event, window, cx| handler(event, window, cx));
    }
    element.into_any_element()
}

/// Apply the full handler set on a stateful wrapper div keyed by
/// `id` (click/double-click/enter/leave included).
pub(crate) fn apply_interaction_stateful(
    id: impl Into<gpui::ElementId>,
    element: gpui::AnyElement,
    config: &InteractionHandlers,
) -> gpui::AnyElement {
    let mut element = <Div as InteractiveElement>::id(div().child(element), id);
    if !config.enabled {
        return element.into_any_element();
    }
    if config.on_click.is_some() || config.on_double_click.is_some() {
        // GPUI 0.2.2 has no on_double_click; ClickEvent.click_count
        // distinguishes single (1) from double (2+) clicks.
        let single = config.on_click.clone();
        let double = config.on_double_click.clone();
        element = element.on_click(move |event, window, cx| {
            if event.click_count() >= 2 {
                if let Some(handler) = &double {
                    handler(event, window, cx);
                }
            } else if let Some(handler) = &single {
                handler(event, window, cx);
            }
        });
    }
    if let Some(handler) = &config.on_mouse_down {
        let handler = handler.clone();
        element = element.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_up {
        let handler = handler.clone();
        element = element.on_mouse_up(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_move {
        let handler = handler.clone();
        element = element.on_mouse_move(move |event, window, cx| handler(event, window, cx));
    }
    if config.on_mouse_enter.is_some() || config.on_mouse_leave.is_some() {
        // GPUI 0.2.2 Stateful has on_hover (transition-only), which
        // maps exactly onto enter/leave edges.
        let enter = config.on_mouse_enter.clone();
        let leave = config.on_mouse_leave.clone();
        element = element.on_hover(move |hovered, window, cx| {
            if *hovered {
                if let Some(handler) = &enter {
                    handler(window, cx);
                }
            } else if let Some(handler) = &leave {
                handler(window, cx);
            }
        });
    }
    if let Some(handler) = &config.on_key_down {
        let handler = handler.clone();
        element = element.on_key_down(move |event, window, cx| handler(event, window, cx));
    }
    if let Some(handler) = &config.on_key_up {
        let handler = handler.clone();
        element = element.on_key_up(move |event, window, cx| handler(event, window, cx));
    }
    element.into_any_element()
}
