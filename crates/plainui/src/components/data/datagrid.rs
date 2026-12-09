//! DataGrid: sortable, selectable tabular data on GPUI's
//! `uniform_list` virtualization (only visible rows build).
//!
//! Rows are string cells by default (custom per-cell rendering
//! via `cell_renderer`); sorting is owner state
//! ([`SortState`] + `on_sort`, with [`sort_rows`] as the default
//! lexicographic sorter), selection is controlled
//! (`selected` + `on_select`, mouse click or keyboard via the
//! focus handle). Accessibility emits the Grid/GridRow/GridCell
//! roles added for this component (grid row/column indices on
//! every node; header row index is -1) with per-row `Select`
//! semantic actions.

use crate::semantic::SemanticColor;
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, UniformListScrollHandle,
    Window, div, px, uniform_list,
};
use std::rc::Rc;

/// Cell text alignment inside a column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GridAlign {
    /// Left-aligned (default).
    #[default]
    Start,
    /// Centered.
    Center,
    /// Right-aligned.
    End,
}

/// One grid column definition.
#[derive(Clone, Debug, PartialEq)]
pub struct DataColumn {
    /// Header label.
    pub label: String,
    /// Column width in logical px.
    pub width: f32,
    /// Whether the header sorts on click.
    pub sortable: bool,
    /// Cell alignment.
    pub align: GridAlign,
}

impl DataColumn {
    /// New column with `label` and px `width`.
    #[must_use]
    pub fn new(label: impl Into<String>, width: f32) -> DataColumn {
        DataColumn {
            label: label.into(),
            width: crate::motion::sanitize(width).max(1.0),
            sortable: false,
            align: GridAlign::Start,
        }
    }

    /// Sortable header.
    #[must_use]
    pub fn sortable(mut self, sortable: bool) -> DataColumn {
        self.sortable = sortable;
        self
    }

    /// Cell alignment.
    #[must_use]
    pub fn align(mut self, align: GridAlign) -> DataColumn {
        self.align = align;
        self
    }
}

/// Sort direction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SortDirection {
    /// A→Z / smallest first.
    #[default]
    Ascending,
    /// Z→A / largest first.
    Descending,
}

impl SortDirection {
    /// Opposite direction.
    #[must_use]
    pub const fn toggled(self) -> SortDirection {
        match self {
            SortDirection::Ascending => SortDirection::Descending,
            SortDirection::Descending => SortDirection::Ascending,
        }
    }
}

/// Active sort state (owned by the caller, echoed back in).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SortState {
    /// Sorted column index, when any.
    pub column: Option<usize>,
    /// Direction.
    pub direction: SortDirection,
}

/// Sort string rows lexicographically by `column` (missing
/// cells sort as empty). Stable (equal keys keep input order).
pub fn sort_rows(rows: &mut Vec<Vec<String>>, column: usize, direction: SortDirection) {
    rows.sort_by(|a, b| {
        let left = a.get(column).map(String::as_str).unwrap_or("");
        let right = b.get(column).map(String::as_str).unwrap_or("");
        match direction {
            SortDirection::Ascending => left.cmp(right),
            SortDirection::Descending => right.cmp(left),
        }
    });
}

/// Row selection handler.
pub type GridSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Sort handler reporting (column, next direction).
pub type GridSortHandler = Rc<dyn Fn(usize, SortDirection, &mut Window, &mut App) + 'static>;

/// Multi-selection handler receiving the new selected row set
/// (sorted, from Ctrl/Cmd+click toggle, Shift+click range, or
/// Ctrl+Space on the focused row).
pub type GridMultiSelectHandler = Rc<dyn Fn(Vec<usize>, &mut Window, &mut App) + 'static>;

/// Custom cell renderer: `(text, row, column, window, cx)`.
pub type GridCellRenderer =
    Rc<dyn Fn(&str, usize, usize, &mut Window, &mut App) -> AnyElement + 'static>;

/// Sortable/selectable data grid over uniform rows.
pub struct DataGrid {
    id: ElementId,
    columns: Vec<DataColumn>,
    rows: Vec<Vec<String>>,
    row_height: f32,
    scroll_handle: Option<UniformListScrollHandle>,
    selected: Option<usize>,
    on_select: Option<GridSelectHandler>,
    multi_selected: Vec<usize>,
    on_multi_select: Option<GridMultiSelectHandler>,
    sort: Option<SortState>,
    on_sort: Option<GridSortHandler>,
    render_cell: Option<GridCellRenderer>,
    focus_handle: Option<FocusHandle>,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for DataGrid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataGrid")
            .field("columns", &self.columns.len())
            .field("rows", &self.rows.len())
            .finish_non_exhaustive()
    }
}

