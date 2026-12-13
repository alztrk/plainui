//! Independent Glass Engine: real optical materials over the
//! GPU backdrop, built on the Effects/custom-shader paths.
//!
//! A [`GlassMaterial`] resolves (against a [`Theme`]) to an
//! [`EffectConfig`] whose backdrop pass runs the built-in
//! [`GLASS_FRAGMENT`](crate::shaders::GLASS_FRAGMENT) shader on
//! the captured backdrop: multi-tap gaussian blur, edge lens
//! refraction from the rounded-rect SDF, chromatic aberration,
//! saturation/contrast grading, tint mixing, procedural grain,
//! Fresnel-style edge light, a specular sheen, and thickness
//! edge occlusion. This is deliberately not a blur+opacity
//! preset: where custom shaders are unsupported (everywhere
//! except DirectX/Windows in this tree) the material degrades
//! to the fx backdrop-blur composition where fx is supported,
//! or the translucent tint composition where it is not (Metal,
//! and Blade/Linux where no Blade renderer is vendored), and
//! [`glass_capabilities`] reports which optical terms actually
//! render on a given window. Reduced transparency resolves to
//! an opaque tinted surface with no backdrop sampling.
//!
//! Provenance: the upstream audit (see `GLASS.md`) verified
//! OpenTaskbar (MIT) uses OS acrylic backdrops plus bevel/sheen/
//! shadow layering rather than an optical shader engine; this
//! module takes only that design language as inspiration and
//! implements its optics originally against PlainUI's fx
//! capture contracts. No upstream code was copied.

use crate::effects::{BlurQuality, EffectConfig, EffectExt, ShadowConfig};
use crate::gpui::{ElementId, Hsla, IntoElement, Window};
use crate::motion::Interpolate;
use crate::shaders::{GLASS_FRAGMENT, ShaderConfig};
use crate::style::StyleColor;
use crate::theme::Theme;

/// Named glass material families. The kind records which preset
/// a material came from (defaults live in the preset
/// constructors); rendering is governed by the material fields.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GlassMaterialKind {
    /// User-composed material (`GlassMaterial::new` with a
    /// non-preset kind, or any material retagged via builders).
    #[default]
    Custom,
    /// Near-clear lens: tiny blur, strong edge refraction and
    /// speculars.
    Liquid,
    /// Classic frosted glass: heavy backdrop blur, soft tint.
    Frosted,
    /// Almost-clear glass: minimal blur/tint, crisp edges.
    Clear,
    /// Windows-acrylic-like: heavy blur, desaturated, grainy,
    /// mostly opaque tint.
    Acrylic,
    /// Dark smoked glass.
    Smoked,
    /// Dispersion-forward glass: strong chromatic aberration
    /// and saturated grading.
    Prismatic,
}

impl GlassMaterialKind {
    /// Parse a TOML/config name (`liquid`, `frosted`, `clear`,
    /// `acrylic`, `smoked`, `prismatic`, `custom`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<GlassMaterialKind> {
        Some(
            match name.trim().to_lowercase().replace('-', "_").as_str() {
                "custom" => GlassMaterialKind::Custom,
                "liquid" => GlassMaterialKind::Liquid,
                "frosted" => GlassMaterialKind::Frosted,
                "clear" => GlassMaterialKind::Clear,
                "acrylic" => GlassMaterialKind::Acrylic,
                "smoked" => GlassMaterialKind::Smoked,
                "prismatic" => GlassMaterialKind::Prismatic,
                _ => return None,
            },
        )
    }

    /// Stable config name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            GlassMaterialKind::Custom => "custom",
            GlassMaterialKind::Liquid => "liquid",
            GlassMaterialKind::Frosted => "frosted",
            GlassMaterialKind::Clear => "clear",
            GlassMaterialKind::Acrylic => "acrylic",
            GlassMaterialKind::Smoked => "smoked",
            GlassMaterialKind::Prismatic => "prismatic",
        }
    }
}

/// Shader tap-count tier for the glass blur (5/13/21 taps).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GlassQuality {
    /// 5-tap blur (cheapest).
    Low,
    /// 13-tap blur.
    #[default]
    Medium,
    /// 21-tap two-ring blur.
    High,
}

impl GlassQuality {
    /// Parse a TOML/config name (`low`, `medium`, `high`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<GlassQuality> {
        Some(match name.trim().to_lowercase().as_str() {
            "low" => GlassQuality::Low,
            "medium" => GlassQuality::Medium,
            "high" => GlassQuality::High,
            _ => return None,
        })
    }

    /// Stable config name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            GlassQuality::Low => "low",
            GlassQuality::Medium => "medium",
            GlassQuality::High => "high",
        }
    }

    /// Shader quality code (`u[4].z`).
    #[must_use]
    pub const fn code(self) -> f32 {
        match self {
            GlassQuality::Low => 0.0,
            GlassQuality::Medium => 1.0,
            GlassQuality::High => 2.0,
        }
    }

    /// Matching fx blur quality for the no-custom-shader
    /// fallback path.
    #[must_use]
    pub const fn blur_quality(self) -> BlurQuality {
        match self {
            GlassQuality::Low => BlurQuality::Low,
            GlassQuality::Medium => BlurQuality::Medium,
            GlassQuality::High => BlurQuality::High,
        }
    }
}

