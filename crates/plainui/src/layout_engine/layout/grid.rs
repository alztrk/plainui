//! grid (split from `layout.rs`; see the parent module docs).

use crate::config::PlainUIConfig;
use crate::responsive::{ContainerCondition, ResponsiveCondition};
use crate::style::{Style, StyleDirection};
use crate::theme::{Theme, resolve_theme};
use gpui::{
    App, Bounds, DefiniteLength, Display, Element, ElementId, GlobalElementId, InspectorElementId,
    IntoElement, LayoutId, ParentElement, Pixels, Refineable, Style as GpuiStyle, StyleRefinement,
    Styled, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use super::positioned::*;
use super::primitives::*;

/// One grid track size (maps to the vendored GPUI's
/// `GridTrackSizingFunction`).
#[derive(Clone, Debug, PartialEq)]
pub enum GridTrackSize {
    /// Fixed length (logical px).
    Px(f32),
    /// Percentage of the container axis (fraction, 1.0 = 100%).
    Percent(f32),
    /// Flexible fraction of free space.
    Fr(f32),
    /// Automatic (content-based).
    Auto,
    /// Minimum content size.
    MinContent,
    /// Maximum content size.
    MaxContent,
    /// Fit-content clamped to a length (logical px).
    FitContent(f32),
    /// minmax(min, max).
    MinMax(
        std::boxed::Box<GridTrackSize>,
        std::boxed::Box<GridTrackSize>,
    ),
}

/// Split a CSS-like track list on top-level commas/whitespace
/// (parenthesised fragments such as `minmax(120px, 1fr)` stay intact).
pub(super) fn split_css_list(input: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut depth: i32 = 0;
    for ch in input.chars() {
        match ch {
            '(' => {
                depth += 1;
                current.push(ch);
            }
            ')' => {
                depth -= 1;
                current.push(ch);
            }
            ',' | ' ' | '\t' | '\n' if depth <= 0 => {
                if !current.trim().is_empty() {
                    parts.push(current.trim().to_string());
                }
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }
    parts
}

impl GridTrackSize {
    /// Fixed px track.
    #[must_use]
    pub const fn px(value: f32) -> GridTrackSize {
        GridTrackSize::Px(value)
    }

    /// Fractional (fr) track.
    #[must_use]
    pub const fn fr(value: f32) -> GridTrackSize {
        GridTrackSize::Fr(value)
    }

    /// Percentage track (fraction of container).
    #[must_use]
    pub const fn percent(value: f32) -> GridTrackSize {
        GridTrackSize::Percent(value)
    }

    /// Parse a CSS-like track size (`120px`, `1fr`, `25%`, `auto`,
    /// `min-content`, `max-content`, `fit-content(80px)`,
    /// `minmax(120px, 1fr)`). Percentages become fractions
    /// (100% = 1.0).
    /// # Errors
    ///
    /// Returns an error string if `raw` is empty or unknown, or a
    /// numeric length/percentage/fr value is invalid, non-finite, or
    /// negative (including inside `fit-content`/`minmax` arguments).
    pub fn from_css(raw: &str) -> Result<GridTrackSize, String> {
        let text = raw.trim();
        let lower = text.to_lowercase();
        if lower.is_empty() {
            return Err("empty track size".to_string());
        }
        match lower.as_str() {
            "auto" => return Ok(GridTrackSize::Auto),
            "min-content" => return Ok(GridTrackSize::MinContent),
            "max-content" => return Ok(GridTrackSize::MaxContent),
            _ => {}
        }
        let bad = |what: &str| -> String {
            format!(
                "unknown track size {raw:?} ({what}; expected e.g. 120px, 1fr, 25%, auto, minmax(120px, 1fr))"
            )
        };
        if let Some(inner) = lower
            .strip_prefix("fit-content(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let value: f32 = inner
                .trim()
                .strip_suffix("px")
                .unwrap_or(inner.trim())
                .parse()
                .map_err(|_| bad("invalid fit-content length"))?;
            if !value.is_finite() || value < 0.0 {
                return Err(bad("fit-content length must be finite and >= 0"));
            }
            return Ok(GridTrackSize::FitContent(value));
        }
        if let Some(inner) = lower
            .strip_prefix("minmax(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let parts = split_css_list(inner);
            if parts.len() != 2 {
                return Err(bad("minmax expects exactly two arguments"));
            }
            return Ok(GridTrackSize::MinMax(
                std::boxed::Box::new(GridTrackSize::from_css(&parts[0])?),
                std::boxed::Box::new(GridTrackSize::from_css(&parts[1])?),
            ));
        }
        if let Some(v) = lower.strip_suffix("px") {
            let value: f32 = v.trim().parse().map_err(|_| bad("invalid px length"))?;
            if !value.is_finite() || value < 0.0 {
                return Err(bad("px length must be finite and >= 0"));
            }
            return Ok(GridTrackSize::Px(value));
        }
        if let Some(v) = lower.strip_suffix('%') {
            let value: f32 = v.trim().parse().map_err(|_| bad("invalid percentage"))?;
            if !value.is_finite() || value < 0.0 {
                return Err(bad("percentage must be finite and >= 0"));
            }
            return Ok(GridTrackSize::Percent(value / 100.0));
        }
        if let Some(v) = lower.strip_suffix("fr") {
            let value: f32 = v.trim().parse().map_err(|_| bad("invalid fr value"))?;
            if !value.is_finite() || value < 0.0 {
                return Err(bad("fr value must be finite and >= 0"));
            }
            return Ok(GridTrackSize::Fr(value));
        }
        Err(bad("no recognised unit"))
    }

    fn to_gpui(&self) -> gpui::GridTrackSizingFunction {
        match self {
            GridTrackSize::Px(value) => gpui::GridTrackSizingFunction::Length(px(*value)),
            GridTrackSize::Percent(value) => gpui::GridTrackSizingFunction::Percent(*value),
            GridTrackSize::Fr(value) => gpui::GridTrackSizingFunction::Fr(*value),
            GridTrackSize::Auto => gpui::GridTrackSizingFunction::Auto,
            GridTrackSize::MinContent => gpui::GridTrackSizingFunction::MinContent,
            GridTrackSize::MaxContent => gpui::GridTrackSizingFunction::MaxContent,
            GridTrackSize::FitContent(value) => {
                gpui::GridTrackSizingFunction::FitContent(px(*value))
            }
            GridTrackSize::MinMax(min, max) => gpui::GridTrackSizingFunction::MinMax(
                std::boxed::Box::new(min.to_gpui()),
                std::boxed::Box::new(max.to_gpui()),
            ),
        }
    }
}

/// Repetition behaviour for [`Grid`] track templates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridRepeat {
    /// Repeat exactly N times.
    Count(u16),
    /// Create as many tracks as fit (empty tracks kept).
    AutoFill,
    /// Create as many tracks as fit (empty tracks collapse).
    AutoFit,
}

/// One component of a grid track template.
#[derive(Clone, Debug, PartialEq)]
pub enum GridTemplatePart {
    /// A single track.
    Single(GridTrackSize),
    /// A repeated fragment.
    Repeat(GridRepeat, Vec<GridTrackSize>),
}

impl GridTemplatePart {
    /// Parse one CSS-like template component: a single track
    /// (`1fr`, `minmax(120px, 1fr)`) or a repeat
    /// (`repeat(3, 1fr)`, `repeat(auto-fit, minmax(180px, 1fr))`).
    /// # Errors
    ///
    /// Returns an error string if the repeat form is malformed, the
    /// repeat count is invalid, a repeat has no tracks, or any
    /// contained track fails to parse (see
    /// [`GridTrackSize::from_css`]).
    pub fn from_css(raw: &str) -> Result<GridTemplatePart, String> {
        let text = raw.trim();
        let lower = text.to_lowercase();
        if let Some(inner) = lower
            .strip_prefix("repeat(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let parts = split_css_list(inner);
            if parts.len() < 2 {
                return Err(format!(
                    "invalid repeat {raw:?} (expected repeat(<count|auto-fit|auto-fill>, <tracks...>))"
                ));
            }
            let repeat = match parts[0].trim() {
                "auto-fit" => GridRepeat::AutoFit,
                "auto-fill" => GridRepeat::AutoFill,
                count => {
                    let n: u16 = count
                        .parse()
                        .map_err(|_| format!("invalid repeat count {count:?} in {raw:?}"))?;
                    GridRepeat::Count(n.max(1))
                }
            };
            let mut tracks = Vec::new();
            for part in &parts[1..] {
                tracks.push(GridTrackSize::from_css(part)?);
            }
            if tracks.is_empty() {
                return Err(format!("repeat {raw:?} has no tracks"));
            }
            return Ok(GridTemplatePart::Repeat(repeat, tracks));
        }
        Ok(GridTemplatePart::Single(GridTrackSize::from_css(text)?))
    }

    fn to_gpui(&self) -> gpui::GridTemplateComponent {
        match self {
            GridTemplatePart::Single(track) => gpui::GridTemplateComponent::Single(track.to_gpui()),
            GridTemplatePart::Repeat(count, tracks) => {
                let gpui_count = match count {
                    GridRepeat::Count(n) => gpui::GridRepeatCount::Count(*n),
                    GridRepeat::AutoFill => gpui::GridRepeatCount::AutoFill,
                    GridRepeat::AutoFit => gpui::GridRepeatCount::AutoFit,
                };
                gpui::GridTemplateComponent::Repeat(
                    gpui_count,
                    tracks.iter().map(GridTrackSize::to_gpui).collect(),
                )
            }
        }
    }
}

/// Auto-placement flow for grid items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridFlow {
    /// Fill rows first (default).
    #[default]
    Row,
    /// Fill columns first.
    Column,
    /// Row flow, backfilling holes.
    RowDense,
    /// Column flow, backfilling holes.
    ColumnDense,
}

impl GridFlow {
    /// Parse a flow name (`row`, `column`, `row-dense`,
    /// `column-dense`; underscores accepted).
    #[must_use]
    pub fn from_name(name: &str) -> Option<GridFlow> {
        Some(
            match name.trim().to_lowercase().replace('_', "-").as_str() {
                "row" => GridFlow::Row,
                "column" => GridFlow::Column,
                "row-dense" => GridFlow::RowDense,
                "column-dense" => GridFlow::ColumnDense,
                _ => return None,
            },
        )
    }

    fn to_gpui(self) -> gpui::GridAutoFlow {
        match self {
            GridFlow::Row => gpui::GridAutoFlow::Row,
            GridFlow::Column => gpui::GridAutoFlow::Column,
            GridFlow::RowDense => gpui::GridAutoFlow::RowDense,
            GridFlow::ColumnDense => gpui::GridAutoFlow::ColumnDense,
        }
    }
}

/// Resolved placement for one named grid area (1-based lines).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GridAreaPlacement {
    /// First row line (1-based).
    pub row: u16,
    /// First column line (1-based).
    pub column: u16,
    /// Number of rows spanned.
    pub row_span: u16,
    /// Number of columns spanned.
    pub column_span: u16,
}

