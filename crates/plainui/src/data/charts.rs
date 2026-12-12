//! Charts & Visualization: bar/line/area/pie charts painted
//! on GPUI's canvas with `paint_path`/`paint_quad`, driven by
//! pure scale math ([`LinearScale`](crate::charts::LinearScale), [`nice_ticks`](crate::charts::nice_ticks)) that
//! callers can reuse for custom renderers.
//!
//! Axis tick labels and legends are ordinary divs (crisp text
//! through the normal text system); the plot itself is one
//! canvas element whose prepaint computes geometry from the
//! real bounds. Colors resolve per series (explicit
//! `StyleColor` or the theme semantic cycle). The chart root
//! registers as an image with a text summary for assistive
//! tech; pair with a data table (recipes) for full tabular
//! access to the same numbers.
//!
//! ## Hover & keyboard interaction
//!
//! Opt in with [`Chart::on_hover`] (mouse) and/or
//! [`Chart::focus_handle`] (keyboard). Mouse position over the
//! plot area resolves to the nearest bar / line point / scatter
//! point / pie or donut slice; the hovered item is highlighted
//! (brightened bar or slice fill, enlarged line/scatter marker)
//! and the callback receives `Some(`[`ChartHover`]`)`, or `None`
//! when the pointer leaves the plot / all points. Pie/donut
//! hovers report the slice as `point_index` within the first
//! series. With a focus handle
//! the chart is tabbable and ←/→/↑/↓ cycle points (Home/End
//! jump to the first/last), driving the same highlight and
//! callback. When neither builder is used no mouse/key
//! listeners are attached and no hover state is kept, so the
//! idle cost is unchanged; when interaction is enabled a
//! redraw is requested only when the hovered item changes.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, Bounds, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    KeyDownEvent, MouseMoveEvent, ParentElement, PathBuilder, Pixels, Point,
    StatefulInteractiveElement, Styled, Window, WindowId, canvas, div, fill, point, px,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// A linear domain→range scale (f64 domain, px range).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinearScale {
    /// Domain minimum.
    pub domain_min: f64,
    /// Domain maximum.
    pub domain_max: f64,
    /// Range value for the domain minimum (px).
    pub range_min: f32,
    /// Range value for the domain maximum (px).
    pub range_max: f32,
}

impl LinearScale {
    /// New scale (degenerate domains collapse to the range midpoint).
    #[must_use]
    pub fn new(domain_min: f64, domain_max: f64, range_min: f32, range_max: f32) -> LinearScale {
        LinearScale {
            domain_min,
            domain_max,
            range_min,
            range_max,
        }
    }

    /// Map a domain value into the range (clamped).
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_precision_loss)] // f64 domain → f32 px range is the intended precision bound
    pub fn map(&self, value: f64) -> f32 {
        let span = self.domain_max - self.domain_min;
        if !span.is_finite() || span <= 0.0 {
            return f32::midpoint(self.range_min, self.range_max);
        }
        let t = ((value - self.domain_min) / span).clamp(0.0, 1.0) as f32;
        self.range_min + (self.range_max - self.range_min) * t
    }
}

/// "Nice" axis ticks covering `[min, max]` with about `count`
/// intervals (1/2/5×10^k steps). Non-finite/degenerate inputs
/// return an empty vec safely.
#[must_use]
#[allow(clippy::cast_precision_loss, clippy::float_cmp)] // tick counts are small; exact degenerate-range check is intentional
pub fn nice_ticks(min: f64, max: f64, count: usize) -> Vec<f64> {
    if count == 0 || !min.is_finite() || !max.is_finite() {
        return Vec::new();
    }
    let (mut lo, mut hi) = if min <= max { (min, max) } else { (max, min) };
    if lo == hi {
        lo -= 0.5;
        hi += 0.5;
    }
    let raw_step = (hi - lo) / count as f64;
    if !raw_step.is_finite() || raw_step <= 0.0 {
        return Vec::new();
    }
    let magnitude = 10f64.powf(raw_step.log10().floor());
    let normalized = raw_step / magnitude;
    let step_factor = if normalized < 1.5 {
        1.0
    } else if normalized < 3.5 {
        2.0
    } else if normalized < 7.5 {
        5.0
    } else {
        10.0
    };
    let step = step_factor * magnitude;
    let start = (lo / step).floor() * step;
    let mut ticks = Vec::new();
    let mut value = start;
    // Bound the loop defensively (step > 0 by construction).
    for _ in 0..10_000 {
        if value > hi + step * 0.5 {
            break;
        }
        if value >= lo - step * 0.5 {
            ticks.push((value * 1e10).round() / 1e10);
        }
        value += step;
    }
    ticks
}

/// Chart kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ChartKind {
    /// Grouped bars per category (zero baseline).
    #[default]
    Bars,
    /// Polylines per series.
    Lines,
    /// Filled area under each line (in series order).
    Area,
    /// Pie slices from the first series (values clamped ≥ 0).
    Pie,
    /// Donut slices from the first series: [`ChartKind::Pie`]
    /// with a center hole (see [`Chart::donut_hole`]).
    Donut,
    /// Scattered markers at per-point `(x, y)` positions scaled
    /// on numeric x/y axes (see [`ChartSeries::xy`]).
    Scatter,
    /// Step-after polylines per series (categorical x, as
    /// [`ChartKind::Lines`]).
    SteppedLines,
}

impl ChartKind {
    /// Pie-like kinds (slice-based, categorical labels unused).
    fn is_pie_like(self) -> bool {
        matches!(self, ChartKind::Pie | ChartKind::Donut)
    }
}

/// One data series.
#[derive(Clone, Debug, PartialEq)]
pub struct ChartSeries {
    /// Legend/label name.
    pub name: String,
    /// Values in category order.
    pub values: Vec<f64>,
    /// Explicit `(x, y)` points, used only by
    /// [`ChartKind::Scatter`]. Empty for ordinary series; the
    /// [`ChartSeries::xy`] constructors keep `values` in sync
    /// with the y components. A scatter series with no explicit
    /// points falls back to `x = point index`.
    pub points: Vec<(f64, f64)>,
    /// Explicit color (theme semantic cycle when `None`).
    pub color: Option<crate::style::StyleColor>,
}

impl ChartSeries {
    /// New series from values.
    #[must_use]
    pub fn new(name: impl Into<String>, values: Vec<f64>) -> ChartSeries {
        ChartSeries {
            name: name.into(),
            values,
            points: Vec::new(),
            color: None,
        }
    }

    /// Series with an explicit color.
    #[must_use]
    pub fn colored(
        name: impl Into<String>,
        values: Vec<f64>,
        color: crate::style::StyleColor,
    ) -> ChartSeries {
        ChartSeries {
            name: name.into(),
            values,
            points: Vec::new(),
            color: Some(color),
        }
    }

