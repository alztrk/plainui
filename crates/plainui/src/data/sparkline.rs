//! Standalone `Sparkline` component: a compact, axisless, legendless
//! single-series mini trend visualization built directly on GPUI's
//! canvas primitives (`paint_path` / `paint_quad`) and PlainUI's
//! [`Theme`], [`Density`], accessibility, and reduced-motion systems.
//!
//! `Sparkline` is independent of [`crate::charts::Chart`] — it carries
//! no axes, no tick labels, no legend chrome, no hover registry, and
//! zero idle cost. It supports [`SparklineStyle::Line`],
//! [`SparklineStyle::Area`], and [`SparklineStyle::Bar`] renderings,
//! theme and semantic trend colouring, optional min/max/last markers,
//! and an optional reference baseline.
//!
//! Non-finite inputs (`NaN`, `±inf`), empty slices, single-point
//! series, and flat/constant series are all handled without panicking.

use crate::accessibility::{AccessibilityInfo, SemanticRole, wrap_accessible};
use crate::motion::{
    AnimationConfig, AnimationTrigger, MotionPreference, sanitize, wrap_config_motion_effect,
};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleColor, StyleProps};
use crate::theme::{Theme, resolve_theme};
use crate::tokens::Density;
use gpui::{
    AnyElement, App, Bounds, ElementId, Hsla, IntoElement, ParentElement, PathBuilder, Pixels,
    Point, SharedString, Styled, Window, canvas, div, fill, point, px,
};
use std::rc::Rc;

const DEFAULT_WIDTH_STEPS: f32 = 24.0;
const DEFAULT_HEIGHT_STEPS: f32 = 7.0;
const MIN_DIMENSION_PX: f32 = 8.0;
const DEFAULT_STROKE_WIDTH: f32 = 1.5;
const DEFAULT_FILL_OPACITY: f32 = 0.22;
const DEFAULT_BAR_GAP: f32 = 2.0;

/// Visual style of a [`Sparkline`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SparklineStyle {
    /// Stroked polyline without fill.
    #[default]
    Line,
    /// Stroked polyline with a translucent area fill underneath.
    Area,
    /// Compact vertical bars anchored to the zero baseline.
    Bar,
}

/// Overall direction of a [`Sparkline`] series from its first finite
/// value to its last finite value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SparklineTrend {
    /// Last finite value is strictly greater than the first.
    Rising,
    /// Last finite value is strictly less than the first.
    Falling,
    /// Fewer than two finite values, or first and last values are equal.
    #[default]
    Flat,
}

impl SparklineTrend {
    /// Short lowercase label used in accessible summaries.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            SparklineTrend::Rising => "rising",
            SparklineTrend::Falling => "falling",
            SparklineTrend::Flat => "flat",
        }
    }

    /// Semantic theme colour corresponding to this trend direction.
    #[must_use]
    pub const fn semantic_color(self) -> SemanticColor {
        match self {
            SparklineTrend::Rising => SemanticColor::Success,
            SparklineTrend::Falling => SemanticColor::Destructive,
            SparklineTrend::Flat => SemanticColor::MutedForeground,
        }
    }
}

/// Colour resolution policy for a [`Sparkline`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum SparklineColor {
    /// Use [`SemanticColor::Primary`] from the active theme.
    #[default]
    ThemePrimary,
    /// Use semantic trend colours ([`SemanticColor::Success`] when
    /// rising, [`SemanticColor::Destructive`] when falling,
    /// [`SemanticColor::MutedForeground`] when flat).
    SemanticTrend,
    /// Use a specific [`SemanticColor`] role from the active theme.
    Semantic(SemanticColor),
    /// Use an explicit [`StyleColor`] value.
    Custom(StyleColor),
}

impl SparklineColor {
    /// Resolve the colour against `theme` and the series `trend`.
    #[must_use]
    pub fn resolve(self, theme: &Theme, trend: SparklineTrend) -> Hsla {
        match self {
            SparklineColor::ThemePrimary => theme.colors.get(SemanticColor::Primary),
            SparklineColor::SemanticTrend => theme.colors.get(trend.semantic_color()),
            SparklineColor::Semantic(role) => theme.colors.get(role),
            SparklineColor::Custom(color) => color.resolve(theme),
        }
    }
}

/// Optional horizontal reference baseline drawn behind a [`Sparkline`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SparklineBaseline {
    /// Horizontal reference line at `0.0`.
    Zero,
    /// Horizontal reference line at the arithmetic mean of finite samples.
    Mean,
    /// Horizontal reference line at the median of finite samples.
    Median,
    /// Horizontal reference line at an explicit finite value (ignored
    /// if `NaN` or infinite).
    Value(f64),
}

/// Optional highlight markers rendered on key points of a [`Sparkline`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SparklineMarkers {
    /// Highlight the minimum finite sample.
    pub min: bool,
    /// Highlight the maximum finite sample.
    pub max: bool,
    /// Highlight the final finite sample.
    pub last: bool,
}

impl SparklineMarkers {
    /// No markers enabled.
    #[must_use]
    pub const fn new() -> SparklineMarkers {
        SparklineMarkers {
            min: false,
            max: false,
            last: false,
        }
    }

    /// Enable min, max, and last-point markers.
    #[must_use]
    pub const fn all() -> SparklineMarkers {
        SparklineMarkers {
            min: true,
            max: true,
            last: true,
        }
    }

    /// Enable min and max markers only.
    #[must_use]
    pub const fn extrema() -> SparklineMarkers {
        SparklineMarkers {
            min: true,
            max: true,
            last: false,
        }
    }

    /// Enable only the last-point marker.
    #[must_use]
    pub const fn last_only() -> SparklineMarkers {
        SparklineMarkers {
            min: false,
            max: false,
            last: true,
        }
    }

    /// Set whether to show the minimum-value marker.
    #[must_use]
    pub const fn min(mut self, show: bool) -> SparklineMarkers {
        self.min = show;
        self
    }

    /// Set whether to show the maximum-value marker.
    #[must_use]
    pub const fn max(mut self, show: bool) -> SparklineMarkers {
        self.max = show;
        self
    }

    /// Set whether to show the last-value marker.
    #[must_use]
    pub const fn last(mut self, show: bool) -> SparklineMarkers {
        self.last = show;
        self
    }

    /// Whether any marker is enabled.
    #[must_use]
    pub const fn any(self) -> bool {
        self.min || self.max || self.last
    }
}

/// Sanitized single-series statistics computed from raw sparkline values.
///
/// Non-finite inputs (`NaN`, `+inf`, `-inf`) are removed up front so
/// downstream geometry and summaries never encounter non-finite math.
#[derive(Clone, Debug, PartialEq)]
pub struct SparklineMetrics {
    /// Finite values in input order.
    pub values: Vec<f64>,
    /// Number of non-finite values discarded from the raw input.
    pub dropped_non_finite: usize,
    /// Minimum finite value, if any.
    pub min: Option<f64>,
    /// Maximum finite value, if any.
    pub max: Option<f64>,
    /// First finite value, if any.
    pub first: Option<f64>,
    /// Last finite value, if any.
    pub last: Option<f64>,
    /// Arithmetic mean of finite values, if any.
    pub mean: Option<f64>,
    /// Median of finite values, if any.
    pub median: Option<f64>,
    /// Index of the first minimum value inside [`Self::values`].
    pub min_index: Option<usize>,
    /// Index of the first maximum value inside [`Self::values`].
    pub max_index: Option<usize>,
    /// Direction from [`Self::first`] to [`Self::last`].
    pub trend: SparklineTrend,
}