pub(super) fn is_valid_grid_area_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first == '_' || first.is_alphabetic() => {}
        _ => return false,
    }
    chars.all(|ch| ch == '_' || ch == '-' || ch.is_alphanumeric())
}

/// Validate named grid areas: at least one row, uniform non-zero
/// column counts, valid names (`.` is an empty cell), and every
/// name occupying a complete rectangle.
/// # Errors
///
/// Returns an error string if there are no rows, a row is empty,
/// row lengths differ, a cell name is invalid, or a name does not
/// form a complete rectangle.
pub fn validate_grid_areas(rows: &[Vec<String>]) -> Result<(), String> {
    if rows.is_empty() {
        return Err("grid areas must contain at least one row".to_string());
    }
    let columns = rows[0].len();
    if columns == 0 {
        return Err("grid area rows must not be empty".to_string());
    }
    for (row_index, row) in rows.iter().enumerate() {
        if row.len() != columns {
            return Err(format!(
                "grid area row {} has {} cells; expected {columns}",
                row_index + 1,
                row.len()
            ));
        }
        for cell in row {
            if cell != "." && !is_valid_grid_area_name(cell) {
                return Err(format!("invalid grid area name {cell:?}"));
            }
        }
    }
    let mut names: Vec<&str> = Vec::new();
    for row in rows {
        for cell in row {
            if cell != "." && !names.contains(&cell.as_str()) {
                names.push(cell.as_str());
            }
        }
    }
    for name in names {
        grid_area_bounds(rows, name)
            .ok_or_else(|| format!("grid area {name:?} must form a complete rectangle"))?;
    }
    Ok(())
}

