//! transform_filter (split from `effects.rs`; see the parent module docs).

use crate::motion::sanitize;
use crate::style::StyleColor;
use crate::theme::Theme;
use crate::tokens::ShadowLevel;
use gpui::{BoxShadow, Pixels, Point, point, px};

/// One box shadow (static data). `level` (when set) provides the
/// geometry defaults from the theme's shadow tokens; explicit
/// non-zero geometry fields (offset/blur/spread) override the
/// level values (E9) — the same non-zero convention the offset
/// overrides always used, so a level shadow that only tweaks its
/// blur is no longer silently dropped. `color` is the theme shadow
/// role when `None` at resolve.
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

impl Default for ShadowConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl ShadowConfig {
    /// Empty explicit shadow (0 blur = hard shadow).
    #[must_use]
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

    /// Resolve against `theme`: level shadows take their geometry
    /// from the theme tokens with non-zero explicit offset/blur/
    /// spread overrides winning (E9); explicit shadows use the
    /// supplied geometry. The colour is the theme shadow role
    /// unless `color` is set.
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
                if sanitize(self.blur) != 0.0 {
                    shadow.blur_radius = px(sanitize(self.blur).max(0.0));
                }
                if sanitize(self.spread) != 0.0 {
                    shadow.spread_radius = px(sanitize(self.spread));
                }
            }
            return shadows;
        }
        vec![BoxShadow {
            color,
            offset: point(px(sanitize(self.offset_x)), px(sanitize(self.offset_y))),
            blur_radius: px(sanitize(self.blur).max(0.0)),
            spread_radius: px(sanitize(self.spread)),
            inset: false,
        }]
    }
}

/// Transform intent. Translation and opacity are rendered on
/// every window; scale/rotation (and skew) are rendered on
/// fx-supported windows, where `EffectView` composites the
/// captured subtree with this transform's matrix, and are
/// computed/reported but not painted elsewhere — see
/// `EffectCapabilities::for_window`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformConfig {
    /// Translate X (logical px, rendered as paint offset).
    pub translate_x: f32,
    /// Translate Y (logical px, rendered as paint offset).
    pub translate_y: f32,
    /// Scale (fx-gated: rendered via fx capture where supported).
    pub scale: f32,
    /// Rotation (degrees; fx-gated like `scale`).
    pub rotate_deg: f32,
    /// Skew X (degrees; fx-gated like `scale`).
    pub skew_x_deg: f32,
    /// Skew Y (degrees; fx-gated like `scale`).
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
    #[must_use]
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

    /// Skew (degrees; fx-gated — rendered via fx capture where supported).
    #[must_use]
    pub const fn skew(mut self, horizontal_deg: f32, vertical_deg: f32) -> TransformConfig {
        self.skew_x_deg = horizontal_deg;
        self.skew_y_deg = vertical_deg;
        self
    }

    /// Scale (fx-gated: rendered via fx capture on fx-supported
    /// windows, computed/reported only elsewhere).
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
    #[allow(clippy::float_cmp)] // exact identity-transform checks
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
    /// around `origin`). Translation/opacity render on every
    /// window; scale/rotate/skew parts render through the fx
    /// capture composite on fx-supported windows and are
    /// otherwise computed for hit-testing and reporting only
    /// (GPUI 0.2.2 public API has no subtree transform stack).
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

pub(super) type Mat4 = [[f32; 4]; 4];

pub(super) fn mat4_mul(a: Mat4, b: Mat4) -> Mat4 {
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

pub(super) const MAT4_IDENTITY: Mat4 = [
    [1.0, 0.0, 0.0, 0.0],
    [0.0, 1.0, 0.0, 0.0],
    [0.0, 0.0, 1.0, 0.0],
    [0.0, 0.0, 0.0, 1.0],
];

impl ColorFilterConfig {
    /// New identity filter.
    #[must_use]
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
    #[allow(clippy::float_cmp)] // exact identity-filter checks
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
    #[allow(clippy::too_many_lines)] // colour-filter steps composed in one pass
    pub fn to_matrix(self, theme: &Theme) -> Mat4 {
        let mut matrix = MAT4_IDENTITY;
        let mut apply = |step: Mat4| {
            matrix = mat4_mul(step, matrix);
        };
        // Brightness (multiplier).
        let brightness_val = sanitize(self.brightness);
        apply([
            [brightness_val, 0.0, 0.0, 0.0],
            [0.0, brightness_val, 0.0, 0.0],
            [0.0, 0.0, brightness_val, 0.0],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        // Contrast around 0.5.
        let contrast_val = sanitize(self.contrast);
        let off = (1.0 - contrast_val) * 0.5;
        apply([
            [contrast_val, 0.0, 0.0, off],
            [0.0, contrast_val, 0.0, off],
            [0.0, 0.0, contrast_val, off],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        // Saturate (SVG feColorMatrix saturate).
        let saturate_val = sanitize(self.saturate);
        apply([
            [
                0.213 + 0.787 * saturate_val,
                0.715 - 0.715 * saturate_val,
                0.072 - 0.072 * saturate_val,
                0.0,
            ],
            [
                0.213 - 0.213 * saturate_val,
                0.715 + 0.285 * saturate_val,
                0.072 - 0.072 * saturate_val,
                0.0,
            ],
            [
                0.213 - 0.213 * saturate_val,
                0.715 - 0.715 * saturate_val,
                0.072 + 0.928 * saturate_val,
                0.0,
            ],
            [0.0, 0.0, 0.0, 1.0],
        ]);
        // Grayscale: lerp identity -> luminance grey.
        let grayscale_val = sanitize(self.grayscale).clamp(0.0, 1.0);
        if grayscale_val > 0.0 {
            let gray: Mat4 = [
                [0.2126, 0.7152, 0.0722, 0.0],
                [0.2126, 0.7152, 0.0722, 0.0],
                [0.2126, 0.7152, 0.0722, 0.0],
                [0.0, 0.0, 0.0, 1.0],
            ];
            let mut mixed = MAT4_IDENTITY;
            for row in 0..4 {
                for col in 0..4 {
                    mixed[row][col] = MAT4_IDENTITY[row][col] * (1.0 - grayscale_val)
                        + gray[row][col] * grayscale_val;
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
            for row in 0..4 {
                for col in 0..4 {
                    mixed[row][col] = MAT4_IDENTITY[row][col] * (1.0 - sep) + sepia[row][col] * sep;
                }
            }
            apply(mixed);
        }
        // Invert.
        let inv = sanitize(self.invert).clamp(0.0, 1.0);
        if inv > 0.0 {
            let invert_scale = 1.0 - 2.0 * inv;
            apply([
                [invert_scale, 0.0, 0.0, inv],
                [0.0, invert_scale, 0.0, inv],
                [0.0, 0.0, invert_scale, inv],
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
        matrix
    }
}
