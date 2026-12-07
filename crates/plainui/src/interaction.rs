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
    App, ClickEvent, Div, IntoElement, InteractiveElement, KeyDownEvent, KeyUpEvent,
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
pub(crate) fn apply_interaction(mut element: Div, config: &InteractionHandlers) -> gpui::AnyElement {
    if !config.enabled {
        return element.into_any_element();
    }
    if let Some(handler) = &config.on_mouse_down {
        let handler = handler.clone();
        element = element.on_mouse_down(
            gpui::MouseButton::Left,
            move |event, window, cx| handler(event, window, cx),
        );
    }
    if let Some(handler) = &config.on_mouse_up {
        let handler = handler.clone();
        element =
            element.on_mouse_up(gpui::MouseButton::Left, move |event, window, cx| {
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
        element = element.on_mouse_down(
            gpui::MouseButton::Left,
            move |event, window, cx| handler(event, window, cx),
        );
    }
    if let Some(handler) = &config.on_mouse_up {
        let handler = handler.clone();
        element =
            element.on_mouse_up(gpui::MouseButton::Left, move |event, window, cx| {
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