/// Glass material validation failures (reported, never silently
/// clamped away by [`GlassMaterial::validate`]; resolving still
/// sanitizes so a bad value cannot produce garbage pixels).
#[derive(Clone, Debug, PartialEq)]
pub enum GlassError {
    /// A numeric field is NaN or infinite.
    NonFinite(&'static str),
    /// A field that must be >= 0 is negative.
    Negative(&'static str),
    /// `opacity` is outside 0..=1.
    OpacityOutOfRange(f32),
}

impl core::fmt::Display for GlassError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            GlassError::NonFinite(field) => write!(f, "glass field {field} must be finite"),
            GlassError::Negative(field) => write!(f, "glass field {field} must be >= 0"),
            GlassError::OpacityOutOfRange(value) => {
                write!(f, "glass opacity must be within 0..=1 (got {value})")
            }
        }
    }
}

impl std::error::Error for GlassError {}

/// A real optical glass material (static data, `Copy` friendly).
/// Resolve against a theme with [`Self::to_effect`] and attach
/// via [`GlassExt::glass`] or any `EffectExt::effect` call.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlassMaterial {
    /// Preset family this material came from.
    pub kind: GlassMaterialKind,
    /// Surface tint (straight RGBA after theme resolve; its
    /// alpha is the tint mix strength in the shader).
    pub tint: Option<StyleColor>,
    /// Backdrop blur radius (logical px; shader tap spread).
    pub blur_radius: f32,
    /// Backdrop saturation multiplier (1.0 = unchanged).
    pub saturation: f32,
    /// Backdrop contrast around mid-grey (1.0 = unchanged).
    pub contrast: f32,
    /// Overall surface opacity multiplier (0..=1).
    pub opacity: f32,
    /// Corner radius (logical px).
    pub radius: f32,
    /// Border colour (the highlight edge ring).
    pub border_color: Option<StyleColor>,
    /// Border width (logical px).
    pub border_width: f32,
    /// Edge lens displacement (logical px at the very edge,
    /// falling off over `thickness_px`).
    pub refraction_px: f32,
    /// Slab thickness (logical px): refraction falloff width
    /// and edge occlusion depth.
    pub thickness_px: f32,
    /// Chromatic aberration amount (logical px at the corners).
    pub chromatic_px: f32,
    /// Procedural grain amount (0 = off; small values ~0.01).
    pub noise: f32,
    /// Fresnel-style edge light strength.
    pub fresnel: f32,
    /// Specular highlight strength.
    pub specular: f32,
    /// Broad sheen wash strength.
    pub sheen: f32,
    /// Edge-light band width (logical px).
    pub edge_width_px: f32,
    /// Light direction for specular terms (x right, y down;
    /// normalized in the shader).
    pub specular_dir: (f32, f32),
    /// Blur tap tier.
    pub quality: GlassQuality,
    /// Outer shadow.
    pub shadow: Option<ShadowConfig>,
    /// When true, [`Self::to_effect`] resolves to the opaque
    /// reduced-transparency surface (no backdrop sampling).
    pub reduced_transparency: bool,
}

impl Default for GlassMaterial {
    fn default() -> GlassMaterial {
        GlassMaterial::frosted()
    }
}

const fn hsla(h: f32, s: f32, l: f32, a: f32) -> StyleColor {
    StyleColor::Custom(Hsla { h, s, l, a })
}

/// Whether `colour` is one of the built-in preset "white" literals
/// (achromatic, near-white). Explicit chromatic or dark tints
/// (smoked black, prismatic blue, user colours) are *not* defaults
/// and are preserved verbatim by the theme-aware paths (E1/E8).
fn is_default_white(colour: Hsla) -> bool {
    colour.s < 0.05 && colour.l > 0.85
}

/// Radius scale from the theme's `Md` radius token relative to the
/// default token (6px), so preset radius factors (E7) reach glass:
/// a Fluent preset (0.7×) shrinks glass corners, Cupertino (2×)
/// grows them, Retro (0×) squares them. Clamped to `0.0..=4.0`;
/// non-finite token values fall back to `1.0`.
fn glass_radius_scale(theme: &Theme) -> f32 {
    let md = f32::from(theme.tokens.radius(crate::tokens::Radius::Md));
    if md.is_finite() {
        (md / 6.0).clamp(0.0, 4.0)
    } else {
        1.0
    }
}

fn scaled_glass_radius(theme: &Theme, radius: f32) -> f32 {
    let clean = crate::motion::sanitize(radius).max(0.0);
    if clean.is_finite() {
        clean * glass_radius_scale(theme)
    } else {
        clean
    }
}

