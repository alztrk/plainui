//! transition (split from `effects.rs`; see the parent module docs).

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
use super::gradient::*;
use super::transform_filter::*;
use super::view::*;
use super::*;

pub(super) fn transition_progress(
    transition: Transition,
    property: Property,
    elapsed: Duration,
) -> f32 {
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

pub(super) fn lerp_angle_deg(from: f32, to: f32, t: f32) -> f32 {
    let mut delta = sanitize(to) - sanitize(from);
    while delta > 180.0 {
        delta -= 360.0;
    }
    while delta < -180.0 {
        delta += 360.0;
    }
    sanitize(from) + delta * sanitize(t)
}

pub(super) fn interpolate_advanced(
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
pub(super) struct TransitionRuntime {
    pub(super) initialized: bool,
    pub(super) target_active: bool,
    pub(super) from: EffectConfig,
    pub(super) started: Option<Instant>,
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
    pub(super) id: ElementId,
    pub(super) child: AnyElement,
    pub(super) inactive: EffectConfig,
    pub(super) active_effect: EffectConfig,
    pub(super) active: bool,
    pub(super) transition: Transition,
    pub(super) theme: Option<Theme>,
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
