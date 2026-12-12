//! config (split from `effects.rs`; see the parent module docs).

use crate::motion::sanitize;
use crate::style::StyleColor;
use crate::theme::Theme;
use crate::tokens::ShadowLevel;
use gpui::{AbsoluteLength, Background, Bounds, BoxShadow, Hsla, Pixels, Styled, px};

use super::capabilities::*;
use super::gradient::*;
use super::transform_filter::*;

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
    /// If both inner shadow and glow are set, shadow wins on
    /// every current renderer: the fx uniform carries a single
    /// inner colour/params slot (`inner_kind` 1 = shadow,
    /// 2 = glow) shared by the DirectX HLSL fx shader (the only
    /// vendored fx shader in this tree; no Blade/WGSL fx shader
    /// is vendored), so applying both would need a second uniform
    /// slot plus scene/window plumbing — not yet implemented
    /// (the glow is not silently substituted; shadow wins).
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
    #[must_use]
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

    /// Inner glow (applies when no inner shadow is set; shadow
    /// wins when both are set — see the `inner_glow` field).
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
    /// # Errors
    ///
    /// Returns a [`crate::shaders::ShaderError`] if a texture binding or
    /// the custom shader fails validation, a texture is bound without a
    /// shader, or HLSL compilation against `window` fails.
    pub fn validate_shader_resources(
        &self,
        window: &gpui::Window,
    ) -> Result<(), crate::shaders::ShaderError> {
        if let Some(mask) = &self.mask
            && let crate::shaders::MaskSource::Texture(binding) = mask.source
        {
            binding.validate()?;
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

    /// Theme-aware [`Self::glass`]: the tint is derived from the
    /// theme's `SurfaceElevated` role at the same 0.55 alpha, the
    /// border from its `Border` role at 0.35, the shadow colour
    /// from its `Shadow` role (E8), and the 12px radius is scaled
    /// by the theme's `Md` radius token relative to the default
    /// 6px (E7). The theme-less [`Self::glass`] literals are kept
    /// for compatibility.
    #[must_use]
    pub fn glass_themed(theme: &Theme) -> EffectConfig {
        let md = f32::from(theme.tokens.radius(crate::tokens::Radius::Md));
        let scale = if md.is_finite() {
            (md / 6.0).clamp(0.0, 4.0)
        } else {
            1.0
        };
        EffectConfig::new()
            .background(StyleColor::Custom(Hsla {
                a: 0.55,
                ..theme.colors.surface_elevated
            }))
            .border(
                StyleColor::Custom(Hsla {
                    a: 0.35,
                    ..theme.colors.border
                }),
                1.0,
            )
            .radius(12.0 * scale)
            .shadow(ShadowConfig::new().offset(0.0, 4.0).blur(16.0))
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
            out.mesh_gradient = other.mesh_gradient;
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
            out.shader_texture = other.shader_texture;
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
pub(super) fn resolved_blur_quality(config: &EffectConfig) -> u32 {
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
pub(super) fn inner_fields(config: &EffectConfig, theme: &Theme) -> (u32, [f32; 4], [f32; 4]) {
    let pick = |inner: &InnerShadowConfig| {
        let rgba = crate::rendering::hsla_to_rgba8(inner.color.resolve(theme));
        (
            [
                f32::from(rgba[0]) / 255.0,
                f32::from(rgba[1]) / 255.0,
                f32::from(rgba[2]) / 255.0,
                f32::from(rgba[3]) / 255.0,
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
