//! Visual Effects Engine: shared gradients, layered shadows,
//! glass/glow compositions, transforms, and colour filters for
//! every PlainUI component and raw GPUI element.
//!
//! Capability truth (vendored GPUI 0.2.2 + PlainUI fx patch):
//! **real everywhere** — linear gradients (two-stop `Background`),
//! advanced gradient textures, box shadows, opacity, paint
//! translation, borders/radii. **Real where `Window::fx_supported()`**
//! (DirectX/Blade): subtree scale/rotation/skew, content blur,
//! backdrop blur, colour filters — all via capture-and-composite
//! through the fx shader. **Skipped + reported** elsewhere
//! (Metal/test): those parts degrade to the translucent/identity
//! composition, never a fake look-alike. "Glass" is frosted where
//! supported and a documented translucent composition where not;
//! "glow" is layered same-colour shadows. See
//! `.dev/docs/RENDERING_CAPABILITIES.md`.
//!
//! Precedence: [`EffectConfig`] values compose field-wise
//! ([`EffectConfig::merged`]); explicit builders win over
//! component-config effects, which win over TOML
//! `[components.*]` defaults, which win over the built-in
//! defaults (none). Disabled/loading components: effects are
//! surface data — components that skip motion while disabled
//! (Button) also skip their configured effect wrapper.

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
fn mix_gradient_color(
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

    fn sorted_resolved_stops(&self, theme: &Theme) -> Vec<(Hsla, f32)> {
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

/// One box shadow (static data). `level` (when set) resolves
/// through the theme's shadow tokens using `color`; explicit
/// geometry fields win when the level is `None`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowConfig {
    /// Theme shadow-token level (`None` = explicit geometry).
    pub level: Option<ShadowLevel>,
    /// Shadow colour (theme shadow role when `None` at resolve
    /// via the caller's theme — see [`ShadowConfig::resolve`]).
    pub color: Option<StyleColor>,
    /// Horizontal offset (logical px, may be negative).
    pub offset_x: f32,
    /// Vertical offset (logical px, may be negative).
    pub offset_y: f32,
    /// Blur radius (logical px, >= 0).
    pub blur: f32,
    /// Spread radius (logical px, may be negative).
    pub spread: f32,
}

impl ShadowConfig {
    /// Empty explicit shadow (0 blur = hard shadow).
    pub const fn new() -> ShadowConfig {
        ShadowConfig {
            level: None,
            color: None,
            offset_x: 0.0,
            offset_y: 0.0,
            blur: 0.0,
            spread: 0.0,
        }
    }

    /// Elevation shadow from a theme token level.
    #[must_use]
    pub const fn elevation(level: ShadowLevel) -> ShadowConfig {
        ShadowConfig {
            level: Some(level),
            ..ShadowConfig::new()
        }
    }

    /// Shadow colour.
    #[must_use]
    pub const fn color(mut self, color: StyleColor) -> ShadowConfig {
        self.color = Some(color);
        self
    }

    /// Offset (logical px).
    #[must_use]
    pub const fn offset(mut self, x: f32, y: f32) -> ShadowConfig {
        self.offset_x = x;
        self.offset_y = y;
        self
    }

    /// Blur radius (logical px).
    #[must_use]
    pub const fn blur(mut self, value: f32) -> ShadowConfig {
        self.blur = value;
        self
    }

    /// Spread radius (logical px).
    #[must_use]
    pub const fn spread(mut self, value: f32) -> ShadowConfig {
        self.spread = value;
        self
    }

    /// Resolve against `theme` (level shadows come from the
    /// theme tokens; explicit shadows use the supplied geometry
    /// and the theme shadow colour unless `color` is set).
    #[must_use]
    pub fn resolve(self, theme: &Theme) -> Vec<BoxShadow> {
        let color = self.color.map_or(theme.colors.shadow, |c| c.resolve(theme));
        if let Some(level) = self.level {
            let mut shadows = theme.tokens.shadow(level, color);
            for shadow in &mut shadows {
                if sanitize(self.offset_x) != 0.0 {
                    shadow.offset.x = px(sanitize(self.offset_x));
                }
                if sanitize(self.offset_y) != 0.0 {
                    shadow.offset.y = px(sanitize(self.offset_y));
                }
            }
            return shadows;
        }
        vec![BoxShadow {
            color,
            offset: point(px(sanitize(self.offset_x)), px(sanitize(self.offset_y))),
            blur_radius: px(sanitize(self.blur).max(0.0)),
            spread_radius: px(sanitize(self.spread)),
        }]
    }
}

/// Transform intent. Translation and opacity are rendered;
/// scale/rotation are computed and reported but **not**
/// rendered (GPUI 0.2.2 has no public transform API) — see
/// [`EffectCapabilities`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformConfig {
    /// Translate X (logical px, rendered as paint offset).
    pub translate_x: f32,
    /// Translate Y (logical px, rendered as paint offset).
    pub translate_y: f32,
    /// Scale (computed only — capability-gated).
    pub scale: f32,
    /// Rotation (degrees, computed only — capability-gated).
    pub rotate_deg: f32,
    /// Skew X (degrees, computed only — capability-gated).
    pub skew_x_deg: f32,
    /// Skew Y (degrees, computed only — capability-gated).
    pub skew_y_deg: f32,
    /// Opacity multiplier (rendered).
    pub opacity: f32,
}

impl Default for TransformConfig {
    fn default() -> TransformConfig {
        TransformConfig {
            translate_x: 0.0,
            translate_y: 0.0,
            scale: 1.0,
            rotate_deg: 0.0,
            skew_x_deg: 0.0,
            skew_y_deg: 0.0,
            opacity: 1.0,
        }
    }
}

impl TransformConfig {
    /// New identity transform.
    pub const fn new() -> TransformConfig {
        TransformConfig {
            translate_x: 0.0,
            translate_y: 0.0,
            scale: 1.0,
            rotate_deg: 0.0,
            skew_x_deg: 0.0,
            skew_y_deg: 0.0,
            opacity: 1.0,
        }
    }

    /// Translation (logical px).
    #[must_use]
    pub const fn translate(mut self, x: f32, y: f32) -> TransformConfig {
        self.translate_x = x;
        self.translate_y = y;
        self
    }

    /// Translate X only (logical px).
    #[must_use]
    pub const fn translate_x(mut self, x: f32) -> TransformConfig {
        self.translate_x = x;
        self
    }

    /// Translate Y only (logical px).
    #[must_use]
    pub const fn translate_y(mut self, y: f32) -> TransformConfig {
        self.translate_y = y;
        self
    }

    /// Skew (degrees; computed only — capability-gated).
    #[must_use]
    pub const fn skew(mut self, shear_x_deg: f32, shear_y_deg: f32) -> TransformConfig {
        self.skew_x_deg = shear_x_deg;
        self.skew_y_deg = shear_y_deg;
        self
    }

    /// Scale (capability-gated: stored/computed, not rendered).
    #[must_use]
    pub const fn scale(mut self, value: f32) -> TransformConfig {
        self.scale = value;
        self
    }

    /// Rotation in degrees (capability-gated).
    #[must_use]
    pub const fn rotate(mut self, degrees: f32) -> TransformConfig {
        self.rotate_deg = degrees;
        self
    }

    /// Opacity multiplier.
    #[must_use]
    pub const fn opacity(mut self, value: f32) -> TransformConfig {
        self.opacity = value;
        self
    }

    /// Whether this is the identity transform.
    #[must_use]
    pub fn is_identity(self) -> bool {
        self.translate_x == 0.0
            && self.translate_y == 0.0
            && self.scale == 1.0
            && self.rotate_deg == 0.0
            && self.skew_x_deg == 0.0
            && self.skew_y_deg == 0.0
            && self.opacity == 1.0
    }

    /// The rendered translation (logical px).
    #[must_use]
    pub fn offset(self) -> (f32, f32) {
        (sanitize(self.translate_x), sanitize(self.translate_y))
    }

    /// Full affine matrix (`T ∘ R ∘ Skew ∘ S`, optionally rebased
    /// around `origin`). Translation/opacity render today;
    /// scale/rotate/skew parts are computed for hit-testing and
    /// reporting (GPUI 0.2.2 has no subtree transform stack).
    #[must_use]
    pub fn to_matrix(self, origin: Option<Point<Pixels>>) -> crate::rendering::Transform2D {
        use crate::rendering::Transform2D;
        let matrix =
            Transform2D::translation(sanitize(self.translate_x), sanitize(self.translate_y))
                .compose(Transform2D::rotate_degrees(sanitize(self.rotate_deg)))
                .compose(Transform2D::skew(
                    sanitize(self.skew_x_deg),
                    sanitize(self.skew_y_deg),
                ))
                .compose(Transform2D::scale(
                    sanitize(self.scale),
                    sanitize(self.scale),
                ));
        match origin {
            Some(origin) => matrix.with_origin(origin),
            None => matrix,
        }
    }
}

/// Colour-filter intent, applied as a real GPU colour matrix by
/// the fx composite pass (vendored GPUI patch) when the renderer
/// supports fx capture; on unsupported platforms it is skipped
/// and reported by `EffectCapabilities`. Application order is
/// deterministic: brightness → contrast → saturate → grayscale →
/// sepia → invert → hue-rotate → tint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ColorFilterConfig {
    /// Brightness multiplier (1 = identity).
    pub brightness: f32,
    /// Contrast multiplier (1 = identity).
    pub contrast: f32,
    /// Saturation multiplier (1 = identity).
    pub saturate: f32,
    /// Grayscale amount (0 = none, 1 = full).
    pub grayscale: f32,
    /// Sepia amount (0 = none, 1 = full).
    pub sepia: f32,
    /// Hue rotation in degrees.
    pub hue_rotate_deg: f32,
    /// Invert amount (0 = none, 1 = full).
    pub invert: f32,
    /// Tint colour; its alpha is the mix strength (0 = none).
    pub tint: Option<StyleColor>,
}

impl Default for ColorFilterConfig {
    fn default() -> ColorFilterConfig {
        ColorFilterConfig {
            brightness: 1.0,
            contrast: 1.0,
            saturate: 1.0,
            grayscale: 0.0,
            sepia: 0.0,
            hue_rotate_deg: 0.0,
            invert: 0.0,
            tint: None,
        }
    }
}

type Mat4 = [[f32; 4]; 4];

fn mat4_mul(a: Mat4, b: Mat4) -> Mat4 {
    // Row-major product a * b (apply b first, then a).
    let mut out = [[0.0f32; 4]; 4];
    for i in 0..4 {
        for j in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a[i][k] * b[k][j];
            }
            out[i][j] = sum;
        }
    }
    out
}

const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

impl ColorFilterConfig {
    /// New identity filter.
    pub const fn new() -> ColorFilterConfig {
        ColorFilterConfig {
            brightness: 1.0,
            contrast: 1.0,
            saturate: 1.0,
            grayscale: 0.0,
            sepia: 0.0,
            hue_rotate_deg: 0.0,
            invert: 0.0,
            tint: None,
        }
    }

    /// Brightness multiplier.
    #[must_use]
    pub const fn brightness(mut self, value: f32) -> ColorFilterConfig {
        self.brightness = value;
        self
    }

