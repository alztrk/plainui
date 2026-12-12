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
//! (`selected` + `on_select`) by default, or uncontrolled via
//! [`Table::uncontrolled`] + [`TableHandle`] (the handle owns
//! `selected` and wins over the prop), with keyboard navigation via an
//! optional focus handle. Accessibility emits the same
//! Grid/GridRow/GridCell roles as DataGrid (header row index -1).
//!
//! Custom rendering (additive, all off by default): a
//! [`Table::cell_renderer`] replaces the default text content
//! of each body cell (the renderer receives the *original*
//! row/column indices into the slices given to
//! [`Table::new`], the cell text, and the resolved theme);
//! a [`Table::row_renderer`] replaces a whole row's interior
//! and takes precedence over `cell_renderer` (the row
//! container, selection tint/click, and the `GridRow`
//! semantic node still come from the table — see the
//! builder docs for the exact credentials retained/lost).
//! [`Table::header_slot`] / [`Table::footer_slot`] add an
//! owner element above the column header / below the body
//! without replacing either.
//!
//! Keyboard/focus audit: keyboard navigation exists only
//! when a [`Table::focus_handle`] is supplied (tab stop +
//! arrow/Page/Home/End handling on the container; see
//! [`Table::focus_handle`]). Without a handle there is no
//! tab stop and no key handling — mouse click and semantic
//! `Select` still work. This absence is by design (opt-in
//! focus), not an oversight.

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
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

/// Row selection handler receiving the selected row index.
pub type TableSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Table::uncontrolled`]:
/// clone the handle into the table each render; interactions
/// mutate it (and still fire `on_select` when set — the same
/// contract as `DataGridHandle`). The handle owns `selected`;
/// when present it wins over the controlled [`Table::selected`]
/// prop entirely (see [`Table::uncontrolled`]).
///
/// ```rust
/// use plainui::prelude::*;
/// let handle = TableHandle::new();
/// handle.set_selected(Some(2));
/// assert_eq!(handle.selected(), Some(2));
/// ```
#[derive(Clone, Debug, Default)]
pub struct TableHandle(Rc<RefCell<TableHandleState>>);

/// Mutable payload behind [`TableHandle`].
#[derive(Clone, Debug, Default)]
struct TableHandleState {
    selected: Option<usize>,
}

impl TableHandle {
    /// New empty handle (nothing selected).
    #[must_use]
    pub fn new() -> TableHandle {
        TableHandle::default()
    }

    /// Current selected row index, if any.
    #[must_use]
    pub fn selected(&self) -> Option<usize> {
        self.0.borrow().selected
    }

    /// Set the selected row index (`None` clears).
    pub fn set_selected(&self, selected: Option<usize>) {
        self.0.borrow_mut().selected = selected;
    }
}

/// Custom body-cell renderer: `(row, column, text, theme)`.
/// Mirrors `DataGrid`'s `cell_renderer` contract (owner
/// produces any element, indices are the originals into the
/// `rows`/`columns` slices given to [`Table::new`]) with two
/// differences forced by this component's shape: the theme
/// is passed (the `Window`/`App` pair `DataGrid` passes is
/// unavailable here because a `Table` builds its element
/// tree eagerly in `into_element`, outside any
/// `uniform_list` closure), so the signature is
/// `(row_ix, col_ix, text, theme)` — no `Window`/`App`.
/// The returned element is placed inside the standard
/// flex-1 cell container (padding/alignment still apply);
/// missing cells in short rows pass `""`.
pub type TableCellRenderer = Rc<dyn Fn(usize, usize, &str, &Theme) -> AnyElement + 'static>;

/// Custom whole-row renderer: `(row, row_texts, theme)`.
/// `row` is the original index into the `rows` slice given
/// to [`Table::new`]; `row_texts` is that row's cell texts.
/// When set it replaces the row *interior* (all cells) and
/// takes precedence over [`Table::cell_renderer`]. The
/// table still supplies the row container (id, height,
/// selection/zebra/hover tint, click handler) and the
/// `GridRow` accessibility/semantic-action wrapper, so
/// selection and semantic `Select` keep working; per-cell
/// `GridCell` nodes are **not** emitted for such rows (the
/// owner element is an opaque subtree — see
/// [`Table::row_renderer`]).
pub type TableRowRenderer = Rc<dyn Fn(usize, &[String], &Theme) -> AnyElement + 'static>;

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

/// Reusable table configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TableConfig {
    /// Uniform row height in logical px.
    pub row_height: Option<f32>,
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

