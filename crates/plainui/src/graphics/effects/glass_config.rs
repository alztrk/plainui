//! glass_config (split from `effects.rs`; see the parent module docs).

use crate::motion::sanitize;
use crate::style::StyleColor;
use crate::theme::Theme;
use gpui::Hsla;

use super::config::*;
use super::transform_filter::*;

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

    /// Theme-aware [`Self::to_effect`] (E7/E8): the default white
    /// tint/border literals are re-derived from the theme's
    /// `SurfaceElevated`/`Border` roles, the baked black 0.12
    /// default shadow colour falls back to the theme `Shadow` role,
    /// and the radius is scaled by the theme's `Md` radius token
    /// relative to the default 6px. Explicit user colours are kept
    /// verbatim. The theme-less [`Self::to_effect`] is unchanged.
    #[must_use]
    pub fn to_effect_themed(self, theme: &Theme) -> EffectConfig {
        let is_default_white = |color: StyleColor| -> bool {
            let resolved = color.resolve(theme);
            resolved.s < 0.05 && resolved.l > 0.85
        };
        let with_role_alpha =
            |base: Hsla, alpha: f32| StyleColor::Custom(Hsla { a: alpha, ..base });
        let tint = match self.tint {
            Some(color) if !is_default_white(color) => color,
            _ => with_role_alpha(theme.colors.surface_elevated, 0.55),
        };
        let md = f32::from(theme.tokens.radius(crate::tokens::Radius::Md));
        let scale = if md.is_finite() {
            (md / 6.0).clamp(0.0, 4.0)
        } else {
            1.0
        };
        let mut effect = EffectConfig::new()
            .background(tint)
            .opacity(self.opacity)
            .radius(self.radius * scale)
            .backdrop_blur(self.backdrop_blur);
        if self.saturation.is_finite() && (self.saturation - 1.0).abs() > f32::EPSILON {
            effect = effect.color_filter(
                ColorFilterConfig::new().saturate(sanitize(self.saturation).max(0.0)),
            );
        }
        if let Some(color) = self.border_color {
            let border = if is_default_white(color) {
                with_role_alpha(theme.colors.border, color.resolve(theme).a)
            } else {
                color
            };
            effect = effect.border(border, 1.0);
        }
        if let Some(mut shadow) = self.shadow {
            // The baked preset shadow (black 0.12) defers to the
            // theme `Shadow` role; explicit colours are kept.
            if let Some(StyleColor::Custom(colour)) = shadow.color
                && colour.h.abs() < f32::EPSILON
                && colour.s.abs() < f32::EPSILON
                && colour.l.abs() < f32::EPSILON
                && (colour.a - 0.12).abs() < 1e-6
            {
                shadow.color = None;
            }
            effect = effect.shadow(shadow);
        }
        effect
    }
}