/// Resolve a named area to 1-based grid lines.
#[must_use]
pub fn grid_area_bounds(rows: &[Vec<String>], name: &str) -> Option<GridAreaPlacement> {
    if name == "." || !is_valid_grid_area_name(name) {
        return None;
    }
    let mut min_row = usize::MAX;
    let mut max_row = 0usize;
    let mut min_column = usize::MAX;
    let mut max_column = 0usize;
    let mut count = 0usize;
    for (row_index, row) in rows.iter().enumerate() {
        for (column_index, cell) in row.iter().enumerate() {
            if cell == name {
                min_row = min_row.min(row_index);
                max_row = max_row.max(row_index);
                min_column = min_column.min(column_index);
                max_column = max_column.max(column_index);
                count += 1;
            }
        }
    }
    if count == 0 {
        return None;
    }
    let row_span = max_row - min_row + 1;
    let column_span = max_column - min_column + 1;
    if count != row_span * column_span {
        return None;
    }
    Some(GridAreaPlacement {
        row: u16::try_from(min_row + 1).ok()?,
        column: u16::try_from(min_column + 1).ok()?,
        row_span: u16::try_from(row_span).ok()?,
        column_span: u16::try_from(column_span).ok()?,
    })
}

/// Reusable grid definition (counts, track templates, implicit
/// tracks, auto-flow, gaps). Unset/empty fields inherit when
/// merged (see [`GridConfig::merge`]); templates also load from
/// `plainui.toml` presets (`[grids.<name>]`, CSS-like track
/// strings parsed by [`GridTemplatePart::from_css`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridConfig {
    /// Equal-width track count.
    pub cols: Option<u16>,
    /// Equal-height track count.
    pub rows: Option<u16>,
    /// Explicit column template (wins over `cols` when non-empty).
    pub column_template: Vec<GridTemplatePart>,
    /// Explicit row template (wins over `rows` when non-empty).
    pub row_template: Vec<GridTemplatePart>,
    /// Track sizing for implicitly created columns.
    pub auto_columns: Vec<GridTrackSize>,
    /// Track sizing for implicitly created rows.
    pub auto_rows: Vec<GridTrackSize>,
    /// Auto-placement flow.
    pub auto_flow: Option<GridFlow>,
    /// Inline-axis alignment of grid items (`justify-items`).
    pub justify_items: Option<LayoutAlignItems>,
    /// Named template areas (`. ` marks an empty cell). PlainUI
    /// translates each valid rectangular name into explicit GPUI
    /// grid lines; `child_in_area` resolves against the effective
    /// (possibly responsive) config at layout time.
    pub areas: Vec<Vec<String>>,
    /// Gap between tracks (logical px).
    pub gap: Option<f32>,
    /// Row gap (logical px).
    pub row_gap: Option<f32>,
    /// Column gap (logical px).
    pub column_gap: Option<f32>,
}

