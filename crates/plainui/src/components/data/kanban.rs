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
//! (only the highlight is inert). There is no keyboard drag in
//! GPUI 0.2.2 (documented engine limitation, not faked).
//!
//! Accessibility: Group containers per column, ListItem per
//! card (title-named). Drag sessions are pointer-driven.

use crate::accessibility::{AccessibilityInfo, SemanticRole, wrap_accessible};
use crate::dragdrop::{DragSession, DragSource, DropTarget};
use crate::semantic::SemanticColor;
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;

/// Move handler: `(card_id, from_column, to_column, index)`.
pub type KanbanMoveHandler =
    Rc<dyn Fn(String, String, String, usize, &mut Window, &mut App) + 'static>;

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

/// Horizontally scrolling kanban board (controlled columns).
pub struct Kanban {
    id: ElementId,
    columns: Vec<KanbanColumn>,
    on_move: Option<KanbanMoveHandler>,
    session: Option<DragSession<String>>,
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
    /// New board over controlled `columns`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, columns: Vec<KanbanColumn>) -> Kanban {
        Kanban {
            id: id.into(),
            columns,
            on_move: None,
            session: None,
            column_width: 280.0,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        }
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

impl IntoElement for Kanban {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let session = self.session.clone().unwrap_or_default();
        let on_move = self.on_move.clone();
        let columns = self.columns.clone();
        let column_width = px(self.column_width.max(1.0));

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
                    Box::new(ElementId::NamedChild(
                        Box::new(comp_id.clone()),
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
            let header = wrap_accessible(
                div()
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
                header_info,
                None,
            );
            column_el = column_el.child(header);

            // Cards: each is a DragSource wrapped in its own
            // "insert before me" DropTarget (non-nested siblings).
            for (card_ix, card) in column.cards.iter().enumerate() {
                let card_el = div()
                    .flex()
                    .flex_col()
                    .gap(tokens.spacing(1.0))
                    .p(tokens.spacing(2.0))
                    .rounded_md()
                    .bg(colors.get(SemanticColor::SurfaceElevated))
                    .text_color(colors.get(SemanticColor::Foreground))
                    .child(card.title.clone());
                let card_el = if card.description.is_empty() {
                    card_el
                } else {
                    card_el.child(
                        div()
                            .text_color(colors.get(SemanticColor::MutedForeground))
                            .child(card.description.clone()),
                    )
                };
                let source = DragSource::new(
                    ElementId::NamedChild(
                        Box::new(ElementId::NamedChild(
                            Box::new(comp_id.clone()),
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
                let card_wrapped = wrap_accessible(source.into_any_element(), card_info, None);
                let target = DropTarget::new(
                    ElementId::NamedChild(
                        Box::new(ElementId::NamedChild(
                            Box::new(comp_id.clone()),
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
                    Box::new(ElementId::NamedChild(
                        Box::new(comp_id.clone()),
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

        let outer = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_w(px(0.0))
            .child(board);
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
            None,
        )
    }
}
