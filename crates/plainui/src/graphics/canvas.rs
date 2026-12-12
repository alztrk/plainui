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
//!
//! The painter carries a Canvas2D-style transform stack
//! ([`CanvasTransform`]: `save`/`restore` + `translate`/`scale`/
//! `rotate`) applied to every helper; transforms are plain affine
//! math applied to points before emission (GPUI's
//! `PathBuilder` transform is build-time only and cannot serve
//! `paint_quad` primitives or point queries). [`VectorPath`] also
//! offers allocation-light hit-testing approximations
//! (`contains_point`, `distance_to_point`, `bounds`) — curves are
//! flattened to chords and arcs to their endpoint chord, so
//! results are approximations near curved edges.

use crate::style::{Style, StyleProps};
use gpui::{
    AnyElement, App, Background, Bounds, Hsla, IntoElement, ParentElement, PathBuilder, Pixels,
    Point, Styled, Window, div, fill, linear_color_stop, linear_gradient, point, px,
};
use std::ops::{Add, Mul, Sub};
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

    /// Squared length.
    #[must_use]
    pub fn length_squared(self) -> f32 {
        self.x * self.x + self.y * self.y
    }

    /// Length.
    #[must_use]
    pub fn length(self) -> f32 {
        self.length_squared().sqrt()
    }

    /// Euclidean distance to `other`.
    #[must_use]
    pub fn distance_to(self, other: Vec2) -> f32 {
        (self - other).length()
    }
}

impl Add for Vec2 {
    type Output = Vec2;
    fn add(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl Sub for Vec2 {
    type Output = Vec2;
    fn sub(self, rhs: Vec2) -> Vec2 {
        Vec2::new(self.x - rhs.x, self.y - rhs.y)
    }
}

impl Mul<f32> for Vec2 {
    type Output = Vec2;
    fn mul(self, rhs: f32) -> Vec2 {
        Vec2::new(self.x * rhs, self.y * rhs)
    }
}

/// 2D affine transform: `x' = a*x + c*y + tx`, `y' = b*x + d*y + ty`.
///
/// Composition convention (Canvas2D-style): painter operations
/// post-multiply the current transform, so e.g. `translate(100, 0)`
/// followed by `rotate(45)` rotates about the translated origin —
/// points are mapped as `current(op(point))`.
/// [`concat`](CanvasTransform::concat) mirrors that order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CanvasTransform {
    /// X basis x-component.
    pub a: f32,
    /// Y basis x-component.
    pub b: f32,
    /// X basis y-component.
    pub c: f32,
    /// Y basis y-component.
    pub d: f32,
    /// X translation.
    pub tx: f32,
    /// Y translation.
    pub ty: f32,
}

impl Default for CanvasTransform {
    fn default() -> CanvasTransform {
        CanvasTransform::IDENTITY
    }
}

impl CanvasTransform {
    /// Identity transform.
    pub const IDENTITY: CanvasTransform = CanvasTransform {
        a: 1.0,
        b: 0.0,
        c: 0.0,
        d: 1.0,
        tx: 0.0,
        ty: 0.0,
    };

    /// Identity transform.
    #[must_use]
    pub const fn identity() -> CanvasTransform {
        CanvasTransform::IDENTITY
    }

    /// Translation by `(x, y)`.
    #[must_use]
    pub const fn translation(x: f32, y: f32) -> CanvasTransform {
        CanvasTransform {
            tx: x,
            ty: y,
            ..CanvasTransform::IDENTITY
        }
    }

    /// Non-uniform scale about the origin.
    #[must_use]
    pub const fn scale(x: f32, y: f32) -> CanvasTransform {
        CanvasTransform {
            a: x,
            d: y,
            ..CanvasTransform::IDENTITY
        }
    }

    /// Uniform scale about the origin.
    #[must_use]
    pub const fn uniform_scale(scalar: f32) -> CanvasTransform {
        CanvasTransform::scale(scalar, scalar)
    }

