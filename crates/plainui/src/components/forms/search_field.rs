//! SearchField: a text input with a leading search icon, an
//! optional loading spinner, and a clear button that appears
//! while the field has content.
//!
//! Composition over the shared [`TextInputState`] editing engine
//! (IME, selection, clipboard) — this component adds only search
//! presentation and clear/submit wiring. Escape clears the field
//! when `.clear_on_escape(true)` (default); submission fires on
//! Enter through the inner field's submit handler.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    ParentElement, Render, Styled, Window, div, px,
};

use crate::components::forms::text_input::TextInputState;
use crate::icons::{Icon, IconKind};
use crate::semantic::SemanticColor;
use crate::theme::{Theme, resolve_theme};

/// Search change handler receiving the new text.
pub type SearchChangeHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;
/// Search submit handler receiving the submitted text.
pub type SearchSubmitHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;
/// Search clear handler (no payload).
pub type SearchClearHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

struct SearchCore {
    disabled: Cell<bool>,
    read_only: Cell<bool>,
    placeholder: RefCell<String>,
    applied_disabled: Cell<bool>,
    applied_read_only: Cell<bool>,
    loading: Cell<bool>,
    clear_on_escape: Cell<bool>,
    last_value: RefCell<String>,
    theme: RefCell<Option<Theme>>,
    on_change: RefCell<Option<SearchChangeHandler>>,
    on_submit: RefCell<Option<SearchSubmitHandler>>,
    on_clear: RefCell<Option<SearchClearHandler>>,
    weak_self: RefCell<Option<gpui::WeakEntity<SearchFieldState>>>,
}

impl SearchCore {
    fn notify_self(&self, app: &mut App) {
        if let Some(weak) = self.weak_self.borrow().clone() {
            let _ = weak.update(app, |_this, cx| cx.notify());
        }
    }
}

/// Leading search glyph rendered inside the text input's own border
/// (via its leading slot), following the field's theme.
struct SearchGlyphView {
    core: Rc<SearchCore>,
}

impl Render for SearchGlyphView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let theme = resolve_theme(self.core.theme.borrow().clone());
        div()
            .text_color(theme.colors.get(SemanticColor::MutedForeground))
            .child(
                Icon::new(IconKind::Search)
                    .size_px(theme.tokens.icon_size(crate::tokens::IconSize::Sm)),
            )
    }
}

/// Search field entity (owns a `TextInputState`).
pub struct SearchFieldState {
    core: Rc<SearchCore>,
    input: Entity<TextInputState>,
}

impl std::fmt::Debug for SearchFieldState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SearchFieldState")
            .field("disabled", &self.core.disabled.get())
            .field("loading", &self.core.loading.get())
            .finish_non_exhaustive()
    }
}

impl SearchFieldState {
    /// New empty search field.
    #[must_use]
    pub fn new(cx: &mut Context<Self>) -> SearchFieldState {
        let core = Rc::new(SearchCore {
            disabled: Cell::new(false),
            read_only: Cell::new(false),
            placeholder: RefCell::new("Search".to_string()),
            applied_disabled: Cell::new(false),
            applied_read_only: Cell::new(false),
            loading: Cell::new(false),
            clear_on_escape: Cell::new(true),
            last_value: RefCell::new(String::new()),
            theme: RefCell::new(None),
            on_change: RefCell::new(None),
            on_submit: RefCell::new(None),
            on_clear: RefCell::new(None),
            weak_self: RefCell::new(None),
        });
        let glyph = cx.new(|_| SearchGlyphView { core: core.clone() });
        let input = {
            let change_core = core.clone();
            let submit_core = core.clone();
            cx.new(|inner_cx| {
                TextInputState::new(inner_cx)
                    .placeholder("Search")
                    .leading(glyph)
                    .on_change(move |text: &str, window: &mut Window, app: &mut App| {
                        *change_core.last_value.borrow_mut() = text.to_string();
                        if let Some(handler) = &*change_core.on_change.borrow() {
                            handler(text, window, app);
                        }
                        change_core.notify_self(app);
                    })
                    .on_submit(move |text: &str, window: &mut Window, app: &mut App| {
                        if let Some(handler) = &*submit_core.on_submit.borrow() {
                            handler(text, window, app);
                        }
                    })
            })
        };
        *core.weak_self.borrow_mut() = Some(cx.weak_entity());
        SearchFieldState { core, input }
    }

    /// The wrapped text-input entity (escape hatch).
    #[must_use]
    pub fn text_input(&self) -> Entity<TextInputState> {
        self.input.clone()
    }

    /// Current text.
    #[must_use]
    pub fn value(&self) -> String {
        self.core.last_value.borrow().clone()
    }

