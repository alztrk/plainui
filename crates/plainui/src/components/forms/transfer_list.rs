//! TransferList: move items between an available column and a
//! selected column (click rows to mark, move marked or all with
//! the arrow buttons, per-column search filtering).
//!
//! Identity is the item label string, so labels must be unique
//! within the control. Disabled items are shown but cannot be
//! marked or moved.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div,
};

use crate::components::actions::button::{Button, ButtonSize, ButtonVariant};
use crate::components::forms::text_input::TextInputState;
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};

/// Transfer change handler receiving (available, selected).
pub type TransferChangeHandler = Rc<dyn Fn(&[String], &[String], &mut Window, &mut App) + 'static>;

/// Two-column transfer list entity.
pub struct TransferListState {
    available: RefCell<Vec<String>>,
    selected: RefCell<Vec<String>>,
    marked_available: RefCell<HashSet<String>>,
    marked_selected: RefCell<HashSet<String>>,
    disabled_items: RefCell<HashSet<String>>,
    search_available: Entity<TextInputState>,
    search_selected: Entity<TextInputState>,
    disabled: Cell<bool>,
    theme: RefCell<Option<Theme>>,
    on_change: RefCell<Option<TransferChangeHandler>>,
    weak_self: RefCell<Option<gpui::WeakEntity<TransferListState>>>,
    row_focus: Rc<RefCell<HashMap<String, gpui::FocusHandle>>>,
}

impl std::fmt::Debug for TransferListState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TransferListState")
            .field("available", &self.available.borrow().len())
            .field("selected", &self.selected.borrow().len())
            .finish_non_exhaustive()
    }
}

impl TransferListState {
    /// New transfer list: `available` items, `selected` items
    /// start in the right column.
    #[must_use]
    pub fn new(
        cx: &mut Context<Self>,
        available: Vec<String>,
        selected: Vec<String>,
    ) -> TransferListState {
        let weak_slot: Rc<RefCell<Option<gpui::WeakEntity<TransferListState>>>> =
            Rc::new(RefCell::new(None));
        let make_search = |cx: &mut Context<Self>| {
            let weak_slot = weak_slot.clone();
            cx.new(|inner_cx| {
                TextInputState::new(inner_cx)
                    .placeholder("Search")
                    .on_change(move |_text: &str, _window: &mut Window, app: &mut App| {
                        if let Some(weak) = weak_slot.borrow().clone() {
                            let _ = weak.update(app, |_this, cx| cx.notify());
                        }
                    })
            })
        };
        let search_available = make_search(cx);
        let search_selected = make_search(cx);
        let state = TransferListState {
            available: RefCell::new(available),
            selected: RefCell::new(selected),
            marked_available: RefCell::new(HashSet::new()),
            marked_selected: RefCell::new(HashSet::new()),
            disabled_items: RefCell::new(HashSet::new()),
            search_available,
            search_selected,
            disabled: Cell::new(false),
            theme: RefCell::new(None),
            on_change: RefCell::new(None),
            weak_self: RefCell::new(None),
            row_focus: Rc::new(RefCell::new(HashMap::new())),
        };
        *weak_slot.borrow_mut() = Some(cx.weak_entity());
        *state.weak_self.borrow_mut() = Some(cx.weak_entity());
        state
    }

    /// Available (left column) items.
    #[must_use]
    pub fn available(&self) -> Vec<String> {
        self.available.borrow().clone()
    }

    /// Selected (right column) items.
    #[must_use]
    pub fn selected(&self) -> Vec<String> {
        self.selected.borrow().clone()
    }

    /// Replace both columns (no callback).
    pub fn set_lists(
        &mut self,
        available: Vec<String>,
        selected: Vec<String>,
        cx: &mut Context<Self>,
    ) {
        *self.available.borrow_mut() = available;
        *self.selected.borrow_mut() = selected;
        self.marked_available.borrow_mut().clear();
        self.marked_selected.borrow_mut().clear();
        cx.notify();
    }

    // -- configuration builders --

    /// Items that cannot be marked/moved.
    #[must_use]
    pub fn disabled_items(self, items: Vec<String>) -> TransferListState {
        *self.disabled_items.borrow_mut() = items.into_iter().collect();
        self
    }

