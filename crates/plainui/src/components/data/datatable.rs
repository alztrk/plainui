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
//! Uncontrolled mode ([`DataTable::uncontrolled`] +
//! [`DataTableHandle`]) owns `page`/`sort`/`selected_global`
//! in the handle and wins over those props entirely; the
//! page-local pair keeps its exact meaning — the handle's
//! global selection maps into the current page for rendering
//! exactly like the controlled `selected_global` prop, and
//! selections write the handle's global index
//! (`page * page_size + page_local`, rendered page).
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
//!
//! Custom rendering (additive): [`DataTable::cell_renderer`]
//! forwards to the inner `Table`, but its row index is the
//! **global** index into the globally sorted row list
//! (`page * page_size + page_local`, in sorted order — the
//! same space as `selected_global`), not the page-local
//! index the inner table sees; the DataTable adds the page
//! offset when forwarding. (The pre-sort input index is
//! unrecoverable: sorting reorders the row clones before
//! paging, so no renderer here can report it.)
//! [`DataTable::row_renderer`] likewise forwards with the
//! global index and replaces the row interior while the
//! inner table still supplies the row container and the
//! single `GridRow` semantic node (see below).
//! [`DataTable::header_slot`] renders above the sortable
//! header; [`DataTable::footer_slot`] renders below the
//! pagination footer (also when there are no pages).
//!
//! Semantic actions: this component emits **no `GridRow`
//! node of its own** — exactly one `GridRow` per data row
//! is emitted by the inner `Table` (its header-strip cells
//! aside, see the wart above), whose row handler is wired
//! through the forwarding `on_select` closure below, so
//! semantic `Select`/`Invoke`/`AddToSelection` on a row
//! report through the page-local handler and the global
//! handler (global index) in that order.
//! `RemoveFromSelection` is unsupported (single-select
//! contract, no deselect callback — see `Table`'s row
//! handler).
//! `DataTable`'s own semantic surface is the sortable
//! header cells (`Invoke`/`Select` ≡ a header click,
//! reporting the next sort state) — no `GridRow`, hence no
//! duplication. Page changes need no DataTable handler:
//! the footer is `Pagination`, whose page buttons are
//! `Button`s (semantic activation built in) flowing into
//! `on_page_change` — that logic is not duplicated here.
//!
//! Keyboard/focus audit: [`DataTable::focus_handle`] is a
//! passthrough to the inner `Table` (tab stop +
//! arrow/Page/Home/End page-local navigation, reported
//! local-then-global like clicks/semantic Select). Without
//! a handle there is no tab stop/key navigation on the
//! grid (mouse + semantic still work). Header sorting has
//! no keyboard shortcut (mouse click or semantic
//! `Invoke`/`Select` on the header cell only); pagination
//! buttons keep their own tab stops via `Pagination`.

use crate::components::data::datagrid::{GridAlign, SortDirection, SortState, sort_rows};
use crate::components::data::table::{
    Table, TableCellRenderer, TableColumn, TableRowRenderer, TableSelectHandler,
};
use crate::components::navigation::pagination::Pagination;
use crate::semantic::SemanticColor;
use crate::semantic_actions::{ActionError, SemanticAction, SemanticActionHandler};
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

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

/// Shared uncontrolled state for [`DataTable::uncontrolled`]:
/// clone the handle into the table each render; interactions
/// mutate it (and still fire the `on_page_change` / `on_sort` /
/// `on_select` / `on_select_global` callbacks when set — the
/// same contract as `DataGridHandle`). The handle owns the
/// stateful trio — `page`, `sort`, `selected_global` (the
/// **global** index space, see the module docs; the page-local
/// `selected`/`on_select` pair keeps its exact meaning and is
/// derived for rendering exactly as the controlled
/// `selected_global` prop is). When present it wins over the
/// `page` / `sort` / `selected_global` props entirely (see
/// [`DataTable::uncontrolled`]).
///
/// ```rust
/// use plainui::prelude::*;
/// let handle = DataTableHandle::new();
/// handle.set_page(2);
/// handle.set_selected_global(Some(7));
/// assert_eq!(handle.page(), 2);
/// assert_eq!(handle.selected_global(), Some(7));
/// ```
#[derive(Clone, Debug, Default)]
pub struct DataTableHandle(Rc<RefCell<DataTableHandleState>>);