impl GridConfig {
    /// Empty grid config (all inherited/default).
    #[must_use]
    pub fn new() -> GridConfig {
        GridConfig::default()
    }

    /// Equal-width track count.
    #[must_use]
    pub const fn cols(mut self, cols: u16) -> GridConfig {
        self.cols = Some(if cols == 0 { 1 } else { cols });
        self
    }

    /// Equal-height track count.
    #[must_use]
    pub const fn rows(mut self, rows: u16) -> GridConfig {
        self.rows = Some(if rows == 0 { 1 } else { rows });
        self
    }

    /// Explicit column tracks.
    #[must_use]
    pub fn column_tracks(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> GridConfig {
        self.column_template = tracks.into_iter().map(GridTemplatePart::Single).collect();
        self
    }

    /// Explicit row tracks.
    #[must_use]
    pub fn row_tracks(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> GridConfig {
        self.row_template = tracks.into_iter().map(GridTemplatePart::Single).collect();
        self
    }

    /// Full column template parts (includes repeats).
    #[must_use]
    pub fn column_template(
        mut self,
        parts: impl IntoIterator<Item = GridTemplatePart>,
    ) -> GridConfig {
        self.column_template = parts.into_iter().collect();
        self
    }

    /// Full row template parts (includes repeats).
    #[must_use]
    pub fn row_template(mut self, parts: impl IntoIterator<Item = GridTemplatePart>) -> GridConfig {
        self.row_template = parts.into_iter().collect();
        self
    }

    /// Named template areas from token rows (`.` = empty cell).
    /// Use [`GridConfig::areas_valid`] to validate the definition.
    #[must_use]
    pub fn areas(mut self, rows: impl IntoIterator<Item = Vec<String>>) -> GridConfig {
        self.areas = rows.into_iter().collect();
        self
    }

    /// Named template areas from whitespace-separated row strings,
    /// e.g. `["header header", "nav main"]`.
    #[must_use]
    pub fn areas_from_rows(mut self, rows: &[&str]) -> GridConfig {
        self.areas = rows
            .iter()
            .map(|row| row.split_whitespace().map(ToString::to_string).collect())
            .collect();
        self
    }

    /// Whether the configured areas are a valid rectangle map.
    #[must_use]
    pub fn areas_valid(&self) -> bool {
        self.areas.is_empty() || validate_grid_areas(&self.areas).is_ok()
    }

    /// Resolved 1-based placement for `name`, if present and valid.
    #[must_use]
    pub fn area_bounds(&self, name: &str) -> Option<GridAreaPlacement> {
        grid_area_bounds(&self.areas, name)
    }

    /// `repeat(auto-fit, minmax(<min_px>, 1fr))` columns.
    #[must_use]
    pub fn columns_auto_fit(mut self, min_px: f32) -> GridConfig {
        self.column_template = vec![GridTemplatePart::Repeat(
            GridRepeat::AutoFit,
            vec![GridTrackSize::MinMax(
                std::boxed::Box::new(GridTrackSize::Px(min_px)),
                std::boxed::Box::new(GridTrackSize::Fr(1.0)),
            )],
        )];
        self
    }

    /// `repeat(auto-fill, minmax(<min_px>, 1fr))` columns.
    #[must_use]
    pub fn columns_auto_fill(mut self, min_px: f32) -> GridConfig {
        self.column_template = vec![GridTemplatePart::Repeat(
            GridRepeat::AutoFill,
            vec![GridTrackSize::MinMax(
                std::boxed::Box::new(GridTrackSize::Px(min_px)),
                std::boxed::Box::new(GridTrackSize::Fr(1.0)),
            )],
        )];
        self
    }

    /// Track sizing for implicitly created columns.
    #[must_use]
    pub fn auto_columns(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> GridConfig {
        self.auto_columns = tracks.into_iter().collect();
        self
    }

    /// Track sizing for implicitly created rows.
    #[must_use]
    pub fn auto_rows(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> GridConfig {
        self.auto_rows = tracks.into_iter().collect();
        self
    }

    /// Auto-placement flow.
    #[must_use]
    pub const fn auto_flow(mut self, flow: GridFlow) -> GridConfig {
        self.auto_flow = Some(flow);
        self
    }

    /// Inline-axis alignment of grid items.
    #[must_use]
    pub const fn justify_items(mut self, align: LayoutAlignItems) -> GridConfig {
        self.justify_items = Some(align);
        self
    }

    /// Gap between tracks (logical px).
    #[must_use]
    pub const fn gap(mut self, value: f32) -> GridConfig {
        self.gap = Some(value);
        self
    }

    /// Row gap (logical px).
    #[must_use]
    pub const fn row_gap(mut self, value: f32) -> GridConfig {
        self.row_gap = Some(value);
        self
    }

    /// Column gap (logical px).
    #[must_use]
    pub const fn column_gap(mut self, value: f32) -> GridConfig {
        self.column_gap = Some(value);
        self
    }

    /// Merge `other` over `self` (set/non-empty fields win).
    #[must_use]
    pub fn merge(self, other: GridConfig) -> GridConfig {
        GridConfig {
            cols: other.cols.or(self.cols),
            rows: other.rows.or(self.rows),
            column_template: if other.column_template.is_empty() {
                self.column_template
            } else {
                other.column_template
            },
            row_template: if other.row_template.is_empty() {
                self.row_template
            } else {
                other.row_template
            },
            auto_columns: if other.auto_columns.is_empty() {
                self.auto_columns
            } else {
                other.auto_columns
            },
            auto_rows: if other.auto_rows.is_empty() {
                self.auto_rows
            } else {
                other.auto_rows
            },
            auto_flow: other.auto_flow.or(self.auto_flow),
            justify_items: other.justify_items.or(self.justify_items),
            areas: if other.areas.is_empty() {
                self.areas
            } else {
                other.areas
            },
            gap: other.gap.or(self.gap),
            row_gap: other.row_gap.or(self.row_gap),
            column_gap: other.column_gap.or(self.column_gap),
        }
    }

    /// Write this config's grid fields onto a GPUI style
    /// refinement (display must already be `Grid` or is set by
    /// the caller).
    pub fn apply_to_style(&self, style: &mut StyleRefinement) {
        // 0.3.0: `grid_cols`/`grid_rows` are `GridTemplate`
        // (repeat count + min-size policy); a plain count maps to
        // `repeat(N, minmax(0, 1fr))` via `GridTemplateMinSize::Zero`.
        let repeat_template = |count: u16| gpui::GridTemplate {
            repeat: count,
            min_size: gpui::GridTemplateMinSize::Zero,
        };
        if let Some(cols) = self.cols {
            style.grid_cols = Some(repeat_template(cols));
        }
        if let Some(rows) = self.rows {
            style.grid_rows = Some(repeat_template(rows));
        }
        if self.areas_valid() && !self.areas.is_empty() {
            if self.rows.is_none()
                && self.row_template.is_empty()
                && let Ok(rows) = u16::try_from(self.areas.len())
            {
                style.grid_rows = Some(repeat_template(rows.max(1)));
            }
            if self.cols.is_none()
                && self.column_template.is_empty()
                && let Ok(columns) = u16::try_from(self.areas.first().map_or(0, Vec::len))
            {
                style.grid_cols = Some(repeat_template(columns.max(1)));
            }
        }
        if !self.column_template.is_empty() {
            style.grid_template_columns = Some(
                self.column_template
                    .iter()
                    .map(GridTemplatePart::to_gpui)
                    .collect(),
            );
        }
        if !self.row_template.is_empty() {
            style.grid_template_rows = Some(
                self.row_template
                    .iter()
                    .map(GridTemplatePart::to_gpui)
                    .collect(),
            );
        }
        if !self.auto_columns.is_empty() {
            style.grid_auto_columns = Some(
                self.auto_columns
                    .iter()
                    .map(GridTrackSize::to_gpui)
                    .collect(),
            );
        }
        if !self.auto_rows.is_empty() {
            style.grid_auto_rows =
                Some(self.auto_rows.iter().map(GridTrackSize::to_gpui).collect());
        }
        if let Some(flow) = self.auto_flow {
            style.grid_auto_flow = Some(flow.to_gpui());
        }
        if let Some(justify) = self.justify_items {
            style.justify_items = Some(justify.to_gpui());
        }
        if self.gap.is_some() || self.row_gap.is_some() || self.column_gap.is_some() {
            let gap = self.gap;
            style.gap = gpui::SizeRefinement {
                width: self
                    .column_gap
                    .or(gap)
                    .map(|v| DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(v)))),
                height: self
                    .row_gap
                    .or(gap)
                    .map(|v| DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(v)))),
            };
        }
    }
}

