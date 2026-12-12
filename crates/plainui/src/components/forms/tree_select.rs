//! TreeSelect: hierarchical single/multi selection in a
//! trigger + popup, composed from [`TreeView`], the shared
//! overlay layer and a filter text field.
//!
//! Trigger shows the selected label (or the comma-joined labels
//! in multi mode). The popup contains an optional search field
//! that filters the tree keeping ancestors of matches, and the
//! tree itself. Selection closes the popup in single mode;
//! multi mode stays open until Escape/outside-click.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    App, AppContext, Context, ElementId, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div,
};

use crate::components::data::treeview::{TreeItem, TreeView, TreeViewHandle};
use crate::components::forms::text_input::TextInputState;
use crate::icons::{Icon, IconKind};
use crate::overlay::{DismissConfig, OverlayConfig, OverlayKind};
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};

/// TreeSelect change handler receiving the selected ids.
pub type TreeSelectChangeHandler = Rc<dyn Fn(&[String], &mut Window, &mut App) + 'static>;

fn find_label<'a>(items: &'a [TreeItem], id: &str) -> Option<&'a str> {
    for item in items {
        if item.id == id {
            return Some(&item.label);
        }
        if let Some(label) = find_label(&item.children, id) {
            return Some(label);
        }
    }
    None
}

fn filter_items(items: &[TreeItem], query: &str) -> Vec<TreeItem> {
    if query.is_empty() {
        return items.to_vec();
    }
    let needle = query.to_lowercase();
    let mut out = Vec::new();
    for item in items {
        let children = filter_items(&item.children, query);
        if item.label.to_lowercase().contains(&needle) || !children.is_empty() {
            let mut kept = item.clone();
            kept.children = children;
            kept.expanded = true;
            out.push(kept);
        }
    }
    out
}

/// Tree-select entity.
pub struct TreeSelectState {
    id: ElementId,
    items: Vec<TreeItem>,
    tree_handle: TreeViewHandle,
    search: Entity<TextInputState>,
    open: Cell<bool>,
    multiple: Cell<bool>,
    clearable: Cell<bool>,
    searchable: Cell<bool>,
    disabled: Cell<bool>,
    placeholder: RefCell<String>,
    selected: RefCell<Vec<String>>,
    theme: RefCell<Option<Theme>>,
    on_change: RefCell<Option<TreeSelectChangeHandler>>,
    weak_self: RefCell<Option<gpui::WeakEntity<TreeSelectState>>>,
}

impl std::fmt::Debug for TreeSelectState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TreeSelectState")
            .field("selected", &self.selected.borrow().clone())
            .field("open", &self.open.get())
            .finish_non_exhaustive()
    }
}

impl TreeSelectState {
    /// New tree select over `items` with element `id`.
    #[must_use]
    pub fn new(
        cx: &mut Context<Self>,
        id: impl Into<ElementId>,
        items: Vec<TreeItem>,
    ) -> TreeSelectState {
        let weak_for_search: Rc<RefCell<Option<gpui::WeakEntity<TreeSelectState>>>> =
            Rc::new(RefCell::new(None));
        let search = {
            let weak_slot = weak_for_search.clone();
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
        let state = TreeSelectState {
            id: id.into(),
            items,
            tree_handle: TreeViewHandle::new(),
            search,
            open: Cell::new(false),
            multiple: Cell::new(false),
            clearable: Cell::new(true),
            searchable: Cell::new(true),
            disabled: Cell::new(false),
            placeholder: RefCell::new("Select…".to_string()),
            selected: RefCell::new(Vec::new()),
            theme: RefCell::new(None),
            on_change: RefCell::new(None),
            weak_self: RefCell::new(None),
        };
        *weak_for_search.borrow_mut() = Some(cx.weak_entity());
        *state.weak_self.borrow_mut() = Some(cx.weak_entity());
        state
    }

    /// Selected item ids.
    #[must_use]
    pub fn value(&self) -> Vec<String> {
        self.selected.borrow().clone()
    }

    /// Primary selected id (first in multi mode).
    #[must_use]
    pub fn selected_id(&self) -> Option<String> {
        self.selected.borrow().first().cloned()
    }

    /// Set selection programmatically (no callback).
    pub fn set_value(&mut self, ids: Vec<String>, cx: &mut Context<Self>) {
        *self.selected.borrow_mut() = ids;
        cx.notify();
    }

    /// Clear selection (no callback).
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_value(Vec::new(), cx);
    }