impl GlassMaterial {
    /// Frosted default: 18px blur, white tint at 35% mix,
    /// saturation 1.15, mild refraction/Fresnel, 12px radius,
    /// light border, soft shadow. (Roughly the legacy
    /// `GlassConfig::new` intent, now with real optics.)
    #[must_use]
    pub fn frosted() -> GlassMaterial {
        GlassMaterial {
            kind: GlassMaterialKind::Frosted,
            tint: Some(hsla(0.0, 0.0, 1.0, 0.35)),
            blur_radius: 18.0,
            saturation: 1.15,
            contrast: 1.05,
            opacity: 0.9,
            radius: 12.0,
            border_color: Some(hsla(0.0, 0.0, 1.0, 0.35)),
            border_width: 1.0,
            refraction_px: 4.0,
            thickness_px: 8.0,
            chromatic_px: 0.4,
            noise: 0.004,
            fresnel: 0.35,
            specular: 0.25,
            sheen: 0.1,
            edge_width_px: 6.0,
            specular_dir: (-0.6, -0.8),
            quality: GlassQuality::Medium,
            shadow: Some(default_glass_shadow()),
            reduced_transparency: false,
        }
    }

    /// Custom material starting from the frosted defaults with
    /// kind [`GlassMaterialKind::Custom`].
    #[must_use]
    pub fn new() -> GlassMaterial {
        let mut material = GlassMaterial::frosted();
        material.kind = GlassMaterialKind::Custom;
        material
    }

    /// Near-clear lens: almost no blur, refraction and
    /// speculars carry the glass read.
    #[must_use]
    pub fn liquid() -> GlassMaterial {
        GlassMaterial {
            kind: GlassMaterialKind::Liquid,
            tint: Some(hsla(0.0, 0.0, 1.0, 0.12)),
            blur_radius: 2.0,
            saturation: 1.25,
            contrast: 1.08,
            opacity: 0.95,
            radius: 16.0,
            border_color: Some(hsla(0.0, 0.0, 1.0, 0.5)),
            border_width: 1.0,
            refraction_px: 14.0,
            thickness_px: 18.0,
            chromatic_px: 1.5,
            noise: 0.002,
            fresnel: 0.9,
            specular: 0.8,
            sheen: 0.25,
            edge_width_px: 6.0,
            specular_dir: (-0.6, -0.8),
            quality: GlassQuality::High,
            shadow: Some(default_glass_shadow()),
            reduced_transparency: false,
        }
    }

    /// Almost-clear glass: minimal blur and tint.
    #[must_use]
    pub fn clear() -> GlassMaterial {
        GlassMaterial {
            kind: GlassMaterialKind::Clear,
            tint: Some(hsla(0.0, 0.0, 1.0, 0.06)),
            blur_radius: 0.6,
            saturation: 1.1,
            contrast: 1.02,
            opacity: 0.98,
            radius: 12.0,
            border_color: Some(hsla(0.0, 0.0, 1.0, 0.45)),
            border_width: 1.0,
            refraction_px: 6.0,
            thickness_px: 10.0,
            chromatic_px: 0.8,
            noise: 0.0,
            fresnel: 0.5,
            specular: 0.4,
            sheen: 0.12,
            edge_width_px: 5.0,
            specular_dir: (-0.6, -0.8),
            quality: GlassQuality::Medium,
            shadow: Some(default_glass_shadow()),
            reduced_transparency: false,
        }
    }

    /// Windows-acrylic-like: heavy blur, desaturated, fine
    /// grain, mostly-opaque tint.
    #[must_use]
    pub fn acrylic() -> GlassMaterial {
        GlassMaterial {
            kind: GlassMaterialKind::Acrylic,
            tint: Some(hsla(0.0, 0.0, 0.92, 0.55)),
            blur_radius: 26.0,
            saturation: 0.9,
            contrast: 1.0,
            opacity: 0.96,
            radius: 10.0,
            border_color: Some(hsla(0.0, 0.0, 1.0, 0.3)),
            border_width: 1.0,
            refraction_px: 2.0,
            thickness_px: 4.0,
            chromatic_px: 0.2,
            noise: 0.012,
            fresnel: 0.2,
            specular: 0.15,
            sheen: 0.06,
            edge_width_px: 8.0,
            specular_dir: (-0.6, -0.8),
            quality: GlassQuality::Medium,
            shadow: Some(default_glass_shadow()),
            reduced_transparency: false,
        }
    }

    /// Dark smoked glass.
    #[must_use]
    pub fn smoked() -> GlassMaterial {
        GlassMaterial {
            kind: GlassMaterialKind::Smoked,
            tint: Some(hsla(0.0, 0.0, 0.0, 0.45)),
            blur_radius: 10.0,
            saturation: 0.85,
            contrast: 1.1,
            opacity: 0.94,
            radius: 12.0,
            border_color: Some(hsla(0.0, 0.0, 1.0, 0.28)),
            border_width: 1.0,
            refraction_px: 5.0,
            thickness_px: 8.0,
            chromatic_px: 0.5,
            noise: 0.006,
            fresnel: 0.45,
            specular: 0.5,
            sheen: 0.15,
            edge_width_px: 6.0,
            specular_dir: (-0.6, -0.8),
            quality: GlassQuality::Medium,
            shadow: Some(default_glass_shadow()),
            reduced_transparency: false,
        }
    }