    /// Scatter series from explicit `(x, y)` points. `values`
    /// is set to the y components so summaries/domains/counts
    /// keep working unchanged.
    #[must_use]
    pub fn xy(name: impl Into<String>, points: Vec<(f64, f64)>) -> ChartSeries {
        let values = points.iter().map(|point| point.1).collect();
        ChartSeries {
            name: name.into(),
            values,
            points,
            color: None,
        }
    }

    /// Scatter series from explicit `(x, y)` points with a color.
    #[must_use]
    pub fn xy_colored(
        name: impl Into<String>,
        points: Vec<(f64, f64)>,
        color: crate::style::StyleColor,
    ) -> ChartSeries {
        let values = points.iter().map(|point| point.1).collect();
        ChartSeries {
            name: name.into(),
            values,
            points,
            color: Some(color),
        }
    }
}

/// The data point currently hovered (mouse) or focused
/// (keyboard) in a [`Chart`].
#[derive(Clone, Debug, PartialEq)]
pub struct ChartHover {
    /// Index into the chart's series. Always `0` for pie
    /// charts (slices come from the first series).
    pub series_index: usize,
    /// Category index for bar/line/area/stepped; point index
    /// for scatter; slice index for pie/donut.
    pub point_index: usize,
    /// Name of the hovered series (pie: the first series).
    pub series_name: String,
    /// Category label at `point_index`, when the chart has
    /// category labels (for pie/donut: the slice label; for
    /// scatter: always `None`).
    pub category: Option<String>,
    /// The data value at the hovered point (the y value for
    /// scatter).
    pub value: f64,
    /// The x value at the hovered point: `Some` for scatter,
    /// `None` for all categorical kinds.
    pub x: Option<f64>,
}

/// Callback receiving the hovered point (`Some`) or `None`
/// when the pointer leaves the plot area / no point is hit.
pub type ChartHoverHandler = Rc<dyn Fn(Option<ChartHover>, &mut Window, &mut App) + 'static>;

const PALETTE: [SemanticColor; 6] = [
    SemanticColor::Primary,
    SemanticColor::Accent,
    SemanticColor::Success,
    SemanticColor::Warning,
    SemanticColor::Info,
    SemanticColor::Destructive,
];