    /// Whether the popup is open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open.get()
    }

    // -- configuration builders --

    /// Multi-selection mode.
    #[must_use]
    pub fn multiple(self, multiple: bool) -> TreeSelectState {
        self.multiple.set(multiple);
        self
    }

    /// Show a clear button when a selection exists (default true).
    #[must_use]
    pub fn clearable(self, clearable: bool) -> TreeSelectState {
        self.clearable.set(clearable);
        self
    }

    /// Show the filter field in the popup (default true).
    #[must_use]
    pub fn searchable(self, searchable: bool) -> TreeSelectState {
        self.searchable.set(searchable);
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> TreeSelectState {
        self.disabled.set(disabled);
        self
    }

    /// Placeholder shown with no selection.
    #[must_use]
    pub fn placeholder(self, placeholder: impl Into<String>) -> TreeSelectState {
        *self.placeholder.borrow_mut() = placeholder.into();
        self
    }

    /// Initial selection ids.
    #[must_use]
    pub fn initial_value(self, ids: Vec<String>) -> TreeSelectState {
        *self.selected.borrow_mut() = ids;
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(self, theme: Theme) -> TreeSelectState {
        *self.theme.borrow_mut() = Some(theme);
        self
    }

    /// Change handler.
    #[must_use]
    pub fn on_change(
        self,
        handler: impl Fn(&[String], &mut Window, &mut App) + 'static,
    ) -> TreeSelectState {
        *self.on_change.borrow_mut() = Some(Rc::new(handler));
        self
    }

    /// Apply a selection; returns the new ids and the change
    /// handler to fire afterwards (outside the entity update,
    /// where Window/App are available without nesting borrows).
    fn apply_select(&self, id: String) -> (Vec<String>, Option<TreeSelectChangeHandler>) {
        if self.multiple.get() {
            let mut selected = self.selected.borrow_mut();
            if let Some(pos) = selected.iter().position(|s| s == &id) {
                selected.remove(pos);
            } else {
                selected.push(id);
            }
        } else {
            *self.selected.borrow_mut() = vec![id];
            self.open.set(false);
        }
        (
            self.selected.borrow().clone(),
            self.on_change.borrow().clone(),
        )
    }
}

impl Render for TreeSelectState {
    #[allow(clippy::too_many_lines)] // trigger + tree panel assembly in one pass
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = resolve_theme(self.theme.borrow().clone());
        let tokens = theme.tokens.clone();
        let disabled = self.disabled.get();
        let open = self.open.get();
        #[allow(clippy::expect_used)] // weak_self is set in new() before render
        let weak = self
            .weak_self
            .borrow()
            .clone()
            .expect("weak_self set in new()");
        let selected = self.selected.borrow().clone();
        let display = if selected.is_empty() {
            self.placeholder.borrow().clone()
        } else {
            selected
                .iter()
                .filter_map(|id| find_label(&self.items, id).map(ToString::to_string))
                .collect::<Vec<_>>()
                .join(", ")
        };

        // Trigger (styled like a text input).
        let trigger_weak = weak.clone();
        let mut trigger_row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .px(tokens.spacing(2.5))
            .py(tokens.spacing(1.5))
            .rounded_token(&tokens, Radius::Md)
            .border_1()
            .border_theme(
                &theme,
                if disabled {
                    SemanticColor::Disabled
                } else if open {
                    SemanticColor::FocusRing
                } else {
                    SemanticColor::InputBorder
                },
            )
            .bg(theme.colors.get(if disabled {
                SemanticColor::Disabled
            } else {
                SemanticColor::Input
            }))
            .flex_1()
            .typography_token(&tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
            .text_theme(
                &theme,
                if disabled {
                    SemanticColor::DisabledForeground
                } else if selected.is_empty() {
                    SemanticColor::MutedForeground
                } else {
                    SemanticColor::InputForeground
                },
            )
            .child(div().flex_1().child(display));
        trigger_row = trigger_row.child(
            div()
                .text_color(theme.colors.get(SemanticColor::MutedForeground))
                .child(Icon::new(IconKind::ChevronDown)),
        );
        let _ = &trigger_weak;
        // The AnchoredLayer owns trigger clicks (TriggerMode::Click)
        // and drives `open` through the controlled handler below.
        let trigger = div().flex().flex_row().child(trigger_row);
        // Clear button sits OUTSIDE the layer trigger so its click
        // cannot bubble into a layer toggle.
        let clear_button = if self.clearable.get() && !selected.is_empty() && !disabled {
            let clear_weak = weak.clone();
            let clear_handler = self.on_change.borrow().clone();
            Some(
                div()
                    .id(gpui::ElementId::NamedChild(
                        std::sync::Arc::new(gpui::ElementId::View(cx.entity_id())),
                        gpui::SharedString::from("clear"),
                    ))
                    .flex()
                    .items_center()
                    .px(tokens.spacing(1.0))
                    .cursor(gpui::CursorStyle::PointingHand)
                    .text_color(theme.colors.get(SemanticColor::MutedForeground))
                    .child(Icon::new(IconKind::X))
                    .on_click(move |_event, window, app| {
                        let _ = clear_weak.update(app, |this, cx| {
                            this.clear(cx);
                        });
                        if let Some(handler) = &clear_handler {
                            handler(&[], window, app);
                        }
                    })
                    .into_any_element(),
            )
        } else {
            None
        };

        // Popup content.
        let query = self.search.read(cx).value().to_string();
        let filtered = filter_items(&self.items, &query);
        let weak_panel = weak.clone();
        let search_entity = self.search.clone();
        let searchable = self.searchable.get();
        let tree_handle = self.tree_handle.clone();
        let panel_id = self.id.clone();
        let panel_theme = theme.clone();
        let builder: crate::components::overlay_layer::OverlayContentBuilder =
            Rc::new(move |ctx| {
                let panel_tokens = &panel_theme.tokens;
                let mut panel = div()
                    .flex()
                    .flex_col()
                    .gap(panel_tokens.spacing(1.0))
                    .w(panel_tokens.spacing(70.0))
                    .max_h(panel_tokens.spacing(80.0))
                    .p(panel_tokens.spacing(2.0))
                    .rounded_token(panel_tokens, crate::tokens::Radius::Md)
                    .shadow_theme(&panel_theme, crate::tokens::ShadowLevel::Lg);
                if searchable {
                    panel = panel.child(div().child(search_entity.clone()));
                }
                let tree_weak = weak_panel.clone();
                let on_close_weak = weak_panel.clone();
                let tree = TreeView::uncontrolled(
                    (panel_id.clone(), "tree"),
                    tree_handle.clone(),
                    filtered.clone(),
                )
                .theme(panel_theme.clone())
                .on_select(move |id: String, window, app| {
                    let applied = tree_weak.update(app, |this, cx| {
                        let result = this.apply_select(id);
                        cx.notify();
                        result
                    });
                    if let Ok((ids, Some(handler))) = applied {
                        handler(&ids, window, app);
                    }
                    let _ = on_close_weak;
                });
                if filtered.is_empty() {
                    panel = panel.child(
                        div()
                            .typography_token(
                                &panel_theme.tokens,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(&panel_theme, SemanticColor::MutedForeground)
                            .child("No matches"),
                    );
                } else {
                    panel = panel.child(
                        div()
                            .h(panel_tokens.spacing(55.0))
                            .flex()
                            .flex_col()
                            .child(tree),
                    );
                }
                let mut element = panel.into_any_element();
                if ctx.opacity < 0.999 {
                    element = div().opacity(ctx.opacity).child(element).into_any_element();
                }
                element
            });

        let weak_open = weak.clone();
        let on_open: crate::components::overlay_layer::OpenChangeHandler =
            Rc::new(move |open_now, _reason, _window, app| {
                let _ = weak_open.update(app, |this, cx| {
                    this.open.set(open_now);
                    cx.notify();
                });
            });
        let layer = crate::components::overlay_layer::AnchoredLayer::new(
            trigger.into_any_element(),
            builder,
            OverlayConfig::new().preferred(crate::overlay::OverlayPlacement::BottomStart),
            DismissConfig::new(),
            OverlayKind::Menu,
            crate::components::overlay_layer::LayerMode::Anchored,
        )
        .controlled(Some(open), Some(on_open))
        .trigger_mode(crate::components::overlay_layer::TriggerMode::Click)
        .id_hint(Some(self.id.clone()))
        .theme(self.theme.borrow().clone())
        .stack_name("tree-select");
        match clear_button {
            Some(button) => div()
                .flex()
                .flex_row()
                .items_center()
                .child(div().flex_1().child(layer))
                .child(button)
                .into_any_element(),
            None => layer.into_any_element(),
        }
    }
}
