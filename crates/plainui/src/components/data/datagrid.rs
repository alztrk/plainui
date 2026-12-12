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
//!
//! Opt-in extras (all off by default; the default rendering is
//! unchanged):
//! - Column resize ([`DataGrid::resizable`]): right-edge drag
//!   handles in the header adjust per-column widths, which live
//!   in GPUI element state keyed by the grid id
//!   (`Window::with_element_state`, see `DataGridElement`)
//!   and persist across frames until the element unmounts.
//!   Columns fall back to their builder `width` until first
//!   dragged; drags respect [`GRID_MIN_COLUMN_WIDTH`] (no
//!   per-column minimum exists on [`DataColumn`]).
//! - Multi-sort ([`DataGrid::multi_sort`] +
//!   [`DataGrid::on_multi_sort`]): Shift+click on a sortable
//!   header adds/toggles a secondary sort key, reported as
//!   the full secondary list; the primary key keeps flowing
//!   through `on_sort` unchanged. [`sort_rows_multi`] applies
//!   a full ordered key list owner-side.
//! - Keyboard sort cursor: when the grid is a tab stop and
//!   has a sort sink (`on_sort`, `on_multi_sort`, or the
//!   uncontrolled handle), Left/Right move a sort cursor
//!   over the sortable columns in display order (wrapping
//!   at both ends) and Enter/Space sorts by the focused
//!   column with header-click semantics (uncontrolled
//!   handle write + `on_sort`). The cursor lives in the
//!   same element state and the focused header shows an
//!   inset focus ring; it starts unset, the first
//!   Left/Right lands on the first sortable column, and a
//!   bare Enter/Space falls back to that column too.
//! - Cell editing ([`DataGrid::edit_renderer`] +
//!   [`DataGrid::on_cell_edit`]): double-clicking a cell
//!   swaps it for the owner's editor element (the owner owns
//!   the `TextInputState` entity store keyed by `(row, col)`;
//!   the grid never constructs entities). By default the
//!   editor wires Enter/blur to the commit closure it is
//!   handed and Escape to the cancel closure — the grid
//!   only renders the editor and clears the editing cell
//!   on either.
//! - Grid-level edit keys ([`DataGrid::edit_keys_enabled`] +
//!   [`DataGrid::on_edit_key`], both off/absent by default):
//!   opt-in lifecycle handling for owner editors whose keys
//!   reach the grid's own key handler. The grid cannot read
//!   an owner entity's text, so when enabled and an editor
//!   is active, the grid intercepts Enter/Escape, stops
//!   propagation, and invokes the `on_edit_key` callback
//!   with ([`GridEditKey`], original row, column, commit
//!   closure, cancel closure, window, cx); the owner reads
//!   its entity text there and calls `commit(text)` (Enter)
//!   or `cancel()` (Escape). Those closures are the same
//!   ones handed to `edit_renderer`, additionally restoring
//!   the grid's [`DataGrid::focus_handle`] (when set) after
//!   commit/cancel. Honest limits: interception only
//!   happens for keys that reach the grid handler — an
//!   inline editor is inside the grid subtree and bubbles
//!   there, but an editor hosted outside it (popover/
//!   overlay sibling subtree) never reaches the handler,
//!   and owners must keep wiring the editor's own keys;
//!   with `edit_keys_enabled(false)` (default) the grid
//!   interprets neither key while editing, exactly as
//!   before.
//! - Column reorder ([`DataGrid::reorderable`] +
//!   [`DataGrid::on_reorder`]): dragging a header cell
//!   horizontally (same GPUI drag + pointer-capture
//!   mechanics as resize) moves the column; the display
//!   order lives in the same element state as the widths
//!   and persists for the element's lifetime. On drop the
//!   grid reports the new order (a permutation of the
//!   original column indices, in display order) through
//!   `on_reorder`. Sort keys, the cell renderer, and the
//!   editor keep receiving **original** column indices;
//!   only the visual order and the accessibility
//!   `grid_column` follow the display position. A plain
//!   header click still sorts (a completed drag suppresses
//!   the click that ends it). Off by default.
//! - Filtering ([`DataGrid::filter_text`]): a controlled,
//!   view-side prop only (no callback — the caller owns the
//!   search input, typically a `TextInputState` it filters
//!   with; this grid never constructs entities). When set
//!   to a non-empty string, only rows with a
//!   case-insensitive substring match in any cell render.
//!   Selection indices (`selected`, `multi_selected`,
//!   `on_select`, `on_multi_select`, and keyboard
//!   navigation) refer to **filtered positions** in this
//!   view; the cell renderer, cell editor, and
//!   `on_cell_edit` keep receiving indices into the
//!   `rows` slice given to [`DataGrid::new`] so an owner
//!   applying an edit never writes to the wrong underlying
//!   row while a filter is active.
//!
//! - Grouping ([`DataGrid::group_by`]): opt-in
//!   (`None` by default = exactly the historical
//!   behaviour). When set to a column index, a group
//!   header row (`<key> (<count>)`) is interleaved before
//!   each run of consecutive filtered rows whose value in
//!   that column changes (run-length grouping in the
//!   current sort/filter order; the key is the cell text,
//!   missing/empty cells group under `(blank)`). The
//!   count is the number of data rows in that run.
//!
//!   **Index contract (grouping on).** The rendered
//!   `uniform_list` iterates *entries* (group headers +
//!   data rows, see [`DataGridViewEntry`] /
//!   [`data_grid_view_entries`]), but every owner- and
//!   interaction-facing index keeps referring to **data
//!   rows only**, never to entry positions:
//!   - `selected` / `multi_selected` props, `on_select` /
//!     `on_multi_select` reports, and Shift+click ranges
//!     are data-row indices in the *filtered* view
//!     (`0..filtered_len`, the same space as without
//!     grouping; ranges span data rows only);
//!   - keyboard navigation (arrows/PageUp/PageDown/
//!     Home/End/Ctrl+Space) steps over data indices, so
//!     it *skips* group headers by construction — a
//!     header is never the current row;
//!   - accessibility `grid_row`, semantic `Select` /
//!     `AddToSelection` / `RemoveFromSelection`, and
//!     mouse clicks all operate on the data row; group
//!     headers carry no selection, no click/focus/tab
//!     handling, and no grid-row semantics (they expose
//!     a plain static-text node named `<key> (<count>)`);
//!   - `cell_renderer` / `edit_renderer` / `on_cell_edit`
//!     keep receiving *original* (unfiltered) row
//!     indices (see Filtering above); the explicit maps
//!     are: original row -> filtered position /
//!     `view_map` in code (`view_map[data_ix] ==
//!     original_ix`), filtered position -> rendered
//!     entry via [`data_grid_view_entries`].
//!     One exception is external by necessity: an owner
//!     supplied [`DataGrid::scroll_handle`]'s
//!     `scroll_to_item(entry_ix)` still counts *rendered
//!     entries* (group headers included) while grouping is
//!     on, because GPUI's deferred-scroll index is opaque
//!     to the grid; translate via
//!     [`data_grid_view_entries`] first. Group headers are
//!     exactly `row_height` tall, preserving the uniform
//!     item height `uniform_list` requires.
//!
//!   **Collapsed groups ([`DataGrid::collapsed_groups`]).**
//!   Controlled, owner-owned (`Vec<String>` of group keys,
//!   raw cell text; an empty/missing key is `""`, and
//!   `"(blank)"` is also accepted for it — see
//!   [`data_grid_group_is_collapsed`]). A collapsed run
//!   still renders its header `<key> (<count>)` with the
//!   **full** run count (hidden rows included) but marked
//!   `▸ ` prefixed (expanded headers keep the historical
//!   unprefixed label); its data rows are removed from
//!   the entries ([`data_grid_view_entries_collapsed`]).
//!   **Index space changes while any group is collapsed:**
//!   selection/keyboard/semantic/click indices refer to
//!   **visible** data rows only (filtered rows minus
//!   collapsed runs, renumbered `0..visible_len`); the
//!   visible->original map is [`data_grid_view_map`]
//!   (`view_map[visible_ix] == original_ix`, the same map
//!   `cell_renderer`/`edit_renderer`/`on_cell_edit`
//!   resolve through internally). With an empty collapsed
//!   list the space is exactly the historical filtered
//!   space above. There is deliberately no grid-level
//!   toggle affordance or callback: headers stay inert
//!   (see above) and the owner drives `collapsed_groups`
//!   from its own UI. Owners holding selection in original
//!   indices across a collapse/expand/filter/sort change
//!   translate with [`data_grid_view_map`] /
//!   [`data_grid_visible_index_of_row_id`].
//! - Frozen columns ([`DataGrid::frozen_columns`]):
//!   opt-in (`0` by default = off). When > 0, the first
//!   N columns **in display order** (i.e. after any
//!   [`DataGrid::reorderable`] permutation) stay pinned
//!   on the left while the remainder scrolls
//!   horizontally under the existing `overflow_x`
//!   scroller; header cells pin identically. The body
//!   splits into two `uniform_list`s (pinned pane +
//!   scrolling pane) that share one
//!   `UniformListScrollHandle` (owner-supplied, or an
//!   internal one when frozen and none is supplied):
//!   GPUI's handle state holds a single shared scroll
//!   offset cell, so both panes compute the same visible
//!   entry range and cannot drift (same item count and
//!   item height; the deferred-scroll request is taken
//!   once by whichever pane prepaints first and is
//!   observed by the other through the shared offset).
//!   Row backgrounds/selection, click and double-click
//!   edit behaviour are applied identically in both
//!   panes. Accessibility: in frozen mode the pinned
//!   pane owns the per-row `GridRow` node and its
//!   semantic actions (one per data row, never
//!   duplicated); the scrolling pane's rows are plain
//!   containers whose cells still carry correct
//!   `GridCell` nodes/`grid_column` indices. Clamped to
//!   the column count; `N == column_count` pins
//!   everything (the scrolling pane is empty-width).
//! - Frozen rows ([`DataGrid::frozen_rows`]): opt-in (`0`
//!   by default = off). When > 0, the first N **data**
//!   rows stay pinned in a fixed-height strip under the
//!   header (rendered from the same per-entry factory in
//!   fixed-height lists without a scroll handle) while
//!   the body `uniform_list` starts after them.
//!   Unlike collapsed groups this does **not** renumber
//!   anything: data indices, selection, keyboard
//!   navigation, and a11y `grid_row` keep counting pinned
//!   rows exactly as before. Clamped to the visible data
//!   count. **Grouping interaction:** frozen rows compose
//!   with [`DataGrid::group_by`] at the *entry* level
//!   ([`data_grid_split_frozen_entries`]): the pinned
//!   segment is the entry prefix covering the first N
//!   visible data rows, including any group header that
//!   starts inside that prefix. A group run straddling
//!   the split keeps its header in the pinned segment
//!   only — the body's continuation rows render without
//!   repeating the header (the header's count still
//!   reports the full run). A collapsed header with no
//!   visible rows in the prefix likewise stays with
//!   whichever segment its position falls in. External
//!   scroll-handle indices also shift: with frozen rows
//!   on, an owner `scroll_to_item(entry_ix)` counts
//!   body-list entries only (entry 0 = the first body
//!   entry after the pinned prefix), because the pinned
//!   strip is outside the tracked list.
//! - Stable row identity ([`DataGrid::row_ids`]): opt-in
//!   (`None` by default). A `Vec<String>` parallel to the
//!   **original** (pre-filter) rows of [`DataGrid::new`];
//!   a length mismatch is ignored entirely (treated as
//!   absent). The grid uses a valid id only as the a11y
//!   `GridRow` node name for its row (cell names and group
//!   headers are unchanged). Identity across sort/filter/
//!   collapse changes stays owner-side (selection props
//!   are owner-owned indices), mapped with the pure
//!   helpers [`data_grid_index_of_row_id`] (id -> original
//!   index), [`data_grid_row_id_at`] (original -> id), and
//!   [`data_grid_visible_index_of_row_id`] (id -> current
//!   visible index via [`data_grid_view_map`]); there is
//!   deliberately no `scroll_to_row_id` — builders are
//!   stateless and the scroll handle is owner-owned, so
//!   translate id -> visible index -> entry index and
//!   call `scroll_to_item` owner-side.
//!
//! - Uncontrolled mode ([`DataGrid::uncontrolled`] +
//!   [`DataGridHandle`]): the handle owns the stateful
//!   selection/sort trio — `selected`, `multi_selected`,
//!   and `sort` — in the same visible/filtered index
//!   space as the controlled props. When a handle is
//!   present it **wins over** the [`DataGrid::selected`] /
//!   [`DataGrid::multi_selected`] / [`DataGrid::sort`]
//!   props entirely (even an unset/`None` handle value
//!   wins over a set prop; the props are ignored in
//!   handle mode). Interactions (row/corner clicks,
//!   keyboard, semantic actions, sortable-header clicks)
//!   write through the handle **and** still fire the
//!   `on_select` / `on_multi_select` / `on_sort`
//!   callbacks when set, so owners can observe or veto
//!   by re-driving the handle. Multi-sort secondary keys
//!   are deliberately not handle state (they stay
//!   controlled via [`DataGrid::multi_sort`]). Helpers
//!   [`DataGridHandle::selected_row_id`] /
//!   [`DataGridHandle::select_row_id`] bridge the
//!   handle's visible indices and stable row ids (see
//!   [`DataGrid::row_ids`]); they take a `view_map` from
//!   [`data_grid_view_map`] because a visible index
//!   cannot be resolved to an original row/id without
//!   the current filter/collapse view. The editing cell
//!   is not handle state either: runtime edit state
//!   stores the **original** row index (the `row_ids`
//!   index space), which is exactly what
//!   `edit_renderer` / `on_cell_edit` / `on_edit_key`
//!   report, so id-aware editing maps through that
//!   original index owner-side.
//! - Configuration ([`DataGridConfig`]): reusable typed
//!   defaults (styles, motion + trigger, boxed effect,
//!   accessibility, custom variant, plus the scalar
//!   builder-backed preferences `row_height`,
//!   `frozen_columns`, `frozen_rows`, `group_by`).
//!   Precedence: built-in defaults -> the global
//!   `crate::config::current().data_grid` (applied in
//!   [`DataGrid::new`]) -> explicit `.config(..)` ->
//!   instance builders chained afterwards (later wins).
//!   `group_by` in the config is `Option<usize>` with
//!   *set-wins* semantics: `Some(column)` applies
//!   grouping by that column and `None` leaves the
//!   current value untouched (a config therefore cannot
//!   clear grouping — clear it explicitly with the
//!   instance builder `.group_by(None)` after applying
//!   the config). Constructor arguments (`columns`,
//!   `rows`) are never touched by config.
//!
//! Cell-editing keys are owner-contract by default:
//! while an editor from [`DataGrid::edit_renderer`] is
//! showing and [`DataGrid::edit_keys_enabled`] is off,
//! the grid deliberately does not interpret Enter or
//! Escape (its own key handler ignores both and never
//! stops propagation) — the editor wires Enter/blur to
//! the commit closure and Escape to the cancel closure
//! it was handed. Double-clicking row area outside any
//! cell is therefore a no-op for editing (it may still
//! select the row).