/// A responsive layout rule for [`Grid`]: when the condition
/// matches, merge the grid config over the base config.
#[derive(Clone)]
pub enum GridRule {
    /// Viewport condition → grid overrides.
    Viewport(ResponsiveCondition, GridConfig),
    /// Named-container condition → grid overrides.
    Container(&'static str, ContainerCondition, GridConfig),
}

/// Grid container: counts, explicit track templates (px/fr/
/// percent/auto/min-content/max-content/minmax, repeats incl.
/// auto-fit/auto-fill), implicit tracks, auto-flow, gaps, and
/// explicit child placement over GPUI's Taffy grid. Responsive
/// viewport/container rules are evaluated at layout time (see
/// [`Grid::responsive`]/[`Grid::container_query`]).
pub struct Grid {
    pub(super) config: GridConfig,
    pub(super) rules: Vec<GridRule>,
    pub(super) style: Style,
    pub(super) theme: Option<Theme>,
    pub(super) scoped_config: Option<Rc<PlainUIConfig>>,
    pub(super) direction: Option<StyleDirection>,
    /// Effective areas shared with `GridAreaChild` wrappers so
    /// responsive area overrides resolve at layout time.
    pub(super) areas: Rc<RefCell<Vec<Vec<String>>>>,
    pub(super) children: Vec<gpui::AnyElement>,
}

impl Grid {
    /// New empty grid.
    #[must_use]
    pub fn new() -> Grid {
        Grid {
            config: GridConfig::new(),
            rules: Vec::new(),
            style: Style::new(),
            theme: None,
            scoped_config: None,
            direction: None,
            areas: Rc::new(RefCell::new(Vec::new())),
            children: Vec::new(),
        }
    }

