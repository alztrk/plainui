//! DataTable: a paginated, sortable composition over the
//! non-virtualized [`Table`] component.
//!
//! Composition (no new rendering engine): the body is a plain
//! [`Table`] fed the current page's rows; sorting is applied
//! owner-side-shape data (the controlled [`SortState`] plus
//! [`datagrid::sort_rows`]) before paging, so a page never
//! contains out-of-order rows; the footer is the
//! [`Pagination`](crate::components::navigation::pagination::Pagination)
//! component wired to the controlled page.
//!
//! Honest limitations, both inherited from `Table`:
//! - No virtualization: every row of the current page builds
//!   every frame (page sizes should stay modest). For large
//!   data use `DataGrid`.
//! - `Table` has no sortable/headerless mode, so this
//!   component renders its own clickable header row above an
//!   inner `Table` whose column labels are blank; the inner
//!   table's (empty) header strip is still laid out. A
//!   `Table::header_visible(bool)`-style switch in `table.rs`
//!   would remove that strip; it is outside this file's scope.
//!
//! Selection indices are **page-local** by default (into
//! the current page's rows, exactly what the inner `Table`
//! reports via [`DataTable::selected`] /
//! [`DataTable::on_select`]); convert with
//! `page * page_size + index` owner-side when a global
//! index is needed, or use the additive global pair
//! [`DataTable::selected_global`] /
//! [`DataTable::on_select_global`]: a global index is into
//! the globally sorted row list (sorting is applied to all
//! rows before paging, so `page * page_size + index` in
//! that sorted order), the controlled global prop renders
//! selected only while the global row is on the current
//! page, and the global handler reports it on every
//! selection change (mouse, keyboard, semantic Select).
//! The page-local pair keeps its exact historical meaning
//! and both handlers may be registered together. Sorting
//! is global (applied to all rows before slicing), paging
//! is controlled (`page` + `on_page_change`, 0-based like
//! `Pagination`).
//!
//! Migration: callers that used `page * page_size + index`
//! owner-side can switch the controlled prop to
//! `selected_global(Some(global))` and the callback to
//! `on_select_global` without changing what the owner
//! stores; callers that keep page-local state need no
//! change at all.

use crate::components::data::datagrid::{GridAlign, SortDirection, SortState, sort_rows};
use crate::components::data::table::{Table, TableColumn, TableSelectHandler};
use crate::components::navigation::pagination::Pagination;
use crate::semantic::SemanticColor;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;

/// Sort-change handler receiving the next sort state
/// (`None` = unsorted; header clicks cycle
/// none → ascending → descending → none).
pub type DataTableSortHandler = Rc<dyn Fn(Option<SortState>, &mut Window, &mut App) + 'static>;

/// Page-change handler receiving the new 0-based page index.
pub type DataTablePageHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Global selection handler receiving the row index into
/// the globally sorted row list (`page * page_size +
/// page_local_index`, where `page` is the rendered page).
/// Additive counterpart of the page-local
/// [`TableSelectHandler`]; see [`DataTable::on_select_global`].
pub type DataTableSelectGlobalHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// One data-table column. Unlike [`TableColumn`] it carries a
/// `sortable` flag because the header is clickable here.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DataTableColumn {
    /// Header label.
    pub label: String,
    /// Cell alignment.
    pub align: GridAlign,
    /// Whether the header sorts on click.
    pub sortable: bool,
}

impl DataTableColumn {
    /// New column with `label` (left-aligned, not sortable).
    #[must_use]
    pub fn new(label: impl Into<String>) -> DataTableColumn {
        DataTableColumn {
            label: label.into(),
            align: GridAlign::Start,
            sortable: false,
        }
    }

    /// Cell alignment.
    #[must_use]
    pub fn align(mut self, align: GridAlign) -> DataTableColumn {
        self.align = align;
        self
    }

    /// Sortable header.
    #[must_use]
    pub fn sortable(mut self, sortable: bool) -> DataTableColumn {
        self.sortable = sortable;
        self
    }

    fn to_table_column(&self) -> TableColumn {
        TableColumn::new(String::new()).align(self.align)
    }
}

/// Page count for `total_rows` at `page_size` rows per page
/// (0 rows → 0 pages; `page_size` is clamped to at least 1).
#[must_use]
pub fn data_table_page_count(total_rows: usize, page_size: usize) -> usize {
    let page_size = page_size.max(1);
    total_rows.div_ceil(page_size)
}