    /// Contrast multiplier.
    #[must_use]
    pub const fn contrast(mut self, value: f32) -> ColorFilterConfig {
        self.contrast = value;
        self
    }

    /// Saturation multiplier.
    #[must_use]
    pub const fn saturate(mut self, value: f32) -> ColorFilterConfig {
        self.saturate = value;
        self
    }

    /// Grayscale amount (0..1).
    #[must_use]
    pub const fn grayscale(mut self, value: f32) -> ColorFilterConfig {
        self.grayscale = value;
        self
    }

    /// Sepia amount (0..1).
    #[must_use]
    pub const fn sepia(mut self, value: f32) -> ColorFilterConfig {
        self.sepia = value;
        self
    }

    /// Hue rotation (degrees).
    #[must_use]
    pub const fn hue_rotate(mut self, degrees: f32) -> ColorFilterConfig {
        self.hue_rotate_deg = degrees;
        self
    }

    /// Invert amount (0..1).
    #[must_use]
    pub const fn invert(mut self, value: f32) -> ColorFilterConfig {
        self.invert = value;
        self
    }

    /// Tint colour (alpha = mix strength).
    #[must_use]
    pub const fn tint(mut self, color: StyleColor) -> ColorFilterConfig {
        self.tint = Some(color);
        self
    }

    /// Whether this filter is the identity (no-op).
    #[must_use]
    pub fn is_identity(self) -> bool {
        self.brightness == 1.0
            && self.contrast == 1.0
            && self.saturate == 1.0
            && self.grayscale == 0.0
            && self.sepia == 0.0
            && self.hue_rotate_deg == 0.0
            && self.invert == 0.0
            && self.tint.is_none()
    }

