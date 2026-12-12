//! Kanban: horizontally scrolling columns of cards with
//! drag-and-drop between columns, built on the shared drag
//! engine (`DragSession<String>` carrying card ids,
//! `DragSource` per card, `DropTarget` per insertion point).
//!
//! Controlled: the application owns the columns. A drop does
//! not mutate anything internally — it reports
//! `on_move(card_id, from_column, to_column, index)` where
//! `index` is the insertion index in the destination column
//! (before the card is removed from its source; when the
//! source is the same column, the index is already adjusted
//! for the removal). The owner applies the move and rebuilds.
//!
//! Drop targets are deliberately non-nested: each card is a
//! target meaning "insert before this card", and the column
//! tail (empty space below the last card) is a target meaning
//! "append". Hover highlighting paints from the shared
//! `DragSession::hover` signal, so pass one session via
//! `.session(..)` and notify/rebuild it from your view to see
//! highlights; without a session the component creates a
//! throwaway one per render and drops still report correctly
//! (only the highlight is inert).
//!
//! Keyboard (container-level): GPUI 0.2.2 has no per-card focus
//! handles enumerable by the component (cards are drag sources,
//! not focusable entities), so keyboard focus is modelled at
//! board level like TreeView/ListView: Tab to the board via
//! `.focus_handle(..)`, Up/Down move the *focused card* within
//! its column, Left/Right move focus to the adjacent non-empty
//! column, Home/End jump within the column, and Ctrl/Cmd+Left/
//! Right moves the focused card to the previous/next column
//! emitting the same `on_move` as a drop (insertion index
//! clamps to the destination length, so it appends at/past the
//! tail). Focus changes are reported via `on_focus_card`; the
//! focused card is controlled with `.focused_card(..)` (unset
//! defaults to the first card for highlight purposes). There
//! is no keyboard *drag* in GPUI 0.2.2 (documented engine
//! limitation, not faked) — Ctrl+arrows is a discrete move.
//!
//! Accessibility: Group containers per column, ListItem per
//! card (title-named, `selected` marks the keyboard-focused
//! card when a focus handle is attached). Drag sessions are
//! pointer-driven.

use crate::accessibility::{AccessibilityInfo, SemanticRole, wrap_accessible};
use crate::dragdrop::{DragSession, DragSource, DropTarget};
use crate::interaction::SelectionBehavior;
use crate::semantic::SemanticColor;
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;
use std::sync::Arc;

/// Move handler: `(card_id, from_column, to_column, index)`.
pub type KanbanMoveHandler =
    Rc<dyn Fn(String, String, String, usize, &mut Window, &mut App) + 'static>;

/// Focus-change handler receiving the newly focused card id.
pub type KanbanFocusCardHandler = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;

/// Custom renderer for a card's surface: `(card, theme)`.
/// Replaces only the default card surface (background,
/// padding, title/description layout, focused-card ring);
/// the component still emits the DragSource (drag starts from
/// the returned element, as with the default surface), the
/// "insert before me" DropTarget, and the single ListItem
/// accessible node per card. The theme is passed instead of
/// the `Window`/`App` pair ListView/DataGrid pass: Kanban
/// renders eagerly in `into_element` (outside any
/// `uniform_list` closure), mirroring `Table::cell_renderer`.
pub type KanbanCardRenderer = Rc<dyn Fn(&KanbanCard, &Theme) -> AnyElement + 'static>;

/// Custom renderer for a column header's content:
/// `(column, theme)`. Replaces only the title/count row
/// inside the header; the component still emits the single
/// Group accessible node naming the column. The card count is
/// `column.cards.len()`.
pub type KanbanColumnHeaderRenderer = Rc<dyn Fn(&KanbanColumn, &Theme) -> AnyElement + 'static>;

/// One kanban card (drag payload is its `id`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanCard {
    /// Stable card id (the drag payload).
    pub id: String,
    /// Card title.
    pub title: String,
    /// Optional body text.
    pub description: String,
}