/// Mutable payload behind [`DataTableHandle`].
#[derive(Clone, Debug, Default)]
struct DataTableHandleState {
    page: usize,
    sort: Option<SortState>,
    selected_global: Option<usize>,
}

impl DataTableHandle {
    /// New empty handle (page 0, unsorted, nothing selected).
    #[must_use]
    pub fn new() -> DataTableHandle {
        DataTableHandle::default()
    }

    /// Current page (0-based; clamped to the last page when
    /// rendered, exactly like the controlled prop).
    #[must_use]
    pub fn page(&self) -> usize {
        self.0.borrow().page
    }

    /// Set the current page (0-based).
    pub fn set_page(&self, page: usize) {
        self.0.borrow_mut().page = page;
    }

    /// Current active sort state, if any.
    #[must_use]
    pub fn sort(&self) -> Option<SortState> {
        self.0.borrow().sort
    }

    /// Set the active sort state.
    pub fn set_sort(&self, sort: Option<SortState>) {
        self.0.borrow_mut().sort = sort;
    }

    /// Current selected row by **global** index (into the
    /// globally sorted rows), if any.
    #[must_use]
    pub fn selected_global(&self) -> Option<usize> {
        self.0.borrow().selected_global
    }

    /// Set the selected row by **global** index.
    pub fn set_selected_global(&self, selected_global: Option<usize>) {
        self.0.borrow_mut().selected_global = selected_global;
    }
}

/// Custom body-cell renderer, forwarded to the inner
/// `Table`: `(global_row, column, text, theme)`. Same
/// signature as [`TableCellRenderer`], but `global_row` is
/// the index into the globally sorted row list
/// (`page * page_size + page_local` in sorted order — the
/// `selected_global` space), **not** the page-local index
/// the inner table sees (the offset is added here when
/// forwarding); see [`DataTable::cell_renderer`].
pub type DataTableCellRenderer = TableCellRenderer;

/// Custom whole-row renderer, forwarded to the inner
/// `Table`: `(global_row, row_texts, theme)` with the same
/// global-index contract as [`DataTableCellRenderer`]; see
/// [`DataTable::row_renderer`].
pub type DataTableRowRenderer = TableRowRenderer;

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

/// Reusable datatable configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
/// Styles, motion, effect, and the custom variant apply to the
/// container only; the inner [`Table`] keeps its own defaults
/// (row height / zebra / hover are forwarded explicitly).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataTableConfig {
    /// Uniform row height in logical px.
    pub row_height: Option<f32>,
    /// Rows per page (clamped to at least 1).
    pub page_size: Option<usize>,
    /// Zebra striping on odd rows.
    pub zebra: Option<bool>,
    /// Hover row tint.
    pub hover_rows: Option<bool>,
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