    /// Number of columns (equal-width tracks).
    #[must_use]
    pub fn cols(mut self, cols: u16) -> Grid {
        self.config.cols = Some(cols.max(1));
        self
    }

    /// Number of rows (equal-height tracks).
    #[must_use]
    pub fn rows(mut self, rows: u16) -> Grid {
        self.config.rows = Some(rows.max(1));
        self
    }

    /// Explicit column track template (wins over `cols` count when
    /// non-empty). Tracks are sized by Taffy grid semantics.
    #[must_use]
    pub fn column_tracks(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> Grid {
        self.config = self.config.column_tracks(tracks);
        self
    }

    /// Explicit row track template (wins over `rows` count when
    /// non-empty).
    #[must_use]
    pub fn row_tracks(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> Grid {
        self.config = self.config.row_tracks(tracks);
        self
    }

    /// Full column template parts (includes repeats).
    #[must_use]
    pub fn column_template(mut self, parts: impl IntoIterator<Item = GridTemplatePart>) -> Grid {
        self.config = self.config.column_template(parts);
        self
    }

    /// Full row template parts (includes repeats).
    #[must_use]
    pub fn row_template(mut self, parts: impl IntoIterator<Item = GridTemplatePart>) -> Grid {
        self.config = self.config.row_template(parts);
        self
    }

    /// `repeat(auto-fit, minmax(<min_px>, 1fr))` columns: as many
    /// equal tracks as fit, empty tracks collapse.
    #[must_use]
    pub fn columns_auto_fit(mut self, min_px: f32) -> Grid {
        self.config = self.config.columns_auto_fit(min_px);
        self
    }

    /// `repeat(auto-fill, minmax(<min_px>, 1fr))` columns: as many
    /// equal tracks as fit, empty tracks kept.
    #[must_use]
    pub fn columns_auto_fill(mut self, min_px: f32) -> Grid {
        self.config = self.config.columns_auto_fill(min_px);
        self
    }

    /// Track sizing for implicitly created columns.
    #[must_use]
    pub fn auto_columns(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> Grid {
        self.config = self.config.auto_columns(tracks);
        self
    }

    /// Track sizing for implicitly created rows.
    #[must_use]
    pub fn auto_rows(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> Grid {
        self.config = self.config.auto_rows(tracks);
        self
    }

    /// Auto-placement flow.
    #[must_use]
    pub fn auto_flow(mut self, flow: GridFlow) -> Grid {
        self.config.auto_flow = Some(flow);
        self
    }

    /// Inline-axis alignment of grid items (`justify-items`).
    #[must_use]
    pub fn justify_items(mut self, align: LayoutAlignItems) -> Grid {
        self.config.justify_items = Some(align);
        self
    }

    /// Gap between tracks (logical px).
    #[must_use]
    pub fn gap(mut self, value: f32) -> Grid {
        self.config.gap = Some(value);
        self
    }

    /// Row gap (logical px).
    #[must_use]
    pub fn row_gap(mut self, value: f32) -> Grid {
        self.config.row_gap = Some(value);
        self
    }

    /// Column gap (logical px).
    #[must_use]
    pub fn column_gap(mut self, value: f32) -> Grid {
        self.config.column_gap = Some(value);
        self
    }

    /// Apply a reusable grid config (merged over the base tracks).
    #[must_use]
    pub fn config(mut self, config: GridConfig) -> Grid {
        self.config = self.config.merge(config);
        (*self.areas.borrow_mut()).clone_from(&self.config.areas);
        self
    }

    /// Named template areas from whitespace-separated rows.
    #[must_use]
    pub fn areas(mut self, rows: &[&str]) -> Grid {
        self.config = self.config.areas_from_rows(rows);
        (*self.areas.borrow_mut()).clone_from(&self.config.areas);
        self
    }

    /// Named template areas from token rows.
    #[must_use]
    pub fn areas_from_tokens(mut self, rows: impl IntoIterator<Item = Vec<String>>) -> Grid {
        self.config = self.config.areas(rows);
        (*self.areas.borrow_mut()).clone_from(&self.config.areas);
        self
    }

    /// Apply a named grid preset from the active config
    /// (`[grids.<name>]`), if any.
    #[must_use]
    pub fn preset(self, name: &str) -> Grid {
        match crate::config::current().grid_named(name) {
            Some(config) => self.config(config),
            None => self,
        }
    }

    /// Grid overrides when the viewport matches `condition`
    /// (evaluated at layout time; later rules win per field).
    #[must_use]
    pub fn responsive(mut self, condition: ResponsiveCondition, config: GridConfig) -> Grid {
        self.rules.push(GridRule::Viewport(condition, config));
        self
    }

    /// Grid overrides when the named ancestor container matches.
    #[must_use]
    pub fn container_query(
        mut self,
        name: &'static str,
        condition: ContainerCondition,
        config: GridConfig,
    ) -> Grid {
        self.rules
            .push(GridRule::Container(name, condition, config));
        self
    }

    fn effective_config(&self, window: &Window, own_path: &[ElementId]) -> GridConfig {
        let mut effective = self.config.clone();
        let viewport = window.viewport_size();
        let scale = window.scale_factor();
        for rule in &self.rules {
            let applies = match *rule {
                GridRule::Viewport(condition, _) => condition.matches(viewport, scale),
                GridRule::Container(name, condition, _) => {
                    crate::responsive::lookup_container_size(name, own_path)
                        .is_some_and(|size| condition.matches(size))
                }
            };
            if applies {
                let extra = match rule {
                    GridRule::Viewport(_, config) | GridRule::Container(_, _, config) => config,
                };
                effective = effective.merge(extra.clone());
            }
        }
        effective
    }

    /// Unified style overrides for the grid element.
    #[must_use]
    pub fn style(mut self, style: Style) -> Grid {
        self.style = self.style.merge(style);
        self
    }

    /// Explicit theme (also scopes children built afterwards).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Grid {
        self.theme = Some(theme);
        self
    }

    /// Scoped config for children built afterwards.
    #[must_use]
    pub fn scoped_config(mut self, config: PlainUIConfig) -> Grid {
        self.scoped_config = Some(Rc::new(config));
        self
    }

    /// Layout direction scoped over children built afterwards
    /// (logical spacing resolution; grid placement lines stay
    /// physical).
    #[must_use]
    pub fn direction(mut self, direction: StyleDirection) -> Grid {
        self.direction = Some(direction);
        self.style = self.style.direction(direction);
        self
    }

    /// Append a child at an explicit grid placement (1-based
    /// row/column lines) with optional spans. GPUI 0.2.2 maps
    /// placements to Taffy grid lines directly.
    #[must_use]
    pub fn child_at(
        mut self,
        child: impl IntoElement,
        row: u16,
        column: u16,
        row_span: u16,
        column_span: u16,
    ) -> Grid {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(theme.as_ref(), config.as_ref(), direction, || {
            child.into_any_element()
        });
        let mut wrapper = div();
        wrapper.style().grid_location = Some(gpui::GridLocation {
            row: gpui::GridPlacement::Line(row.max(1).cast_signed())
                ..gpui::GridPlacement::Span(row_span.max(1)),
            column: gpui::GridPlacement::Line(column.max(1).cast_signed())
                ..gpui::GridPlacement::Span(column_span.max(1)),
        });
        self.children
            .push(wrapper.child(converted).into_any_element());
        self
    }

    /// Append a child inside the named template area. The area is
    /// resolved against the effective config at layout time, so
    /// the call may precede `.areas(..)` and responsive area
    /// overrides apply. An unresolved or invalid name auto-places.
    #[must_use]
    pub fn child_in_area(mut self, child: impl IntoElement, name: impl Into<String>) -> Grid {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(theme.as_ref(), config.as_ref(), direction, || {
            child.into_any_element()
        });
        self.children.push(
            GridAreaChild {
                name: name.into(),
                child: converted,
                areas: Rc::clone(&self.areas),
            }
            .into_any_element(),
        );
        self
    }

    /// Append a child at the next automatic grid position.
    #[must_use]
    pub fn child_auto(mut self, child: impl IntoElement) -> Grid {
        self = self.child(child);
        self
    }

    /// Append a child (converted under this grid's scope).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Grid {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(theme.as_ref(), config.as_ref(), direction, || {
            child.into_any_element()
        });
        self.children.push(converted);
        self
    }