use crate::semantic::SemanticColor;
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, Context, CursorStyle, DragMoveEvent, Element as GpuiElement,
    ElementId, FocusHandle, GlobalElementId, InspectorElementId, InteractiveElement, IntoElement,
    KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Render,
    StatefulInteractiveElement, Styled, UniformListScrollHandle, Window, div, px, uniform_list,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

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
#[allow(clippy::ptr_arg)] // public helper: callers own the `Vec` of rows
pub fn sort_rows(rows: &mut Vec<Vec<String>>, column: usize, direction: SortDirection) {
    rows.sort_by(|a, b| {
        let left = a.get(column).map_or("", String::as_str);
        let right = b.get(column).map_or("", String::as_str);
        match direction {
            SortDirection::Ascending => left.cmp(right),
            SortDirection::Descending => right.cmp(left),
        }
    });
}

/// Minimum column width (logical px) enforced while drag-resizing.
/// [`DataColumn`] carries no per-column minimum, so one floor
/// applies to every column — except that a column whose builder
/// width is below the floor keeps that smaller width as its
/// floor (dragging never grows a column past its start width
/// just by touching the handle).
pub const GRID_MIN_COLUMN_WIDTH: f32 = 40.0;

/// Sort string rows by an ordered multi-key list (primary key
/// first): each key breaks ties left by the previous ones.
/// Stable (rows equal on every key keep input order). An
/// empty key list leaves `rows` untouched. Missing cells sort
/// as empty, exactly like [`sort_rows`].
#[allow(clippy::ptr_arg)] // public helper: callers own the `Vec` of rows
pub fn sort_rows_multi(rows: &mut Vec<Vec<String>>, keys: &[(usize, SortDirection)]) {
    if keys.is_empty() {
        return;
    }
    rows.sort_by(|a, b| {
        for &(column, direction) in keys {
            let left = a.get(column).map_or("", String::as_str);
            let right = b.get(column).map_or("", String::as_str);
            let ordering = match direction {
                SortDirection::Ascending => left.cmp(right),
                SortDirection::Descending => right.cmp(left),
            };
            if ordering != std::cmp::Ordering::Equal {
                return ordering;
            }
        }
        std::cmp::Ordering::Equal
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

/// Multi-sort handler receiving the new secondary key list
/// (ordered; `(column, direction)` pairs, primary excluded).
/// Fired by Shift+click on a sortable header when the new
/// list differs from the controlled `multi_sort` prop.
pub type GridMultiSortHandler =
    Rc<dyn Fn(Vec<(usize, SortDirection)>, &mut Window, &mut App) + 'static>;

/// Cell-edit commit handler: `(row, column, new text, window, cx)`.
pub type GridCellEditHandler = Rc<dyn Fn(usize, usize, String, &mut Window, &mut App) + 'static>;

/// Commit closure handed to an [`crate::components::data::datagrid::DataGrid::edit_renderer`]
/// editor: commit the edited text (fires
/// [`DataGrid::on_cell_edit`] and exits edit mode).
pub type GridEditCommit = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;

/// Cancel closure handed to an editor: exit edit mode without
/// reporting a value (the editor's Escape contract).
pub type GridEditCancel = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// A key the grid intercepts while an owner editor is active
/// (see [`DataGrid::on_edit_key`]). Reported to the callback
/// — the grid never acts on the editor's text itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GridEditKey {
    /// Enter: the owner should commit (read its entity
    /// text and pass it to the commit closure).
    Enter,
    /// Escape: the owner should cancel (invoke the cancel
    /// closure).
    Escape,
}

/// Grid-level edit-key handler (see [`DataGrid::on_edit_key`]):
/// `(key, original row, column, commit, cancel, window, cx)`.
/// Row/column are **original** (unfiltered) indices, matching
/// [`DataGrid::edit_renderer`] / [`DataGrid::on_cell_edit`].
/// The owner reads its current editor text (the grid cannot
/// reach an owner entity) and invokes `commit(text)` for
/// [`GridEditKey::Enter`] or `cancel()` for
/// [`GridEditKey::Escape`].
pub type GridEditKeyHandler = Rc<
    dyn Fn(GridEditKey, usize, usize, GridEditCommit, GridEditCancel, &mut Window, &mut App)
        + 'static,
>;

/// Column-reorder handler receiving the new column order
/// as a permutation of the original column indices in
/// display order (see [`DataGrid::reorderable`]).
pub type GridReorderHandler = Rc<dyn Fn(Vec<usize>, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`DataGrid::uncontrolled`]:
/// clone the handle into the grid each render; interactions
/// mutate it (and still fire the `on_select` /
/// `on_multi_select` / `on_sort` callbacks when set — the
/// same contract as `TabsHandle` / `CarouselHandle`).
///
/// The handle owns the stateful trio — `selected`,
/// `multi_selected`, `sort` — in the grid's current
/// **visible** index space (filtered positions, renumbered
/// over visible rows only while groups are collapsed; see
/// the module docs). When present it wins over the
/// controlled props entirely (see [`DataGrid::uncontrolled`]).
///
/// ```rust
/// use plainui::prelude::*;
/// let handle = DataGridHandle::new();
/// handle.set_selected(Some(2));
/// assert_eq!(handle.selected(), Some(2));
/// ```
#[derive(Clone, Debug, Default)]
pub struct DataGridHandle(Rc<RefCell<DataGridHandleState>>);

/// Mutable payload behind [`DataGridHandle`].
#[derive(Clone, Debug, Default)]
struct DataGridHandleState {
    selected: Option<usize>,
    multi_selected: Vec<usize>,
    sort: Option<SortState>,
}

impl DataGridHandle {
    /// New empty handle (nothing selected, no sort).
    #[must_use]
    pub fn new() -> DataGridHandle {
        DataGridHandle::default()
    }

    /// Current primary selected row (current visible index).
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        self.0.borrow().selected
    }

    /// Set the primary selected row (current visible index).
    pub fn set_selected(&self, selected: Option<usize>) {
        self.0.borrow_mut().selected = selected;
    }

    /// Current multi-selected rows (sorted, deduplicated).
    #[must_use]
    pub fn multi_selected(&self) -> Vec<usize> {
        self.0.borrow().multi_selected.clone()
    }

    /// Set multi-selected rows (stored sorted/deduplicated,
    /// matching the order `on_multi_select` reports).
    pub fn set_multi_selected(&self, selected: Vec<usize>) {
        let mut selected = selected;
        selected.sort_unstable();
        selected.dedup();
        self.0.borrow_mut().multi_selected = selected;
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

    /// Stable id of the currently selected row: resolves the
    /// handle's visible selection through `view_map`
    /// ([`data_grid_view_map`]: visible index -> original
    /// index) into the original-parallel `row_ids` list
    /// (see [`DataGrid::row_ids`]). `None` when nothing is
    /// selected, the selection is outside the current view,
    /// or `row_ids` has no entry for that row. A `view_map`
    /// is required because a visible index cannot be
    /// resolved against the pre-filter rows without the
    /// current filter/collapse view.
    #[must_use]
    pub fn selected_row_id(&self, row_ids: &[String], view_map: &[usize]) -> Option<String> {
        let visible_ix = self.selected()?;
        let original_ix = *view_map.get(visible_ix)?;
        row_ids.get(original_ix).cloned()
    }

    /// Select the row with stable id `id` (primary selection
    /// only; `multi_selected` is left untouched), resolving
    /// through `row_ids` (original-parallel) and `view_map`
    /// ([`data_grid_view_map`]) via
    /// [`data_grid_visible_index_of_row_id`]. Returns `true`
    /// when the id was found **and is currently visible**;
    /// `false` (selection unchanged) when the id is unknown
    /// or its row is filtered out / inside a collapsed
    /// group.
    #[must_use]
    pub fn select_row_id(&self, row_ids: &[String], view_map: &[usize], id: &str) -> bool {
        match data_grid_visible_index_of_row_id(row_ids, view_map, id) {
            Some(visible_ix) => {
                self.set_selected(Some(visible_ix));
                true
            }
            None => false,
        }
    }
}

/// Reusable data-grid configuration (static data only;
/// callbacks, rows/columns, and runtime state stay on the
/// builder). Apply with `.config(..)`: only set fields are
/// applied, later builders override the config. `[components.
/// data_grid]` in the global config uses this type.
///
/// `group_by` semantics: `Some(column)` is *set-wins* — it
/// applies grouping by `column`; `None` leaves the current
/// value untouched. A config therefore cannot clear
/// grouping once set; clear explicitly with the instance
/// builder `.group_by(None)` after `.config(..)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DataGridConfig {
    /// Uniform row height in logical px.
    pub row_height: Option<f32>,
    /// Pinned display columns (see [`DataGrid::frozen_columns`]).
    pub frozen_columns: Option<usize>,
    /// Pinned data rows (see [`DataGrid::frozen_rows`]).
    pub frozen_rows: Option<usize>,
    /// Grouping column, set-wins (see type docs).
    pub group_by: Option<usize>,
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

impl DataGridConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> DataGridConfig {
        DataGridConfig {
            row_height: None,
            frozen_columns: None,
            frozen_rows: None,
            group_by: None,
            styles: StyleProps::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set uniform row height in logical px (sanitized when applied).
    #[must_use]
    pub const fn row_height(mut self, height: f32) -> DataGridConfig {
        self.row_height = Some(height);
        self
    }

    /// Pin the first `count` display columns.
    #[must_use]
    pub const fn frozen_columns(mut self, count: usize) -> DataGridConfig {
        self.frozen_columns = Some(count);
        self
    }

    /// Pin the first `count` data rows.
    #[must_use]
    pub const fn frozen_rows(mut self, count: usize) -> DataGridConfig {
        self.frozen_rows = Some(count);
        self
    }

    /// Group by `column` (set-wins; see type docs).
    #[must_use]
    pub const fn group_by(mut self, column: usize) -> DataGridConfig {
        self.group_by = Some(column);
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> DataGridConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> DataGridConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> DataGridConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> DataGridConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> DataGridConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> DataGridConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> DataGridConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Whether `row` matches an already-lowercased,
/// already-trimmed filter needle (case-insensitive
/// substring in any cell). An empty needle matches
/// every row.
#[must_use]
pub fn data_grid_row_matches(row: &[String], needle_lower: &str) -> bool {
    needle_lower.is_empty()
        || row
            .iter()
            .any(|cell| cell.to_lowercase().contains(needle_lower))
}

/// Indices (into `rows`) of the rows kept by `filter`:
/// `None`/empty/whitespace-only keeps every row,
/// otherwise rows matching [`data_grid_row_matches`].
/// This is the view map the grid renders through
/// [`DataGrid::filter_text`]; owners may use it
/// owner-side for the same view.
#[must_use]
pub fn data_grid_filter_indices(rows: &[Vec<String>], filter: Option<&str>) -> Vec<usize> {
    let needle = filter.map_or("", str::trim).to_lowercase();
    rows.iter()
        .enumerate()
        .filter_map(|(ix, row)| {
            if data_grid_row_matches(row, &needle) {
                Some(ix)
            } else {
                None
            }
        })
        .collect()
}

/// One rendered entry of the grid body when grouping is
/// contemplated: either a data row or a group header.
/// See the module docs for the index contract — owner-
/// and interaction-facing indices always use the
/// [`DataGridViewEntry::Data`] payload (filtered-view
/// position), never the entry's position in this list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DataGridViewEntry {
    /// Group header for a run of `count` consecutive data
    /// rows sharing `key` in the group column.
    Group {
        /// Group key cell text (empty string for
        /// missing/blank cells; rendered as `(blank)`).
        key: String,
        /// Number of data rows in this run.
        count: usize,
    },
    /// Data row at filtered-view position `data_ix`
    /// (the index space of `selected`/`on_select`/…).
    Data {
        /// Filtered-view position of the data row.
        data_ix: usize,
    },
}

/// Whether the group with raw cell-text `key` (missing/
/// empty = `""`) is in `collapsed_groups`. `"(blank)"`
/// also matches the empty key, mirroring the rendered
/// blank-group label. Pure helper behind
/// [`DataGrid::collapsed_groups`].
#[must_use]
pub fn data_grid_group_is_collapsed(key: &str, collapsed_groups: &[String]) -> bool {
    collapsed_groups
        .iter()
        .any(|collapsed| collapsed == key || (key.is_empty() && collapsed == "(blank)"))
}

/// Rendered entries for already-filtered `rows` (in
/// render order) under `group_by`: with `None`, one
/// [`DataGridViewEntry::Data`] per row; with
/// `Some(column)`, a [`DataGridViewEntry::Group`]
/// header is inserted before each run of consecutive
/// rows whose cell in `column` (missing = empty)
/// differs from the previous row's. Pure helper behind
/// [`DataGrid::group_by`]; owners may use it to
/// translate entry indices (e.g. for
/// `UniformListScrollHandle::scroll_to_item`) to data
/// indices and back.
#[must_use]
pub fn data_grid_view_entries(
    rows: &[Vec<String>],
    group_by: Option<usize>,
) -> Vec<DataGridViewEntry> {
    data_grid_view_entries_collapsed(rows, group_by, &[])
}

/// Like [`data_grid_view_entries`], but data rows whose
/// group key is in `collapsed_groups` (see
/// [`data_grid_group_is_collapsed`]) are **omitted**;
/// their group header still renders with the full run
/// count (hidden rows included). `Data` payloads are
/// renumbered over **visible** data rows only
/// (`0..visible_len`, in order), so while any group is
/// collapsed the data-index space is the visible space
/// of [`data_grid_view_map`]; with an empty
/// `collapsed_groups` (or `group_by: None`, where
/// collapsing is ignored) this is exactly
/// [`data_grid_view_entries`]. Pure helper behind
/// [`DataGrid::collapsed_groups`].
#[must_use]
pub fn data_grid_view_entries_collapsed(
    rows: &[Vec<String>],
    group_by: Option<usize>,
    collapsed_groups: &[String],
) -> Vec<DataGridViewEntry> {
    let Some(column) = group_by else {
        return (0..rows.len())
            .map(|data_ix| DataGridViewEntry::Data { data_ix })
            .collect();
    };
    let mut entries = Vec::with_capacity(rows.len());
    let mut run_key: Option<String> = None;
    let mut run_collapsed = false;
    let mut visible_ix = 0usize;
    for row in rows {
        let key = row.get(column).cloned().unwrap_or_default();
        match &mut run_key {
            Some(current) if *current == key => {
                if let Some(DataGridViewEntry::Group { count, .. }) = entries
                    .iter_mut()
                    .rev()
                    .find(|entry| matches!(entry, DataGridViewEntry::Group { .. }))
                {
                    *count += 1;
                }
            }
            _ => {
                run_collapsed = data_grid_group_is_collapsed(&key, collapsed_groups);
                run_key = Some(key.clone());
                entries.push(DataGridViewEntry::Group { key, count: 1 });
            }
        }
        if !run_collapsed {
            entries.push(DataGridViewEntry::Data {
                data_ix: visible_ix,
            });
            visible_ix += 1;
        }
    }
    entries
}

/// Split rendered `entries` into the pinned prefix and
/// the scrolling body for [`DataGrid::frozen_rows`]:
/// the pinned segment is the entry prefix covering the
/// first `frozen_rows` **data** entries (group headers
/// interleaved by [`data_grid_view_entries_collapsed`]
/// do not count toward `frozen_rows`, but a header that
/// starts inside the prefix is included in it). A group
/// run straddling the split keeps its header in the
/// pinned segment; the body's continuation rows follow
/// without repeating it. `frozen_rows == 0` pins nothing;
/// a count at/above the visible data count pins every
/// entry up to and including the last data row. Pure
/// helper behind [`DataGrid::frozen_rows`]; owners may
/// use it to translate entry indices between the pinned
/// strip and the tracked body list.
#[must_use]
pub fn data_grid_split_frozen_entries(
    entries: &[DataGridViewEntry],
    frozen_rows: usize,
) -> (Vec<DataGridViewEntry>, Vec<DataGridViewEntry>) {
    if frozen_rows == 0 {
        return (Vec::new(), entries.to_vec());
    }
    let mut data_seen = 0usize;
    let mut split = entries.len();
    for (ix, entry) in entries.iter().enumerate() {
        if let DataGridViewEntry::Data { .. } = entry {
            data_seen += 1;
            if data_seen >= frozen_rows {
                split = ix + 1;
                break;
            }
        }
    }
    (entries[..split].to_vec(), entries[split..].to_vec())
}

/// Visible->original row map for the grid's current
/// view: `view_map[visible_ix] == original_ix` into
/// `rows`. Composition of filtering
/// ([`data_grid_filter_indices`]) and collapsed-group
/// removal ([`DataGrid::collapsed_groups`], ignored
/// when `group_by` is `None`): the `visible_ix` space
/// is the selection/keyboard index space the grid uses
/// (filtered positions when nothing is collapsed,
/// visible-only positions renumbered otherwise).
/// Pure helper; owners use it to translate stored
/// original indices to/from the grid's index space.
#[must_use]
pub fn data_grid_view_map(
    rows: &[Vec<String>],
    filter: Option<&str>,
    group_by: Option<usize>,
    collapsed_groups: &[String],
) -> Vec<usize> {
    let filtered = data_grid_filter_indices(rows, filter);
    let Some(column) = group_by else {
        return filtered;
    };
    let mut visible = Vec::with_capacity(filtered.len());
    let mut run_key: Option<String> = None;
    let mut run_collapsed = false;
    for original_ix in filtered {
        let key = rows[original_ix].get(column).cloned().unwrap_or_default();
        if run_key.as_deref() != Some(key.as_str()) {
            run_collapsed = data_grid_group_is_collapsed(&key, collapsed_groups);
            run_key = Some(key);
        }
        if !run_collapsed {
            visible.push(original_ix);
        }
    }
    visible
}

/// Stable id at `original_ix` in a row-id list parallel
/// to the original rows (see [`DataGrid::row_ids`]), or
/// `None` out of range. The returned index space is the
/// **original** rows slice, never a filtered/visible
/// position.
#[must_use]
pub fn data_grid_row_id_at(row_ids: &[String], original_ix: usize) -> Option<&str> {
    row_ids.get(original_ix).map(String::as_str)
}

/// Original index of the first row with id `id` in a
/// row-id list parallel to the original rows (see
/// [`DataGrid::row_ids`]), or `None` when absent.
#[must_use]
pub fn data_grid_index_of_row_id(row_ids: &[String], id: &str) -> Option<usize> {
    row_ids.iter().position(|candidate| candidate == id)
}

/// Current **visible** index (the grid's selection/
/// keyboard space) of the row with id `id`, resolving
/// `id` through `row_ids` (original-parallel) and a
/// `view_map` from [`data_grid_view_map`]. `None` when
/// the id is unknown or its row is currently filtered
/// out or inside a collapsed group — the owner-side
/// selection-preservation primitive across sort/filter/
/// collapse changes.
#[must_use]
pub fn data_grid_visible_index_of_row_id(
    row_ids: &[String],
    view_map: &[usize],
    id: &str,
) -> Option<usize> {
    let original_ix = data_grid_index_of_row_id(row_ids, id)?;
    view_map
        .iter()
        .position(|&candidate| candidate == original_ix)
}

/// Display position a header drag ending `delta_x` px
/// from its start should drop at, for a column starting
/// at `start_pos` among `display_widths` (left-to-right):
/// the segment containing the dragged column's centre
/// moved by `delta_x`, clamped to the row. Pure helper
/// behind [`DataGrid::reorderable`].
#[must_use]
pub fn data_grid_reorder_target(start_pos: usize, delta_x: f32, display_widths: &[f32]) -> usize {
    let len = display_widths.len();
    if len == 0 || !delta_x.is_finite() {
        return start_pos.min(len.saturating_sub(1));
    }
    let start_pos = start_pos.min(len - 1);
    let centre: f32 =
        display_widths[..start_pos].iter().sum::<f32>() + display_widths[start_pos].max(0.0) / 2.0;
    let x = centre + delta_x;
    let mut edge = 0.0f32;
    for (pos, &width) in display_widths.iter().enumerate() {
        edge += width.max(0.0);
        if x < edge {
            return pos;
        }
    }
    len - 1
}

/// New column order after moving the entry at display
/// position `from` to display position `to` in `order`
/// (out-of-range positions leave `order` unchanged).
/// Pure helper behind [`DataGrid::on_reorder`].
#[must_use]
pub fn data_grid_apply_column_reorder(order: &[usize], from: usize, to: usize) -> Vec<usize> {
    let mut next = order.to_vec();
    if from >= next.len() || to >= next.len() || from == to {
        return next;
    }
    let moved = next.remove(from);
    next.insert(to, moved);
    next
}

/// Cell editor renderer:
/// `(row, column, current text, commit, cancel, window, cx)`.
/// The owner builds its editor element here from its own
/// entity store (e.g. a `TextInput` over a `TextInputState`
/// keyed by `(row, column)`); the grid supplies only the
/// commit/cancel closures and the editing-cell lifetime.
pub type GridCellEditorRenderer = Rc<
    dyn Fn(usize, usize, &str, GridEditCommit, GridEditCancel, &mut Window, &mut App) -> AnyElement
        + 'static,
>;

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
    multi_sort_keys: Vec<(usize, SortDirection)>,
    on_multi_sort: Option<GridMultiSortHandler>,
    resizable: bool,
    reorderable: bool,
    on_reorder: Option<GridReorderHandler>,
    filter_text: Option<String>,
    group_by: Option<usize>,
    collapsed_groups: Vec<String>,
    frozen_columns: usize,
    frozen_rows: usize,
    row_ids: Option<Vec<String>>,
    edit_keys_enabled: bool,
    on_edit_key: Option<GridEditKeyHandler>,
    render_cell: Option<GridCellRenderer>,
    render_editor: Option<GridCellEditorRenderer>,
    on_cell_edit: Option<GridCellEditHandler>,
    focus_handle: Option<FocusHandle>,
    handle: Option<DataGridHandle>,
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
            .field("uncontrolled", &self.handle.is_some())
            .finish_non_exhaustive()
    }
}

impl DataGrid {
    /// New grid over `columns`/`rows` (string cells, row-major).
    /// Applies the global `[components.data_grid]` defaults
    /// (`crate::config::current().data_grid`) via `.config(..)`:
    /// styles/accessibility/custom variant/motion/effect and the
    /// scalar preferences (`row_height`, `frozen_columns`,
    /// `frozen_rows`, `group_by`) seed from the global config;
    /// instance builders chained afterwards override them. The
    /// `columns`/`rows` constructor arguments are never touched.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        columns: Vec<DataColumn>,
        rows: Vec<Vec<String>>,
    ) -> DataGrid {
        let grid = DataGrid {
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
            multi_sort_keys: Vec::new(),
            on_multi_sort: None,
            resizable: false,
            reorderable: false,
            on_reorder: None,
            filter_text: None,
            group_by: None,
            collapsed_groups: Vec::new(),
            frozen_columns: 0,
            frozen_rows: 0,
            row_ids: None,
            edit_keys_enabled: false,
            on_edit_key: None,
            render_cell: None,
            render_editor: None,
            on_cell_edit: None,
            focus_handle: None,
            handle: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Grid,
            ),
        };
        grid.config((*crate::config::current().data_grid).clone())
    }

    /// Uncontrolled grid backed by a shared [`DataGridHandle`]:
    /// the handle's `selected` / `multi_selected` / `sort` are
    /// read each render and **win over** the controlled
    /// [`Self::selected`] / [`Self::multi_selected`] /
    /// [`Self::sort`] props (those props are ignored entirely
    /// in handle mode, including when the handle value is
    /// unset). Clicks, keyboard navigation, semantic actions,
    /// and sortable-header clicks write through the handle and
    /// still fire `on_select` / `on_multi_select` / `on_sort`
    /// when set. Global `[components.data_grid]` defaults are
    /// applied exactly as in [`Self::new`].
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        handle: DataGridHandle,
        columns: Vec<DataColumn>,
        rows: Vec<Vec<String>>,
    ) -> DataGrid {
        DataGrid {
            handle: Some(handle),
            ..DataGrid::new(id, columns, rows)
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

    /// Controlled selected row (a filtered position while
    /// [`Self::filter_text`] is active; see the module docs).
    /// Ignored entirely in uncontrolled handle mode
    /// ([`Self::uncontrolled`]: the handle wins).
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
    /// Ignored entirely in uncontrolled handle mode
    /// ([`Self::uncontrolled`]: the handle wins).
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
    /// Ignored entirely in uncontrolled handle mode
    /// ([`Self::uncontrolled`]: the handle wins).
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

    /// Controlled secondary sort keys (ordered `(column,
    /// direction)` pairs; the primary key stays in
    /// [`Self::sort`]). Rendered as numbered arrows after
    /// the primary arrow. Pair with [`Self::on_multi_sort`]
    /// and apply owner-side via [`sort_rows_multi`] with the
    /// primary key prepended. Empty (default) is exactly the
    /// historical single-sort behaviour.
    #[must_use]
    pub fn multi_sort(mut self, keys: Vec<(usize, SortDirection)>) -> DataGrid {
        self.multi_sort_keys = keys;
        self
    }

    /// Multi-sort handler: Shift+click on a sortable header
    /// adds the column as `Ascending` (or toggles its
    /// direction when already a secondary key) and reports
    /// the new secondary list here. Shift+click on the
    /// primary column is a no-op (it is not a secondary key).
    /// Without this handler Shift+click falls back to the
    /// ordinary primary `on_sort` path.
    #[must_use]
    pub fn on_multi_sort(
        mut self,
        handler: impl Fn(Vec<(usize, SortDirection)>, &mut Window, &mut App) + 'static,
    ) -> DataGrid {
        self.on_multi_sort = Some(Rc::new(handler));
        self
    }

    /// Enable header right-edge drag handles for column
    /// resize (default `false`). Widths live in element
    /// state keyed by the grid id and persist across frames;
    /// see the module docs. Opt-in so the default header
    /// layout is untouched.
    #[must_use]
    pub fn resizable(mut self, resizable: bool) -> DataGrid {
        self.resizable = resizable;
        self
    }

    /// Enable dragging header cells horizontally to
    /// reorder columns (default `false`, so existing
    /// header-click behaviour is untouched). The display
    /// order lives in element state keyed by the grid id
    /// (like the resize widths) and persists across frames
    /// until the element unmounts; it is seeded with the
    /// identity order of [`DataGrid::new`]'s columns. A
    /// plain click (no drag) still sorts. Independent of
    /// [`Self::resizable`]; when both are on, the resize
    /// handle at a header's right edge still resizes
    /// (its drag takes precedence over the cell drag).
    #[must_use]
    pub fn reorderable(mut self, reorderable: bool) -> DataGrid {
        self.reorderable = reorderable;
        self
    }

    /// Column-reorder handler: fired on drop with the new
    /// column order (permutation of the original column
    /// indices in display order). The grid applies the
    /// reorder itself (element state, like resize widths);
    /// the handler is for owners that persist/sync the
    /// order themselves. Fires only when the drop position
    /// differs from the grab position.
    #[must_use]
    pub fn on_reorder(
        mut self,
        handler: impl Fn(Vec<usize>, &mut Window, &mut App) + 'static,
    ) -> DataGrid {
        self.on_reorder = Some(Rc::new(handler));
        self
    }

    /// Controlled view-side filter text (see the module
    /// docs): `None`, empty, or whitespace-only shows all
    /// rows; otherwise only rows with a case-insensitive
    /// substring match in any cell render. Controlled-prop
    /// only — there is deliberately no change callback;
    /// the caller owns the search input and echoes the
    /// text back here. While set, selection indices refer
    /// to filtered positions (see the module docs).
    #[must_use]
    pub fn filter_text(mut self, filter: Option<String>) -> DataGrid {
        self.filter_text = filter;
        self
    }

    /// Opt-in grouping by `column` (original column
    /// index; `None` = off, the default). When set,
    /// group header rows (`<key> (<count>)`, run-length
    /// over the filtered/sorted order) are interleaved
    /// with data rows. All selection/keyboard/semantic
    /// indices keep referring to data rows in the
    /// filtered view — see the module docs for the full
    /// index contract.
    #[must_use]
    pub fn group_by(mut self, column: Option<usize>) -> DataGrid {
        self.group_by = column;
        self
    }

    /// Controlled collapsed group keys (raw cell text in
    /// the [`Self::group_by`] column; `""` — or its
    /// rendered alias `"(blank)"` — for blank groups,
    /// see [`data_grid_group_is_collapsed`]). Empty
    /// (default) shows every group. Collapsed runs keep
    /// rendering their header with the full run count,
    /// `▸ `-prefixed, but their data rows leave the
    /// view and selection/keyboard indices renumber to
    /// visible data rows — see the module docs for the
    /// full index contract and [`data_grid_view_map`].
    /// Only meaningful with [`Self::group_by`] set;
    /// owner-owned with no change callback (headers are
    /// inert; drive this from owner UI).
    #[must_use]
    pub fn collapsed_groups(mut self, collapsed: Vec<String>) -> DataGrid {
        self.collapsed_groups = collapsed;
        self
    }

    /// Pin the first `count` columns **in display
    /// order** (after any reorder permutation) while
    /// the rest scroll horizontally (header cells pin
    /// identically). `0` (default) = off; clamped to
    /// the column count at render. See the module docs
    /// for the two-pane shared-scroll-handle design and
    /// the frozen-mode accessibility ownership. (The
    /// column-header row itself is always a separate
    /// element above the body viewport; pinning data
    /// rows is [`Self::frozen_rows`].)
    #[must_use]
    pub fn frozen_columns(mut self, count: usize) -> DataGrid {
        self.frozen_columns = count;
        self
    }

    /// Pin the first `count` **data** rows in a fixed
    /// strip under the header while the rest scroll
    /// (the column-header row already never scrolls in
    /// every mode). `0` (default) = off; clamped to the
    /// visible data count at render. Data indices are
    /// **not** renumbered — pinned rows keep counting in
    /// selection/keyboard/a11y indices. Composes with
    /// [`Self::group_by`] at the entry level
    /// ([`data_grid_split_frozen_entries`]): a group
    /// header starting inside the pinned prefix renders
    /// in the pinned strip, and a run straddling the
    /// split continues in the body without repeating its
    /// header — see the module docs. Composes with
    /// [`Self::frozen_columns`] (both strips render in
    /// every pane). An owner scroll handle counts
    /// body-list entries only while this is on.
    #[must_use]
    pub fn frozen_rows(mut self, count: usize) -> DataGrid {
        self.frozen_rows = count;
        self
    }

    /// Stable per-row ids parallel to the **original**
    /// rows given to [`DataGrid::new`] (`None` = off,
    /// the default; a length mismatch against the rows
    /// slice is ignored entirely at render). A valid id
    /// is used only as the a11y `GridRow` node name;
    /// selection/callback signatures are unchanged —
    /// map ids to/from the grid's visible index space
    /// owner-side with [`data_grid_index_of_row_id`],
    /// [`data_grid_row_id_at`], and
    /// [`data_grid_visible_index_of_row_id`] (see the
    /// module docs).
    #[must_use]
    pub fn row_ids(mut self, ids: Option<Vec<String>>) -> DataGrid {
        self.row_ids = ids;
        self
    }

    /// Cell editor renderer: double-clicking a cell swaps
    /// it for the returned element while it is the editing
    /// cell. The renderer receives `(row, column, text,
    /// commit, cancel, window, cx)`; wire Enter/blur to
    /// `commit(text)` and Escape to `cancel()` in the
    /// editor itself (the grid does not interpret keys).
    /// Without this builder, double-click is inert.
    #[must_use]
    pub fn edit_renderer(
        mut self,
        renderer: impl Fn(
            usize,
            usize,
            &str,
            GridEditCommit,
            GridEditCancel,
            &mut Window,
            &mut App,
        ) -> AnyElement
        + 'static,
    ) -> DataGrid {
        self.render_editor = Some(Rc::new(renderer));
        self
    }

    /// Title-case alias of [`Self::edit_renderer`].
    #[must_use]
    pub fn cell_editor(
        self,
        renderer: impl Fn(
            usize,
            usize,
            &str,
            GridEditCommit,
            GridEditCancel,
            &mut Window,
            &mut App,
        ) -> AnyElement
        + 'static,
    ) -> DataGrid {
        self.edit_renderer(renderer)
    }

    /// Cell-edit commit handler `(row, column, new text)`,
    /// fired when the editor invokes its commit closure.
    #[must_use]
    pub fn on_cell_edit(
        mut self,
        handler: impl Fn(usize, usize, String, &mut Window, &mut App) + 'static,
    ) -> DataGrid {
        self.on_cell_edit = Some(Rc::new(handler));
        self
    }

    /// Enable grid-level Enter/Escape handling while an
    /// owner editor is active (default `false` = the
    /// historical owner-contract behaviour, untouched).
    /// When enabled **and** an [`Self::on_edit_key`]
    /// handler is set, the grid's key handler intercepts
    /// Enter/Escape (stopping propagation) only while an
    /// editor is showing, invoking the handler with
    /// fresh commit/cancel closures; commit/cancel then
    /// also restore this grid's [`Self::focus_handle`]
    /// (when set). Keys that never reach the grid handler
    /// (e.g. an editor hosted outside the grid subtree in
    /// a popover/overlay) are unaffected — wire those
    /// editor-side as before. See the module docs.
    #[must_use]
    pub fn edit_keys_enabled(mut self, enabled: bool) -> DataGrid {
        self.edit_keys_enabled = enabled;
        self
    }

    /// Edit-key handler invoked with
    /// ([`GridEditKey`], original row, column, commit,
    /// cancel, window, cx) when the grid intercepts
    /// Enter/Escape while an editor is active (see
    /// [`Self::edit_keys_enabled`]; setting this handler
    /// also enables edit keys — a later
    /// `edit_keys_enabled(false)` disables interception
    /// again while keeping the handler). The owner reads
    /// its editor entity's current text here and calls
    /// `commit(text)` (Enter) or `cancel()` (Escape); the
    /// grid itself never reads or synthesizes editor text.
    #[must_use]
    pub fn on_edit_key(
        mut self,
        handler: impl Fn(
            GridEditKey,
            usize,
            usize,
            GridEditCommit,
            GridEditCancel,
            &mut Window,
            &mut App,
        ) + 'static,
    ) -> DataGrid {
        self.on_edit_key = Some(Rc::new(handler));
        self.edit_keys_enabled = true;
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

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> DataGrid {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Apply a reusable [`DataGridConfig`]: only set fields are
    /// applied; later builders override the config. Precedence
    /// overall: built-in defaults -> global config (applied in
    /// [`Self::new`]) -> explicit `.config(..)` -> instance
    /// builders. `group_by` is set-wins (`Some` applies,
    /// `None` leaves the current value — clear grouping with
    /// `.group_by(None)` afterwards if needed).
    #[must_use]
    pub fn config(mut self, config: DataGridConfig) -> DataGrid {
        if let Some(height) = config.row_height {
            self.row_height = crate::motion::sanitize(height).max(1.0);
        }
        if let Some(count) = config.frozen_columns {
            self.frozen_columns = count;
        }
        if let Some(count) = config.frozen_rows {
            self.frozen_rows = count;
        }
        if let Some(column) = config.group_by {
            self.group_by = Some(column);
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
}

/// Per-grid runtime state, stored in GPUI element state keyed
/// by the grid's [`DataGridElement`] id (which is the grid id),
/// so it persists exactly as long as the element is rendered
/// and needs no builder-side storage. `widths` is empty until
/// the first column drag, then holds one width per column.
#[derive(Default)]
struct DataGridRuntime {
    widths: Vec<f32>,
    /// Active resize drag: `(column, start x, base width)`.
    resize: Option<(usize, f32, f32)>,
    /// Display order: original column indices in display
    /// order. Empty until the first reorder drop, then a
    /// permutation (validated against the column count).
    column_order: Vec<usize>,
    /// Active reorder drag:
    /// `(start display position, start x, current target)`.
    reorder: Option<(usize, f32, usize)>,
    /// A reorder drag just ended on a different position:
    /// swallow the sort click that mouse-up synthesizes
    /// for the header cell. Cleared by any header
    /// mouse-down, so a click GPUI suppresses itself
    /// cannot leave a stale flag behind.
    suppress_sort_click: bool,
    /// Cell currently in edit mode, if any.
    editing: Option<(usize, usize)>,
    /// Keyboard sort cursor: the original column index the
    /// sort cursor sits on (Left/Right move it over the
    /// sortable columns in display order, Enter/Space
    /// sorts by it — see the module docs). `None` until
    /// the first Left/Right press; the focused header
    /// cell shows an inset ring.
    sort_focus: Option<usize>,
    /// Internal shared vertical scroll handle for the
    /// frozen two-pane body, created on first frozen
    /// render and persisted here (not per rebuild) so
    /// both panes keep one scroll offset. `None` until
    /// frozen mode first renders without an
    /// owner-supplied handle.
    frozen_scroll: Option<UniformListScrollHandle>,
}

/// Build the [`GridEditCommit`] closure for a cell:
/// clears the editing cell in element state, fires the
/// owner's `on_cell_edit` handler (when set), restores
/// the grid focus handle when `restore_focus` (grid-level
/// edit-keys lifecycle, see [`DataGrid::on_edit_key`]),
/// and requests a frame. Shared by the per-cell editor
/// wiring and the grid key handler so both paths end an
/// edit identically.
fn grid_edit_commit(
    gid: Option<GlobalElementId>,
    handler: Option<GridCellEditHandler>,
    focus: Option<FocusHandle>,
    restore_focus: bool,
    row_ix: usize,
    column_ix: usize,
) -> GridEditCommit {
    Rc::new(move |new_text: String, window, cx| {
        if let Some(gid) = &gid {
            window.with_element_state::<DataGridRuntime, ()>(gid, |state, _window| {
                let mut state = state.unwrap_or_default();
                state.editing = None;
                ((), state)
            });
        }
        if let Some(handler) = &handler {
            handler(row_ix, column_ix, new_text, window, cx);
        }
        if restore_focus && let Some(focus) = &focus {
            window.focus(focus, cx);
        }
        crate::motion::request_frame_coalesced(window);
    })
}

/// Build the [`GridEditCancel`] closure for a cell:
/// clears the editing cell, restores the grid focus
/// handle when `restore_focus`, and requests a frame.
/// See [`grid_edit_commit`] for the shared contract.
fn grid_edit_cancel(
    gid: Option<GlobalElementId>,
    focus: Option<FocusHandle>,
    restore_focus: bool,
) -> GridEditCancel {
    Rc::new(move |window, cx| {
        if let Some(gid) = &gid {
            window.with_element_state::<DataGridRuntime, ()>(gid, |state, _window| {
                let mut state = state.unwrap_or_default();
                state.editing = None;
                ((), state)
            });
        }
        if restore_focus && let Some(focus) = &focus {
            window.focus(focus, cx);
        }
        crate::motion::request_frame_coalesced(window);
    })
}

/// Effective display order: `runtime` where it is a
/// permutation of `0..count`, the identity otherwise.
fn effective_order(runtime: &[usize], count: usize) -> Vec<usize> {
    if runtime.len() == count {
        let mut sorted = runtime.to_vec();
        sorted.sort_unstable();
        if sorted == (0..count).collect::<Vec<usize>>() {
            return runtime.to_vec();
        }
    }
    (0..count).collect()
}

/// Effective widths: the runtime values where present (same
/// length as the defaults), the builder widths otherwise.
fn effective_widths(runtime: &[f32], defaults: &[f32]) -> Vec<f32> {
    if runtime.len() == defaults.len() && !defaults.is_empty() {
        runtime
            .iter()
            .zip(defaults)
            .map(|(&resized, &fallback)| {
                if resized.is_finite() && resized > 0.0 {
                    resized
                } else {
                    fallback
                }
            })
            .collect()
    } else {
        defaults.to_vec()
    }
}

/// Drag payload for GPUI's drag session (enables pointer
/// capture during a header-edge resize drag, mirror of the
/// slider/resizable-panel pattern).
struct GridColumnResizeDrag;

/// Drag payload for the header-cell reorder drag (same
/// pointer-capture pattern as the resize drag).
struct GridColumnReorderDrag;

/// Invisible drag ghost rendered at the cursor during a reorder.
struct GridColumnReorderGhost;

impl Render for GridColumnReorderGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Invisible drag ghost rendered at the cursor during a resize.
struct GridColumnResizeGhost;

impl Render for GridColumnResizeGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Internal grid-body builder: `(widths, column order, element
/// id, window, cx)` — the element id lets drag/edit handlers
/// built inside write back to the same element state.
pub(crate) type DataGridBuildFn =
    Rc<dyn Fn(Vec<f32>, Vec<usize>, Option<GlobalElementId>, &mut Window, &mut App) -> AnyElement>;

/// Stateful wrapper around the grid body: reads the persisted
/// column widths from element state in `request_layout` and
/// rebuilds the grid with them (the `FocusWatcher`/overlay
/// pattern — `IntoElement` itself has no window). The build
/// closure also receives the `GlobalElementId` so drag/edit
/// handlers built inside it can write back to the same state.
struct DataGridElement {
    id: ElementId,
    default_widths: Vec<f32>,
    build: DataGridBuildFn,
    child: Option<AnyElement>,
}

impl GpuiElement for DataGridElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let (widths, order) = match id {
            Some(gid) => {
                let count = self.default_widths.len();
                window.with_element_state::<DataGridRuntime, (Vec<f32>, Vec<usize>)>(
                    gid,
                    |state, _window| {
                        let state = state.unwrap_or_default();
                        (
                            (
                                effective_widths(&state.widths, &self.default_widths),
                                effective_order(&state.column_order, count),
                            ),
                            state,
                        )
                    },
                )
            }
            None => (
                self.default_widths.clone(),
                (0..self.default_widths.len()).collect(),
            ),
        };
        let mut child = (self.build)(widths, order, id.cloned(), window, cx);
        let child_layout = child.request_layout(window, cx);
        self.child = Some(child);
        // Preserve the caller's bounds so the virtualized body receives a real viewport.
        (child_layout, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: gpui::Bounds<gpui::Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: gpui::Bounds<gpui::Pixels>,
        _request_layout: &mut (),
        _prepaint_state: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

impl IntoElement for DataGrid {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines, clippy::expect_used)] // grid assembly + handler wiring in one pass; frozen_n > 0 implies both frozen parts were built
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let comp_id_outer = comp_id.clone();
        let row_height = px(self.row_height.max(1.0));
        // Uncontrolled handle mode: the handle's trio wins
        // over the controlled props entirely (even an unset
        // handle value); every site below reads these
        // effective values and writes back through the
        // handle (while still firing callbacks).
        let handle_cap = self.handle.clone();
        let selected = match &handle_cap {
            Some(handle) => handle.selected(),
            None => self.selected,
        };
        let sort = match &handle_cap {
            Some(handle) => handle.sort(),
            None => self.sort,
        };
        let on_select = self.on_select.clone();
        let on_sort = self.on_sort.clone();
        let multi_selected = match &handle_cap {
            Some(handle) => handle.multi_selected(),
            None => self.multi_selected.clone(),
        };
        let on_multi_select = self.on_multi_select.clone();
        // Captures for the rebuild closure run by
        // `DataGridElement::request_layout` (element state
        // has no window at `into_element` time; see there).
        let columns_cap = self.columns.clone();
        // Filtered view: `view_map` (visible position ->
        // original row index) + the view rows themselves.
        // Selection/keyboard/a11y use visible positions
        // (filtered positions, renumbered over visible
        // rows only while groups are collapsed — see
        // `data_grid_view_map`); renderer/editor/edit
        // callbacks use original rows through the map.
        let filtered_map = data_grid_filter_indices(&self.rows, self.filter_text.as_deref());
        let filtered_rows: Vec<Vec<String>> = filtered_map
            .iter()
            .map(|&orig_ix| self.rows[orig_ix].clone())
            .collect();
        let collapsed_cap = self.collapsed_groups.clone();
        let view_map = data_grid_view_map(
            &self.rows,
            self.filter_text.as_deref(),
            self.group_by,
            &collapsed_cap,
        );
        let rows_cap: Vec<Vec<String>> = view_map
            .iter()
            .map(|&orig_ix| self.rows[orig_ix].clone())
            .collect();
        let view_map_cap = view_map;
        // Rendered entries over the filtered rows: entry
        // position -> visible data position (`Data { data_ix }`)
        // or group header (collapsed runs keep their
        // header + full count, lose their data rows).
        // Built once here; the body lists iterate
        // entries, every interaction site unwraps to
        // `data_ix` (see module index contract). The
        // same-minted spaces line up: entries' `data_ix`
        // counts exactly the rows in `rows_cap`.
        let entries_cap =
            data_grid_view_entries_collapsed(&filtered_rows, self.group_by, &collapsed_cap);
        // Frozen-rows split (see `DataGrid::frozen_rows`):
        // entry-level split over the first `frozen_rows`
        // DATA entries (group headers inside the prefix
        // ride along; without grouping entries are data
        // rows 1:1, exactly the historical split).
        // `frozen_rows_n` is the pinned *entry* count:
        // it sizes the pinned strip height and is the
        // body lists' global entry offset.
        let (pinned_entries_cap, body_entries_cap) =
            data_grid_split_frozen_entries(&entries_cap, self.frozen_rows);
        let frozen_rows_n = pinned_entries_cap.len();
        // Stable row ids: valid only parallel to the
        // original rows; a mismatch is ignored entirely.
        let row_ids_cap = self
            .row_ids
            .clone()
            .filter(|ids| ids.len() == self.rows.len());
        let frozen_columns_cap = self.frozen_columns.min(self.columns.len());
        // The internal shared handle for the frozen
        // two-pane sync (when the owner supplied none)
        // is created lazily inside the build closure and
        // persisted in `DataGridRuntime` element state,
        // so its offset survives rebuilds.
        let scroll_handle_cap = self.scroll_handle.clone();
        let focus_handle_cap = self.focus_handle.clone();
        let styles_cap = self.styles;
        let theme_cap = theme.clone();
        let multi_sort_keys_cap = self.multi_sort_keys.clone();
        let on_multi_sort_cap = self.on_multi_sort.clone();
        let resizable_cap = self.resizable;
        let reorderable_cap = self.reorderable;
        let on_reorder_cap = self.on_reorder.clone();
        let render_cell_cap = self.render_cell.clone();
        let render_editor_cap = self.render_editor.clone();
        let on_cell_edit_cap = self.on_cell_edit.clone();
        let edit_keys_cap = self.edit_keys_enabled;
        let on_edit_key_cap = self.on_edit_key.clone();
        let capture_owner = format!("datagrid-column-resize:{comp_id:?}");
        let reorder_capture_owner = format!("datagrid-column-reorder:{comp_id:?}");
        let default_widths: Vec<f32> = self
            .columns
            .iter()
            .map(|column| column.width.max(1.0))
            .collect();
        let defaults_cap = default_widths.clone();
        let build: DataGridBuildFn = Rc::new(
            move |widths: Vec<f32>,
                  order: Vec<usize>,
                  gid: Option<GlobalElementId>,
                  window: &mut Window,
                  _cx: &mut App|
                  -> AnyElement {
                let total_width: f32 = widths.iter().sum();
                let content_width = px(total_width.max(1.0));

                // Frozen split (display order): the first
                // `frozen_n` display columns pin; see the
                // module docs. Pane column lists are
                // `(display_ix, original column_ix)` pairs.
                let frozen_n = frozen_columns_cap.min(order.len());
                let frozen_width: f32 = order[..frozen_n]
                    .iter()
                    .map(|&c| widths.get(c).copied().unwrap_or(1.0).max(1.0))
                    .sum();
                let rest_width = (total_width - frozen_width).max(1.0);
                let all_pane_cols: Vec<(usize, usize)> =
                    order.iter().enumerate().map(|(d, &c)| (d, c)).collect();
                // One vertical scroll position for both
                // panes: the owner handle when supplied,
                // else an internal handle persisted in
                // element state (created on first frozen
                // render). Unfrozen mode keeps the
                // historical behaviour exactly (owner
                // handle tracked on the single pane, or
                // none -> element-state offset).
                let shared_scroll: Option<UniformListScrollHandle> = if frozen_n > 0 {
                    match &scroll_handle_cap {
                        Some(handle) => Some(handle.clone()),
                        None => gid.as_ref().map(|gid| {
                            window.with_element_state::<DataGridRuntime, UniformListScrollHandle>(
                                gid,
                                |state, _window| {
                                    let mut state = state.unwrap_or_default();
                                    let handle = state
                                        .frozen_scroll
                                        .get_or_insert_with(UniformListScrollHandle::new)
                                        .clone();
                                    (handle, state)
                                },
                            )
                        }),
                    }
                } else {
                    scroll_handle_cap.clone()
                };

                // Keyboard sort cursor (see the module
                // docs): read once per build so the header
                // cells can ring the focused column and the
                // key handler can move/sort from it.
                let sort_focus_now: Option<usize> = gid.as_ref().and_then(|gid| {
                    window.with_element_state::<DataGridRuntime, Option<usize>>(
                        gid,
                        |state, _window| {
                            let state = state.unwrap_or_default();
                            (state.sort_focus, state)
                        },
                    )
                });

                // Header cells (header row is index -1 in
                // the a11y tree), built per cell so frozen
                // mode can split the header across panes.
                let make_header_cell = |display_ix: usize,
                                        column_ix: usize|
                 -> Option<AnyElement> {
                    // `order` is validated against the column
                    // count in `DataGridElement::request_layout`.
                    let column = columns_cap.get(column_ix)?;
                    let column_width = widths
                        .get(column_ix)
                        .copied()
                        .unwrap_or(column.width)
                        .max(1.0);
                    let arrow = match sort {
                        Some(state) if state.column == Some(column_ix) => match state.direction {
                            SortDirection::Ascending => " ↑",
                            SortDirection::Descending => " ↓",
                        },
                        _ => "",
                    };
                    let mut label = format!("{}{}", column.label, arrow);
                    if let Some((secondary_pos, secondary_dir)) = multi_sort_keys_cap
                        .iter()
                        .enumerate()
                        .find_map(|(pos, &(col, dir))| (col == column_ix).then_some((pos, dir)))
                    {
                        // Primary is level 1; secondaries number from 2.
                        use std::fmt::Write as _;
                        let _ = write!(
                            label,
                            " {}{}",
                            match secondary_dir {
                                SortDirection::Ascending => "↑",
                                SortDirection::Descending => "↓",
                            },
                            secondary_pos + 2
                        );
                    }
                    let mut cell = div()
                        .id(ElementId::NamedChild(
                            Arc::new(ElementId::NamedChild(
                                Arc::new(comp_id.clone()),
                                "header".into(),
                            )),
                            column_ix.to_string().into(),
                        ))
                        .flex()
                        .flex_none()
                        .w(px(column_width))
                        .items_center()
                        .px(tokens.spacing(2.0))
                        .py(tokens.spacing(2.0))
                        .text_color(colors.get(SemanticColor::MutedForeground))
                        .cursor(
                            if reorderable_cap
                                || (column.sortable
                                    && (on_sort.is_some()
                                        || on_multi_sort_cap.is_some()
                                        || handle_cap.is_some()))
                            {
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
                    if reorderable_cap && let Some(cell_gid) = &gid {
                        let reorder_gid = cell_gid.clone();
                        let reorder_owner = reorder_capture_owner.clone();
                        cell = cell
                            .on_mouse_down(
                                MouseButton::Left,
                                move |event: &MouseDownEvent, window, _cx| {
                                    crate::pointer_capture::acquire(
                                        window,
                                        reorder_owner.clone(),
                                        |_w, _c| {},
                                    );
                                    let start_x = f32::from(event.position.x);
                                    window.with_element_state::<DataGridRuntime, ()>(
                                        &reorder_gid,
                                        |state, _window| {
                                            let mut state = state.unwrap_or_default();
                                            state.reorder = Some((display_ix, start_x, display_ix));
                                            state.suppress_sort_click = false;
                                            ((), state)
                                        },
                                    );
                                    crate::motion::request_frame_coalesced(window);
                                },
                            )
                            .on_drag(GridColumnReorderDrag, |_value, _offset, _window, cx| {
                                cx.new(|_cx| GridColumnReorderGhost)
                            });
                    }
                    if resizable_cap {
                        cell = cell.relative();
                        let hover_bg = colors.get(SemanticColor::Muted);
                        let mut handle = div()
                            .id((comp_id.clone(), format!("resize-{column_ix}")))
                            .absolute()
                            .right(px(0.0))
                            .top(px(0.0))
                            .bottom(px(0.0))
                            .w(px(6.0))
                            .cursor(CursorStyle::ResizeLeftRight)
                            .hover(move |style| style.bg(hover_bg));
                        if let Some(handle_gid) = &gid {
                            let resize_gid = handle_gid.clone();
                            let resize_owner = capture_owner.clone();
                            handle = handle.on_mouse_down(
                                MouseButton::Left,
                                move |event: &MouseDownEvent, window, cx| {
                                    // A resize grab must not also start a
                                    // header-cell reorder drag (bubbling).
                                    cx.stop_propagation();
                                    crate::pointer_capture::acquire(
                                        window,
                                        resize_owner.clone(),
                                        |_w, _c| {},
                                    );
                                    let start_x = f32::from(event.position.x);
                                    window.with_element_state::<DataGridRuntime, ()>(
                                        &resize_gid,
                                        |state, _window| {
                                            let mut state = state.unwrap_or_default();
                                            state.resize = Some((column_ix, start_x, column_width));
                                            ((), state)
                                        },
                                    );
                                    crate::motion::request_frame_coalesced(window);
                                },
                            );
                            let drag_gid = handle_gid.clone();
                            let drag_owner = capture_owner.clone();
                            handle = handle
                                .on_drag(GridColumnResizeDrag, |_value, _offset, _window, cx| {
                                    cx.new(|_cx| GridColumnResizeGhost)
                                })
                                .on_mouse_up(MouseButton::Left, {
                                    let _ = &drag_gid;
                                    move |_event: &MouseUpEvent, window, cx| {
                                        crate::pointer_capture::release(window, &drag_owner);
                                        cx.stop_propagation();
                                    }
                                });
                        }
                        cell = cell.child(handle);
                    }
                    if column.sortable
                        && (on_sort.is_some()
                            || on_multi_sort_cap.is_some()
                            || handle_cap.is_some())
                    {
                        let handler = on_sort.clone();
                        let multi_handler = on_multi_sort_cap.clone();
                        let current_keys = multi_sort_keys_cap.clone();
                        let primary_column = sort.and_then(|state| state.column);
                        let next_direction = match sort {
                            Some(state) if state.column == Some(column_ix) => {
                                state.direction.toggled()
                            }
                            _ => SortDirection::Ascending,
                        };
                        let sort_gid = gid.clone();
                        let sort_handle = handle_cap.clone();
                        cell = cell.on_click(move |event, window, cx| {
                            // A completed reorder drag suppresses
                            // the click its mouse-up synthesized.
                            if let Some(gid) = &sort_gid {
                                let suppressed = window
                                    .with_element_state::<DataGridRuntime, bool>(
                                        gid,
                                        |state, _window| {
                                            let mut state = state.unwrap_or_default();
                                            let suppressed = state.suppress_sort_click;
                                            state.suppress_sort_click = false;
                                            (suppressed, state)
                                        },
                                    );
                                if suppressed {
                                    return;
                                }
                            }
                            let modifiers = match event {
                                gpui::ClickEvent::Mouse(mouse) => mouse.up.modifiers,
                                _ => gpui::Modifiers::default(),
                            };
                            if modifiers.shift
                                && let Some(multi) = &multi_handler
                                && Some(column_ix) != primary_column
                            {
                                let mut next = current_keys.clone();
                                if let Some(entry) =
                                    next.iter_mut().find(|(col, _)| *col == column_ix)
                                {
                                    entry.1 = entry.1.toggled();
                                } else {
                                    next.push((column_ix, SortDirection::Ascending));
                                }
                                multi(next, window, cx);
                                return;
                            }
                            // Uncontrolled: write the sort
                            // through the handle, then still
                            // fire the callback when set.
                            if let Some(handle) = &sort_handle {
                                handle.set_sort(Some(SortState {
                                    column: Some(column_ix),
                                    direction: next_direction,
                                }));
                            }
                            if let Some(handler) = &handler {
                                handler(column_ix, next_direction, window, cx);
                            }
                        });
                    }
                    // Sort-focus ring: the keyboard sort
                    // cursor (Left/Right + Enter/Space)
                    // marks its column. Inset box-shadow
                    // ring: visible without shifting the
                    // header layout.
                    if column.sortable && sort_focus_now == Some(column_ix) {
                        let ring = colors.focus_ring;
                        cell = cell.shadow(vec![
                            gpui::BoxShadow::new(px(0.0), px(0.0), ring)
                                .spread_radius(px(1.5))
                                .inset(),
                        ]);
                    }
                    let mut cell_info = crate::accessibility::AccessibilityInfo::for_role(
                        crate::accessibility::SemanticRole::GridCell,
                    );
                    cell_info.name = Some(label.into());
                    if column.sortable && sort_focus_now == Some(column_ix) {
                        cell_info.description = Some("Sort focus: press Enter to sort".into());
                    }
                    cell_info.grid_row = Some(-1);
                    cell_info.grid_column = Some(i32::try_from(display_ix).unwrap_or(i32::MAX));
                    cell_info.grid_row_span = Some(1);
                    cell_info.grid_column_span = Some(1);
                    Some(crate::accessibility::wrap_accessible(
                        cell.into_any_element(),
                        cell_info,
                        None,
                    ))
                };

                let make_header_for = |pane_cols: &[(usize, usize)]| -> gpui::Div {
                    let mut pane_header = div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .border_b_1()
                        .border_color(colors.get(SemanticColor::Border));
                    for &(display_ix, column_ix) in pane_cols {
                        if let Some(header_cell) = make_header_cell(display_ix, column_ix) {
                            pane_header = pane_header.child(header_cell);
                        }
                    }
                    pane_header
                };
                let frozen_pane_cols: Vec<(usize, usize)> = all_pane_cols[..frozen_n].to_vec();
                let rest_pane_cols: Vec<(usize, usize)> = all_pane_cols[frozen_n..].to_vec();
                let header_main = make_header_for(if frozen_n == 0 {
                    &all_pane_cols
                } else {
                    &rest_pane_cols
                });
                let header_frozen = (frozen_n > 0).then(|| make_header_for(&frozen_pane_cols));

                // Body rows via GPUI uniform_list
                // virtualization, built by a factory so
                // frozen mode can render the pinned pane
                // and the scrolling pane from the same
                // per-entry builder. `pane_cols` are the
                // pane's `(display_ix, column_ix)` pairs;
                // `owns_row_a11y` marks the single pane
                // that emits GridRow semantics + actions
                // in frozen mode; `show_group_label`
                // labels group headers only in the pane
                // that owns the row (the rest pane gets an
                // identical-height blank strip).
                // `entries_segment` is this list's slice
                // of the full entry list (the pinned
                // frozen-rows strip or the scrolling
                // body); `entry_offset` is its global
                // start, used only to keep element ids
                // globally unique across segments. Data
                // payloads inside already carry global
                // data indices in both segments.
                let make_body_list = |pane_cols: Vec<(usize, usize)>,
                                      pane_width: f32,
                                      owns_row_a11y: bool,
                                      show_group_label: bool,
                                      entries_segment: Vec<DataGridViewEntry>,
                                      entry_offset: usize,
                                      list_id: ElementId,
                                      scroll: Option<UniformListScrollHandle>|
                 -> gpui::UniformList {
                    let rows = rows_cap.clone();
                    let view_map = view_map_cap.clone();
                    let entries = entries_segment;
                    let collapsed = collapsed_cap.clone();
                    let row_ids = row_ids_cap.clone();
                    let columns = columns_cap.clone();
                    let body_widths = widths.clone();
                    let body_gid = gid.clone();
                    let body_editor = render_editor_cap.clone();
                    let body_on_cell_edit = on_cell_edit_cap.clone();
                    let render_cell = render_cell_cap.clone();
                    let body_comp_id = comp_id.clone();
                    let body_colors = colors.clone();
                    let body_tokens = tokens.clone();
                    let body_on_select = on_select.clone();
                    let body_multi = multi_selected.clone();
                    let body_on_multi = on_multi_select.clone();
                    let body_handle = handle_cap.clone();
                    let body_anchor = selected;
                    let body_selected = selected;
                    let body_row_height = row_height;
                    let body_focus = focus_handle_cap.clone();
                    let body_edit_keys = edit_keys_cap;
                    let body =
                        uniform_list(list_id, entries.len(), move |range, window, cx| {
                            let mut out = Vec::with_capacity(range.end.saturating_sub(range.start));
                            for local_ix in range {
                                // Global entry position (element
                                // ids only); the interaction index
                                // is the entry's `data_ix` payload.
                                let entry_ix = entry_offset + local_ix;
                                // Entry index -> interaction index:
                                // data rows unwrap to their visible
                                // `data_ix` (all selection/keyboard/
                                // semantic/click logic below uses only
                                // that); group headers render inert
                                // and `continue` before any of it.
                                let (row_ix, group_header) = match &entries[local_ix] {
                                    DataGridViewEntry::Data { data_ix } => (*data_ix, None),
                                    DataGridViewEntry::Group { key, count } => {
                                        (0, Some((key.clone(), *count)))
                                    }
                                };
                                if let Some((key, count)) = group_header {
                                    let display_key = if key.is_empty() { "(blank)" } else { &key };
                                    let label = if data_grid_group_is_collapsed(&key, &collapsed) {
                                        format!("▸ {display_key} ({count})")
                                    } else {
                                        format!("{display_key} ({count})")
                                    };
                                    let header_row = div()
                                        .id(ElementId::NamedChild(
                                            Arc::new(ElementId::NamedChild(
                                                Arc::new(body_comp_id.clone()),
                                                "group-header".into(),
                                            )),
                                            entry_ix.to_string().into(),
                                        ))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .h(body_row_height)
                                        .bg(body_colors.get(SemanticColor::Muted))
                                        .text_color(body_colors.get(SemanticColor::MutedForeground))
                                        .child(
                                            div()
                                                .w(px(pane_width.max(1.0)))
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .px(body_tokens.spacing(2.0))
                                                .child(if show_group_label {
                                                    label.clone()
                                                } else {
                                                    String::new()
                                                }),
                                        );
                                    if show_group_label {
                                        let mut header_info =
                                            crate::accessibility::AccessibilityInfo::for_role(
                                                crate::accessibility::SemanticRole::StaticText,
                                            );
                                        header_info.name = Some(label.into());
                                        out.push(crate::accessibility::wrap_accessible(
                                            header_row.into_any_element(),
                                            header_info,
                                            None,
                                        ));
                                    } else {
                                        out.push(header_row.into_any_element());
                                    }
                                    continue;
                                }
                                let row = &rows[row_ix];
                                let is_selected =
                                    body_selected == Some(row_ix) || body_multi.contains(&row_ix);
                                let mut row_element = div()
                                    .id(ElementId::NamedChild(
                                        Arc::new(ElementId::NamedChild(
                                            Arc::new(body_comp_id.clone()),
                                            "row".into(),
                                        )),
                                        row_ix.to_string().into(),
                                    ))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .h(body_row_height)
                                    .cursor(if body_on_select.is_some() || body_handle.is_some() {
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
                                            .w(px(pane_width.max(1.0)))
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .children(pane_cols.iter().copied().filter_map(
                                                |(display_ix, column_ix)| {
                                                    let column = columns.get(column_ix)?;
                                                    // Renderer/editor/edit callbacks
                                                    // keep original row indices; only
                                                    // selection/a11y use filtered `row_ix`.
                                                    let original_row_ix = view_map
                                                        .get(row_ix)
                                                        .copied()
                                                        .unwrap_or(row_ix);
                                                    let text = row
                                                        .get(column_ix)
                                                        .cloned()
                                                        .unwrap_or_default();
                                                    let cell_width = body_widths
                                                        .get(column_ix)
                                                        .copied()
                                                        .unwrap_or(column.width)
                                                        .max(1.0);
                                                    let is_editing = body_editor.is_some()
                                    && body_gid.as_ref().is_some_and(|gid| {
                                        window.with_element_state::<DataGridRuntime, bool>(
                                            gid,
                                            |state, _window| {
                                                let state = state.unwrap_or_default();
                                                (
                                                    state.editing
                                                        == Some((original_row_ix, column_ix)),
                                                    state,
                                                )
                                            },
                                        )
                                    });
                                                    let mut cell_element = if is_editing
                                                        && let Some(editor) = &body_editor
                                                    {
                                                        let commit = grid_edit_commit(
                                                            body_gid.clone(),
                                                            body_on_cell_edit.clone(),
                                                            body_focus.clone(),
                                                            body_edit_keys,
                                                            original_row_ix,
                                                            column_ix,
                                                        );
                                                        let cancel = grid_edit_cancel(
                                                            body_gid.clone(),
                                                            body_focus.clone(),
                                                            body_edit_keys,
                                                        );
                                                        editor(
                                                            original_row_ix,
                                                            column_ix,
                                                            &text,
                                                            commit,
                                                            cancel,
                                                            window,
                                                            cx,
                                                        )
                                                    } else if let Some(renderer) = &render_cell {
                                                        renderer(
                                                            &text,
                                                            original_row_ix,
                                                            column_ix,
                                                            window,
                                                            cx,
                                                        )
                                                    } else {
                                                        let mut cell_div = div()
                                                            .flex()
                                                            .flex_none()
                                                            .w(px(cell_width))
                                                            .items_center()
                                                            .px(body_tokens.spacing(2.0))
                                                            .child(text.clone());
                                                        cell_div = match column.align {
                                                            GridAlign::Start => {
                                                                cell_div.justify_start()
                                                            }
                                                            GridAlign::Center => {
                                                                cell_div.justify_center()
                                                            }
                                                            GridAlign::End => {
                                                                cell_div.justify_end()
                                                            }
                                                        };
                                                        cell_div.into_any_element()
                                                    };
                                                    if body_editor.is_some()
                                                        && !is_editing
                                                        && let Some(cell_gid) = &body_gid
                                                    {
                                                        let edit_gid = cell_gid.clone();
                                                        cell_element = div()
                                                    .id((
                                                        body_comp_id.clone(),
                                                        format!("cell-{row_ix}-{column_ix}"),
                                                    ))
                                                    .flex_none()
                                                    .on_click(move |event, window, _cx| {
                                                        let double = matches!(
                                                            event,
                                                            gpui::ClickEvent::Mouse(mouse)
                                                                if mouse.up.click_count >= 2
                                                        );
                                                        if double {
                                                            window.with_element_state::<
                                                    DataGridRuntime,
                                                    (),
                                                >(
                                                    &edit_gid,
                                                    |state, _window| {
                                                        let mut state =
                                                            state.unwrap_or_default();
                                                        state.editing = Some((
                                                            original_row_ix,
                                                            column_ix,
                                                        ));
                                                        ((), state)
                                                    },
                                                );
                                                            crate::motion::request_frame_coalesced(
                                                                window,
                                                            );
                                                        }
                                                    })
                                                    .child(cell_element)
                                                    .into_any_element();
                                                    }
                                                    let mut cell_info =
                                                crate::accessibility::AccessibilityInfo::for_role(
                                                    crate::accessibility::SemanticRole::GridCell,
                                                );
                                                    cell_info.name = Some(text.into());
                                                    cell_info.grid_row = Some(
                                                        i32::try_from(row_ix).unwrap_or(i32::MAX),
                                                    );
                                                    cell_info.grid_column = Some(
                                                        i32::try_from(display_ix)
                                                            .unwrap_or(i32::MAX),
                                                    );
                                                    cell_info.grid_row_span = Some(1);
                                                    cell_info.grid_column_span = Some(1);
                                                    Some(crate::accessibility::wrap_accessible(
                                                        cell_element,
                                                        cell_info,
                                                        None,
                                                    ))
                                                },
                                            )),
                                    );
                                if is_selected {
                                    row_element = row_element.bg(body_colors.primary);
                                }
                                if body_on_select.is_some()
                                    || body_on_multi.is_some()
                                    || body_handle.is_some()
                                {
                                    let single = body_on_select.clone();
                                    let multi = body_on_multi.clone();
                                    let current_multi = body_multi.clone();
                                    let row_handle = body_handle.clone();
                                    let anchor = body_anchor;
                                    row_element = row_element.on_click(move |event, window, cx| {
                                        let modifiers = match event {
                                            gpui::ClickEvent::Mouse(mouse) => mouse.up.modifiers,
                                            _ => gpui::Modifiers::default(),
                                        };
                                        // Ctrl/Cmd+click toggle and
                                        // Shift+click range update the
                                        // multi-selection: write through
                                        // the handle when present, fire
                                        // the callback when set (either
                                        // alone suffices — uncontrolled
                                        // grids need no callback).
                                        if modifiers.secondary(cx)
                                            && (multi.is_some() || row_handle.is_some())
                                        {
                                            let mut next = current_multi.clone();
                                            if let Some(pos) =
                                                next.iter().position(|&r| r == row_ix)
                                            {
                                                next.remove(pos);
                                            } else {
                                                next.push(row_ix);
                                            }
                                            next.sort_unstable();
                                            if let Some(handle) = &row_handle {
                                                handle.set_multi_selected(next.clone());
                                            }
                                            if let Some(multi) = &multi {
                                                multi(next, window, cx);
                                            }
                                            return;
                                        }
                                        if modifiers.shift
                                            && (multi.is_some() || row_handle.is_some())
                                        {
                                            let anchor_row = anchor.unwrap_or(row_ix);
                                            let (lo, hi) = if anchor_row <= row_ix {
                                                (anchor_row, row_ix)
                                            } else {
                                                (row_ix, anchor_row)
                                            };
                                            let next: Vec<usize> = (lo..=hi).collect();
                                            if let Some(handle) = &row_handle {
                                                handle.set_multi_selected(next.clone());
                                            }
                                            if let Some(multi) = &multi {
                                                multi(next, window, cx);
                                            }
                                            return;
                                        }
                                        if let Some(handle) = &row_handle {
                                            handle.set_selected(Some(row_ix));
                                        }
                                        if let Some(handler) = &single {
                                            handler(row_ix, window, cx);
                                        }
                                    });
                                }
                                let mut row_info =
                                    crate::accessibility::AccessibilityInfo::for_role(
                                        crate::accessibility::SemanticRole::GridRow,
                                    );
                                row_info.grid_row = Some(i32::try_from(row_ix).unwrap_or(i32::MAX));
                                row_info.grid_row_span = Some(1);
                                row_info.grid_column_span = Some(1);
                                row_info.selected = Some(is_selected);
                                // Stable row identity (opt-in): a
                                // valid `row_ids` entry becomes the
                                // GridRow node name (visible index ->
                                // original -> id).
                                if let Some(ids) = &row_ids {
                                    let original_row_ix =
                                        view_map.get(row_ix).copied().unwrap_or(row_ix);
                                    if let Some(id) = ids.get(original_row_ix)
                                        && !id.is_empty()
                                    {
                                        row_info.name = Some(id.clone().into());
                                    }
                                }
                                let row_handler: crate::semantic_actions::SemanticActionHandler =
                                    {
                                        let handler = body_on_select.clone();
                                        let multi = body_on_multi.clone();
                                        let current_multi = body_multi.clone();
                                        let row_handle = body_handle.clone();
                                        Rc::new(move |action, _bounds, window, cx| {
                                            use crate::semantic_actions::SemanticAction;
                                            // Handle write-through comes
                                            // first; the callback fires too
                                            // when set. Either alone is
                                            // enough to support the action.
                                            match action {
                            SemanticAction::Select | SemanticAction::Invoke => {
                                let mut selection_applied = false;
                                if let Some(handle) = &row_handle {
                                    handle.set_selected(Some(row_ix));
                                    selection_applied = true;
                                }
                                if let Some(handler) = &handler {
                                    handler(row_ix, window, cx);
                                    selection_applied = true;
                                }
                                if selection_applied {
                                    Ok(())
                                } else {
                                    Err(crate::semantic_actions::ActionError::Unsupported)
                                }
                            },
                            SemanticAction::AddToSelection => {
                                if multi.is_none() && row_handle.is_none() {
                                    return Err(crate::semantic_actions::ActionError::Unsupported);
                                }
                                let mut next = current_multi.clone();
                                if !next.contains(&row_ix) {
                                    next.push(row_ix);
                                    next.sort_unstable();
                                }
                                if let Some(handle) = &row_handle {
                                    handle.set_multi_selected(next.clone());
                                }
                                if let Some(multi) = &multi {
                                    multi(next, window, cx);
                                }
                                Ok(())
                            },
                            SemanticAction::RemoveFromSelection => {
                                if multi.is_none() && row_handle.is_none() {
                                    return Err(crate::semantic_actions::ActionError::Unsupported);
                                }
                                let mut next = current_multi.clone();
                                next.retain(|&r| r != row_ix);
                                if let Some(handle) = &row_handle {
                                    handle.set_multi_selected(next.clone());
                                }
                                if let Some(multi) = &multi {
                                    multi(next, window, cx);
                                }
                                Ok(())
                            },
                            _ => Err(crate::semantic_actions::ActionError::Unsupported),
                        }
                                        })
                                    };
                                // Frozen mode: only the owning pane
                                // emits the GridRow node + semantic
                                // actions (exactly one per data row);
                                // the other pane's row is a plain
                                // container (its cells still carry
                                // GridCell nodes above).
                                if owns_row_a11y {
                                    out.push(crate::accessibility::wrap_accessible_with_actions(
                                        row_element.into_any_element(),
                                        row_info,
                                        None,
                                        row_handler,
                                    ));
                                } else {
                                    out.push(row_element.into_any_element());
                                }
                            }
                            out
                        })
                        .h_full();
                    match scroll {
                        Some(handle) => body.track_scroll(&handle),
                        None => body,
                    }
                };

                // `shared_scroll` (computed above) is passed
                // to every pane list: in frozen mode both
                // panes track the SAME handle, and GPUI
                // stores one shared scroll-offset cell per
                // handle, so both lists derive the same
                // visible entry range each frame.
                let wrap_body = |list: gpui::UniformList| -> gpui::Div {
                    div().flex_1().min_h(px(0.0)).child(list)
                };
                // Frozen-rows pinned strip: fixed-height
                // (exactly `frozen_rows_n` entries tall —
                // pinned entries include any group headers
                // in the prefix), same entry factory, no
                // scroll handle. Absent when `== 0`.
                let pinned_height = (f32::from(row_height) * frozen_rows_n as f32).max(1.0);
                let make_pinned = |pane_cols: Vec<(usize, usize)>,
                                   pane_width: f32,
                                   owns_row_a11y: bool,
                                   show_group_label: bool,
                                   list_id: ElementId|
                 -> Option<gpui::Div> {
                    if frozen_rows_n == 0 {
                        return None;
                    }
                    Some(
                        div()
                            .flex_none()
                            .h(px(pinned_height))
                            .border_b_1()
                            .border_color(colors.get(SemanticColor::Border))
                            .child(make_body_list(
                                pane_cols,
                                pane_width,
                                owns_row_a11y,
                                show_group_label,
                                pinned_entries_cap.clone(),
                                0,
                                list_id,
                                None,
                            )),
                    )
                };
                let (body_wrap_main, pinned_wrap_main, body_wrap_frozen, pinned_wrap_frozen) =
                    if frozen_n == 0 {
                        (
                            wrap_body(make_body_list(
                                all_pane_cols.clone(),
                                total_width,
                                true,
                                true,
                                body_entries_cap.clone(),
                                frozen_rows_n,
                                gpui::ElementId::NamedChild(
                                    Arc::new(comp_id.clone()),
                                    "body".into(),
                                ),
                                shared_scroll.clone(),
                            )),
                            make_pinned(
                                all_pane_cols.clone(),
                                total_width,
                                true,
                                true,
                                gpui::ElementId::NamedChild(
                                    Arc::new(comp_id.clone()),
                                    "body-pinned".into(),
                                ),
                            ),
                            None,
                            None,
                        )
                    } else {
                        (
                            wrap_body(make_body_list(
                                rest_pane_cols.clone(),
                                rest_width,
                                false,
                                false,
                                body_entries_cap.clone(),
                                frozen_rows_n,
                                gpui::ElementId::NamedChild(
                                    Arc::new(comp_id.clone()),
                                    "body".into(),
                                ),
                                shared_scroll.clone(),
                            )),
                            make_pinned(
                                rest_pane_cols.clone(),
                                rest_width,
                                false,
                                false,
                                gpui::ElementId::NamedChild(
                                    Arc::new(comp_id.clone()),
                                    "body-pinned".into(),
                                ),
                            ),
                            Some(wrap_body(make_body_list(
                                frozen_pane_cols.clone(),
                                frozen_width,
                                true,
                                true,
                                body_entries_cap.clone(),
                                frozen_rows_n,
                                gpui::ElementId::NamedChild(
                                    Arc::new(comp_id.clone()),
                                    "body-frozen".into(),
                                ),
                                shared_scroll.clone(),
                            ))),
                            make_pinned(
                                frozen_pane_cols.clone(),
                                frozen_width,
                                true,
                                true,
                                gpui::ElementId::NamedChild(
                                    Arc::new(comp_id.clone()),
                                    "body-frozen-pinned".into(),
                                ),
                            ),
                        )
                    };

                // Data-row count for keyboard navigation:
                // filtered positions only — group headers
                // are not counted, so arrows skip them by
                // construction (module index contract).
                let row_count = rows_cap.len();
                let mut main_column = div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.0))
                    .child(header_main);
                if let Some(pinned) = pinned_wrap_main {
                    main_column = main_column.child(pinned);
                }
                let main_column = main_column.child(body_wrap_main);
                // `column` is the handler host (drag-move /
                // mouse-up / focus / keys): the horizontal
                // scroller in the unfrozen layout, the
                // outer pinned+scrolling row when frozen.
                // It is an ancestor of every header cell in
                // both layouts, matching the dispatch the
                // previous single-column layout relied on.
                let mut column = if frozen_n == 0 {
                    div()
                        .id((comp_id.clone(), "scroll-x"))
                        .overflow_x_scroll()
                        .h_full()
                        .child(
                            div()
                                .w(content_width)
                                .h_full()
                                .flex()
                                .flex_col()
                                .child(main_column),
                        )
                } else {
                    let mut frozen_column = div()
                        .flex()
                        .flex_col()
                        .flex_none()
                        .w(px(frozen_width.max(1.0)))
                        .h_full()
                        .child(header_frozen.expect("frozen_n > 0 implies a frozen header"));
                    if let Some(pinned) = pinned_wrap_frozen {
                        frozen_column = frozen_column.child(pinned);
                    }
                    let frozen_column = frozen_column
                        .child(body_wrap_frozen.expect("frozen_n > 0 implies a frozen body"));
                    div()
                        .id(comp_id.clone())
                        .flex()
                        .flex_row()
                        .flex_1()
                        .min_h(px(0.0))
                        .h_full()
                        .child(frozen_column)
                        .child(
                            div()
                                .id((comp_id.clone(), "scroll-x"))
                                .overflow_x_scroll()
                                .flex_1()
                                .min_h(px(0.0))
                                .h_full()
                                .child(
                                    div()
                                        .w(px(rest_width.max(1.0)))
                                        .h_full()
                                        .flex()
                                        .flex_col()
                                        .child(main_column),
                                ),
                        )
                };
                if (resizable_cap || reorderable_cap)
                    && let Some(drag_gid) = &gid
                {
                    if resizable_cap {
                        let move_gid = drag_gid.clone();
                        let move_defaults = defaults_cap.clone();
                        column = column.on_drag_move::<GridColumnResizeDrag>({
                            move |event: &DragMoveEvent<GridColumnResizeDrag>, window, _cx| {
                                let pos_x = f32::from(event.event.position.x);
                                window.with_element_state::<DataGridRuntime, ()>(
                                    &move_gid,
                                    |state, _window| {
                                        let mut state = state.unwrap_or_default();
                                        if let Some((col, start_x, base)) = state.resize
                                            && col < move_defaults.len()
                                        {
                                            if state.widths.len() != move_defaults.len() {
                                                state.widths.clone_from(&move_defaults);
                                            }
                                            let min_width = GRID_MIN_COLUMN_WIDTH.min(base);
                                            let next = (base + (pos_x - start_x)).max(min_width);
                                            if next.is_finite() {
                                                state.widths[col] = next;
                                            }
                                        }
                                        ((), state)
                                    },
                                );
                                crate::motion::request_frame_coalesced(window);
                            }
                        });
                    }
                    if reorderable_cap {
                        let reorder_move_gid = drag_gid.clone();
                        // Effective widths, original-indexed; mapped
                        // through the order in effect at drag start
                        // (the order only changes on drop).
                        let move_widths = widths.clone();
                        let move_count = move_widths.len();
                        column = column.on_drag_move::<GridColumnReorderDrag>({
                            move |event: &DragMoveEvent<GridColumnReorderDrag>, window, _cx| {
                                let pos_x = f32::from(event.event.position.x);
                                window.with_element_state::<DataGridRuntime, ()>(
                                    &reorder_move_gid,
                                    |state, _window| {
                                        let mut state = state.unwrap_or_default();
                                        if let Some((from, start_x, _)) = state.reorder {
                                            let current =
                                                effective_order(&state.column_order, move_count);
                                            let display_widths: Vec<f32> = current
                                                .iter()
                                                .map(|&col| {
                                                    move_widths.get(col).copied().unwrap_or(1.0)
                                                })
                                                .collect();
                                            let target = data_grid_reorder_target(
                                                from,
                                                pos_x - start_x,
                                                &display_widths,
                                            );
                                            state.reorder = Some((from, start_x, target));
                                        }
                                        ((), state)
                                    },
                                );
                                crate::motion::request_frame_coalesced(window);
                            }
                        });
                    }
                    let up_gid = drag_gid.clone();
                    let up_owner = capture_owner.clone();
                    let up_reorder_owner = reorder_capture_owner.clone();
                    let up_reorder = on_reorder_cap.clone();
                    let up_reorderable = reorderable_cap;
                    let up_count = widths.len();
                    column = column.on_mouse_up(
                        MouseButton::Left,
                        move |_event: &MouseUpEvent, window, cx| {
                            crate::pointer_capture::release(window, &up_owner);
                            crate::pointer_capture::release(window, &up_reorder_owner);
                            let committed = window
                                .with_element_state::<DataGridRuntime, Option<Vec<usize>>>(
                                    &up_gid,
                                    |state, _window| {
                                        let mut state = state.unwrap_or_default();
                                        state.resize = None;
                                        let mut committed = None;
                                        let drag = state.reorder.take();
                                        if up_reorderable
                                            && let Some((from, _start_x, to)) = drag
                                            && to != from
                                        {
                                            let current =
                                                effective_order(&state.column_order, up_count);
                                            let next =
                                                data_grid_apply_column_reorder(&current, from, to);
                                            if next != current {
                                                state.column_order.clone_from(&next);
                                                state.suppress_sort_click = true;
                                                committed = Some(next);
                                            }
                                        }
                                        (committed, state)
                                    },
                                );
                            if let (Some(handler), Some(new_order)) = (&up_reorder, committed) {
                                handler(new_order, window, cx);
                            }
                        },
                    );
                }
                if let Some(focus) = &focus_handle_cap {
                    column = column.track_focus(focus).tab_stop(true);
                    let ring = colors.focus_ring;
                    column = column.focus(move |style| style.border_color(ring));
                }
                // Keyboard sort sink: the same condition
                // the header click-sort attaches under
                // (owner `on_sort`, `on_multi_sort`, or
                // the uncontrolled handle).
                let sort_sink =
                    on_sort.is_some() || on_multi_sort_cap.is_some() || handle_cap.is_some();
                if focus_handle_cap.is_some()
                    && (on_select.is_some()
                        || on_multi_select.is_some()
                        || on_edit_key_cap.is_some()
                        || sort_sink)
                {
                    let handler = on_select.clone();
                    let multi = on_multi_select.clone();
                    let key_handle = handle_cap.clone();
                    let current = selected;
                    let current_multi = multi_selected.clone();
                    let edit_key_handler = on_edit_key_cap.clone();
                    let edit_key_gid = gid.clone();
                    let edit_key_focus = focus_handle_cap.clone();
                    let edit_key_on_edit = on_cell_edit_cap.clone();
                    let sort_handler = on_sort.clone();
                    let sort_state = sort;
                    let sort_focus = sort_focus_now;
                    let sort_focus_gid = gid.clone();
                    let sort_order = order.clone();
                    let sort_columns = columns_cap.clone();
                    column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                        // Grid-level edit keys (opt-in, see
                        // `DataGrid::on_edit_key`): only while
                        // an owner editor is active. The grid
                        // cannot read owner entity text, so it
                        // hands the callback fresh commit/cancel
                        // closures (with focus restore) and stops
                        // propagation; the owner reads its entity
                        // and commits/cancels through them.
                        if edit_keys_cap && let Some(edit_handler) = &edit_key_handler {
                            let edit_key = match event.keystroke.key.as_str() {
                                "enter" => Some(GridEditKey::Enter),
                                "escape" => Some(GridEditKey::Escape),
                                _ => None,
                            };
                            if let (Some(key), Some(edit_gid)) = (edit_key, &edit_key_gid) {
                                let editing = window
                                    .with_element_state::<DataGridRuntime, Option<(usize, usize)>>(
                                        edit_gid,
                                        |state, _window| {
                                            let state = state.unwrap_or_default();
                                            (state.editing, state)
                                        },
                                    );
                                if let Some((edit_row, edit_col)) = editing {
                                    let commit = grid_edit_commit(
                                        Some(edit_gid.clone()),
                                        edit_key_on_edit.clone(),
                                        edit_key_focus.clone(),
                                        true,
                                        edit_row,
                                        edit_col,
                                    );
                                    let cancel = grid_edit_cancel(
                                        Some(edit_gid.clone()),
                                        edit_key_focus.clone(),
                                        true,
                                    );
                                    cx.stop_propagation();
                                    edit_handler(
                                        key, edit_row, edit_col, commit, cancel, window, cx,
                                    );
                                    return;
                                }
                            }
                        }
                        if event.keystroke.key.as_str() == "space"
                            && event.keystroke.modifiers.secondary(cx)
                        {
                            if row_count > 0 && (multi.is_some() || key_handle.is_some()) {
                                let row_ix = current.unwrap_or(0).min(row_count - 1);
                                let mut next = current_multi.clone();
                                if let Some(pos) = next.iter().position(|&r| r == row_ix) {
                                    next.remove(pos);
                                } else {
                                    next.push(row_ix);
                                }
                                next.sort_unstable();
                                if let Some(handle) = &key_handle {
                                    handle.set_multi_selected(next.clone());
                                }
                                if let Some(multi) = &multi {
                                    multi(next, window, cx);
                                }
                            }
                            return;
                        }
                        // Keyboard sort cursor: Left/Right
                        // move it over the sortable columns
                        // in display order (wrapping at both
                        // ends); Enter/Space sorts by the
                        // focused column with header-click
                        // semantics (uncontrolled handle
                        // write + owner `on_sort`). The
                        // cursor lives in element state and
                        // the focused header shows an inset
                        // ring (see `make_header_cell`).
                        if sort_sink {
                            let key = event.keystroke.key.as_str();
                            if matches!(key, "left" | "right" | "enter" | "space") {
                                let sortable: Vec<usize> = sort_order
                                    .iter()
                                    .copied()
                                    .filter(|&col| {
                                        sort_columns.get(col).is_some_and(|column| column.sortable)
                                    })
                                    .collect();
                                if !sortable.is_empty() {
                                    if key == "left" || key == "right" {
                                        let delta = if key == "left" { -1isize } else { 1isize };
                                        let next_focus = match sort_focus {
                                            Some(current) => sortable
                                                .iter()
                                                .position(|&col| col == current)
                                                .map_or(sortable[0], |pos| {
                                                    let len = isize::try_from(sortable.len())
                                                        .unwrap_or(isize::MAX);
                                                    let next = (isize::try_from(pos)
                                                        .unwrap_or(isize::MAX)
                                                        + delta)
                                                        .rem_euclid(len);
                                                    sortable[usize::try_from(next).unwrap_or(0)]
                                                }),
                                            None => sortable[0],
                                        };
                                        if let Some(gid) = &sort_focus_gid {
                                            window.with_element_state::<DataGridRuntime, ()>(
                                                gid,
                                                |state, _window| {
                                                    let mut state = state.unwrap_or_default();
                                                    state.sort_focus = Some(next_focus);
                                                    ((), state)
                                                },
                                            );
                                        }
                                        crate::motion::request_frame_coalesced(window);
                                        return;
                                    }
                                    // Enter / Space: sort by
                                    // the cursor (falling
                                    // back to the first
                                    // sortable column), with
                                    // header-click
                                    // semantics.
                                    let column_ix = sort_focus
                                        .filter(|col| sortable.contains(col))
                                        .unwrap_or(sortable[0]);
                                    let next_direction = match sort_state {
                                        Some(state) if state.column == Some(column_ix) => {
                                            state.direction.toggled()
                                        }
                                        _ => SortDirection::Ascending,
                                    };
                                    if let Some(handle) = &key_handle {
                                        handle.set_sort(Some(SortState {
                                            column: Some(column_ix),
                                            direction: next_direction,
                                        }));
                                    }
                                    if let Some(handler) = &sort_handler {
                                        handler(column_ix, next_direction, window, cx);
                                    }
                                    return;
                                }
                            }
                        }
                        let next = match event.keystroke.key.as_str() {
                            "down" => Some(current.unwrap_or(0).saturating_add(1)),
                            "up" => Some(current.unwrap_or(0).saturating_sub(1)),
                            "pagedown" => Some(current.unwrap_or(0).saturating_add(10)),
                            "pageup" => Some(current.unwrap_or(0).saturating_sub(10)),
                            "home" => Some(0),
                            "end" => Some(row_count.saturating_sub(1)),
                            _ => None,
                        };
                        if let Some(next) = next
                            && row_count > 0
                        {
                            let next = next.min(row_count - 1);
                            if let Some(handle) = &key_handle {
                                handle.set_selected(Some(next));
                            }
                            if let Some(handler) = &handler {
                                handler(next, window, cx);
                            }
                        }
                    });
                }
                styles_cap
                    .apply_all(column, &theme_cap, false)
                    .into_any_element()
            },
        );
        let element = DataGridElement {
            id: comp_id_outer.clone(),
            default_widths,
            build,
            child: None,
        }
        .into_element()
        .into_any_element();
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                element,
                Some(&comp_id_outer),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            self.accessibility.clone(),
            self.focus_handle.clone(),
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for DataGridConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for DataGridConfig {
    fn merged(self, other: DataGridConfig) -> DataGridConfig {
        DataGridConfig {
            row_height: other.row_height.or(self.row_height),
            frozen_columns: other.frozen_columns.or(self.frozen_columns),
            frozen_rows: other.frozen_rows.or(self.frozen_rows),
            // Set-wins: `other`'s grouping column replaces
            // `self`'s; `None` keeps `self`'s (a config
            // cannot clear grouping — see type docs).
            group_by: other.group_by.or(self.group_by),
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
