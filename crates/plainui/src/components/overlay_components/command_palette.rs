//! Command palette: search box + filtered command list in a
//! centered overlay panel, built on the shared AnchoredLayer.

use crate::components::overlay_layer::{
    AnchoredLayer, LayerContext, OpenChangeHandler, OverlayContentBuilder, TriggerMode,
};
use crate::overlay::{DismissReason, OverlayKind};
use crate::semantic::SemanticColor;
use crate::slots::Slot;
use crate::styling::TokenStyleExt;
use crate::text_engine::TextEditingEngine;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::Radius;
use gpui::{
    App, Div, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// One palette entry.
#[derive(Clone, Debug, PartialEq)]
pub struct CommandPaletteItem {
    /// Stable selection id reported to `on_select`.
    pub id: String,
    /// Display title.
    pub title: String,
    /// Optional right-aligned hint (shortcut text).
    pub hint: Option<String>,
    /// Extra search keywords (matched in addition to id/title).
    pub keywords: String,
}

impl CommandPaletteItem {
    /// New item.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> CommandPaletteItem {
        CommandPaletteItem {
            id: id.into(),
            title: title.into(),
            hint: None,
            keywords: String::new(),
        }
    }

    /// Right-aligned hint (e.g. a shortcut).
    #[must_use]
    pub fn hint(mut self, hint: impl Into<String>) -> CommandPaletteItem {
        self.hint = Some(hint.into());
        self
    }

    /// Extra search keywords.
    #[must_use]
    pub fn keywords(mut self, keywords: impl Into<String>) -> CommandPaletteItem {
        self.keywords = keywords.into();
        self
    }
}

/// Selection handler receiving the chosen item id.
pub type CommandPaletteHandler = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;

/// Fuzzy filter: case-insensitive substring, then subsequence,
/// over title/id/keywords (same spirit as the command registry's
/// `query`, kept local so the palette works over plain item lists).
fn palette_matches(query: &str, item: &CommandPaletteItem) -> bool {
    if query.is_empty() {
        return true;
    }
    let needle = query.to_lowercase();
    let haystacks = [
        item.title.to_lowercase(),
        item.id.to_lowercase(),
        item.keywords.to_lowercase(),
    ];
    if haystacks.iter().any(|h| h.contains(&needle)) {
        return true;
    }
    // Subsequence fallback (chars of needle in order).
    haystacks.iter().any(|h| {
        let mut chars = h.chars();
        needle.chars().all(|want| chars.by_ref().any(|c| c == want))
    })
}

/// Centered command palette (search + filtered list) on the shared
/// overlay layer. Controlled `open` + `on_open_change` like Dialog;
/// pass `focus_handle` and focus it when opening so typing and
/// arrow/Enter navigation land in the search box.
pub struct CommandPalette {
    trigger: Slot,
    items: Vec<CommandPaletteItem>,
    open: Option<bool>,
    on_open_change: Option<OpenChangeHandler>,
    on_select: Option<CommandPaletteHandler>,
    focus_handle: Option<FocusHandle>,
    placeholder: String,
    identity: Option<ElementId>,
    theme: Option<Theme>,
    query: Rc<RefCell<TextEditingEngine>>,
    selected: Rc<Cell<usize>>,
}

impl CommandPalette {
    /// New palette (closed until `.open(true)` or controlled state).
    #[must_use]
    pub fn new() -> CommandPalette {
        CommandPalette {
            trigger: Slot::Empty,
            items: Vec::new(),
            open: None,
            on_open_change: None,
            on_select: None,
            focus_handle: None,
            placeholder: "Type a command…".to_string(),
            identity: None,
            theme: None,
            query: Rc::new(RefCell::new(TextEditingEngine::new())),
            selected: Rc::new(Cell::new(0)),
        }
    }

    /// Trigger element shown in place (empty = programmatic only).
    #[must_use]
    pub fn trigger(mut self, trigger: impl IntoElement) -> CommandPalette {
        self.trigger = Slot::element(trigger);
        self
    }

    /// Add one item.
    #[must_use]
    pub fn item(mut self, item: CommandPaletteItem) -> CommandPalette {
        self.items.push(item);
        self
    }

