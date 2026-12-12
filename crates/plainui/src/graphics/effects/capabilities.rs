//! capabilities (split from `effects.rs`; see the parent module docs).

use crate::motion::sanitize;
use crate::style::StyleColor;
use gpui::Window;

use super::transform_filter::*;

/// What the pinned GPUI renderer can actually render.
/// Query before applying an effect that needs a missing
/// capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent renderer capability flags
pub struct EffectCapabilities {
    /// Two-stop linear gradients.
    pub linear_gradient: bool,
    /// Multiple box shadows.
    pub multiple_shadows: bool,
    /// Opacity.
    pub opacity: bool,
    /// Paint translation.
    pub translate: bool,
    /// Scale transform. Not in the GPUI public API; rendered
    /// on fx-supported windows (the fx capture composite applies
    /// the transform matrix — see `EffectView`/`AnimatedView`).
    pub scale: bool,
    /// Rotation transform (same fx gating as `scale`).
    pub rotate: bool,
    /// Blur (not in GPUI public API; fx path only).
    pub blur: bool,
    /// Backdrop blur (not in GPUI public API; fx path only).
    pub backdrop_blur: bool,
    /// Procedural GPU radial gradients (not in GPUI public
    /// API; fx path). `EffectView` also renders radial shapes via
    /// its cached-texture fallback on non-fx windows.
    pub radial_gradient: bool,
    /// Colour filters (not in GPUI public API; fx composite
    /// path only — skipped on non-fx windows).
    pub color_filter: bool,
}

impl EffectCapabilities {
    /// Capabilities by target platform (window-less baseline aligned
    /// with [`crate::rendering::RendererCapabilities::current`]: fx
    /// capture/composite is DirectX/Windows in this tree, while
    /// non-Windows platforms report fx-gated capabilities unavailable;
    /// concrete window state is reported by [`Self::for_window`]).
    #[must_use]
    pub const fn current() -> EffectCapabilities {
        let fx = cfg!(windows);
        EffectCapabilities {
            linear_gradient: true,
            multiple_shadows: true,
            opacity: true,
            translate: true,
            scale: fx,
            rotate: fx,
            blur: fx,
            backdrop_blur: fx,
            radial_gradient: fx,
            color_filter: fx,
        }
    }

    /// Whether every part of `transform` can be rendered.
    #[must_use]
    #[allow(clippy::float_cmp)] // exact identity-transform (scale 1.0 / rotate 0.0) checks
    pub fn supports_transform(self, transform: TransformConfig) -> bool {
        (transform.scale == 1.0 || self.scale) && (transform.rotate_deg == 0.0 || self.rotate)
    }

    /// Whether `filter` can be rendered (only identity today).
    #[must_use]
    pub fn supports_filter(self, filter: ColorFilterConfig) -> bool {
        filter.is_identity() || self.color_filter
    }

    /// Window-aware capabilities: scale/rotation transforms,
    /// procedural radial gradients, blur, backdrop blur and
    /// colour filters follow the window renderer's fx support
    /// (vendored GPUI DirectX capture composite on Windows —
    /// the only vendored fx renderer in this tree — the same
    /// gating `RendererCapabilities::current_for` applies to
    /// `subtree_transform`). On fx-supported windows `EffectView`
    /// composites scale/rotate (and skew) through the capture
    /// matrix and `AnimatedView` paints scale/rotation the same
    /// way; on non-fx windows those parts stay capability-gated
    /// (computed/reported, not rendered).
    #[must_use]
    pub fn for_window(window: &Window) -> EffectCapabilities {
        let fx = window.fx_supported();
        EffectCapabilities {
            linear_gradient: true,
            multiple_shadows: true,
            opacity: true,
            translate: true,
            scale: fx,
            rotate: fx,
            blur: fx,
            backdrop_blur: fx,
            radial_gradient: fx,
            color_filter: fx,
        }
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
