//! glass_config (split from `effects.rs`; see the parent module docs).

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
use super::gradient::*;
use super::transform_filter::*;
use super::transition::*;
use super::view::*;
use super::*;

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
