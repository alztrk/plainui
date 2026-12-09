//! animated_view (split from `mod.rs`; see the parent module docs).

use gpui::{
    AnyElement, App, Bounds, Display, Div, Element, ElementId, FocusHandle, GlobalElementId,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Position,
    Stateful, StatefulInteractiveElement, Style as GpuiStyle, Styled, Window, div, point, px,
};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::animation::*;
use super::driver::*;
use super::easing::*;
use super::playback::*;
use super::preference::*;
use super::transition::*;

#[derive(Clone, Copy)]
pub(super) struct FlipDelta {
    pub(super) dx: f32,
    pub(super) dy: f32,
    pub(super) sx: f32,
    pub(super) sy: f32,
}

#[derive(Default)]
pub(super) struct AnimatedRuntime {
    pub(super) elapsed: Duration,
    pub(super) last_tick: Option<Instant>,
    pub(super) last_generation: u64,
    pub(super) last_reversed: bool,
    pub(super) cancelled: bool,
    pub(super) started: bool,
    pub(super) last_sample: AnimSample,
    pub(super) last_bounds: Option<Bounds<Pixels>>,
    pub(super) flip: Option<FlipDelta>,
}

/// Custom element backing [`MotionExt`]: computes the animated
/// sample each frame from monotonic elapsed time (never frame
/// counts), applies opacity at layout (the previous frame's
/// sample — documented one-frame note in the module docs) and
/// translation at paint (exact current frame via element offset).
/// Scale/rotation are computed into the sample (and reported via
/// [`AnimationHandle::progress`]); on fx-supported windows they
/// also render for real via the fx capture composite, and only
/// elsewhere are they reported-but-not-painted (no public
/// transform API in GPUI 0.2.2).
pub struct AnimatedView {
    pub(super) id: Option<ElementId>,
    pub(super) child: AnyElement,
    pub(super) config: AnimationConfig,
    pub(super) trigger: AnimationTrigger,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) handle: Option<AnimationHandle>,
    pub(super) preference: Option<MotionPreference>,
    pub(super) hovered: Rc<Cell<bool>>,
    pub(super) pressed: Rc<Cell<bool>>,
}

/// Layout state for [`AnimatedView`].
pub struct AnimatedViewState {
    /// Layout id of the animated child.
    pub child_layout: LayoutId,
    /// Sample computed at layout time (identity until prepaint).
    pub sample: AnimSample,
}

impl AnimatedView {
    /// Wrap `child` with an animation. `id` is the element-state
    /// identity (must be unique among siblings, like GPUI's own
    /// `with_animation` id).
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        child: AnyElement,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> AnimatedView {
        AnimatedView::with_identity(Some(id.into()), child, config, trigger)
    }