    /// Rotation by `degrees` (clockwise, y-down) about the origin.
    #[must_use]
    pub fn rotation(degrees: f32) -> CanvasTransform {
        let radians = degrees.to_radians();
        let (sin, cos) = radians.sin_cos();
        CanvasTransform {
            a: cos,
            b: sin,
            c: -sin,
            d: cos,
            tx: 0.0,
            ty: 0.0,
        }
    }

    /// Rotation by `degrees` (clockwise, y-down) about `center`.
    #[must_use]
    pub fn rotation_about(degrees: f32, center: Vec2) -> CanvasTransform {
        CanvasTransform::translation(center.x, center.y)
            .concat(CanvasTransform::rotation(degrees))
            .concat(CanvasTransform::translation(-center.x, -center.y))
    }

    /// Shear (`x += shear_x * y`, `y += shear_y * x`).
    #[must_use]
    pub const fn shear(shear_x: f32, shear_y: f32) -> CanvasTransform {
        CanvasTransform {
            a: 1.0,
            b: shear_y,
            c: shear_x,
            d: 1.0,
            tx: 0.0,
            ty: 0.0,
        }
    }

    /// Whether this is (within epsilon) the identity.
    #[must_use]
    pub fn is_identity(self) -> bool {
        const EPSILON: f32 = 1e-6;
        (self.a - 1.0).abs() <= EPSILON
            && self.b.abs() <= EPSILON
            && self.c.abs() <= EPSILON
            && (self.d - 1.0).abs() <= EPSILON
            && self.tx.abs() <= EPSILON
            && self.ty.abs() <= EPSILON
    }

    /// Determinant of the 2x2 linear part (signed area scale).
    #[must_use]
    pub fn determinant(self) -> f32 {
        self.a * self.d - self.b * self.c
    }

    /// Transform that applies `other` first, then `self`
    /// (matrix product `self * other`).
    #[must_use]
    pub fn concat(self, other: CanvasTransform) -> CanvasTransform {
        CanvasTransform {
            a: self.a * other.a + self.c * other.b,
            b: self.b * other.a + self.d * other.b,
            c: self.a * other.c + self.c * other.d,
            d: self.b * other.c + self.d * other.d,
            tx: self.a * other.tx + self.c * other.ty + self.tx,
            ty: self.b * other.tx + self.d * other.ty + self.ty,
        }
    }

    /// Apply to a point.
    #[must_use]
    pub fn transform_point(self, point: Vec2) -> Vec2 {
        Vec2::new(
            self.a * point.x + self.c * point.y + self.tx,
            self.b * point.x + self.d * point.y + self.ty,
        )
    }

    /// Linear part only (directions/radii; no translation).
    #[must_use]
    pub fn transform_vector(self, vector: Vec2) -> Vec2 {
        Vec2::new(
            self.a * vector.x + self.c * vector.y,
            self.b * vector.x + self.d * vector.y,
        )
    }

    /// Inverse transform, or `None` when singular/non-finite
    /// (useful for mapping hit-test points back to local space).
    #[must_use]
    pub fn inverse(self) -> Option<CanvasTransform> {
        let determinant = self.determinant();
        if !determinant.is_finite() || determinant.abs() <= f32::EPSILON {
            return None;
        }
        let inv = 1.0 / determinant;
        let inverse = CanvasTransform {
            a: self.d * inv,
            b: -self.b * inv,
            c: -self.c * inv,
            d: self.a * inv,
            tx: 0.0,
            ty: 0.0,
        };
        Some(inverse.concat(CanvasTransform::translation(-self.tx, -self.ty)))
    }
}

/// Axis-aligned bounds in local coordinates (hit-test result).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PathBounds {
    /// Minimum corner.
    pub min: Vec2,
    /// Maximum corner.
    pub max: Vec2,
}

impl PathBounds {
    /// Width (`max.x - min.x`, >= 0 for well-formed bounds).
    #[must_use]
    pub fn width(self) -> f32 {
        self.max.x - self.min.x
    }

    /// Height (`max.y - min.y`, >= 0 for well-formed bounds).
    #[must_use]
    pub fn height(self) -> f32 {
        self.max.y - self.min.y
    }