impl KanbanCard {
    /// New card.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> KanbanCard {
        KanbanCard {
            id: id.into(),
            title: title.into(),
            description: String::new(),
        }
    }

    /// Body text.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> KanbanCard {
        self.description = description.into();
        self
    }
}

/// One kanban column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KanbanColumn {
    /// Stable column id (reported in `on_move`).
    pub id: String,
    /// Column title.
    pub title: String,
    /// Cards in display order.
    pub cards: Vec<KanbanCard>,
}

impl KanbanColumn {
    /// New empty column.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> KanbanColumn {
        KanbanColumn {
            id: id.into(),
            title: title.into(),
            cards: Vec::new(),
        }
    }

    /// Cards in display order.
    #[must_use]
    pub fn cards(mut self, cards: Vec<KanbanCard>) -> KanbanColumn {
        self.cards = cards;
        self
    }
}

/// Reusable kanban configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KanbanConfig {
    /// Column width in logical px.
    pub column_width: Option<f32>,
    /// Base + conditional styles.
    pub styles: StyleProps,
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
}

impl KanbanConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> KanbanConfig {
        KanbanConfig {
            column_width: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set column_width.
    #[must_use]
    pub const fn column_width(mut self, value: f32) -> KanbanConfig {
        self.column_width = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> KanbanConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> KanbanConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> KanbanConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> KanbanConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> KanbanConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> KanbanConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> KanbanConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Horizontally scrolling kanban board (controlled columns).
pub struct Kanban {
    id: ElementId,
    columns: Vec<KanbanColumn>,
    on_move: Option<KanbanMoveHandler>,
    focused_card: Option<String>,
    on_focus_card: Option<KanbanFocusCardHandler>,
    focus_handle: Option<FocusHandle>,
    session: Option<DragSession<String>>,
    card_renderer: Option<KanbanCardRenderer>,
    column_header_renderer: Option<KanbanColumnHeaderRenderer>,
    header_slot: Option<AnyElement>,
    column_width: f32,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for Kanban {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Kanban")
            .field("columns", &self.columns.len())
            .field(
                "cards",
                &self.columns.iter().map(|c| c.cards.len()).sum::<usize>(),
            )
            .finish_non_exhaustive()
    }
}

impl Kanban {
    /// New board over controlled `columns`. The active
    /// global/scoped config is applied over the built-in defaults,
    /// so explicit `.config(..)`/builders still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, columns: Vec<KanbanColumn>) -> Kanban {
        let mut kanban = Kanban {
            id: id.into(),
            columns,
            on_move: None,
            focused_card: None,
            on_focus_card: None,
            focus_handle: None,
            session: None,
            card_renderer: None,
            column_header_renderer: None,
            header_slot: None,
            column_width: 280.0,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        };
        let defaults = crate::config::current().kanban.clone();
        if let Some(v) = defaults.column_width {
            kanban.column_width = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(motion) = defaults.motion {
            kanban.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            kanban.effect = Some(*effect);
        }
        kanban.config((*crate::config::current().kanban).clone())
    }

    /// Move handler `(card_id, from_column, to_column, index)`.
    /// The application owns the columns and applies the move.
    #[must_use]
    pub fn on_move(
        mut self,
        handler: impl Fn(String, String, String, usize, &mut Window, &mut App) + 'static,
    ) -> Kanban {
        self.on_move = Some(Rc::new(handler));
        self
    }

    /// Controlled keyboard-focused card id. When unset, the
    /// first card is used as the keyboard starting point.
    #[must_use]
    pub fn focused_card(mut self, card_id: Option<String>) -> Kanban {
        self.focused_card = card_id;
        self
    }

    /// Focus-change handler: arrow navigation fires the newly
    /// focused card id; the owner stores it and rebuilds with
    /// [`Kanban::focused_card`].
    #[must_use]
    pub fn on_focus_card(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> Kanban {
        self.on_focus_card = Some(Rc::new(handler));
        self
    }

    /// Focus handle for keyboard navigation (tab stop on the
    /// board; enables the arrow/Ctrl+arrow contract in the
    /// module docs).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Kanban {
        self.focus_handle = Some(handle);
        self
    }

    /// Shared drag session (enables hover highlighting when the
    /// owner binds/notifies it; see module docs).
    #[must_use]
    pub fn session(mut self, session: DragSession<String>) -> Kanban {
        self.session = Some(session);
        self
    }

    /// Column width in logical px (default 280).
    #[must_use]
    pub fn column_width(mut self, width: f32) -> Kanban {
        self.column_width = crate::motion::sanitize(width).max(1.0);
        self
    }

    /// Apply a reusable [`KanbanConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: KanbanConfig) -> Kanban {
        if let Some(v) = config.column_width {
            self.column_width = crate::motion::sanitize(v).max(1.0);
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
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Kanban {
        self.theme = Some(theme);
        self
    }

    /// Motion with explicit trigger (whole-board config-level motion).
    #[must_use]
    pub fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> Kanban {
        self.motion = Some((config, trigger));
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> Kanban {
        self.motion = Some((config, crate::motion::AnimationTrigger::Mount));
        self
    }

    /// Surface effect for the whole board.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> Kanban {
        self.effect = Some(effect);
        self
    }

    /// Reusable style overrides for the board container.
    #[must_use]
    pub fn style(mut self, style: crate::style::Style) -> Kanban {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name for the board container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Kanban {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Custom renderer for each card's surface
    /// `(card, theme)`; defaults to the built-in
    /// title/description card. Drag
    /// semantics are retained: the returned element becomes
    /// the DragSource child (drag starts from it, as today),
    /// still wrapped in its DropTarget and the single ListItem
    /// accessible node — the renderer must not add its own
    /// accessible wrapper. The default surface's focused-card
    /// ring is part of the replaced surface (not applied to
    /// custom cards).
    #[must_use]
    pub fn card_renderer(
        mut self,
        renderer: impl Fn(&KanbanCard, &Theme) -> AnyElement + 'static,
    ) -> Kanban {
        self.card_renderer = Some(Rc::new(renderer));
        self
    }

    /// Custom renderer for each column header's content
    /// `(column, theme)`; defaults to the title + card-count
    /// row. The
    /// single Group accessible node naming the column is
    /// still emitted by the component.
    #[must_use]
    pub fn column_header_renderer(
        mut self,
        renderer: impl Fn(&KanbanColumn, &Theme) -> AnyElement + 'static,
    ) -> Kanban {
        self.column_header_renderer = Some(Rc::new(renderer));
        self
    }

    /// Board header slot rendered above the scrolling column
    /// row (the outer container is a vertical column whose
    /// only other child is the board). The slot element owns
    /// its own content and accessibility.
    #[must_use]
    pub fn header_slot(mut self, element: impl IntoElement) -> Kanban {
        self.header_slot = Some(element.into_any_element());
        self
    }
}

/// Locate `(column_id, index)` of `card_id` in the current data.
fn locate(columns: &[KanbanColumn], card_id: &str) -> Option<(String, usize)> {
    for column in columns {
        if let Some(ix) = column.cards.iter().position(|card| card.id == card_id) {
            return Some((column.id.clone(), ix));
        }
    }
    None
}

/// Insertion index adjusted for same-column removal: dropping
/// before position `insert_ix` in the source column reports
/// `insert_ix - 1` when the card currently sits before it.
fn adjusted_index(from_col: &str, from_ix: usize, to_col: &str, insert_ix: usize) -> usize {
    if from_col == to_col && from_ix < insert_ix {
        insert_ix - 1
    } else {
        insert_ix
    }
}

/// Keyboard handling at board level: locate the focused card
/// (controlled `focused_card`, else the first card), then
/// Up/Down within its column via the shared
/// [`SelectionBehavior`], Left/Right to the adjacent non-empty
/// column, Home/End within the column, and Ctrl/Cmd+Left/Right
/// emits `on_move` to the previous/next column (index clamped
/// to the destination length; empty destination accepts at 0).
fn kanban_key_down(
    columns: &[KanbanColumn],
    focused_card: Option<&String>,
    on_focus_card: Option<&KanbanFocusCardHandler>,
    on_move: Option<&KanbanMoveHandler>,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    let fire_focus = |id: &str, window: &mut Window, cx: &mut App| {
        if let Some(handler) = on_focus_card {
            handler(id.to_string(), window, cx);
        }
    };
    // (column_ix, card_ix) of the focused card, defaulting to first.
    let mut located: Option<(usize, usize)> = None;
    if let Some(wanted) = focused_card {
        for (ci, column) in columns.iter().enumerate() {
            if let Some(ki) = column.cards.iter().position(|card| &card.id == wanted) {
                located = Some((ci, ki));
                break;
            }
        }
    }
    let (col_ix, card_ix) = located.unwrap_or_else(|| {
        columns
            .iter()
            .position(|column| !column.cards.is_empty())
            .map_or((0, 0), |ci| (ci, 0))
    });
    let Some(column) = columns.get(col_ix) else {
        return;
    };
    let Some(card) = column.cards.get(card_ix) else {
        return;
    };
    let focused_card_id = card.id.clone();
    let ctrl = event.keystroke.modifiers.control || event.keystroke.modifiers.secondary(cx);
    match event.keystroke.key.as_str() {
        "down" | "up" => {
            let mut behavior = SelectionBehavior::new(column.cards.len()).wrap(false);
            behavior.sync_selected(Some(card_ix));
            let next = if event.keystroke.key.as_str() == "down" {
                behavior.move_next()
            } else {
                behavior.move_previous()
            };
            if let Some(next_ix) = next
                && let Some(next_card) = column.cards.get(next_ix)
            {
                fire_focus(&next_card.id, window, cx);
            }
        }
        "home" => {
            if let Some(first) = column.cards.first() {
                fire_focus(&first.id, window, cx);
            }
        }
        "end" => {
            if let Some(last) = column.cards.last() {
                fire_focus(&last.id, window, cx);
            }
        }
        "left" | "right" => {
            let delta: i32 = if event.keystroke.key.as_str() == "left" {
                -1
            } else {
                1
            };
            if ctrl {
                // Move the card: same on_move contract as a drop.
                // Focus follows via the owner's rebuild (it
                // re-applies focused_card after applying the move).
                let target = i32::try_from(col_ix).unwrap_or(i32::MAX) + delta;
                if let Ok(target_ix) = usize::try_from(target)
                    && target_ix < columns.len()
                {
                    let dest = &columns[target_ix];
                    let index = card_ix.min(dest.cards.len());
                    if let Some(handler) = on_move {
                        handler(
                            focused_card_id.clone(),
                            column.id.clone(),
                            dest.id.clone(),
                            index,
                            window,
                            cx,
                        );
                    }
                }
            } else {
                // Move focus to the adjacent non-empty column at
                // the clamped index.
                let mut target = i32::try_from(col_ix).unwrap_or(i32::MAX) + delta;
                while let Ok(target_ix) = usize::try_from(target) {
                    if target_ix >= columns.len() {
                        break;
                    }
                    let dest = &columns[target_ix];
                    if dest.cards.is_empty() {
                        target += delta;
                        continue;
                    }
                    let index = card_ix.min(dest.cards.len() - 1);
                    if let Some(next_card) = dest.cards.get(index) {
                        fire_focus(&next_card.id, window, cx);
                    }
                    break;
                }
            }
        }
        _ => {}
    }
}

impl IntoElement for Kanban {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // column/card assembly + drag/keyboard wiring in one pass
    fn into_element(mut self) -> AnyElement {
        let header_slot = self.header_slot.take();
        let card_renderer = self.card_renderer.clone();
        let column_header_renderer = self.column_header_renderer.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let session = self.session.clone().unwrap_or_default();
        let on_move = self.on_move.clone();
        let columns = self.columns.clone();
        let column_width = px(self.column_width.max(1.0));
        // Keyboard-focused card: controlled value, else first card.
        let effective_focus: Option<String> = self.focused_card.clone().or_else(|| {
            columns
                .iter()
                .flat_map(|column| column.cards.iter())
                .next()
                .map(|card| card.id.clone())
        });
        let has_focus_handle = self.focus_handle.is_some();

        // Drop closures are written inline at each target below
        // (each captures board data + its insertion point).

        let mut board = div()
            .id((comp_id.clone(), "board"))
            .flex()
            .flex_row()
            .gap(tokens.spacing(3.0))
            .p(tokens.spacing(3.0))
            .overflow_x_scroll();

        for (column_ix, column) in columns.iter().enumerate() {
            let mut column_el = div()
                .id(ElementId::NamedChild(
                    Arc::new(ElementId::NamedChild(
                        Arc::new(comp_id.clone()),
                        "column".into(),
                    )),
                    column_ix.to_string().into(),
                ))
                .flex()
                .flex_col()
                .flex_none()
                .w(column_width)
                .gap(tokens.spacing(2.0))
                .p(tokens.spacing(2.0))
                .rounded_md()
                .bg(colors.get(SemanticColor::SurfaceSunken));

            // Column header.
            let mut header_info = AccessibilityInfo::for_role(SemanticRole::Group);
            header_info.name = Some(column.title.clone().into());
            let count = column.cards.len();
            let header_content: AnyElement = match &column_header_renderer {
                Some(renderer) => renderer(column, &theme),
                None => div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing(2.0))
                    .text_color(colors.get(SemanticColor::Foreground))
                    .child(column.title.clone())
                    .child(
                        div()
                            .text_color(colors.get(SemanticColor::MutedForeground))
                            .child(count.to_string()),
                    )
                    .into_any_element(),
            };
            let header = wrap_accessible(header_content, header_info, None);
            column_el = column_el.child(header);

            // Cards: each is a DragSource wrapped in its own
            // "insert before me" DropTarget (non-nested siblings).
            for (card_ix, card) in column.cards.iter().enumerate() {
                let is_focused =
                    has_focus_handle && effective_focus.as_deref() == Some(card.id.as_str());
                // Card surface only: the DragSource (below),
                // its DropTarget, and the ListItem accessible
                // node are still emitted by the component.
                let card_el: AnyElement = if let Some(renderer) = &card_renderer {
                    renderer(card, &theme)
                } else {
                    let card_el = div()
                        .flex()
                        .flex_col()
                        .gap(tokens.spacing(1.0))
                        .p(tokens.spacing(2.0))
                        .rounded_md()
                        .bg(colors.get(SemanticColor::SurfaceElevated))
                        .text_color(colors.get(SemanticColor::Foreground))
                        .child(card.title.clone());
                    let card_el = if is_focused {
                        card_el.border_1().border_color(colors.focus_ring)
                    } else {
                        card_el
                    };
                    let card_el = if card.description.is_empty() {
                        card_el
                    } else {
                        card_el.child(
                            div()
                                .text_color(colors.get(SemanticColor::MutedForeground))
                                .child(card.description.clone()),
                        )
                    };
                    card_el.into_any_element()
                };
                let source = DragSource::new(
                    ElementId::NamedChild(
                        Arc::new(ElementId::NamedChild(
                            Arc::new(comp_id.clone()),
                            "card-source".into(),
                        )),
                        format!("{}:{card_ix}", column.id).into(),
                    ),
                    card.id.clone(),
                )
                .session(session.clone())
                .child(card_el)
                .ghost_text();
                let mut card_info = AccessibilityInfo::for_role(SemanticRole::ListItem);
                card_info.name = Some(card.title.clone().into());
                if has_focus_handle {
                    card_info.selected = Some(is_focused);
                }
                let card_wrapped = wrap_accessible(source.into_any_element(), card_info, None);
                let target = DropTarget::new(
                    ElementId::NamedChild(
                        Arc::new(ElementId::NamedChild(
                            Arc::new(comp_id.clone()),
                            "card-target".into(),
                        )),
                        format!("{}:{card_ix}", column.id).into(),
                    ),
                    format!("kanban:{}:{}", column.id, card_ix),
                    session.clone(),
                )
                .theme(theme.clone())
                .child(card_wrapped)
                .on_drop({
                    let on_move = on_move.clone();
                    let columns = columns.clone();
                    let to_col = column.id.clone();
                    move |card_id: &String, window, cx| {
                        let Some(handler) = &on_move else { return };
                        let Some((from_col, from_ix)) = locate(&columns, card_id) else {
                            return;
                        };
                        let index = adjusted_index(&from_col, from_ix, &to_col, card_ix);
                        handler(card_id.clone(), from_col, to_col.clone(), index, window, cx);
                    }
                });
                column_el = column_el.child(target);
            }

            // Tail target: append at the end of this column.
            let tail = DropTarget::new(
                ElementId::NamedChild(
                    Arc::new(ElementId::NamedChild(
                        Arc::new(comp_id.clone()),
                        "column-tail".into(),
                    )),
                    column_ix.to_string().into(),
                ),
                format!("kanban:{}:tail", column.id),
                session.clone(),
            )
            .theme(theme.clone())
            .child(div().flex_1().min_h(px(24.0)))
            .on_drop({
                let on_move = on_move.clone();
                let columns = columns.clone();
                let to_col = column.id.clone();
                let insert_ix = column.cards.len();
                move |card_id: &String, window, cx| {
                    let Some(handler) = &on_move else { return };
                    let Some((from_col, from_ix)) = locate(&columns, card_id) else {
                        return;
                    };
                    let index = adjusted_index(&from_col, from_ix, &to_col, insert_ix);
                    handler(card_id.clone(), from_col, to_col.clone(), index, window, cx);
                }
            });
            column_el = column_el.child(tail);

            let mut column_info = AccessibilityInfo::for_role(SemanticRole::Group);
            column_info.name = Some(column.title.clone().into());
            board = board.child(wrap_accessible(
                column_el.into_any_element(),
                column_info,
                None,
            ));
        }

        let mut outer = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0));
        if let Some(header_slot) = header_slot {
            outer = outer.child(header_slot);
        }
        outer = outer.child(board);
        if let Some(focus) = &self.focus_handle {
            outer = outer.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            outer = outer.focus(move |style| style.border_color(ring));
            let kb_columns = columns.clone();
            let kb_focused = self.focused_card.clone();
            let kb_on_focus = self.on_focus_card.clone();
            let kb_on_move = on_move.clone();
            outer = outer.on_key_down(move |event: &KeyDownEvent, window, cx| {
                kanban_key_down(
                    &kb_columns,
                    kb_focused.as_ref(),
                    kb_on_focus.as_ref(),
                    kb_on_move.as_ref(),
                    event,
                    window,
                    cx,
                );
            });
        }
        let element = self
            .styles
            .apply_all(outer, &theme, false)
            .into_any_element();
        wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                element,
                Some(&comp_id),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            self.accessibility.clone(),
            self.focus_handle.clone(),
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for KanbanConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for KanbanConfig {
    fn merged(self, other: KanbanConfig) -> KanbanConfig {
        KanbanConfig {
            column_width: other.column_width.or(self.column_width),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}
