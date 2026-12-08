//! gradient (split from `effects.rs`; see the parent module docs).

use crate::effects::GradientDirection::*;
use crate::motion::{Interpolate, Property, Transition, sanitize};
use crate::style::StyleColor;
use crate::theme::Theme;
use crate::tokens::ShadowLevel;
use gpui::{
    AbsoluteLength, AnyElement, App, Background, Bounds, BoxShadow, Corners, Display, Element,
    ElementId, GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId, Pixels, Point,
    Position, Refineable, Style as GpuiStyle, StyleRefinement, Styled, Window, div,
    linear_color_stop, linear_gradient, point, px,
};
use std::time::{Duration, Instant};

use super::capabilities::*;
use super::config::*;
use super::ext::*;
use super::glass_config::*;
use super::transform_filter::*;
use super::transition::*;
use super::view::*;
use super::*;

/// Linear gradient direction (degrees clockwise from top, GPUI's
/// `linear_gradient` convention).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GradientDirection {
    /// Top → bottom (0°).
    ToBottom,
    /// 45°.
    ToBottomRight,
    /// Left → right (90°).
    ToRight,
    /// 135°.
    ToTopRight,
    /// Bottom → top (180°).
    ToTop,
    /// 225°.
    ToBottomLeft,
    /// Right → left (270°).
    ToLeft,
    /// 315°.
    ToTopLeft,
    /// Free angle in degrees (normalized to 0..360 at resolve).
    Angle(f32),
}

impl GradientDirection {
    /// Degrees clockwise from top.
    #[must_use]
    pub fn degrees(self) -> f32 {
        let deg = match self {
            ToBottom => 0.0,
            ToBottomRight => 45.0,
            ToRight => 90.0,
            ToTopRight => 135.0,
            ToTop => 180.0,
            ToBottomLeft => 225.0,
            ToLeft => 270.0,
            ToTopLeft => 315.0,
            Angle(a) => a,
        };
        sanitize(deg).rem_euclid(360.0)
    }

    /// Parse a TOML/config direction name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<GradientDirection> {
        Some(
            match name.trim().to_lowercase().replace('_', "-").as_str() {
                "to-bottom" | "down" | "vertical" => ToBottom,
                "to-bottom-right" | "down-right" => ToBottomRight,
                "to-right" | "right" | "horizontal" => ToRight,
                "to-top-right" | "up-right" => ToTopRight,
                "to-top" | "up" => ToTop,
                "to-bottom-left" | "down-left" => ToBottomLeft,
                "to-left" | "left" => ToLeft,
                "to-top-left" | "up-left" => ToTopLeft,
                _ => return None,
            },
        )
    }
}

/// Reusable two-stop linear gradient (static data; colours are
/// theme references resolved at apply time).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientConfig {
    /// Direction.
    pub direction: GradientDirection,
    /// Start colour.
    pub from: StyleColor,
    /// End colour.
    pub to: StyleColor,
    /// Start stop (0..1).
    pub from_stop: f32,
    /// End stop (0..1).
    pub to_stop: f32,
}

impl GradientConfig {
    /// New gradient from `from` to `to`.
    #[must_use]
    pub const fn new(from: StyleColor, to: StyleColor) -> GradientConfig {
        GradientConfig {
            direction: ToRight,
            from,
            to,
            from_stop: 0.0,
            to_stop: 1.0,
        }
    }

    /// Direction.
    #[must_use]
    pub const fn direction(mut self, direction: GradientDirection) -> GradientConfig {
        self.direction = direction;
        self
    }

    /// Start stop (0..1, clamped at resolve).
    #[must_use]
    pub const fn from_stop(mut self, stop: f32) -> GradientConfig {
        self.from_stop = stop;
        self
    }

    /// End stop (0..1, clamped at resolve).
    #[must_use]
    pub const fn to_stop(mut self, stop: f32) -> GradientConfig {
        self.to_stop = stop;
        self
    }