    /// Center point.
    #[must_use]
    pub fn center(self) -> Vec2 {
        Vec2::new(
            f32::midpoint(self.min.x, self.max.x),
            f32::midpoint(self.min.y, self.max.y),
        )
    }

    /// Whether `point` lies inside (edges inclusive).
    #[must_use]
    pub fn contains(self, point: Vec2) -> bool {
        point.x >= self.min.x
            && point.x <= self.max.x
            && point.y >= self.min.y
            && point.y <= self.max.y
    }
}

/// Distance from `point` to segment `a`-`b` (0-length segment = point).
#[must_use]
pub fn distance_point_to_segment(point: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let length_squared = ab.length_squared();
    if length_squared <= 0.0 {
        return point.distance_to(a);
    }
    let t = ((point - a).x * ab.x + (point - a).y * ab.y) / length_squared;
    let closest = a + ab * t.clamp(0.0, 1.0);
    point.distance_to(closest)
}

/// Whether `point` is inside the axis-aligned rect (edges inclusive;
/// non-positive sizes contain nothing).
#[must_use]
pub fn point_in_rect(point: Vec2, x: f32, y: f32, width: f32, height: f32) -> bool {
    width > 0.0
        && height > 0.0
        && point.x >= x
        && point.x <= x + width
        && point.y >= y
        && point.y <= y + height
}

/// Whether `point` is inside the circle (boundary inclusive;
/// non-positive radius contains nothing).
#[must_use]
pub fn point_in_circle(point: Vec2, center: Vec2, radius: f32) -> bool {
    radius > 0.0 && point.distance_to(center) <= radius
}

/// Ray-cast (even-odd) point-in-polygon over `points`, implicitly
/// closed. Points on an edge are unspecified.
#[must_use]
pub fn point_in_polygon(point: Vec2, points: &[Vec2]) -> bool {
    if points.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut previous = points[points.len() - 1];
    for &current in points {
        inside ^= ray_cast_crosses(point, previous, current);
        previous = current;
    }
    inside
}