    /// Compose into a row-major 4x4 colour matrix (applied to
    /// straight-alpha RGBA by the fx shader), resolved against
    /// `theme` for the tint colour.
    #[must_use]
    pub fn to_matrix(self, theme: &Theme) -> Mat4 {
        let mut m = MAT4_IDENTITY;
        let mut apply = |step: Mat4| {
            m = mat4_mul(step, m);
        };
        // Brightness (multiplier).
        let b = sanitize(self.brightness);
        apply([
            [b, 0.0, 0.0, 0.0],
            [0.0, b, 0.0, 0.0],
            [0.0, 0.0, b, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        // Contrast around 0.5.
        let c = sanitize(self.contrast);
        let off = (1.0 - c) * 0.5;
        apply([
            [c, 0.0, 0.0, off],
            [0.0, c, 0.0, off],
            [0.0, 0.0, c, off],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        // Saturate (SVG feColorMatrix saturate).
        let s = sanitize(self.saturate);
        apply([
            [0.213 + 0.787 * s, 0.715 - 0.715 * s, 0.072 - 0.072 * s, 0.0],
            [0.213 - 0.213 * s, 0.715 + 0.285 * s, 0.072 - 0.072 * s, 0.0],
            [0.213 - 0.213 * s, 0.715 - 0.715 * s, 0.072 + 0.928 * s, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        // Grayscale: lerp identity -> luminance grey.
        let g = sanitize(self.grayscale).clamp(0.0, 1.0);
        if g > 0.0 {
            let gray: Mat4 = [
                [0.2126, 0.7152, 0.0722, 0.0],
                [0.2126, 0.7152, 0.0722, 0.0],
                [0.2126, 0.7152, 0.0722, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ];
            let mut mixed = MAT4_IDENTITY;
            for i in 0..4 {
                for j in 0..4 {
                    mixed[i][j] = MAT4_IDENTITY[i][j] * (1.0 - g) + gray[i][j] * g;
                }
            }
            apply(mixed);
        }
        // Sepia: lerp identity -> sepia matrix.
        let sep = sanitize(self.sepia).clamp(0.0, 1.0);
        if sep > 0.0 {
            let sepia: Mat4 = [
                [0.393, 0.769, 0.189, 0.0],
                [0.349, 0.686, 0.168, 0.0],
                [0.272, 0.534, 0.131, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ];
            let mut mixed = MAT4_IDENTITY;
            for i in 0..4 {
                for j in 0..4 {
                    mixed[i][j] = MAT4_IDENTITY[i][j] * (1.0 - sep) + sepia[i][j] * sep;
                }
            }
            apply(mixed);
        }
        // Invert.
        let inv = sanitize(self.invert).clamp(0.0, 1.0);
        if inv > 0.0 {
            let k = 1.0 - 2.0 * inv;
            apply([
                [k, 0.0, 0.0, inv],
                [0.0, k, 0.0, inv],
                [0.0, 0.0, k, inv],
                [0.0, 0.0, 0.0, 1.0],
            ]);
        }
        // Hue rotation (luma-preserving approximation matrix).
        let theta = sanitize(self.hue_rotate_deg).to_radians();
        if theta.abs() > 1e-6 {
            let (cos_t, sin_t) = (theta.cos(), theta.sin());
            apply([
                [
                    0.213 + cos_t * 0.787 - sin_t * 0.213,
                    0.715 - cos_t * 0.715 - sin_t * 0.715,
                    0.072 - cos_t * 0.072 + sin_t * 0.928,
                    0.0,
                ],
                [
                    0.213 - cos_t * 0.213 + sin_t * 0.143,
                    0.715 + cos_t * 0.285 + sin_t * 0.140,
                    0.072 - cos_t * 0.072 - sin_t * 0.283,
                    0.0,
                ],
                [
                    0.213 - cos_t * 0.213 - sin_t * 0.787,
                    0.715 - cos_t * 0.715 + sin_t * 0.715,
                    0.072 + cos_t * 0.928 + sin_t * 0.072,
                    0.0,
                ],
                [0.0, 0.0, 0.0, 1.0],
            ]);
        }
        // Tint: mix rgb toward tint colour by its alpha.
        if let Some(tint) = self.tint {
            let resolved: gpui::Rgba = tint.resolve(theme).into();
            let strength = sanitize(resolved.a).clamp(0.0, 1.0);
            let keep = 1.0 - strength;
            apply([
                [keep, 0.0, 0.0, resolved.r * strength],
                [0.0, keep, 0.0, resolved.g * strength],
                [0.0, 0.0, keep, resolved.b * strength],
                [0.0, 0.0, 0.0, 1.0],
            ]);
        }
        m
    }
}

/// What the pinned GPUI 0.2.2 public API can actually render.
/// Query before applying an effect that needs a missing
/// capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EffectCapabilities {
    /// Two-stop linear gradients.
    pub linear_gradient: bool,
    /// Multiple box shadows.
    pub multiple_shadows: bool,
    /// Opacity.
    pub opacity: bool,
    /// Paint translation.
    pub translate: bool,
    /// Scale transform (not in GPUI 0.2.2 public API).
    pub scale: bool,
    /// Rotation transform (not in GPUI 0.2.2 public API).
    pub rotate: bool,
    /// Blur (not in GPUI 0.2.2 public API).
    pub blur: bool,
    /// Backdrop blur (not in GPUI 0.2.2 public API).
    pub backdrop_blur: bool,
    /// Radial gradients (not in GPUI 0.2.2 public API).
    pub radial_gradient: bool,
    /// Colour filters (not in GPUI 0.2.2 public API).
    pub color_filter: bool,
}

impl EffectCapabilities {
    /// Capabilities of the pinned GPUI 0.2.2 public API.
    #[must_use]
    pub const fn current() -> EffectCapabilities {
        EffectCapabilities {
            linear_gradient: true,
            multiple_shadows: true,
            opacity: true,
            translate: true,
            scale: false,
            rotate: false,
            blur: false,
            backdrop_blur: false,
            radial_gradient: false,
            color_filter: false,
        }
    }

    /// Whether every part of `transform` can be rendered.
    #[must_use]
    pub fn supports_transform(self, transform: TransformConfig) -> bool {
        (transform.scale == 1.0 || self.scale) && (transform.rotate_deg == 0.0 || self.rotate)
    }

    /// Whether `filter` can be rendered (only identity today).
    #[must_use]
    pub fn supports_filter(self, filter: ColorFilterConfig) -> bool {
        filter.is_identity() || self.color_filter
    }

    /// Window-aware capabilities: blur/backdrop-blur/colour-filter
    /// follow the window renderer's fx support (vendored GPUI
    /// DirectX/Blade capture composite).
    #[must_use]
    pub fn for_window(window: &Window) -> EffectCapabilities {
        let mut caps = Self::current();
        if window.fx_supported() {
            caps.blur = true;
            caps.backdrop_blur = true;
            caps.color_filter = true;
        }
        caps
    }
}

/// Blur algorithm quality (real GPU behaviour differs per mode):
/// `Low` = 5-tap cross, `Medium` = 13-tap gaussian cross,
/// `High` = separable two-pass gaussian (ping-pong textures),
/// `Auto` = radius-based selection (≤4px low, ≤16px medium, else high).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BlurQuality {
    /// Radius-based selection.
    #[default]
    Auto,
    /// Cheap 5-tap cross.
    Low,
    /// 13-tap gaussian cross.
    Medium,
    /// Separable two-pass gaussian (best quality/cost for large radii).
    High,
}

impl BlurQuality {
    /// Resolve to a GPU blur mode: 0 low, 1 medium, 2 high.
    #[must_use]
    pub fn resolved(self, radius_px: f32) -> u32 {
        let r = sanitize(radius_px).max(0.0);
        match self {
            BlurQuality::Low => 0,
            BlurQuality::Medium => 1,
            BlurQuality::High => 2,
            BlurQuality::Auto => {
                if r <= 4.0 {
                    0
                } else if r <= 16.0 {
                    1
                } else {
                    2
                }
            }
        }
    }

    /// Parse a config name (`auto|low|medium|high`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<BlurQuality> {
        Some(match name.trim().to_lowercase().as_str() {
            "auto" => BlurQuality::Auto,
            "low" => BlurQuality::Low,
            "medium" => BlurQuality::Medium,
            "high" => BlurQuality::High,
            _ => return None,
        })
    }
}

/// Inner shadow / inner glow parameters (SDF-based, applied in
/// the fx composite shader over the captured content).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InnerShadowConfig {
    /// Shadow/glow colour (straight alpha).
    pub color: StyleColor,
    /// Falloff distance in logical px.
    pub blur: f32,
    /// Offset (logical px); shifts the falloff (shadow only
    /// meaningful directionally, glow uses magnitude via shift).
    pub offset_x: f32,
    /// Offset Y (logical px).
    pub offset_y: f32,
    /// Strength 0..=1 (clamped at resolve).
    pub intensity: f32,
}

impl InnerShadowConfig {
    /// New inner effect.
    #[must_use]
    pub const fn new(color: StyleColor) -> InnerShadowConfig {
        InnerShadowConfig {
            color,
            blur: 8.0,
            offset_x: 0.0,
            offset_y: 2.0,
            intensity: 1.0,
        }
    }

    /// Falloff distance (logical px).
    #[must_use]
    pub const fn blur(mut self, value: f32) -> InnerShadowConfig {
        self.blur = value;
        self
    }

    /// Offset (logical px).
    #[must_use]
    pub const fn offset(mut self, x: f32, y: f32) -> InnerShadowConfig {
        self.offset_x = x;
        self.offset_y = y;
        self
    }

    /// Strength (0..=1).
    #[must_use]
    pub const fn intensity(mut self, value: f32) -> InnerShadowConfig {
        self.intensity = value;
        self
    }
}

/// CSS blend mode for captured-group compositing (applied
/// in the fx composite pass against the already-painted
/// backdrop; code 0 = normal). Supported on the DirectX fx
/// path; elsewhere the composite falls back to normal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BlendMode {
    /// Normal source-over compositing (default).
    #[default]
    Normal,
    /// Multiply.
    Multiply,
    /// Screen.
    Screen,
    /// Overlay.
    Overlay,
    /// Darken.
    Darken,
    /// Lighten.
    Lighten,
    /// Color dodge.
    ColorDodge,
    /// Color burn.
    ColorBurn,
    /// Hard light.
    HardLight,
    /// Soft light.
    SoftLight,
    /// Difference.
    Difference,
    /// Exclusion.
    Exclusion,
    /// Hue.
    Hue,
    /// Saturation.
    Saturation,
    /// Color.
    Color,
    /// Luminosity.
    Luminosity,
    /// Plus (additive, saturating).
    Plus,
}

impl BlendMode {
    /// Vendor blend code (0 = normal; see `fx_quad_fragment`).
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            BlendMode::Normal => 0,
            BlendMode::Multiply => 1,
            BlendMode::Screen => 2,
            BlendMode::Overlay => 3,
            BlendMode::Darken => 4,
            BlendMode::Lighten => 5,
            BlendMode::ColorDodge => 6,
            BlendMode::ColorBurn => 7,
            BlendMode::HardLight => 8,
            BlendMode::SoftLight => 9,
            BlendMode::Difference => 10,
            BlendMode::Exclusion => 11,
            BlendMode::Hue => 12,
            BlendMode::Saturation => 13,
            BlendMode::Color => 14,
            BlendMode::Luminosity => 15,
            BlendMode::Plus => 16,
        }
    }

    /// Parse a TOML/config name (`normal`, `multiply`, ...).
    #[must_use]
    pub fn from_name(name: &str) -> Option<BlendMode> {
        Some(
            match name.trim().to_lowercase().replace('-', "_").as_str() {
                "normal" => BlendMode::Normal,
                "multiply" => BlendMode::Multiply,
                "screen" => BlendMode::Screen,
                "overlay" => BlendMode::Overlay,
                "darken" => BlendMode::Darken,
                "lighten" => BlendMode::Lighten,
                "color_dodge" | "color-dodge" | "dodge" => BlendMode::ColorDodge,
                "color_burn" | "color-burn" | "burn" => BlendMode::ColorBurn,
                "hard_light" | "hard-light" => BlendMode::HardLight,
                "soft_light" | "soft-light" => BlendMode::SoftLight,
                "difference" => BlendMode::Difference,
                "exclusion" => BlendMode::Exclusion,
                "hue" => BlendMode::Hue,
                "saturation" => BlendMode::Saturation,
                "color" => BlendMode::Color,
                "luminosity" => BlendMode::Luminosity,
                "plus" | "add" | "additive" => BlendMode::Plus,
                _ => return None,
            },
        )
    }
}

/// Reusable surface-effect stack (static data, `Copy` friendly:
/// shadow capacity is 16 layers — each layer is one shadow
/// primitive draw in GPUI's scene, and resolve truncates to the
/// configurable `RenderingConfig::max_shadow_layers` budget).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectConfig {
    /// Advanced gradient texture background (wins over
    /// `gradient`/`background` on the wrapper path).
    pub advanced_gradient: Option<AdvancedGradientConfig>,
    /// Gradient-mesh texture background (wins over
    /// `advanced_gradient` on the wrapper path).
    pub mesh_gradient: Option<GradientMeshConfig>,
    /// Linear gradient background (wins over `background`).
    pub gradient: Option<GradientConfig>,
    /// Solid background colour.
    pub background: Option<StyleColor>,
    /// Shadow layers (capacity 16; resolve truncates to the
    /// configurable `RenderingConfig::max_shadow_layers` budget).
    pub shadows: [Option<ShadowConfig>; 16],
    /// Content blur radius (logical px). Applied through the
    /// fx capture/composite pass where the platform renderer
    /// supports it; skipped (never faked) elsewhere.
    pub blur: Option<f32>,
    /// Backdrop blur radius (logical px). Applied through the
    /// fx backdrop pass where supported; skipped elsewhere.
    pub backdrop_blur: Option<f32>,
    /// Colour filter applied by the fx composite pass
    /// (capability-gated like blur on the `Styled` path).
    pub color_filter: Option<ColorFilterConfig>,
    /// Blur quality (defaults to the rendering config default).
    pub blur_quality: Option<BlurQuality>,
    /// Inner shadow (SDF falloff inside the element bounds).
    pub inner_shadow: Option<InnerShadowConfig>,
    /// Inner glow (SDF falloff additively tinted inside bounds).
    /// If both inner shadow and glow are set, shadow wins (v1
    /// single-inner-effect shader contract).
    pub inner_glow: Option<InnerShadowConfig>,
    /// User custom fragment shader (DirectX; see `crate::shaders`).
    /// When supported it replaces the fx composite shader for both
    /// captured content and backdrop paths.
    pub custom_shader: Option<crate::shaders::ShaderConfig>,
    /// User texture bound at `t_user`/`s_user` for the custom
    /// shader (requires `custom_shader`; validated by
    /// [`Self::validate_shader_resources`]).
    pub shader_texture: Option<crate::shaders::ShaderTextureBinding>,
    /// Extra shader textures at `t3`/`s2` and `t4`/`s3`
    /// (requires `custom_shader`; per-slot later-wins merge).
    pub shader_textures_extra: [Option<crate::shaders::ShaderTextureBinding>; 2],
    /// Alpha mask applied in the fx composite (texture/procedural
    /// gradient sources; ignored where custom shaders are
    /// unsupported). A user `custom_shader` takes precedence.
    pub mask: Option<crate::shaders::MaskConfig>,
    /// Group blend mode for the capture composite (applied
    /// against the already-painted backdrop in paint order).
    pub blend_mode: Option<BlendMode>,
    /// Force an isolated offscreen group even when no other
    /// effect is set (group opacity/blend boundary; child
    /// effects cannot sample outside it).
    pub isolate: bool,
    /// Opacity multiplier (0..1, clamped at resolve).
    pub opacity: Option<f32>,
    /// Uniform corner radius (logical px).
    pub radius: Option<f32>,
    /// Border colour.
    pub border_color: Option<StyleColor>,
    /// Border width (logical px, uniform).
    pub border_width: Option<f32>,
    /// Per-edge border width overrides (logical px); each edge
    /// set here wins over `border_width` for that edge in both
    /// the `Styled` and wrapper paint paths.
    pub border_width_top: Option<f32>,
    /// Right per-edge border width override (see
    /// `border_width_top`).
    pub border_width_right: Option<f32>,
    /// Bottom per-edge border width override (see
    /// `border_width_top`).
    pub border_width_bottom: Option<f32>,
    /// Left per-edge border width override (see
    /// `border_width_top`).
    pub border_width_left: Option<f32>,
    /// Paint translation (logical px).
    pub translate_x: f32,
    /// Paint translation (logical px).
    pub translate_y: f32,
}

impl Default for EffectConfig {
    fn default() -> EffectConfig {
        EffectConfig::new()
    }
}

impl EffectConfig {
    /// Empty effect (no visual change).
    pub const fn new() -> EffectConfig {
        EffectConfig {
            advanced_gradient: None,
            mesh_gradient: None,
            gradient: None,
            background: None,
            shadows: [None; 16],
            blur: None,
            backdrop_blur: None,
            color_filter: None,
            blur_quality: None,
            inner_shadow: None,
            inner_glow: None,
            custom_shader: None,
            shader_texture: None,
            shader_textures_extra: [None, None],
            mask: None,
            blend_mode: None,
            isolate: false,
            opacity: None,
            radius: None,
            border_color: None,
            border_width: None,
            border_width_top: None,
            border_width_right: None,
            border_width_bottom: None,
            border_width_left: None,
            translate_x: 0.0,
            translate_y: 0.0,
        }
    }

    /// Gradient-mesh background.
    #[must_use]
    pub fn mesh_gradient(mut self, mesh: GradientMeshConfig) -> EffectConfig {
        self.mesh_gradient = Some(mesh);
        self
    }

    /// Advanced (multi-stop/radial/elliptical/conic) gradient
    /// texture background.
    #[must_use]
    pub const fn advanced_gradient(mut self, gradient: AdvancedGradientConfig) -> EffectConfig {
        self.advanced_gradient = Some(gradient);
        self
    }

    /// Linear gradient background.
    #[must_use]
    pub const fn gradient(mut self, gradient: GradientConfig) -> EffectConfig {
        self.gradient = Some(gradient);
        self
    }

    /// Content blur radius (logical px). **Capability-gated**:
    /// reported by `EffectCapabilities`/`RendererCapabilities`,
    /// not rendered on GPUI 0.2.2 (no subtree snapshot path).
    #[must_use]
    pub const fn blur(mut self, radius_px: f32) -> EffectConfig {
        self.blur = Some(radius_px);
        self
    }

    /// Backdrop blur radius (logical px). **Capability-gated**
    /// (no scene readback in GPUI 0.2.2).
    #[must_use]
    pub const fn backdrop_blur(mut self, radius_px: f32) -> EffectConfig {
        self.backdrop_blur = Some(radius_px);
        self
    }

    /// Colour filter (real GPU colour matrix via the fx
    /// composite pass where supported; skipped elsewhere).
    #[must_use]
    pub const fn color_filter(mut self, filter: ColorFilterConfig) -> EffectConfig {
        self.color_filter = Some(filter);
        self
    }

    /// Blur quality override.
    #[must_use]
    pub const fn blur_quality(mut self, quality: BlurQuality) -> EffectConfig {
        self.blur_quality = Some(quality);
        self
    }

    /// Inner shadow.
    #[must_use]
    pub const fn inner_shadow(mut self, shadow: InnerShadowConfig) -> EffectConfig {
        self.inner_shadow = Some(shadow);
        self
    }

    /// Inner glow (applies when no inner shadow is set).
    #[must_use]
    pub const fn inner_glow(mut self, glow: InnerShadowConfig) -> EffectConfig {
        self.inner_glow = Some(glow);
        self
    }

    /// User custom fragment shader (DirectX only; skipped elsewhere).
    #[must_use]
    pub const fn custom_shader(mut self, shader: crate::shaders::ShaderConfig) -> EffectConfig {
        self.custom_shader = Some(shader);
        self
    }

    /// User texture for the custom shader (`t_user`/`s_user`).
    #[must_use]
    pub fn custom_shader_texture(
        mut self,
        texture: crate::shaders::ShaderTextureBinding,
    ) -> EffectConfig {
        self.shader_texture = Some(texture);
        self
    }

    /// Alpha mask for the fx composite pass.
    #[must_use]
    pub const fn mask(mut self, mask: crate::shaders::MaskConfig) -> EffectConfig {
        self.mask = Some(mask);
        self
    }

    /// Group blend mode for the capture composite.
    #[must_use]
    pub const fn blend_mode(mut self, mode: BlendMode) -> EffectConfig {
        self.blend_mode = Some(mode);
        self
    }

    /// Force isolated-group capture (see `isolate` field).
    #[must_use]
    pub const fn isolate(mut self, isolate: bool) -> EffectConfig {
        self.isolate = isolate;
        self
    }

    /// Bind extra shader textures (`t3`/`s2`, `t4`/`s3`).
    #[must_use]
    pub const fn custom_shader_textures_extra(
        mut self,
        extra: [Option<crate::shaders::ShaderTextureBinding>; 2],
    ) -> EffectConfig {
        self.shader_textures_extra = extra;
        self
    }

    /// Validate the custom-shader resources of this config:
    /// static shader checks + texture budget checks against a
    /// window (compile diagnostics included).
    pub fn validate_shader_resources(
        &self,
        window: &gpui::Window,
    ) -> Result<(), crate::shaders::ShaderError> {
        if let Some(mask) = &self.mask {
            if let crate::shaders::MaskSource::Texture(binding) = mask.source {
                binding.validate()?;
            }
        }
        let has_extra = self.shader_textures_extra.iter().any(Option::is_some);
        match (&self.custom_shader, &self.shader_texture) {
            (None, Some(_)) => Err(crate::shaders::ShaderError::TextureWithoutShader),
            (Some(shader), Some(texture)) => {
                shader.validate_with(window)?;
                texture.validate()
            }
            (Some(shader), None) => shader.validate_with(window),
            (None, None) => {
                if has_extra {
                    Err(crate::shaders::ShaderError::TextureWithoutShader)
                } else {
                    Ok(())
                }
            }
        }
    }

    /// Named custom shader from the active config (`[shaders.<name>]`,
    /// resolved at call time; unknown names leave it unset).
    #[must_use]
    pub fn custom_shader_preset(mut self, name: &str) -> EffectConfig {
        if let Some(shader) = crate::config::current().shader_named(name) {
            self.custom_shader = Some(shader);
        }
        self
    }

    /// Solid background colour.
    #[must_use]
    pub const fn background(mut self, color: StyleColor) -> EffectConfig {
        self.background = Some(color);
        self
    }

    /// Add a shadow layer (capacity 16; the render budget
    /// `RenderingConfig::max_shadow_layers` truncates at resolve).
    #[must_use]
    pub const fn shadow(mut self, shadow: ShadowConfig) -> EffectConfig {
        let mut i = 0;
        while i < 16 {
            if self.shadows[i].is_none() {
                self.shadows[i] = Some(shadow);
                break;
            }
            i += 1;
        }
        self
    }

    /// Opacity multiplier.
    #[must_use]
    pub const fn opacity(mut self, value: f32) -> EffectConfig {
        self.opacity = Some(value);
        self
    }

    /// Uniform corner radius (logical px).
    #[must_use]
    pub const fn radius(mut self, value: f32) -> EffectConfig {
        self.radius = Some(value);
        self
    }

    /// Uniform corner radius (alias matching GPUI/Tailwind naming).
    #[must_use]
    pub const fn rounded(self, value: f32) -> EffectConfig {
        self.radius(value)
    }

    /// Border colour + uniform width.
    #[must_use]
    pub const fn border(mut self, color: StyleColor, width_px: f32) -> EffectConfig {
        self.border_color = Some(color);
        self.border_width = Some(width_px);
        self
    }

    /// Per-edge border widths (logical px, clockwise from top).
    /// Each edge overrides the uniform `border_width` for that
    /// edge; pair with [`Self::border`] or set `border_color`.
    #[must_use]
    pub const fn border_widths(
        mut self,
        top: f32,
        right: f32,
        bottom: f32,
        left: f32,
    ) -> EffectConfig {
        self.border_width_top = Some(top);
        self.border_width_right = Some(right);
        self.border_width_bottom = Some(bottom);
        self.border_width_left = Some(left);
        self
    }

    /// Paint translation (logical px).
    #[must_use]
    pub const fn translate(mut self, x: f32, y: f32) -> EffectConfig {
        self.translate_x = x;
        self.translate_y = y;
        self
    }

    /// Cheap translucent composition: tinted surface + light
    /// border + soft shadow, with **no** backdrop sampling or
    /// blur. For real optical glass (backdrop blur, refraction,
    /// fresnel/specular terms) use the Glass Engine:
    /// [`crate::glass::GlassMaterial`].
    #[must_use]
    pub fn glass() -> EffectConfig {
        EffectConfig::new()
            .background(StyleColor::Custom(Hsla {
                h: 0.0,
                s: 0.0,
                l: 1.0,
                a: 0.55,
            }))
            .border(
                StyleColor::Custom(Hsla {
                    h: 0.0,
                    s: 0.0,
                    l: 1.0,
                    a: 0.35,
                }),
                1.0,
            )
            .radius(12.0)
            .shadow(
                ShadowConfig::new()
                    .color(StyleColor::Custom(Hsla {
                        h: 0.0,
                        s: 0.0,
                        l: 0.0,
                        a: 0.12,
                    }))
                    .offset(0.0, 4.0)
                    .blur(16.0),
            )
    }

    /// Glow composition: layered same-colour shadows (wide,
    /// soft halo). No blur primitive is involved — the halo is
    /// GPUI box-shadow blur, which is real.
    #[must_use]
    pub const fn glow(color: StyleColor) -> EffectConfig {
        EffectConfig::new()
            .shadow(
                ShadowConfig::new()
                    .color(color)
                    .offset(0.0, 0.0)
                    .blur(10.0)
                    .spread(1.0),
            )
            .shadow(
                ShadowConfig::new()
                    .color(color)
                    .offset(0.0, 0.0)
                    .blur(24.0)
                    .spread(3.0),
            )
            .shadow(
                ShadowConfig::new()
                    .color(color)
                    .offset(0.0, 0.0)
                    .blur(48.0)
                    .spread(6.0),
            )
    }

    /// Elevation composition from a theme shadow level.
    #[must_use]
    pub const fn elevation(level: ShadowLevel) -> EffectConfig {
        EffectConfig::new().shadow(ShadowConfig::elevation(level))
    }

    /// Merge `other` over `self` (set fields in `other` win;
    /// shadow layers append up to the 8-layer cap).
    #[must_use]
    pub fn merged(self, other: EffectConfig) -> EffectConfig {
        let mut out = self;
        if other.advanced_gradient.is_some() {
            out.advanced_gradient = other.advanced_gradient;
        }
        if other.mesh_gradient.is_some() {
            out.mesh_gradient = other.mesh_gradient.clone();
        }
        if other.blur.is_some() {
            out.blur = other.blur;
        }
        if other.backdrop_blur.is_some() {
            out.backdrop_blur = other.backdrop_blur;
        }
        if other.color_filter.is_some() {
            out.color_filter = other.color_filter;
        }
        if other.blur_quality.is_some() {
            out.blur_quality = other.blur_quality;
        }
        if other.blend_mode.is_some() {
            out.blend_mode = other.blend_mode;
        }
        if other.mask.is_some() {
            out.mask = other.mask;
        }
        out.isolate = out.isolate || other.isolate;
        if other.inner_shadow.is_some() {
            out.inner_shadow = other.inner_shadow;
        }
        if other.inner_glow.is_some() {
            out.inner_glow = other.inner_glow;
        }
        if other.custom_shader.is_some() {
            out.custom_shader = other.custom_shader;
        }
        if other.shader_texture.is_some() {
            out.shader_texture = other.shader_texture.clone();
        }
        for (slot, extra) in other.shader_textures_extra.iter().enumerate() {
            if let Some(binding) = extra {
                out.shader_textures_extra[slot] = Some(*binding);
            }
        }
        if other.gradient.is_some() {
            out.gradient = other.gradient;
        }
        if other.background.is_some() {
            out.background = other.background;
        }
        for shadow in other.shadows.iter().flatten() {
            out = out.shadow(*shadow);
        }
        if other.opacity.is_some() {
            out.opacity = other.opacity;
        }
        if other.radius.is_some() {
            out.radius = other.radius;
        }
        if other.border_color.is_some() {
            out.border_color = other.border_color;
        }
        if other.border_width.is_some() {
            out.border_width = other.border_width;
        }
        if other.border_width_top.is_some() {
            out.border_width_top = other.border_width_top;
        }
        if other.border_width_right.is_some() {
            out.border_width_right = other.border_width_right;
        }
        if other.border_width_bottom.is_some() {
            out.border_width_bottom = other.border_width_bottom;
        }
        if other.border_width_left.is_some() {
            out.border_width_left = other.border_width_left;
        }
        if other.translate_x != 0.0 {
            out.translate_x = other.translate_x;
        }
        if other.translate_y != 0.0 {
            out.translate_y = other.translate_y;
        }
        out
    }

    /// Whether this effect changes nothing.
    #[must_use]
    pub fn is_empty(self) -> bool {
        self.advanced_gradient.is_none()
            && self.mesh_gradient.is_none()
            && self.blur.is_none()
            && self.backdrop_blur.is_none()
            && self.color_filter.is_none()
            && self.blur_quality.is_none()
            && self.blend_mode.is_none_or(|mode| mode == BlendMode::Normal)
            && !self.isolate
            && self.inner_shadow.is_none()
            && self.inner_glow.is_none()
            && self.custom_shader.is_none()
            && self.shader_texture.is_none()
            && self.shader_textures_extra.iter().all(Option::is_none)
            && self.mask.is_none()
            && self.gradient.is_none()
            && self.background.is_none()
            && self.shadows.iter().all(Option::is_none)
            && self.opacity.is_none()
            && self.radius.is_none()
            && self.border_color.is_none()
            && self.border_width.is_none()
            && self.border_width_top.is_none()
            && self.border_width_right.is_none()
            && self.border_width_bottom.is_none()
            && self.border_width_left.is_none()
            && self.translate_x == 0.0
            && self.translate_y == 0.0
    }

    /// Resolved background paint (gradient wins over solid).
    #[must_use]
    pub fn to_background(self, theme: &Theme) -> Option<Background> {
        if let Some(gradient) = self.gradient {
            return Some(gradient.to_background(theme));
        }
        self.background.map(|c| c.resolve(theme).into())
    }

    /// Resolved shadow layers.
    #[must_use]
    pub fn resolved_shadows(self, theme: &Theme) -> Vec<BoxShadow> {
        let budget = crate::rendering::rendering_config()
            .max_shadow_layers
            .max(1);
        let mut out = Vec::new();
        for shadow in self.shadows.iter().flatten().take(budget) {
            out.extend(shadow.resolve(theme));
        }
        out
    }

    /// Paint translation (logical px).
    #[must_use]
    pub fn offset(self) -> (f32, f32) {
        (sanitize(self.translate_x), sanitize(self.translate_y))
    }
}

/// Apply an [`EffectConfig`] directly to a GPUI `Styled` element
/// (raw divs and component roots built from divs). For arbitrary
/// elements (including PlainUI components) use
/// [`EffectExt::effect`], which wraps instead.
pub fn apply_effect<E: Styled>(element: E, config: &EffectConfig, theme: &Theme) -> E {
    let mut element = element;
    if let Some(advanced) = &config.advanced_gradient {
        // Styled elements cannot paint textures; reduced rendering
        // is the documented two-stop linear fallback (the wrapper
        // path renders the full advanced gradient).
        element = element.bg(advanced.to_linear_fallback(theme));
    } else if let Some(background) = config.to_background(theme) {
        element = element.bg(background);
    }
    let shadows = config.resolved_shadows(theme);
    if !shadows.is_empty() {
        element = element.shadow(shadows);
    }
    if let Some(color) = config.border_color {
        element = element.border_color(color.resolve(theme));
    }
    let style = element.style();
    if let Some(opacity) = config.opacity {
        style.opacity = Some(sanitize(opacity).clamp(0.0, 1.0));
    }
    if let Some(radius) = config.radius {
        let r = AbsoluteLength::Pixels(px(sanitize(radius).max(0.0)));
        style.corner_radii.top_left = Some(r);
        style.corner_radii.top_right = Some(r);
        style.corner_radii.bottom_right = Some(r);
        style.corner_radii.bottom_left = Some(r);
    }
    if let Some(width) = config.border_width {
        let w = AbsoluteLength::Pixels(px(sanitize(width).max(0.0)));
        style.border_widths.top = Some(w);
        style.border_widths.right = Some(w);
        style.border_widths.bottom = Some(w);
        style.border_widths.left = Some(w);
    }
    // Per-edge overrides win over the uniform width.
    if let Some(width) = config.border_width_top {
        style.border_widths.top = Some(AbsoluteLength::Pixels(px(sanitize(width).max(0.0))));
    }
    if let Some(width) = config.border_width_right {
        style.border_widths.right = Some(AbsoluteLength::Pixels(px(sanitize(width).max(0.0))));
    }
    if let Some(width) = config.border_width_bottom {
        style.border_widths.bottom = Some(AbsoluteLength::Pixels(px(sanitize(width).max(0.0))));
    }
    if let Some(width) = config.border_width_left {
        style.border_widths.left = Some(AbsoluteLength::Pixels(px(sanitize(width).max(0.0))));
    }
    element
}

/// Convert PlainUI affine math to GPUI's `TransformationMatrix`
/// (same column-vector convention: `dest = R * src + t` with
/// `rotation_scale = [[a, c], [b, d]]`).
pub(crate) fn to_gpui_matrix(m: crate::rendering::Transform2D) -> gpui::TransformationMatrix {
    gpui::TransformationMatrix {
        rotation_scale: [[m.a, m.c], [m.b, m.d]],
        translation: [m.e, m.f],
    }
}

/// Axis-aligned bounds of `bounds` after applying `m`.
pub(crate) fn transformed_bounds(
    bounds: Bounds<Pixels>,
    m: crate::rendering::Transform2D,
) -> Bounds<Pixels> {
    let corners = [
        bounds.origin,
        gpui::point(bounds.right(), bounds.origin.y),
        gpui::point(bounds.origin.x, bounds.bottom()),
        gpui::point(bounds.right(), bounds.bottom()),
    ];
    let mut min_x = f32::INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for corner in corners {
        let p = m.apply(corner);
        min_x = min_x.min(f32::from(p.x));
        min_y = min_y.min(f32::from(p.y));
        max_x = max_x.max(f32::from(p.x));
        max_y = max_y.max(f32::from(p.y));
    }
    Bounds::new(
        gpui::point(px(min_x), px(min_y)),
        gpui::size(px((max_x - min_x).max(0.0)), px((max_y - min_y).max(0.0))),
    )
}

/// Resolved blur quality mode (0 low, 1 medium, 2 high) for an
/// effect config against the rendering defaults.
fn resolved_blur_quality(config: &EffectConfig) -> u32 {
    let quality = config
        .blur_quality
        .unwrap_or_else(|| crate::rendering::rendering_config().blur_quality);
    let radius = config
        .blur
        .unwrap_or(0.0)
        .max(config.backdrop_blur.unwrap_or(0.0));
    quality.resolved(radius)
}

/// (kind, colour RGBA straight, params) for inner shadow/glow.
fn inner_fields(config: &EffectConfig, theme: &Theme) -> (u32, [f32; 4], [f32; 4]) {
    let pick = |inner: &InnerShadowConfig| {
        let rgba = crate::rendering::hsla_to_rgba8(inner.color.resolve(theme));
        (
            [
                rgba[0] as f32 / 255.0,
                rgba[1] as f32 / 255.0,
                rgba[2] as f32 / 255.0,
                rgba[3] as f32 / 255.0,
            ],
            [inner.blur, inner.offset_x, inner.offset_y, inner.intensity],
        )
    };
    if let Some(shadow) = &config.inner_shadow {
        let (color, params) = pick(shadow);
        (1, color, params)
    } else if let Some(glow) = &config.inner_glow {
        let (color, params) = pick(glow);
        (2, color, params)
    } else {
        (0, [0.0; 4], [0.0; 4])
    }
}

/// Custom element backing [`EffectExt`]: applies the effect stack
/// at layout (background/shadows/border/radius/opacity) and the
/// paint translation at prepaint (exact current frame via
/// element offset). Scale/rotation from an accompanying
/// [`TransformConfig`] are not rendered (capability-gated).
pub struct EffectView {
    id: Option<ElementId>,
    child: AnyElement,
    config: EffectConfig,
    transform: TransformConfig,
    theme: Option<Theme>,
}

/// Layout state for [`EffectView`].
pub struct EffectLayout {
    /// Layout id of the effected child.
    pub child_layout: LayoutId,
}

impl EffectView {
    /// Wrap `child` with an effect stack.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, child: AnyElement, config: EffectConfig) -> EffectView {
        EffectView::with_identity(Some(id.into()), child, config)
    }

    /// Wrap `child` with structural (positional) identity (see
    /// `AnimatedView::new_idless`).
    #[must_use]
    pub fn new_idless(child: AnyElement, config: EffectConfig) -> EffectView {
        EffectView::with_identity(None, child, config)
    }

    fn with_identity(id: Option<ElementId>, child: AnyElement, config: EffectConfig) -> EffectView {
        EffectView {
            id,
            child,
            config,
            transform: TransformConfig::new(),
            theme: None,
        }
    }

    /// Accompanying transform (translate/opacity rendered;
    /// scale/rotate capability-gated).
    #[must_use]
    pub fn transform(mut self, transform: TransformConfig) -> EffectView {
        self.transform = transform;
        self
    }

    /// Explicit theme for resolving effect colours.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> EffectView {
        self.theme = Some(theme);
        self
    }