    /// Resolve to a GPUI gradient background against `theme`.
    #[must_use]
    pub fn to_background(self, theme: &Theme) -> Background {
        let from_stop = sanitize(self.from_stop).clamp(0.0, 1.0);
        let to_stop = sanitize(self.to_stop).clamp(0.0, 1.0).max(from_stop);
        linear_gradient(
            self.direction.degrees(),
            linear_color_stop(self.from.resolve(theme), from_stop),
            linear_color_stop(self.to.resolve(theme), to_stop),
        )
    }
}

/// One colour stop of an [`AdvancedGradientConfig`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientStop {
    /// Stop colour (theme reference).
    pub color: StyleColor,
    /// Stop position along the gradient (0..1, clamped).
    pub position: f32,
}

impl GradientStop {
    /// New stop.
    #[must_use]
    pub const fn new(color: StyleColor, position: f32) -> GradientStop {
        GradientStop { color, position }
    }
}

/// Shape of an [`AdvancedGradientConfig`]. Centres/radii are in
/// unit space (fractions of bounds width/height; radial radius is
/// a fraction of the smaller bounds dimension).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GradientShape {
    /// Linear at `angle_deg` (clockwise from top, GPUI convention).
    Linear {
        /// Angle in degrees (0 = top-to-bottom, clockwise).
        angle_deg: f32,
    },
    /// Circular radial gradient.
    Radial {
        /// Centre as (x, y) fractions of bounds.
        center: (f32, f32),
        /// Radius as a fraction of the smaller bounds dimension.
        radius: f32,
    },
    /// Elliptical radial gradient (radii as fractions of w/h).
    Elliptical {
        /// Centre as (x, y) fractions of bounds.
        center: (f32, f32),
        /// Horizontal radius as a fraction of width.
        radius_x: f32,
        /// Vertical radius as a fraction of height.
        radius_y: f32,
    },
    /// Conic gradient (start angle clockwise from top, degrees).
    Conic {
        /// Centre as (x, y) fractions of bounds.
        center: (f32, f32),
        /// Start angle in degrees clockwise from top.
        start_angle_deg: f32,
    },
}

/// Interpolation colour space for gradient stops (CPU
/// rasterizer path; the vendor GPU gradient shader always
/// interpolates in OKLCH). Default `Oklch` is back-compat.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GradientInterpolation {
    /// OKLCH (perceptual polar; default, back-compat).
    #[default]
    Oklch,
    /// OKLab (perceptual rectangular).
    Oklab,
    /// Linear-light sRGB.
    LinearRgb,
    /// Gamma-encoded sRGB (naive component lerp).
    Srgb,
}

/// Hue interpolation policy for polar spaces (OKLCH).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HueInterpolation {
    /// Shortest arc (default).
    #[default]
    Shorter,
    /// Longest arc.
    Longer,
    /// Always increasing hue angle.
    Increasing,
    /// Always decreasing hue angle.
    Decreasing,
}

/// Multi-stop / radial / elliptical / conic gradient. On
/// fx-supported renderers this is a procedural GPU gradient
/// (stops evaluated in-shader, no texture upload) — but the GPU
/// shader interpolates only in OKLCH with the shortest hue arc,
/// so configs with non-default `interpolation`/`hue` settings
/// take the cached texture rasterizer path instead, which
/// honours exactly those settings. Up to 8 stops.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdvancedGradientConfig {
    /// Gradient shape.
    pub shape: GradientShape,
    /// Colour stops (max 8; extras ignored by the builder).
    pub stops: [Option<GradientStop>; 8],
    /// Wrap stops repeatedly beyond the first/last stop range.
    pub repeating: bool,
    /// Interpolation colour space for stop mixing.
    pub interpolation: GradientInterpolation,
    /// Hue interpolation policy (polar spaces).
    pub hue: HueInterpolation,
}