/// Whether a ray from `point` toward +x crosses segment `a`-`b`.
fn ray_cast_crosses(point: Vec2, a: Vec2, b: Vec2) -> bool {
    if (a.y > point.y) == (b.y > point.y) {
        return false;
    }
    let x_at_y = a.x + (point.y - a.y) * (b.x - a.x) / (b.y - a.y);
    point.x < x_at_y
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
        control_start_horizontal: f32,
        control_start_vertical: f32,
        control_end_horizontal: f32,
        control_end_vertical: f32,
        x: f32,
        y: f32,
    ) -> VectorPath {
        self.commands.push(PathCmd::CubicTo {
            control_a: Vec2::new(control_start_horizontal, control_start_vertical),
            control_b: Vec2::new(control_end_horizontal, control_end_vertical),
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

    /// Rounded rectangle path (closed; corner curves are quadratic).
    #[must_use]
    pub fn rounded_rect(x: f32, y: f32, width: f32, height: f32, radius: f32) -> VectorPath {
        let radius = radius
            .max(0.0)
            .min(width.max(0.0) * 0.5)
            .min(height.max(0.0) * 0.5);
        let (x1, y1) = (x + width, y + height);
        let (right, bottom) = (x1 - radius, y1 - radius);
        VectorPath::new()
            .move_to(x + radius, y)
            .line_to(right, y)
            .quad_to(right, y, x1, y + radius)
            .line_to(x1, bottom)
            .quad_to(x1, bottom, right, y1)
            .line_to(x + radius, y1)
            .quad_to(x + radius, y1, x, bottom)
            .line_to(x, y + radius)
            .quad_to(x, y + radius, x + radius, y)
            .close()
    }

    /// Copy of this path with every point mapped through `transform`.
    ///
    /// Arc radii/rotation are re-derived from the transformed ellipse
    /// axes — exact for similarity transforms, an approximation when
    /// the axes cease to be perpendicular (shear/non-uniform scale
    /// combined with rotation); the sweep flag flips when the
    /// transform mirrors (`determinant < 0`).
    #[must_use]
    pub fn transformed(mut self, transform: CanvasTransform) -> VectorPath {
        if transform.is_identity() {
            return self;
        }
        let flip_sweep = transform.determinant() < 0.0;
        self.commands = self
            .commands
            .iter()
            .map(|command| match *command {
                PathCmd::MoveTo(point) => PathCmd::MoveTo(transform.transform_point(point)),
                PathCmd::LineTo(point) => PathCmd::LineTo(transform.transform_point(point)),
                PathCmd::QuadTo { control, end } => PathCmd::QuadTo {
                    control: transform.transform_point(control),
                    end: transform.transform_point(end),
                },
                PathCmd::CubicTo {
                    control_a,
                    control_b,
                    end,
                } => PathCmd::CubicTo {
                    control_a: transform.transform_point(control_a),
                    control_b: transform.transform_point(control_b),
                    end: transform.transform_point(end),
                },
                PathCmd::ArcTo {
                    radii,
                    x_rotation_degrees,
                    large_arc,
                    sweep,
                    end,
                } => {
                    let (radii, rotation) =
                        transformed_arc_radii(radii, x_rotation_degrees, transform);
                    PathCmd::ArcTo {
                        radii,
                        x_rotation_degrees: rotation,
                        large_arc,
                        sweep: sweep ^ flip_sweep,
                        end: transform.transform_point(end),
                    }
                }
                PathCmd::Close => PathCmd::Close,
            })
            .collect();
        self
    }

    /// Translated copy (see [`transformed`](VectorPath::transformed)).
    #[must_use]
    pub fn translated(self, x: f32, y: f32) -> VectorPath {
        self.transformed(CanvasTransform::translation(x, y))
    }

    /// Scaled copy about the origin (see [`transformed`](VectorPath::transformed)).
    #[must_use]
    pub fn scaled(self, scale_x: f32, scale_y: f32) -> VectorPath {
        self.transformed(CanvasTransform::scale(scale_x, scale_y))
    }

    /// Rotated copy about the origin, clockwise degrees (y-down).
    #[must_use]
    pub fn rotated(self, degrees: f32) -> VectorPath {
        self.transformed(CanvasTransform::rotation(degrees))
    }

    /// Rotated copy about `center`, clockwise degrees (y-down).
    #[must_use]
    pub fn rotated_about(self, degrees: f32, center: Vec2) -> VectorPath {
        self.transformed(CanvasTransform::rotation_about(degrees, center))
    }

    /// Approximate bounds over drawn (flattened) segments, or `None`
    /// when the path draws nothing. Curves are sampled, arcs use
    /// their endpoint chord, so bounds may slightly under-report
    /// bulges between samples.
    #[must_use]
    pub fn bounds(&self) -> Option<PathBounds> {
        let mut min = Vec2::new(f32::INFINITY, f32::INFINITY);
        let mut max = Vec2::new(f32::NEG_INFINITY, f32::NEG_INFINITY);
        let mut any = false;
        for_each_flattened_segment(self, false, &mut |a, b| {
            any = true;
            for point in [a, b] {
                min.x = min.x.min(point.x);
                min.y = min.y.min(point.y);
                max.x = max.x.max(point.x);
                max.y = max.y.max(point.y);
            }
        });
        any.then_some(PathBounds { min, max })
    }

    /// Fill hit-test: even-odd ray-cast over the flattened path
    /// (subpaths implicitly closed, as in fill rendering), bounded
    /// by [`bounds`](VectorPath::bounds) first. Approximation:
    /// curves are sampled chords and arcs their endpoint chord;
    /// points exactly on an edge are unspecified.
    #[must_use]
    pub fn contains_point(&self, point: Vec2) -> bool {
        match self.bounds() {
            Some(bounds) if bounds.contains(point) => {}
            _ => return false,
        }
        let mut inside = false;
        for_each_flattened_segment(self, true, &mut |a, b| {
            inside ^= ray_cast_crosses(point, a, b);
        });
        inside
    }

    /// Minimum distance to the flattened stroke centerline
    /// (curves sampled, arcs chord-approximated), or `None` when
    /// the path draws no segment.
    #[must_use]
    pub fn distance_to_point(&self, point: Vec2) -> Option<f32> {
        let mut best: Option<f32> = None;
        for_each_flattened_segment(self, false, &mut |a, b| {
            let distance = distance_point_to_segment(point, a, b);
            best = Some(match best {
                Some(current) => current.min(distance),
                None => distance,
            });
        });
        best
    }

    /// Stroke hit-test approximation: centerline distance within
    /// half `width` (round joins/caps are not modelled exactly).
    #[must_use]
    pub fn stroke_contains_point(&self, point: Vec2, width: f32) -> bool {
        width > 0.0
            && self
                .distance_to_point(point)
                .is_some_and(|distance| distance <= width * 0.5)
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

/// Free-function form of [`VectorPath::contains_point`].
#[must_use]
pub fn point_in_path(path: &VectorPath, point: Vec2) -> bool {
    path.contains_point(point)
}

/// Re-derive elliptical-arc radii/rotation under `transform`
/// (see [`VectorPath::transformed`] for the approximation note).
fn transformed_arc_radii(
    radii: Vec2,
    x_rotation_degrees: f32,
    transform: CanvasTransform,
) -> (Vec2, f32) {
    let radians = x_rotation_degrees.to_radians();
    let (sin, cos) = radians.sin_cos();
    let axis_x = transform.transform_vector(Vec2::new(cos * radii.x, sin * radii.x));
    let axis_y = transform.transform_vector(Vec2::new(-sin * radii.y, cos * radii.y));
    let new_radius_x = axis_x.length();
    let new_radius_y = axis_y.length();
    let rotation = if new_radius_x > f32::EPSILON {
        axis_x.y.atan2(axis_x.x).to_degrees()
    } else {
        0.0
    };
    (Vec2::new(new_radius_x, new_radius_y), rotation)
}

/// Validate a local-px dash pattern for GPUI `dash_array`;
/// `None` (solid fallback) for empty patterns or any
/// non-positive/non-finite entry — a zero entry would make
/// GPUI's dash sampler fail to advance.
fn dash_pixels(dash: &[f32]) -> Option<Vec<Pixels>> {
    if dash.is_empty() || dash.iter().any(|value| !value.is_finite() || *value <= 0.0) {
        return None;
    }
    Some(dash.iter().map(|value| px(*value)).collect())
}

/// Curve subdivisions used by the flattening hit-tests.
const FLATTENED_CURVE_SEGMENTS: usize = 24;

fn quadratic_point(from: Vec2, control: Vec2, to: Vec2, t: f32) -> Vec2 {
    let a = from + (control - from) * t;
    let b = control + (to - control) * t;
    a + (b - a) * t
}

fn cubic_point(from: Vec2, control_a: Vec2, control_b: Vec2, to: Vec2, factor: f32) -> Vec2 {
    let pa = from + (control_a - from) * factor;
    let pb = control_a + (control_b - control_a) * factor;
    let pc = control_b + (to - control_b) * factor;
    let pd = pa + (pb - pa) * factor;
    let pe = pb + (pc - pb) * factor;
    pd + (pe - pd) * factor
}

/// Walk flattened segments (curves sampled, arcs = endpoint chord)
/// without allocating. When `close_subpaths` is set each subpath is
/// implicitly closed (fill semantics); positions after `Close`
/// continue from the subpath start (SVG behaviour).
fn for_each_flattened_segment<F: FnMut(Vec2, Vec2)>(
    path: &VectorPath,
    close_subpaths: bool,
    emit_segment: &mut F,
) {
    let mut current: Option<Vec2> = None;
    let mut start: Option<Vec2> = None;
    for command in path.commands() {
        match *command {
            PathCmd::MoveTo(point) => {
                if close_subpaths
                    && let (Some(from), Some(to)) = (current, start)
                    && from != to
                {
                    emit_segment(from, to);
                }
                current = Some(point);
                start = Some(point);
            }
            PathCmd::LineTo(point) => {
                match current {
                    Some(from) => emit_segment(from, point),
                    None => start = Some(point),
                }
                current = Some(point);
            }
            PathCmd::QuadTo { control, end } => {
                if let Some(from) = current {
                    for step in 1..=FLATTENED_CURVE_SEGMENTS {
                        let t = step as f32 / FLATTENED_CURVE_SEGMENTS as f32;
                        let point = quadratic_point(from, control, end, t);
                        let segment_from = if step == 1 {
                            from
                        } else {
                            quadratic_point(
                                from,
                                control,
                                end,
                                (step - 1) as f32 / FLATTENED_CURVE_SEGMENTS as f32,
                            )
                        };
                        emit_segment(segment_from, point);
                    }
                } else {
                    start = Some(end);
                }
                current = Some(end);
            }
            PathCmd::CubicTo {
                control_a,
                control_b,
                end,
            } => {
                if let Some(from) = current {
                    for step in 1..=FLATTENED_CURVE_SEGMENTS {
                        let t = step as f32 / FLATTENED_CURVE_SEGMENTS as f32;
                        let point = cubic_point(from, control_a, control_b, end, t);
                        let segment_from = if step == 1 {
                            from
                        } else {
                            cubic_point(
                                from,
                                control_a,
                                control_b,
                                end,
                                (step - 1) as f32 / FLATTENED_CURVE_SEGMENTS as f32,
                            )
                        };
                        emit_segment(segment_from, point);
                    }
                } else {
                    start = Some(end);
                }
                current = Some(end);
            }
            PathCmd::ArcTo { end, .. } => {
                // Approximation: endpoint chord (see module docs).
                match current {
                    Some(from) => emit_segment(from, end),
                    None => start = Some(end),
                }
                current = Some(end);
            }
            PathCmd::Close => {
                if let (Some(from), Some(to)) = (current, start) {
                    if from != to {
                        emit_segment(from, to);
                    }
                    current = start;
                }
            }
        }
    }
    if close_subpaths
        && let (Some(from), Some(to)) = (current, start)
        && from != to
    {
        emit_segment(from, to);
    }
}

/// Paint callback: draw with the painter (local coords), the
/// canvas bounds, and the app context.
pub type CanvasPaintFn =
    Rc<dyn for<'w> Fn(&mut CanvasPainter<'w>, Bounds<Pixels>, &mut App) + 'static>;

/// Local-coordinate painter over a GPUI window/canvas bounds.
///
/// Carries a transform stack (see [`CanvasTransform`]) applied to
/// every helper's local coordinates before emission; stroke widths
/// scale by `sqrt(|determinant|)` (exact for uniform scale, the
/// geometric-mean approximation otherwise). The stack lives only
/// for the paint callback that owns this painter.
pub struct CanvasPainter<'w> {
    window: &'w mut Window,
    bounds: Bounds<Pixels>,
    transform: CanvasTransform,
    transform_stack: Vec<CanvasTransform>,
}

impl CanvasPainter<'_> {
    /// Canvas bounds (absolute window coordinates).
    #[must_use]
    pub fn bounds(&self) -> Bounds<Pixels> {
        self.bounds
    }

    /// Raw window access for advanced painting (borrow ends
    /// when the returned reference drops). Note raw painting does
    /// not apply the painter transform.
    pub fn window(&mut self) -> &mut Window {
        self.window
    }

    /// Current local-coordinate transform.
    #[must_use]
    pub fn current_transform(&self) -> CanvasTransform {
        self.transform
    }

    /// Map a local point through the current transform (still in
    /// local canvas coordinates, without the bounds offset).
    #[must_use]
    pub fn transform_point(&self, local: Vec2) -> Vec2 {
        self.transform.transform_point(local)
    }

    /// Push the current transform onto the stack (Canvas2D `save`).
    pub fn save(&mut self) {
        self.transform_stack.push(self.transform);
    }

    /// Restore the last saved transform; no-op when the stack is empty.
    pub fn restore(&mut self) {
        if let Some(transform) = self.transform_stack.pop() {
            self.transform = transform;
        }
    }

    /// Replace the current transform (Canvas2D `setTransform`).
    pub fn set_transform(&mut self, transform: CanvasTransform) {
        self.transform = transform;
    }

    /// Reset to the identity transform (stack is left untouched).
    pub fn reset_transform(&mut self) {
        self.transform = CanvasTransform::IDENTITY;
    }

    /// Compose `transform` after the current one: subsequent local
    /// points map as `current(transform(point))` (Canvas2D order).
    pub fn transform(&mut self, transform: CanvasTransform) {
        self.transform = self.transform.concat(transform);
    }

    /// Translate subsequent drawing by `(x, y)` local px.
    pub fn translate(&mut self, x: f32, y: f32) {
        self.transform(CanvasTransform::translation(x, y));
    }

    /// Scale subsequent drawing by `(scale_x, scale_y)` about the
    /// local origin.
    pub fn scale(&mut self, scale_x: f32, scale_y: f32) {
        self.transform(CanvasTransform::scale(scale_x, scale_y));
    }

    /// Uniformly scale subsequent drawing about the local origin.
    pub fn scale_uniform(&mut self, scalar: f32) {
        self.transform(CanvasTransform::uniform_scale(scalar));
    }

    /// Rotate subsequent drawing by `degrees` (clockwise, y-down)
    /// about the local origin.
    pub fn rotate(&mut self, degrees: f32) {
        self.transform(CanvasTransform::rotation(degrees));
    }

    /// Rotate subsequent drawing by `degrees` about local `center`.
    pub fn rotate_about(&mut self, degrees: f32, center: Vec2) {
        self.transform(CanvasTransform::rotation_about(degrees, center));
    }

    /// Run `f` with `transform` composed onto the current one,
    /// restoring the previous transform afterwards.
    pub fn with_transform(&mut self, transform: CanvasTransform, f: impl FnOnce(&mut Self)) {
        self.save();
        self.transform(transform);
        f(self);
        self.restore();
    }

    /// Stroke width adjusted for the current transform's area scale.
    fn scaled_stroke_width(&self, width: f32) -> f32 {
        let scale = self.transform.determinant().abs().sqrt();
        if scale.is_finite() && scale > 0.0 {
            width * scale
        } else {
            width
        }
    }

    fn at(&self, local: Vec2) -> Point<Pixels> {
        let transformed = self.transform.transform_point(local);
        point(
            self.bounds.origin.x + px(transformed.x),
            self.bounds.origin.y + px(transformed.y),
        )
    }

    fn size(width: f32, height: f32) -> gpui::Size<Pixels> {
        gpui::size(px(width), px(height))
    }

    /// Filled rectangle at local `(x, y, w, h)` (axis-aligned fast
    /// path via `paint_quad`; under a transform emitted as a path).
    pub fn fill_rect(&mut self, x: f32, y: f32, width: f32, height: f32, color: Hsla) {
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        if !self.transform.is_identity() {
            self.fill_path(&VectorPath::rect(x, y, width, height), color);
            return;
        }
        self.window.paint_quad(fill(
            Bounds::new(self.at(Vec2::new(x, y)), Self::size(width, height)),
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
        if !self.transform.is_identity() {
            // Quad corners cannot be rotated; approximate with a path.
            self.fill_path(
                &VectorPath::rounded_rect(x, y, width, height, radius),
                color,
            );
            return;
        }
        self.window.paint_quad(
            fill(
                Bounds::new(self.at(Vec2::new(x, y)), Self::size(width, height)),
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
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        // sweep > 0 checked above; the cast saturates and is clamped to 2..=720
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
        self.polyline_with_background(points, width, Background::from(color), None);
    }

    /// Dashed open polyline stroke. `dash` alternates on/off lengths
    /// in local px (transform-scaled); an empty pattern or any
    /// non-positive/non-finite entry falls back to a solid stroke
    /// (GPUI's dash tessellation cannot represent zero-length dashes).
    pub fn polyline_dashed(&mut self, points: &[Vec2], width: f32, color: Hsla, dash: &[f32]) {
        let dash = dash_pixels(dash);
        self.polyline_with_background(points, width, Background::from(color), dash.as_deref());
    }

    fn polyline_with_background(
        &mut self,
        points: &[Vec2],
        width: f32,
        color: Background,
        dash: Option<&[Pixels]>,
    ) {
        if points.len() < 2 || width <= 0.0 {
            return;
        }
        let mut builder = PathBuilder::stroke(px(self.scaled_stroke_width(width)));
        if let Some(dash) = dash {
            builder = builder.dash_array(dash);
        }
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
        self.fill_path_with_background(path, Background::from(color));
    }

    /// Fill a vector path with a two-stop linear gradient spanning
    /// the built path's bounds. `angle_degrees` follows GPUI
    /// `linear_gradient` (0 = top, clockwise); the gradient is
    /// evaluated in device space, so painter transforms move the
    /// geometry but not the gradient direction. Image fills are
    /// not offered: GPUI `Background`/path shaders have no image tag.
    pub fn fill_path_linear_gradient(
        &mut self,
        path: &VectorPath,
        angle_degrees: f32,
        from: Hsla,
        to: Hsla,
    ) {
        self.fill_path_with_background(
            path,
            linear_gradient(
                angle_degrees,
                linear_color_stop(from, 0.0),
                linear_color_stop(to, 1.0),
            ),
        );
    }

    fn fill_path_with_background(&mut self, path: &VectorPath, color: Background) {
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
        self.stroke_path_with_background(path, width, Background::from(color), None);
    }

    /// Dashed stroke of a vector path (GPUI `PathBuilder::dash_array`;
    /// see [`polyline_dashed`](CanvasPainter::polyline_dashed) for
    /// the solid-fallback pattern rules).
    pub fn stroke_path_dashed(&mut self, path: &VectorPath, width: f32, color: Hsla, dash: &[f32]) {
        let dash = dash_pixels(dash);
        self.stroke_path_with_background(path, width, Background::from(color), dash.as_deref());
    }

    /// Stroke a vector path with a two-stop linear gradient
    /// (see [`fill_path_linear_gradient`](CanvasPainter::fill_path_linear_gradient)).
    pub fn stroke_path_linear_gradient(
        &mut self,
        path: &VectorPath,
        width: f32,
        angle_degrees: f32,
        from: Hsla,
        to: Hsla,
    ) {
        self.stroke_path_with_background(
            path,
            width,
            linear_gradient(
                angle_degrees,
                linear_color_stop(from, 0.0),
                linear_color_stop(to, 1.0),
            ),
            None,
        );
    }

    fn stroke_path_with_background(
        &mut self,
        path: &VectorPath,
        width: f32,
        color: Background,
        dash: Option<&[Pixels]>,
    ) {
        if path.is_empty() || width <= 0.0 {
            return;
        }
        let mut builder = PathBuilder::stroke(px(self.scaled_stroke_width(width)));
        if let Some(dash) = dash {
            builder = builder.dash_array(dash);
        }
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
                    // Under a transform the ellipse axes move with the
                    // linear part (approximation documented on
                    // `VectorPath::transformed`); identity keeps the
                    // authored values untouched.
                    let (radii, rotation, sweep) = if self.transform.is_identity() {
                        (radii, x_rotation_degrees, sweep)
                    } else {
                        let (radii, rotation) =
                            transformed_arc_radii(radii, x_rotation_degrees, self.transform);
                        (
                            radii,
                            rotation,
                            sweep ^ (self.transform.determinant() < 0.0),
                        )
                    };
                    builder.arc_to(
                        point(px(radii.x), px(radii.y)),
                        px(rotation),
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
                    let mut painter = CanvasPainter {
                        window,
                        bounds,
                        transform: CanvasTransform::IDENTITY,
                        transform_stack: Vec::new(),
                    };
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
