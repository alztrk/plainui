//! Native Canvas & Vector Graphics: a paint-callback canvas
//! with a small vector-path vocabulary on GPUI's native
//! `canvas`/`paint_path`/`paint_quad` APIs.
//!
//! [`CanvasView`](crate::canvas::CanvasView) sizes to its parent width and a builder-set
//! height; the paint closure receives a [`CanvasPainter`](crate::canvas::CanvasPainter)
//! (local-coordinate helpers: rects, circles, arcs, polylines,
//! [`VectorPath`](crate::canvas::VectorPath) fills/strokes) plus the canvas bounds. The
//! canvas paints only — it has no hitboxes; overlay interactive
//! divs for interaction (the standard GPUI composition).
//! [`Chart`](crate::charts::Chart) is the batteries-included
//! sibling built on the same primitives.

use crate::style::{Style, StyleProps};
use gpui::{
    AnyElement, App, Bounds, Hsla, IntoElement, ParentElement, PathBuilder, Pixels, Point, Styled,
    Window, div, fill, point, px,
};
use std::rc::Rc;

/// 2D point/vector in local canvas coordinates (logical px).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    /// X coordinate.
    pub x: f32,
    /// Y coordinate.
    pub y: f32,
}

impl Vec2 {
    /// New point.
    #[must_use]
    pub const fn new(x: f32, y: f32) -> Vec2 {
        Vec2 { x, y }
    }
}

/// One vector-path command (local coordinates).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PathCmd {
    /// Move the pen without drawing.
    MoveTo(Vec2),
    /// Straight line to a point.
    LineTo(Vec2),
    /// Quadratic Bézier (control point + end).
    QuadTo {
        /// Control point.
        control: Vec2,
        /// End point.
        end: Vec2,
    },
    /// Cubic Bézier (two controls + end).
    CubicTo {
        /// First control point.
        control_a: Vec2,
        /// Second control point.
        control_b: Vec2,
        /// End point.
        end: Vec2,
    },
    /// Elliptical arc to a point (SVG-style flags; rotation in degrees).
    ArcTo {
        /// Radii (x, y) in px.
        radii: Vec2,
        /// X-axis rotation in degrees.
        x_rotation_degrees: f32,
        /// Large-arc flag.
        large_arc: bool,
        /// Sweep (clockwise) flag.
        sweep: bool,
        /// End point.
        end: Vec2,
    },
    /// Close the current subpath.
    Close,
}

/// Editable vector path in local coordinates (builder style).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VectorPath {
    commands: Vec<PathCmd>,
}

impl VectorPath {
    /// New empty path.
    #[must_use]
    pub const fn new() -> VectorPath {
        VectorPath {
            commands: Vec::new(),
        }
    }

    /// Move the pen.
    #[must_use]
    pub fn move_to(mut self, x: f32, y: f32) -> VectorPath {
        self.commands.push(PathCmd::MoveTo(Vec2::new(x, y)));
        self
    }

    /// Line to.
    #[must_use]
    pub fn line_to(mut self, x: f32, y: f32) -> VectorPath {
        self.commands.push(PathCmd::LineTo(Vec2::new(x, y)));
        self
    }

    /// Quadratic Bézier via control point.
    #[must_use]
    pub fn quad_to(mut self, control_x: f32, control_y: f32, x: f32, y: f32) -> VectorPath {
        self.commands.push(PathCmd::QuadTo {
            control: Vec2::new(control_x, control_y),
            end: Vec2::new(x, y),
        });
        self
    }

    /// Cubic Bézier via two control points.
    #[must_use]
    pub fn cubic_to(
        mut self,
        ca_x: f32,
        ca_y: f32,
        cb_x: f32,
        cb_y: f32,
        x: f32,
        y: f32,
    ) -> VectorPath {
        self.commands.push(PathCmd::CubicTo {
            control_a: Vec2::new(ca_x, ca_y),
            control_b: Vec2::new(cb_x, cb_y),
            end: Vec2::new(x, y),
        });
        self
    }

    /// Elliptical arc to a point (SVG flags).
    #[must_use]
    #[allow(clippy::too_many_arguments)]
    pub fn arc_to(
        mut self,
        radius_x: f32,
        radius_y: f32,
        x_rotation_degrees: f32,
        large_arc: bool,
        sweep: bool,
        x: f32,
        y: f32,
    ) -> VectorPath {
        self.commands.push(PathCmd::ArcTo {
            radii: Vec2::new(radius_x, radius_y),
            x_rotation_degrees,
            large_arc,
            sweep,
            end: Vec2::new(x, y),
        });
        self
    }

    /// Close the subpath.
    #[must_use]
    pub fn close(mut self) -> VectorPath {
        self.commands.push(PathCmd::Close);
        self
    }

    /// Rectangle path (closed).
    #[must_use]
    pub fn rect(x: f32, y: f32, width: f32, height: f32) -> VectorPath {
        VectorPath::new()
            .move_to(x, y)
            .line_to(x + width, y)
            .line_to(x + width, y + height)
            .line_to(x, y + height)
            .close()
    }

