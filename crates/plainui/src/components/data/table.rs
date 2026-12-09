//! Table: a simple, non-virtualized semantic table — a plain
//! `div` column of rows, no `uniform_list`, every row built on
//! every frame.
//!
//! Honest distinction from `DataGrid`: DataGrid is the
//! virtualized, sortable, fixed-width grid for large data.
//! Table is the lightweight counterpart for small/static data:
//! column widths are automatic (each cell flexes equally; header
//! and body use the same flex layout so columns align), there is
//! no sorting and no virtualization, and rows get optional zebra
//! striping / hover tint. Selection is controlled
//! (`selected` + `on_select`) with keyboard navigation via an
//! optional focus handle. Accessibility emits the same
//! Grid/GridRow/GridCell roles as DataGrid (header row index -1).

use crate::accessibility::{
    AccessibilityInfo, SemanticRole, wrap_accessible, wrap_accessible_with_actions,
};
use crate::components::data::datagrid::GridAlign;
use crate::semantic::SemanticColor;
use crate::semantic_actions::{ActionError, SemanticAction, SemanticActionHandler};
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;

/// Row selection handler receiving the selected row index.
pub type TableSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// One table column (automatic width — cells flex equally).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TableColumn {
    /// Header label.
    pub label: String,
    /// Cell alignment.
    pub align: GridAlign,
}

impl TableColumn {
    /// New column with `label` (left-aligned, auto width).
    #[must_use]
    pub fn new(label: impl Into<String>) -> TableColumn {
        TableColumn {
            label: label.into(),
            align: GridAlign::Start,
        }
    }

    /// Cell alignment.
    #[must_use]
    pub fn align(mut self, align: GridAlign) -> TableColumn {
        self.align = align;
        self
    }
}

/// Simple non-virtualized table (auto column widths, zebra/hover).
pub struct Table {
    id: ElementId,
    columns: Vec<TableColumn>,
    rows: Vec<Vec<String>>,
    row_height: f32,
    selected: Option<usize>,
    on_select: Option<TableSelectHandler>,
    zebra: bool,
    hover_rows: bool,
    focus_handle: Option<FocusHandle>,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for Table {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Table")
            .field("columns", &self.columns.len())
            .field("rows", &self.rows.len())
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

impl Table {
    /// New table over `columns`/`rows` (string cells, row-major).
    /// Missing cells in short rows render empty.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        columns: Vec<TableColumn>,
        rows: Vec<Vec<String>>,
    ) -> Table {
        Table {
            id: id.into(),
            columns,
            rows,
            row_height: 36.0,
            selected: None,
            on_select: None,
            zebra: true,
            hover_rows: true,
            focus_handle: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Grid),
        }
    }

    /// Uniform row height in logical px (default 36).
    #[must_use]
    pub fn row_height(mut self, height: f32) -> Table {
        self.row_height = crate::motion::sanitize(height).max(1.0);
        self
    }

    /// Controlled selected row.
    #[must_use]
    pub fn selected(mut self, selected: Option<usize>) -> Table {
        self.selected = selected;
        self
    }

