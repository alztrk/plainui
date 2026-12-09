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
//! - Cell editing ([`DataGrid::edit_renderer`] +
//!   [`DataGrid::on_cell_edit`]): double-clicking a cell
//!   swaps it for the owner's editor element (the owner owns
//!   the `TextInputState` entity store keyed by `(row, col)`;
//!   the grid never constructs entities). The editor wires
//!   Enter/blur to the commit closure it is handed and
//!   Escape to the cancel closure — the grid only renders
//!   the editor and clears the editing cell on either.

use crate::semantic::SemanticColor;
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, Context, CursorStyle, DragMoveEvent, Element as GpuiElement,
    ElementId, FocusHandle, GlobalElementId, InspectorElementId, InteractiveElement, IntoElement,
    KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Render,
    StatefulInteractiveElement, Styled, UniformListScrollHandle, Window, div, px, uniform_list,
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
pub fn sort_rows_multi(rows: &mut Vec<Vec<String>>, keys: &[(usize, SortDirection)]) {
    if keys.is_empty() {
        return;
    }
    rows.sort_by(|a, b| {
        for &(column, direction) in keys {
            let left = a.get(column).map(String::as_str).unwrap_or("");
            let right = b.get(column).map(String::as_str).unwrap_or("");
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
    render_cell: Option<GridCellRenderer>,
    render_editor: Option<GridCellEditorRenderer>,
    on_cell_edit: Option<GridCellEditHandler>,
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
            multi_sort_keys: Vec::new(),
            on_multi_sort: None,
            resizable: false,
            render_cell: None,
            render_editor: None,
            on_cell_edit: None,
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
    /// Cell currently in edit mode, if any.
    editing: Option<(usize, usize)>,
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

/// Invisible drag ghost rendered at the cursor during a resize.
struct GridColumnResizeGhost;

impl Render for GridColumnResizeGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Stateful wrapper around the grid body: reads the persisted
/// column widths from element state in `request_layout` and
/// rebuilds the grid with them (the `FocusWatcher`/overlay
/// pattern — `IntoElement` itself has no window). The build
/// closure also receives the `GlobalElementId` so drag/edit
/// handlers built inside it can write back to the same state.
struct DataGridElement {
    id: ElementId,
    default_widths: Vec<f32>,
    build: Rc<dyn Fn(Vec<f32>, Option<GlobalElementId>, &mut Window, &mut App) -> AnyElement>,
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
        let widths = match id {
            Some(gid) => {
                window.with_element_state::<DataGridRuntime, Vec<f32>>(gid, |state, _window| {
                    let state = state.unwrap_or_default();
                    (effective_widths(&state.widths, &self.default_widths), state)
                })
            }
            None => self.default_widths.clone(),
        };
        let mut child = (self.build)(widths, id.cloned(), window, cx);
        let child_layout = child.request_layout(window, cx);
        self.child = Some(child);
        let mut style = gpui::Style::default();
        style.position = gpui::Position::Relative;
        style.display = gpui::Display::Flex;
        style.size.width = gpui::relative(1.0).into();
        style.size.height = gpui::relative(1.0).into();
        (window.request_layout(style, [child_layout], cx), ())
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

impl IntoElement for DataGridElement {
    type Element = DataGridElement;

    fn into_element(self) -> DataGridElement {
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
        let comp_id_outer = comp_id.clone();
        let row_height = px(self.row_height.max(1.0));
        let selected = self.selected;
        let sort = self.sort;
        let on_select = self.on_select.clone();
        let on_sort = self.on_sort.clone();
        let multi_selected = self.multi_selected.clone();
        let on_multi_select = self.on_multi_select.clone();
        // Captures for the rebuild closure run by
        // `DataGridElement::request_layout` (element state
        // has no window at `into_element` time; see there).
        let columns_cap = self.columns.clone();
        let rows_cap = self.rows.clone();
        let scroll_handle_cap = self.scroll_handle.clone();
        let focus_handle_cap = self.focus_handle.clone();
        let styles_cap = self.styles;
        let theme_cap = theme.clone();
        let multi_sort_keys_cap = self.multi_sort_keys.clone();
        let on_multi_sort_cap = self.on_multi_sort.clone();
        let resizable_cap = self.resizable;
        let render_cell_cap = self.render_cell.clone();
        let render_editor_cap = self.render_editor.clone();
        let on_cell_edit_cap = self.on_cell_edit.clone();
        let capture_owner = format!("datagrid-column-resize:{comp_id:?}");
        let default_widths: Vec<f32> = self
            .columns
            .iter()
            .map(|column| column.width.max(1.0))
            .collect();
        let defaults_cap = default_widths.clone();
        let build: Rc<
            dyn Fn(Vec<f32>, Option<GlobalElementId>, &mut Window, &mut App) -> AnyElement,
        > = Rc::new(
            move |widths: Vec<f32>,
                  gid: Option<GlobalElementId>,
                  _window: &mut Window,
                  _cx: &mut App|
                  -> AnyElement {
                let total_width: f32 = widths.iter().sum();
                let content_width = px(total_width.max(1.0));

                // Header row (index -1 in the a11y tree).
                let mut header = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .border_b_1()
                    .border_color(colors.get(SemanticColor::Border));
                for (column_ix, column) in columns_cap.iter().enumerate() {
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
                        label.push_str(&format!(
                            " {}{}",
                            match secondary_dir {
                                SortDirection::Ascending => "↑",
                                SortDirection::Descending => "↓",
                            },
                            secondary_pos + 2
                        ));
                    }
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
                        .w(px(column_width))
                        .items_center()
                        .px(tokens.spacing(2.0))
                        .py(tokens.spacing(2.0))
                        .text_color(colors.get(SemanticColor::MutedForeground))
                        .cursor(
                            if column.sortable && (on_sort.is_some() || on_multi_sort_cap.is_some())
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
                                move |event: &MouseDownEvent, window, _cx| {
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
                    if column.sortable {
                        if on_sort.is_some() || on_multi_sort_cap.is_some() {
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
                            cell = cell.on_click(move |event, window, cx| {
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
                                if let Some(handler) = &handler {
                                    handler(column_ix, next_direction, window, cx);
                                }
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
                let rows = rows_cap.clone();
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
                                    .children(columns.iter().enumerate().map(
                                        |(column_ix, column)| {
                                            let text =
                                                row.get(column_ix).cloned().unwrap_or_default();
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
                                                    state.editing == Some((row_ix, column_ix)),
                                                    state,
                                                )
                                            },
                                        )
                                    });
                                            let mut cell_element = if is_editing
                                                && let Some(editor) = &body_editor
                                            {
                                                let commit_gid = body_gid.clone();
                                                let commit_handler = body_on_cell_edit.clone();
                                                let commit: GridEditCommit =
                                                    Rc::new(move |new_text: String, window, cx| {
                                                        if let Some(gid) = &commit_gid {
                                                            window.with_element_state::<
                                                    DataGridRuntime,
                                                    (),
                                                >(gid, |state, _window| {
                                                    let mut state = state.unwrap_or_default();
                                                    state.editing = None;
                                                    ((), state)
                                                });
                                                        }
                                                        if let Some(handler) = &commit_handler {
                                                            handler(
                                                                row_ix, column_ix, new_text,
                                                                window, cx,
                                                            );
                                                        }
                                                        crate::motion::request_frame_coalesced(
                                                            window,
                                                        );
                                                    });
                                                let cancel_gid = body_gid.clone();
                                                let cancel: GridEditCancel =
                                                    Rc::new(move |window, _cx| {
                                                        if let Some(gid) = &cancel_gid {
                                                            window.with_element_state::<
                                                    DataGridRuntime,
                                                    (),
                                                >(gid, |state, _window| {
                                                    let mut state = state.unwrap_or_default();
                                                    state.editing = None;
                                                    ((), state)
                                                });
                                                        }
                                                        crate::motion::request_frame_coalesced(
                                                            window,
                                                        );
                                                    });
                                                editor(
                                                    row_ix, column_ix, &text, commit, cancel,
                                                    window, cx,
                                                )
                                            } else {
                                                match &render_cell {
                                                    Some(renderer) => renderer(
                                                        &text, row_ix, column_ix, window, cx,
                                                    ),
                                                    None => {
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
                                                    }
                                                }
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
                                                        state.editing =
                                                            Some((row_ix, column_ix));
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
                                            cell_info.grid_row = Some(row_ix as i32);
                                            cell_info.grid_column = Some(column_ix as i32);
                                            cell_info.grid_row_span = Some(1);
                                            cell_info.grid_column_span = Some(1);
                                            crate::accessibility::wrap_accessible(
                                                cell_element,
                                                cell_info,
                                                None,
                                            )
                                        },
                                    )),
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
                        let row_handler: crate::semantic_actions::SemanticActionHandler =
                            {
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
                if let Some(handle) = &scroll_handle_cap {
                    body = body.track_scroll(handle.clone());
                }
                let body_wrap = div().flex_1().min_h(px(0.0)).child(body);

                let row_count = rows_cap.len();
                let mut column = div()
                    .id(comp_id.clone())
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h(px(0.0))
                    .child(header)
                    .child(body_wrap);
                if resizable_cap && let Some(drag_gid) = &gid {
                    let move_gid = drag_gid.clone();
                    let move_defaults = defaults_cap.clone();
                    let up_gid = drag_gid.clone();
                    let up_owner = capture_owner.clone();
                    column = column
                        .on_drag_move::<GridColumnResizeDrag>({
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
                                                state.widths = move_defaults.clone();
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
                        })
                        .on_mouse_up(
                            MouseButton::Left,
                            move |_event: &MouseUpEvent, window, _cx| {
                                crate::pointer_capture::release(window, &up_owner);
                                window.with_element_state::<DataGridRuntime, ()>(
                                    &up_gid,
                                    |state, _window| {
                                        let mut state = state.unwrap_or_default();
                                        state.resize = None;
                                        ((), state)
                                    },
                                );
                            },
                        );
                }
                if let Some(focus) = &focus_handle_cap {
                    column = column.track_focus(focus).tab_stop(true);
                    let ring = colors.focus_ring;
                    column = column.focus(move |style| style.border_color(ring));
                }
                if focus_handle_cap.is_some() && (on_select.is_some() || on_multi_select.is_some())
                {
                    let handler = on_select.clone();
                    let multi = on_multi_select.clone();
                    let current = selected;
                    let current_multi = multi_selected.clone();
                    column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key.as_str() == "space"
                            && event.keystroke.modifiers.secondary()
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
                styles_cap
                    .apply_all(sized, &theme_cap, false)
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
