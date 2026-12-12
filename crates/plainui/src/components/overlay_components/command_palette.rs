//! Command palette: search box + filtered command list in a
//! centered overlay panel, built on the shared AnchoredLayer.
//!
//! Semantic audit: the palette root carries
//! Dismiss/Collapse/Expand/Invoke through
//! `wrap_accessible_with_actions` (same open-change path as the
//! layer's Esc dismissal), and each result row is wrapped as a
//! `SemanticRole::Option` node (`selected` = current row) whose
//! Invoke/Select runs the same select-and-close path as a mouse
//! click. The list container itself stays a plain layout div
//! (no `ListBox` node), matching the menu surface in
//! `menus.rs`, whose items are `MenuItem` nodes under a `Menu`
//! root rather than an owned listbox container.

use crate::components::overlay_layer::{
    AnchoredLayer, BackdropSpec, LayerContext, OpenChangeHandler, OverlayContentBuilder,
    TriggerMode,
};
use crate::overlay::{DismissReason, OverlayKind};
use crate::semantic::SemanticColor;
use crate::slots::Slot;
use crate::styling::TokenStyleExt;
use crate::text_engine::TextEditingEngine;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::Radius;
use gpui::{
    App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    ScrollHandle, StatefulInteractiveElement, Styled, Window, div, px,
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

/// Shared uncontrolled open state for
/// [`CommandPalette::uncontrolled`]. Passed to the layer as its
/// controlled value (unless disabled, which forces closed);
/// layer-driven changes are written back through the wrapped
/// open-change handler, which then still forwards to the
/// user's `on_open_change` when set.
#[derive(Clone, Debug, Default)]
pub struct CommandPaletteHandle(pub Rc<Cell<bool>>);

impl CommandPaletteHandle {
    /// New handle with the given initial open state.
    #[must_use]
    pub fn new(open: bool) -> CommandPaletteHandle {
        CommandPaletteHandle(Rc::new(Cell::new(open)))
    }

    /// Current open state.
    #[must_use]
    pub fn get(&self) -> bool {
        self.0.get()
    }

    /// Current open state (alias of [`Self::get`]).
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.0.get()
    }

    /// Set open state.
    pub fn set(&self, open: bool) {
        self.0.set(open);
    }

    /// Set open state (alias of [`Self::set`]).
    pub fn set_open(&self, open: bool) {
        self.0.set(open);
    }

    /// Open.
    pub fn open(&self) {
        self.0.set(true);
    }

    /// Close.
    pub fn close(&self) {
        self.0.set(false);
    }

    /// Toggle; returns the new state.
    #[must_use]
    pub fn toggle(&self) -> bool {
        let next = !self.0.get();
        self.0.set(next);
        next
    }
}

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

/// Reusable command-palette configuration (static data only;
/// callbacks and runtime state stay on the builder). Apply with
/// `.config(..)`: only set fields are applied, later builders
/// override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CommandPaletteConfig {
    /// Search placeholder text.
    pub placeholder: Option<&'static str>,
    /// Disabled state (palette cannot open).
    pub disabled: Option<bool>,
    /// Base + conditional styles (base/disabled styles apply to the
    /// panel surface).
    pub styles: crate::style::StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
    /// Requested writing direction (`None` = `Auto`, no mirroring).
    pub direction: Option<crate::text_engine::ParagraphDirection>,
}