#[allow(clippy::float_cmp, clippy::cast_possible_truncation)] // exact-integer test; |value| < 1e15 fits i64
fn format_tick(value: f64) -> String {
    if value == value.trunc() && value.abs() < 1e15 {
        format!("{}", value as i64)
    } else {
        let text = format!("{value:.4}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Bar/line/area/pie/donut chart component.
pub struct Chart {
    id: ElementId,
    kind: ChartKind,
    series: Vec<ChartSeries>,
    categories: Vec<String>,
    title: Option<String>,
    height: f32,
    donut_hole: f32,
    show_grid: bool,
    show_legend: bool,
    theme: Option<Theme>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
    on_hover: Option<ChartHoverHandler>,
    focus_handle: Option<FocusHandle>,
}

impl std::fmt::Debug for Chart {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Chart")
            .field("kind", &self.kind)
            .field("series", &self.series.len())
            .finish_non_exhaustive()
    }
}

impl Chart {
    /// New chart of `kind`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, kind: ChartKind) -> Chart {
        Chart {
            id: id.into(),
            kind,
            series: Vec::new(),
            categories: Vec::new(),
            title: None,
            height: 220.0,
            donut_hole: 0.55,
            show_grid: true,
            show_legend: true,
            theme: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Image,
            ),
            on_hover: None,
            focus_handle: None,
        }
    }

    /// Append a series.
    #[must_use]
    pub fn series(mut self, series: ChartSeries) -> Chart {
        self.series.push(series);
        self
    }

    /// Append a series from name + values.
    #[must_use]
    pub fn add_series(mut self, name: impl Into<String>, values: Vec<f64>) -> Chart {
        self.series.push(ChartSeries::new(name, values));
        self
    }

    /// Append a scatter series from explicit `(x, y)` points.
    #[must_use]
    pub fn add_xy_series(mut self, name: impl Into<String>, points: Vec<(f64, f64)>) -> Chart {
        self.series.push(ChartSeries::xy(name, points));
        self
    }

    /// Category labels for the x-axis (values align by index).
    #[must_use]
    pub fn categories(mut self, categories: Vec<String>) -> Chart {
        self.categories = categories;
        self
    }

    /// Chart title (also the accessible name).
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Chart {
        self.title = Some(title.into());
        self
    }

    /// Plot height in logical px (default 220).
    #[must_use]
    pub fn height(mut self, height: f32) -> Chart {
        self.height = crate::motion::sanitize(height).max(24.0);
        self
    }

    /// Center-hole radius for [`ChartKind::Donut`] as a
    /// fraction of the outer radius, clamped to `0.0..=0.9`
    /// (default `0.55`; non-finite resets to the default).
    /// Ignored by other kinds. `0.0` makes a donut paint and
    /// hit-test exactly like a pie.
    #[must_use]
    pub fn donut_hole(mut self, factor: f32) -> Chart {
        self.donut_hole = if factor.is_finite() {
            factor.clamp(0.0, 0.9)
        } else {
            0.55
        };
        self
    }

    /// Horizontal grid lines at ticks.
    #[must_use]
    pub fn show_grid(mut self, show: bool) -> Chart {
        self.show_grid = show;
        self
    }

    /// Series legend below the plot.
    #[must_use]
    pub fn show_legend(mut self, show: bool) -> Chart {
        self.show_legend = show;
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Chart {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides for the chart container.
    #[must_use]
    pub fn style(mut self, style: Style) -> Chart {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name (defaults to the title).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Chart {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Hover callback: mouse position over the plot area
    /// resolves to the nearest bar / line point / scatter
    /// point / pie or donut slice, highlights it, and invokes
    /// the handler with the
    /// hovered point (`None` off-plot). Also receives
    /// keyboard-driven changes when a focus handle is set.
    /// Without this (and without [`Chart::focus_handle`]) the
    /// chart attaches no listeners and keeps no hover state.
    #[must_use]
    pub fn on_hover(
        mut self,
        handler: impl Fn(Option<ChartHover>, &mut Window, &mut App) + 'static,
    ) -> Chart {
        self.on_hover = Some(Rc::new(handler));
        self
    }

    /// Focus handle: makes the chart tabbable; ←/→/↑/↓ cycle
    /// the hovered point (wrapping), Home/End jump to the
    /// first/last point, with the same highlight and callback
    /// as mouse hover.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Chart {
        self.focus_handle = Some(handle);
        self
    }

    fn resolved_colors(&self, theme: &Theme) -> Vec<Hsla> {
        self.series
            .iter()
            .enumerate()
            .map(|(ix, series)| match series.color {
                Some(color) => color.resolve(theme),
                None => theme.colors.get(PALETTE[ix % PALETTE.len()]),
            })
            .collect()
    }

    #[allow(clippy::float_cmp)] // exact degenerate-range (lo == hi) check is intentional
    fn domain(&self) -> (f64, f64) {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for series in &self.series {
            for value in &series.values {
                if value.is_finite() {
                    lo = lo.min(*value);
                    hi = hi.max(*value);
                }
            }
            // Hand-built scatter series may carry only `points`.
            if self.kind == ChartKind::Scatter {
                for point in &series.points {
                    if point.1.is_finite() {
                        lo = lo.min(point.1);
                        hi = hi.max(point.1);
                    }
                }
            }
        }
        if lo == f64::INFINITY {
            return (0.0, 1.0);
        }
        match self.kind {
            ChartKind::Bars | ChartKind::Pie | ChartKind::Donut => (lo.min(0.0), hi.max(0.0)),
            ChartKind::Lines | ChartKind::Area | ChartKind::SteppedLines | ChartKind::Scatter => {
                if lo == hi {
                    (lo - 0.5, hi + 0.5)
                } else {
                    let pad = (hi - lo) * 0.05;
                    (lo - pad, hi + pad)
                }
            }
        }
    }

    /// Numeric x domain for scatter (padded like the y domain
    /// for line-like kinds); `(0, 1)` when there are no points.
    #[allow(clippy::float_cmp)] // exact degenerate-range (lo == hi) check is intentional
    fn x_domain(&self) -> (f64, f64) {
        let mut lo = f64::INFINITY;
        let mut hi = f64::NEG_INFINITY;
        for series in &self.series {
            for point in effective_points(series) {
                if point.0.is_finite() && point.1.is_finite() {
                    lo = lo.min(point.0);
                    hi = hi.max(point.0);
                }
            }
        }
        if lo == f64::INFINITY {
            return (0.0, 1.0);
        }
        if lo == hi {
            (lo - 0.5, hi + 0.5)
        } else {
            let pad = (hi - lo) * 0.05;
            (lo - pad, hi + pad)
        }
    }

    fn category_count(&self) -> usize {
        let from_series = self
            .series
            .iter()
            .map(|series| series.values.len().max(series.points.len()))
            .max()
            .unwrap_or(0);
        from_series.max(self.categories.len())
    }

    fn summary(&self) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(title) = &self.title {
            parts.push(title.clone());
        }
        for series in &self.series {
            let finite: Vec<f64> = if self.kind == ChartKind::Scatter {
                effective_points(series)
                    .iter()
                    .filter(|point| point.0.is_finite() && point.1.is_finite())
                    .map(|point| point.1)
                    .collect()
            } else {
                series
                    .values
                    .iter()
                    .copied()
                    .filter(|value| value.is_finite())
                    .collect()
            };
            if finite.is_empty() {
                parts.push(format!("{}: no data", series.name));
            } else {
                let min = finite.iter().copied().fold(f64::INFINITY, f64::min);
                let max = finite.iter().copied().fold(f64::NEG_INFINITY, f64::max);
                parts.push(format!(
                    "{}: {} points, min {}, max {}",
                    series.name,
                    finite.len(),
                    format_tick(min),
                    format_tick(max)
                ));
            }
        }
        parts.join("; ")
    }
}

/// Shared hover state for one chart id. GPUI rebuilds the
/// element tree (and this builder) every frame, so the state
/// lives in a bounded thread-local registry keyed by element
/// id — the same pattern as the scrollbar driver — instead
/// of in the consumed builder. Entries are only created for
/// charts with interaction enabled.
#[derive(Default)]
struct ChartHoverState {
    hover: Option<ChartHover>,
    bounds: Option<Bounds<Pixels>>,
}

const CHART_HOVER_STATE_CAP: usize = 64;

struct ChartHoverEntry {
    state: Rc<RefCell<ChartHoverState>>,
    last_used: u64,
}

thread_local! {
    static CHART_HOVER_LRU_TICK: Cell<u64> = const { Cell::new(0) };
    static CHART_HOVER_STATES: RefCell<HashMap<(WindowId, String), ChartHoverEntry>> =
        RefCell::new(HashMap::new());
}

fn next_chart_hover_tick() -> u64 {
    CHART_HOVER_LRU_TICK.with(|tick| {
        let next = tick.get().wrapping_add(1);
        tick.set(next);
        next
    })
}

fn chart_hover_state(window_id: WindowId, id: &ElementId) -> Rc<RefCell<ChartHoverState>> {
    let key = (window_id, format!("chart-hover:{id:?}"));
    let tick = next_chart_hover_tick();
    CHART_HOVER_STATES.with(|states| {
        let mut states = states.borrow_mut();
        if let Some(entry) = states.get_mut(&key) {
            entry.last_used = tick;
            return Rc::clone(&entry.state);
        }
        if states.len() >= CHART_HOVER_STATE_CAP
            && let Some(oldest_key) = states
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(k, _)| k.clone())
        {
            states.remove(&oldest_key);
        }
        let state = Rc::new(RefCell::new(ChartHoverState::default()));
        states.insert(
            key,
            ChartHoverEntry {
                state: Rc::clone(&state),
                last_used: tick,
            },
        );
        state
    })
}

/// Drop cached chart hover states belonging to a closed window.
pub(crate) fn clear_window(window_id: WindowId) {
    CHART_HOVER_STATES.with(|states| {
        states.borrow_mut().retain(|(wid, _), _| *wid != window_id);
    });
}

/// Update the shared hover, invoking the callback and
/// requesting a frame only when the hovered point changed.
fn set_hover(
    state: &Rc<RefCell<ChartHoverState>>,
    next: Option<ChartHover>,
    handler: Option<&ChartHoverHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    let changed = {
        let mut state = state.borrow_mut();
        if state.hover == next {
            false
        } else {
            state.hover.clone_from(&next);
            true
        }
    };
    if changed {
        if let Some(handler) = handler {
            handler(next, window, cx);
        }
        crate::motion::request_frame_coalesced(window);
    }
}

/// Effective `(x, y)` points of a series: its explicit
/// `points` when present, else `(index, value)` pairs.
#[allow(clippy::cast_precision_loss)] // point indexes are small by construction
fn effective_points(series: &ChartSeries) -> Vec<(f64, f64)> {
    if !series.points.is_empty() {
        return series.points.clone();
    }
    series
        .values
        .iter()
        .enumerate()
        .map(|(ix, value)| (ix as f64, *value))
        .collect()
}

/// Data needed for hit-testing (mirrors [`PlotData`] plus names).
#[derive(Clone)]
struct HoverGeom {
    kind: ChartKind,
    series_values: Vec<Vec<f64>>,
    series_points: Vec<Vec<(f64, f64)>>,
    series_names: Vec<String>,
    categories: Vec<String>,
    donut_hole: f32,
    x_domain: (f64, f64),
}

fn make_hover(geom: &HoverGeom, series_index: usize, point_index: usize) -> Option<ChartHover> {
    let (value, x) = if geom.kind == ChartKind::Scatter {
        let point = geom.series_points.get(series_index)?.get(point_index)?;
        if !point.0.is_finite() || !point.1.is_finite() {
            return None;
        }
        (point.1, Some(point.0))
    } else {
        let value = *geom.series_values.get(series_index)?.get(point_index)?;
        if !value.is_finite() {
            return None;
        }
        (value, None)
    };
    Some(ChartHover {
        series_index,
        point_index,
        series_name: geom
            .series_names
            .get(series_index)
            .cloned()
            .unwrap_or_default(),
        category: if geom.kind == ChartKind::Scatter {
            None
        } else {
            geom.categories.get(point_index).cloned()
        },
        value,
        x,
    })
}

/// All hoverable points in keyboard-cycle order (series-major;
/// pie/donut: positive slices of the first series).
fn hover_points(geom: &HoverGeom) -> Vec<ChartHover> {
    let mut points = Vec::new();
    match geom.kind {
        ChartKind::Scatter => {
            for (series_index, series) in geom.series_points.iter().enumerate() {
                for point_index in 0..series.len() {
                    if let Some(hover) = make_hover(geom, series_index, point_index) {
                        points.push(hover);
                    }
                }
            }
        }
        ChartKind::Pie | ChartKind::Donut => {
            if let Some(values) = geom.series_values.first() {
                for point_index in 0..values.len() {
                    if let Some(hover) = make_hover(geom, 0, point_index)
                        && hover.value > 0.0
                    {
                        points.push(hover);
                    }
                }
            }
        }
        _ => {
            for (series_index, values) in geom.series_values.iter().enumerate() {
                for point_index in 0..values.len() {
                    if let Some(hover) = make_hover(geom, series_index, point_index) {
                        points.push(hover);
                    }
                }
            }
        }
    }
    points
}

fn x_scale_for(domain: (f64, f64), bounds: Bounds<Pixels>) -> LinearScale {
    let plot_left = bounds.left() + px(6.0);
    let plot_right = bounds.right() - px(6.0);
    LinearScale::new(
        domain.0,
        domain.1,
        f32::from(plot_left),
        f32::from(plot_right),
    )
}

fn y_scale_for(domain: (f64, f64), bounds: Bounds<Pixels>) -> LinearScale {
    let plot_top = bounds.top() + px(6.0);
    let plot_bottom = bounds.bottom() - px(6.0);
    LinearScale::new(
        domain.0,
        domain.1,
        f32::from(plot_bottom),
        f32::from(plot_top),
    )
}

/// Bar layout shared by painting and hit-testing:
/// `(group_w, bar_w, gap, total_w)`.
fn bar_layout(
    bounds: Bounds<Pixels>,
    category_count: usize,
    series_count: usize,
) -> (Pixels, Pixels, Pixels, Pixels) {
    let group_w = bounds.size.width / category_count as f32;
    let series_count_f = series_count.max(1) as f32;
    let bar_w = group_w * 0.7 / series_count_f;
    let gap = bar_w * 0.15;
    let total_w = bar_w * series_count_f + gap * (series_count_f - 1.0).max(0.0);
    (group_w, bar_w, gap, total_w)
}

/// Positive pie slices as `(slice_index, value, start_angle, sweep)`.
#[allow(clippy::cast_precision_loss)] // slice fractions are small by construction
#[allow(clippy::cast_possible_truncation)] // slice fraction is in 0..=1, narrowed to the f32 angle domain
fn pie_slices(values: &[f64], total: f64) -> Vec<(usize, f64, f32, f32)> {
    let mut slices = Vec::new();
    let mut start_angle = -std::f32::consts::FRAC_PI_2;
    for (ix, value) in values.iter().enumerate() {
        let slice = if value.is_finite() && *value > 0.0 {
            *value / total
        } else {
            0.0
        };
        if slice <= 0.0 {
            continue;
        }
        let sweep = (slice as f32) * std::f32::consts::TAU;
        slices.push((ix, *value, start_angle, sweep));
        start_angle += sweep;
    }
    slices
}

fn pie_total(values: &[f64]) -> f64 {
    values
        .iter()
        .map(|value| {
            if value.is_finite() && *value > 0.0 {
                *value
            } else {
                0.0
            }
        })
        .sum()
}

/// Resolve a pointer position to the hovered point, using
/// exactly the geometry the painters use.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    clippy::too_many_lines
)] // category indexes are small by construction; nearest index is clamped to category_count - 1
fn hover_at(
    geom: &HoverGeom,
    bounds: Bounds<Pixels>,
    position: Point<Pixels>,
    y_scale: &LinearScale,
) -> Option<ChartHover> {
    if !bounds.contains(&position) {
        return None;
    }
    match geom.kind {
        ChartKind::Pie | ChartKind::Donut => {
            let values = geom.series_values.first()?;
            let total = pie_total(values);
            if total <= 0.0 {
                return None;
            }
            let center = bounds.center();
            let radius = bounds.size.width.min(bounds.size.height) * 0.5 - px(4.0);
            if radius <= px(0.0) {
                return None;
            }
            let dx = f32::from(position.x - center.x);
            let dy = f32::from(position.y - center.y);
            let radius_f = f32::from(radius);
            let dist_sq = dx * dx + dy * dy;
            if dist_sq > radius_f * radius_f {
                return None;
            }
            // Donut: the center hole is not a slice.
            let hole = if geom.kind == ChartKind::Donut {
                geom.donut_hole
            } else {
                0.0
            };
            let inner_f = radius_f * hole;
            if dist_sq < inner_f * inner_f {
                return None;
            }
            let rel =
                (dy.atan2(dx) + std::f32::consts::FRAC_PI_2).rem_euclid(std::f32::consts::TAU);
            let mut cumulative = 0.0f32;
            for (ix, _value, _start, sweep) in pie_slices(values, total) {
                cumulative += sweep;
                if rel < cumulative {
                    return make_hover(geom, 0, ix);
                }
            }
            // Rounding at the wrap point: last positive slice.
            pie_slices(values, total)
                .last()
                .and_then(|(ix, _, _, _)| make_hover(geom, 0, *ix))
        }
        ChartKind::Bars => {
            let category_count = geom.series_values.iter().map(Vec::len).max().unwrap_or(0);
            if category_count == 0 {
                return None;
            }
            let zero_y = px(y_scale.map(0.0));
            let (group_w, bar_w, gap, total_w) =
                bar_layout(bounds, category_count, geom.series_values.len());
            for (series_index, values) in geom.series_values.iter().enumerate() {
                for (point_index, value) in values.iter().enumerate() {
                    if !value.is_finite() {
                        continue;
                    }
                    let group_x =
                        bounds.left() + group_w * point_index as f32 + (group_w - total_w) * 0.5;
                    let x = group_x + (bar_w + gap) * series_index as f32;
                    let y = px(y_scale.map(*value));
                    let (top, height) = if y <= zero_y {
                        (y, zero_y - y)
                    } else {
                        (zero_y, y - zero_y)
                    };
                    if height <= px(0.0) {
                        continue;
                    }
                    let rect =
                        Bounds::new(point(x, top.max(bounds.top())), gpui::size(bar_w, height));
                    if position.x >= rect.left()
                        && position.x < rect.right()
                        && position.y >= rect.top()
                        && position.y < rect.bottom()
                    {
                        return make_hover(geom, series_index, point_index);
                    }
                }
            }
            None
        }
        ChartKind::Scatter => {
            // Nearest marker in px, within the same 24px
            // tolerance the line hover uses.
            let x_scale = x_scale_for(geom.x_domain, bounds);
            let mut best: Option<(usize, usize, f32)> = None;
            for (series_index, points) in geom.series_points.iter().enumerate() {
                for (point_index, point) in points.iter().enumerate() {
                    if !point.0.is_finite() || !point.1.is_finite() {
                        continue;
                    }
                    let dx = f32::from(position.x) - x_scale.map(point.0);
                    let dy = f32::from(position.y) - y_scale.map(point.1);
                    let dist_sq = dx * dx + dy * dy;
                    if best.is_none_or(|(_, _, best_sq)| dist_sq < best_sq) {
                        best = Some((series_index, point_index, dist_sq));
                    }
                }
            }
            match best {
                Some((series_index, point_index, dist_sq)) if dist_sq <= 24.0 * 24.0 => {
                    make_hover(geom, series_index, point_index)
                }
                _ => None,
            }
        }
        ChartKind::Lines | ChartKind::Area | ChartKind::SteppedLines => {
            let category_count = geom.series_values.iter().map(Vec::len).max().unwrap_or(0);
            if category_count == 0 {
                return None;
            }
            let step_x = if category_count > 1 {
                bounds.size.width / (category_count - 1) as f32
            } else {
                bounds.size.width * 0.5
            };
            let rel_x = f32::from(position.x - bounds.left());
            let step_f = f32::from(step_x);
            let point_index = if category_count == 1 || step_f <= 0.0 {
                0
            } else {
                #[allow(clippy::cast_sign_loss)]
                let nearest = (rel_x / step_f)
                    .round()
                    .clamp(0.0, (category_count - 1) as f32);
                nearest as usize
            };
            // Nearest series point in this category column,
            // within a small vertical tolerance of the pointer.
            let mut best: Option<(usize, Pixels)> = None;
            for (series_index, values) in geom.series_values.iter().enumerate() {
                let Some(value) = values.get(point_index) else {
                    continue;
                };
                if !value.is_finite() {
                    continue;
                }
                let y = px(y_scale.map(*value));
                let dy = (position.y - y).abs();
                if best.is_none_or(|(_, best_dy)| dy < best_dy) {
                    best = Some((series_index, dy));
                }
            }
            match best {
                Some((series_index, dy)) if dy <= px(24.0) => {
                    make_hover(geom, series_index, point_index)
                }
                _ => None,
            }
        }
    }
}

