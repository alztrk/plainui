//! CircularProgress: determinate ring with optional centre
//! label, or an indeterminate pulsing arc.
//!
//! Drawn on a `canvas` with polyline arc strokes (the same
//! approach as the charts/spinner painters). Indeterminate mode
//! pulses opacity through the shared animation engine — no idle
//! frames are scheduled when static/determinate.

use std::rc::Rc;

use gpui::{
    Animation, AnimationExt, AnyElement, Bounds, Hsla, IntoElement, ParentElement, PathBuilder,
    Pixels, Point, Styled, Window, canvas, div, point, px, relative,
};

use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};

/// Circular progress ring.
pub struct CircularProgress {
    id: gpui::ElementId,
    theme: Option<Theme>,
    value: f32,
    min: f32,
    max: f32,
    indeterminate: bool,
    animated: bool,
    size: Pixels,
    stroke_width: Pixels,
    track_color: Option<Hsla>,
    progress_color: Option<Hsla>,
    label: Option<String>,
    show_percent: bool,
    format: Option<Rc<dyn Fn(f32) -> String + 'static>>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for CircularProgress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CircularProgress")
            .field("value", &self.value)
            .field("indeterminate", &self.indeterminate)
            .finish_non_exhaustive()
    }
}

impl CircularProgress {
    /// New deterministic ring at `value` within `min..=max`
    /// (clamped when rendered).
    #[must_use]
    pub fn new(id: impl Into<gpui::ElementId>, min: f32, max: f32, value: f32) -> CircularProgress {
        CircularProgress {
            id: id.into(),
            theme: None,
            value,
            min,
            max,
            indeterminate: false,
            animated: true,
            size: px(40.0),
            stroke_width: px(4.0),
            track_color: None,
            progress_color: None,
            label: None,
            show_percent: false,
            format: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::ProgressBar,
            ),
        }
    }

    /// Indeterminate ring (pulsing arc, no value).
    #[must_use]
    pub fn indeterminate(id: impl Into<gpui::ElementId>) -> CircularProgress {
        let mut ring = CircularProgress::new(id, 0.0, 1.0, 0.0);
        ring.indeterminate = true;
        ring
    }

    /// Ring diameter in px (default 40).
    #[must_use]
    pub fn size(mut self, size: Pixels) -> CircularProgress {
        self.size = size.max(px(8.0));
        self
    }

    /// Stroke width in px (default 4).
    #[must_use]
    pub fn stroke_width(mut self, width: Pixels) -> CircularProgress {
        self.stroke_width = width.max(px(1.0));
        self
    }

    /// Track (background ring) colour.
    #[must_use]
    pub fn track_color(mut self, color: Hsla) -> CircularProgress {
        self.track_color = Some(color);
        self
    }

    /// Progress arc colour.
    #[must_use]
    pub fn progress_color(mut self, color: Hsla) -> CircularProgress {
        self.progress_color = Some(color);
        self
    }

    /// Centre label text (determinate only).
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> CircularProgress {
        self.label = Some(label.into());
        self
    }

    /// Show the percentage at the centre of the ring.
    #[must_use]
    pub fn show_percent(mut self, show: bool) -> CircularProgress {
        self.show_percent = show;
        self
    }

    /// Custom value formatter for the centre label (receives the
    /// fraction 0..=1).
    #[must_use]
    pub fn format_value(mut self, format: impl Fn(f32) -> String + 'static) -> CircularProgress {
        self.format = Some(Rc::new(format));
        self
    }

    /// Whether indeterminate mode pulses (default true).
    #[must_use]
    pub fn animated(mut self, animated: bool) -> CircularProgress {
        self.animated = animated;
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> CircularProgress {
        self.theme = Some(theme);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> CircularProgress {
        self.accessibility.name = Some(label.into());
        self
    }

    fn fraction(&self) -> f32 {
        if self.max <= self.min {
            return 0.0;
        }
        ((self.value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // steps clamped to 1..=144 immediately after the saturating cast
fn arc_path(
    bounds: Bounds<Pixels>,
    stroke: Pixels,
    start_fraction: f32,
    sweep_fraction: f32,
) -> Option<gpui::Path> {
    let centre = bounds.center();
    let radius = bounds.size.width.min(bounds.size.height) * 0.5 - stroke * 0.5;
    if radius <= px(0.0) || sweep_fraction <= 0.0 {
        return None;
    }
    let start = -std::f32::consts::FRAC_PI_2 + start_fraction * std::f32::consts::TAU;
    let sweep = sweep_fraction * std::f32::consts::TAU;
    let steps = ((sweep / (std::f32::consts::TAU / 72.0)).ceil() as usize).clamp(1, 144);
    let mut builder = PathBuilder::stroke(stroke);
    for index in 0..=steps {
        let angle = start + sweep * (index as f32 / steps as f32);
        let (sin, cos) = angle.sin_cos();
        let p: Point<Pixels> = point(centre.x + radius * cos, centre.y + radius * sin);
        if index == 0 {
            builder.move_to(p);
        } else {
            builder.line_to(p);
        }
    }
    builder.build().ok()
}

impl IntoElement for CircularProgress {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let track = self
            .track_color
            .unwrap_or_else(|| theme.colors.get(SemanticColor::Muted));
        let progress = self.progress_color.unwrap_or(theme.colors.primary);
        let fraction = self.fraction();
        let indeterminate = self.indeterminate;
        let size = self.size;
        let stroke = self.stroke_width;
        let sweep = if indeterminate { 0.75 } else { fraction };

        let ring = canvas(
            |_bounds, _window, _cx| (),
            move |bounds: Bounds<Pixels>, _state, window: &mut Window, _cx| {
                if let Some(path) = arc_path(bounds, stroke, 0.0, 1.0) {
                    window.paint_path(path, track);
                }
                if let Some(path) = arc_path(bounds, stroke, 0.0, sweep) {
                    window.paint_path(path, progress);
                }
            },
        )
        .w(size)
        .h(size);

        let mut stack = div()
            .relative()
            .w(size)
            .h(size)
            .flex()
            .items_center()
            .justify_center();
        if indeterminate && self.animated {
            stack = stack.child(div().w(size).h(size).child(ring).with_animation(
                (self.id.clone(), "pulse"),
                Animation::new(tokens.duration(crate::tokens::DurationToken::Slower)).repeat(),
                |element, delta| {
                    let wave = if delta < 0.5 {
                        delta * 2.0
                    } else {
                        2.0 - delta * 2.0
                    };
                    element.opacity(0.35 + 0.65 * wave)
                },
            ));
        } else {
            stack = stack.child(ring);
        }

        let centre_text = if indeterminate {
            None
        } else if let Some(label) = &self.label {
            Some(label.clone())
        } else if self.show_percent {
            Some(match &self.format {
                Some(format) => format(fraction),
                None => format!("{:.0}%", fraction * 100.0),
            })
        } else {
            None
        };
        if let Some(text) = centre_text {
            stack = stack.child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .typography_token(&tokens, TextSize::Sm, Weight::Medium, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::Foreground)
                    .child(text),
            );
        }

        let _ = relative(1.0);
        let mut info = self.accessibility.clone();
        if !indeterminate {
            info.value_min = Some(f64::from(self.min));
            info.value_max = Some(f64::from(self.max));
            info.value_now = Some(f64::from(self.value.clamp(self.min, self.max)));
            info.value_text = Some(match &self.format {
                Some(format) => format(fraction).into(),
                None => format!("{:.0}%", fraction * 100.0).into(),
            });
        }
        crate::accessibility::wrap_accessible(stack.into_any_element(), info, None)
    }
}