    /// Dispersion-forward glass: strong chromatic aberration,
    /// saturated grading, bright edge optics.
    #[must_use]
    pub fn prismatic() -> GlassMaterial {
        GlassMaterial {
            kind: GlassMaterialKind::Prismatic,
            tint: Some(hsla(210.0, 0.2, 0.9, 0.18)),
            blur_radius: 6.0,
            saturation: 1.5,
            contrast: 1.12,
            opacity: 0.95,
            radius: 14.0,
            border_color: Some(hsla(0.0, 0.0, 1.0, 0.5)),
            border_width: 1.0,
            refraction_px: 10.0,
            thickness_px: 12.0,
            chromatic_px: 4.5,
            noise: 0.003,
            fresnel: 1.0,
            specular: 1.0,
            sheen: 0.3,
            edge_width_px: 7.0,
            specular_dir: (-0.6, -0.8),
            quality: GlassQuality::High,
            shadow: Some(default_glass_shadow()),
            reduced_transparency: false,
        }
    }

    /// Convert a legacy [`crate::effects::GlassConfig`] preset
    /// (its saturation field, previously stored but never
    /// rendered, becomes a real grading term here).
    #[must_use]
    pub fn from_legacy(legacy: &crate::effects::GlassConfig) -> GlassMaterial {
        let mut material = GlassMaterial::frosted();
        material.kind = GlassMaterialKind::Custom;
        material.blur_radius = legacy.backdrop_blur;
        material.saturation = legacy.saturation;
        material.opacity = legacy.opacity;
        material.radius = legacy.radius;
        material.tint = legacy.tint;
        material.border_color = legacy.border_color;
        material.shadow = legacy.shadow;
        material
    }

    /// Preset by kind (`Custom` resolves to [`Self::new`]).
    #[must_use]
    pub fn preset(kind: GlassMaterialKind) -> GlassMaterial {
        match kind {
            GlassMaterialKind::Custom => GlassMaterial::new(),
            GlassMaterialKind::Liquid => GlassMaterial::liquid(),
            GlassMaterialKind::Frosted => GlassMaterial::frosted(),
            GlassMaterialKind::Clear => GlassMaterial::clear(),
            GlassMaterialKind::Acrylic => GlassMaterial::acrylic(),
            GlassMaterialKind::Smoked => GlassMaterial::smoked(),
            GlassMaterialKind::Prismatic => GlassMaterial::prismatic(),
        }
    }

    /// Surface tint.
    #[must_use]
    pub const fn tint(mut self, tint: StyleColor) -> GlassMaterial {
        self.tint = Some(tint);
        self
    }

    /// Backdrop blur radius (logical px).
    #[must_use]
    pub const fn blur(mut self, radius_px: f32) -> GlassMaterial {
        self.blur_radius = radius_px;
        self
    }

    /// Backdrop saturation multiplier.
    #[must_use]
    pub const fn saturation(mut self, value: f32) -> GlassMaterial {
        self.saturation = value;
        self
    }

    /// Backdrop contrast multiplier.
    #[must_use]
    pub const fn contrast(mut self, value: f32) -> GlassMaterial {
        self.contrast = value;
        self
    }

    /// Overall opacity multiplier (0..=1).
    #[must_use]
    pub const fn opacity(mut self, value: f32) -> GlassMaterial {
        self.opacity = value;
        self
    }

    /// Corner radius (logical px).
    #[must_use]
    pub const fn radius(mut self, value: f32) -> GlassMaterial {
        self.radius = value;
        self
    }

    /// Border colour + width (the highlight edge ring).
    #[must_use]
    pub const fn border(mut self, color: StyleColor, width_px: f32) -> GlassMaterial {
        self.border_color = Some(color);
        self.border_width = width_px;
        self
    }

    /// Edge lens displacement (logical px).
    #[must_use]
    pub const fn refraction(mut self, px: f32) -> GlassMaterial {
        self.refraction_px = px;
        self
    }

    /// Slab thickness (logical px).
    #[must_use]
    pub const fn thickness(mut self, px: f32) -> GlassMaterial {
        self.thickness_px = px;
        self
    }

    /// Chromatic aberration amount (logical px).
    #[must_use]
    pub const fn chromatic(mut self, px: f32) -> GlassMaterial {
        self.chromatic_px = px;
        self
    }

    /// Procedural grain amount.
    #[must_use]
    pub const fn noise(mut self, value: f32) -> GlassMaterial {
        self.noise = value;
        self
    }

    /// Fresnel edge-light strength.
    #[must_use]
    pub const fn fresnel(mut self, value: f32) -> GlassMaterial {
        self.fresnel = value;
        self
    }