    /// Selection handler (mouse click, keyboard, semantic Select).
    #[must_use]
    pub fn on_select(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Table {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Zebra striping on odd rows (default `true`).
    #[must_use]
    pub fn zebra(mut self, zebra: bool) -> Table {
        self.zebra = zebra;
        self
    }

    /// Hover row tint (default `true`).
    #[must_use]
    pub fn hover_rows(mut self, hover_rows: bool) -> Table {
        self.hover_rows = hover_rows;
        self
    }

    /// Focus handle for keyboard row navigation (tab stop).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Table {
        self.focus_handle = Some(handle);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Table {
        self.theme = Some(theme);
        self
    }

    /// Motion with explicit trigger (whole-table config-level motion).
    #[must_use]
    pub fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> Table {
        self.motion = Some((config, trigger));
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> Table {
        self.motion = Some((config, crate::motion::AnimationTrigger::Mount));
        self
    }

    /// Surface effect for the whole table.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> Table {
        self.effect = Some(effect);
        self
    }

    /// Reusable style overrides for the table container.
    #[must_use]
    pub fn style(mut self, style: crate::style::Style) -> Table {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name for the table container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Table {
        self.accessibility.name = Some(label.into());
        self
    }
}

fn aligned<E>(cell: E, align: GridAlign) -> E
where
    E: Styled,
{
    match align {
        GridAlign::Start => cell.justify_start(),
        GridAlign::Center => cell.justify_center(),
        GridAlign::End => cell.justify_end(),
    }
}

impl IntoElement for Table {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let row_height = px(self.row_height.max(1.0));
        let selected = self.selected;
        let on_select = self.on_select.clone();

        // Header row (index -1 in the a11y tree), auto-width cells.
        let mut header = div()
            .flex()
            .flex_row()
            .items_center()
            .border_b_1()
            .border_color(colors.get(SemanticColor::Border));
        for (column_ix, column) in self.columns.iter().enumerate() {
            let label = column.label.clone();
            let cell = div()
                .id(ElementId::NamedChild(
                    Box::new(ElementId::NamedChild(
                        Box::new(comp_id.clone()),
                        "header".into(),
                    )),
                    column_ix.to_string().into(),
                ))
                .flex()
                .flex_1()
                .min_w(px(0.0))
                .items_center()
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(2.0))
                .text_color(colors.get(SemanticColor::MutedForeground))
                .child(label.clone());
            let cell = aligned(cell, column.align);
            let mut cell_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
            cell_info.name = Some(label.into());
            cell_info.grid_row = Some(-1);
            cell_info.grid_column = Some(column_ix as i32);
            cell_info.grid_row_span = Some(1);
            cell_info.grid_column_span = Some(1);
            header = header.child(wrap_accessible(cell.into_any_element(), cell_info, None));
        }

        // Body rows: plain divs (no virtualization — small data only).
        let mut body = div()
            .id((comp_id.clone(), "body"))
            .flex()
            .flex_col()
            .overflow_y_scroll();
        for (row_ix, row) in self.rows.iter().enumerate() {
            let is_selected = selected == Some(row_ix);
            let mut row_element = div()
                .id(ElementId::NamedChild(
                    Box::new(ElementId::NamedChild(
                        Box::new(comp_id.clone()),
                        "row".into(),
                    )),
                    row_ix.to_string().into(),
                ))
                .flex()
                .flex_row()
                .items_center()
                .h(row_height)
                .cursor(if on_select.is_some() {
                    CursorStyle::PointingHand
                } else {
                    CursorStyle::Arrow
                })
                .text_color(if is_selected {
                    colors.get(SemanticColor::PrimaryForeground)
                } else {
                    colors.get(SemanticColor::Foreground)
                });
            if is_selected {
                row_element = row_element.bg(colors.primary);
            } else if self.zebra && row_ix % 2 == 1 {
                row_element = row_element.bg(colors.get(SemanticColor::Muted));
            }
            if self.hover_rows && !is_selected {
                let hover_bg = colors.get(SemanticColor::Muted);
                row_element = row_element.hover(move |style| style.bg(hover_bg));
            }
            for (column_ix, column) in self.columns.iter().enumerate() {
                let text = row.get(column_ix).cloned().unwrap_or_default();
                let cell_div = div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.0))
                    .items_center()
                    .px(tokens.spacing(2.0))
                    .child(text.clone());
                let cell_div = aligned(cell_div, column.align);
                let mut cell_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
                cell_info.name = Some(text.into());
                cell_info.grid_row = Some(row_ix as i32);
                cell_info.grid_column = Some(column_ix as i32);
                cell_info.grid_row_span = Some(1);
                cell_info.grid_column_span = Some(1);
                row_element = row_element.child(wrap_accessible(
                    cell_div.into_any_element(),
                    cell_info,
                    None,
                ));
            }
            if let Some(handler) = &on_select {
                let handler = handler.clone();
                row_element = row_element.on_click(move |_event, window, cx| {
                    handler(row_ix, window, cx);
                });
            }
            let mut row_info = AccessibilityInfo::for_role(SemanticRole::GridRow);
            row_info.grid_row = Some(row_ix as i32);
            row_info.grid_row_span = Some(1);
            row_info.grid_column_span = Some(1);
            row_info.selected = Some(is_selected);
            let row_handler: SemanticActionHandler = {
                let handler = on_select.clone();
                Rc::new(move |action, _bounds, window, cx| match action {
                    SemanticAction::Select | SemanticAction::Invoke => match &handler {
                        Some(handler) => {
                            handler(row_ix, window, cx);
                            Ok(())
                        }
                        None => Err(ActionError::Unsupported),
                    },
                    _ => Err(ActionError::Unsupported),
                })
            };
            body = body.child(wrap_accessible_with_actions(
                row_element.into_any_element(),
                row_info,
                None,
                row_handler,
            ));
        }

        let row_count = self.rows.len();
        let body_wrap = div().flex_1().min_h(px(0.0)).flex().flex_col().child(body);
        let mut column = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .child(header)
            .child(body_wrap);
        if let Some(focus) = &self.focus_handle {
            column = column.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            column = column.focus(move |style| style.border_color(ring));
        }
        if self.focus_handle.is_some() {
            if let Some(handler) = &on_select {
                let handler = handler.clone();
                column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let next = match event.keystroke.key.as_str() {
                        "down" => Some(selected.unwrap_or(0).saturating_add(1)),
                        "up" => Some(selected.unwrap_or(0).saturating_sub(1)),
                        "pagedown" => Some(selected.unwrap_or(0).saturating_add(10)),
                        "pageup" => Some(selected.unwrap_or(0).saturating_sub(10)),
                        "home" => Some(0),
                        "end" => Some(row_count.saturating_sub(1)),
                        _ => None,
                    };
                    if let Some(next) = next {
                        if row_count > 0 {
                            handler(next.min(row_count - 1), window, cx);
                        }
                    }
                });
            }
        }
        let element = self
            .styles
            .apply_all(column, &theme, false)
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