    /// Polyline through `points` (optionally closed).
    #[must_use]
    pub fn polyline(points: &[Vec2], close: bool) -> VectorPath {
        let mut path = VectorPath::new();
        for (ix, point) in points.iter().enumerate() {
            path = if ix == 0 {
                path.move_to(point.x, point.y)
            } else {
                path.line_to(point.x, point.y)
            };
        }
        if close {
            path = path.close();
        }
        path
    }

    /// Circle approximated by `segments` line segments (closed).
    #[must_use]
    pub fn circle(center: Vec2, radius: f32, segments: usize) -> VectorPath {
        let segments = segments.max(3);
        let mut points = Vec::with_capacity(segments);
        for step in 0..segments {
            let angle = (step as f32 / segments as f32) * std::f32::consts::TAU;
            points.push(Vec2::new(
                center.x + angle.cos() * radius,
                center.y + angle.sin() * radius,
            ));
        }
        VectorPath::polyline(&points, true)
    }

    /// Recorded commands.
    #[must_use]
    pub fn commands(&self) -> &[PathCmd] {
        &self.commands
    }

    /// Whether the path has no drawing commands.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }
}

/// Paint callback: draw with the painter (local coords), the
/// canvas bounds, and the app context.
pub type CanvasPaintFn =
    Rc<dyn for<'a, 'w> Fn(&mut CanvasPainter<'w>, Bounds<Pixels>, &mut App) + 'static>;

/// Local-coordinate painter over a GPUI window/canvas bounds.
pub struct CanvasPainter<'w> {
    window: &'w mut Window,
    bounds: Bounds<Pixels>,
}

impl<'w> CanvasPainter<'w> {
    /// Canvas bounds (absolute window coordinates).
    #[must_use]
    pub fn bounds(&self) -> Bounds<Pixels> {
        self.bounds
    }

    /// Raw window access for advanced painting (borrow ends
    /// when the returned reference drops).
    pub fn window(&mut self) -> &mut Window {
        self.window
    }

    fn at(&self, local: Vec2) -> Point<Pixels> {
        point(
            self.bounds.origin.x + px(local.x),
            self.bounds.origin.y + px(local.y),
        )
    }

    fn size(&self, width: f32, height: f32) -> gpui::Size<Pixels> {
        gpui::size(px(width), px(height))
    }

    /// Filled rectangle at local `(x, y, w, h)`.
    pub fn fill_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: Hsla) {
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        self.window.paint_quad(fill(
            Bounds::new(self.at(Vec2::new(x, y)), self.size(width, height)),
            color,
        ));
    }

    /// Filled rounded rectangle.
    pub fn fill_rounded_rect(
        &mut self,
        x: f32,
        y: f32,
        width: f32,
        height: f32,
        radius: f32,
        color: Hsla,
    ) {
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        self.window.paint_quad(
            fill(
                Bounds::new(self.at(Vec2::new(x, y)), self.size(width, height)),
                color,
            )
            .corner_radii(px(radius.max(0.0))),
        );
    }

    /// Filled circle (segment-approximated path).
    pub fn fill_circle(&mut self, center: Vec2, radius: f32, color: Hsla) {
        if radius <= 0.0 {
            return;
        }
        self.fill_path(&VectorPath::circle(center, radius, 48), color);
    }

    /// Stroked circle outline.
    pub fn stroke_circle(&mut self, center: Vec2, radius: f32, width: f32, color: Hsla) {
        if radius <= 0.0 || width <= 0.0 {
            return;
        }
        self.stroke_path(&VectorPath::circle(center, radius, 48), width, color);
    }

    /// Stroked arc from `start_degrees` to `end_degrees` (clockwise, y-down).
    pub fn arc_stroke(
        &mut self,
        center: Vec2,
        radius: f32,
        start_degrees: f32,
        end_degrees: f32,
        width: f32,
        color: Hsla,
    ) {
        if radius <= 0.0 || width <= 0.0 || end_degrees <= start_degrees {
            return;
        }
        let sweep = end_degrees - start_degrees;
        let steps = ((sweep / 4.0).ceil() as usize).clamp(2, 720);
        let mut points = Vec::with_capacity(steps + 1);
        for step in 0..=steps {
            let angle = (start_degrees + sweep * (step as f32 / steps as f32)).to_radians();
            points.push(Vec2::new(
                center.x + angle.cos() * radius,
                center.y + angle.sin() * radius,
            ));
        }
        self.polyline(&points, width, color);
    }

    /// Straight line segment.
    pub fn line(&mut self, from: Vec2, to: Vec2, width: f32, color: Hsla) {
        self.polyline(&[from, to], width, color);
    }

    /// Open polyline stroke.
    pub fn polyline(&mut self, points: &[Vec2], width: f32, color: Hsla) {
        if points.len() < 2 || width <= 0.0 {
            return;
        }
        let mut builder = PathBuilder::stroke(px(width));
        builder.move_to(self.at(points[0]));
        for point in &points[1..] {
            builder.line_to(self.at(*point));
        }
        if let Ok(path) = builder.build() {
            self.window.paint_path(path, color);
        }
    }

    /// Filled polygon (closed polyline).
    pub fn polygon(&mut self, points: &[Vec2], color: Hsla) {
        if points.len() < 3 {
            return;
        }
        self.fill_path(&VectorPath::polyline(points, true), color);
    }

    /// Fill a vector path.
    pub fn fill_path(&mut self, path: &VectorPath, color: Hsla) {
        if path.is_empty() {
            return;
        }
        let mut builder = PathBuilder::fill();
        self.emit(path, &mut builder);
        if let Ok(built) = builder.build() {
            self.window.paint_path(built, color);
        }
    }

    /// Stroke a vector path.
    pub fn stroke_path(&mut self, path: &VectorPath, width: f32, color: Hsla) {
        if path.is_empty() || width <= 0.0 {
            return;
        }
        let mut builder = PathBuilder::stroke(px(width));
        self.emit(path, &mut builder);
        if let Ok(built) = builder.build() {
            self.window.paint_path(built, color);
        }
    }

    fn emit(&self, path: &VectorPath, builder: &mut PathBuilder) {
        for command in path.commands() {
            match *command {
                PathCmd::MoveTo(point) => builder.move_to(self.at(point)),
                PathCmd::LineTo(point) => builder.line_to(self.at(point)),
                PathCmd::QuadTo { control, end } => {
                    builder.curve_to(self.at(end), self.at(control));
                }
                PathCmd::CubicTo {
                    control_a,
                    control_b,
                    end,
                } => {
                    builder.cubic_bezier_to(self.at(end), self.at(control_a), self.at(control_b));
                }
                PathCmd::ArcTo {
                    radii,
                    x_rotation_degrees,
                    large_arc,
                    sweep,
                    end,
                } => {
                    builder.arc_to(
                        point(px(radii.x), px(radii.y)),
                        px(x_rotation_degrees),
                        large_arc,
                        sweep,
                        self.at(end),
                    );
                }
                PathCmd::Close => builder.close(),
            }
        }
    }

    /// Small filled dot (markers, control points).
    pub fn dot(&mut self, center: Vec2, radius: f32, color: Hsla) {
        self.fill_circle(center, radius, color);
    }
}