    /// Specular highlight strength.
    #[must_use]
    pub const fn specular(mut self, value: f32) -> GlassMaterial {
        self.specular = value;
        self
    }

    /// Broad sheen wash strength.
    #[must_use]
    pub const fn sheen(mut self, value: f32) -> GlassMaterial {
        self.sheen = value;
        self
    }

    /// Specular light direction (x right, y down).
    #[must_use]
    pub const fn specular_dir(mut self, x: f32, y: f32) -> GlassMaterial {
        self.specular_dir = (x, y);
        self
    }

    /// Blur tap tier.
    #[must_use]
    pub const fn quality(mut self, quality: GlassQuality) -> GlassMaterial {
        self.quality = quality;
        self
    }

    /// Outer shadow.
    #[must_use]
    pub const fn shadow(mut self, shadow: ShadowConfig) -> GlassMaterial {
        self.shadow = Some(shadow);
        self
    }

    /// Force the reduced-transparency (opaque) resolution.
    #[must_use]
    pub const fn reduced_transparency(mut self, reduced: bool) -> GlassMaterial {
        self.reduced_transparency = reduced;
        self
    }

    /// Static validation (no GPU): every numeric field finite,
    /// sizes non-negative, opacity within 0..=1.
    ///
    /// # Errors
    ///
    /// Returns the first [`GlassError`] found (non-finite field,
    /// negative size, or opacity outside 0..=1).
    pub fn validate(&self) -> Result<(), GlassError> {
        let fields: [(&'static str, f32); 13] = [
            ("blur_radius", self.blur_radius),
            ("saturation", self.saturation),
            ("contrast", self.contrast),
            ("opacity", self.opacity),
            ("radius", self.radius),
            ("border_width", self.border_width),
            ("refraction_px", self.refraction_px),
            ("thickness_px", self.thickness_px),
            ("chromatic_px", self.chromatic_px),
            ("noise", self.noise),
            ("fresnel", self.fresnel),
            ("specular", self.specular),
            ("sheen", self.sheen),
        ];
        for (name, value) in fields {
            if !value.is_finite() {
                return Err(GlassError::NonFinite(name));
            }
            if name != "opacity" && value < 0.0 {
                return Err(GlassError::Negative(name));
            }
        }
        if !(0.0..=1.0).contains(&self.opacity) {
            return Err(GlassError::OpacityOutOfRange(self.opacity));
        }
        if !self.specular_dir.0.is_finite() || !self.specular_dir.1.is_finite() {
            return Err(GlassError::NonFinite("specular_dir"));
        }
        Ok(())
    }

    /// Theme-aware tint (E1/E8): a built-in default-white tint is
    /// re-derived from the theme's `SurfaceElevated` role (dark in
    /// dark mode, light-tinted in light mode), keeping the preset's
    /// alpha as the mix strength. Explicit chromatic/dark tints
    /// resolve verbatim.
    #[must_use]
    pub fn themed_tint(&self, theme: &Theme) -> Option<Hsla> {
        self.tint.map(|color| {
            let resolved = color.resolve(theme);
            if is_default_white(resolved) {
                Hsla {
                    a: resolved.a,
                    ..theme.colors.surface_elevated
                }
            } else {
                resolved
            }
        })
    }

    /// Theme-aware border colour (E8): a built-in default-white
    /// border is re-derived from the theme's `Border` role at the
    /// preset alpha; explicit colours resolve verbatim.
    #[must_use]
    pub fn themed_border(&self, theme: &Theme) -> Option<StyleColor> {
        self.border_color.map(|color| {
            let resolved = color.resolve(theme);
            if is_default_white(resolved) {
                StyleColor::Custom(Hsla {
                    a: resolved.a,
                    ..theme.colors.border
                })
            } else {
                color
            }
        })
    }

    /// Resolved custom shader for this material (tint resolved
    /// against `theme`; numeric fields sanitized/clamped).
    #[must_use]
    pub fn to_shader(&self, theme: &Theme) -> ShaderConfig {
        let tint = self.themed_tint(theme).unwrap_or_default();
        let rgba: crate::gpui::Rgba = tint.into();
        let clean = |value: f32, lo: f32, hi: f32| -> f32 {
            if value.is_finite() {
                value.clamp(lo, hi)
            } else {
                lo
            }
        };
        ShaderConfig::new(GLASS_FRAGMENT)
            .uniform(0, [rgba.r, rgba.g, rgba.b, rgba.a])
            .uniform(
                1,
                [
                    clean(self.blur_radius, 0.0, 48.0),
                    clean(self.saturation, 0.0, 3.0),
                    clean(self.contrast, 0.0, 3.0),
                    clean(self.opacity, 0.0, 1.0),
                ],
            )
            .uniform(
                2,
                [
                    clean(self.refraction_px, 0.0, 64.0),
                    clean(self.thickness_px, 0.0, 128.0),
                    clean(self.chromatic_px, 0.0, 16.0),
                    clean(self.noise, 0.0, 0.25),
                ],
            )
            .uniform(
                3,
                [
                    clean(self.fresnel, 0.0, 2.0),
                    clean(self.specular, 0.0, 2.0),
                    clean(self.sheen, 0.0, 2.0),
                    clean(self.edge_width_px, 0.5, 64.0),
                ],
            )
            .uniform(
                4,
                [
                    clean(self.specular_dir.0, -1.0, 1.0),
                    clean(self.specular_dir.1, -1.0, 1.0),
                    self.quality.code(),
                    0.0,
                ],
            )
    }

    /// Resolve to an opaque reduced-transparency effect: tinted
    /// surface (alpha lifted to at least 0.92), border, radius,
    /// shadow — no backdrop sampling of any kind. Default-white
    /// preset tints/borders are re-derived from the theme's
    /// `SurfaceElevated`/`Border` roles (E1), so reduced glass is
    /// dark-tinted in dark mode instead of locking to white.
    #[must_use]
    pub fn to_effect_reduced(&self, theme: &Theme) -> EffectConfig {
        self.reduced_effect(theme, 0.92)
    }

    /// Resolve to a flat, fully opaque (`alpha = 1.0`) high-contrast surface
    /// using `SurfaceElevated` + a crisp opaque `Border`, skipping all
    /// backdrop blur, custom shader, shadow, and GPU capture work.
    #[must_use]
    pub fn to_effect_high_contrast(&self, theme: &Theme) -> EffectConfig {
        let surface = Hsla {
            a: 1.0,
            ..theme.colors.surface_elevated
        };
        let border = Hsla {
            a: 1.0,
            ..theme.colors.border
        };
        EffectConfig::new()
            .background(StyleColor::Custom(surface))
            .radius(scaled_glass_radius(theme, self.radius))
            .border(
                StyleColor::Custom(border),
                crate::motion::sanitize(self.border_width).max(1.0),
            )
    }

    fn reduced_effect(&self, theme: &Theme, min_alpha: f32) -> EffectConfig {
        let mut tint = self.themed_tint(theme).unwrap_or_default();
        tint.a = tint.a.max(min_alpha);
        let mut effect = EffectConfig::new()
            .background(StyleColor::Custom(tint))
            .radius(scaled_glass_radius(theme, self.radius));
        if let Some(color) = self.themed_border(theme) {
            effect = effect.border(color, crate::motion::sanitize(self.border_width).max(0.0));
        }
        if let Some(shadow) = self.shadow {
            effect = effect.shadow(shadow);
        }
        effect
    }

    /// Resolve against `theme` with explicit `reduced_transparency` and
    /// `high_contrast` flags.
    ///
    /// When `high_contrast` is true, forces a flat `alpha = 1.0` opaque
    /// fallback ([`Self::to_effect_high_contrast`]) with no backdrop blur or
    /// custom shader capture.
    #[must_use]
    pub fn resolve_with_high_contrast(
        &self,
        theme: &Theme,
        reduced_transparency: bool,
        high_contrast: bool,
    ) -> EffectConfig {
        if high_contrast {
            return self.to_effect_high_contrast(theme);
        }
        if reduced_transparency || self.reduced_transparency {
            return self.to_effect_reduced(theme);
        }
        let blur = crate::motion::sanitize(self.blur_radius).max(0.0);
        let refr = crate::motion::sanitize(self.refraction_px).max(0.0);
        let chroma = crate::motion::sanitize(self.chromatic_px).max(0.0);
        let trigger = (blur + refr + chroma + 1.0).max(1.0);
        let mut effect = EffectConfig::new()
            .backdrop_blur(trigger)
            .blur_quality(self.quality.blur_quality())
            .custom_shader(self.to_shader(theme))
            .radius(scaled_glass_radius(theme, self.radius));
        if let Some(tint) = self.themed_tint(theme) {
            effect = effect.background(StyleColor::Custom(tint));
        }
        if let Some(color) = self.themed_border(theme) {
            effect = effect.border(color, crate::motion::sanitize(self.border_width).max(0.0));
        }
        if let Some(shadow) = self.shadow {
            effect = effect.shadow(shadow);
        }
        effect
    }

    /// Resolve against `theme` with an explicit
    /// reduced-transparency override (the material's own
    /// `reduced_transparency` flag applies when this is not
    /// called). When high contrast is active (via
    /// [`crate::accessibility::effective_high_contrast`]), automatically
    /// falls back to a flat `alpha = 1.0` opaque surface with zero backdrop
    /// blur or capture cost. Full resolution sets a backdrop blur trigger
    /// sized to cover every shader tap (blur + refraction +
    /// chromatic excursions), the glass shader, radius, border
    /// and shadow; on renderers without custom shaders the fx
    /// backdrop path renders the blur composition instead.
    #[must_use]
    pub fn resolve(&self, theme: &Theme, reduced_transparency: bool) -> EffectConfig {
        self.resolve_with_high_contrast(
            theme,
            reduced_transparency,
            crate::accessibility::effective_high_contrast(),
        )
    }

    /// Resolve against `theme`, honouring the material's own
    /// `reduced_transparency` flag and active high-contrast state.
    #[must_use]
    pub fn to_effect(&self, theme: &Theme) -> EffectConfig {
        self.resolve(theme, false)
    }

    /// Capability-aware resolve (E2): when high contrast is active, forces the
    /// `alpha = 1.0` opaque fallback regardless of capabilities; otherwise
    /// when `capabilities` report `tint_only` (no fx backdrop path on the
    /// window), the surface is compensated to a visible
    /// `SurfaceElevated`-derived tint at alpha >= 0.85. With backdrop support
    /// this is exactly [`Self::resolve`].
    #[must_use]
    pub fn resolve_with_capabilities(
        &self,
        theme: &Theme,
        reduced_transparency: bool,
        capabilities: GlassCapabilities,
    ) -> EffectConfig {
        if crate::accessibility::effective_high_contrast() {
            return self.to_effect_high_contrast(theme);
        }
        if capabilities.tint_only && !reduced_transparency && !self.reduced_transparency {
            return self.reduced_effect(theme, 0.85);
        }
        self.resolve_with_high_contrast(theme, reduced_transparency, false)
    }

    /// Interpolate toward `other` (numeric fields and colours
    /// lerp; kind/quality/shadow/flags step at t >= 0.5) —
    /// the motion integration point for animated materials.
    #[must_use]
    pub fn lerp(&self, other: &GlassMaterial, t: f32) -> GlassMaterial {
        let t = crate::motion::sanitize(t).clamp(0.0, 1.0);
        let step = t >= 0.5;
        let pick = |from: GlassMaterialKind, to: GlassMaterialKind| {
            if step { to } else { from }
        };
        let tint = match (self.tint, other.tint) {
            (Some(a), Some(b)) => Some(a.interpolate(b, t)),
            (Some(_), None) if !step => self.tint,
            (None, Some(_)) if step => other.tint,
            (a, _) => a,
        };
        GlassMaterial {
            kind: pick(self.kind, other.kind),
            tint,
            blur_radius: self.blur_radius.interpolate(other.blur_radius, t),
            saturation: self.saturation.interpolate(other.saturation, t),
            contrast: self.contrast.interpolate(other.contrast, t),
            opacity: self.opacity.interpolate(other.opacity, t),
            radius: self.radius.interpolate(other.radius, t),
            border_color: match (self.border_color, other.border_color) {
                (Some(a), Some(b)) => Some(a.interpolate(b, t)),
                (Some(_), None) if !step => self.border_color,
                (None, Some(_)) if step => other.border_color,
                (a, _) => a,
            },
            border_width: self.border_width.interpolate(other.border_width, t),
            refraction_px: self.refraction_px.interpolate(other.refraction_px, t),
            thickness_px: self.thickness_px.interpolate(other.thickness_px, t),
            chromatic_px: self.chromatic_px.interpolate(other.chromatic_px, t),
            noise: self.noise.interpolate(other.noise, t),
            fresnel: self.fresnel.interpolate(other.fresnel, t),
            specular: self.specular.interpolate(other.specular, t),
            sheen: self.sheen.interpolate(other.sheen, t),
            edge_width_px: self.edge_width_px.interpolate(other.edge_width_px, t),
            specular_dir: (
                self.specular_dir.0.interpolate(other.specular_dir.0, t),
                self.specular_dir.1.interpolate(other.specular_dir.1, t),
            ),
            quality: if step { other.quality } else { self.quality },
            shadow: if step { other.shadow } else { self.shadow },
            reduced_transparency: if step {
                other.reduced_transparency
            } else {
                self.reduced_transparency
            },
        }
    }
}

impl Interpolate for GlassMaterial {
    fn interpolate(self, other: Self, t: f32) -> Self {
        self.lerp(&other, t)
    }
}

fn default_glass_shadow() -> ShadowConfig {
    // No explicit colour (E8): resolves to the theme's `Shadow` role
    // (0.18 light / 0.5 dark) instead of a baked black 0.12 literal.
    ShadowConfig::new().offset(0.0, 4.0).blur(16.0)
}

/// Which glass optical terms actually render on `window`
/// (capability truth, never assumed).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GlassCapabilities {
    /// Full optics (blur + refraction + dispersion + fresnel)
    /// via the built-in custom shader (DirectX).
    pub custom_optics: bool,
    /// Backdrop blur composition via the fx path (DirectX on
    /// Windows only in this tree; unavailable on Metal/Blade).
    pub backdrop_blur: bool,
    /// Only the translucent tint composition renders (Metal,
    /// and any platform reporting fx unavailable).
    pub tint_only: bool,
}