fn brighten(color: Hsla) -> Hsla {
    let mut bright = color;
    bright.l = (bright.l + (1.0 - bright.l) * 0.35).clamp(0.0, 1.0);
    bright
}

fn is_hovered(hover: Option<&ChartHover>, series_index: usize, point_index: usize) -> bool {
    hover.is_some_and(|h| h.series_index == series_index && h.point_index == point_index)
}

struct PlotData {
    kind: ChartKind,
    series_values: Vec<Vec<f64>>,
    series_points: Vec<Vec<(f64, f64)>>,
    series_colors: Vec<Hsla>,
    domain: (f64, f64),
    x_domain: (f64, f64),
    donut_hole: f32,
    ticks: Vec<f64>,
    x_ticks: Vec<f64>,
    grid_color: Hsla,
    zero_color: Hsla,
    show_grid: bool,
}

impl IntoElement for Chart {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // chart dispatch + paint wiring in one pass
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let comp_id = self.id.clone();
        let colors = self.resolved_colors(&theme);
        let (domain_min, domain_max) = self.domain();
        let ticks = nice_ticks(domain_min, domain_max, 5);
        let x_domain = self.x_domain();
        let x_ticks = if self.kind == ChartKind::Scatter {
            nice_ticks(x_domain.0, x_domain.1, 5)
        } else {
            Vec::new()
        };
        let category_count = self.category_count();
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none()
            && let Some(title) = &self.title
        {
            a11y_info.name = Some(title.clone().into());
        }
        a11y_info.description = Some(self.summary().into());
        if self.series.is_empty() || category_count == 0 {
            let empty = div()
                .id(comp_id.clone())
                .flex()
                .items_center()
                .justify_center()
                .h(px(self.height.max(24.0)))
                .text_color(theme.colors.get(SemanticColor::MutedForeground))
                .child("No data");
            return crate::accessibility::wrap_accessible(
                self.styles
                    .apply_all(empty, &theme, false)
                    .into_any_element(),
                a11y_info,
                None,
            );
        }
        let plot = PlotData {
            kind: self.kind,
            series_values: self.series.iter().map(|s| s.values.clone()).collect(),
            series_points: self.series.iter().map(effective_points).collect(),
            series_colors: colors.clone(),
            domain: (domain_min, domain_max),
            x_domain,
            donut_hole: if self.kind == ChartKind::Donut {
                self.donut_hole
            } else {
                0.0
            },
            ticks: ticks.clone(),
            x_ticks: x_ticks.clone(),
            grid_color: {
                let mut color = theme.colors.get(SemanticColor::Border);
                color.a *= 0.55;
                color
            },
            zero_color: theme.colors.get(SemanticColor::Border),
            show_grid: self.show_grid,
        };
        // Interaction is opt-in: without a hover callback or a
        // focus handle no state is kept and no listeners are
        // attached (zero idle cost). State is shared via the
        // id-keyed registry so it survives per-frame rebuilds.
        let interactive = self.on_hover.is_some() || self.focus_handle.is_some();
        let hover_geom = if interactive {
            Some(HoverGeom {
                kind: self.kind,
                series_values: self.series.iter().map(|s| s.values.clone()).collect(),
                series_points: self.series.iter().map(effective_points).collect(),
                series_names: self.series.iter().map(|s| s.name.clone()).collect(),
                categories: self.categories.clone(),
                donut_hole: if self.kind == ChartKind::Donut {
                    self.donut_hole
                } else {
                    0.0
                },
                x_domain,
            })
        } else {
            None
        };
        let bounds_id = interactive.then(|| comp_id.clone());
        let paint_id = interactive.then(|| comp_id.clone());
        let plot_canvas = canvas(
            move |bounds: Bounds<Pixels>, window: &mut Window, _cx| {
                if let Some(id) = &bounds_id {
                    let state = chart_hover_state(window.window_handle().window_id(), id);
                    state.borrow_mut().bounds = Some(bounds);
                }
            },
            move |bounds: Bounds<Pixels>, _state, window: &mut Window, _cx: &mut App| {
                let hover = paint_id.as_ref().and_then(|id| {
                    let state = chart_hover_state(window.window_handle().window_id(), id);
                    state.borrow().hover.clone()
                });
                paint_plot(&plot, bounds, window, hover.as_ref());
            },
        )
        .h(px(self.height.max(24.0)))
        .flex_1();
        let axis_width = px(44.0);
        let mut y_labels = div()
            .flex()
            .flex_col()
            .justify_between()
            .w(axis_width)
            .flex_none()
            .h(px(self.height.max(24.0)))
            .py(px(2.0));
        for tick in ticks.iter().rev() {
            y_labels = y_labels.child(
                div()
                    .w_full()
                    .flex()
                    .justify_end()
                    .pr(px(6.0))
                    .text_color(theme.colors.get(SemanticColor::MutedForeground))
                    .child(format_tick(*tick)),
            );
        }
        let mut column = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(1.0))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .child(y_labels)
                    .child(div().flex_1().min_w(px(0.0)).child(plot_canvas)),
            );
        if !self.kind.is_pie_like()
            && self.kind != ChartKind::Scatter
            && !self.categories.is_empty()
        {
            let mut x_row = div().flex().flex_row();
            x_row = x_row.child(div().w(axis_width).flex_none());
            let mut labels = div().flex_1().flex().flex_row();
            for category in &self.categories {
                labels = labels.child(
                    div()
                        .flex_1()
                        .flex()
                        .justify_center()
                        .text_color(theme.colors.get(SemanticColor::MutedForeground))
                        .child(category.clone()),
                );
            }
            x_row = x_row.child(labels);
            column = column.child(x_row);
        }
        if self.kind == ChartKind::Scatter && !x_ticks.is_empty() {
            let mut x_row = div().flex().flex_row();
            x_row = x_row.child(div().w(axis_width).flex_none());
            let mut labels = div().flex_1().flex().flex_row().justify_between();
            for tick in &x_ticks {
                labels = labels.child(
                    div()
                        .text_color(theme.colors.get(SemanticColor::MutedForeground))
                        .child(format_tick(*tick)),
                );
            }
            x_row = x_row.child(labels);
            column = column.child(x_row);
        }
        if self.show_legend && self.series.len() > 1
            || self.kind.is_pie_like() && !self.series.is_empty() && self.show_legend
        {
            let mut legend = div()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(theme.tokens.spacing(3.0));
            if self.kind.is_pie_like() {
                if let Some(first) = self.series.first() {
                    for (ix, value) in first.values.iter().enumerate() {
                        let label = self
                            .categories
                            .get(ix)
                            .cloned()
                            .unwrap_or_else(|| format!("Slice {ix}"));
                        legend = legend.child(legend_chip(
                            &theme,
                            colors
                                .get(ix % colors.len().max(1))
                                .copied()
                                .unwrap_or(Hsla::default()),
                            format!("{label}: {}", format_tick(*value)),
                        ));
                    }
                }
            } else {
                for (ix, series) in self.series.iter().enumerate() {
                    legend = legend.child(legend_chip(
                        &theme,
                        colors[ix % colors.len().max(1)],
                        series.name.clone(),
                    ));
                }
            }
            column = column.child(legend);
        }
        if let Some(geom) = &hover_geom {
            let handler = self.on_hover.clone();
            let y_scale_domain = self.domain();
            let mouse_id = comp_id.clone();
            let mouse_geom = geom.clone();
            let mouse_handler = handler.clone();
            column = column.on_mouse_move(move |event: &MouseMoveEvent, window, cx| {
                let mouse_state = chart_hover_state(window.window_handle().window_id(), &mouse_id);
                let bounds = mouse_state.borrow().bounds;
                let next = bounds.and_then(|b| {
                    hover_at(
                        &mouse_geom,
                        b,
                        event.position,
                        &y_scale_for(y_scale_domain, b),
                    )
                });
                set_hover(&mouse_state, next, mouse_handler.as_ref(), window, cx);
            });
            let leave_id = comp_id.clone();
            let leave_handler = handler.clone();
            column = column.on_hover(move |hovered: &bool, window, cx| {
                if !*hovered {
                    let leave_state =
                        chart_hover_state(window.window_handle().window_id(), &leave_id);
                    set_hover(&leave_state, None, leave_handler.as_ref(), window, cx);
                }
            });
            if let Some(handle) = &self.focus_handle {
                column = column.track_focus(handle).tab_stop(true);
                let key_id = comp_id.clone();
                let key_handler = handler.clone();
                let points = hover_points(geom);
                column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if points.is_empty() {
                        return;
                    }
                    let key_state = chart_hover_state(window.window_handle().window_id(), &key_id);
                    let current = key_state.borrow().hover.clone();
                    let position = current.as_ref().and_then(|hover| {
                        points.iter().position(|point| {
                            point.series_index == hover.series_index
                                && point.point_index == hover.point_index
                        })
                    });
                    let index = match event.keystroke.key.as_str() {
                        "right" | "down" => position.map_or(0, |ix| (ix + 1) % points.len()),
                        "left" | "up" => position.map_or(points.len() - 1, |ix| {
                            (ix + points.len() - 1) % points.len()
                        }),
                        "home" => 0,
                        "end" => points.len() - 1,
                        _ => return,
                    };
                    set_hover(
                        &key_state,
                        Some(points[index].clone()),
                        key_handler.as_ref(),
                        window,
                        cx,
                    );
                });
            }
        }
        let a11y_focus = self.focus_handle.clone();
        let element = self
            .styles
            .apply_all(column, &theme, false)
            .into_any_element();
        crate::accessibility::wrap_accessible(element, a11y_info, a11y_focus)
    }
}