    /// Wrap `child` with structural (positional) identity: GPUI
    /// assigns a generated segment by draw order, so runtime
    /// state is per tree position — stable for static trees and
    /// independent of content, shifting when siblings are
    /// inserted, removed, or reordered. Prefer an explicit id
    /// (or a component `.key(..)`) for dynamic lists.
    #[must_use]
    pub fn new_idless(
        child: AnyElement,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> AnimatedView {
        AnimatedView::with_identity(None, child, config, trigger)
    }

    fn with_identity(
        id: Option<ElementId>,
        child: AnyElement,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> AnimatedView {
        AnimatedView {
            id,
            child,
            config,
            trigger,
            focus_handle: None,
            handle: None,
            preference: None,
            hovered: Rc::new(Cell::new(false)),
            pressed: Rc::new(Cell::new(false)),
        }
    }

    /// Focus handle for `Focus` triggers.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> AnimatedView {
        self.focus_handle = Some(handle);
        self
    }

    /// Programmatic control handle.
    #[must_use]
    pub fn handle(mut self, handle: AnimationHandle) -> AnimatedView {
        self.handle = Some(handle);
        self
    }

    /// Reduced-motion preference override for this view.
    #[must_use]
    pub fn preference(mut self, preference: MotionPreference) -> AnimatedView {
        self.preference = Some(preference);
        self
    }

    fn effective_preference(&self) -> MotionPreference {
        if let Some(p) = self.preference {
            return p;
        }
        let config = crate::config::current();
        if !config.motion.enabled {
            return MotionPreference::Disabled;
        }
        config.motion.preference
    }

    fn end_elapsed(&self) -> Duration {
        let total = self
            .config
            .total_duration()
            .unwrap_or_else(|| Duration::from_millis(self.config.duration_ms.max(1)));
        Duration::from_millis(self.config.delay_ms) + total
    }

    fn sample_at_elapsed(&self, elapsed: Duration) -> AnimSample {
        if self.config.spring.is_some() && self.config.keyframes.is_empty() {
            let spring = self.config.spring.unwrap_or(SpringConfig::SMOOTH);
            let active = elapsed.saturating_sub(Duration::from_millis(self.config.delay_ms));
            let (position, _) = spring.eval(0.0, 0.0, 1.0, active.as_secs_f32());
            return self.config.apply_progress(sanitize(position));
        }
        self.config
            .sample(elapsed)
            .unwrap_or_else(AnimSample::identity)
    }

    fn scrub_sample(&self, elapsed: Duration, span: Duration) -> AnimSample {
        if self.config.spring.is_some() && self.config.keyframes.is_empty() {
            let spring = self.config.spring.unwrap_or(SpringConfig::SMOOTH);
            let (position, _) = spring.eval(0.0, 0.0, 1.0, elapsed.as_secs_f32());
            return self.config.apply_progress(sanitize(position));
        }
        let raw = if span.is_zero() {
            1.0
        } else {
            (elapsed.as_secs_f32() / span.as_secs_f32()).clamp(0.0, 1.0)
        };
        self.config.sample_at_progress(raw, 0)
    }

    fn report(&self, sample: AnimSample, paused: bool, finished: bool, cancelled: bool) {
        if let Some(handle) = &self.handle {
            let mut control = handle.control.borrow_mut();
            if !cancelled {
                control.progress = sample.progress;
            }
            control.playback = if cancelled {
                AnimationPlayback::Cancelled
            } else if finished {
                AnimationPlayback::Finished
            } else if paused {
                AnimationPlayback::Paused
            } else {
                AnimationPlayback::Playing
            };
        }
    }

    fn advance(
        &self,
        state: &mut AnimatedRuntime,
        active: bool,
        now: Instant,
        window: &mut Window,
        bounds: Bounds<Pixels>,
    ) -> AnimSample {
        // FLIP detection: layout bounds moved/resized since last
        // frame while no flip is in flight.
        if self.config.layout_flip {
            if let Some(prev) = state.last_bounds {
                let moved = (f32::from(bounds.origin.x - prev.origin.x)).abs() > 0.5
                    || (f32::from(bounds.origin.y - prev.origin.y)).abs() > 0.5
                    || (f32::from(bounds.size.width - prev.size.width)).abs() > 0.5
                    || (f32::from(bounds.size.height - prev.size.height)).abs() > 0.5;
                if moved && state.flip.is_none() {
                    state.flip = Some(FlipDelta {
                        dx: f32::from(prev.origin.x - bounds.origin.x),
                        dy: f32::from(prev.origin.y - bounds.origin.y),
                        sx: if f32::from(bounds.size.width) > 0.0 {
                            f32::from(prev.size.width) / f32::from(bounds.size.width)
                        } else {
                            1.0
                        },
                        sy: if f32::from(bounds.size.height) > 0.0 {
                            f32::from(prev.size.height) / f32::from(bounds.size.height)
                        } else {
                            1.0
                        },
                    });
                    state.elapsed = Duration::ZERO;
                    state.started = true;
                }
            }
            state.last_bounds = Some(bounds);
        }
        let mut sample = self.advance_inner(state, active, now, window);
        if let Some(flip) = state.flip {
            let progress = sanitize(sample.progress).clamp(0.0, 1.0);
            let k = 1.0 - progress;
            sample.translate_x += flip.dx * k;
            sample.translate_y += flip.dy * k;
            let base_scale = sample.scale.unwrap_or(1.0);
            sample.scale = Some(
                base_scale
                    * (flip.sx.interpolate(1.0, progress) + flip.sy.interpolate(1.0, progress))
                    / 2.0,
            );
            if progress >= 1.0 {
                state.flip = None;
            }
            state.last_sample = sample;
        }
        sample
    }

    fn advance_inner(
        &self,
        state: &mut AnimatedRuntime,
        active: bool,
        now: Instant,
        window: &mut Window,
    ) -> AnimSample {
        let preference = self.effective_preference();
        if !preference.animations_enabled() {
            state.last_sample = AnimSample::identity();
            self.report(state.last_sample, false, false, true);
            return state.last_sample;
        }
        let reduced = preference.effective() == MotionPreference::Reduced;

        // Handle control channel.
        let mut paused = false;
        let mut speed = self.config.effective_speed();
        if let Some(handle) = &self.handle {
            let mut control = handle.control.borrow_mut();
            if control.seek_to.is_some() {
                state.elapsed = control.seek_to.take().unwrap_or(Duration::ZERO);
                state.cancelled = false;
                state.started = true;
            }
            let reversed_changed = control.reversed != state.last_reversed;
            if reversed_changed {
                state.last_reversed = control.reversed;
            }
            if control.generation != state.last_generation {
                state.last_generation = control.generation;
                if !control.cancelled && !reversed_changed && control.seek_to.is_none() {
                    // play()/restart(): start over.
                    state.elapsed = Duration::ZERO;
                    state.started = true;
                    state.cancelled = false;
                }
            }
            if control.cancelled {
                state.cancelled = true;
            }
            paused = control.paused;
            if let Some(s) = control.speed_override {
                if s > 0.0 {
                    speed = s;
                }
            }
        }

        let dt = state.last_tick.map_or(Duration::ZERO, |t| {
            now.duration_since(t).min(Duration::from_millis(250))
        });
        state.last_tick = Some(now);

        if state.cancelled {
            state.last_sample = AnimSample::identity();
            self.report(state.last_sample, paused, false, true);
            return state.last_sample;
        }
        if paused {
            let sample = self.sample_at_elapsed(state.elapsed);
            state.last_sample = sample;
            self.report(sample, true, false, false);
            return sample;
        }

        let scrub = matches!(
            self.trigger,
            AnimationTrigger::Hover | AnimationTrigger::Focus | AnimationTrigger::Active
        );
        if scrub {
            state.started = true;
            let span = Duration::from_millis(self.config.duration_ms.max(1));
            if reduced {
                state.elapsed = if active && !state.last_reversed {
                    span
                } else if active {
                    Duration::ZERO
                } else {
                    Duration::ZERO
                };
            } else {
                let delta = dt.mul_f32(speed);
                let forward = active != state.last_reversed;
                if forward {
                    state.elapsed = (state.elapsed + delta).min(span);
                } else {
                    state.elapsed = state.elapsed.saturating_sub(delta);
                }
            }
            let sample = self.scrub_sample(state.elapsed, span);
            state.last_sample = sample;
            let moving =
                (active && state.elapsed < span) || (!active && state.elapsed > Duration::ZERO);
            self.report(sample, false, !moving && state.elapsed >= span, false);
            if moving {
                // NOTE: Window::refresh() is a no-op while drawing
                // (GPUI invalidator gate); request_animation_frame
                // is the mechanism that schedules the next frame
                // from inside prepaint (same as GPUI's own
                // AnimationElement). Coalesced per window.
                request_frame_coalesced(window);
            }
            return sample;
        }

        if !state.started {
            match self.trigger {
                AnimationTrigger::Mount | AnimationTrigger::Always => state.started = true,
                AnimationTrigger::Programmatic => {}
                AnimationTrigger::Hover | AnimationTrigger::Focus | AnimationTrigger::Active => {
                    state.started = true;
                }
            }
        }
        if !state.started {
            state.last_sample = AnimSample::identity();
            return state.last_sample;
        }
        if reduced {
            state.elapsed = self.end_elapsed();
            let sample = self.sample_at_elapsed(state.elapsed);
            state.last_sample = sample;
            self.report(sample, false, true, false);
            return sample;
        }
        if state.last_reversed {
            state.elapsed = state.elapsed.saturating_sub(dt.mul_f32(speed));
        } else {
            state.elapsed += dt.mul_f32(speed);
        }
        let finished = self.config.total_duration().is_some_and(|total| {
            state.elapsed >= Duration::from_millis(self.config.delay_ms) + total
        });
        let sample = self.sample_at_elapsed(state.elapsed);
        state.last_sample = sample;
        self.report(sample, false, finished, false);
        if !finished {
            request_frame_coalesced(window);
        }
        sample
    }
}

/// Forward paint matrix for an animation sample about the
/// element centre (translate ∘ rotate ∘ scale), shared by
/// prepaint hit-testing and paint compositing.
pub(super) fn sample_matrix(
    bounds: Bounds<Pixels>,
    sample: &AnimSample,
) -> crate::rendering::Transform2D {
    use crate::rendering::Transform2D;
    let center = bounds.center();
    let (ccx, ccy) = (f32::from(center.x), f32::from(center.y));
    let scale = sample.scale.unwrap_or(1.0);
    Transform2D::translation(sample.translate_x, sample.translate_y)
        .compose(Transform2D::translation(ccx, ccy))
        .compose(Transform2D::rotate_degrees(sample.rotate))
        .compose(Transform2D::scale(scale, scale))
        .compose(Transform2D::translation(-ccx, -ccy))
}

impl Element for AnimatedView {
    type RequestLayoutState = AnimatedViewState;
    type PrepaintState = AnimSample;

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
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
    ) -> (LayoutId, AnimatedViewState) {
        // Previous frame's sample drives layout opacity (the
        // current sample is computed in prepaint, where bounds
        // are known). One-frame note: opacity lags one frame
        // behind a fast translate; both converge next frame.
        let opacity = match id {
            Some(global_id) => window.with_element_state::<AnimatedRuntime, Option<f32>>(
                global_id,
                |state, _window| {
                    let state = state.unwrap_or_default();
                    let opacity = state.last_sample.opacity;
                    (opacity, state)
                },
            ),
            None => None,
        };
        let child_layout = self.child.request_layout(window, cx);
        let style = GpuiStyle {
            position: Position::Relative,
            display: Display::Flex,
            opacity,
            ..GpuiStyle::default()
        };
        let layout_id = window.request_layout(style, [child_layout], cx);
        (
            layout_id,
            AnimatedViewState {
                child_layout,
                sample: AnimSample::identity(),
            },
        )
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut AnimatedViewState,
        window: &mut Window,
        cx: &mut App,
    ) -> AnimSample {
        let active = match self.trigger {
            AnimationTrigger::Hover => {
                self.hovered.get() || bounds.contains(&window.mouse_position())
            }
            AnimationTrigger::Focus => self
                .focus_handle
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window)),
            AnimationTrigger::Active => self.pressed.get(),
            _ => false,
        };
        let now = Instant::now();
        let sample = match id {
            Some(global_id) => {
                let view: &AnimatedView = self;
                window.with_element_state::<AnimatedRuntime, AnimSample>(global_id, |state, w| {
                    let mut state = state.unwrap_or_default();
                    let sample = view.advance(&mut state, active, now, w, bounds);
                    (sample, state)
                })
            }
            None => {
                // Stateless fallback (no element id): trigger state
                // still renders, but elapsed time cannot persist.
                let mut state = AnimatedRuntime::default();
                self.advance(&mut state, active, now, window, bounds)
            }
        };
        let offset = point(px(sample.translate_x), px(sample.translate_y));
        let scale_now = sample.scale.unwrap_or(1.0);
        let nontrivial = (scale_now - 1.0).abs() > 1e-6 || sample.rotate.abs() > 1e-6;
        if nontrivial && window.fx_supported() {
            // Transformed hit-testing: hitboxes inserted during
            // child prepaint carry the inverse paint matrix.
            let matrix = sample_matrix(bounds, &sample);
            window.with_transformed_hitbox(crate::effects::to_gpui_matrix(matrix), |window| {
                self.child.prepaint(window, cx);
            });
        } else if offset.x != px(0.0) || offset.y != px(0.0) {
            window.with_element_offset(offset, |window| {
                self.child.prepaint(window, cx);
            });
        } else {
            self.child.prepaint(window, cx);
        }
        sample
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut AnimatedViewState,
        prepaint: &mut AnimSample,
        window: &mut Window,
        cx: &mut App,
    ) {
        let sample = *prepaint;
        let scale = sample.scale.unwrap_or(1.0);
        let nontrivial = (scale - 1.0).abs() > 1e-6 || sample.rotate.abs() > 1e-6;
        let offset = point(px(sample.translate_x), px(sample.translate_y));
        if nontrivial && window.fx_supported() {
            // Real subtree transform: capture the child offscreen
            // and composite it scaled/rotated about the centre
            // (translation included in the same matrix).
            let matrix = sample_matrix(bounds, &sample);
            let dest = crate::effects::transformed_bounds(bounds, matrix);
            let token = window.fx_begin_capture();
            self.child.paint(window, cx);
            window.fx_end_capture(
                token,
                dest,
                gpui::Corners {
                    top_left: px(0.0),
                    top_right: px(0.0),
                    bottom_right: px(0.0),
                    bottom_left: px(0.0),
                },
                crate::effects::to_gpui_matrix(matrix),
                px(0.0),
                gpui::Window::FX_IDENTITY_COLOR_MATRIX,
                1.0,
                1,
                0,
                [0.0; 4],
                [0.0; 4],
                0,
            );
        } else if offset.x != px(0.0) || offset.y != px(0.0) {
            window.with_element_offset(offset, |window| {
                self.child.paint(window, cx);
            });
        } else {
            self.child.paint(window, cx);
        }
    }
}