    fn paint_child_with_offset(&mut self, window: &mut Window, cx: &mut App) {
        let (tx, ty) = self.config.offset();
        let (ox, oy) = self.transform.offset();
        let offset = point(px(tx + ox), px(ty + oy));
        if offset.x != px(0.0) || offset.y != px(0.0) {
            window.with_element_offset(offset, |window| {
                self.child.paint(window, cx);
            });
        } else {
            self.child.paint(window, cx);
        }
    }
}

impl Element for EffectView {
    type RequestLayoutState = EffectLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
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
    ) -> (LayoutId, EffectLayout) {
        let theme = crate::theme::resolve_theme(self.theme.clone());
        let child_layout = self.child.request_layout(window, cx);
        let mut refinement = StyleRefinement::default();
        if let Some(background) = self.config.to_background(&theme) {
            refinement.background = Some(gpui::Fill::Color(background));
        }
        let shadows = self.config.resolved_shadows(&theme);
        if !shadows.is_empty() {
            refinement.box_shadow = Some(shadows);
        }
        let opacity = self.config.opacity.map(|o| {
            sanitize(o).clamp(0.0, 1.0) * sanitize(self.transform.opacity).clamp(0.0, 1.0)
        });
        refinement.opacity = opacity;
        if let Some(radius) = self.config.radius {
            let r = AbsoluteLength::Pixels(px(sanitize(radius).max(0.0)));
            refinement.corner_radii.top_left = Some(r);
            refinement.corner_radii.top_right = Some(r);
            refinement.corner_radii.bottom_right = Some(r);
            refinement.corner_radii.bottom_left = Some(r);
        }
        if let Some(color) = self.config.border_color {
            refinement.border_color = Some(color.resolve(&theme));
        }
        if let Some(width) = self.config.border_width {
            let w = AbsoluteLength::Pixels(px(sanitize(width).max(0.0)));
            refinement.border_widths.top = Some(w);
            refinement.border_widths.right = Some(w);
            refinement.border_widths.bottom = Some(w);
            refinement.border_widths.left = Some(w);
        }
        // Per-edge overrides win over the uniform width.
        if let Some(width) = self.config.border_width_top {
            refinement.border_widths.top =
                Some(AbsoluteLength::Pixels(px(sanitize(width).max(0.0))));
        }
        if let Some(width) = self.config.border_width_right {
            refinement.border_widths.right =
                Some(AbsoluteLength::Pixels(px(sanitize(width).max(0.0))));
        }
        if let Some(width) = self.config.border_width_bottom {
            refinement.border_widths.bottom =
                Some(AbsoluteLength::Pixels(px(sanitize(width).max(0.0))));
        }
        if let Some(width) = self.config.border_width_left {
            refinement.border_widths.left =
                Some(AbsoluteLength::Pixels(px(sanitize(width).max(0.0))));
        }
        let mut style = GpuiStyle {
            position: Position::Relative,
            display: Display::Flex,
            ..GpuiStyle::default()
        };
        style.refine(&refinement);
        let layout_id = window.request_layout(style, [child_layout], cx);
        (layout_id, EffectLayout { child_layout })
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut EffectLayout,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (tx, ty) = self.config.offset();
        let (ox, oy) = self.transform.offset();
        let offset = point(px(tx + ox), px(ty + oy));
        let transform_matrix = self.transform.to_matrix(Some(_bounds.center()));
        if !transform_matrix.is_identity() && window.fx_supported() {
            // Transformed hit-testing (matrix includes translation,
            // so no separate element-offset wrap here).
            let combined = crate::rendering::Transform2D::translation(tx + ox, ty + oy)
                .compose(transform_matrix);
            window.with_transformed_hitbox(to_gpui_matrix(combined), |window| {
                self.child.prepaint(window, cx);
            });
        } else if offset.x != px(0.0) || offset.y != px(0.0) {
            window.with_element_offset(offset, |window| {
                self.child.prepaint(window, cx);
            });
        } else {
            self.child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut EffectLayout,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let theme = crate::theme::resolve_theme(self.theme.clone());
        let radii = {
            let r = px(sanitize(self.config.radius.unwrap_or(0.0)).max(0.0));
            Corners {
                top_left: r,
                top_right: r,
                bottom_right: r,
                bottom_left: r,
            }
        };
        // Gradient mesh painted under the child (wins over the
        // advanced gradient): only the <=9x9 control colours are
        // rasterized (through the bounded gradient cache); the
        // bilinear interpolation between control points is done
        // by GPU texture filtering when the atlas sprite is
        // scaled to the element bounds — no per-pixel CPU
        // rasterization. (Interpolation therefore happens in
        // texture space, not OKLCH; `rasterize_rgba` remains the
        // exact-CPU-interpolation API for callers who need it.)
        if let Some(mesh) = &self.config.mesh_gradient {
            if bounds.size.width > px(0.0) && bounds.size.height > px(0.0) {
                let (bw, bh) = (mesh.cols.max(1) as u32, mesh.rows.max(1) as u32);
                let key = mesh.cache_key(&theme, bw, bh);
                let mesh_ref = mesh;
                let theme_ref = &theme;
                let image = crate::rendering::gradient_texture(key, || {
                    mesh_ref.rasterize_bmp(theme_ref, bw, bh)
                });
                if let Some(render_image) = image.use_render_image(window, cx) {
                    let _ = window.paint_image(bounds, radii, render_image, 0, false);
                }
            }
        } else if let Some(advanced) = &self.config.advanced_gradient {
            // Advanced gradient painted under the child, clipped to
            // the effect radius: procedural GPU gradient where the
            // renderer supports fx, otherwise the cached texture
            // fallback (GPU-scaled by GPUI's sprite atlas; first
            // frames may miss while GPUI decodes/uploads, after
            // which the cached Arc is a single atlas lookup).
            if window.fx_supported()
                && advanced.gpu_exact()
                && bounds.size.width > px(0.0)
                && bounds.size.height > px(0.0)
            {
                // Procedural GPU gradient (no texture upload; stops
                // resolved to OKLCH here, interpolated in-shader).
                let stops = advanced.sorted_resolved_stops(&theme);
                let mut stops_color = [[0.0f32; 4]; 8];
                let mut stops_pos = [0.0f32; 8];
                for (i, (color, position)) in stops.iter().take(8).enumerate() {
                    let oklch = crate::colors::Oklch::from(*color);
                    stops_color[i] = [oklch.l, oklch.c.max(0.0), oklch.h, oklch.alpha];
                    stops_pos[i] = *position;
                }
                let (shape_kind, params) = match advanced.shape {
                    GradientShape::Linear { angle_deg } => (0, [angle_deg, 0.0, 0.0, 0.0]),
                    GradientShape::Radial { center, radius } => {
                        (1, [center.0, center.1, radius, 0.0])
                    }
                    GradientShape::Elliptical {
                        center,
                        radius_x,
                        radius_y,
                    } => (2, [center.0, center.1, radius_x, radius_y]),
                    GradientShape::Conic {
                        center,
                        start_angle_deg,
                    } => (3, [center.0, center.1, start_angle_deg, 0.0]),
                };
                window.paint_gradient_quad(gpui::GradientQuadInput {
                    bounds,
                    corner_radii: radii,
                    shape_kind,
                    params,
                    stops_color,
                    stops_pos,
                    stop_count: (stops.len().min(8)) as u32,
                    repeating: advanced.repeating,
                    opacity: 1.0,
                });
            } else if bounds.size.width > px(0.0) && bounds.size.height > px(0.0) {
                let limits = crate::rendering::rendering_config();
                let (bw, bh) = crate::rendering::bucket_size(
                    f32::from(bounds.size.width),
                    f32::from(bounds.size.height),
                    limits.gradient_texture_max_px,
                );
                let key = advanced.cache_key(&theme, bw, bh);
                let advanced_ref = advanced;
                let theme_ref = &theme;
                let image = crate::rendering::gradient_texture(key, || {
                    advanced_ref.rasterize_bmp(theme_ref, bw, bh)
                });
                if let Some(render_image) = image.use_render_image(window, cx) {
                    let r = px(sanitize(self.config.radius.unwrap_or(0.0)).max(0.0));
                    let radii = Corners {
                        top_left: r,
                        top_right: r,
                        bottom_right: r,
                        bottom_left: r,
                    };
                    let _ = window.paint_image(bounds, radii, render_image, 0, false);
                }
            }
        }

        let filter_matrix = self
            .config
            .color_filter
            .map(|filter| filter.to_matrix(&theme));
        let fx_supported = window.fx_supported();

        // Backdrop path: sample the already-drawn frame behind us
        // (blurred/filtered) under the sharp foreground child.
        if fx_supported {
            if let Some(blur) = self.config.backdrop_blur {
                let grow = (sanitize(blur).max(0.0) * 3.0).min(256.0);
                let viewport = window.viewport_size();
                let grown = Bounds::new(
                    gpui::point(
                        (bounds.origin.x - px(grow)).max(px(0.0)),
                        (bounds.origin.y - px(grow)).max(px(0.0)),
                    ),
                    gpui::size(
                        (bounds.size.width + px(grow * 2.0))
                            .min(viewport.width - (bounds.origin.x - px(grow)).max(px(0.0))),
                        (bounds.size.height + px(grow * 2.0))
                            .min(viewport.height - (bounds.origin.y - px(grow)).max(px(0.0))),
                    ),
                );
                let (inner_kind, inner_color, inner_params) = inner_fields(&self.config, &theme);
                let (mask_shader, mask_texture) = match &self.config.mask {
                    Some(mask) if window.custom_shaders_supported() => {
                        let (cfg, tex) = mask.to_shader(&theme);
                        (Some(cfg), tex)
                    }
                    _ => (None, None),
                };
                let user_shader = self
                    .config
                    .custom_shader
                    .filter(|_| window.custom_shaders_supported());
                let effective_texture = if user_shader.is_some() {
                    self.config.shader_texture
                } else {
                    mask_texture.or(self.config.shader_texture)
                };
                if let Some(shader) = user_shader.or(mask_shader) {
                    window.paint_custom_quad(gpui::CustomQuadInput {
                        bounds,
                        corner_radii: radii,
                        transform: gpui::TransformationMatrix::unit(),
                        source_bounds: grown,
                        opacity: 1.0,
                        fragment_source: std::borrow::Cow::Owned(shader.full_source()),
                        uniforms: shader.resolved_uniforms(),
                        texture: effective_texture.and_then(|binding| binding.resolve()),
                        sampler_packed: effective_texture
                            .map_or(0, |binding| binding.sampler.packed()),
                        extra_textures: std::array::from_fn(|slot| {
                            shader.extra_textures[slot]
                                .or(self.config.shader_textures_extra[slot])
                                .and_then(|binding| {
                                    binding
                                        .resolve()
                                        .map(|image| (image, binding.sampler.packed()))
                                })
                        }),
                    });
                    self.paint_child_with_offset(window, cx);
                    return;
                }
                window.paint_fx_quad(gpui::FxQuadInput {
                    bounds,
                    source_bounds: grown,
                    corner_radii: radii,
                    transform: gpui::TransformationMatrix::unit(),
                    color_matrix: filter_matrix.unwrap_or(gpui::Window::FX_IDENTITY_COLOR_MATRIX),
                    blur_radius: px(sanitize(blur).max(0.0)),
                    blur_quality: resolved_blur_quality(&self.config),
                    inner_kind,
                    inner_color,
                    inner_params,
                    opacity: 1.0,
                });
                self.paint_child_with_offset(window, cx);
                return;
            }
        }

        // Content path: capture the child, then composite with
        // blur / colour filter / transform (scale/rotate/skew).
        let transform_matrix = self.transform.to_matrix(Some(bounds.center()));
        let transform_nontrivial = !transform_matrix.is_identity();
        let (mask_shader, mask_texture) = match &self.config.mask {
            Some(mask) if window.custom_shaders_supported() => {
                let (cfg, tex) = mask.to_shader(&theme);
                (Some(cfg), tex)
            }
            _ => (None, None),
        };
        let user_shader = self
            .config
            .custom_shader
            .filter(|_| window.custom_shaders_supported());
        let effective_texture = if user_shader.is_some() {
            self.config.shader_texture
        } else {
            mask_texture.or(self.config.shader_texture)
        };
        let custom_shader = user_shader.or(mask_shader);
        let capture_content = fx_supported
            && (self.config.blur.is_some()
                || filter_matrix.is_some()
                || transform_nontrivial
                || self.config.inner_shadow.is_some()
                || self.config.inner_glow.is_some()
                || custom_shader.is_some()
                || self.config.mask.is_some()
                || self.config.isolate
                || self
                    .config
                    .blend_mode
                    .is_some_and(|mode| mode != BlendMode::Normal));
        if capture_content {
            // Matrix (below) carries translation, so paint the
            // child without the offset wrapper inside the capture.
            let token = window.fx_begin_capture();
            self.child.paint(window, cx);
            let dest = if transform_nontrivial {
                transformed_bounds(bounds, transform_matrix)
            } else {
                bounds
            };
            let (inner_kind, inner_color, inner_params) = inner_fields(&self.config, &theme);
            if let Some(shader) = custom_shader {
                window.fx_end_capture_custom(
                    token,
                    dest,
                    radii,
                    to_gpui_matrix(transform_matrix),
                    &shader.full_source(),
                    shader.resolved_uniforms(),
                    1.0,
                    effective_texture.and_then(|binding| binding.resolve()),
                    effective_texture.map_or(0, |binding| binding.sampler.packed()),
                    std::array::from_fn(|slot| {
                        shader.extra_textures[slot]
                            .or(self.config.shader_textures_extra[slot])
                            .and_then(|binding| {
                                binding
                                    .resolve()
                                    .map(|image| (image, binding.sampler.packed()))
                            })
                    }),
                );
                return;
            }
            window.fx_end_capture(
                token,
                dest,
                radii,
                to_gpui_matrix(transform_matrix),
                px(sanitize(self.config.blur.unwrap_or(0.0)).max(0.0)),
                filter_matrix.unwrap_or(gpui::Window::FX_IDENTITY_COLOR_MATRIX),
                1.0,
                resolved_blur_quality(&self.config),
                inner_kind,
                inner_color,
                inner_params,
                self.config.blend_mode.unwrap_or_default().code(),
            );
        } else {
            self.paint_child_with_offset(window, cx);
        }
    }
}