    /// Disabled state (all moves blocked).
    #[must_use]
    pub fn disabled(self, disabled: bool) -> TransferListState {
        self.disabled.set(disabled);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(self, theme: Theme) -> TransferListState {
        *self.theme.borrow_mut() = Some(theme);
        self
    }

    /// Change handler.
    #[must_use]
    pub fn on_change(
        self,
        handler: impl Fn(&[String], &[String], &mut Window, &mut App) + 'static,
    ) -> TransferListState {
        *self.on_change.borrow_mut() = Some(Rc::new(handler));
        self
    }

    /// Apply a move; returns the change handler to fire
    /// afterwards (outside the entity update), or `None` when
    /// nothing moved.
    fn apply_move(
        &self,
        from_selected: bool,
        all: bool,
    ) -> Option<(Vec<String>, Vec<String>, Option<TransferChangeHandler>)> {
        if self.disabled.get() {
            return None;
        }
        let (source, dest, marked) = if from_selected {
            (&self.selected, &self.available, &self.marked_selected)
        } else {
            (&self.available, &self.selected, &self.marked_available)
        };
        let disabled = self.disabled_items.borrow().clone();
        let moving: Vec<String> = if all {
            source
                .borrow()
                .iter()
                .filter(|item| !disabled.contains(*item))
                .cloned()
                .collect()
        } else {
            let marked = marked.borrow().clone();
            source
                .borrow()
                .iter()
                .filter(|item| marked.contains(*item) && !disabled.contains(*item))
                .cloned()
                .collect()
        };
        if moving.is_empty() {
            return None;
        }
        source.borrow_mut().retain(|item| !moving.contains(item));
        dest.borrow_mut().extend(moving.iter().cloned());
        marked.borrow_mut().clear();
        Some((
            self.available.borrow().clone(),
            self.selected.borrow().clone(),
            self.on_change.borrow().clone(),
        ))
    }
}

impl Render for TransferListState {
    #[allow(clippy::too_many_lines)] // dual-list panels assembly in one pass
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = resolve_theme(self.theme.borrow().clone());
        let tokens = theme.tokens.clone();
        #[allow(clippy::expect_used)] // weak_self is set in new() before render
        let weak = self
            .weak_self
            .borrow()
            .clone()
            .expect("weak_self set in new()");

        let available = self.available.borrow().clone();
        let selected = self.selected.borrow().clone();
        let marked_available = self.marked_available.borrow().clone();
        let marked_selected = self.marked_selected.borrow().clone();