impl TableConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> TableConfig {
        TableConfig {
            row_height: None,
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
    pub const fn row_height(mut self, value: f32) -> TableConfig {
        self.row_height = Some(value);
        self
    }

    /// Set zebra.
    #[must_use]
    pub const fn zebra(mut self, value: bool) -> TableConfig {
        self.zebra = Some(value);
        self
    }

    /// Set hover_rows.
    #[must_use]
    pub const fn hover_rows(mut self, value: bool) -> TableConfig {
        self.hover_rows = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TableConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> TableConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> TableConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> TableConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> TableConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> TableConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> TableConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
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
    handle: Option<TableHandle>,
    cell_renderer: Option<TableCellRenderer>,
    row_renderer: Option<TableRowRenderer>,
    header_slot: Option<AnyElement>,
    footer_slot: Option<AnyElement>,
    /// `true` (default): rows/cells carry the `GridRow`/
    /// `GridCell` accessibility wrappers and per-row
    /// semantic actions. `false`: rows/cells are plain
    /// elements (an embedding component that owns the
    /// semantics itself — e.g. a future own-row composition
    /// — uses this to avoid duplicate `GridRow` nodes).
    row_semantics: bool,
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
            .field("uncontrolled", &self.handle.is_some())
            .finish_non_exhaustive()
    }
}

impl Table {
    /// New table over `columns`/`rows` (string cells, row-major).
    /// Missing cells in short rows render empty. The active
    /// global/scoped config is applied over the built-in defaults,
    /// so explicit `.config(..)`/builders still win.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        columns: Vec<TableColumn>,
        rows: Vec<Vec<String>>,
    ) -> Table {
        let mut table = Table {
            id: id.into(),
            columns,
            rows,
            row_height: 36.0,
            selected: None,
            on_select: None,
            handle: None,
            cell_renderer: None,
            row_renderer: None,
            header_slot: None,
            footer_slot: None,
            row_semantics: true,
            zebra: true,
            hover_rows: true,
            focus_handle: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Grid),
        };
        let defaults = crate::config::current().table.clone();
        if let Some(v) = defaults.row_height {
            table.row_height = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(v) = defaults.zebra {
            table.zebra = v;
        }
        if let Some(v) = defaults.hover_rows {
            table.hover_rows = v;
        }
        if let Some(motion) = defaults.motion {
            table.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            table.effect = Some(*effect);
        }
        table.config((*crate::config::current().table).clone())
    }