impl DataTableConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> DataTableConfig {
        DataTableConfig {
            row_height: None,
            page_size: None,
            zebra: None,
            hover_rows: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set row_height.
    #[must_use]
    pub const fn row_height(mut self, value: f32) -> DataTableConfig {
        self.row_height = Some(value);
        self
    }

    /// Set page_size.
    #[must_use]
    pub const fn page_size(mut self, value: usize) -> DataTableConfig {
        self.page_size = Some(value);
        self
    }

    /// Set zebra.
    #[must_use]
    pub const fn zebra(mut self, value: bool) -> DataTableConfig {
        self.zebra = Some(value);
        self
    }

    /// Set hover_rows.
    #[must_use]
    pub const fn hover_rows(mut self, value: bool) -> DataTableConfig {
        self.hover_rows = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> DataTableConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> DataTableConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> DataTableConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> DataTableConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> DataTableConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> DataTableConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> DataTableConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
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
    #[allow(clippy::option_option)]
    // tri-state: unset (fall back) / explicitly cleared / global index
    selected_global: Option<Option<usize>>,
    on_select_global: Option<DataTableSelectGlobalHandler>,
    handle: Option<DataTableHandle>,
    cell_renderer: Option<DataTableCellRenderer>,
    row_renderer: Option<DataTableRowRenderer>,
    header_slot: Option<AnyElement>,
    footer_slot: Option<AnyElement>,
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
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for DataTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DataTable")
            .field("columns", &self.columns.len())
            .field("rows", &self.rows.len())
            .field("page", &self.page)
            .field("page_size", &self.page_size)
            .field("uncontrolled", &self.handle.is_some())
            .finish_non_exhaustive()
    }
}

impl DataTable {
    /// New data table over `columns`/`rows` (string cells,
    /// row-major; missing cells render empty). Defaults:
    /// page size 25, page 0, unsorted, zebra + hover on. The
    /// active global/scoped config is applied over the built-in
    /// defaults, so explicit `.config(..)`/builders still win.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        columns: Vec<DataTableColumn>,
        rows: Vec<Vec<String>>,
    ) -> DataTable {
        let mut data_table = DataTable {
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
            handle: None,
            cell_renderer: None,
            row_renderer: None,
            header_slot: None,
            footer_slot: None,
            zebra: true,
            hover_rows: true,
            focus_handle: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Grid,
            ),
        };
        let defaults = crate::config::current().data_table.clone();
        if let Some(v) = defaults.row_height {
            data_table.row_height = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(v) = defaults.page_size {
            data_table.page_size = v.max(1);
        }
        if let Some(v) = defaults.zebra {
            data_table.zebra = v;
        }
        if let Some(v) = defaults.hover_rows {
            data_table.hover_rows = v;
        }
        if let Some(motion) = defaults.motion {
            data_table.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            data_table.effect = Some(*effect);
        }
        data_table.config((*crate::config::current().data_table).clone())
    }