impl SparklineMetrics {
    /// Sanitize `raw` values and compute summary statistics without panicking.
    #[must_use]
    pub fn from_values(raw: &[f64]) -> SparklineMetrics {
        let mut values = Vec::with_capacity(raw.len());
        let mut dropped_non_finite = 0usize;
        for &value in raw {
            if value.is_finite() {
                values.push(value);
            } else {
                dropped_non_finite += 1;
            }
        }
        if values.is_empty() {
            return SparklineMetrics {
                values,
                dropped_non_finite,
                min: None,
                max: None,
                first: None,
                last: None,
                mean: None,
                median: None,
                min_index: None,
                max_index: None,
                trend: SparklineTrend::Flat,
            };
        }

        let mut min_val = values[0];
        let mut max_val = values[0];
        let mut min_index = 0usize;
        let mut max_index = 0usize;
        let mut mean_acc = 0.0f64;

        for (ix, &value) in values.iter().enumerate() {
            if value < min_val {
                min_val = value;
                min_index = ix;
            }
            if value > max_val {
                max_val = value;
                max_index = ix;
            }
            // Incremental mean avoids overflow for large finite values.
            mean_acc += (value - mean_acc) / (ix + 1) as f64;
        }

        let mut sorted = values.clone();
        sorted.sort_by(f64::total_cmp);
        let mid = sorted.len() / 2;
        let median_val = if sorted.len() % 2 == 1 {
            sorted[mid]
        } else {
            let lo = sorted[mid - 1];
            let hi = sorted[mid];
            lo + (hi - lo) * 0.5
        };

        let first = values.first().copied();
        let last = values.last().copied();
        let trend = match (values.len(), first, last) {
            (n, Some(a), Some(b)) if n >= 2 => {
                if b > a {
                    SparklineTrend::Rising
                } else if b < a {
                    SparklineTrend::Falling
                } else {
                    SparklineTrend::Flat
                }
            }
            _ => SparklineTrend::Flat,
        };

        SparklineMetrics {
            values,
            dropped_non_finite,
            min: Some(min_val),
            max: Some(max_val),
            first,
            last,
            mean: mean_acc.is_finite().then_some(mean_acc),
            median: median_val.is_finite().then_some(median_val),
            min_index: Some(min_index),
            max_index: Some(max_index),
            trend,
        }
    }

    /// Number of finite samples.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether there are zero finite samples.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Whether every finite sample has the same value (including empty
    /// and single-point series).
    #[must_use]
    #[allow(clippy::float_cmp)] // exact equality between finite min and max defines a flat series
    pub fn is_constant(&self) -> bool {
        match (self.min, self.max) {
            (Some(lo), Some(hi)) => lo == hi,
            _ => true,
        }
    }

    /// Index of the last finite sample inside [`Self::values`].
    #[must_use]
    pub fn last_index(&self) -> Option<usize> {
        self.values.len().checked_sub(1)
    }

    /// Resolve a [`SparklineBaseline`] to a concrete finite domain value.
    #[must_use]
    pub fn resolve_baseline(&self, baseline: SparklineBaseline) -> Option<f64> {
        if self.is_empty() {
            return None;
        }
        match baseline {
            SparklineBaseline::Zero => Some(0.0),
            SparklineBaseline::Mean => self.mean,
            SparklineBaseline::Median => self.median,
            SparklineBaseline::Value(value) => value.is_finite().then_some(value),
        }
    }
}

/// One projected sample in local sparkline coordinates (`0..=width`,
/// `0..=height`, origin at top-left).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SparklinePoint {
    /// Index into the sanitized finite sample slice.
    pub index: usize,
    /// Original finite sample value.
    pub value: f64,
    /// Normalized horizontal coordinate in `0.0..=1.0` (`0.5` for a single point).
    pub normalized_x: f32,
    /// Normalized vertical coordinate in `0.0..=1.0` (`0.0` bottom, `1.0` top,
    /// `0.5` for a flat line/area series).
    pub normalized_y: f32,
    /// Local pixel x coordinate from the left edge.
    pub x: f32,
    /// Local pixel y coordinate from the top edge.
    pub y: f32,
}

/// One projected vertical bar rectangle in local sparkline coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SparklineBar {
    /// Index into the sanitized finite sample slice.
    pub index: usize,
    /// Original finite sample value.
    pub value: f64,
    /// Left x coordinate in local pixels.
    pub x: f32,
    /// Top y coordinate in local pixels.
    pub y: f32,
    /// Bar width in local pixels.
    pub width: f32,
    /// Bar height in local pixels.
    pub height: f32,
}

/// Pure, renderer-independent sparkline geometry computed from
/// [`SparklineMetrics`] and box dimensions.
#[derive(Clone, Debug, PartialEq)]
pub struct SparklineGeometry {
    /// Resolved vertical domain `(min, max)`.
    pub domain: (f64, f64),
    /// Projected points in sample order (also used to anchor markers).
    pub points: Vec<SparklinePoint>,
    /// Projected bar rectangles (populated for [`SparklineStyle::Bar`]).
    pub bars: Vec<SparklineBar>,
    /// Local pixel y coordinate of the optional reference baseline.
    pub baseline_y: Option<f32>,
    /// Local pixel y coordinate of the `0.0` baseline.
    pub zero_y: f32,
    /// Projected minimum-value point, if non-empty.
    pub min_point: Option<SparklinePoint>,
    /// Projected maximum-value point, if non-empty.
    pub max_point: Option<SparklinePoint>,
    /// Projected last-value point, if non-empty.
    pub last_point: Option<SparklinePoint>,
}