    /// Replace the text (does not fire `on_change`).
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        let value = value.into();
        (*self.core.last_value.borrow_mut()).clone_from(&value);
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            if state.set_value(value) {
                inner_cx.notify();
            }
        });
        cx.notify();
    }

    /// Clear the text and fire `on_clear` when set.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_value("", cx);
    }

    /// Whether the field is loading (spinner replaces the clear
    /// button while non-empty, and shows alone while empty).
    #[must_use]
    pub fn is_loading(&self) -> bool {
        self.core.loading.get()
    }

    /// Set loading presentation.
    pub fn set_loading(&mut self, loading: bool, cx: &mut Context<Self>) {
        self.core.loading.set(loading);
        cx.notify();
    }

    // -- configuration builders (consuming, pre-entity use) --

    /// Placeholder text shown while empty.
    #[must_use]
    pub fn placeholder(self, placeholder: impl Into<String>) -> SearchFieldState {
        *self.core.placeholder.borrow_mut() = placeholder.into();
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> SearchFieldState {
        self.core.disabled.set(disabled);
        self
    }

    /// Read-only state.
    #[must_use]
    pub fn read_only(self, read_only: bool) -> SearchFieldState {
        self.core.read_only.set(read_only);
        self
    }

    /// Loading presentation (spinner).
    #[must_use]
    pub fn loading(self, loading: bool) -> SearchFieldState {
        self.core.loading.set(loading);
        self
    }

    /// Escape clears the field (default `true`).
    #[must_use]
    pub fn clear_on_escape(self, clear: bool) -> SearchFieldState {
        self.core.clear_on_escape.set(clear);
        self
    }

    /// Theme for icon colours.
    #[must_use]
    pub fn theme(self, theme: Theme) -> SearchFieldState {
        *self.core.theme.borrow_mut() = Some(theme);
        self
    }

    /// Change handler (fires on every edit).
    #[must_use]
    pub fn on_change(
        self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> SearchFieldState {
        *self.core.on_change.borrow_mut() = Some(Rc::new(handler));
        self
    }

    /// Submit handler (fires on Enter).
    #[must_use]
    pub fn on_submit(
        self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> SearchFieldState {
        *self.core.on_submit.borrow_mut() = Some(Rc::new(handler));
        self
    }

    /// Clear handler (fires from the clear button / Escape-clear).
    #[must_use]
    pub fn on_clear(self, handler: impl Fn(&mut Window, &mut App) + 'static) -> SearchFieldState {
        *self.core.on_clear.borrow_mut() = Some(Rc::new(handler));
        self
    }
}

impl Focusable for SearchFieldState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for SearchFieldState {
    #[allow(clippy::too_many_lines)] // field + clear-button assembly in one pass
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let core = self.core.clone();
        let input = self.input.clone();
        // Sync disabled/read-only into the inner field.
        let disabled = core.disabled.get();
        let read_only = core.read_only.get();
        let placeholder = core.placeholder.borrow().clone();
        input.update(cx, |state, inner_cx| {
            let mut changed = false;
            if core.applied_disabled.get() != disabled {
                core.applied_disabled.set(disabled);
                state.set_disabled(disabled);
                changed = true;
            }
            if core.applied_read_only.get() != read_only {
                core.applied_read_only.set(read_only);
                state.set_readonly(read_only);
                changed = true;
            }
            if state.set_placeholder(placeholder) {
                changed = true;
            }
            if changed {
                inner_cx.notify();
            }
        });
        let theme = resolve_theme(core.theme.borrow().clone());
        let has_text = !core.last_value.borrow().is_empty();
        let loading = core.loading.get();

        let mut trailing: Vec<gpui::AnyElement> = Vec::new();
        if loading {
            trailing.push(
                div()
                    .child(crate::components::display::spinner::Spinner::new(
                        gpui::ElementId::NamedChild(
                            Arc::new(gpui::ElementId::View(cx.entity_id())),
                            gpui::SharedString::from("search-spinner"),
                        ),
                    ))
                    .into_any_element(),
            );
        } else if has_text && !disabled && !read_only {
            let clear_core = core.clone();
            let clear_input = input.clone();
            #[allow(clippy::expect_used)] // weak_self is set in new() before render
            let weak_for_clear = core
                .weak_self
                .borrow()
                .clone()
                .expect("weak_self set in new()");
            let button = crate::components::actions::button::IconButton::new(
                gpui::ElementId::NamedChild(
                    Arc::new(gpui::ElementId::View(cx.entity_id())),
                    gpui::SharedString::from("search-clear"),
                ),
                Icon::new(IconKind::X),
            )
            .theme(theme.clone())
            .accessible_label("Clear search")
            .on_click(move |_event, window, app| {
                let _ = weak_for_clear.update(app, |this, cx| {
                    this.clear(cx);
                });
                clear_input.update(app, |state, inner_cx| {
                    let _ = state.set_value("");
                    inner_cx.notify();
                    let _ = window;
                });
                let _ = clear_core;
                if let Some(handler) = &*clear_core.on_clear.borrow() {
                    // Re-borrow after update; handler stored in core.
                    handler(window, app);
                }
            });
            trailing.push(button.into_any_element());
        }

        let mut row = div()
            .id(gpui::ElementId::View(cx.entity_id()))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .child(div().flex_1().child(input));
        for element in trailing {
            row = row.child(element);
        }
        if core.clear_on_escape.get() && !disabled && !read_only {
            #[allow(clippy::expect_used)] // weak_self is set in new() before render
            let weak = core
                .weak_self
                .borrow()
                .clone()
                .expect("weak_self set in new()");
            let clear_core = core.clone();
            row = row.on_key_down(move |event, window, app| {
                if event.keystroke.key == "escape" {
                    let _ = weak.update(app, SearchFieldState::clear);
                    if let Some(handler) = &*clear_core.on_clear.borrow() {
                        handler(window, app);
                    }
                    window.prevent_default();
                }
            });
        }
        row.into_any_element()
    }
}