fn legend_chip(theme: &Theme, color: Hsla, label: String) -> AnyElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(theme.tokens.spacing(1.0))
        .child(div().w(px(10.0)).h(px(10.0)).rounded(px(2.0)).bg(color))
        .child(
            div()
                .text_color(theme.colors.get(SemanticColor::Foreground))
                .child(label),
        )
        .into_any_element()
}

fn paint_plot(
    plot: &PlotData,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    hover: Option<&ChartHover>,
) {
    if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
        return;
    }
    let y_scale = y_scale_for(plot.domain, bounds);
    if plot.show_grid {
        for tick in &plot.ticks {
            let y = point(bounds.left(), px(y_scale.map(*tick)));
            let mut builder = PathBuilder::stroke(px(1.0));
            builder.move_to(y);
            builder.line_to(point(bounds.right(), y.y));
            if let Ok(path) = builder.build() {
                window.paint_path(path, plot.grid_color);
            }
        }
    }
    if plot.kind == ChartKind::Scatter && plot.show_grid {
        let x_scale = x_scale_for(plot.x_domain, bounds);
        for tick in &plot.x_ticks {
            let x = px(x_scale.map(*tick));
            let mut builder = PathBuilder::stroke(px(1.0));
            builder.move_to(point(x, bounds.top()));
            builder.line_to(point(x, bounds.bottom()));
            if let Ok(path) = builder.build() {
                window.paint_path(path, plot.grid_color);
            }
        }
    }
    match plot.kind {
        ChartKind::Pie | ChartKind::Donut => paint_pie(plot, bounds, window, hover),
        ChartKind::Bars => paint_bars(plot, bounds, window, &y_scale, hover),
        ChartKind::Lines => paint_lines(plot, bounds, window, &y_scale, false, false, hover),
        ChartKind::Area => paint_lines(plot, bounds, window, &y_scale, true, false, hover),
        ChartKind::SteppedLines => paint_lines(plot, bounds, window, &y_scale, false, true, hover),
        ChartKind::Scatter => paint_scatter(plot, bounds, window, &y_scale, hover),
    }
    let _ = plot.zero_color;
}

