//! EditableText: display text that switches to an inline text
//! editor on click (or programmatically), committing on Enter
//! (and optionally on blur) and cancelling on Escape.
//!
//! Composition over [`TextInputState`]; the committed value lives
//! in this entity, the in-progress edit lives in the inner field.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    App, AppContext, Context, CursorStyle, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::components::forms::text_input::TextInputState;
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};

/// Commit handler receiving the new committed text.
pub type EditableCommitHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

struct EditableCore {
    value: RefCell<String>,
    editing: Cell<bool>,
    read_only: Cell<bool>,
    commit_on_blur: Cell<bool>,
    validate: RefCell<Option<Rc<dyn Fn(&str) -> Result<(), String> + 'static>>>,
    error: RefCell<Option<String>>,
    theme: RefCell<Option<Theme>>,
    on_commit: RefCell<Option<EditableCommitHandler>>,
    weak_self: RefCell<Option<gpui::WeakEntity<EditableTextState>>>,
    input: RefCell<Option<Entity<TextInputState>>>,
}

impl EditableCore {
    fn commit(&self, text: &str, window: &mut Window, app: &mut App) -> Result<(), String> {
        if let Some(validate) = &*self.validate.borrow() {
            if let Err(message) = validate(text) {
                *self.error.borrow_mut() = Some(message.clone());
                self.editing.set(true);
                if let Some(weak) = self.weak_self.borrow().clone() {
                    let _ = weak.update(app, |_this, cx| cx.notify());
                }
                return Err(message);
            }
        }
        *self.error.borrow_mut() = None;
        *self.value.borrow_mut() = text.to_string();
        self.editing.set(false);
        if let Some(handler) = &*self.on_commit.borrow() {
            handler(text, window, app);
        }
        if let Some(weak) = self.weak_self.borrow().clone() {
            let _ = weak.update(app, |_this, cx| cx.notify());
        }
        Ok(())
    }

    fn cancel(&self, app: &mut App) {
        self.editing.set(false);
        *self.error.borrow_mut() = None;
        if let Some(input) = self.input.borrow().clone() {
            let value = self.value.borrow().clone();
            input.update(app, |state, cx| {
                let _ = state.set_value(value);
                cx.notify();
            });
        }
        if let Some(weak) = self.weak_self.borrow().clone() {
            let _ = weak.update(app, |_this, cx| cx.notify());
        }
    }
}

/// Inline-editable text entity.
pub struct EditableTextState {
    core: Rc<EditableCore>,
    input: Entity<TextInputState>,
}

impl std::fmt::Debug for EditableTextState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EditableTextState")
            .field("editing", &self.core.editing.get())
            .field("read_only", &self.core.read_only.get())
            .finish_non_exhaustive()
    }
}

impl EditableTextState {
    /// New editable text holding `initial`.
    #[must_use]
    pub fn new(cx: &mut Context<Self>, initial: impl Into<String>) -> EditableTextState {
        let core = Rc::new(EditableCore {
            value: RefCell::new(initial.into()),
            editing: Cell::new(false),
            read_only: Cell::new(false),
            commit_on_blur: Cell::new(true),
            validate: RefCell::new(None),
            error: RefCell::new(None),
            theme: RefCell::new(None),
            on_commit: RefCell::new(None),
            weak_self: RefCell::new(None),
            input: RefCell::new(None),
        });
        let initial_value = core.value.borrow().clone();
        let input = {
            let submit_core = core.clone();
            cx.new(|inner_cx| {
                TextInputState::new(inner_cx)
                    .initial_value(initial_value)
                    .on_submit(move |text: &str, window: &mut Window, app: &mut App| {
                        let _ = submit_core.commit(text, window, app);
                    })
                    .on_blur({
                        let blur_core = core.clone();
                        move |window: &mut Window, app: &mut App| {
                            if blur_core.editing.get()
                                && blur_core.commit_on_blur.get()
                                && blur_core.error.borrow().is_none()
                            {
                                // Commit the inner field's current
                                // text; validation failure keeps the
                                // editor open with the error shown.
                                let text = blur_core
                                    .input
                                    .borrow()
                                    .as_ref()
                                    .map_or_else(String::new, |entity| {
                                        entity.read(app).value().to_string()
                                    });
                                let _ = blur_core.commit(&text, window, app);
                            }
                        }
                    })
            })
        };
        *core.input.borrow_mut() = Some(input.clone());
        *core.weak_self.borrow_mut() = Some(cx.weak_entity());
        EditableTextState { core, input }
    }