    /// Uncontrolled table backed by a shared [`TableHandle`]
    /// (mirrors [`Self::new`]'s argument order with the handle
    /// inserted after `id`): the handle's `selected` is read each
    /// render and **wins over** the controlled [`Self::selected`]
    /// prop (ignored entirely in handle mode, including when the
    /// handle selection is unset). Row clicks, keyboard
    /// navigation, and semantic Select/Invoke/AddToSelection
    /// write through the handle first and still fire `on_select`
    /// when set (either alone suffices). Global/scoped config
    /// defaults are applied exactly as in [`Self::new`].
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        handle: TableHandle,
        columns: Vec<TableColumn>,
        rows: Vec<Vec<String>>,
    ) -> Table {
        Table {
            handle: Some(handle),
            ..Table::new(id, columns, rows)
        }
    }

    /// Shared uncontrolled handle (see [`Self::uncontrolled`]):
    /// when present, the handle's selection wins over
    /// [`Self::selected`].
    #[must_use]
    pub fn handle(mut self, handle: TableHandle) -> Table {
        self.handle = Some(handle);
        self
    }

    /// Uniform row height in logical px (default 36).
    #[must_use]
    pub fn row_height(mut self, height: f32) -> Table {
        self.row_height = crate::motion::sanitize(height).max(1.0);
        self
    }

    /// Controlled selected row. Ignored entirely in uncontrolled
    /// handle mode ([`Self::uncontrolled`]/[`Self::handle`]: the
    /// handle wins).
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

    /// Custom body-cell renderer (defaults to plain text
    /// cells). Signature:
    /// `|row_ix, col_ix, text, theme| -> AnyElement` — the
    /// row/column indices are the originals into the slices
    /// given to [`Table::new`] (this table has no filter/
    /// reorder view, so they are also the rendered
    /// positions), `text` is the cell's string (`""` for
    /// missing cells in short rows), and `theme` is the
    /// resolved theme (`.theme(..)` override or the active
    /// theme). The returned element replaces the text
    /// inside the standard flex-1 cell container, so
    /// column alignment/padding still apply; the cell's
    /// `GridCell` accessibility node still carries the
    /// original `text` as its name. Unlike `DataGrid`'s
    /// renderer there is no `Window`/`App` pair (see
    /// [`TableCellRenderer`]).
    #[must_use]
    pub fn cell_renderer(
        mut self,
        renderer: impl Fn(usize, usize, &str, &Theme) -> AnyElement + 'static,
    ) -> Table {
        self.cell_renderer = Some(Rc::new(renderer));
        self
    }

    /// Custom whole-row renderer (defaults to per-cell
    /// rendering). Signature:
    /// `|row_ix, row_texts, theme| -> AnyElement` with the
    /// original row index (see [`Table::cell_renderer`]).
    /// Takes precedence over `cell_renderer` when both are
    /// set. The returned element replaces the row's
    /// interior (all cells); the table still supplies the
    /// row container (id, height, selection/zebra/hover
    /// tint, click-to-select) and the `GridRow`
    /// accessibility + semantic-action (`Select`/`Invoke`/
    /// `AddToSelection`) wrapper, so selection semantics
    /// are preserved. Per-cell `GridCell` nodes are not
    /// emitted for such rows — the owner element is opaque;
    /// owners needing cell-level semantics should use
    /// `cell_renderer` per cell instead.
    #[must_use]
    pub fn row_renderer(
        mut self,
        renderer: impl Fn(usize, &[String], &Theme) -> AnyElement + 'static,
    ) -> Table {
        self.row_renderer = Some(Rc::new(renderer));
        self
    }

    /// Header slot: an owner element rendered above the
    /// column header row (additive — the labelled header
    /// row still renders below it). Last call wins.
    #[must_use]
    pub fn header_slot(mut self, element: impl IntoElement) -> Table {
        self.header_slot = Some(element.into_any_element());
        self
    }

    /// Footer slot: an owner element rendered below the
    /// body rows (additive strip; no footer exists by
    /// default, so this is the only footer content).
    /// Last call wins.
    #[must_use]
    pub fn footer_slot(mut self, element: impl IntoElement) -> Table {
        self.footer_slot = Some(element.into_any_element());
        self
    }

    /// Per-row accessibility/semantic emission (default
    /// `true`). When `false`, body rows and cells are
    /// plain elements — no `GridRow`/`GridCell` wrappers
    /// and no per-row semantic actions — for embedders
    /// that own those semantics themselves (guaranteeing
    /// exactly one `GridRow` per row across the
    /// composition). Mouse-click selection is unaffected.
    #[must_use]
    pub fn row_semantics(mut self, enabled: bool) -> Table {
        self.row_semantics = enabled;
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

    /// Focus handle for keyboard row navigation (tab stop;
    /// arrow/Page/Home/End keys move the selection, clamped
    /// to the row count). This is the **only** keyboard
    /// path: without a handle there is no tab stop and no
    /// key handling (mouse click and semantic `Select`
    /// still work). The container also receives the focus
    /// ring border while focused.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Table {
        self.focus_handle = Some(handle);
        self
    }

    /// Apply a reusable [`TableConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: TableConfig) -> Table {
        if let Some(v) = config.row_height {
            self.row_height = crate::motion::sanitize(v).max(1.0);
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

    #[allow(clippy::too_many_lines)] // header/row assembly + selection wiring in one pass
    fn into_element(mut self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let row_height = px(self.row_height.max(1.0));
        // Uncontrolled precedence: a present handle owns the
        // selection and wins over the `selected` prop entirely
        // (including when the handle selection is unset).
        let handle = self.handle.clone();
        let selected = match &handle {
            Some(handle) => handle.selected(),
            None => self.selected,
        };
        let on_select = self.on_select.clone();
        let cell_renderer = self.cell_renderer.clone();
        let row_renderer = self.row_renderer.clone();
        let row_semantics = self.row_semantics;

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
                .child(label.clone());
            let cell = aligned(cell, column.align);
            if row_semantics {
                let mut cell_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
                cell_info.name = Some(label.into());
                cell_info.grid_row = Some(-1);
                cell_info.grid_column = Some(i32::try_from(column_ix).unwrap_or(i32::MAX));
                cell_info.grid_row_span = Some(1);
                cell_info.grid_column_span = Some(1);
                header = header.child(wrap_accessible(cell.into_any_element(), cell_info, None));
            } else {
                header = header.child(cell.into_any_element());
            }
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
                    Arc::new(ElementId::NamedChild(
                        Arc::new(comp_id.clone()),
                        "row".into(),
                    )),
                    row_ix.to_string().into(),
                ))
                .flex()
                .flex_row()
                .items_center()
                .h(row_height)
                .cursor(if on_select.is_some() || handle.is_some() {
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
            if let Some(renderer) = &row_renderer {
                // Whole-row interior replacement (takes
                // precedence over cell_renderer): the row
                // container + GridRow wrap below are still
                // supplied by the table; no GridCell nodes.
                row_element = row_element.child(renderer(row_ix, row, &theme));
            }
            for (column_ix, column) in self.columns.iter().enumerate() {
                if row_renderer.is_some() {
                    break;
                }
                let text = row.get(column_ix).cloned().unwrap_or_default();
                let cell_div = div()
                    .flex()
                    .flex_1()
                    .min_w(px(0.0))
                    .items_center()
                    .px(tokens.spacing(2.0));
                let cell_div = match &cell_renderer {
                    Some(renderer) => cell_div.child(renderer(row_ix, column_ix, &text, &theme)),
                    None => cell_div.child(text.clone()),
                };
                let cell_div = aligned(cell_div, column.align);
                if row_semantics {
                    let mut cell_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
                    cell_info.name = Some(text.into());
                    cell_info.grid_row = Some(i32::try_from(row_ix).unwrap_or(i32::MAX));
                    cell_info.grid_column = Some(i32::try_from(column_ix).unwrap_or(i32::MAX));
                    cell_info.grid_row_span = Some(1);
                    cell_info.grid_column_span = Some(1);
                    row_element = row_element.child(wrap_accessible(
                        cell_div.into_any_element(),
                        cell_info,
                        None,
                    ));
                } else {
                    row_element = row_element.child(cell_div.into_any_element());
                }
            }
            if on_select.is_some() || handle.is_some() {
                let handler = on_select.clone();
                let row_handle = handle.clone();
                row_element = row_element.on_click(move |_event, window, cx| {
                    // Write through the handle first, then fire
                    // the callback when set (either alone suffices).
                    if let Some(handle) = &row_handle {
                        handle.set_selected(Some(row_ix));
                    }
                    if let Some(handler) = &handler {
                        handler(row_ix, window, cx);
                    }
                });
            }
            let mut row_info = AccessibilityInfo::for_role(SemanticRole::GridRow);
            row_info.grid_row = Some(i32::try_from(row_ix).unwrap_or(i32::MAX));
            row_info.grid_row_span = Some(1);
            row_info.grid_column_span = Some(1);
            row_info.selected = Some(is_selected);
            let row_handler: SemanticActionHandler = {
                let handler = on_select.clone();
                let row_handle = handle.clone();
                Rc::new(move |action, _bounds, window, cx| match action {
                    // Single-select table: AddToSelection
                    // ("make this row part of the selection")
                    // selects this row, exactly like Select.
                    // RemoveFromSelection is Unsupported: there
                    // is no multi-selection set and no
                    // deselect-to-None callback in this
                    // contract (`Fn(usize)` cannot express it).
                    // Handle write-through comes first; the
                    // callback fires too when set. Either alone
                    // is enough to support the action.
                    SemanticAction::Select
                    | SemanticAction::Invoke
                    | SemanticAction::AddToSelection => {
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
                            Err(ActionError::Unsupported)
                        }
                    }
                    _ => Err(ActionError::Unsupported),
                })
            };
            body = if row_semantics {
                body.child(wrap_accessible_with_actions(
                    row_element.into_any_element(),
                    row_info,
                    None,
                    row_handler,
                ))
            } else {
                body.child(row_element.into_any_element())
            };
        }

        let row_count = self.rows.len();
        let body_wrap = div().flex_1().min_h(px(0.0)).flex().flex_col().child(body);
        let mut column = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0));
        if let Some(slot) = self.header_slot.take() {
            column = column.child(slot);
        }
        column = column.child(header).child(body_wrap);
        if let Some(slot) = self.footer_slot.take() {
            column = column.child(slot);
        }
        if let Some(focus) = &self.focus_handle {
            column = column.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            column = column.focus(move |style| style.border_color(ring));
        }
        if self.focus_handle.is_some() && (on_select.is_some() || handle.is_some()) {
            let handler = on_select.clone();
            let key_handle = handle.clone();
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
                if let Some(next) = next
                    && row_count > 0
                {
                    let next = next.min(row_count - 1);
                    // Write through the handle first,
                    // then fire the callback when set.
                    if let Some(handle) = &key_handle {
                        handle.set_selected(Some(next));
                    }
                    if let Some(handler) = &handler {
                        handler(next, window, cx);
                    }
                }
            });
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

impl crate::accessibility::ComponentAccessibilityConfig for TableConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for TableConfig {
    fn merged(self, other: TableConfig) -> TableConfig {
        TableConfig {
            row_height: other.row_height.or(self.row_height),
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
