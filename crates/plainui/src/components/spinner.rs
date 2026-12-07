//! Spinner: a rotating eight-spoke loading indicator.
//!
//! Implemented as a small custom GPUI [`Element`] driven by GPUI's
//! `with_animation`. It schedules frames only while animating; a zero
//! duration renders a static indicator (reduced-motion friendly) and
//! schedules nothing.

use crate::theme::{Theme, resolve_theme};
use crate::tokens::{DurationToken, IconSize};
use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Path, Pixels, Point, Style, Window, point, px,
};
use std::time::Duration;

/// Rotating loading spinner.
#[derive(Clone, Debug)]
pub struct Spinner {
    id: ElementId,
    theme: Option<Theme>,
    size: Option<Pixels>,
    color: Option<Hsla>,
    duration: Duration,
}

impl Spinner {
    /// New spinner. `id` must be unique among animated siblings (it keys
    /// the animation state, as in GPUI's own animated elements).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Spinner {
        Spinner {
            id: id.into(),
            theme: None,
            size: None,
            color: None,
            duration: Duration::from_millis(700),
        }
    }

    /// Theme supplying default size/colour (icon `md` size and the
    /// primary colour unless overridden).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Spinner {
        self.theme = Some(theme);
        self
    }

    /// Explicit diameter in px.
    #[must_use]
    pub fn size(mut self, size: Pixels) -> Spinner {
        self.size = Some(size);
        self
    }

    /// Explicit colour (defaults to the theme's primary).
    #[must_use]
    pub fn color(mut self, color: Hsla) -> Spinner {
        self.color = Some(color);
        self
    }

    /// Rotation period. `Duration::ZERO` renders a static spinner and
    /// schedules no animation frames.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Spinner {
        self.duration = duration;
        self
    }

    /// Rotation period from a duration token of the current theme.
    #[must_use]
    pub fn duration_token(mut self, token: DurationToken) -> Spinner {
        self.duration = resolve_theme(self.theme.clone()).tokens.duration(token);
        self
    }

    /// Build with an explicit element id (used by Button's loading slot).
    pub(crate) fn with_element_id(id: ElementId) -> Spinner {
        Spinner::new(id)
    }

    fn size_px(&self) -> Pixels {
        self.size.unwrap_or_else(|| {
            resolve_theme(self.theme.clone())
                .tokens
                .icon_size(IconSize::Md)
        })
    }

    fn color_hsla(&self) -> Hsla {
        self.color
            .unwrap_or_else(|| resolve_theme(self.theme.clone()).colors.primary)
    }
}

impl IntoElement for Spinner {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let element = SpinnerElement {
            size: self.size_px(),
            color: self.color_hsla(),
            angle: 0.0,
        };
        if self.duration.is_zero() {
            element.into_any_element()
        } else {
            element
                .with_animation(
                    self.id,
                    Animation::new(self.duration).repeat(),
                    |mut el, delta| {
                        el.angle = delta * std::f32::consts::TAU;
                        el
                    },
                )
                .into_any_element()
        }
    }
}

/// Custom element rendering the spokes at a given rotation angle.
pub struct SpinnerElement {
    size: Pixels,
    color: Hsla,
    angle: f32,
}

impl IntoElement for SpinnerElement {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

#[allow(clippy::cast_precision_loss)] // spoke index is 0..8, exact in f32
impl Element for SpinnerElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = self.size.into();
        style.size.height = self.size.into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        let centre = bounds.center();
        let radius = bounds.size.width.min(bounds.size.height) * 0.5 - px(1.0);
        if radius <= px(0.0) {
            return;
        }
        let stroke = (self.size * 0.16).max(px(1.0));
        for index in 0..8_usize {
            let fade = 1.0 - (index as f32 / 8.0) * 0.8;
            let colour = Hsla {
                a: self.color.a * fade,
                ..self.color
            };
            let theta = self.angle + (index as f32) * std::f32::consts::TAU / 8.0;
            let (sin, cos) = theta.sin_cos();
            let half = stroke * 0.5;
            let point_at = |along: Pixels, side: Pixels| -> Point<Pixels> {
                let along = f32::from(along);
                let side = f32::from(side);
                point(
                    centre.x + px(cos * along - sin * side),
                    centre.y + px(sin * along + cos * side),
                )
            };
            let inner = radius * 0.45;
            let mut path = Path::new(point_at(inner, -half));
            path.line_to(point_at(radius, -half));
            path.line_to(point_at(radius, half));
            path.line_to(point_at(inner, half));
            path.line_to(point_at(inner, -half));
            window.paint_path(path, colour);
        }
    }
}