impl SparklineGeometry {
    /// Compute local sparkline geometry for `metrics` inside a box of
    /// `width × height` logical pixels.
    #[must_use]
    #[allow(
        clippy::too_many_arguments,
        clippy::cast_possible_truncation,
        clippy::float_cmp
    )] // pure geometry entry point; normalized 0..1 f64 → f32; exact degenerate-span test
    pub fn compute(
        metrics: &SparklineMetrics,
        style: SparklineStyle,
        baseline: Option<SparklineBaseline>,
        domain_override: Option<(f64, f64)>,
        width: f32,
        height: f32,
        padding: f32,
        bar_gap: f32,
    ) -> SparklineGeometry {
        let width = sanitize(width).max(0.0);
        let height = sanitize(height).max(0.0);
        let padding = sanitize(padding).max(0.0);
        let bar_gap = sanitize(bar_gap).max(0.0);

        let pad_x = padding.min(width * 0.25);
        let pad_y = padding.min(height * 0.25);
        let plot_w = (width - pad_x * 2.0).max(0.0);
        let plot_h = (height - pad_y * 2.0).max(0.0);

        if metrics.is_empty() {
            return SparklineGeometry {
                domain: (0.0, 1.0),
                points: Vec::new(),
                bars: Vec::new(),
                baseline_y: None,
                zero_y: pad_y + plot_h * 0.5,
                min_point: None,
                max_point: None,
                last_point: None,
            };
        }

        let baseline_value = baseline.and_then(|kind| metrics.resolve_baseline(kind));
        let domain = resolve_domain(metrics, style, baseline_value, domain_override);
        let span = domain.1 - domain.0;
        let flat_domain = !span.is_finite() || span <= 0.0;

        let map_y_unit = |value: f64| -> f32 {
            if flat_domain {
                if style == SparklineStyle::Bar {
                    0.0
                } else {
                    0.5
                }
            } else {
                ((value - domain.0) / span).clamp(0.0, 1.0) as f32
            }
        };
        let y_of = |value: f64| -> f32 { pad_y + plot_h * (1.0 - map_y_unit(value)) };

        let zero_y = if flat_domain && style == SparklineStyle::Bar {
            pad_y + plot_h
        } else {
            y_of(0.0)
        };
        let baseline_y = baseline_value.map(y_of);

        let (points, bars) = if style == SparklineStyle::Bar {
            build_bar_geometry(
                &metrics.values,
                pad_x,
                pad_y,
                plot_w,
                plot_h,
                bar_gap,
                zero_y,
                &map_y_unit,
            )
        } else {
            (
                build_line_geometry(&metrics.values, pad_x, pad_y, plot_w, plot_h, &map_y_unit),
                Vec::new(),
            )
        };

        let min_point = metrics.min_index.and_then(|ix| points.get(ix).copied());
        let max_point = metrics.max_index.and_then(|ix| points.get(ix).copied());
        let last_point = metrics.last_index().and_then(|ix| points.get(ix).copied());

        SparklineGeometry {
            domain,
            points,
            bars,
            baseline_y,
            zero_y,
            min_point,
            max_point,
            last_point,
        }
    }
}

#[allow(clippy::too_many_arguments)] // pure bar projection helper
fn build_bar_geometry(
    values: &[f64],
    pad_x: f32,
    pad_y: f32,
    plot_w: f32,
    plot_h: f32,
    bar_gap: f32,
    zero_y: f32,
    map_y_unit: &impl Fn(f64) -> f32,
) -> (Vec<SparklinePoint>, Vec<SparklineBar>) {
    let count = values.len();
    let mut points = Vec::with_capacity(count);
    let mut bars = Vec::with_capacity(count);
    let (bar_w, stride, start_x) = bar_horizontal_layout(count, plot_w, pad_x, bar_gap);
    for (index, &value) in values.iter().enumerate() {
        let x = start_x + stride * index as f32;
        let normalized_y = map_y_unit(value);
        let val_y = pad_y + plot_h * (1.0 - normalized_y);
        let (top, bar_h) = if val_y <= zero_y {
            (val_y, (zero_y - val_y).max(0.0))
        } else {
            (zero_y, (val_y - zero_y).max(0.0))
        };
        bars.push(SparklineBar {
            index,
            value,
            x,
            y: top,
            width: bar_w,
            height: bar_h,
        });
        let center_x = x + bar_w * 0.5;
        let normalized_x = if plot_w > 0.0 {
            ((center_x - pad_x) / plot_w).clamp(0.0, 1.0)
        } else {
            0.5
        };
        points.push(SparklinePoint {
            index,
            value,
            normalized_x,
            normalized_y,
            x: center_x,
            y: val_y,
        });
    }
    (points, bars)
}

fn build_line_geometry(
    values: &[f64],
    pad_x: f32,
    pad_y: f32,
    plot_w: f32,
    plot_h: f32,
    map_y_unit: &impl Fn(f64) -> f32,
) -> Vec<SparklinePoint> {
    let count = values.len();
    let mut points = Vec::with_capacity(count);
    for (index, &value) in values.iter().enumerate() {
        let normalized_x = if count == 1 {
            0.5
        } else {
            index as f32 / (count - 1) as f32
        };
        let normalized_y = map_y_unit(value);
        points.push(SparklinePoint {
            index,
            value,
            normalized_x,
            normalized_y,
            x: pad_x + plot_w * normalized_x,
            y: pad_y + plot_h * (1.0 - normalized_y),
        });
    }
    points
}

fn resolve_domain(
    metrics: &SparklineMetrics,
    style: SparklineStyle,
    baseline_value: Option<f64>,
    domain_override: Option<(f64, f64)>,
) -> (f64, f64) {
    if let Some((a, b)) = domain_override
        && a.is_finite()
        && b.is_finite()
    {
        return if a <= b { (a, b) } else { (b, a) };
    }
    let Some(mut lo) = metrics.min else {
        return (0.0, 1.0);
    };
    let Some(mut hi) = metrics.max else {
        return (0.0, 1.0);
    };
    if style == SparklineStyle::Bar {
        lo = lo.min(0.0);
        hi = hi.max(0.0);
    }
    if let Some(bv) = baseline_value {
        lo = lo.min(bv);
        hi = hi.max(bv);
    }
    (lo, hi)
}

fn bar_horizontal_layout(count: usize, plot_w: f32, pad_x: f32, bar_gap: f32) -> (f32, f32, f32) {
    if count == 0 || plot_w <= 0.0 {
        return (0.0, 0.0, pad_x);
    }
    if count == 1 {
        let max_w = plot_w.min(24.0);
        let min_w = plot_w.min(4.0);
        let bar_w = (plot_w * 0.35).clamp(min_w, max_w);
        let start_x = pad_x + (plot_w - bar_w) * 0.5;
        return (bar_w, 0.0, start_x);
    }
    let count_f = count as f32;
    let slot_w = plot_w / count_f;
    let effective_gap = bar_gap.min(slot_w * 0.45);
    let total_gap = effective_gap * (count - 1) as f32;
    let bar_w = ((plot_w - total_gap) / count_f).max(slot_w.min(1.0));
    let stride = (plot_w - bar_w) / (count - 1) as f32;
    (bar_w, stride, pad_x)
}

/// Standalone mini trend visualization without axes or legend chrome.
///
/// Designed for inline use inside metric tiles, status bars, table
/// cells, and compact panels. Pure canvas paint with zero idle frames
/// or background listeners.
///
/// ```rust
/// use plainui::prelude::*;
///
/// let trend = Sparkline::new([12.0, 18.0, 15.0, 24.0, 29.0])
///     .area()
///     .trend_colored(true)
///     .show_last_marker(true)
///     .baseline(SparklineBaseline::Mean)
///     .accessible_label("Requests per second");
/// ```
#[derive(Clone, Debug)]
pub struct Sparkline {
    id: Option<ElementId>,
    values: Vec<f64>,
    variant: SparklineStyle,
    color_mode: SparklineColor,
    fill_opacity: f32,
    width: Option<f32>,
    height: Option<f32>,
    stroke_width: Option<f32>,
    bar_gap: Option<f32>,
    markers: SparklineMarkers,
    baseline: Option<SparklineBaseline>,
    baseline_color: Option<StyleColor>,
    domain_override: Option<(f64, f64)>,
    theme: Option<Theme>,
    density: Option<Density>,
    styles: StyleProps,
    motion: Option<(AnimationConfig, AnimationTrigger)>,
    motion_preference: Option<MotionPreference>,
    accessibility: AccessibilityInfo,
}