/// Capability facts for glass on `window`.
#[must_use]
pub fn glass_capabilities(window: &Window) -> GlassCapabilities {
    let backdrop_blur = window.fx_supported();
    let custom_optics = window.custom_shaders_supported();
    GlassCapabilities {
        custom_optics,
        backdrop_blur,
        tint_only: !backdrop_blur,
    }
}

/// Extension trait: attach a [`GlassMaterial`] to any element
/// (`id` is the wrapper identity, unique among siblings).
pub trait GlassExt: Sized {
    /// Attach glass resolved against `theme`.
    fn glass(
        self,
        id: impl Into<ElementId>,
        material: GlassMaterial,
        theme: &Theme,
    ) -> crate::effects::Effect<Self>;
    /// Attach glass with an explicit reduced-transparency
    /// override (true forces the opaque surface).
    fn glass_resolved(
        self,
        id: impl Into<ElementId>,
        material: GlassMaterial,
        theme: &Theme,
        reduced_transparency: bool,
    ) -> crate::effects::Effect<Self>;
    /// Attach a named material from the active config
    /// (`[glass.<name>]` /
    /// [`crate::config::PlainUIConfig::glass_material_preset`]);
    /// an unknown name resolves to the frosted preset
    /// (documented fallback — never a panic).
    fn glass_preset(
        self,
        id: impl Into<ElementId>,
        name: &str,
        theme: &Theme,
    ) -> crate::effects::Effect<Self>;
}