    /// The wrapped editor entity (escape hatch; present while
    /// editing).
    #[must_use]
    pub fn text_input(&self) -> Entity<TextInputState> {
        self.input.clone()
    }

    /// Committed value.
    #[must_use]
    pub fn value(&self) -> String {
        self.core.value.borrow().clone()
    }

    /// Whether the inline editor is active.
    #[must_use]
    pub fn is_editing(&self) -> bool {
        self.core.editing.get()
    }

    /// Replace the committed value and reset the editor content
    /// (does not fire `on_commit`).
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        let value = value.into();
        *self.core.value.borrow_mut() = value.clone();
        *self.core.error.borrow_mut() = None;
        self.core.editing.set(false);
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            let _ = state.set_value(value);
            inner_cx.notify();
        });
        cx.notify();
    }

    /// Enter edit mode and focus the editor (no-op when
    /// read-only).
    pub fn start_editing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.core.read_only.get() {
            return;
        }
        self.core.editing.set(true);
        *self.core.error.borrow_mut() = None;
        let value = self.core.value.borrow().clone();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            let _ = state.set_value(value);
            state.focus_handle(inner_cx).focus(window, inner_cx);
            inner_cx.notify();
        });
        cx.notify();
    }

    /// Leave edit mode without committing (editor text resets to
    /// the committed value).
    pub fn cancel_editing(&mut self, cx: &mut Context<Self>) {
        self.core.editing.set(false);
        *self.core.error.borrow_mut() = None;
        let value = self.core.value.borrow().clone();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            let _ = state.set_value(value);
            inner_cx.notify();
        });
        cx.notify();
    }

    // -- configuration builders --

    /// Read-only: never enters edit mode.
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> EditableTextState {
        self.core.read_only.set(read_only);
        self
    }

    /// Commit on blur (default true). Validation failure still
    /// keeps the editor open.
    #[must_use]
    pub fn commit_on_blur(mut self, commit: bool) -> EditableTextState {
        self.core.commit_on_blur.set(commit);
        self
    }

    /// Validator: `Err(message)` blocks the commit and shows the
    /// message under the editor.
    #[must_use]
    pub fn validate(
        mut self,
        validator: impl Fn(&str) -> Result<(), String> + 'static,
    ) -> EditableTextState {
        *self.core.validate.borrow_mut() = Some(Rc::new(validator));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> EditableTextState {
        *self.core.theme.borrow_mut() = Some(theme);
        self
    }

    /// Commit handler.
    #[must_use]
    pub fn on_commit(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> EditableTextState {
        *self.core.on_commit.borrow_mut() = Some(Rc::new(handler));
        self
    }
}

impl Focusable for EditableTextState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for EditableTextState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let core = self.core.clone();
        let theme = resolve_theme(core.theme.borrow().clone());
        let tokens = theme.tokens.clone();
        let editing = core.editing.get();
        let read_only = core.read_only.get();
        if editing {
            let weak = core
                .weak_self
                .borrow()
                .clone()
                .expect("weak_self set in new()");
            let mut column = div()
                .id(gpui::ElementId::View(cx.entity_id()))
                .flex()
                .flex_col()
                .gap(px(2.0))
                .on_key_down(move |event, _window, app| {
                    if event.keystroke.key == "escape" {
                        let _ = weak.update(app, |this, cx| this.cancel_editing(cx));
                    }
                })
                .child(div().child(self.input.clone()));
            if let Some(error) = core.error.borrow().clone() {
                column = column.child(
                    div()
                        .typography_token(&tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                        .text_theme(&theme, SemanticColor::Destructive)
                        .child(error),
                );
            }
            return column.into_any_element();
        }
        let value = core.value.borrow().clone();
        let weak = core
            .weak_self
            .borrow()
            .clone()
            .expect("weak_self set in new()");
        let mut display = div()
            .id(gpui::ElementId::View(cx.entity_id()))
            .flex()
            .flex_row()
            .items_center()
            .px(tokens.spacing(1.0))
            .py(tokens.spacing(0.5))
            .rounded_token(&tokens, crate::tokens::Radius::Sm)
            .typography_token(&tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
            .text_theme(
                &theme,
                if read_only {
                    SemanticColor::MutedForeground
                } else {
                    SemanticColor::Foreground
                },
            )
            .child(if value.is_empty() {
                "—".to_string()
            } else {
                value
            });
        if !read_only {
            display =
                display
                    .cursor(CursorStyle::PointingHand)
                    .on_click(move |_event, window, app| {
                        let _ = weak.update(app, |this, cx| this.start_editing(window, cx));
                    });
        }
        display.into_any_element()
    }
}