impl IntoElement for EffectView {
    type Element = EffectView;

    fn into_element(self) -> EffectView {
        self
    }
}

/// Legacy frosted-glass preset. Backdrop blur and saturation
/// render for real where `Window::fx_supported()` (the fx
/// backdrop path; saturation rides the fx colour matrix) and
/// are skipped elsewhere — see `EFFECTS.md` for the honest
/// split. For real optical materials (refraction, dispersion,
/// fresnel/specular terms) prefer the Glass Engine:
/// [`crate::glass::GlassMaterial`], which supersedes this
/// preset; [`GlassMaterial::from_legacy`](crate::glass::GlassMaterial::from_legacy)
/// converts it. Foreground content is never blurred.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassConfig {
    /// Backdrop blur radius (logical px) — capability-gated.
    pub backdrop_blur: f32,
    /// Saturation boost for the backdrop — capability-gated.
    pub saturation: f32,
    /// Tint colour (translucent surface).
    pub tint: Option<StyleColor>,
    /// Overall opacity multiplier (0..1, clamped at resolve).
    pub opacity: f32,
    /// Corner radius (logical px).
    pub radius: f32,
    /// Border colour (the highlight edge).
    pub border_color: Option<StyleColor>,
    /// Outer shadow.
    pub shadow: Option<ShadowConfig>,
}

