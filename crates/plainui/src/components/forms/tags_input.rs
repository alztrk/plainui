//! TagsInput: removable chips plus a text entry that appends a
//! tag on Enter (configurable delimiters also confirm).
//!
//! Composition over the shared [`TextInputState`] editor and
//! [`Chip`] presentation. Rules: entered text is trimmed; empty
//! submissions are ignored; duplicates are rejected unless
//! `.allow_duplicates(true)`; at most `.max_tags(..)` tags are
//! kept; `.max_length(..)` truncates an over-long entry.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

use gpui::{
    App, AppContext, Context, Entity, FocusHandle, Focusable, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};

use crate::components::display::chip::Chip;
use crate::components::forms::text_input::TextInputState;
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};

/// Tags change handler receiving the full tag list.
pub type TagsChangeHandler = Rc<dyn Fn(&[String], &mut Window, &mut App) + 'static>;

struct TagsCore {
    tags: RefCell<Vec<String>>,
    disabled: Cell<bool>,
    read_only: Cell<bool>,
    allow_duplicates: Cell<bool>,
    max_tags: Cell<usize>,
    max_length: Cell<usize>,
    delimiters: RefCell<Vec<char>>,
    placeholder: RefCell<String>,
    applied_disabled: Cell<bool>,
    applied_read_only: Cell<bool>,
    theme: RefCell<Option<Theme>>,
    on_change: RefCell<Option<TagsChangeHandler>>,
    weak_self: RefCell<Option<gpui::WeakEntity<TagsInputState>>>,
}

impl TagsCore {
    fn fire(&self, window: &mut Window, app: &mut App) {
        if let Some(handler) = &*self.on_change.borrow() {
            let tags = self.tags.borrow();
            handler(&tags, window, app);
        }
    }

    fn try_add(&self, raw: &str) -> bool {
        let mut text = raw.trim().to_string();
        if text.is_empty() {
            return false;
        }
        let max_length = self.max_length.get();
        if max_length > 0 {
            text = text.chars().take(max_length).collect();
        }
        {
            let tags = self.tags.borrow();
            if tags.len() >= self.max_tags.get().max(1) {
                return false;
            }
            if !self.allow_duplicates.get() && tags.iter().any(|t| t == &text) {
                return false;
            }
        }
        self.tags.borrow_mut().push(text);
        true
    }
}

/// Tags input entity (owns a `TextInputState` entry field).
pub struct TagsInputState {
    core: Rc<TagsCore>,
    input: Entity<TextInputState>,
}

impl std::fmt::Debug for TagsInputState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TagsInputState")
            .field("tags", &self.core.tags.borrow().len())
            .field("disabled", &self.core.disabled.get())
            .finish_non_exhaustive()
    }
}

impl TagsInputState {
    /// New tags input with `initial` tags.
    #[must_use]
    pub fn new(cx: &mut Context<Self>, initial: Vec<String>) -> TagsInputState {
        let core = Rc::new(TagsCore {
            tags: RefCell::new(initial),
            disabled: Cell::new(false),
            read_only: Cell::new(false),
            allow_duplicates: Cell::new(false),
            max_tags: Cell::new(usize::MAX),
            max_length: Cell::new(0),
            delimiters: RefCell::new(vec![',']),
            placeholder: RefCell::new("Add tag".to_string()),
            applied_disabled: Cell::new(false),
            applied_read_only: Cell::new(false),
            theme: RefCell::new(None),
            on_change: RefCell::new(None),
            weak_self: RefCell::new(None),
        });
        let input_slot: Rc<RefCell<Option<Entity<TextInputState>>>> = Rc::new(RefCell::new(None));
        let input = {
            let submit_core = core.clone();
            let slot = input_slot.clone();
            cx.new(|inner_cx| {
                TextInputState::new(inner_cx)
                    .placeholder("Add tag")
                    .on_submit(move |text: &str, window: &mut Window, app: &mut App| {
                        // Split on configured delimiters so pasting
                        // "a,b,c" adds three tags.
                        let delimiters: Vec<char> = submit_core.delimiters.borrow().clone();
                        let mut added = false;
                        for part in text.split(|ch| delimiters.contains(&ch)) {
                            added |= submit_core.try_add(part);
                        }
                        if added {
                            submit_core.fire(window, app);
                            if let Some(entity) = slot.borrow().clone() {
                                entity.update(app, |state, inner_cx| {
                                    let _ = state.set_value("");
                                    inner_cx.notify();
                                });
                            }
                        }
                        if let Some(weak) = submit_core.weak_self.borrow().clone() {
                            let _ = weak.update(app, |_this, cx| cx.notify());
                        }
                    })
            })
        };
        *input_slot.borrow_mut() = Some(input.clone());
        *core.weak_self.borrow_mut() = Some(cx.weak_entity());
        TagsInputState { core, input }
    }