impl IntoElement for AnimatedView {
    type Element = AnimatedView;

    fn into_element(self) -> AnimatedView {
        self
    }
}

/// Extension trait: animate any element (PlainUI components and raw
/// GPUI elements alike). The `id` is the animation's element-state
/// identity and must be unique among siblings (same rule as GPUI's
/// own `with_animation`).
pub trait MotionExt: Sized {
    /// Attach an animation with an explicit trigger.
    fn animate(
        self,
        id: impl Into<ElementId>,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> Animated<Self>;
    /// Animate on mount (enter animation).
    fn animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self>;
    /// Animate on mount (alias emphasis for enter transitions).
    fn enter_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self>;
    /// Animate while hovered (scrubs 0→1, reverses on leave).
    fn hover_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self>;
    /// Animate while pressed (scrubs 0→1, reverses on release).
    fn active_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self>;
    /// Animate while focused (needs the component's focus handle).
    fn focus_animation(
        self,
        id: impl Into<ElementId>,
        config: AnimationConfig,
        handle: FocusHandle,
    ) -> Animated<Self>;
    /// Paint-translation layout animation (GPUI 0.2.2 has no FLIP
    /// layout animation; size changes apply instantly next frame,
    /// position animates as a paint offset).
    fn layout_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self>;
}

impl<E> MotionExt for E
where
    E: IntoElement + 'static,
{
    fn animate(
        self,
        id: impl Into<ElementId>,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> Animated<Self> {
        Animated {
            child: self,
            id: id.into(),
            config,
            trigger,
            focus_handle: None,
            handle: None,
            preference: None,
        }
    }

    fn animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self> {
        self.animate(id, config, AnimationTrigger::Mount)
    }

    fn enter_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self> {
        self.animate(id, config, AnimationTrigger::Mount)
    }

    fn hover_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self> {
        self.animate(id, config, AnimationTrigger::Hover)
    }

    fn active_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self> {
        self.animate(id, config, AnimationTrigger::Active)
    }

    fn focus_animation(
        self,
        id: impl Into<ElementId>,
        config: AnimationConfig,
        handle: FocusHandle,
    ) -> Animated<Self> {
        let mut animated = self.animate(id, config, AnimationTrigger::Focus);
        animated.focus_handle = Some(handle);
        animated
    }

    fn layout_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self> {
        self.animate(id, config, AnimationTrigger::Mount)
    }
}

/// Element with an animation attached (see [`MotionExt`]).
pub struct Animated<E> {
    pub(super) child: E,
    pub(super) id: ElementId,
    pub(super) config: AnimationConfig,
    pub(super) trigger: AnimationTrigger,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) handle: Option<AnimationHandle>,
    pub(super) preference: Option<MotionPreference>,
}

impl<E> std::fmt::Debug for Animated<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Animated").finish_non_exhaustive()
    }
}

