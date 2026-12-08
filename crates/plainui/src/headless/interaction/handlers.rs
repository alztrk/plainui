//! handlers (split from `interaction.rs`; see the parent module docs).

use gpui::{
    App, ClickEvent, Div, InteractiveElement, IntoElement, KeyDownEvent, KeyUpEvent,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, StatefulInteractiveElement,
    Window, div,
};
use std::rc::Rc;

use super::behaviors::*;
use super::editable::*;
use super::preset::*;
use super::states::*;
use super::*;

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