impl AdvancedGradientConfig {
    /// Whether the procedural GPU gradient shader renders this
    /// config exactly (OKLCH + shortest hue arc are the only
    /// settings the shader implements). When `false`, painting
    /// uses the cached texture rasterizer, which honours the
    /// configured interpolation space and hue policy instead of
    /// silently substituting OKLCH.
    #[must_use]
    pub const fn gpu_exact(self) -> bool {
        matches!(self.interpolation, GradientInterpolation::Oklch)
            && matches!(self.hue, HueInterpolation::Shorter)
    }
}

/// Mix two gradient stop colours in the configured space
/// (premultiplied-alpha aware for encoded spaces).
pub(super) fn mix_gradient_color(
    a: Hsla,
    b: Hsla,
    t: f32,
    interpolation: GradientInterpolation,
    hue: HueInterpolation,
) -> Hsla {
    let t = crate::motion::sanitize(t).clamp(0.0, 1.0);
    let lerp = |x: f32, y: f32| x + (y - x) * t;
    match interpolation {
        GradientInterpolation::Oklch => {
            let oa = crate::colors::Oklch::from(a);
            let ob = crate::colors::Oklch::from(b);
            let delta_shorter = (ob.h - oa.h + 180.0).rem_euclid(360.0) - 180.0;
            let hb = match hue {
                HueInterpolation::Shorter => oa.h + delta_shorter,
                HueInterpolation::Longer => {
                    let longer = if delta_shorter >= 0.0 {
                        delta_shorter - 360.0
                    } else {
                        delta_shorter + 360.0
                    };
                    oa.h + if longer.abs() > delta_shorter.abs() {
                        longer
                    } else {
                        delta_shorter
                    }
                }
                HueInterpolation::Increasing => {
                    let mut h = ob.h;
                    while h < oa.h {
                        h += 360.0;
                    }
                    h
                }
                HueInterpolation::Decreasing => {
                    let mut h = ob.h;
                    while h > oa.h {
                        h -= 360.0;
                    }
                    h
                }
            };
            Hsla::from(crate::colors::Oklch {
                l: lerp(oa.l, ob.l),
                c: lerp(oa.c, ob.c),
                h: lerp(oa.h, hb).rem_euclid(360.0),
                alpha: lerp(oa.alpha, ob.alpha),
            })
        }
        GradientInterpolation::Oklab => {
            let (oa, ob) = (crate::colors::Oklch::from(a), crate::colors::Oklch::from(b));
            let to_lab = |o: &crate::colors::Oklch| {
                let rad = o.h.to_radians();
                (o.l, o.c * rad.cos(), o.c * rad.sin())
            };
            let (la, aa, ba) = to_lab(&oa);
            let (lb, ab, bb) = to_lab(&ob);
            let (l, aa2, ba2) = (lerp(la, lb), lerp(aa, ab), lerp(ba, bb));
            let c = (aa2 * aa2 + ba2 * ba2).sqrt();
            let h = if c > 1e-9 {
                ba2.atan2(aa2).to_degrees().rem_euclid(360.0)
            } else {
                0.0
            };
            Hsla::from(crate::colors::Oklch {
                l,
                c,
                h,
                alpha: lerp(oa.alpha, ob.alpha),
            })
        }
        GradientInterpolation::Srgb | GradientInterpolation::LinearRgb => {
            let linear = interpolation == GradientInterpolation::LinearRgb;
            let conv = |v: f32| {
                if linear {
                    if v <= 0.04045 {
                        v / 12.92
                    } else {
                        ((v + 0.055) / 1.055).powf(2.4)
                    }
                } else {
                    v
                }
            };
            let inv = |v: f32| {
                if linear {
                    if v <= 0.0031308 {
                        v * 12.92
                    } else {
                        1.055 * v.powf(1.0 / 2.4) - 0.055
                    }
                } else {
                    v
                }
            };
            let ca: gpui::Rgba = a.into();
            let cb: gpui::Rgba = b.into();
            // Premultiplied interpolation (transparent stops do
            // not tint mid-gradient colours).
            let pa = [
                conv(ca.r) * ca.a,
                conv(ca.g) * ca.a,
                conv(ca.b) * ca.a,
                ca.a,
            ];
            let pb = [
                conv(cb.r) * cb.a,
                conv(cb.g) * cb.a,
                conv(cb.b) * cb.a,
                cb.a,
            ];
            let o = [
                lerp(pa[0], pb[0]),
                lerp(pa[1], pb[1]),
                lerp(pa[2], pb[2]),
                lerp(pa[3], pb[3]),
            ];
            if o[3] > 0.0001 {
                Hsla::from(gpui::Rgba {
                    r: inv(o[0] / o[3]),
                    g: inv(o[1] / o[3]),
                    b: inv(o[2] / o[3]),
                    a: o[3],
                })
            } else {
                Hsla::from(gpui::Rgba {
                    r: 0.0,
                    g: 0.0,
                    b: 0.0,
                    a: 0.0,
                })
            }
        }
    }
}