impl CommandPaletteConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> CommandPaletteConfig {
        CommandPaletteConfig {
            placeholder: None,
            disabled: None,
            styles: crate::style::StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
            direction: None,
        }
    }

    /// Requested writing direction.
    #[must_use]
    pub const fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> CommandPaletteConfig {
        self.direction = Some(direction);
        self
    }

    /// Set placeholder.
    #[must_use]
    pub const fn placeholder(mut self, value: &'static str) -> CommandPaletteConfig {
        self.placeholder = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> CommandPaletteConfig {
        self.disabled = Some(value);
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> CommandPaletteConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> CommandPaletteConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> CommandPaletteConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> CommandPaletteConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> CommandPaletteConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> CommandPaletteConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> CommandPaletteConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Centered command palette (search + filtered list) on the shared
/// overlay layer. Controlled `open` + `on_open_change` like Dialog;
/// pass `focus_handle` and focus it when opening so typing and
/// arrow/Enter navigation land in the search box.
pub struct CommandPalette {
    trigger: Slot,
    items: Vec<CommandPaletteItem>,
    open: Option<bool>,
    handle: Option<CommandPaletteHandle>,
    direction: crate::text_engine::ParagraphDirection,
    on_open_change: Option<OpenChangeHandler>,
    on_select: Option<CommandPaletteHandler>,
    focus_handle: Option<FocusHandle>,
    placeholder: String,
    disabled: bool,
    styles: crate::style::StyleProps,
    identity: Option<ElementId>,
    theme: Option<Theme>,
    query: Rc<RefCell<TextEditingEngine>>,
    selected: Rc<Cell<usize>>,
    results: Option<(ScrollHandle, gpui::Pixels)>,
    accessibility: crate::accessibility::AccessibilityInfo,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
}

impl CommandPalette {
    /// New palette (closed until `.open(true)` or controlled state).
    #[must_use]
    pub fn new() -> CommandPalette {
        let mut palette = CommandPalette {
            trigger: Slot::Empty,
            items: Vec::new(),
            open: None,
            handle: None,
            direction: crate::text_engine::ParagraphDirection::Auto,
            on_open_change: None,
            on_select: None,
            focus_handle: None,
            placeholder: "Type a command…".to_string(),
            disabled: false,
            styles: crate::style::StyleProps::default(),
            identity: None,
            theme: None,
            query: Rc::new(RefCell::new(TextEditingEngine::new())),
            selected: Rc::new(Cell::new(0)),
            results: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().command_palette.clone();
        if let Some(placeholder) = defaults.placeholder {
            palette.placeholder = placeholder.into();
        }
        if let Some(v) = defaults.disabled {
            palette.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            palette.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            palette.effect = Some(*effect);
        }
        palette.config((*crate::config::current().command_palette).clone())
    }

    /// Uncontrolled palette backed by a shared handle: the
    /// handle value wins over any `.open(..)` prop (disabled
    /// still forces closed), layer-driven changes are written
    /// back to it, and `on_open_change` (when set) still fires.
    #[must_use]
    pub fn uncontrolled(handle: CommandPaletteHandle) -> CommandPalette {
        CommandPalette {
            handle: Some(handle),
            ..CommandPalette::new()
        }
    }

    /// Requested writing direction (`Auto` = unchanged).
    #[must_use]
    pub const fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> CommandPalette {
        self.direction = direction;
        self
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

    /// Keep the query, active result and scroll offset across view rebuilds.
    /// Call while open with a stable, unique key. Omitting this on close
    /// releases the window-local state for the next search session.
    #[must_use]
    pub fn scrollable_results(
        mut self,
        key: impl Into<ElementId>,
        max_height: gpui::Pixels,
        window: &mut Window,
        cx: &mut App,
    ) -> Self {
        let state = window.use_keyed_state(key, cx, |_, _| {
            (
                self.query.clone(),
                self.selected.clone(),
                ScrollHandle::new(),
            )
        });
        let (query, selected, scroll) = state.read(cx);
        self.query = query.clone();
        self.selected = selected.clone();
        self.results = Some((scroll.clone(), max_height));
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

    /// Apply a reusable [`CommandPaletteConfig`]: only set fields are
    /// applied; later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: CommandPaletteConfig) -> CommandPalette {
        if let Some(v) = config.placeholder {
            self.placeholder = v.into();
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        if let Some(direction) = config.direction {
            self.direction = direction;
        }
        self
    }

    /// Disabled state (trigger inert, palette cannot open).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> CommandPalette {
        self.disabled = disabled;
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> CommandPalette {
        self.accessibility.merge_config(&config);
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

    #[allow(clippy::too_many_lines)] // trigger + palette panel assembly in one pass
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
        let results = self.results;
        let focus_handle = self.focus_handle.clone();
        let panel_styles = self.styles;
        let panel_disabled = self.disabled;
        let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let tokens = &theme.tokens;
            let query_text = query.borrow().content().to_string();
            let filtered: Vec<&CommandPaletteItem> = items
                .iter()
                .filter(|item| palette_matches(&query_text, item))
                .collect();
            let sel = selected.get().min(filtered.len().saturating_sub(1));
            // Width: token cap (520px at the default spacing
            // unit), shrunk to the viewport so small windows
            // never clip the right edge.
            let palette_w = tokens
                .spacing(130.0)
                .min((ctx.viewport.width - tokens.spacing(8.0)).max(px(0.0)));
            // Scrollable results by default (layer runtime
            // handle); the opt-in `scrollable_results` handle
            // wins when provided.
            let default_results_h = (ctx.viewport.height * 0.6).max(tokens.spacing(24.0));
            let effective_results = results
                .clone()
                .or_else(|| Some((ctx.scroll_handle.clone(), default_results_h)));
            let mut col = div()
                .flex()
                .flex_col()
                .w(palette_w)
                .max_w(tokens.spacing(130.0))
                .gap(tokens.spacing(2.0))
                .p(tokens.spacing(3.0))
                .rounded_token(tokens, Radius::Lg)
                .border_1()
                .border_color(theme.colors.get(SemanticColor::Border))
                .bg(theme.colors.get(SemanticColor::SurfaceElevated))
                .text_color(theme.colors.get(SemanticColor::SurfaceElevatedForeground))
                .shadow_theme(theme, crate::tokens::ShadowLevel::Xl);
            // Search row (single-line engine: insert/backspace/arrows).
            let input_query = query.clone();
            let input_selected = selected.clone();
            let input_results = effective_results.clone();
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
                // Modal-open palette is always focused: the
                // input row carries the focus-ring border and
                // the matching surface foreground.
                .border_color(theme.colors.get(SemanticColor::FocusRing))
                .bg(theme.colors.get(SemanticColor::Surface))
                .text_color(theme.colors.get(SemanticColor::SurfaceForeground));
            if let Some(handle) = &focus_handle {
                input_row = input_row.track_focus(handle).tab_stop(true);
            }
            // Query text with a visible caret at the engine
            // cursor (selection start): before-text, a 1.5px
            // caret bar, after-text. Shaping stays with the
            // normal text path; only the split point is engine
            // state.
            let caret_at = query.borrow().selected_range().start.min(query_text.len());
            let caret_at = (0..=caret_at)
                .rev()
                .find(|&i| query_text.is_char_boundary(i))
                .unwrap_or(0);
            let (before, after) = query_text.split_at(caret_at);
            let caret = div()
                .w(px(1.5))
                .h(tokens.spacing(5.0))
                .bg(theme.colors.get(SemanticColor::SurfaceForeground));
            let display = if query_text.is_empty() {
                let muted = theme.colors.get(SemanticColor::MutedForeground);
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing(1.0))
                    .child(caret)
                    .child(div().text_color(muted).child(placeholder.clone()))
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .child(before.to_string())
                    .child(caret)
                    .child(after.to_string())
                    .into_any_element()
            };
            input_row =
                input_row
                    .child(display)
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        let filtered_now: Vec<&CommandPaletteItem> = input_items
                            .iter()
                            .filter(|item| palette_matches(input_query.borrow().content(), item))
                            .collect();
                        let select = |index| {
                            input_selected.set(index);
                            if let Some((scroll, _)) = &input_results {
                                scroll.scroll_to_item(index);
                            }
                        };
                        match event.keystroke.key.as_str() {
                            "escape" => {
                                input_actions.close(window, cx, DismissReason::Escape);
                                cx.stop_propagation();
                            }
                            "down" => {
                                if !filtered_now.is_empty() {
                                    let next = (input_selected.get() + 1) % filtered_now.len();
                                    select(next);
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
                                    select(next);
                                    window.refresh();
                                }
                            }
                            "enter" => {
                                if let Some(item) = filtered_now.get(input_selected.get()) {
                                    let id = item.id.clone();
                                    if let Some(handler) = &input_on_select {
                                        handler(id, window, cx);
                                    }
                                    input_actions.close(window, cx, DismissReason::ActionSelected);
                                }
                            }
                            "backspace" => {
                                let mut engine = input_query.borrow_mut();
                                let caret = engine.selected_range().start;
                                let start = engine.previous_boundary(caret);
                                engine.replace_range(start..caret, "", false);
                                select(0);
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
                                    select(0);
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
                let semantic_id = id.clone();
                let semantic_select = on_select.clone();
                let semantic_actions = actions.clone();
                row = row.on_mouse_down(gpui::MouseButton::Left, move |_event, window, cx| {
                    if let Some(handler) = &on_select {
                        handler(id.clone(), window, cx);
                    }
                    actions.close(window, cx, DismissReason::ActionSelected);
                });
                let mut row_info = crate::accessibility::AccessibilityInfo::for_role(
                    crate::accessibility::SemanticRole::Option,
                );
                row_info.name = Some(gpui::SharedString::from(item.title.clone()));
                row_info.selected = Some(ix == sel);
                let row_semantic: crate::semantic_actions::SemanticActionHandler =
                    Rc::new(move |action, _bounds, window, cx| {
                        use crate::semantic_actions::{ActionError, SemanticAction};
                        match action {
                            SemanticAction::Invoke | SemanticAction::Select => {
                                if let Some(handler) = &semantic_select {
                                    handler(semantic_id.clone(), window, cx);
                                }
                                semantic_actions.close(window, cx, DismissReason::ActionSelected);
                                Ok(())
                            }
                            _ => Err(ActionError::Unsupported),
                        }
                    });
                list = list.child(crate::accessibility::wrap_accessible_with_actions(
                    row.into_any_element(),
                    row_info,
                    None,
                    row_semantic,
                ));
            }
            col = if let Some((handle, height)) = &effective_results {
                col.child(
                    list.id("palette-results")
                        .max_h(*height)
                        .overflow_y_scroll()
                        .track_scroll(handle),
                )
            } else {
                col.child(list)
            };
            let col = panel_styles.effective(panel_disabled).apply(col, theme);
            let opacity = ctx.opacity;
            if opacity < 0.999 {
                div().opacity(opacity).child(col).into_any_element()
            } else {
                col.into_any_element()
            }
        });
        let (controlled_open, open_change) = match (&self.handle, self.disabled) {
            (_, true) => (Some(false), self.on_open_change.clone()),
            (Some(handle), false) => {
                let handle = handle.clone();
                let user = self.on_open_change.clone();
                let current = handle.get();
                let wrapped: crate::components::overlay_layer::OpenChangeHandler =
                    Rc::new(move |next, reason, window, cx| {
                        handle.set(next);
                        if let Some(user) = &user {
                            user(next, reason, window, cx);
                        }
                    });
                (Some(current), Some(wrapped))
            }
            (None, false) => (self.open, self.on_open_change.clone()),
        };
        let effective_known_open = if self.disabled {
            Some(false)
        } else {
            self.handle
                .as_ref()
                .map_or(self.open, |handle| Some(handle.get()))
        };
        let layer = AnchoredLayer::new(
            trigger_el,
            builder,
            crate::overlay::OverlayConfig::new(),
            crate::overlay::DismissConfig::new(),
            OverlayKind::Menu,
            crate::components::overlay_layer::LayerMode::Center,
        )
        .controlled(controlled_open, open_change)
        .direction(self.direction)
        .trigger_mode(if self.disabled {
            TriggerMode::Programmatic
        } else {
            TriggerMode::Click
        })
        .trigger_focus(self.focus_handle.clone())
        .focus_handles(
            self.focus_handle
                .clone()
                .map_or_else(Vec::new, |handle| vec![handle]),
        )
        .id_hint(self.identity.clone())
        .theme(self.theme.clone())
        .stack_name("command-palette")
        // Modal like Dialog: theme scrim (fades with the
        // panel), focus trap, and deferred priority above
        // dialogs so a palette opened over a dialog paints
        // (and reads) on top.
        .backdrop(Some(BackdropSpec {
            blur_radius: None,
            tint: theme.colors.get(SemanticColor::Overlay),
        }))
        .modal(true)
        .trap(crate::focus::FocusTrapConfig::new())
        .priority_override(8)
        .shadow_margin_px(64.0)
        .exit_duration(std::time::Duration::from_millis(120));
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let identity = self.identity.clone();
        let mut info = self.accessibility.clone();
        info.disabled = self.disabled;
        info.expanded = effective_known_open.or(info.expanded);
        // Root semantic contract: Dismiss/Collapse close and
        // Expand/Invoke open through the same handle +
        // `on_open_change` path the layer's Esc dismissal uses.
        // Disabled rejects every action; without a handle and
        // without a handler this is `Unsupported`, matching the
        // other overlay roots.
        let palette_handle = self.handle.clone();
        let palette_open_change = self.on_open_change.clone();
        let palette_disabled = self.disabled;
        let palette_open = self.open.unwrap_or(false);
        let palette_handler: crate::semantic_actions::SemanticActionHandler =
            Rc::new(move |action, _bounds, window, cx| {
                use crate::semantic_actions::{ActionError, SemanticAction};
                if palette_disabled {
                    return Err(ActionError::Disabled);
                }
                let known_open = palette_handle
                    .as_ref()
                    .map_or(palette_open, CommandPaletteHandle::get);
                let mut behavior =
                    crate::interaction::OverlayTriggerBehavior::controlled(known_open);
                let next = match action {
                    SemanticAction::Expand => behavior.open(),
                    SemanticAction::Collapse | SemanticAction::Dismiss => behavior.close(),
                    SemanticAction::Invoke => behavior.toggle(),
                    _ => return Err(ActionError::Unsupported),
                }
                .ok_or(ActionError::Disabled)?;
                if let Some(handle) = &palette_handle {
                    handle.set(next);
                }
                if let Some(handler) = &palette_open_change {
                    handler(next, DismissReason::Programmatic, window, cx);
                } else if palette_handle.is_none() {
                    return Err(ActionError::Unsupported);
                }
                Ok(())
            });
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                layer.into_any_element(),
                identity.as_ref(),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            info,
            self.focus_handle.clone(),
            palette_handler,
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for CommandPaletteConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for CommandPaletteConfig {
    fn merged(self, other: CommandPaletteConfig) -> CommandPaletteConfig {
        CommandPaletteConfig {
            placeholder: other.placeholder.or(self.placeholder),
            disabled: other.disabled.or(self.disabled),
            styles: self.styles.merge(other.styles),
            custom_variant: other.custom_variant.or(self.custom_variant),
            accessibility: self.accessibility.merged(other.accessibility),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
            direction: other.direction.or(self.direction),
        }
    }
}