    /// Append an auto-placed child at an explicit stacking level.
    #[must_use]
    pub fn child_z(mut self, z_index: i32, child: impl IntoElement) -> Grid {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(theme.as_ref(), config.as_ref(), direction, || {
            div().z_index(z_index).child(child).into_any_element()
        });
        self.children.push(converted);
        self
    }

    /// Append a viewport-fixed child (removed from grid flow).
    #[must_use]
    pub fn child_fixed(mut self, child: Fixed) -> Grid {
        self.children.push(child.into_any_element());
        self
    }

    /// Append a scroll-sticky child.
    #[must_use]
    pub fn child_sticky(mut self, child: Sticky) -> Grid {
        self.children.push(child.into_any_element());
        self
    }

    /// Append many children.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = gpui::AnyElement>) -> Grid {
        self.children.extend(children);
        self
    }
}

impl Default for Grid {
    fn default() -> Grid {
        Grid::new()
    }
}

impl IntoElement for Grid {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        if !self.rules.is_empty() {
            return GridElement { grid: self }.into_any_element();
        }
        let theme = resolve_theme(self.theme.clone());
        let mut element = div().grid();
        element = self.style.apply(element, &theme);
        if self.direction == Some(StyleDirection::Rtl) {
            element.style().grid_rtl = Some(true);
        }
        self.config.apply_to_style(element.style());
        for child in self.children {
            element = element.child(child);
        }
        element.into_any_element()
    }
}