impl AdvancedGradientConfig {
    /// New gradient with `shape` and no stops.
    #[must_use]
    pub const fn new(shape: GradientShape) -> AdvancedGradientConfig {
        AdvancedGradientConfig {
            shape,
            stops: [None; 8],
            repeating: false,
            interpolation: GradientInterpolation::Oklch,
            hue: HueInterpolation::Shorter,
        }
    }

    /// Two-stop linear convenience.
    #[must_use]
    pub const fn linear(
        angle_deg: f32,
        from: StyleColor,
        to: StyleColor,
    ) -> AdvancedGradientConfig {
        AdvancedGradientConfig::new(GradientShape::Linear { angle_deg })
            .stop(from, 0.0)
            .stop(to, 1.0)
    }

    /// Two-stop radial convenience.
    #[must_use]
    pub const fn radial(
        center: (f32, f32),
        radius: f32,
        from: StyleColor,
        to: StyleColor,
    ) -> AdvancedGradientConfig {
        AdvancedGradientConfig::new(GradientShape::Radial { center, radius })
            .stop(from, 0.0)
            .stop(to, 1.0)
    }

    /// Two-stop conic convenience.
    #[must_use]
    pub const fn conic(
        center: (f32, f32),
        start_angle_deg: f32,
        from: StyleColor,
        to: StyleColor,
    ) -> AdvancedGradientConfig {
        AdvancedGradientConfig::new(GradientShape::Conic {
            center,
            start_angle_deg,
        })
        .stop(from, 0.0)
        .stop(to, 1.0)
    }

    /// Append a colour stop (max 8).
    #[must_use]
    pub const fn stop(mut self, color: StyleColor, position: f32) -> AdvancedGradientConfig {
        let mut i = 0;
        while i < 8 {
            if self.stops[i].is_none() {
                self.stops[i] = Some(GradientStop::new(color, position));
                break;
            }
            i += 1;
        }
        self
    }

    /// Repeating behaviour.
    #[must_use]
    pub const fn repeating(mut self, repeating: bool) -> AdvancedGradientConfig {
        self.repeating = repeating;
        self
    }

    /// Interpolation colour space.
    #[must_use]
    pub const fn interpolation(mut self, mode: GradientInterpolation) -> AdvancedGradientConfig {
        self.interpolation = mode;
        self
    }

    /// Hue interpolation policy.
    #[must_use]
    pub const fn hue(mut self, policy: HueInterpolation) -> AdvancedGradientConfig {
        self.hue = policy;
        self
    }

    pub(crate) fn sorted_resolved_stops(&self, theme: &Theme) -> Vec<(Hsla, f32)> {
        let mut stops: Vec<(Hsla, f32)> = self
            .stops
            .iter()
            .flatten()
            .map(|s| (s.color.resolve(theme), sanitize(s.position).clamp(0.0, 1.0)))
            .collect();
        stops.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        stops
    }