impl<E> Animated<E> {
    /// Programmatic control handle for this animation.
    #[must_use]
    pub fn handle(mut self, handle: AnimationHandle) -> Animated<E> {
        self.handle = Some(handle);
        self
    }

    /// Reduced-motion preference override for this view.
    #[must_use]
    pub fn preference(mut self, preference: MotionPreference) -> Animated<E> {
        self.preference = Some(preference);
        self
    }
}

pub(crate) fn derived_element_id(id: &ElementId, suffix: &str) -> ElementId {
    match id {
        ElementId::Name(name) => {
            ElementId::Name(gpui::SharedString::from(format!("{name}#{suffix}")))
        }
        _ => ElementId::Name(gpui::SharedString::from(format!("plainui-{suffix}"))),
    }
}

impl<E> IntoElement for Animated<E>
where
    E: IntoElement + 'static,
{
    type Element = Stateful<gpui::Div>;

    fn into_element(self) -> Stateful<gpui::Div> {
        let element = self.child.into_element();
        let mut view = AnimatedView::new(
            derived_element_id(&self.id, "motion"),
            element.into_any_element(),
            self.config,
            self.trigger,
        );
        view.focus_handle = self.focus_handle;
        view.handle = self.handle;
        view.preference = self.preference;
        let hovered = view.hovered.clone();
        let pressed = view.pressed.clone();
        let view_id = self.id.clone();
        let mut root = <Div as InteractiveElement>::id(div().relative().child(view), view_id);
        root = root
            .on_hover(move |is_hovered, window, _cx| {
                if hovered.get() != *is_hovered {
                    hovered.set(*is_hovered);
                    window.refresh();
                }
            })
            .on_mouse_down(gpui::MouseButton::Left, {
                let pressed = pressed.clone();
                move |_event, window, _cx| {
                    if !pressed.get() {
                        pressed.set(true);
                        window.refresh();
                    }
                }
            })
            .on_mouse_up(gpui::MouseButton::Left, {
                let pressed = pressed.clone();
                move |_event, window, _cx| {
                    if pressed.get() {
                        pressed.set(false);
                        window.refresh();
                    }
                }
            })
            .on_mouse_up_out(gpui::MouseButton::Left, move |_event, window, _cx| {
                if pressed.get() {
                    pressed.set(false);
                    window.refresh();
                }
            });
        root
    }
}