impl<E> GlassExt for E
where
    E: IntoElement + 'static,
{
    fn glass(
        self,
        id: impl Into<ElementId>,
        material: GlassMaterial,
        theme: &Theme,
    ) -> crate::effects::Effect<Self> {
        self.effect(id, material.to_effect(theme))
    }

    fn glass_resolved(
        self,
        id: impl Into<ElementId>,
        material: GlassMaterial,
        theme: &Theme,
        reduced_transparency: bool,
    ) -> crate::effects::Effect<Self> {
        self.effect(id, material.resolve(theme, reduced_transparency))
    }

    fn glass_preset(
        self,
        id: impl Into<ElementId>,
        name: &str,
        theme: &Theme,
    ) -> crate::effects::Effect<Self> {
        let material = crate::config::current()
            .glass_material_named(name)
            .unwrap_or_else(GlassMaterial::frosted);
        self.effect(id, material.to_effect(theme))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessibility::HighContrastPreference;
    use crate::config::{PlainUIConfig, with_scoped_config};
    use std::rc::Rc;

    #[test]
    fn high_contrast_forces_opaque_surface_without_blur_or_shader() {
        for theme in [Theme::high_contrast_dark(), Theme::high_contrast_light()] {
            for material in [
                GlassMaterial::frosted(),
                GlassMaterial::liquid(),
                GlassMaterial::clear(),
            ] {
                let effect = material.resolve_with_high_contrast(&theme, false, true);
                assert!(
                    effect.backdrop_blur.is_none(),
                    "high-contrast glass must skip backdrop blur"
                );
                assert!(
                    effect.custom_shader.is_none(),
                    "high-contrast glass must skip custom shader capture"
                );
                assert!(
                    effect.shadows.iter().all(Option::is_none),
                    "high-contrast glass must omit translucent shadows"
                );
                let bg = effect.background.map_or_default(|c| c.resolve(&theme));
                assert!(
                    (bg.a - 1.0).abs() < f32::EPSILON,
                    "high-contrast glass background alpha must be 1.0, got {}",
                    bg.a
                );
                assert_eq!(
                    bg,
                    Hsla {
                        a: 1.0,
                        ..theme.colors.surface_elevated
                    }
                );
                assert!(
                    effect.border_width.is_some_and(|w| w >= 1.0),
                    "high-contrast glass must keep a crisp border width"
                );
                assert!(
                    effect
                        .border_color
                        .is_some_and(|c| (c.resolve(&theme).a - 1.0).abs() < f32::EPSILON),
                    "high-contrast glass border colour must be opaque"
                );
            }
        }
    }

    #[test]
    fn resolve_and_capabilities_respect_scoped_high_contrast_config() {
        let theme = Theme::high_contrast_dark();
        let material = GlassMaterial::clear();

        let mut hc_on = PlainUIConfig::new();
        hc_on.accessibility.high_contrast = HighContrastPreference::On;
        let hc_on = Rc::new(hc_on);

        let (resolved, with_caps) = with_scoped_config(&hc_on, || {
            let a = material.resolve(&theme, false);
            let b = material.resolve_with_capabilities(
                &theme,
                false,
                GlassCapabilities {
                    custom_optics: false,
                    backdrop_blur: false,
                    tint_only: true,
                },
            );
            (a, b)
        });
        assert!(resolved.backdrop_blur.is_none());
        assert!(resolved.custom_shader.is_none());
        assert!(
            (resolved.background.map_or(0.0, |c| c.resolve(&theme).a) - 1.0).abs() < f32::EPSILON
        );
        assert_eq!(resolved, with_caps);

        let mut hc_off = PlainUIConfig::new();
        hc_off.accessibility.high_contrast = HighContrastPreference::Off;
        let hc_off = Rc::new(hc_off);
        let live = with_scoped_config(&hc_off, || material.resolve(&theme, false));
        assert!(live.backdrop_blur.is_some());
        assert!(live.custom_shader.is_some());
    }
}