    /// Cache key for the rasterized texture: resolved stops,
    /// shape parameters, and texture bucket size.
    #[must_use]
    pub fn cache_key(&self, theme: &Theme, bucket_w: u32, bucket_h: u32) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        bucket_w.hash(&mut hasher);
        bucket_h.hash(&mut hasher);
        self.repeating.hash(&mut hasher);
        (self.interpolation as u8).hash(&mut hasher);
        (self.hue as u8).hash(&mut hasher);
        match self.shape {
            GradientShape::Linear { angle_deg } => {
                0u8.hash(&mut hasher);
                angle_deg.to_bits().hash(&mut hasher);
            }
            GradientShape::Radial { center, radius } => {
                1u8.hash(&mut hasher);
                center.0.to_bits().hash(&mut hasher);
                center.1.to_bits().hash(&mut hasher);
                radius.to_bits().hash(&mut hasher);
            }
            GradientShape::Elliptical {
                center,
                radius_x,
                radius_y,
            } => {
                2u8.hash(&mut hasher);
                center.0.to_bits().hash(&mut hasher);
                center.1.to_bits().hash(&mut hasher);
                radius_x.to_bits().hash(&mut hasher);
                radius_y.to_bits().hash(&mut hasher);
            }
            GradientShape::Conic {
                center,
                start_angle_deg,
            } => {
                3u8.hash(&mut hasher);
                center.0.to_bits().hash(&mut hasher);
                center.1.to_bits().hash(&mut hasher);
                start_angle_deg.to_bits().hash(&mut hasher);
            }
        }
        for (color, position) in self.sorted_resolved_stops(theme) {
            color.h.to_bits().hash(&mut hasher);
            color.s.to_bits().hash(&mut hasher);
            color.l.to_bits().hash(&mut hasher);
            color.a.to_bits().hash(&mut hasher);
            position.to_bits().hash(&mut hasher);
        }
        hasher.finish()
    }

    fn sample_t(&self, u: f32, v: f32, width: f32, height: f32) -> f32 {
        let (cx, cy) = match self.shape {
            GradientShape::Linear { .. } => (0.5, 0.5),
            GradientShape::Radial { center, .. }
            | GradientShape::Elliptical { center, .. }
            | GradientShape::Conic { center, .. } => center,
        };
        match self.shape {
            GradientShape::Linear { angle_deg } => {
                let rad = sanitize(angle_deg).to_radians();
                let (dx, dy) = (rad.sin(), rad.cos()); // 0° = down, clockwise
                let proj_len = (width * dx).abs() + (height * dy).abs();
                if proj_len <= 0.0 {
                    return 0.5;
                }
                let x = u * width;
                let y = v * height;
                0.5 + ((x - width * 0.5) * dx + (y - height * 0.5) * dy) / proj_len
            }
            GradientShape::Radial { radius, .. } => {
                let dx = (u - cx) * width;
                let dy = (v - cy) * height;
                let dist = (dx * dx + dy * dy).sqrt();
                let r = sanitize(radius).max(0.001) * width.min(height).max(1.0);
                dist / r
            }
            GradientShape::Elliptical {
                radius_x, radius_y, ..
            } => {
                let nx = (u - cx) / sanitize(radius_x).max(0.001);
                let ny = (v - cy) / sanitize(radius_y).max(0.001);
                (nx * nx + ny * ny).sqrt()
            }
            GradientShape::Conic {
                start_angle_deg, ..
            } => {
                let dx = u - cx;
                let dy = v - cy;
                // Clockwise from top (CSS conic convention):
                // atan2(x, -y) is 0 at the top, 90 at the right.
                let from_top = dx.atan2(-dy).to_degrees().rem_euclid(360.0);
                (from_top - sanitize(start_angle_deg)).rem_euclid(360.0) / 360.0
            }
        }
    }

    fn color_at(&self, stops: &[(Hsla, f32)], t_raw: f32) -> Hsla {
        if stops.is_empty() {
            return Hsla::default();
        }
        if stops.len() == 1 {
            return stops[0].0;
        }
        let first = stops[0].1;
        let last = stops[stops.len() - 1].1;
        let t = if self.repeating && (last - first) > 0.0 {
            first + (t_raw - first).rem_euclid(last - first)
        } else {
            t_raw.clamp(first, last)
        };
        if t <= first {
            return stops[0].0;
        }
        for pair in stops.windows(2) {
            let (c0, p0) = pair[0];
            let (c1, p1) = pair[1];
            if t <= p1 || pair[1] == stops[stops.len() - 1] {
                let span = (p1 - p0).max(1e-6);
                let local = ((t - p0) / span).clamp(0.0, 1.0);
                return mix_gradient_color(c0, c1, local, self.interpolation, self.hue);
            }
        }
        stops[stops.len() - 1].0
    }

    /// Rasterize to top-down RGBA8 at `width`×`height` texels.
    #[must_use]
    pub fn rasterize_rgba(&self, theme: &Theme, width: u32, height: u32) -> Vec<u8> {
        let stops = self.sorted_resolved_stops(theme);
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let mut out = Vec::with_capacity((width as usize) * (height as usize) * 4);
        for y in 0..height.max(1) {
            for x in 0..width.max(1) {
                let u = (x as f32 + 0.5) / w;
                let v = (y as f32 + 0.5) / h;
                let t = self.sample_t(u, v, w, h);
                let color = self.color_at(&stops, t);
                out.extend_from_slice(&crate::rendering::hsla_to_rgba8(color));
            }
        }
        out
    }

    /// Rasterize + BMP-encode (the cached texture payload).
    #[must_use]
    pub fn rasterize_bmp(&self, theme: &Theme, width: u32, height: u32) -> Vec<u8> {
        let rgba = self.rasterize_rgba(theme, width, height);
        crate::rendering::encode_bmp_bgra(&rgba, width.max(1), height.max(1))
    }

    /// Reduced rendering for the `Styled` path (`apply_effect`),
    /// which cannot paint textures: a two-stop GPUI linear
    /// gradient between the first/last stops. The wrapper path
    /// (`EffectExt`) renders the full advanced gradient.
    #[must_use]
    pub fn to_linear_fallback(&self, theme: &Theme) -> Background {
        let stops = self.sorted_resolved_stops(theme);
        let (first, last) = match (stops.first(), stops.last()) {
            (Some(f), Some(l)) => (f.0, l.0),
            _ => (Hsla::default(), Hsla::default()),
        };
        let angle = match self.shape {
            GradientShape::Linear { angle_deg } => sanitize(angle_deg),
            GradientShape::Conic {
                start_angle_deg, ..
            } => sanitize(start_angle_deg),
            _ => 90.0,
        };
        linear_gradient(
            angle,
            linear_color_stop(first, 0.0),
            linear_color_stop(last, 1.0),
        )
    }
}