impl DataGrid {
    /// New grid over `columns`/`rows` (string cells, row-major).
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        columns: Vec<DataColumn>,
        rows: Vec<Vec<String>>,
    ) -> DataGrid {
        DataGrid {
            id: id.into(),
            columns,
            rows,
            row_height: 36.0,
            scroll_handle: None,
            selected: None,
            on_select: None,
            multi_selected: Vec::new(),
            on_multi_select: None,
            sort: None,
            on_sort: None,
            render_cell: None,
            focus_handle: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Grid,
            ),
        }
    }

    /// Uniform row height in logical px (default 36).
    #[must_use]
    pub fn row_height(mut self, height: f32) -> DataGrid {
        self.row_height = crate::motion::sanitize(height).max(1.0);
        self
    }

    /// External scroll handle for the row viewport.
    #[must_use]
    pub fn scroll_handle(mut self, handle: UniformListScrollHandle) -> DataGrid {
        self.scroll_handle = Some(handle);
        self
    }

    /// Controlled selected row.
    #[must_use]
    pub fn selected(mut self, selected: Option<usize>) -> DataGrid {
        self.selected = selected;
        self
    }

    /// Selection handler (mouse click, keyboard, semantic Select).
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> DataGrid {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Controlled multi-selected rows (union with `selected` for
    /// rendering; Ctrl/Cmd+click toggles, Shift+click ranges).
    #[must_use]
    pub fn multi_selected(mut self, selected: Vec<usize>) -> DataGrid {
        self.multi_selected = selected;
        self
    }

    /// Multi-selection handler (toggle/range gestures and
    /// semantic AddToSelection/RemoveFromSelection).
    #[must_use]
    pub fn on_multi_select(
        mut self,
        handler: impl Fn(Vec<usize>, &mut Window, &mut App) + 'static,
    ) -> DataGrid {
        self.on_multi_select = Some(Rc::new(handler));
        self
    }

    /// Active sort state (echoed into header arrows).
    #[must_use]
    pub fn sort(mut self, sort: Option<SortState>) -> DataGrid {
        self.sort = sort;
        self
    }

    /// Sort handler (sortable header clicks report the next direction).
    #[must_use]
    pub fn on_sort(
        mut self,
        handler: impl Fn(usize, SortDirection, &mut Window, &mut App) + 'static,
    ) -> DataGrid {
        self.on_sort = Some(Rc::new(handler));
        self
    }

    /// Custom cell renderer (defaults to plain text cells).
    #[must_use]
    pub fn cell_renderer(
        mut self,
        renderer: impl Fn(&str, usize, usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> DataGrid {
        self.render_cell = Some(Rc::new(renderer));
        self
    }

    /// Focus handle for keyboard row navigation (tab stop).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> DataGrid {
        self.focus_handle = Some(handle);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> DataGrid {
        self.theme = Some(theme);
        self
    }

    /// Motion with explicit trigger (whole-grid config-level motion).
    #[must_use]
    pub fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> DataGrid {
        self.motion = Some((config, trigger));
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> DataGrid {
        self.motion = Some((config, crate::motion::AnimationTrigger::Mount));
        self
    }

    /// Surface effect for the whole grid.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> DataGrid {
        self.effect = Some(effect);
        self
    }

    /// Reusable style overrides for the grid container.
    #[must_use]
    pub fn style(mut self, style: crate::style::Style) -> DataGrid {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name for the grid container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> DataGrid {
        self.accessibility.name = Some(label.into());
        self
    }
}

impl IntoElement for DataGrid {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let total_width: f32 = self.columns.iter().map(|column| column.width).sum();
        let content_width = px(total_width.max(1.0));
        let row_height = px(self.row_height.max(1.0));
        let selected = self.selected;
        let sort = self.sort;
        let on_select = self.on_select.clone();
        let on_sort = self.on_sort.clone();
        let multi_selected = self.multi_selected.clone();
        let on_multi_select = self.on_multi_select.clone();

        // Header row (index -1 in the a11y tree).
        let mut header = div()
            .flex()
            .flex_row()
            .items_center()
            .border_b_1()
            .border_color(colors.get(SemanticColor::Border));
        for (column_ix, column) in self.columns.iter().enumerate() {
            let arrow = match sort {
                Some(state) if state.column == Some(column_ix) => match state.direction {
                    SortDirection::Ascending => " ↑",
                    SortDirection::Descending => " ↓",
                },
                _ => "",
            };
            let label = format!("{}{}", column.label, arrow);
            let mut cell = div()
                .id(ElementId::NamedChild(
                    Box::new(ElementId::NamedChild(
                        Box::new(comp_id.clone()),
                        "header".into(),
                    )),
                    column_ix.to_string().into(),
                ))
                .flex()
                .flex_none()
                .w(px(column.width.max(1.0)))
                .items_center()
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(2.0))
                .text_color(colors.get(SemanticColor::MutedForeground))
                .cursor(if column.sortable && on_sort.is_some() {
                    CursorStyle::PointingHand
                } else {
                    CursorStyle::Arrow
                })
                .child(label.clone());
            cell = match column.align {
                GridAlign::Start => cell.justify_start(),
                GridAlign::Center => cell.justify_center(),
                GridAlign::End => cell.justify_end(),
            };
            if column.sortable {
                if let Some(handler) = &on_sort {
                    let handler = handler.clone();
                    let next_direction = match sort {
                        Some(state) if state.column == Some(column_ix) => state.direction.toggled(),
                        _ => SortDirection::Ascending,
                    };
                    cell = cell.on_click(move |_event, window, cx| {
                        handler(column_ix, next_direction, window, cx);
                    });
                }
            }
            let mut cell_info = crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::GridCell,
            );
            cell_info.name = Some(label.into());
            cell_info.grid_row = Some(-1);
            cell_info.grid_column = Some(column_ix as i32);
            cell_info.grid_row_span = Some(1);
            cell_info.grid_column_span = Some(1);
            header = header.child(crate::accessibility::wrap_accessible(
                cell.into_any_element(),
                cell_info,
                None,
            ));
        }

        // Body rows via GPUI uniform_list virtualization.
        let rows = self.rows.clone();
        let columns = self.columns.clone();
        let render_cell = self.render_cell.clone();
        let body_comp_id = comp_id.clone();
        let body_colors = colors.clone();
        let body_tokens = tokens.clone();
        let body_on_select = on_select.clone();
        let body_multi = multi_selected.clone();
        let body_on_multi = on_multi_select.clone();
        let body_anchor = selected;
        let body_id = (comp_id.clone(), "body");
        let mut body = uniform_list(body_id, rows.len(), move |range, window, cx| {
            let mut out = Vec::with_capacity(range.end.saturating_sub(range.start));
            for row_ix in range {
                let row = &rows[row_ix];
                let is_selected = selected == Some(row_ix) || body_multi.contains(&row_ix);
                let mut row_element = div()
                    .id(ElementId::NamedChild(
                        Box::new(ElementId::NamedChild(
                            Box::new(body_comp_id.clone()),
                            "row".into(),
                        )),
                        row_ix.to_string().into(),
                    ))
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(row_height)
                    .cursor(if body_on_select.is_some() {
                        CursorStyle::PointingHand
                    } else {
                        CursorStyle::Arrow
                    })
                    .text_color(if is_selected {
                        body_colors.get(SemanticColor::PrimaryForeground)
                    } else {
                        body_colors.get(SemanticColor::Foreground)
                    })
                    .child(
                        div()
                            .w(content_width)
                            .flex()
                            .flex_row()
                            .items_center()
                            .children(columns.iter().enumerate().map(|(column_ix, column)| {
                                let text = row.get(column_ix).cloned().unwrap_or_default();
                                let cell_element = match &render_cell {
                                    Some(renderer) => {
                                        renderer(&text, row_ix, column_ix, window, cx)
                                    }
                                    None => {
                                        let mut cell_div = div()
                                            .flex()
                                            .flex_none()
                                            .w(px(column.width.max(1.0)))
                                            .items_center()
                                            .px(body_tokens.spacing(2.0))
                                            .child(text.clone());
                                        cell_div = match column.align {
                                            GridAlign::Start => cell_div.justify_start(),
                                            GridAlign::Center => cell_div.justify_center(),
                                            GridAlign::End => cell_div.justify_end(),
                                        };
                                        cell_div.into_any_element()
                                    }
                                };
                                let mut cell_info =
                                    crate::accessibility::AccessibilityInfo::for_role(
                                        crate::accessibility::SemanticRole::GridCell,
                                    );
                                cell_info.name = Some(text.into());
                                cell_info.grid_row = Some(row_ix as i32);
                                cell_info.grid_column = Some(column_ix as i32);
                                cell_info.grid_row_span = Some(1);
                                cell_info.grid_column_span = Some(1);
                                crate::accessibility::wrap_accessible(cell_element, cell_info, None)
                            })),
                    );
                if is_selected {
                    row_element = row_element.bg(body_colors.primary);
                }
                if body_on_select.is_some() || body_on_multi.is_some() {
                    let single = body_on_select.clone();
                    let multi = body_on_multi.clone();
                    let current_multi = body_multi.clone();
                    let anchor = body_anchor;
                    row_element = row_element.on_click(move |event, window, cx| {
                        let modifiers = match event {
                            gpui::ClickEvent::Mouse(mouse) => mouse.up.modifiers,
                            _ => gpui::Modifiers::default(),
                        };
                        if let Some(multi) = &multi {
                            if modifiers.secondary() {
                                let mut next = current_multi.clone();
                                if let Some(pos) = next.iter().position(|&r| r == row_ix) {
                                    next.remove(pos);
                                } else {
                                    next.push(row_ix);
                                }
                                next.sort_unstable();
                                multi(next, window, cx);
                                return;
                            }
                            if modifiers.shift {
                                let anchor_row = anchor.unwrap_or(row_ix);
                                let (lo, hi) = if anchor_row <= row_ix {
                                    (anchor_row, row_ix)
                                } else {
                                    (row_ix, anchor_row)
                                };
                                multi((lo..=hi).collect(), window, cx);
                                return;
                            }
                        }
                        if let Some(handler) = &single {
                            handler(row_ix, window, cx);
                        }
                    });
                }
                let mut row_info = crate::accessibility::AccessibilityInfo::for_role(
                    crate::accessibility::SemanticRole::GridRow,
                );
                row_info.grid_row = Some(row_ix as i32);
                row_info.grid_row_span = Some(1);
                row_info.grid_column_span = Some(1);
                row_info.selected = Some(is_selected);
                let row_handler: crate::semantic_actions::SemanticActionHandler = {
                    let handler = body_on_select.clone();
                    let multi = body_on_multi.clone();
                    let current_multi = body_multi.clone();
                    Rc::new(move |action, _bounds, window, cx| {
                        use crate::semantic_actions::SemanticAction;
                        match action {
                            SemanticAction::Select | SemanticAction::Invoke => match &handler {
                                Some(handler) => {
                                    handler(row_ix, window, cx);
                                    Ok(())
                                }
                                None => Err(crate::semantic_actions::ActionError::Unsupported),
                            },
                            SemanticAction::AddToSelection => match &multi {
                                Some(multi) => {
                                    let mut next = current_multi.clone();
                                    if !next.contains(&row_ix) {
                                        next.push(row_ix);
                                        next.sort_unstable();
                                    }
                                    multi(next, window, cx);
                                    Ok(())
                                }
                                None => Err(crate::semantic_actions::ActionError::Unsupported),
                            },
                            SemanticAction::RemoveFromSelection => match &multi {
                                Some(multi) => {
                                    let mut next = current_multi.clone();
                                    next.retain(|&r| r != row_ix);
                                    multi(next, window, cx);
                                    Ok(())
                                }
                                None => Err(crate::semantic_actions::ActionError::Unsupported),
                            },
                            _ => Err(crate::semantic_actions::ActionError::Unsupported),
                        }
                    })
                };
                out.push(crate::accessibility::wrap_accessible_with_actions(
                    row_element.into_any_element(),
                    row_info,
                    None,
                    row_handler,
                ));
            }
            out
        })
        .h_full();
        if let Some(handle) = &self.scroll_handle {
            body = body.track_scroll(handle.clone());
        }
        let body_wrap = div().flex_1().min_h(px(0.0)).child(body);

        let row_count = self.rows.len();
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
        if self.focus_handle.is_some() && (on_select.is_some() || on_multi_select.is_some()) {
            let handler = on_select.clone();
            let multi = on_multi_select.clone();
            let current = selected;
            let current_multi = multi_selected.clone();
            column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if event.keystroke.key.as_str() == "space" && event.keystroke.modifiers.secondary()
                {
                    if let Some(multi) = &multi {
                        if row_count > 0 {
                            let row_ix = current.unwrap_or(0).min(row_count - 1);
                            let mut next = current_multi.clone();
                            if let Some(pos) = next.iter().position(|&r| r == row_ix) {
                                next.remove(pos);
                            } else {
                                next.push(row_ix);
                            }
                            next.sort_unstable();
                            multi(next, window, cx);
                        }
                    }
                    return;
                }
                let Some(handler) = &handler else { return };
                let next = match event.keystroke.key.as_str() {
                    "down" => Some(current.unwrap_or(0).saturating_add(1)),
                    "up" => Some(current.unwrap_or(0).saturating_sub(1)),
                    "pagedown" => Some(current.unwrap_or(0).saturating_add(10)),
                    "pageup" => Some(current.unwrap_or(0).saturating_sub(10)),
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
        let sized = div()
            .id((comp_id.clone(), "scroll-x"))
            .overflow_x_scroll()
            .h_full()
            .child(div().w(content_width).h_full().child(column));
        let element = self
            .styles
            .apply_all(sized, &theme, false)
            .into_any_element();
        crate::accessibility::wrap_accessible(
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
