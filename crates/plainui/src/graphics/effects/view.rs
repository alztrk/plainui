//! view (split from `effects.rs`; see the parent module docs).

use crate::motion::sanitize;
use crate::theme::Theme;
use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, Corners, Display, Element, ElementId, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Position, Refineable, Style as GpuiStyle,
    StyleRefinement, Window, point, px,
};

use super::capabilities::*;
use super::config::*;
use super::gradient::*;
use super::transform_filter::*;

/// Custom element backing [`EffectExt`]: applies the effect stack
/// at layout (background/shadows/border/radius/opacity) and the
/// paint translation at prepaint (exact current frame via
/// element offset). Scale/rotation/skew from an accompanying
/// [`TransformConfig`] render on fx-supported windows via the fx
/// capture composite matrix; elsewhere they are not painted
/// (capability-gated — see [`EffectCapabilities::for_window`]).
pub struct EffectView {
    pub(super) id: Option<ElementId>,
    pub(super) child: AnyElement,
    pub(super) config: EffectConfig,
    pub(super) transform: TransformConfig,
    pub(super) theme: Option<Theme>,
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

    #[allow(clippy::large_types_passed_by_value)] // config is stored by move; callers (pub constructors) already own it
    fn with_identity(id: Option<ElementId>, child: AnyElement, config: EffectConfig) -> EffectView {
        EffectView {
            id,
            child,
            config,
            transform: TransformConfig::new(),
            theme: None,
        }
    }

    /// Accompanying transform (translate/opacity rendered on
    /// every window; scale/rotate/skew rendered on fx-supported
    /// windows, capability-gated elsewhere).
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
        // Tint-only compensation (E2): a glass-style config (backdrop
        // blur and/or custom shader) on a window without the fx
        // backdrop path would otherwise degrade to its faint preset
        // tint (e.g. Liquid 0.12 / Clear 0.06) and nearly vanish.
        // Raise the solid background to a visible alpha >= 0.85 and
        // re-derive default-white literals from the theme's
        // `SurfaceElevated` role, matching
        // `GlassMaterial::resolve_with_capabilities`.
        let tint_only_glass = !window.fx_supported()
            && (self.config.backdrop_blur.is_some() || self.config.custom_shader.is_some())
            && self.config.gradient.is_none()
            && self.config.mesh_gradient.is_none()
            && self.config.advanced_gradient.is_none();
        if tint_only_glass && let Some(color) = self.config.background {
            let mut resolved = color.resolve(&theme);
            if resolved.s < 0.05 && resolved.l > 0.85 {
                resolved = gpui::Hsla {
                    a: resolved.a,
                    ..theme.colors.surface_elevated
                };
            }
            resolved.a = resolved.a.max(0.85);
            refinement.background = Some(gpui::Fill::Color(resolved.into()));
        } else if let Some(background) = self.config.to_background(&theme) {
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
        bounds: Bounds<Pixels>,
        _request_layout: &mut EffectLayout,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (tx, ty) = self.config.offset();
        let (ox, oy) = self.transform.offset();
        let offset = point(px(tx + ox), px(ty + oy));
        let transform_matrix = self.transform.to_matrix(Some(bounds.center()));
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

    #[allow(clippy::too_many_lines)] // gradient/shadow/filter paint dispatch in one pass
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
        // advanced gradient): rasterized with the exact OKLCH
        // per-pixel path (`rasterize_rgba`, via `rasterize_bmp`)
        // at the bounded gradient-texture bucket size through the
        // bounded gradient cache — the same fallback the advanced
        // gradient takes when its GPU shader cannot render the
        // configured interpolation exactly (see `gpu_exact`).
        // The mesh has no interpolation-mode field and its CPU
        // path is defined as OKLCH bilinear, so exactness is
        // required unconditionally here (a 1x1 mesh is unaffected:
        // every texel is the single control colour). Previously
        // only the <=9x9 control colours were uploaded and GPU
        // texture filtering interpolated bilinearly in texture
        // space, silently substituting linear interpolation for
        // the documented OKLCH path. Residual inexactness is only
        // the GPU upscale from bucket to bounds (as for the
        // advanced-gradient texture fallback).
        if let Some(mesh) = &self.config.mesh_gradient {
            if bounds.size.width > px(0.0) && bounds.size.height > px(0.0) {
                let limits = crate::rendering::rendering_config();
                let (bw, bh) = crate::rendering::bucket_size(
                    f32::from(bounds.size.width),
                    f32::from(bounds.size.height),
                    limits.gradient_texture_max_px,
                );
                let key = mesh.cache_key(&theme, bw, bh);
                let mesh_ref = mesh;
                let theme_ref = &theme;
                let image = crate::rendering::gradient_texture(key, || {
                    mesh_ref.rasterize_bmp(theme_ref, bw, bh)
                });
                if let Some(render_image) = image.use_render_image(window, cx) {
                    let _ = window.paint_image(bounds, bounds, radii, render_image, 0, false);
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
                    stop_count: u32::try_from(stops.len().min(8)).unwrap_or(8),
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
                    let _ = window.paint_image(bounds, bounds, radii, render_image, 0, false);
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
        if fx_supported && let Some(blur) = self.config.backdrop_blur {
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
                    sampler_packed: effective_texture.map_or(0, |binding| binding.sampler.packed()),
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
