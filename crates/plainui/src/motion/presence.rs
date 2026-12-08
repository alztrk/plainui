//! presence (split from `mod.rs`; see the parent module docs).

use crate::colors::Oklch;
use crate::style::{Style, StyleColor};
use gpui::{
    AnyElement, App, Bounds, Display, Div, Element, ElementId, FocusHandle, GlobalElementId, Hsla,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Position,
    Stateful, StatefulInteractiveElement, Style as GpuiStyle, Styled, Window, div, point, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::animated_view::*;
use super::animation::*;
use super::driver::*;
use super::easing::*;
use super::playback::*;
use super::preference::*;
use super::transition::*;
use super::*;

/// Animation for stagger item `index` of `count` under `stagger`
/// (the shared animation with its per-item delay applied).
#[must_use]
pub fn staggered_animation(stagger: StaggerConfig, index: usize, count: usize) -> AnimationConfig {
    let extra = stagger.delay_for(index, count);
    stagger
        .animation
        .delay(stagger.animation.delay_ms.saturating_add(extra))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum PresencePhase {
    Hidden,
    Entering,
    Shown,
    Exiting,
}

#[derive(Default)]
pub(super) struct PresenceRuntime {
    pub(super) phase: PresencePhase,
    pub(super) initialized: bool,
    pub(super) last_visible: bool,
    pub(super) elapsed: Duration,
    pub(super) last_tick: Option<Instant>,
    pub(super) last_sample: AnimSample,
}

impl Default for PresencePhase {
    fn default() -> PresencePhase {
        PresencePhase::Hidden
    }
}

/// Enter/exit presence host: while `visible` flips false, the
/// child stays mounted for the exit animation and is removed from
/// layout the frame after it finishes (GPUI rebuilds the tree
/// every frame, so the wrapper — not a retained scene graph — is
/// what keeps the exiting element alive).
pub struct PresenceView {
    pub(super) id: Option<ElementId>,
    pub(super) child: AnyElement,
    pub(super) visible: bool,
    pub(super) enter: AnimationConfig,
    pub(super) exit: AnimationConfig,
    pub(super) preference: Option<MotionPreference>,
}

/// Layout state for [`PresenceView`].
pub struct PresenceLayout {
    /// Whether the child is included in this frame's layout.
    pub include_child: bool,
}

impl PresenceView {
    /// Wrap `child` with enter/exit presence behaviour.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, visible: bool, child: AnyElement) -> PresenceView {
        PresenceView::with_identity(Some(id.into()), visible, child)
    }

    /// Wrap `child` with structural (positional) identity (see
    /// [`AnimatedView::new_idless`]).
    #[must_use]
    pub fn new_idless(visible: bool, child: AnyElement) -> PresenceView {
        PresenceView::with_identity(None, visible, child)
    }

    fn with_identity(id: Option<ElementId>, visible: bool, child: AnyElement) -> PresenceView {
        PresenceView {
            id,
            child,
            visible,
            enter: AnimationConfig::new()
                .duration(200)
                .opacity(1.0)
                .fill_forwards(),
            exit: AnimationConfig::new()
                .duration(150)
                .opacity(0.0)
                .fill_forwards(),
            preference: None,
        }
    }

    /// Enter animation configuration.
    #[must_use]
    pub fn enter(mut self, config: AnimationConfig) -> PresenceView {
        self.enter = config;
        self
    }

    /// Exit animation configuration.
    #[must_use]
    pub fn exit(mut self, config: AnimationConfig) -> PresenceView {
        self.exit = config;
        self
    }

    /// Reduced-motion preference override.
    #[must_use]
    pub fn preference(mut self, preference: MotionPreference) -> PresenceView {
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

    fn phase_end(config: &AnimationConfig) -> Duration {
        let total = config
            .total_duration()
            .unwrap_or_else(|| Duration::from_millis(config.duration_ms.max(1)));
        Duration::from_millis(config.delay_ms) + total
    }
}

impl Element for PresenceView {
    type RequestLayoutState = PresenceLayout;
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
    ) -> (LayoutId, PresenceLayout) {
        let visible = self.visible;
        let (include, opacity) = match id {
            Some(global_id) => window.with_element_state::<PresenceRuntime, (bool, Option<f32>)>(
                global_id,
                |state, _window| {
                    let mut state = state.unwrap_or_default();
                    if !state.initialized {
                        state.initialized = true;
                        state.last_visible = visible;
                        state.phase = if visible {
                            PresencePhase::Entering
                        } else {
                            PresencePhase::Hidden
                        };
                        state.elapsed = Duration::ZERO;
                        state.last_tick = Some(Instant::now());
                    } else if visible != state.last_visible {
                        state.last_visible = visible;
                        state.elapsed = Duration::ZERO;
                        state.last_tick = Some(Instant::now());
                        state.phase = if visible {
                            PresencePhase::Entering
                        } else {
                            PresencePhase::Exiting
                        };
                    }
                    let include = state.phase != PresencePhase::Hidden;
                    let opacity = state.last_sample.opacity;
                    ((include, opacity), state)
                },
            ),
            None => (visible, None),
        };
        if include {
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
                PresenceLayout {
                    include_child: true,
                },
            )
        } else {
            let style = GpuiStyle {
                display: Display::Flex,
                ..GpuiStyle::default()
            };
            let layout_id = window.request_layout(style, [], cx);
            (
                layout_id,
                PresenceLayout {
                    include_child: false,
                },
            )
        }
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut PresenceLayout,
        window: &mut Window,
        cx: &mut App,
    ) -> AnimSample {
        if !request_layout.include_child {
            return AnimSample::identity();
        }
        let preference = self.effective_preference();
        let enter = self.enter;
        let exit = self.exit;
        let now = Instant::now();
        let reduced = preference.effective() == MotionPreference::Reduced;
        let disabled = !preference.animations_enabled();
        let sample = match id {
            Some(global_id) => {
                window.with_element_state::<PresenceRuntime, AnimSample>(global_id, |state, w| {
                    let mut state = state.unwrap_or_default();
                    let dt = state.last_tick.map_or(Duration::ZERO, |t| {
                        now.duration_since(t).min(Duration::from_millis(250))
                    });
                    state.last_tick = Some(now);
                    let (config, end) = match state.phase {
                        PresencePhase::Exiting => (exit, PresenceView::phase_end(&exit)),
                        _ => (enter, PresenceView::phase_end(&enter)),
                    };
                    if disabled {
                        state.phase = if state.last_visible {
                            PresencePhase::Shown
                        } else {
                            PresencePhase::Hidden
                        };
                        state.last_sample = AnimSample::identity();
                        return (state.last_sample, state);
                    }
                    if reduced {
                        state.elapsed = end;
                    } else if matches!(
                        state.phase,
                        PresencePhase::Entering | PresencePhase::Exiting
                    ) {
                        state.elapsed += dt;
                    }
                    let sample = config
                        .sample(state.elapsed)
                        .unwrap_or_else(AnimSample::identity);
                    state.last_sample = sample;
                    match state.phase {
                        PresencePhase::Entering if state.elapsed >= end => {
                            state.phase = PresencePhase::Shown;
                        }
                        PresencePhase::Exiting if state.elapsed >= end => {
                            state.phase = PresencePhase::Hidden;
                            state.last_sample.opacity = Some(0.0);
                            return (state.last_sample, state);
                        }
                        _ => {}
                    }
                    if matches!(
                        state.phase,
                        PresencePhase::Entering | PresencePhase::Exiting
                    ) {
                        request_frame_coalesced(w);
                    }
                    (sample, state)
                })
            }
            None => AnimSample::identity(),
        };
        let offset = point(px(sample.translate_x), px(sample.translate_y));
        if offset.x != px(0.0) || offset.y != px(0.0) {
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
        _bounds: Bounds<Pixels>,
        request_layout: &mut PresenceLayout,
        prepaint: &mut AnimSample,
        window: &mut Window,
        cx: &mut App,
    ) {
        if request_layout.include_child {
            let sample = *prepaint;
            let offset = point(px(sample.translate_x), px(sample.translate_y));
            if offset.x != px(0.0) || offset.y != px(0.0) {
                window.with_element_offset(offset, |window| {
                    self.child.paint(window, cx);
                });
            } else {
                self.child.paint(window, cx);
            }
        }
    }
}

impl IntoElement for PresenceView {
    type Element = PresenceView;

    fn into_element(self) -> PresenceView {
        self
    }
}