/// Paint-callback canvas view.
pub struct CanvasView {
    height: f32,
    paint: Option<CanvasPaintFn>,
    theme: Option<crate::theme::Theme>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for CanvasView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CanvasView")
            .field("height", &self.height)
            .field("has_paint", &self.paint.is_some())
            .finish_non_exhaustive()
    }
}

impl Default for CanvasView {
    fn default() -> CanvasView {
        CanvasView::new()
    }
}

impl CanvasView {
    /// New canvas (200px tall, paints nothing until `.paint(..)`).
    #[must_use]
    pub fn new() -> CanvasView {
        CanvasView {
            height: 200.0,
            paint: None,
            theme: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Image,
            ),
        }
    }

    /// Canvas height in logical px.
    #[must_use]
    pub fn height(mut self, height: f32) -> CanvasView {
        self.height = crate::motion::sanitize(height).max(1.0);
        self
    }

    /// Paint closure: draw with [`CanvasPainter`](crate::canvas::CanvasPainter) local helpers.
    #[must_use]
    pub fn paint(
        mut self,
        paint: impl Fn(&mut CanvasPainter<'_>, Bounds<Pixels>, &mut App) + 'static,
    ) -> CanvasView {
        self.paint = Some(Rc::new(paint));
        self
    }

    /// Theme (style resolution for the container).
    #[must_use]
    pub fn theme(mut self, theme: crate::theme::Theme) -> CanvasView {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides for the canvas container.
    #[must_use]
    pub fn style(mut self, style: Style) -> CanvasView {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> CanvasView {
        self.accessibility.name = Some(label.into());
        self
    }
}

impl IntoElement for CanvasView {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let paint = self.paint.clone();
        let canvas = gpui::canvas(
            |_bounds: Bounds<Pixels>, _window: &mut Window, _cx: &mut App| (),
            move |bounds: Bounds<Pixels>, _state: (), window: &mut Window, cx: &mut App| {
                if let Some(paint) = &paint {
                    let mut painter = CanvasPainter { window, bounds };
                    paint(&mut painter, bounds, cx);
                }
            },
        )
        .w_full()
        .h(px(self.height.max(1.0)));
        let element = div().w_full().child(canvas);
        let theme = crate::theme::resolve_theme(self.theme.clone());
        let element = self.styles.apply_all(element, &theme, false);
        crate::accessibility::wrap_accessible(
            element.into_any_element(),
            self.accessibility.clone(),
            None,
        )
    }
}