        let build_column = |title: &'static str,
                            items: Vec<String>,
                            marked: HashSet<String>,
                            search: Entity<TextInputState>,
                            from_selected: bool,
                            weak: gpui::WeakEntity<TransferListState>|
         -> gpui::AnyElement {
            let query = search.read(cx).value().to_string();
            let visible: Vec<String> = items
                .iter()
                .filter(|item| {
                    query.is_empty() || item.to_lowercase().contains(&query.to_lowercase())
                })
                .cloned()
                .collect();
            let mut col = div()
                .flex()
                .flex_col()
                .gap(tokens.spacing(2.0))
                .flex_1()
                .min_w(tokens.spacing(40.0));
            col = col.child(
                div()
                    .typography_token(&tokens, TextSize::Sm, Weight::SemiBold, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::MutedForeground)
                    .child(title),
            );
            col = col.child(div().child(search));
            let mut list = div()
                .id(gpui::ElementId::NamedChild(
                    std::sync::Arc::new(gpui::ElementId::View(cx.entity_id())),
                    gpui::SharedString::from(if from_selected {
                        "selected-list"
                    } else {
                        "available-list"
                    }),
                ))
                .flex()
                .flex_col()
                .h(tokens.spacing(50.0))
                .overflow_y_scroll()
                .rounded_token(&tokens, Radius::Md)
                .border_1()
                .border_theme(&theme, SemanticColor::Border)
                .bg(theme.colors.get(SemanticColor::Surface));
            if visible.is_empty() {
                list = list.child(
                    div()
                        .px(tokens.spacing(2.5))
                        .py(tokens.spacing(2.0))
                        .typography_token(&tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                        .text_theme(&theme, SemanticColor::MutedForeground)
                        .child("Nothing here"),
                );
            }
            let disabled_snapshot = self.disabled_items.borrow().clone();
            for item in &visible {
                let is_marked = marked.contains(item);
                let weak_row = weak.clone();
                let item_row = item.clone();
                let row_disabled = self.disabled.get() || disabled_snapshot.contains(item);
                let prefix = if from_selected { "sel" } else { "avail" };
                let row_handle = self
                    .row_focus
                    .borrow_mut()
                    .entry(format!("{prefix}:{item}"))
                    .or_insert_with(|| cx.focus_handle())
                    .clone();
                let visible_key = visible.clone();
                let handles_key = self.row_focus.clone();
                let disabled_key = disabled_snapshot.clone();
                let weak_key = weak_row.clone();
                let item_key = item_row.clone();
                let mut row = div()
                    .id(gpui::ElementId::NamedChild(
                        std::sync::Arc::new(gpui::ElementId::View(cx.entity_id())),
                        gpui::SharedString::from(format!(
                            "{}-{item}",
                            if from_selected { "sel" } else { "avail" }
                        )),
                    ))
                    .track_focus(&row_handle)
                    .tab_stop(!row_disabled)
                    .px(tokens.spacing(2.5))
                    .py(tokens.spacing(1.5))
                    .cursor(gpui::CursorStyle::PointingHand)
                    .typography_token(&tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::Foreground)
                    .child(item.clone())
                    .on_click(move |_event, _window, app| {
                        let _ = weak_row.update(app, |this, cx| {
                            if this.disabled.get()
                                || this.disabled_items.borrow().contains(&item_row)
                            {
                                return;
                            }
                            let marked = if from_selected {
                                &this.marked_selected
                            } else {
                                &this.marked_available
                            };
                            let mut set = marked.borrow_mut();
                            if set.contains(&item_row) {
                                set.remove(&item_row);
                            } else {
                                set.insert(item_row.clone());
                            }
                            cx.notify();
                        });
                    })
                    .on_key_down(
                        move |event, window, app| match event.keystroke.key.as_str() {
                            "enter" | "space" => {
                                let _ = weak_key.update(app, |this, cx| {
                                    if this.disabled.get()
                                        || this.disabled_items.borrow().contains(&item_key)
                                    {
                                        return;
                                    }
                                    let marked = if from_selected {
                                        &this.marked_selected
                                    } else {
                                        &this.marked_available
                                    };
                                    let mut set = marked.borrow_mut();
                                    if set.contains(&item_key) {
                                        set.remove(&item_key);
                                    } else {
                                        set.insert(item_key.clone());
                                    }
                                    cx.notify();
                                });
                            }
                            "down" | "up" => {
                                let down = event.keystroke.key.as_str() == "down";
                                let enabled: Vec<&String> = visible_key
                                    .iter()
                                    .filter(|i| !disabled_key.contains(*i))
                                    .collect();
                                let Some(pos) = enabled.iter().position(|i| **i == item_key) else {
                                    return;
                                };
                                let next_pos = if down {
                                    Some(pos + 1)
                                } else {
                                    pos.checked_sub(1)
                                };
                                if let Some(&next_item) = next_pos.and_then(|p| enabled.get(p)) {
                                    let key = format!(
                                        "{}:{}",
                                        if from_selected { "sel" } else { "avail" },
                                        next_item
                                    );
                                    if let Some(handle) = handles_key.borrow().get(&key).cloned() {
                                        handle.focus(window, app);
                                    }
                                }
                            }
                            _ => {}
                        },
                    );
                if is_marked {
                    row = row.bg(theme.colors.get(SemanticColor::Selection));
                }
                list = list.child(row);
            }
            col.child(list).into_any_element()
        };

        let move_button = |label: &'static str,
                           suffix: &'static str,
                           from_selected: bool,
                           all: bool,
                           weak: gpui::WeakEntity<TransferListState>|
         -> gpui::AnyElement {
            Button::with_id(
                gpui::ElementId::NamedChild(
                    std::sync::Arc::new(gpui::ElementId::View(cx.entity_id())),
                    gpui::SharedString::from(suffix),
                ),
                label,
            )
            .size(ButtonSize::Sm)
            .variant(ButtonVariant::Secondary)
            .theme(theme.clone())
            .disabled(self.disabled.get())
            .on_click(move |_event, window, app| {
                let applied = weak.update(app, |this, cx| {
                    let result = this.apply_move(from_selected, all);
                    cx.notify();
                    result
                });
                if let Ok(Some((available, selected, Some(handler)))) = applied {
                    handler(&available, &selected, window, app);
                }
            })
            .into_any_element()
        };

        div()
            .id(gpui::ElementId::View(cx.entity_id()))
            .flex()
            .flex_row()
            .items_start()
            .gap(tokens.spacing(3.0))
            .child(build_column(
                "Available",
                available,
                marked_available,
                self.search_available.clone(),
                false,
                weak.clone(),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(tokens.spacing(2.0))
                    .pt(tokens.spacing(14.0))
                    .child(move_button(
                        ">",
                        "move-marked-right",
                        false,
                        false,
                        weak.clone(),
                    ))
                    .child(move_button(
                        ">>",
                        "move-all-right",
                        false,
                        true,
                        weak.clone(),
                    ))
                    .child(move_button(
                        "<",
                        "move-marked-left",
                        true,
                        false,
                        weak.clone(),
                    ))
                    .child(move_button("<<", "move-all-left", true, true, weak.clone())),
            )
            .child(build_column(
                "Selected",
                selected,
                marked_selected,
                self.search_selected.clone(),
                true,
                weak.clone(),
            ))
            .into_any_element()
    }
}