impl Default for GlassConfig {
    fn default() -> GlassConfig {
        GlassConfig::new()
    }
}

impl GlassConfig {
    /// Frosted default: 20px backdrop blur intent, white 55%
    /// tint, 0.75 opacity, 12px radius, light border, soft shadow.
    #[must_use]
    pub fn new() -> GlassConfig {
        GlassConfig {
            backdrop_blur: 20.0,
            saturation: 1.4,
            tint: None,
            opacity: 0.75,
            radius: 12.0,
            border_color: Some(StyleColor::Custom(Hsla {
                h: 0.0,
                s: 0.0,
                l: 1.0,
                a: 0.35,
            })),
            shadow: Some(
                ShadowConfig::new()
                    .color(StyleColor::Custom(Hsla {
                        h: 0.0,
                        s: 0.0,
                        l: 0.0,
                        a: 0.12,
                    }))
                    .offset(0.0, 4.0)
                    .blur(16.0),
            ),
        }
    }

    /// Backdrop blur radius (capability-gated).
    #[must_use]
    pub const fn backdrop_blur(mut self, radius_px: f32) -> GlassConfig {
        self.backdrop_blur = radius_px;
        self
    }

    /// Tint colour.
    #[must_use]
    pub const fn tint(mut self, color: StyleColor) -> GlassConfig {
        self.tint = Some(color);
        self
    }