fn paint_bars(
    plot: &PlotData,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    y_scale: &LinearScale,
    hover: Option<&ChartHover>,
) {
    let category_count = plot.series_values.iter().map(Vec::len).max().unwrap_or(0);
    if category_count == 0 || bounds.size.width <= px(0.0) {
        return;
    }
    let zero_y = px(y_scale.map(0.0));
    // Zero baseline.
    window.paint_quad(fill(
        Bounds::new(
            point(bounds.left(), zero_y),
            gpui::size(bounds.size.width, px(1.0)),
        ),
        plot.zero_color,
    ));
    let (group_w, bar_w, gap, total_w) =
        bar_layout(bounds, category_count, plot.series_values.len());
    for (series_ix, values) in plot.series_values.iter().enumerate() {
        let base_color = plot.series_colors[series_ix % plot.series_colors.len().max(1)];
        for (cat_ix, value) in values.iter().enumerate() {
            if !value.is_finite() {
                continue;
            }
            let group_x = bounds.left() + group_w * cat_ix as f32 + (group_w - total_w) * 0.5;
            let x = group_x + (bar_w + gap) * series_ix as f32;
            let y = px(y_scale.map(*value));
            let (top, height) = if y <= zero_y {
                (y, zero_y - y)
            } else {
                (zero_y, y - zero_y)
            };
            if height <= px(0.0) {
                continue;
            }
            let color = if is_hovered(hover, series_ix, cat_ix) {
                brighten(base_color)
            } else {
                base_color
            };
            window.paint_quad(
                fill(
                    Bounds::new(point(x, top.max(bounds.top())), gpui::size(bar_w, height)),
                    color,
                )
                .corner_radii(px(2.0)),
            );
        }
    }
}