impl Sparkline {
    /// Create a sparkline from any value collection convertible into
    /// `Vec<f64>` (including `Vec<f64>`, `&[f64]`, `[f64; N]`, and
    /// `&[f64; N]`).
    #[must_use]
    pub fn new(values: impl Into<Vec<f64>>) -> Sparkline {
        Sparkline {
            id: None,
            values: values.into(),
            variant: SparklineStyle::Line,
            color_mode: SparklineColor::ThemePrimary,
            fill_opacity: DEFAULT_FILL_OPACITY,
            width: None,
            height: None,
            stroke_width: None,
            bar_gap: None,
            markers: SparklineMarkers::new(),
            baseline: None,
            baseline_color: None,
            domain_override: None,
            theme: None,
            density: None,
            styles: StyleProps::default(),
            motion: None,
            motion_preference: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Image),
        }
    }

    /// Create a sparkline from a borrowed slice of samples.
    #[must_use]
    pub fn from_slice(values: &[f64]) -> Sparkline {
        Sparkline::new(values.to_vec())
    }

    /// Attach an explicit GPUI element id (optional; useful when
    /// combining with enter motion or styling hooks).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Sparkline {
        self.id = Some(id.into());
        self
    }

    /// Set the visual style ([`SparklineStyle::Line`],
    /// [`SparklineStyle::Area`], or [`SparklineStyle::Bar`]).
    #[must_use]
    pub fn variant(mut self, style: SparklineStyle) -> Sparkline {
        self.variant = style;
        self
    }

    /// Shorthand for [`SparklineStyle::Line`].
    #[must_use]
    pub fn line(self) -> Sparkline {
        self.variant(SparklineStyle::Line)
    }

    /// Shorthand for [`SparklineStyle::Area`].
    #[must_use]
    pub fn area(self) -> Sparkline {
        self.variant(SparklineStyle::Area)
    }

    /// Shorthand for [`SparklineStyle::Bar`].
    #[must_use]
    pub fn bar(self) -> Sparkline {
        self.variant(SparklineStyle::Bar)
    }

    /// Fill the area under the line (switches between
    /// [`SparklineStyle::Area`] and [`SparklineStyle::Line`]).
    #[must_use]
    pub fn filled(mut self, filled: bool) -> Sparkline {
        self.variant = if filled {
            SparklineStyle::Area
        } else {
            SparklineStyle::Line
        };
        self
    }

    /// Explicit colour (overrides theme/trend colour mode).
    #[must_use]
    pub fn color(mut self, color: StyleColor) -> Sparkline {
        self.color_mode = SparklineColor::Custom(color);
        self
    }

    /// Resolve the series colour from a specific theme [`SemanticColor`].
    #[must_use]
    pub fn semantic_color(mut self, role: SemanticColor) -> Sparkline {
        self.color_mode = SparklineColor::Semantic(role);
        self
    }

    /// Colour the sparkline semantically by trend direction
    /// (`Success` when rising, `Destructive` when falling,
    /// `MutedForeground` when flat).
    #[must_use]
    pub fn trend_colored(mut self, enabled: bool) -> Sparkline {
        self.color_mode = if enabled {
            SparklineColor::SemanticTrend
        } else {
            SparklineColor::ThemePrimary
        };
        self
    }

    /// Set the full [`SparklineColor`] resolution mode.
    #[must_use]
    pub fn color_mode(mut self, mode: SparklineColor) -> Sparkline {
        self.color_mode = mode;
        self
    }

    /// Opacity multiplier for [`SparklineStyle::Area`] fill
    /// (`0.0..=1.0`, default `0.22`; non-finite resets to default).
    #[must_use]
    pub fn fill_opacity(mut self, opacity: f32) -> Sparkline {
        self.fill_opacity = if opacity.is_finite() {
            opacity.clamp(0.0, 1.0)
        } else {
            DEFAULT_FILL_OPACITY
        };
        self
    }

    /// Fixed width in logical px (defaults to `24` spacing steps scaled
    /// by theme density — `96px` at [`Density::Comfortable`]).
    #[must_use]
    pub fn width(mut self, width: f32) -> Sparkline {
        self.width = Some(sanitize(width).max(MIN_DIMENSION_PX));
        self
    }

    /// Fixed height in logical px (defaults to `7` spacing steps scaled
    /// by theme density — `28px` at [`Density::Comfortable`]).
    #[must_use]
    pub fn height(mut self, height: f32) -> Sparkline {
        self.height = Some(sanitize(height).max(MIN_DIMENSION_PX));
        self
    }

    /// Fixed size in logical px (clamped to at least `8×8`).
    #[must_use]
    pub fn size(mut self, width: f32, height: f32) -> Sparkline {
        self.width = Some(sanitize(width).max(MIN_DIMENSION_PX));
        self.height = Some(sanitize(height).max(MIN_DIMENSION_PX));
        self
    }

    /// Stroke width in logical px for line/area variants (default `1.5`
    /// scaled lightly by density when unset).
    #[must_use]
    pub fn stroke_width(mut self, width: f32) -> Sparkline {
        self.stroke_width = Some(sanitize(width).max(0.5));
        self
    }

    /// Horizontal gap between adjacent bars in [`SparklineStyle::Bar`]
    /// mode (defaults to `2.0px` scaled by density).
    #[must_use]
    pub fn bar_gap(mut self, gap: f32) -> Sparkline {
        self.bar_gap = Some(sanitize(gap).max(0.0));
        self
    }

    /// Configure min/max/last-point highlight markers.
    #[must_use]
    pub fn markers(mut self, markers: SparklineMarkers) -> Sparkline {
        self.markers = markers;
        self
    }

    /// Highlight the minimum finite sample.
    #[must_use]
    pub fn show_min_marker(mut self, show: bool) -> Sparkline {
        self.markers.min = show;
        self
    }

    /// Highlight the maximum finite sample.
    #[must_use]
    pub fn show_max_marker(mut self, show: bool) -> Sparkline {
        self.markers.max = show;
        self
    }

    /// Highlight the final finite sample.
    #[must_use]
    pub fn show_last_marker(mut self, show: bool) -> Sparkline {
        self.markers.last = show;
        self
    }

    /// Draw a horizontal reference baseline behind the sparkline.
    #[must_use]
    pub fn baseline(mut self, baseline: SparklineBaseline) -> Sparkline {
        self.baseline = Some(baseline);
        self
    }

    /// Shorthand for `baseline(SparklineBaseline::Value(value))`.
    #[must_use]
    pub fn baseline_value(self, value: f64) -> Sparkline {
        self.baseline(SparklineBaseline::Value(value))
    }

    /// Override the reference baseline colour (defaults to a subtle
    /// [`SemanticColor::MutedForeground`] dash).
    #[must_use]
    pub fn baseline_color(mut self, color: StyleColor) -> Sparkline {
        self.baseline_color = Some(color);
        self
    }

    /// Override the vertical value domain `(min, max)` so multiple
    /// sparklines share a common vertical scale. Non-finite bounds are
    /// ignored safely.
    #[must_use]
    pub fn value_domain(mut self, min: f64, max: f64) -> Sparkline {
        if min.is_finite() && max.is_finite() {
            self.domain_override = Some((min, max));
        }
        self
    }

    /// Explicit theme override (otherwise resolves scoped > global >
    /// light theme).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Sparkline {
        self.theme = Some(theme);
        self
    }

    /// Explicit [`Density`] override applied to default dimensions,
    /// stroke width, marker radius, and bar spacing.
    #[must_use]
    pub fn density(mut self, density: Density) -> Sparkline {
        self.density = Some(density);
        self
    }

    /// Reusable style overrides for the outer sparkline container.
    #[must_use]
    pub fn style(mut self, style: Style) -> Sparkline {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name for assistive technology (also prefixes the
    /// generated accessible summary sentence).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Sparkline {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Explicit accessible description override (defaults to the
    /// single-sentence [`Self::accessible_summary`]).
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<SharedString>) -> Sparkline {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Attach optional motion with an explicit trigger. Automatically
    /// suppressed when reduced motion is active.
    #[must_use]
    pub fn motion(mut self, config: AnimationConfig, trigger: AnimationTrigger) -> Sparkline {
        self.motion = Some((config, trigger));
        self
    }

    /// Attach optional mount/enter animation. Automatically suppressed
    /// when reduced motion is active.
    #[must_use]
    pub fn enter_animation(self, config: AnimationConfig) -> Sparkline {
        self.motion(config, AnimationTrigger::Mount)
    }

    /// Override the motion preference policy for this sparkline
    /// (defaults to the global PlainUI motion configuration / system
    /// preference).
    #[must_use]
    pub fn motion_preference(mut self, preference: MotionPreference) -> Sparkline {
        self.motion_preference = Some(preference);
        self
    }

    /// Convenience toggle for reduced motion (`true` forces
    /// [`MotionPreference::Reduced`], `false` uses
    /// [`MotionPreference::System`]).
    #[must_use]
    pub fn reduced_motion(mut self, reduced: bool) -> Sparkline {
        self.motion_preference = Some(if reduced {
            MotionPreference::Reduced
        } else {
            MotionPreference::System
        });
        self
    }

    /// Sanitized series statistics for this sparkline.
    #[must_use]
    pub fn metrics(&self) -> SparklineMetrics {
        SparklineMetrics::from_values(&self.values)
    }

    /// Resolve effective `(width, height)` in logical px using explicit
    /// overrides or `theme` + [`Density`] tokens.
    #[must_use]
    pub fn resolved_dimensions(&self, theme: &Theme) -> (f32, f32) {
        let mut tokens = theme.tokens.clone();
        if let Some(density) = self.density {
            tokens.density = density;
        }
        let width = self
            .width
            .unwrap_or_else(|| f32::from(tokens.spacing(DEFAULT_WIDTH_STEPS)))
            .max(MIN_DIMENSION_PX);
        let height = self
            .height
            .unwrap_or_else(|| f32::from(tokens.spacing(DEFAULT_HEIGHT_STEPS)))
            .max(MIN_DIMENSION_PX);
        (width, height)
    }

    /// Resolve the primary series colour against `theme` and `metrics`.
    #[must_use]
    pub fn resolved_color(&self, theme: &Theme, metrics: &SparklineMetrics) -> Hsla {
        self.color_mode.resolve(theme, metrics.trend)
    }

    /// Compute the local geometry of this sparkline for `width × height`
    /// logical px under `theme`.
    #[must_use]
    pub fn geometry(&self, width: f32, height: f32, theme: &Theme) -> SparklineGeometry {
        let metrics = self.metrics();
        let factor = self.effective_density(theme).factor();
        let stroke = self.resolved_stroke_width(factor);
        let marker_radius = resolved_marker_radius(stroke, factor);
        let padding = self.resolved_padding(stroke, marker_radius);
        let bar_gap = self.resolved_bar_gap(factor);
        SparklineGeometry::compute(
            &metrics,
            self.variant,
            self.baseline,
            self.domain_override,
            width,
            height,
            padding,
            bar_gap,
        )
    }

    /// Single-sentence accessible summary matching `Chart`'s concise
    /// phrasing (safe for empty, single-point, constant, and non-finite
    /// series).
    #[must_use]
    pub fn accessible_summary(&self) -> String {
        let metrics = self.metrics();
        let prefix = self
            .accessibility
            .name
            .as_ref()
            .filter(|name| !name.trim().is_empty())
            .map_or("Sparkline", SharedString::as_ref);
        summarize_metrics(prefix, &metrics)
    }

    /// Whether configured motion is allowed to run under the active
    /// reduced-motion policy.
    #[must_use]
    pub fn allows_motion(&self) -> bool {
        if let Some(preference) = self.motion_preference {
            return preference.effective() == MotionPreference::Full;
        }
        let motion_cfg = crate::config::current().motion;
        motion_cfg.enabled && motion_cfg.preference.effective() == MotionPreference::Full
    }

    fn effective_density(&self, theme: &Theme) -> Density {
        self.density.unwrap_or(theme.tokens.density)
    }

    fn resolved_stroke_width(&self, density_factor: f32) -> f32 {
        self.stroke_width
            .unwrap_or_else(|| (DEFAULT_STROKE_WIDTH * density_factor).clamp(1.0, 2.5))
    }

    fn resolved_bar_gap(&self, density_factor: f32) -> f32 {
        self.bar_gap
            .unwrap_or_else(|| (DEFAULT_BAR_GAP * density_factor).clamp(1.0, 4.0))
    }

    fn resolved_padding(&self, stroke_width: f32, marker_radius: f32) -> f32 {
        match self.variant {
            SparklineStyle::Bar => {
                if self.markers.any() {
                    marker_radius + 1.5
                } else {
                    1.0
                }
            }
            SparklineStyle::Line | SparklineStyle::Area => {
                let needed = if self.markers.any() {
                    marker_radius + 1.5
                } else {
                    (stroke_width * 0.5).max(1.5)
                };
                needed + 0.5
            }
        }
    }
}

impl Default for Sparkline {
    fn default() -> Sparkline {
        Sparkline::new(Vec::new())
    }
}

impl FromIterator<f64> for Sparkline {
    fn from_iter<T: IntoIterator<Item = f64>>(iter: T) -> Sparkline {
        Sparkline::new(iter.into_iter().collect::<Vec<f64>>())
    }
}

fn resolved_marker_radius(stroke_width: f32, density_factor: f32) -> f32 {
    ((stroke_width * 1.35).max(2.5) * density_factor.sqrt()).clamp(2.25, 4.5)
}

#[allow(clippy::float_cmp, clippy::cast_possible_truncation)] // exact-integer test; |value| < 1e15 fits i64
fn format_value(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_string();
    }
    let normalized = if value == 0.0 { 0.0 } else { value };
    if normalized == normalized.trunc() && normalized.abs() < 1e15 {
        format!("{}", normalized as i64)
    } else {
        let text = format!("{normalized:.4}");
        text.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

fn summarize_metrics(prefix: &str, metrics: &SparklineMetrics) -> String {
    match metrics.len() {
        0 => format!("{prefix}: no data."),
        1 => {
            let value = metrics.first.unwrap_or(0.0);
            format!("{prefix}: 1 point, value {}.", format_value(value))
        }
        count => {
            let first = metrics.first.unwrap_or(0.0);
            let last = metrics.last.unwrap_or(0.0);
            let min = metrics.min.unwrap_or(0.0);
            let max = metrics.max.unwrap_or(0.0);
            format!(
                "{prefix}: {count} points, trend {}, start {}, end {}, min {}, max {}.",
                metrics.trend.label(),
                format_value(first),
                format_value(last),
                format_value(min),
                format_value(max),
            )
        }
    }
}

struct SparklinePaintData {
    metrics: Rc<SparklineMetrics>,
    variant: SparklineStyle,
    color: Hsla,
    fill_opacity: f32,
    stroke_width: f32,
    bar_gap: f32,
    padding: f32,
    marker_radius: f32,
    markers: SparklineMarkers,
    baseline: Option<SparklineBaseline>,
    baseline_color: Hsla,
    empty_line_color: Hsla,
    min_marker_color: Hsla,
    max_marker_color: Hsla,
    halo_color: Hsla,
    domain_override: Option<(f64, f64)>,
}

impl IntoElement for Sparkline {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let explicit_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let metrics = self.metrics();
        let (width, height) = self.resolved_dimensions(&theme);
        let factor = self.effective_density(&theme).factor();
        let stroke_width = self.resolved_stroke_width(factor);
        let marker_radius = resolved_marker_radius(stroke_width, factor);
        let padding = self.resolved_padding(stroke_width, marker_radius);
        let bar_gap = self.resolved_bar_gap(factor);
        let color = self.resolved_color(&theme, &metrics);

        let baseline_color = self.baseline_color.map_or_else(
            || {
                let mut c = theme.colors.get(SemanticColor::MutedForeground);
                c.a *= 0.45;
                c
            },
            |c| c.resolve(&theme),
        );
        let mut empty_line_color = theme.colors.get(SemanticColor::Border);
        empty_line_color.a *= 0.65;

        let mut a11y_info = self.accessibility.clone();
        let prefix = a11y_info
            .name
            .as_ref()
            .filter(|name| !name.trim().is_empty())
            .map_or("Sparkline", SharedString::as_ref)
            .to_string();
        if a11y_info.name.is_none() {
            a11y_info.name = Some("Sparkline".into());
        }
        if a11y_info.description.is_none() {
            a11y_info.description = Some(summarize_metrics(&prefix, &metrics).into());
        }

        let allows_motion = self.allows_motion();
        let motion_cfg = if allows_motion { self.motion } else { None };
        let comp_id = self.id.clone();

        let paint_data = SparklinePaintData {
            metrics: Rc::new(metrics),
            variant: self.variant,
            color,
            fill_opacity: self.fill_opacity,
            stroke_width,
            bar_gap,
            padding,
            marker_radius,
            markers: self.markers,
            baseline: self.baseline,
            baseline_color,
            empty_line_color,
            min_marker_color: theme.colors.get(SemanticColor::Destructive),
            max_marker_color: theme.colors.get(SemanticColor::Success),
            halo_color: theme.colors.get(SemanticColor::Surface),
            domain_override: self.domain_override,
        };

        let plot_canvas = canvas(
            |_bounds, _window, _cx| (),
            move |bounds: Bounds<Pixels>, _state, window: &mut Window, cx: &mut App| {
                // Keep the cached reduced-motion flag synchronized with GPUI's live App setting.
                let _ = crate::motion::sync_app_reduce_motion(cx);
                paint_sparkline(&paint_data, bounds, window);
            },
        )
        .size_full();

        let container = div().w(px(width)).h(px(height)).child(plot_canvas);
        let styled = self
            .styles
            .apply_all(container, &theme, false)
            .into_any_element();
        let wrapped =
            wrap_config_motion_effect(styled, comp_id.as_ref(), motion_cfg, None, explicit_theme);
        wrap_accessible(wrapped, a11y_info, None)
    }
}

fn paint_sparkline(data: &SparklinePaintData, bounds: Bounds<Pixels>, window: &mut Window) {
    let width = f32::from(bounds.size.width);
    let height = f32::from(bounds.size.height);
    if !width.is_finite() || !height.is_finite() || width <= 0.0 || height <= 0.0 {
        return;
    }

    if data.metrics.is_empty() {
        let mid_y = bounds.origin.y + px(height * 0.5);
        paint_dashed_hline(
            bounds.origin.x + px(data.padding.min(width * 0.25)),
            bounds.origin.x + px(width - data.padding.min(width * 0.25)),
            mid_y,
            data.empty_line_color,
            window,
        );
        return;
    }

    let geom = SparklineGeometry::compute(
        &data.metrics,
        data.variant,
        data.baseline,
        data.domain_override,
        width,
        height,
        data.padding,
        data.bar_gap,
    );

    if let Some(by) = geom.baseline_y {
        let pad_x = data.padding.min(width * 0.25);
        paint_dashed_hline(
            bounds.origin.x + px(pad_x),
            bounds.origin.x + px(width - pad_x),
            bounds.origin.y + px(by),
            data.baseline_color,
            window,
        );
    }

    match data.variant {
        SparklineStyle::Bar => paint_bars(data, &geom, bounds, window),
        SparklineStyle::Line => paint_line_or_area(data, &geom, bounds, window, false),
        SparklineStyle::Area => paint_line_or_area(data, &geom, bounds, window, true),
    }

    if data.markers.any() {
        paint_markers(data, &geom, bounds, window);
    }
}

fn paint_dashed_hline(left: Pixels, right: Pixels, y: Pixels, color: Hsla, window: &mut Window) {
    let total = f32::from(right - left);
    if !total.is_finite() || total <= 0.0 {
        return;
    }
    let dash = 3.0_f32;
    let step = 6.0_f32;
    let mut offset = 0.0_f32;
    while offset < total {
        let seg_w = dash.min(total - offset);
        window.paint_quad(fill(
            Bounds::new(point(left + px(offset), y), gpui::size(px(seg_w), px(1.0))),
            color,
        ));
        offset += step;
    }
}

fn paint_bars(
    data: &SparklinePaintData,
    geom: &SparklineGeometry,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let has_negative = data.metrics.min.is_some_and(|v| v < 0.0);
    if has_negative {
        let pad_x = data.padding.min(f32::from(bounds.size.width) * 0.25);
        let mut zero_color = data.baseline_color;
        zero_color.a = zero_color.a.max(0.35);
        window.paint_quad(fill(
            Bounds::new(
                point(
                    bounds.origin.x + px(pad_x),
                    bounds.origin.y + px(geom.zero_y),
                ),
                gpui::size(bounds.size.width - px(pad_x * 2.0), px(1.0)),
            ),
            zero_color,
        ));
    }

    for bar in &geom.bars {
        if bar.width <= 0.0 {
            continue;
        }
        // Keep zero-value bars subtly legible as a 1.5px sliver on the zero line.
        let (top, height) = if bar.height < 1.5 {
            (
                (geom.zero_y - 1.5).max(0.0),
                1.5_f32.min(f32::from(bounds.size.height)),
            )
        } else {
            (bar.y, bar.height)
        };
        let radius = (bar.width * 0.25).min(2.0);
        window.paint_quad(
            fill(
                Bounds::new(
                    point(bounds.origin.x + px(bar.x), bounds.origin.y + px(top)),
                    gpui::size(px(bar.width), px(height)),
                ),
                data.color,
            )
            .corner_radii(px(radius)),
        );
    }
}

fn paint_line_or_area(
    data: &SparklinePaintData,
    geom: &SparklineGeometry,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    filled: bool,
) {
    if geom.points.is_empty() {
        return;
    }
    if geom.points.len() == 1 {
        let p = geom.points[0];
        let center = point(bounds.origin.x + px(p.x), bounds.origin.y + px(p.y));
        if filled {
            let halo_r = (data.marker_radius * 1.9).max(5.0);
            let mut halo_color = data.color;
            halo_color.a *= data.fill_opacity;
            paint_dot(center, halo_r, halo_color, window);
        }
        let dot_r = (data.stroke_width * 1.6).max(3.0);
        paint_dot(center, dot_r, data.color, window);
        return;
    }

    let to_canvas = |p: SparklinePoint| point(bounds.origin.x + px(p.x), bounds.origin.y + px(p.y));

    if filled && data.fill_opacity > 0.0 {
        let mut fill_builder = PathBuilder::fill();
        let first = to_canvas(geom.points[0]);
        fill_builder.move_to(first);
        for &p in &geom.points[1..] {
            fill_builder.line_to(to_canvas(p));
        }
        let Some(&last_pt) = geom.points.last() else {
            return;
        };
        let last = to_canvas(last_pt);
        let floor_y = bounds.bottom() - px(data.padding.min(f32::from(bounds.size.height) * 0.25));
        fill_builder.line_to(point(last.x, floor_y));
        fill_builder.line_to(point(first.x, floor_y));
        fill_builder.close();
        if let Ok(path) = fill_builder.build() {
            let mut area_color = data.color;
            area_color.a *= data.fill_opacity;
            window.paint_path(path, area_color);
        }
    }

    let mut stroke_builder = PathBuilder::stroke(px(data.stroke_width));
    stroke_builder.move_to(to_canvas(geom.points[0]));
    for &p in &geom.points[1..] {
        stroke_builder.line_to(to_canvas(p));
    }
    if let Ok(path) = stroke_builder.build() {
        window.paint_path(path, data.color);
    }
}

fn paint_markers(
    data: &SparklinePaintData,
    geom: &SparklineGeometry,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) {
    let draw = |pt: SparklinePoint, color: Hsla, window: &mut Window| {
        let center = point(bounds.origin.x + px(pt.x), bounds.origin.y + px(pt.y));
        paint_dot(center, data.marker_radius + 1.0, data.halo_color, window);
        paint_dot(center, data.marker_radius, color, window);
    };

    let constant = data.metrics.is_constant();
    if data.markers.min
        && !constant
        && let Some(pt) = geom.min_point
    {
        draw(pt, data.min_marker_color, window);
    }
    if data.markers.max
        && !constant
        && let Some(pt) = geom.max_point
    {
        draw(pt, data.max_marker_color, window);
    }
    if data.markers.last
        && let Some(pt) = geom.last_point
    {
        draw(pt, data.color, window);
    }
}

fn paint_dot(center: Point<Pixels>, radius: f32, color: Hsla, window: &mut Window) {
    let r = px(radius.max(0.5));
    let diameter = r * 2.0;
    window.paint_quad(
        fill(
            Bounds::new(
                point(center.x - r, center.y - r),
                gpui::size(diameter, diameter),
            ),
            color,
        )
        .corner_radii(r),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approx_eq(a: f32, b: f32) -> bool {
        (a - b).abs() <= 1e-3
    }

    #[test]
    fn empty_series_is_panic_free_and_summarized() {
        let spark = Sparkline::from_slice(&[]);
        let theme = Theme::dark();
        let metrics = spark.metrics();
        assert!(metrics.is_empty());
        assert_eq!(metrics.len(), 0);
        assert_eq!(metrics.min, None);
        assert_eq!(metrics.max, None);
        assert_eq!(metrics.mean, None);
        assert_eq!(metrics.median, None);
        assert_eq!(metrics.trend, SparklineTrend::Flat);
        assert!(metrics.is_constant());
        assert_eq!(spark.accessible_summary(), "Sparkline: no data.");

        for variant in [
            SparklineStyle::Line,
            SparklineStyle::Area,
            SparklineStyle::Bar,
        ] {
            let geom = spark
                .clone()
                .variant(variant)
                .baseline(SparklineBaseline::Mean)
                .geometry(100.0, 32.0, &theme);
            assert_eq!(geom.points.len(), 0);
            assert_eq!(geom.bars.len(), 0);
            assert_eq!(geom.baseline_y, None);
            assert_eq!(geom.min_point, None);
            assert_eq!(geom.max_point, None);
            assert_eq!(geom.last_point, None);
        }
    }

    #[test]
    fn single_point_series_centers_safely() {
        let spark = Sparkline::from_slice(&[42.0]).accessible_label("CPU");
        let theme = Theme::light();
        let metrics = spark.metrics();
        assert_eq!(metrics.len(), 1);
        assert_eq!(metrics.min, Some(42.0));
        assert_eq!(metrics.max, Some(42.0));
        assert_eq!(metrics.first, Some(42.0));
        assert_eq!(metrics.last, Some(42.0));
        assert_eq!(metrics.mean, Some(42.0));
        assert_eq!(metrics.median, Some(42.0));
        assert_eq!(metrics.trend, SparklineTrend::Flat);
        assert_eq!(spark.accessible_summary(), "CPU: 1 point, value 42.");

        let line_geom = spark.geometry(100.0, 40.0, &theme);
        assert_eq!(line_geom.points.len(), 1);
        assert!(approx_eq(line_geom.points[0].normalized_x, 0.5));
        assert!(approx_eq(line_geom.points[0].normalized_y, 0.5));
        assert!(approx_eq(line_geom.points[0].x, 50.0));
        assert!(approx_eq(line_geom.points[0].y, 20.0));

        let bar_geom = spark.clone().bar().geometry(100.0, 40.0, &theme);
        assert_eq!(bar_geom.bars.len(), 1);
        assert!(bar_geom.bars[0].width > 0.0);
        assert!(bar_geom.bars[0].height > 0.0);
    }

    #[test]
    fn constant_series_centers_vertically_without_nan() {
        let spark = Sparkline::from_slice(&[25.0, 25.0, 25.0, 25.0]);
        let theme = Theme::dark();
        let metrics = spark.metrics();
        assert!(metrics.is_constant());
        assert_eq!(metrics.trend, SparklineTrend::Flat);
        assert_eq!(metrics.mean, Some(25.0));
        assert_eq!(metrics.median, Some(25.0));

        let geom = spark.geometry(120.0, 40.0, &theme);
        assert_eq!(geom.points.len(), 4);
        for pt in &geom.points {
            assert!(pt.x.is_finite());
            assert!(pt.y.is_finite());
            assert!(approx_eq(pt.normalized_y, 0.5));
            assert!(approx_eq(pt.y, 20.0));
        }
        assert!(approx_eq(geom.points[0].normalized_x, 0.0));
        assert!(approx_eq(geom.points[3].normalized_x, 1.0));

        let bar_geom = spark.clone().bar().geometry(120.0, 40.0, &theme);
        assert_eq!(bar_geom.bars.len(), 4);
        let first_h = bar_geom.bars[0].height;
        assert!(first_h > 0.0);
        for bar in &bar_geom.bars {
            assert!(approx_eq(bar.height, first_h));
        }

        // All-zero constant bar series stays finite and non-panicking.
        let zero_bars = Sparkline::from_slice(&[0.0, 0.0, 0.0])
            .bar()
            .geometry(80.0, 24.0, &theme);
        assert_eq!(zero_bars.bars.len(), 3);
        for bar in &zero_bars.bars {
            assert!(bar.x.is_finite() && bar.y.is_finite() && bar.width > 0.0);
        }
    }

    #[test]
    fn non_finite_values_are_sanitized_cleanly() {
        let raw = [f64::NAN, 10.0, f64::INFINITY, 20.0, f64::NEG_INFINITY, 30.0];
        let spark = Sparkline::from_slice(&raw);
        let metrics = spark.metrics();
        assert_eq!(metrics.values, vec![10.0, 20.0, 30.0]);
        assert_eq!(metrics.dropped_non_finite, 3);
        assert_eq!(metrics.min, Some(10.0));
        assert_eq!(metrics.max, Some(30.0));
        assert_eq!(metrics.mean, Some(20.0));
        assert_eq!(metrics.median, Some(20.0));
        assert_eq!(metrics.trend, SparklineTrend::Rising);

        // All-non-finite collapses safely to empty.
        let all_bad = Sparkline::from_slice(&[f64::NAN, f64::INFINITY, f64::NEG_INFINITY]);
        assert!(all_bad.metrics().is_empty());
        assert_eq!(all_bad.metrics().dropped_non_finite, 3);
        assert_eq!(all_bad.accessible_summary(), "Sparkline: no data.");

        // Non-finite builder inputs never poison dimensions or geometry.
        let theme = Theme::light();
        let weird = Sparkline::from_slice(&[1.0, 5.0, 3.0])
            .size(f32::NAN, f32::NEG_INFINITY)
            .stroke_width(f32::NAN)
            .fill_opacity(f32::INFINITY)
            .baseline_value(f64::NAN)
            .value_domain(f64::NAN, f64::INFINITY);
        let (w, h) = weird.resolved_dimensions(&theme);
        assert!(w >= MIN_DIMENSION_PX && h >= MIN_DIMENSION_PX);
        let geom = weird.geometry(w, h, &theme);
        assert_eq!(geom.baseline_y, None);
        assert_eq!(geom.points.len(), 3);
        for pt in &geom.points {
            assert!(pt.x.is_finite() && pt.y.is_finite());
        }
    }

    #[test]
    fn normalization_min_max_trend_and_baseline_geometry() {
        let spark = Sparkline::from_slice(&[10.0, 40.0, 20.0, 30.0])
            .baseline(SparklineBaseline::Mean)
            .markers(SparklineMarkers::all());
        let theme = Theme::dark();
        let metrics = spark.metrics();
        assert_eq!(metrics.min, Some(10.0));
        assert_eq!(metrics.max, Some(40.0));
        assert_eq!(metrics.min_index, Some(0));
        assert_eq!(metrics.max_index, Some(1));
        assert_eq!(metrics.last_index(), Some(3));
        assert_eq!(metrics.mean, Some(25.0));
        assert_eq!(metrics.median, Some(25.0));
        assert_eq!(metrics.trend, SparklineTrend::Rising);

        let geom = spark.geometry(100.0, 40.0, &theme);
        assert_eq!(geom.points.len(), 4);
        // Min is at normalized_y 0.0 (bottom), max is at 1.0 (top).
        assert!(geom.min_point.is_some());
        assert!(geom.max_point.is_some());
        assert!(geom.last_point.is_some());
        assert!(geom.baseline_y.is_some());
        if let (Some(min_pt), Some(max_pt), Some(last_pt), Some(baseline_y)) = (
            geom.min_point,
            geom.max_point,
            geom.last_point,
            geom.baseline_y,
        ) {
            assert_eq!(min_pt.index, 0);
            assert_eq!(max_pt.index, 1);
            assert_eq!(last_pt.index, 3);
            assert!(approx_eq(min_pt.normalized_y, 0.0));
            assert!(approx_eq(max_pt.normalized_y, 1.0));
            assert!(max_pt.y < min_pt.y);
            // Mean baseline (25.0) sits halfway between min (10.0) and max (40.0).
            assert!(approx_eq(baseline_y, f32::midpoint(min_pt.y, max_pt.y)));
        }

        // Falling series resolves semantic Destructive trend color.
        let falling = Sparkline::from_slice(&[50.0, 30.0, 10.0]).trend_colored(true);
        let falling_metrics = falling.metrics();
        assert_eq!(falling_metrics.trend, SparklineTrend::Falling);
        assert_eq!(
            falling.resolved_color(&theme, &falling_metrics),
            theme.colors.get(SemanticColor::Destructive)
        );

        // Rising series resolves semantic Success trend color.
        let rising = Sparkline::from_slice(&[10.0, 25.0, 40.0]).trend_colored(true);
        let rising_metrics = rising.metrics();
        assert_eq!(
            rising.resolved_color(&theme, &rising_metrics),
            theme.colors.get(SemanticColor::Success)
        );
    }

    #[test]
    fn negative_and_positive_bars_anchor_around_zero() {
        let theme = Theme::light();
        let spark = Sparkline::from_slice(&[-10.0, 0.0, 20.0]).bar();
        let geom = spark.geometry(90.0, 30.0, &theme);
        assert_eq!(geom.bars.len(), 3);
        // Negative bar extends downward from zero_y.
        assert!(geom.bars[0].y >= geom.zero_y - 1e-3);
        assert!(geom.bars[0].height > 0.0);
        // Zero bar has 0 height.
        assert!(approx_eq(geom.bars[1].height, 0.0));
        // Positive bar extends upward above zero_y.
        assert!(geom.bars[2].y < geom.zero_y);
        assert!(geom.bars[2].height > geom.bars[0].height);
    }

    #[test]
    fn accessible_summary_density_and_reduced_motion() {
        let spark = Sparkline::from_slice(&[12.5, 18.0, 14.0, 22.0]).accessible_label("Latency");
        assert_eq!(
            spark.accessible_summary(),
            "Latency: 4 points, trend rising, start 12.5, end 22, min 12.5, max 22."
        );

        let compact = Theme::dark().with_density(Density::Compact);
        let comfortable = Theme::dark().with_density(Density::Comfortable);
        let spacious = Theme::dark().with_density(Density::Spacious);
        let (cw, ch) = spark.resolved_dimensions(&compact);
        let (dw, dh) = spark.resolved_dimensions(&comfortable);
        let (sw, sh) = spark.resolved_dimensions(&spacious);
        assert!(cw < dw && dw < sw);
        assert!(ch < dh && dh < sh);

        assert!(!spark.clone().reduced_motion(true).allows_motion());
        assert!(
            !spark
                .clone()
                .motion_preference(MotionPreference::Disabled)
                .allows_motion()
        );
        assert!(
            spark
                .clone()
                .motion_preference(MotionPreference::Full)
                .allows_motion()
        );
    }
}