    /// Opacity multiplier.
    #[must_use]
    pub const fn opacity(mut self, value: f32) -> GlassConfig {
        self.opacity = value;
        self
    }

    /// Corner radius (logical px).
    #[must_use]
    pub const fn rounded(mut self, value: f32) -> GlassConfig {
        self.radius = value;
        self
    }

    /// Map to the renderable [`EffectConfig`] surface: backdrop
    /// blur via the fx backdrop pass, saturation via the fx
    /// colour filter (both capability-gated with the fx path).
    #[must_use]
    pub fn to_effect(self) -> EffectConfig {
        let tint = self.tint.unwrap_or(StyleColor::Custom(Hsla {
            h: 0.0,
            s: 0.0,
            l: 1.0,
            a: 0.55,
        }));
        let mut effect = EffectConfig::new()
            .background(tint)
            .opacity(self.opacity)
            .radius(self.radius)
            .backdrop_blur(self.backdrop_blur);
        if self.saturation.is_finite() && (self.saturation - 1.0).abs() > f32::EPSILON {
            effect = effect.color_filter(
                ColorFilterConfig::new().saturate(sanitize(self.saturation).max(0.0)),
            );
        }
        if let Some(color) = self.border_color {
            effect = effect.border(color, 1.0);
        }
        if let Some(shadow) = self.shadow {
            effect = effect.shadow(shadow);
        }
        effect
    }
}

fn transition_progress(transition: Transition, property: Property, elapsed: Duration) -> f32 {
    if !transition.allows(property) {
        return 1.0;
    }
    let (duration, delay, easing) = transition.timing_for(property);
    if let Some(spring) = transition.spring {
        let secs = elapsed.saturating_sub(delay).as_secs_f32();
        let (position, _) = spring.eval(0.0, 0.0, 1.0, secs);
        return position;
    }
    if duration.is_zero() {
        return 1.0;
    }
    let t =
        ((elapsed.as_secs_f32() - delay.as_secs_f32()) / duration.as_secs_f32()).clamp(0.0, 1.0);
    easing.eval(t)
}

fn lerp_angle_deg(from: f32, to: f32, t: f32) -> f32 {
    let mut delta = sanitize(to) - sanitize(from);
    while delta > 180.0 {
        delta -= 360.0;
    }
    while delta < -180.0 {
        delta += 360.0;
    }
    sanitize(from) + delta * sanitize(t)
}

fn interpolate_advanced(
    from: AdvancedGradientConfig,
    to: AdvancedGradientConfig,
    t: f32,
) -> AdvancedGradientConfig {
    let shape = if std::mem::discriminant(&from.shape) == std::mem::discriminant(&to.shape) {
        let lerp = |a: f32, b: f32| a.interpolate(b, t);
        match (from.shape, to.shape) {
            (GradientShape::Linear { angle_deg: a }, GradientShape::Linear { angle_deg: b }) => {
                GradientShape::Linear {
                    angle_deg: lerp_angle_deg(a, b, t),
                }
            }
            (
                GradientShape::Radial {
                    center: ca,
                    radius: ra,
                },
                GradientShape::Radial {
                    center: cb,
                    radius: rb,
                },
            ) => GradientShape::Radial {
                center: (lerp(ca.0, cb.0), lerp(ca.1, cb.1)),
                radius: lerp(ra, rb),
            },
            (
                GradientShape::Elliptical {
                    center: ca,
                    radius_x: rax,
                    radius_y: ray,
                },
                GradientShape::Elliptical {
                    center: cb,
                    radius_x: rbx,
                    radius_y: rby,
                },
            ) => GradientShape::Elliptical {
                center: (lerp(ca.0, cb.0), lerp(ca.1, cb.1)),
                radius_x: lerp(rax, rbx),
                radius_y: lerp(ray, rby),
            },
            (
                GradientShape::Conic {
                    center: ca,
                    start_angle_deg: sa,
                },
                GradientShape::Conic {
                    center: cb,
                    start_angle_deg: sb,
                },
            ) => GradientShape::Conic {
                center: (lerp(ca.0, cb.0), lerp(ca.1, cb.1)),
                start_angle_deg: lerp_angle_deg(sa, sb, t),
            },
            _ => from.shape,
        }
    } else if t < 0.5 {
        from.shape
    } else {
        to.shape
    };
    let present = |cfg: &AdvancedGradientConfig| -> Vec<GradientStop> {
        cfg.stops.iter().flatten().copied().collect()
    };
    let from_stops = present(&from);
    let to_stops = present(&to);
    let count = from_stops.len().max(to_stops.len()).min(8);
    let mut out = AdvancedGradientConfig::new(shape).repeating(if t < 0.5 {
        from.repeating
    } else {
        to.repeating
    });
    for i in 0..count {
        let pick = |stops: &[GradientStop], fallback: &GradientStop| -> GradientStop {
            stops.get(i).copied().unwrap_or(*fallback)
        };
        let fa = from_stops
            .first()
            .copied()
            .unwrap_or(GradientStop::new(StyleColor::Custom(Hsla::default()), 0.0));
        let fb = to_stops
            .first()
            .copied()
            .unwrap_or(GradientStop::new(StyleColor::Custom(Hsla::default()), 0.0));
        let la = from_stops
            .last()
            .copied()
            .unwrap_or(GradientStop::new(StyleColor::Custom(Hsla::default()), 1.0));
        let lb = to_stops
            .last()
            .copied()
            .unwrap_or(GradientStop::new(StyleColor::Custom(Hsla::default()), 1.0));
        let a = pick(&from_stops, &la);
        let b = pick(&to_stops, &lb);
        let _ = (fa, fb);
        out = out.stop(
            a.color.interpolate(b.color, t),
            a.position.interpolate(b.position, t),
        );
    }
    out
}