    /// Replace all items.
    #[must_use]
    pub fn items(mut self, items: Vec<CommandPaletteItem>) -> CommandPalette {
        self.items = items;
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> CommandPalette {
        self.open = Some(open);
        self
    }

    /// Open-change notification (typed dismissal reason).
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> CommandPalette {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Selection handler receiving the chosen item id.
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> CommandPalette {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Focus handle for the search box (focus it when opening).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> CommandPalette {
        self.focus_handle = Some(handle);
        self
    }

    /// Search placeholder text.
    #[must_use]
    pub fn placeholder(mut self, text: impl Into<String>) -> CommandPalette {
        self.placeholder = text.into();
        self
    }

    /// Explicit identity (stack/a11y key in dynamic trees).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> CommandPalette {
        self.identity = Some(id.into());
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> CommandPalette {
        self.theme = Some(theme);
        self
    }
}

impl Default for CommandPalette {
    fn default() -> CommandPalette {
        CommandPalette::new()
    }
}

impl IntoElement for CommandPalette {
    type Element = gpui::AnyElement;

    fn into_element(mut self) -> gpui::AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let trigger_el = if self.trigger.is_empty() {
            div().into_any_element()
        } else {
            self.trigger.resolve(&theme)
        };
        let items: Rc<Vec<CommandPaletteItem>> = Rc::new(std::mem::take(&mut self.items));
        let on_select = self.on_select.clone();
        let placeholder = self.placeholder.clone();
        let query = self.query.clone();
        let selected = self.selected.clone();
        let focus_handle = self.focus_handle.clone();
        let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let tokens = &theme.tokens;
            let query_text = query.borrow().content().to_string();
            let filtered: Vec<&CommandPaletteItem> = items
                .iter()
                .filter(|item| palette_matches(&query_text, item))
                .collect();
            let sel = selected.get().min(filtered.len().saturating_sub(1));
            let mut col = div()
                .flex()
                .flex_col()
                .w(px(520.0))
                .gap(tokens.spacing(2.0))
                .p(tokens.spacing(3.0))
                .rounded_token(tokens, Radius::Lg)
                .border_1()
                .border_color(theme.colors.get(SemanticColor::Border))
                .bg(theme.colors.get(SemanticColor::SurfaceElevated))
                .text_color(theme.colors.get(SemanticColor::SurfaceElevatedForeground))
                .shadow_theme(theme, crate::tokens::ShadowLevel::Lg);
            // Search row (single-line engine: insert/backspace/arrows).
            let input_query = query.clone();
            let input_selected = selected.clone();
            let input_items = items.clone();
            let input_on_select = on_select.clone();
            let input_actions = ctx.actions.clone();
            let mut input_row = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(tokens.spacing(2.0))
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(2.0))
                .rounded_token(tokens, Radius::Md)
                .border_1()
                .border_color(theme.colors.get(SemanticColor::Border))
                .bg(theme.colors.get(SemanticColor::Surface));
            if let Some(handle) = &focus_handle {
                input_row = input_row.track_focus(handle).tab_stop(true);
            }
            let display = if query_text.is_empty() {
                let muted = theme.colors.get(SemanticColor::MutedForeground);
                div()
                    .text_color(muted)
                    .child(placeholder.clone())
                    .into_any_element()
            } else {
                div().child(query_text.clone()).into_any_element()
            };
            input_row =
                input_row
                    .child(display)
                    .on_key_down(move |event: &KeyDownEvent, window, _cx| {
                        let filtered_now: Vec<&CommandPaletteItem> = input_items
                            .iter()
                            .filter(|item| {
                                palette_matches(&input_query.borrow().content().to_string(), item)
                            })
                            .collect();
                        match event.keystroke.key.as_str() {
                            "escape" => {
                                input_actions.close(window, _cx, DismissReason::Escape);
                                _cx.stop_propagation();
                            }
                            "down" => {
                                if !filtered_now.is_empty() {
                                    let next = (input_selected.get() + 1) % filtered_now.len();
                                    input_selected.set(next);
                                    window.refresh();
                                }
                            }
                            "up" => {
                                if !filtered_now.is_empty() {
                                    let cur = input_selected.get();
                                    let next = if cur == 0 {
                                        filtered_now.len() - 1
                                    } else {
                                        cur - 1
                                    };
                                    input_selected.set(next);
                                    window.refresh();
                                }
                            }
                            "enter" => {
                                if let Some(item) = filtered_now.get(input_selected.get()) {
                                    let id = item.id.clone();
                                    if let Some(handler) = &input_on_select {
                                        handler(id, window, _cx);
                                    }
                                    input_actions.close(window, _cx, DismissReason::ActionSelected);
                                }
                            }
                            "backspace" => {
                                let mut engine = input_query.borrow_mut();
                                let caret = engine.selected_range().start;
                                let start = engine.previous_boundary(caret);
                                engine.replace_range(start..caret, "", false);
                                input_selected.set(0);
                                drop(engine);
                                window.refresh();
                            }
                            "home" => {
                                input_query.borrow_mut().move_to(0);
                                window.refresh();
                            }
                            "end" => {
                                let len = input_query.borrow().content().len();
                                input_query.borrow_mut().move_to(len);
                                window.refresh();
                            }
                            _ => {
                                if !event.keystroke.modifiers.control
                                    && !event.keystroke.modifiers.platform
                                    && let Some(ch) = &event.keystroke.key_char
                                {
                                    let mut engine = input_query.borrow_mut();
                                    let range = engine.selected_range();
                                    engine.replace_range(range, ch, false);
                                    input_selected.set(0);
                                    drop(engine);
                                    window.refresh();
                                }
                            }
                        }
                    });
            col = col.child(input_row);
            // Filtered list.
            let mut list = div().flex().flex_col().gap(tokens.spacing(0.5));
            if filtered.is_empty() {
                list = list.child(
                    div()
                        .px(tokens.spacing(2.0))
                        .py(tokens.spacing(2.0))
                        .text_color(theme.colors.get(SemanticColor::MutedForeground))
                        .child("No matching commands".to_string()),
                );
            }
            for (ix, item) in filtered.iter().enumerate() {
                let actions = ctx.actions.clone();
                let on_select = on_select.clone();
                let id = item.id.clone();
                let mut row = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px(tokens.spacing(2.0))
                    .py(tokens.spacing(1.5))
                    .rounded_token(tokens, Radius::Md)
                    .child(item.title.clone());
                if let Some(hint) = &item.hint {
                    row = row.child(
                        div()
                            .text_color(theme.colors.get(SemanticColor::MutedForeground))
                            .child(hint.clone()),
                    );
                }
                if ix == sel {
                    row = row.bg(theme.colors.get(SemanticColor::Muted));
                }
                row = row.on_mouse_down(gpui::MouseButton::Left, move |_event, window, cx| {
                    if let Some(handler) = &on_select {
                        handler(id.clone(), window, cx);
                    }
                    actions.close(window, cx, DismissReason::ActionSelected);
                });
                list = list.child(row);
            }
            col = col.child(list);
            let opacity = ctx.opacity;
            if opacity < 0.999 {
                div().opacity(opacity).child(col).into_any_element()
            } else {
                col.into_any_element()
            }
        });
        let layer = AnchoredLayer::new(
            trigger_el,
            builder,
            crate::overlay::OverlayConfig::new(),
            crate::overlay::DismissConfig::new(),
            OverlayKind::Menu,
            crate::components::overlay_layer::LayerMode::Center,
        )
        .controlled(self.open, self.on_open_change.clone())
        .trigger_mode(TriggerMode::Click)
        .trigger_focus(self.focus_handle.clone())
        .id_hint(self.identity.clone())
        .theme(self.theme.clone())
        .stack_name("command-palette")
        .exit_duration(std::time::Duration::from_millis(120));
        let info = crate::accessibility::AccessibilityInfo::for_role(
            crate::accessibility::SemanticRole::Group,
        );
        crate::accessibility::wrap_accessible(layer.into_any_element(), info, self.focus_handle)
    }
}
