//! Visual Effects Engine: shared gradients, layered shadows,
//! glass/glow compositions, transforms, and colour filters for
//! every PlainUI component and raw GPUI element.
//!
//! Capability truth (GPUI 0.2.2 public API, verified in source):
//! **real** — linear gradients (two-stop `Background`, angle in
//! degrees clockwise from top), multiple box shadows (the
//! `box_shadow` list), opacity, paint translation (element
//! offset), borders and corner radii. **Not exposed** — scale /
//! rotation transforms, blur, backdrop blur, radial gradients,
//! and colour-filter primitives. Those are modelled as
//! [`TransformConfig`] / [`ColorFilterConfig`] data and reported
//! by [`EffectCapabilities::current`]; configs carrying them are
//! accepted (so TOML and code stay forward-compatible) but the
//! unsupported parts are *skipped, never faked* — no CSS-style
//! filter string is silently dropped into a no-op that looks
//! supported. "Glass" is therefore a documented composition
//! (translucent surface + border + soft shadow), never a blurred
//! backdrop; "glow" is layered same-colour shadows. See
//! `RENDERING_CAPABILITIES.md`.
//!
//! Precedence: [`EffectConfig`] values compose field-wise
//! ([`EffectConfig::merged`]); explicit builders win over
//! component-config effects, which win over TOML
//! `[components.*]` defaults, which win over the built-in
//! defaults (none). Disabled/loading components: effects are
//! surface data — components that skip motion while disabled
//! (Button) also skip their configured effect wrapper.

use crate::effects::GradientDirection::*;
use crate::motion::sanitize;
use crate::style::StyleColor;
use crate::theme::Theme;
use crate::tokens::ShadowLevel;
use gpui::{
    AbsoluteLength, AnyElement, App, Background, Bounds, BoxShadow, Display, Element, ElementId,
    GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId, Pixels, Position, Refineable,
    Style as GpuiStyle, StyleRefinement, Styled, Window, linear_color_stop, linear_gradient, point,
    px,
};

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
            && self.opacity == 1.0
    }

    /// The rendered translation (logical px).
    #[must_use]
    pub fn offset(self) -> (f32, f32) {
        (sanitize(self.translate_x), sanitize(self.translate_y))
    }
}

/// Colour-filter intent. GPUI 0.2.2 exposes no filter
/// primitives, so filters are stored configuration only: they
/// round-trip through TOML/code and are reported unsupported by
/// [`EffectCapabilities`], but they do not change pixels. This
/// is deliberate — silently pretending a filter applied would
/// be a fake API.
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
        }
    }
}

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
        }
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
}

/// Reusable surface-effect stack (static data, `Copy` friendly:
/// at most four shadows).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EffectConfig {
    /// Linear gradient background (wins over `background`).
    pub gradient: Option<GradientConfig>,
    /// Solid background colour.
    pub background: Option<StyleColor>,
    /// Shadow layers (max 4; extras ignored by the builder).
    pub shadows: [Option<ShadowConfig>; 4],
    /// Opacity multiplier (0..1, clamped at resolve).
    pub opacity: Option<f32>,
    /// Uniform corner radius (logical px).
    pub radius: Option<f32>,
    /// Border colour.
    pub border_color: Option<StyleColor>,
    /// Border width (logical px, uniform).
    pub border_width: Option<f32>,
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
            gradient: None,
            background: None,
            shadows: [None, None, None, None],
            opacity: None,
            radius: None,
            border_color: None,
            border_width: None,
            translate_x: 0.0,
            translate_y: 0.0,
        }
    }

    /// Linear gradient background.
    #[must_use]
    pub const fn gradient(mut self, gradient: GradientConfig) -> EffectConfig {
        self.gradient = Some(gradient);
        self
    }

    /// Solid background colour.
    #[must_use]
    pub const fn background(mut self, color: StyleColor) -> EffectConfig {
        self.background = Some(color);
        self
    }

    /// Add a shadow layer (max 4).
    #[must_use]
    pub const fn shadow(mut self, shadow: ShadowConfig) -> EffectConfig {
        let mut i = 0;
        while i < 4 {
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

    /// Border colour + uniform width.
    #[must_use]
    pub const fn border(mut self, color: StyleColor, width_px: f32) -> EffectConfig {
        self.border_color = Some(color);
        self.border_width = Some(width_px);
        self
    }

    /// Paint translation (logical px).
    #[must_use]
    pub const fn translate(mut self, x: f32, y: f32) -> EffectConfig {
        self.translate_x = x;
        self.translate_y = y;
        self
    }

    /// Glass composition: translucent surface + light border +
    /// soft shadow. This is *not* a backdrop blur (GPUI 0.2.2
    /// has none) — content behind the surface is not blurred.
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
    /// shadow layers append up to the 4-layer cap).
    #[must_use]
    pub fn merged(self, other: EffectConfig) -> EffectConfig {
        let mut out = self;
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
        self.gradient.is_none()
            && self.background.is_none()
            && self.shadows.iter().all(Option::is_none)
            && self.opacity.is_none()
            && self.radius.is_none()
            && self.border_color.is_none()
            && self.border_width.is_none()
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
        let mut out = Vec::new();
        for shadow in self.shadows.iter().flatten() {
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
    if let Some(background) = config.to_background(theme) {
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
    element
}

/// Custom element backing [`EffectExt`]: applies the effect stack
/// at layout (background/shadows/border/radius/opacity) and the
/// paint translation at prepaint (exact current frame via
/// element offset). Scale/rotation from an accompanying
/// [`TransformConfig`] are not rendered (capability-gated).
pub struct EffectView {
    id: ElementId,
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
        EffectView {
            id: id.into(),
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
}

impl Element for EffectView {
    type RequestLayoutState = EffectLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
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
        if offset.x != px(0.0) || offset.y != px(0.0) {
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
        _bounds: Bounds<Pixels>,
        _request_layout: &mut EffectLayout,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

impl IntoElement for EffectView {
    type Element = EffectView;

    fn into_element(self) -> EffectView {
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