    /// The wrapped entry entity (escape hatch).
    #[must_use]
    pub fn text_input(&self) -> Entity<TextInputState> {
        self.input.clone()
    }

    /// Current tags.
    #[must_use]
    pub fn tags(&self) -> Vec<String> {
        self.core.tags.borrow().clone()
    }

    /// Replace all tags (fires no callback).
    pub fn set_tags(&mut self, tags: Vec<String>, cx: &mut Context<Self>) {
        *self.core.tags.borrow_mut() = tags;
        cx.notify();
    }

    /// Remove the tag at `index` (out-of-range is ignored).
    pub fn remove_tag(&mut self, index: usize, cx: &mut Context<Self>) {
        let mut tags = self.core.tags.borrow_mut();
        if index < tags.len() {
            tags.remove(index);
        }
    }

    /// Remove every tag.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.core.tags.borrow_mut().clear();
        cx.notify();
    }

    // -- configuration builders --

    /// Placeholder for the entry field.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<String>) -> TagsInputState {
        *self.core.placeholder.borrow_mut() = placeholder.into();
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> TagsInputState {
        self.core.disabled.set(disabled);
        self
    }

    /// Read-only state (tags shown, entry/removal blocked).
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> TagsInputState {
        self.core.read_only.set(read_only);
        self
    }

    /// Allow duplicate tags (default false).
    #[must_use]
    pub fn allow_duplicates(mut self, allow: bool) -> TagsInputState {
        self.core.allow_duplicates.set(allow);
        self
    }

    /// Maximum tag count (default unbounded).
    #[must_use]
    pub fn max_tags(mut self, max: usize) -> TagsInputState {
        self.core.max_tags.set(max);
        self
    }

    /// Maximum tag length in characters (0 = unbounded, default).
    #[must_use]
    pub fn max_length(mut self, max: usize) -> TagsInputState {
        self.core.max_length.set(max);
        self
    }

    /// Extra delimiters that split pasted/submitted text into
    /// tags (comma is always a delimiter).
    #[must_use]
    pub fn delimiters(mut self, delimiters: Vec<char>) -> TagsInputState {
        let mut all = vec![','];
        for ch in delimiters {
            if !all.contains(&ch) {
                all.push(ch);
            }
        }
        *self.core.delimiters.borrow_mut() = all;
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> TagsInputState {
        *self.core.theme.borrow_mut() = Some(theme);
        self
    }

    /// Change handler (fires after a successful add or removal
    /// performed through the UI).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(&[String], &mut Window, &mut App) + 'static,
    ) -> TagsInputState {
        *self.core.on_change.borrow_mut() = Some(Rc::new(handler));
        self
    }
}

impl Focusable for TagsInputState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for TagsInputState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let core = self.core.clone();
        let input = self.input.clone();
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
        let tokens = theme.tokens.clone();
        let tags = core.tags.borrow().clone();
        let weak = core
            .weak_self
            .borrow()
            .clone()
            .expect("weak_self set in new()");

        let mut chip_row = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(4.0));
        for (index, tag) in tags.iter().enumerate() {
            let weak_remove = weak.clone();
            let remove_core = core.clone();
            let mut chip = Chip::new(tag.clone()).theme(theme.clone());
            if !disabled && !read_only {
                chip = chip.removable(true).on_remove(move |_event, window, app| {
                    let _ = weak_remove.update(app, |this, cx| {
                        this.remove_tag(index, cx);
                        cx.notify();
                    });
                    remove_core.fire(window, app);
                });
            }
            chip_row = chip_row.child(chip);
        }

        let input_empty = input.read(cx).value().is_empty();
        let weak_backspace = weak.clone();
        let container = div()
            .id(gpui::ElementId::View(cx.entity_id()))
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(4.0))
            .px(tokens.spacing(2.0))
            .py(tokens.spacing(1.0))
            .rounded_token(&tokens, Radius::Md)
            .border_1()
            .border_theme(&theme, SemanticColor::InputBorder)
            .bg(theme.colors.get(SemanticColor::Input))
            .on_key_down(move |event, window, app| {
                // Backspace on an empty entry removes the last tag
                // (standard tags-input behaviour).
                if event.keystroke.key == "backspace" && input_empty {
                    let mut fired = false;
                    let _ = weak_backspace.update(app, |this, cx| {
                        let last = this.core.tags.borrow().len().saturating_sub(1);
                        if !this.core.tags.borrow().is_empty() {
                            this.remove_tag(last, cx);
                            fired = true;
                        }
                        cx.notify();
                    });
                    if fired {
                        if let Some(handler) = &*core.on_change.borrow() {
                            let tags_now = core.tags.borrow().clone();
                            handler(&tags_now, window, app);
                        }
                    }
                }
            })
            .child(chip_row)
            .child(div().flex_1().min_w(px(96.0)).child(input));
        let _ = (TextSize::Sm, Weight::Normal, LineHeight::Snug);
        container.into_any_element()
    }
}
