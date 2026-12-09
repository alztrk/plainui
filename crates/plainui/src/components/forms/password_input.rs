//! PasswordInput: a masked text field with a visibility-toggle
//! button, built on the shared `TextInputState` entity (the
//! same entity-wrapping pattern as `NumberInputState`).
//!
//! Create it like the number input itself:
//! `cx.new(|cx| PasswordInputState::new(cx).placeholder("Password"))`
//! and embed the entity as a child element. The inner field
//! starts masked (`TextInputState::set_password(true)`); the
//! trailing eye button toggles masking through the same setter
//! and flips its accessible label between "Show password" and
//! "Hide password".

use crate::components::text_input::TextInputState;
use crate::icons::{Icon, IconKind};
use crate::theme::Theme;
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, WeakEntity,
    Window, div, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Password change handler receiving the new (unmasked) value.
pub type PasswordHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

struct PasswordCore {
    visible: Cell<bool>,
    disabled: Cell<bool>,
    placeholder: RefCell<String>,
    last_value: RefCell<String>,
    theme: RefCell<Option<Theme>>,
    on_change: RefCell<Option<PasswordHandler>>,
    weak_self: RefCell<Option<WeakEntity<PasswordInputState>>>,
    // Builder generation vs. last-applied-to-inner generation.
    generation: Cell<u64>,
    applied_generation: Cell<u64>,
}

impl PasswordCore {
    fn bump(&self) {
        self.generation.set(self.generation.get() + 1);
    }

    /// Flip masking on the inner field and repaint this entity
    /// (the toggle icon/label are rendered here).
    fn toggle_visibility(&self, input: &Entity<TextInputState>, cx: &mut App) {
        let next = !self.visible.get();
        self.visible.set(next);
        input.update(cx, |state, inner_cx| {
            state.set_password(!next);
            inner_cx.notify();
        });
        if let Some(this) = self.weak_self.borrow().clone() {
            let _ = this.update(cx, |_state, inner_cx| inner_cx.notify());
        }
    }
}

/// Password field entity (owning a masked `TextInputState`).
pub struct PasswordInputState {
    core: Rc<PasswordCore>,
    input: Entity<TextInputState>,
}

impl std::fmt::Debug for PasswordInputState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PasswordInputState")
            .field("visible", &self.core.visible.get())
            .field("disabled", &self.core.disabled.get())
            .finish_non_exhaustive()
    }
}

impl PasswordInputState {
    /// New password input (masked by default).
    #[must_use]
    pub fn new(cx: &mut Context<Self>) -> PasswordInputState {
        let core = Rc::new(PasswordCore {
            visible: Cell::new(false),
            disabled: Cell::new(false),
            placeholder: RefCell::new(String::new()),
            last_value: RefCell::new(String::new()),
            theme: RefCell::new(None),
            on_change: RefCell::new(None),
            weak_self: RefCell::new(None),
            generation: Cell::new(1),
            applied_generation: Cell::new(0),
        });
        let input = {
            let handler_core = core.clone();
            cx.new(|inner_cx| {
                TextInputState::new(inner_cx).password(true).on_change(
                    move |text: &str, window: &mut Window, app: &mut App| {
                        *handler_core.last_value.borrow_mut() = text.to_string();
                        if let Some(handler) = &*handler_core.on_change.borrow() {
                            handler(text, window, app);
                        }
                    },
                )
            })
        };
        *core.weak_self.borrow_mut() = Some(cx.weak_entity());
        PasswordInputState { core, input }
    }

    /// The wrapped text-input entity (escape hatch: embed or
    /// style the field directly).
    #[must_use]
    pub fn text_input(&self) -> Entity<TextInputState> {
        self.input.clone()
    }

    /// Current (unmasked) value.
    #[must_use]
    pub fn value(&self) -> String {
        self.core.last_value.borrow().clone()
    }

    /// Whether the value is currently shown in clear text.
    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.core.visible.get()
    }

    /// Set visibility programmatically (updates the inner
    /// field's masking; does not fire `on_change`).
    pub fn set_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        self.core.visible.set(visible);
        self.core.bump();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            state.set_password(!visible);
            inner_cx.notify();
        });
        cx.notify();
    }

    /// Programmatically replace the value (selection moves to
    /// the end of the inner field; does not fire `on_change`).
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        let value = value.into();
        *self.core.last_value.borrow_mut() = value.clone();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            if state.set_value(value) {
                inner_cx.notify();
            }
        });
        cx.notify();
    }

    /// Start shown in clear text (`true`) or masked (default).
    #[must_use]
    pub fn initial_visible(self, visible: bool) -> PasswordInputState {
        self.core.visible.set(visible);
        self.core.bump();
        self
    }

    /// Placeholder text shown while empty.
    #[must_use]
    pub fn placeholder(self, placeholder: impl Into<String>) -> PasswordInputState {
        *self.core.placeholder.borrow_mut() = placeholder.into();
        self.core.bump();
        self
    }

    /// Disabled state (field and toggle blocked).
    #[must_use]
    pub fn disabled(self, disabled: bool) -> PasswordInputState {
        self.core.disabled.set(disabled);
        self.core.bump();
        self
    }

    /// Theme for the inner field and toggle button.
    #[must_use]
    pub fn theme(self, theme: Theme) -> PasswordInputState {
        *self.core.theme.borrow_mut() = Some(theme);
        self.core.bump();
        self
    }

    /// Change handler receiving the new value after every edit.
    #[must_use]
    pub fn on_change(
        self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> PasswordInputState {
        *self.core.on_change.borrow_mut() = Some(Rc::new(handler));
        self
    }

    fn sync_inner(&self, cx: &mut Context<Self>) {
        if self.core.generation.get() == self.core.applied_generation.get() {
            return;
        }
        self.core.applied_generation.set(self.core.generation.get());
        let disabled = self.core.disabled.get();
        let masked = !self.core.visible.get();
        let placeholder = self.core.placeholder.borrow().clone();
        let theme = self.core.theme.borrow().clone();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            state.set_disabled(disabled);
            state.set_password(masked);
            state.set_placeholder(placeholder);
            if let Some(theme) = theme {
                state.set_theme(theme, inner_cx);
            }
        });
    }
}

impl Render for PasswordInputState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_inner(cx);
        let core = self.core.clone();
        let input = self.input.clone();
        let disabled = core.disabled.get();
        let visible = core.visible.get();
        let entity_id = cx.entity_id();
        let toggle = {
            let core_for_toggle = core.clone();
            let input = input.clone();
            let id = gpui::ElementId::NamedChild(
                Box::new(gpui::ElementId::View(entity_id)),
                gpui::SharedString::from("visibility-toggle"),
            );
            let mut button =
                crate::components::button::IconButton::new(id, Icon::new(IconKind::Eye))
                    .disabled(disabled)
                    .accessible_label(if visible {
                        "Hide password"
                    } else {
                        "Show password"
                    })
                    .on_click(move |_event, _window, app| {
                        core_for_toggle.toggle_visibility(&input, app);
                    });
            if let Some(theme) = core.theme.borrow().clone() {
                button = button.theme(theme);
            }
            button
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .child(div().flex_1().child(input))
            .child(toggle)
    }
}