/// Next sort state after clicking `column` (cycle:
/// none/other → ascending → descending → none).
#[must_use]
pub fn data_table_next_sort(current: Option<SortState>, column: usize) -> Option<SortState> {
    match current {
        Some(state) if state.column == Some(column) => match state.direction {
            SortDirection::Ascending => Some(SortState {
                column: Some(column),
                direction: SortDirection::Descending,
            }),
            SortDirection::Descending => None,
        },
        _ => Some(SortState {
            column: Some(column),
            direction: SortDirection::Ascending,
        }),
    }
}

/// Paginated, sortable table composed over [`Table`] —
/// see the module docs for selection/sort/paging contracts.
pub struct DataTable {
    id: ElementId,
    columns: Vec<DataTableColumn>,
    rows: Vec<Vec<String>>,
    row_height: f32,
    page_size: usize,
    page: usize,
    on_page_change: Option<DataTablePageHandler>,
    sort: Option<SortState>,
    on_sort: Option<DataTableSortHandler>,
    selected: Option<usize>,
    on_select: Option<TableSelectHandler>,
    /// `None` = unset (fall back to `selected`);
    /// `Some(global)` = driven by global index (`Some(None)`
    /// explicitly clears, overriding `selected`).
    selected_global: Option<Option<usize>>,
    on_select_global: Option<DataTableSelectGlobalHandler>,
    zebra: bool,
    hover_rows: bool,
    focus_handle: Option<FocusHandle>,
    theme: Option<Theme>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for DataTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataTable")
            .field("columns", &self.columns.len())
            .field("rows", &self.rows.len())
            .field("page", &self.page)
            .field("page_size", &self.page_size)
            .finish_non_exhaustive()
    }
}