/// Interpolate two [`EffectConfig`]s under a [`Transition`] at
/// `elapsed` — the effect-level counterpart of
/// [`crate::motion::interpolate_style`]. Gradient (incl. advanced
/// shape params/stops), shadow geometry, opacity, radius, border
/// width, and translation interpolate with per-property timing;
/// single-sided colour fields switch at the midpoint; blur/
/// backdrop-blur values lerp (capability-gated at render).
/// Drives [`TransitionView`]; also usable directly by owners that
/// compute an effect per frame.
#[must_use]
pub fn interpolate_effect(
    from: EffectConfig,
    to: EffectConfig,
    transition: Transition,
    elapsed: Duration,
) -> EffectConfig {
    let opt_f32 =
        |property: Property, a: Option<f32>, b: Option<f32>, present_default: f32| -> Option<f32> {
            match (a, b) {
                (Some(x), Some(y)) => {
                    Some(x.interpolate(y, transition_progress(transition, property, elapsed)))
                }
                (Some(x), None) => Some(x.interpolate(
                    present_default,
                    transition_progress(transition, property, elapsed),
                )),
                (None, Some(y)) => Some(
                    present_default
                        .interpolate(y, transition_progress(transition, property, elapsed)),
                ),
                (None, None) => None,
            }
        };
    let opt_color =
        |property: Property, a: Option<StyleColor>, b: Option<StyleColor>| -> Option<StyleColor> {
            match (a, b) {
                (Some(x), Some(y)) => {
                    Some(x.interpolate(y, transition_progress(transition, property, elapsed)))
                }
                (Some(x), None) => Some(x),
                (None, Some(y)) => Some(y),
                (None, None) => None,
            }
        };

    let mut out = EffectConfig::new();
    out.advanced_gradient = match (from.advanced_gradient, to.advanced_gradient) {
        (Some(a), Some(b)) => Some(interpolate_advanced(
            a,
            b,
            transition_progress(transition, Property::Background, elapsed),
        )),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    out.gradient = match (from.gradient, to.gradient) {
        (Some(a), Some(b)) => {
            let t = transition_progress(transition, Property::Background, elapsed);
            Some(
                GradientConfig::new(a.from.interpolate(b.from, t), a.to.interpolate(b.to, t))
                    .direction(GradientDirection::Angle(lerp_angle_deg(
                        a.direction.degrees(),
                        b.direction.degrees(),
                        t,
                    )))
                    .from_stop(a.from_stop.interpolate(b.from_stop, t))
                    .to_stop(a.to_stop.interpolate(b.to_stop, t)),
            )
        }
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    out.background = opt_color(Property::Background, from.background, to.background);
    out.opacity =
        opt_f32(Property::Opacity, from.opacity, to.opacity, 1.0).map(|v| v.clamp(0.0, 1.0));
    out.radius = opt_f32(Property::BorderRadius, from.radius, to.radius, 0.0);
    out.border_width = opt_f32(
        Property::BorderWidth,
        from.border_width,
        to.border_width,
        0.0,
    );
    out.border_width_top = opt_f32(
        Property::BorderWidth,
        from.border_width_top,
        to.border_width_top,
        0.0,
    );
    out.border_width_right = opt_f32(
        Property::BorderWidth,
        from.border_width_right,
        to.border_width_right,
        0.0,
    );
    out.border_width_bottom = opt_f32(
        Property::BorderWidth,
        from.border_width_bottom,
        to.border_width_bottom,
        0.0,
    );
    out.border_width_left = opt_f32(
        Property::BorderWidth,
        from.border_width_left,
        to.border_width_left,
        0.0,
    );
    out.border_color = opt_color(Property::BorderColor, from.border_color, to.border_color);
    let tt = transition_progress(transition, Property::TranslateX, elapsed);
    out.translate_x = from.translate_x.interpolate(to.translate_x, tt);
    let ty = transition_progress(transition, Property::TranslateY, elapsed);
    out.translate_y = from.translate_y.interpolate(to.translate_y, ty);
    out.blur = opt_f32(Property::Opacity, from.blur, to.blur, 0.0);
    out.backdrop_blur = opt_f32(Property::Opacity, from.backdrop_blur, to.backdrop_blur, 0.0);
    out.color_filter = match (from.color_filter, to.color_filter) {
        (Some(a), Some(b)) => {
            let t = transition_progress(transition, Property::Opacity, elapsed);
            let mut f = ColorFilterConfig::new()
                .brightness(a.brightness.interpolate(b.brightness, t))
                .contrast(a.contrast.interpolate(b.contrast, t))
                .saturate(a.saturate.interpolate(b.saturate, t))
                .grayscale(a.grayscale.interpolate(b.grayscale, t))
                .sepia(a.sepia.interpolate(b.sepia, t))
                .hue_rotate(a.hue_rotate_deg.interpolate(b.hue_rotate_deg, t))
                .invert(a.invert.interpolate(b.invert, t));
            f.tint = opt_color(Property::Opacity, a.tint, b.tint);
            Some(f)
        }
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };

    // Blur quality / inner effects (discrete quality, lerped inner).
    out.blur_quality = if transition_progress(transition, Property::Opacity, elapsed) < 0.5 {
        from.blur_quality
    } else {
        to.blur_quality
    };
    out.custom_shader = if transition_progress(transition, Property::Opacity, elapsed) < 0.5 {
        from.custom_shader
    } else {
        to.custom_shader
    };
    out.mask = if transition_progress(transition, Property::Opacity, elapsed) < 0.5 {
        from.mask
    } else {
        to.mask
    };
    out.blend_mode = if transition_progress(transition, Property::Opacity, elapsed) < 0.5 {
        from.blend_mode
    } else {
        to.blend_mode
    };
    out.isolate = if transition_progress(transition, Property::Opacity, elapsed) < 0.5 {
        from.isolate
    } else {
        to.isolate
    };
    out.shader_texture = if transition_progress(transition, Property::Opacity, elapsed) < 0.5 {
        from.shader_texture
    } else {
        to.shader_texture
    };
    out.shader_textures_extra = if transition_progress(transition, Property::Opacity, elapsed) < 0.5
    {
        from.shader_textures_extra
    } else {
        to.shader_textures_extra
    };
    let inner_lerp = |a: &InnerShadowConfig, b: &InnerShadowConfig, t: f32| InnerShadowConfig {
        color: a.color.interpolate(b.color, t),
        blur: a.blur.interpolate(b.blur, t),
        offset_x: a.offset_x.interpolate(b.offset_x, t),
        offset_y: a.offset_y.interpolate(b.offset_y, t),
        intensity: a.intensity.interpolate(b.intensity, t),
    };
    let t_inner = transition_progress(transition, Property::Opacity, elapsed);
    out.inner_shadow = match (from.inner_shadow, to.inner_shadow) {
        (Some(a), Some(b)) => Some(inner_lerp(&a, &b, t_inner)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    out.inner_glow = match (from.inner_glow, to.inner_glow) {
        (Some(a), Some(b)) => Some(inner_lerp(&a, &b, t_inner)),
        (Some(a), None) => Some(a),
        (None, Some(b)) => Some(b),
        (None, None) => None,
    };
    // Shadow layers interpolate pairwise (missing = zero layer in
    // the other's colour family, fading in/out).
    let t_shadow = transition_progress(transition, Property::Shadow, elapsed);
    for i in 0..16 {
        let (a, b) = (from.shadows[i], to.shadows[i]);
        let layer = match (a, b) {
            (Some(x), Some(y)) => {
                let mut mixed = ShadowConfig::new()
                    .offset(
                        x.offset_x.interpolate(y.offset_x, t_shadow),
                        x.offset_y.interpolate(y.offset_y, t_shadow),
                    )
                    .blur(x.blur.interpolate(y.blur, t_shadow))
                    .spread(x.spread.interpolate(y.spread, t_shadow));
                mixed.color = opt_color(Property::Shadow, x.color, y.color);
                // Token levels only survive when both sides agree;
                // otherwise the explicit mixed geometry renders.
                if x.level.is_some() && x.level == y.level && t_shadow < 0.5 {
                    mixed.level = x.level;
                } else if x.level.is_some() && x.level == y.level {
                    mixed.level = y.level;
                }
                Some(mixed)
            }
            (Some(x), None) => {
                if t_shadow < 0.5 {
                    Some(x)
                } else {
                    None
                }
            }
            (None, Some(y)) => {
                if t_shadow >= 0.5 {
                    Some(y)
                } else {
                    None
                }
            }
            (None, None) => None,
        };
        if let Some(layer) = layer {
            out = out.shadow(layer);
        }
    }
    out
}

#[derive(Default)]
struct TransitionRuntime {
    initialized: bool,
    target_active: bool,
    from: EffectConfig,
    started: Option<Instant>,
}

/// Layout state for [`TransitionView`].
pub struct TransitionLayout {
    /// Inner effect element laid out this frame.
    pub view: EffectView,
    /// Inner effect element's layout state.
    pub view_layout: EffectLayout,
    /// Whether the transition has settled (no more frames needed).
    pub finished: bool,
}

/// Element that animates an [`EffectConfig`] between two states
/// (e.g. rest/hover) with a [`Transition`]: on `active` flips the
/// current interpolated effect becomes the new start (no jump),
/// the clock restarts, and frames are scheduled only while the
/// transition runs. Gradient, shadow, opacity, radius, border, and
/// translation changes are real renders; blur/backdrop-blur values
/// interpolate but stay capability-gated (see `EFFECTS.md`).
pub struct TransitionView {
    id: ElementId,
    child: AnyElement,
    inactive: EffectConfig,
    active_effect: EffectConfig,
    active: bool,
    transition: Transition,
    theme: Option<Theme>,
}

impl TransitionView {
    /// New transition host (starts in the `inactive` effect).
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        child: AnyElement,
        inactive: EffectConfig,
        active_effect: EffectConfig,
        transition: Transition,
    ) -> TransitionView {
        TransitionView {
            id: id.into(),
            child,
            inactive,
            active_effect,
            active: false,
            transition,
            theme: None,
        }
    }

    /// Currently targeted state.
    #[must_use]
    pub fn active(mut self, active: bool) -> TransitionView {
        self.active = active;
        self
    }

    /// Explicit theme for resolving effect colours.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> TransitionView {
        self.theme = Some(theme);
        self
    }
}

impl Element for TransitionView {
    type RequestLayoutState = TransitionLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
    ) -> (LayoutId, TransitionLayout) {
        let now = Instant::now();
        let active = self.active;
        let inactive = self.inactive;
        let active_effect = self.active_effect;
        let transition = self.transition;
        let target_for = |a: bool| if a { active_effect } else { inactive };
        let (effect, finished) = match id {
            Some(global_id) => window
                .with_element_state::<TransitionRuntime, (EffectConfig, bool)>(
                    global_id,
                    |state, _window| {
                        let mut state = state.unwrap_or_default();
                        if !state.initialized {
                            state.initialized = true;
                            state.target_active = active;
                            state.from = target_for(active);
                            state.started = Some(now);
                            return ((state.from, true), state);
                        }
                        if active != state.target_active {
                            let started = state.started.unwrap_or(now);
                            state.from = interpolate_effect(
                                state.from,
                                target_for(state.target_active),
                                transition,
                                now.duration_since(started),
                            );
                            state.started = Some(now);
                            state.target_active = active;
                        }
                        let started = state.started.unwrap_or(now);
                        let elapsed = now.duration_since(started);
                        let progress = transition_progress(transition, Property::Opacity, elapsed);
                        let effect =
                            interpolate_effect(state.from, target_for(active), transition, elapsed);
                        let finished = progress >= 1.0
                            && transition.spring.is_none_or(|spring| {
                                let (pos, vel) = spring.eval(0.0, 0.0, 1.0, elapsed.as_secs_f32());
                                spring.is_at_rest(pos, vel, 1.0)
                            });
                        ((effect, finished), state)
                    },
                ),
            None => {
                // Stateless fallback: instant target (no persistence).
                (target_for(active), true)
            }
        };
        // Move the child into an EffectView for this frame (the
        // owner rebuilds a fresh TransitionView each render).
        let child = std::mem::replace(&mut self.child, div().into_any_element());
        let mut view = EffectView::new(
            crate::motion::derived_element_id(&self.id, "effect"),
            child,
            effect,
        );
        if let Some(theme) = self.theme.clone() {
            view = view.theme(theme);
        }
        let (layout_id, view_layout) = view.request_layout(None, None, window, cx);
        (
            layout_id,
            TransitionLayout {
                view,
                view_layout,
                finished,
            },
        )
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut TransitionLayout,
        window: &mut Window,
        cx: &mut App,
    ) {
        request_layout.view.prepaint(
            None,
            None,
            bounds,
            &mut request_layout.view_layout,
            window,
            cx,
        );
        if !request_layout.finished {
            crate::motion::request_frame_coalesced(window);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut TransitionLayout,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        request_layout.view.paint(
            None,
            None,
            bounds,
            &mut request_layout.view_layout,
            &mut (),
            window,
            cx,
        );
    }
}

impl IntoElement for TransitionView {
    type Element = TransitionView;

    fn into_element(self) -> TransitionView {
        self
    }
}

/// Extension trait: apply an effect stack to any element
/// (PlainUI components and raw GPUI elements alike). The `id` is
/// the wrapper's element identity (unique among siblings).
pub trait EffectExt: Sized {
    /// Attach an effect stack.
    fn effect(self, id: impl Into<ElementId>, config: EffectConfig) -> Effect<Self>;
    /// Attach a named effect from the active config
    /// (`[effects.<name>]` / [`crate::config::PlainUIConfig::effect_preset`]);
    /// an unknown name resolves to the empty effect (documented
    /// fallback — no visual change, never a panic).
    fn effect_preset(self, id: impl Into<ElementId>, name: &str) -> Effect<Self>;
    /// Attach a transform (translate/opacity rendered;
    /// scale/rotate capability-gated).
    fn transform(self, id: impl Into<ElementId>, transform: TransformConfig) -> Effect<Self>;
}

impl<E> EffectExt for E
where
    E: IntoElement + 'static,
{
    fn effect(self, id: impl Into<ElementId>, config: EffectConfig) -> Effect<Self> {
        Effect {
            child: self,
            id: id.into(),
            config,
            transform: TransformConfig::new(),
            theme_override: None,
        }
    }

    fn effect_preset(self, id: impl Into<ElementId>, name: &str) -> Effect<Self> {
        let config = crate::config::current()
            .effect_named(name)
            .unwrap_or_default();
        self.effect(id, config)
    }

    fn transform(self, id: impl Into<ElementId>, transform: TransformConfig) -> Effect<Self> {
        let mut effect = self.effect(
            id,
            EffectConfig::new().translate(transform.translate_x, transform.translate_y),
        );
        effect.transform = transform;
        effect
    }
}

/// Element with an effect stack attached (see [`EffectExt`]).
pub struct Effect<E> {
    child: E,
    id: ElementId,
    config: EffectConfig,
    transform: TransformConfig,
    theme_override: Option<Theme>,
}

impl<E> std::fmt::Debug for Effect<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Effect").finish_non_exhaustive()
    }
}

impl<E> Effect<E> {
    /// Explicit theme for resolving effect colours.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Effect<E> {
        // Stored on the wrapper and forwarded in `into_element`
        // via a thread-local-free field: kept simple by carrying
        // it on the EffectView built there.
        self.theme_override = Some(theme);
        self
    }
}

impl<E> IntoElement for Effect<E>
where
    E: IntoElement + 'static,
{
    type Element = EffectView;

    fn into_element(self) -> EffectView {
        let element = self.child.into_element();
        let mut view = EffectView::new(self.id.clone(), element.into_any_element(), self.config)
            .transform(self.transform);
        if let Some(theme) = self.theme_override.clone() {
            view = view.theme(theme);
        }
        view
    }
}