fn paint_lines(
    plot: &PlotData,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    y_scale: &LinearScale,
    filled: bool,
    stepped: bool,
    hover: Option<&ChartHover>,
) {
    let category_count = plot.series_values.iter().map(Vec::len).max().unwrap_or(0);
    if category_count == 0 || bounds.size.width <= px(0.0) {
        return;
    }
    let step_x = if category_count > 1 {
        bounds.size.width / (category_count - 1) as f32
    } else {
        bounds.size.width * 0.5
    };
    for (series_ix, values) in plot.series_values.iter().enumerate() {
        let color = plot.series_colors[series_ix % plot.series_colors.len().max(1)];
        let points: Vec<(usize, Point<Pixels>)> = values
            .iter()
            .enumerate()
            .filter(|(_, value)| value.is_finite())
            .map(|(ix, value)| {
                (
                    ix,
                    point(bounds.left() + step_x * ix as f32, px(y_scale.map(*value))),
                )
            })
            .collect();
        if points.len() < 2 {
            continue;
        }
        if filled {
            let mut builder = PathBuilder::fill();
            builder.move_to(points[0].1);
            let mut prev = points[0].1;
            for p in &points[1..] {
                if stepped {
                    builder.line_to(point(p.1.x, prev.y));
                }
                builder.line_to(p.1);
                prev = p.1;
            }
            let Some(last) = points.last().copied() else {
                continue;
            };
            let first = points[0].1;
            builder.line_to(point(last.1.x, bounds.bottom()));
            builder.line_to(point(first.x, bounds.bottom()));
            builder.close();
            if let Ok(path) = builder.build() {
                let mut faded = color;
                faded.a *= 0.3;
                window.paint_path(path, faded);
            }
        }
        let mut builder = PathBuilder::stroke(px(2.0));
        builder.move_to(points[0].1);
        let mut prev = points[0].1;
        for p in &points[1..] {
            if stepped {
                builder.line_to(point(p.1.x, prev.y));
            }
            builder.line_to(p.1);
            prev = p.1;
        }
        if let Ok(path) = builder.build() {
            window.paint_path(path, color);
        }
        for (point_ix, p) in &points {
            let hovered = is_hovered(hover, series_ix, *point_ix);
            let (half, diameter, marker_color) = if hovered {
                (px(6.0), px(12.0), brighten(color))
            } else {
                (px(3.0), px(6.0), color)
            };
            window.paint_quad(
                fill(
                    Bounds::new(
                        point(p.x - half, p.y - half),
                        gpui::size(diameter, diameter),
                    ),
                    marker_color,
                )
                .corner_radii(half),
            );
        }
    }
}

fn paint_scatter(
    plot: &PlotData,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    y_scale: &LinearScale,
    hover: Option<&ChartHover>,
) {
    if bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
        return;
    }
    let x_scale = x_scale_for(plot.x_domain, bounds);
    for (series_ix, points) in plot.series_points.iter().enumerate() {
        let color = plot.series_colors[series_ix % plot.series_colors.len().max(1)];
        for (point_ix, pt) in points.iter().enumerate() {
            if !pt.0.is_finite() || !pt.1.is_finite() {
                continue;
            }
            let p = point(px(x_scale.map(pt.0)), px(y_scale.map(pt.1)));
            // Same marker convention as line points, slightly
            // larger at rest since there is no polyline.
            let (half, diameter, marker_color) = if is_hovered(hover, series_ix, point_ix) {
                (px(6.0), px(12.0), brighten(color))
            } else {
                (px(4.0), px(8.0), color)
            };
            window.paint_quad(
                fill(
                    Bounds::new(
                        point(p.x - half, p.y - half),
                        gpui::size(diameter, diameter),
                    ),
                    marker_color,
                )
                .corner_radii(half),
            );
        }
    }
}