impl DataTable {
    /// New data table over `columns`/`rows` (string cells,
    /// row-major; missing cells render empty). Defaults:
    /// page size 25, page 0, unsorted, zebra + hover on.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        columns: Vec<DataTableColumn>,
        rows: Vec<Vec<String>>,
    ) -> DataTable {
        DataTable {
            id: id.into(),
            columns,
            rows,
            row_height: 36.0,
            page_size: 25,
            page: 0,
            on_page_change: None,
            sort: None,
            on_sort: None,
            selected: None,
            on_select: None,
            selected_global: None,
            on_select_global: None,
            zebra: true,
            hover_rows: true,
            focus_handle: None,
            theme: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Grid,
            ),
        }
    }

    /// Rows per page (default 25; clamped to at least 1).
    #[must_use]
    pub fn page_size(mut self, page_size: usize) -> DataTable {
        self.page_size = page_size.max(1);
        self
    }

    /// Controlled current page (0-based; clamped to the last
    /// page when rendered).
    #[must_use]
    pub fn page(mut self, page: usize) -> DataTable {
        self.page = page;
        self
    }

    /// Page-change handler (footer `Pagination` clicks).
    #[must_use]
    pub fn on_page_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> DataTable {
        self.on_page_change = Some(Rc::new(handler));
        self
    }

    /// Controlled sort state (echoed into header arrows;
    /// applied to all rows before paging when set).
    #[must_use]
    pub fn sort(mut self, sort: Option<SortState>) -> DataTable {
        self.sort = sort;
        self
    }

    /// Sort handler: sortable header clicks report the next
    /// state in the none → ascending → descending → none cycle.
    #[must_use]
    pub fn on_sort(
        mut self,
        handler: impl Fn(Option<SortState>, &mut Window, &mut App) + 'static,
    ) -> DataTable {
        self.on_sort = Some(Rc::new(handler));
        self
    }

    /// Controlled selected row (**page-local** index into the
    /// current page; see the module docs). For cross-page
    /// selection use [`Self::selected_global`] instead.
    #[must_use]
    pub fn selected(mut self, selected: Option<usize>) -> DataTable {
        self.selected = selected;
        self
    }

    /// Selection handler receiving the page-local row index
    /// (mouse click, keyboard, semantic Select — passthrough
    /// to the inner `Table`).
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> DataTable {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Controlled selected row by **global** index (into
    /// the globally sorted rows; see the module docs).
    /// Additive alternative to [`Self::selected`]: when
    /// this builder is used it takes precedence for
    /// rendering — the row renders selected only while it
    /// is on the current page, and `Some(None)` clears the
    /// selection even if `selected` is also set. When this
    /// builder is never called, `selected` behaves exactly
    /// as before.
    #[must_use]
    pub fn selected_global(mut self, selected: Option<usize>) -> DataTable {
        self.selected_global = Some(selected);
        self
    }

    /// Global selection handler receiving the global row
    /// index (`page * page_size + page_local_index` in
    /// globally sorted order) for mouse click, keyboard,
    /// and semantic Select. Additive to [`Self::on_select`]
    /// (which keeps reporting the page-local index); both
    /// handlers fire, in that order, when both are
    /// registered.
    #[must_use]
    pub fn on_select_global(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> DataTable {
        self.on_select_global = Some(Rc::new(handler));
        self
    }

    /// Uniform row height in logical px (default 36).
    #[must_use]
    pub fn row_height(mut self, height: f32) -> DataTable {
        self.row_height = crate::motion::sanitize(height).max(1.0);
        self
    }

    /// Zebra striping on odd rows (default `true`).
    #[must_use]
    pub fn zebra(mut self, zebra: bool) -> DataTable {
        self.zebra = zebra;
        self
    }

    /// Hover row tint (default `true`).
    #[must_use]
    pub fn hover_rows(mut self, hover_rows: bool) -> DataTable {
        self.hover_rows = hover_rows;
        self
    }

    /// Focus handle for keyboard row navigation (tab stop;
    /// passthrough to the inner `Table`, page-local).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> DataTable {
        self.focus_handle = Some(handle);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> DataTable {
        self.theme = Some(theme);
        self
    }

    /// Accessible name for the container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> DataTable {
        self.accessibility.name = Some(label.into());
        self
    }
}

impl IntoElement for DataTable {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();

        // Global sort first, then page slice (controlled:
        // rows only reorder when the owner echoes `sort` back).
        let mut sorted_rows = self.rows.clone();
        if let Some(state) = self.sort
            && let Some(column) = state.column
        {
            sort_rows(&mut sorted_rows, column, state.direction);
        }
        let page_size = self.page_size.max(1);
        let total_pages = data_table_page_count(sorted_rows.len(), page_size);
        let current_page = if total_pages == 0 {
            0
        } else {
            self.page.min(total_pages - 1)
        };
        let start = current_page.saturating_mul(page_size);
        let end = (start + page_size).min(sorted_rows.len());
        let page_rows: Vec<Vec<String>> = if start <= end {
            sorted_rows[start..end].to_vec()
        } else {
            Vec::new()
        };

        // Own clickable header (inner Table header labels are
        // blank — see module limitation note).
        let sort = self.sort;
        let on_sort = self.on_sort.clone();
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
                .flex_1()
                .min_w(px(0.0))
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
            if column.sortable
                && let Some(handler) = &on_sort
            {
                let handler = handler.clone();
                let next = data_table_next_sort(sort, column_ix);
                cell = cell.on_click(move |_event, window, cx| {
                    handler(next, window, cx);
                });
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

        // Body: the inner Table over the current page only.
        let table_columns: Vec<TableColumn> = self
            .columns
            .iter()
            .map(DataTableColumn::to_table_column)
            .collect();
        // Effective page-local selection: a set
        // `selected_global` wins (mapped into this page or
        // cleared off-page); unset falls back to `selected`.
        let effective_selected = match self.selected_global {
            Some(Some(global)) if global >= start && global < end => Some(global - start),
            Some(_) => None,
            None => self.selected,
        };
        let mut table = Table::new((comp_id.clone(), "table"), table_columns, page_rows)
            .row_height(self.row_height)
            .zebra(self.zebra)
            .hover_rows(self.hover_rows)
            .selected(effective_selected);
        if self.on_select.is_some() || self.on_select_global.is_some() {
            let local_handler = self.on_select.clone();
            let global_handler = self.on_select_global.clone();
            let base = start;
            table = table.on_select(move |row, window, cx| {
                if let Some(handler) = &local_handler {
                    handler(row, window, cx);
                }
                if let Some(handler) = &global_handler {
                    handler(base + row, window, cx);
                }
            });
        }
        if let Some(theme) = &self.theme {
            table = table.theme(theme.clone());
        }
        if let Some(focus) = &self.focus_handle {
            table = table.focus_handle(focus.clone());
        }
        let body = div().flex_1().min_h(px(0.0)).flex().flex_col().child(table);

        let mut column = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .child(header)
            .child(body);

        // Footer: shared Pagination control (0-based pages).
        if total_pages > 0 {
            let mut pagination =
                Pagination::new(total_pages, current_page).id((comp_id.clone(), "pagination"));
            if let Some(theme) = &self.theme {
                pagination = pagination.theme(theme.clone());
            }
            if let Some(handler) = &self.on_page_change {
                let handler = handler.clone();
                pagination =
                    pagination.on_change(move |page, window, cx| handler(page, window, cx));
            }
            let footer = div()
                .flex()
                .flex_row()
                .justify_end()
                .items_center()
                .border_t_1()
                .border_color(colors.get(SemanticColor::Border))
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(1.0))
                .child(pagination);
            column = column.child(footer);
        }

        crate::accessibility::wrap_accessible(
            column.into_any_element(),
            self.accessibility.clone(),
            self.focus_handle.clone(),
        )
    }
}