/// Bounded gradient mesh: a regular control-point grid (at
/// most 9x9) with per-point colours (real mesh interpolation,
/// not stacked radial gradients). Painting rasterizes only the
/// control colours through the bounded gradient-texture cache
/// and lets GPU texture filtering interpolate bilinearly
/// between them when the sprite stretches to the bounds.
/// Topology is static data; animated meshes rebuild the tiny
/// control texture through the cache (bounded by the rendering
/// config). Callers who need exact OKLCH CPU interpolation can
/// use [`Self::rasterize_rgba`] directly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GradientMeshConfig {
    /// Control-point columns (1..=9).
    pub cols: usize,
    /// Control-point rows (1..=9).
    pub rows: usize,
    /// Per-point colours, row-major (`cols * rows` used
    /// entries; `None` resolves transparent).
    pub colors: [Option<StyleColor>; 81],
}

impl GradientMeshConfig {
    /// New mesh with `cols` x `rows` control points (clamped
    /// 1..=9), all transparent until `point(..)` calls.
    #[must_use]
    pub fn new(cols: usize, rows: usize) -> GradientMeshConfig {
        let cols = cols.clamp(1, 9);
        let rows = rows.clamp(1, 9);
        GradientMeshConfig {
            cols,
            rows,
            colors: [None; 81],
        }
    }