#[allow(clippy::cast_precision_loss)] // segment counts are small by construction
fn paint_pie(
    plot: &PlotData,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    hover: Option<&ChartHover>,
) {
    let Some(values) = plot.series_values.first() else {
        return;
    };
    let total: f64 = pie_total(values);
    if total <= 0.0 || bounds.size.width <= px(0.0) || bounds.size.height <= px(0.0) {
        return;
    }
    let center = bounds.center();
    let radius = bounds.size.width.min(bounds.size.height) * 0.5 - px(4.0);
    if radius <= px(0.0) {
        return;
    }
    for (ix, _value, start_angle, sweep) in pie_slices(values, total) {
        let base_color = plot.series_colors[ix % plot.series_colors.len().max(1)];
        let color = if is_hovered(hover, 0, ix) {
            brighten(base_color)
        } else {
            base_color
        };
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        // sweep is in 0..=TAU, so the step count is small and >= 0
        let steps = ((sweep / 0.15).ceil() as usize).max(2);
        let hole = if plot.kind == ChartKind::Donut {
            plot.donut_hole
        } else {
            0.0
        };
        let inner_radius = radius * hole;
        let arc_point = |angle: f32, r: Pixels| {
            let (sin, cos) = angle.sin_cos();
            point(
                center.x + px(cos * f32::from(r)),
                center.y + px(sin * f32::from(r)),
            )
        };
        let mut builder = PathBuilder::fill();
        if hole <= 0.0 {
            builder.move_to(center);
            for step in 0..=steps {
                let angle = start_angle + sweep * (step as f32 / steps as f32);
                builder.line_to(arc_point(angle, radius));
            }
        } else {
            // Annular sector: outer arc forward, inner arc back.
            builder.move_to(arc_point(start_angle, radius));
            for step in 1..=steps {
                let angle = start_angle + sweep * (step as f32 / steps as f32);
                builder.line_to(arc_point(angle, radius));
            }
            for step in (0..=steps).rev() {
                let angle = start_angle + sweep * (step as f32 / steps as f32);
                builder.line_to(arc_point(angle, inner_radius));
            }
        }
        builder.close();
        if let Ok(path) = builder.build() {
            window.paint_path(path, color);
        }
    }
}

/// Mini trend line without axes (table cells, dashboards, list
/// rows). Pure canvas paint over normalized values; no listeners,
/// no hover state, zero idle cost.
#[derive(Clone, Debug)]
pub struct Sparkline {
    values: Vec<f64>,
    color: Option<crate::style::StyleColor>,
    width: f32,
    height: f32,
    stroke_width: f32,
    filled: bool,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl Sparkline {
    /// New sparkline over `values`.
    #[must_use]
    pub fn new(values: Vec<f64>) -> Sparkline {
        Sparkline {
            values,
            color: None,
            width: 96.0,
            height: 28.0,
            stroke_width: 1.5,
            filled: false,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Image,
            ),
        }
    }

    /// Line color (theme semantic cycle primary when unset).
    #[must_use]
    pub fn color(mut self, color: crate::style::StyleColor) -> Sparkline {
        self.color = Some(color);
        self
    }

    /// Fixed size in logical px (default 96×28).
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Sparkline {
        self.width = width.max(8.0);
        self.height = height.max(8.0);
        self
    }

    /// Line stroke width in logical px (default 1.5).
    #[must_use]
    pub fn stroke_width(mut self, width: f32) -> Sparkline {
        self.stroke_width = width.max(0.5);
        self
    }

    /// Fill the area under the line (translucent).
    #[must_use]
    pub fn filled(mut self, filled: bool) -> Sparkline {
        self.filled = filled;
        self
    }

    /// Accessible name (defaults to a values summary).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Sparkline {
        self.accessibility.name = Some(label.into());
        self
    }
}

impl Default for Sparkline {
    fn default() -> Sparkline {
        Sparkline::new(Vec::new())
    }
}

impl IntoElement for Sparkline {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines, clippy::cast_possible_truncation)] // single-pass paint; normalized 0..1 fraction narrowed to f32 px
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(None);
        let color = self
            .color
            .as_ref()
            .map_or_else(|| theme.colors.primary, |c| c.resolve(&theme));
        let values: Rc<Vec<f64>> = Rc::new(
            self.values
                .iter()
                .copied()
                .filter(|v| v.is_finite())
                .collect(),
        );
        let summary = values
            .iter()
            .map(|v| format!("{v:.2}"))
            .collect::<Vec<_>>()
            .join(", ");
        let width = self.width;
        let height = self.height;
        let stroke_width = self.stroke_width;
        let filled = self.filled;
        let element = div().w(px(width)).h(px(height)).child(
            canvas(
                |_bounds, _window, _cx| (),
                move |bounds: Bounds<Pixels>, _state, window: &mut Window, _cx: &mut App| {
                    if values.is_empty() || bounds.size.width <= px(0.0) {
                        return;
                    }
                    let (lo, hi) = values
                        .iter()
                        .fold((f64::INFINITY, f64::NEG_INFINITY), |acc, v| {
                            (acc.0.min(*v), acc.1.max(*v))
                        });
                    let span = if (hi - lo).abs() < f64::EPSILON {
                        1.0
                    } else {
                        hi - lo
                    };
                    let pad = (hi - lo).abs() * 0.05 + f64::EPSILON;
                    let lo = lo - pad;
                    let span = span + pad * 2.0;
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    let point_at = |ix: usize, v: f64| {
                        let x = if values.len() == 1 {
                            w / 2.0
                        } else {
                            w * (ix as f32) / ((values.len() - 1) as f32)
                        };
                        let y = h - (((v - lo) / span) as f32 * h);
                        point(
                            bounds.origin.x + px(x),
                            bounds.origin.y + px(y.clamp(0.0, h)),
                        )
                    };
                    if filled {
                        let mut fill_builder = PathBuilder::fill();
                        for (ix, v) in values.iter().enumerate() {
                            let p = point_at(ix, *v);
                            if ix == 0 {
                                fill_builder.move_to(p);
                            } else {
                                fill_builder.line_to(p);
                            }
                        }
                        let first = point_at(0, values[0]);
                        let last = point_at(values.len() - 1, values[values.len() - 1]);
                        fill_builder.line_to(point(last.x, bounds.bottom()));
                        fill_builder.line_to(point(first.x, bounds.bottom()));
                        fill_builder.close();
                        if let Ok(path) = fill_builder.build() {
                            let mut fill_color = color;
                            fill_color.a *= 0.25;
                            window.paint_path(path, fill_color);
                        }
                    }
                    if values.len() == 1 {
                        let p = point_at(0, values[0]);
                        let r = px(stroke_width);
                        window.paint_quad(fill(
                            Bounds::new(point(p.x - r, p.y - r), gpui::size(r * 2.0, r * 2.0)),
                            color,
                        ));
                        return;
                    }
                    let mut builder = PathBuilder::stroke(px(stroke_width));
                    for (ix, v) in values.iter().enumerate() {
                        let p = point_at(ix, *v);
                        if ix == 0 {
                            builder.move_to(p);
                        } else {
                            builder.line_to(p);
                        }
                    }
                    if let Ok(path) = builder.build() {
                        window.paint_path(path, color);
                    }
                },
            )
            .size_full(),
        );
        let mut info = self.accessibility.clone();
        if info.name.is_none() {
            info.name = Some(format!("Sparkline: {summary}").into());
        }
        crate::accessibility::wrap_accessible(element.into_any_element(), info, None)
    }
}