    /// Uncontrolled data table backed by a shared
    /// [`DataTableHandle`] (mirrors [`Self::new`]'s argument
    /// order with the handle inserted after `id`): the handle's
    /// `page` / `sort` / `selected_global` are read each render
    /// and **win over** the controlled [`Self::page`] /
    /// [`Self::sort`] / [`Self::selected_global`] props (those
    /// props are ignored entirely in handle mode, including when
    /// the handle values are unset). Pagination clicks, sortable
    /// header clicks (mouse + semantic Invoke/Select), and row
    /// selections (mouse, keyboard, semantic Select — via the
    /// inner `Table`) write through the handle first and still
    /// fire `on_page_change` / `on_sort` / `on_select` /
    /// `on_select_global` when set (either alone suffices;
    /// handler order stays local-then-global). Global/scoped
    /// config defaults are applied exactly as in [`Self::new`].
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        handle: DataTableHandle,
        columns: Vec<DataTableColumn>,
        rows: Vec<Vec<String>>,
    ) -> DataTable {
        DataTable {
            handle: Some(handle),
            ..DataTable::new(id, columns, rows)
        }
    }

    /// Shared uncontrolled handle (see [`Self::uncontrolled`]):
    /// when present, the handle's page/sort/global selection win
    /// over the controlled props.
    #[must_use]
    pub fn handle(mut self, handle: DataTableHandle) -> DataTable {
        self.handle = Some(handle);
        self
    }

    /// Rows per page (default 25; clamped to at least 1).
    #[must_use]
    pub fn page_size(mut self, page_size: usize) -> DataTable {
        self.page_size = page_size.max(1);
        self
    }

    /// Controlled current page (0-based; clamped to the last
    /// page when rendered). Ignored entirely in uncontrolled
    /// handle mode ([`Self::uncontrolled`]: the handle wins).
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
    /// applied to all rows before paging when set). Ignored
    /// entirely in uncontrolled handle mode
    /// ([`Self::uncontrolled`]: the handle wins).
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
    /// Ignored entirely in uncontrolled handle mode
    /// ([`Self::uncontrolled`]/[`Self::handle`]: the handle's
    /// global selection drives rendering, mapped into the
    /// current page exactly like the controlled global prop).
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
    /// as before. Ignored entirely in uncontrolled handle mode
    /// ([`Self::uncontrolled`]: the handle's
    /// `selected_global` wins).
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

    /// Custom body-cell renderer, forwarded to the inner
    /// `Table`. Signature:
    /// `|row_ix, col_ix, text, theme| -> AnyElement` (same
    /// contract as [`Table::cell_renderer`]), except
    /// `row_ix` is the **global** index into the globally
    /// sorted row list (`page * page_size + page_local` in
    /// sorted order — the [`Self::selected_global`] space;
    /// the page offset is added when forwarding). The
    /// pre-sort input index cannot be reported (sorting
    /// reorders the rows before paging).
    #[must_use]
    pub fn cell_renderer(
        mut self,
        renderer: impl Fn(usize, usize, &str, &Theme) -> AnyElement + 'static,
    ) -> DataTable {
        self.cell_renderer = Some(Rc::new(renderer));
        self
    }

    /// Custom whole-row renderer, forwarded to the inner
    /// `Table`. Signature:
    /// `|row_ix, row_texts, theme| -> AnyElement` with the
    /// same global-index contract as
    /// [`Self::cell_renderer`]. Takes precedence over
    /// `cell_renderer`. The inner table still supplies the
    /// row container (selection tint/click) and the single
    /// per-row `GridRow` semantic node, so semantic
    /// `Select`/`Invoke`/`AddToSelection` and
    /// `selected_global` rendering keep working; per-cell
    /// `GridCell` nodes are not emitted for such rows (see
    /// [`Table::row_renderer`]). This fits the composition
    /// cleanly because the row interior is the only part
    /// the renderer replaces — no row construction moves
    /// into this file.
    #[must_use]
    pub fn row_renderer(
        mut self,
        renderer: impl Fn(usize, &[String], &Theme) -> AnyElement + 'static,
    ) -> DataTable {
        self.row_renderer = Some(Rc::new(renderer));
        self
    }

    /// Header slot: an owner element rendered above the
    /// sortable header row (additive — the clickable
    /// labelled header still renders below it). Last call
    /// wins.
    #[must_use]
    pub fn header_slot(mut self, element: impl IntoElement) -> DataTable {
        self.header_slot = Some(element.into_any_element());
        self
    }

    /// Footer slot: an owner element rendered below the
    /// pagination footer (additive strip; rendered even
    /// when there are no pages and hence no pagination).
    /// Last call wins.
    #[must_use]
    pub fn footer_slot(mut self, element: impl IntoElement) -> DataTable {
        self.footer_slot = Some(element.into_any_element());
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
    /// passthrough to the inner `Table`, page-local —
    /// arrow/Page/Home/End steps are reported local-then-
    /// global like clicks). Without a handle there is no
    /// tab stop or key navigation on the grid (mouse and
    /// semantic `Select` still work); header sorting has
    /// no keyboard shortcut (mouse/semantic `Invoke` on
    /// the header cell), and the `Pagination` buttons keep
    /// their own tab stops.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> DataTable {
        self.focus_handle = Some(handle);
        self
    }

    /// Apply a reusable [`DataTableConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: DataTableConfig) -> DataTable {
        if let Some(v) = config.row_height {
            self.row_height = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(v) = config.page_size {
            self.page_size = v.max(1);
        }
        if let Some(v) = config.zebra {
            self.zebra = v;
        }
        if let Some(v) = config.hover_rows {
            self.hover_rows = v;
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

    #[allow(clippy::too_many_lines)] // header/row assembly + selection wiring in one pass
    fn into_element(mut self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();

        // Uncontrolled precedence: a present handle owns
        // page/sort/selected_global and wins over those props
        // entirely (including when its values are unset).
        let handle = self.handle.clone();
        let effective_sort: Option<SortState> = match &handle {
            Some(handle) => handle.sort(),
            None => self.sort,
        };
        let effective_page: usize = match &handle {
            Some(handle) => handle.page(),
            None => self.page,
        };
        let effective_selected_global: Option<Option<usize>> = match &handle {
            Some(handle) => Some(handle.selected_global()),
            None => self.selected_global,
        };

        // Global sort first, then page slice (controlled:
        // rows only reorder when the owner echoes `sort` back;
        // in handle mode the handle's sort is applied directly).
        let mut sorted_rows = self.rows.clone();
        if let Some(state) = effective_sort
            && let Some(column) = state.column
        {
            sort_rows(&mut sorted_rows, column, state.direction);
        }
        let page_size = self.page_size.max(1);
        let total_pages = data_table_page_count(sorted_rows.len(), page_size);
        let current_page = if total_pages == 0 {
            0
        } else {
            effective_page.min(total_pages - 1)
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
        let sort = effective_sort;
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
                    Arc::new(ElementId::NamedChild(
                        Arc::new(comp_id.clone()),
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
                .cursor(
                    if column.sortable && (on_sort.is_some() || handle.is_some()) {
                        CursorStyle::PointingHand
                    } else {
                        CursorStyle::Arrow
                    },
                )
                .child(label.clone());
            cell = match column.align {
                GridAlign::Start => cell.justify_start(),
                GridAlign::Center => cell.justify_center(),
                GridAlign::End => cell.justify_end(),
            };
            if column.sortable && (on_sort.is_some() || handle.is_some()) {
                let handler = on_sort.clone();
                let cell_handle = handle.clone();
                let next = data_table_next_sort(sort, column_ix);
                cell = cell.on_click(move |_event, window, cx| {
                    // Write through the handle first, then fire
                    // the callback when set.
                    if let Some(handle) = &cell_handle {
                        handle.set_sort(next);
                    }
                    if let Some(handler) = &handler {
                        handler(next, window, cx);
                    }
                });
            }
            let mut cell_info = crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::GridCell,
            );
            cell_info.name = Some(label.into());
            cell_info.grid_row = Some(-1);
            cell_info.grid_column = Some(i32::try_from(column_ix).unwrap_or(i32::MAX));
            cell_info.grid_row_span = Some(1);
            cell_info.grid_column_span = Some(1);
            // Own semantic surface: a sortable header cell
            // with a registered sort handler also answers
            // semantic Invoke/Select exactly like a click
            // (reports the next sort state). Header cells
            // carry no GridRow node, so this cannot
            // duplicate the inner Table's per-row GridRow.
            if column.sortable && (on_sort.is_some() || handle.is_some()) {
                let handler = on_sort.clone();
                let header_handle = handle.clone();
                let next = data_table_next_sort(sort, column_ix);
                let header_handler: SemanticActionHandler =
                    Rc::new(move |action, _bounds, window, cx| match action {
                        SemanticAction::Invoke | SemanticAction::Select => {
                            // Write through the handle first,
                            // then fire the callback when set.
                            if let Some(handle) = &header_handle {
                                handle.set_sort(next);
                            }
                            if let Some(handler) = &handler {
                                handler(next, window, cx);
                            }
                            Ok(())
                        }
                        _ => Err(ActionError::Unsupported),
                    });
                header = header.child(crate::accessibility::wrap_accessible_with_actions(
                    cell.into_any_element(),
                    cell_info,
                    None,
                    header_handler,
                ));
            } else {
                header = header.child(crate::accessibility::wrap_accessible(
                    cell.into_any_element(),
                    cell_info,
                    None,
                ));
            }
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
        // In handle mode `effective_selected_global` is
        // `Some(handle.selected_global())`, so the handle wins
        // over both props entirely (its `None` clears), with the
        // mapping/global index contract unchanged.
        let effective_selected = match effective_selected_global {
            Some(Some(global)) if global >= start && global < end => Some(global - start),
            Some(_) => None,
            None => self.selected,
        };
        let mut table = Table::new((comp_id.clone(), "table"), table_columns, page_rows)
            .row_height(self.row_height)
            .zebra(self.zebra)
            .hover_rows(self.hover_rows)
            .selected(effective_selected);
        if self.on_select.is_some() || self.on_select_global.is_some() || handle.is_some() {
            let local_handler = self.on_select.clone();
            let global_handler = self.on_select_global.clone();
            let sel_handle = handle.clone();
            let base = start;
            table = table.on_select(move |row, window, cx| {
                // Handle write-through first (global index,
                // exactly the space `on_select_global` reports);
                // handler order stays local-then-global. This
                // closure is also what the inner Table's
                // keyboard and semantic Select paths funnel
                // through, so all selection inputs write back.
                if let Some(handle) = &sel_handle {
                    handle.set_selected_global(Some(base + row));
                }
                if let Some(handler) = &local_handler {
                    handler(row, window, cx);
                }
                if let Some(handler) = &global_handler {
                    handler(base + row, window, cx);
                }
            });
        }
        // Forward custom renderers, translating the inner
        // table's page-local row index into the global
        // (globally sorted) index this component's
        // renderer contract promises (`start` is this
        // page's offset into the sorted rows, the same
        // base the global selection handler above uses).
        // The inner table keeps `row_semantics` at its
        // default (`true`): it remains the sole emitter of
        // per-row GridRow nodes + semantic actions, so
        // rows rendered here carry exactly one GridRow.
        if let Some(renderer) = &self.cell_renderer {
            let renderer = renderer.clone();
            let base = start;
            table = table.cell_renderer(move |row_ix, col_ix, text, theme| {
                renderer(base + row_ix, col_ix, text, theme)
            });
        }
        if let Some(renderer) = &self.row_renderer {
            let renderer = renderer.clone();
            let base = start;
            table = table.row_renderer(move |row_ix, row_texts, theme| {
                renderer(base + row_ix, row_texts, theme)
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
            .min_h(px(0.0));
        if let Some(slot) = self.header_slot.take() {
            column = column.child(slot);
        }
        column = column.child(header).child(body);

        // Footer: shared Pagination control (0-based pages).
        if total_pages > 0 {
            let mut pagination =
                Pagination::new(total_pages, current_page).id((comp_id.clone(), "pagination"));
            if let Some(theme) = &self.theme {
                pagination = pagination.theme(theme.clone());
            }
            if self.on_page_change.is_some() || handle.is_some() {
                let handler = self.on_page_change.clone();
                let page_handle = handle.clone();
                pagination = pagination.on_change(move |page, window, cx| {
                    // Write through the handle first, then fire
                    // the callback when set.
                    if let Some(handle) = &page_handle {
                        handle.set_page(page);
                    }
                    if let Some(handler) = &handler {
                        handler(page, window, cx);
                    }
                });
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
        // Footer slot below the pagination (also when
        // there are no pages and hence no pagination).
        if let Some(slot) = self.footer_slot.take() {
            column = column.child(slot);
        }

        let element = self
            .styles
            .apply_all(column, &theme, false)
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

impl crate::accessibility::ComponentAccessibilityConfig for DataTableConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for DataTableConfig {
    fn merged(self, other: DataTableConfig) -> DataTableConfig {
        DataTableConfig {
            row_height: other.row_height.or(self.row_height),
            page_size: other.page_size.or(self.page_size),
            zebra: other.zebra.or(self.zebra),
            hover_rows: other.hover_rows.or(self.hover_rows),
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