/// Grid item wrapper resolving its named area at layout time.
pub(super) struct GridAreaChild {
    pub(super) name: String,
    pub(super) child: gpui::AnyElement,
    pub(super) areas: Rc<RefCell<Vec<Vec<String>>>>,
}

impl Element for GridAreaChild {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let child_layout = self.child.request_layout(window, cx);
        let mut style = GpuiStyle {
            display: Display::Flex,
            ..GpuiStyle::default()
        };
        if let Some(bounds) = grid_area_bounds(&self.areas.borrow(), &self.name) {
            style.grid_location = Some(gpui::GridLocation {
                row: gpui::GridPlacement::Line(i16::try_from(bounds.row).unwrap_or(i16::MAX))
                    ..gpui::GridPlacement::Span(bounds.row_span.max(1)),
                column: gpui::GridPlacement::Line(i16::try_from(bounds.column).unwrap_or(i16::MAX))
                    ..gpui::GridPlacement::Span(bounds.column_span.max(1)),
            });
        }
        (window.request_layout(style, [child_layout], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// Custom element used when a [`Grid`] has responsive rules:
/// track templates are computed in `request_layout` from the
/// live viewport / container measurements.
pub(crate) struct GridElement {
    pub(super) grid: Grid,
}

impl crate::gpui::Element for GridElement {
    type RequestLayoutState = Vec<LayoutId>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Vec<LayoutId>) {
        let own_path: Vec<ElementId> = id.map_or_else(Vec::new, |gid| gid.to_vec());
        let config = self.grid.effective_config(window, &own_path);
        (*self.grid.areas.borrow_mut()).clone_from(&config.areas);
        let theme = resolve_theme(self.grid.theme.clone());
        let child_layouts: Vec<LayoutId> = self
            .grid
            .children
            .iter_mut()
            .map(|child| child.request_layout(window, cx))
            .collect();
        let mut refinement = self.grid.style.to_refinement(&theme);
        refinement.display = Some(Display::Grid);
        if self.grid.direction == Some(StyleDirection::Rtl) {
            refinement.grid_rtl = Some(true);
        }
        config.apply_to_style(&mut refinement);
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        let layout_id = window.request_layout(style, child_layouts.iter().copied(), cx);
        (layout_id, child_layouts)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Vec<LayoutId>,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Structural order (focus/accessibility independent of z).
        for child in &mut self.grid.children {
            child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut Vec<LayoutId>,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        match stacking_layout_order(request_layout, window) {
            Some(order) => {
                for index in order {
                    self.grid.children[index].paint(window, cx);
                }
            }
            None => {
                for child in &mut self.grid.children {
                    child.paint(window, cx);
                }
            }
        }
    }
}