    /// Set the colour at control point (`col`, `row`).
    #[must_use]
    pub fn point(mut self, col: usize, row: usize, color: StyleColor) -> GradientMeshConfig {
        if col < self.cols && row < self.rows {
            self.colors[row * self.cols + col] = Some(color);
        }
        self
    }

    fn resolved(&self, theme: &Theme, col: usize, row: usize) -> Hsla {
        self.colors
            .get(row * self.cols + col)
            .copied()
            .flatten()
            .map(|c| c.resolve(theme))
            .unwrap_or_default()
    }

    /// Cache key for the rasterized texture.
    #[must_use]
    pub fn cache_key(&self, theme: &Theme, bucket_w: u32, bucket_h: u32) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        bucket_w.hash(&mut hasher);
        bucket_h.hash(&mut hasher);
        self.cols.hash(&mut hasher);
        self.rows.hash(&mut hasher);
        for row in 0..self.rows {
            for col in 0..self.cols {
                let c = self.resolved(theme, col, row);
                c.h.to_bits().hash(&mut hasher);
                c.s.to_bits().hash(&mut hasher);
                c.l.to_bits().hash(&mut hasher);
                c.a.to_bits().hash(&mut hasher);
            }
        }
        hasher.finish()
    }

    /// Rasterize to top-down RGBA8 with per-cell bilinear
    /// interpolation in OKLCH (via `Hsla::interpolate`).
    #[must_use]
    pub fn rasterize_rgba(&self, theme: &Theme, width: u32, height: u32) -> Vec<u8> {
        use crate::motion::Interpolate;
        let w = width.max(1) as f32;
        let h = height.max(1) as f32;
        let mut out = Vec::with_capacity((width.max(1) as usize) * (height.max(1) as usize) * 4);
        for y in 0..height.max(1) {
            for x in 0..width.max(1) {
                let u = (x as f32 + 0.5) / w;
                let v = (y as f32 + 0.5) / h;
                let color = if self.cols == 1 && self.rows == 1 {
                    self.resolved(theme, 0, 0)
                } else {
                    let gx = (u * (self.cols.saturating_sub(1) as f32))
                        .clamp(0.0, self.cols.saturating_sub(1) as f32);
                    let gy = (v * (self.rows.saturating_sub(1) as f32))
                        .clamp(0.0, self.rows.saturating_sub(1) as f32);
                    let x0 = gx.floor() as usize;
                    let y0 = gy.floor() as usize;
                    let x1 = (x0 + 1).min(self.cols - 1);
                    let y1 = (y0 + 1).min(self.rows - 1);
                    let fx = gx - x0 as f32;
                    let fy = gy - y0 as f32;
                    let top = self
                        .resolved(theme, x0, y0)
                        .interpolate(self.resolved(theme, x1, y0), fx);
                    let bottom = self
                        .resolved(theme, x0, y1)
                        .interpolate(self.resolved(theme, x1, y1), fx);
                    top.interpolate(bottom, fy)
                };
                out.extend_from_slice(&crate::rendering::hsla_to_rgba8(color));
            }
        }
        out
    }

    /// Rasterize + BMP-encode (the cached texture payload).
    #[must_use]
    pub fn rasterize_bmp(&self, theme: &Theme, width: u32, height: u32) -> Vec<u8> {
        let rgba = self.rasterize_rgba(theme, width, height);
        crate::rendering::encode_bmp_bgra(&rgba, width.max(1), height.max(1))
    }
}