/// Wrap a built element with config-level motion/effect (used by
/// components that carry `motion`/`effect` in their reusable
/// config structs). Identity derives from the component's own id
/// when it has one; `None` uses structural (positional) identity
/// via the idless views — independent per tree position and
/// unaffected by content changes (see `AnimatedView::new_idless`).
pub(crate) fn wrap_config_motion_effect(
    element: AnyElement,
    id: Option<&ElementId>,
    motion: Option<(AnimationConfig, AnimationTrigger)>,
    effect: Option<crate::effects::EffectConfig>,
    theme: Option<crate::theme::Theme>,
) -> AnyElement {
    let mut element = element;
    if let Some(effect) = effect {
        let mut view = match id {
            Some(id) => {
                crate::effects::EffectView::new(derived_element_id(id, "effect"), element, effect)
            }
            None => crate::effects::EffectView::new_idless(element, effect),
        };
        if let Some(theme) = theme.clone() {
            view = view.theme(theme);
        }
        element = view.into_any_element();
    }
    if let Some((config, trigger)) = motion {
        element = match id {
            Some(id) => {
                AnimatedView::new(derived_element_id(id, "motion"), element, config, trigger)
            }
            None => AnimatedView::new_idless(element, config, trigger),
        }
        .into_any_element();
    }
    element
}
