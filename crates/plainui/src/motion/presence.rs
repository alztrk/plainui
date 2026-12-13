//! presence (split from `mod.rs`; see the parent module docs).

use gpui::{
    AnyElement, App, Bounds, Display, Element, ElementId, GlobalElementId, InspectorElementId,
    LayoutId, Pixels, Position, Style as GpuiStyle, Window, point, px,
};
use std::cell::Cell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::animation::*;
use super::driver::*;
use super::preference::*;

/// Animation for stagger item `index` of `count` under `stagger`
/// (the shared animation with its per-item delay applied).
#[must_use]
pub fn staggered_animation(stagger: StaggerConfig, index: usize, count: usize) -> AnimationConfig {
    let extra = stagger.delay_for(index, count);
    stagger
        .animation
        .delay(stagger.animation.delay_ms.saturating_add(extra))
}

/// Lifecycle phase of a [`PresenceView`] child.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum PresencePhase {
    /// Child is unmounted from layout.
    #[default]
    Hidden,
    /// Child is playing its enter transition.
    Entering,
    /// Child is mounted and settled.
    Shown,
    /// Child is playing its exit transition before unmounting.
    Exiting,
}

/// Optional callback invoked when a [`PresenceView`] changes phase.
pub type PresencePhaseHandler = Rc<dyn Fn(PresencePhase)>;

#[derive(Default)]
pub(crate) struct PresenceRuntime {
    pub(crate) phase: PresencePhase,
    pub(crate) initialized: bool,
    pub(crate) last_visible: bool,
    pub(crate) elapsed: Duration,
    pub(crate) last_tick: Option<Instant>,
    pub(crate) last_sample: AnimSample,
    pub(crate) last_reported: Option<PresencePhase>,
}

/// Synchronize a [`PresenceRuntime`] with the desired `visible` flag.
///
/// When `instant` is true (reduced or disabled motion), phase changes
/// jump directly to [`PresencePhase::Shown`] or [`PresencePhase::Hidden`]
/// so no enter/exit frames are needed.
pub(crate) fn sync_presence_visibility(
    state: &mut PresenceRuntime,
    visible: bool,
    instant: bool,
    now: Instant,
) {
    if !state.initialized {
        state.initialized = true;
        state.last_visible = visible;
        state.elapsed = Duration::ZERO;
        state.last_tick = Some(now);
        state.phase = match (visible, instant) {
            (true, true) => PresencePhase::Shown,
            (true, false) => PresencePhase::Entering,
            (false, _) => PresencePhase::Hidden,
        };
        if instant {
            state.last_sample = AnimSample::identity();
        }
    } else if visible != state.last_visible {
        state.last_visible = visible;
        state.elapsed = Duration::ZERO;
        state.last_tick = Some(now);
        state.phase = match (visible, instant) {
            (true, true) => PresencePhase::Shown,
            (true, false) => PresencePhase::Entering,
            (false, true) => PresencePhase::Hidden,
            (false, false) => PresencePhase::Exiting,
        };
        if instant {
            state.last_sample = AnimSample::identity();
        }
    } else if instant {
        state.phase = if visible {
            PresencePhase::Shown
        } else {
            PresencePhase::Hidden
        };
        state.last_sample = AnimSample::identity();
    }
}

/// Advance a [`PresenceRuntime`] by `dt` under an already-resolved
/// effective [`MotionPreference`], returning `(sample, needs_frame)`.
pub(crate) fn advance_presence_phase(
    state: &mut PresenceRuntime,
    enter: &AnimationConfig,
    exit: &AnimationConfig,
    effective_preference: MotionPreference,
    dt: Duration,
) -> (AnimSample, bool) {
    let reduced = effective_preference == MotionPreference::Reduced;
    let disabled = effective_preference == MotionPreference::Disabled;
    let (config, end) = match state.phase {
        PresencePhase::Exiting => (*exit, PresenceView::phase_end(exit)),
        _ => (*enter, PresenceView::phase_end(enter)),
    };
    if disabled {
        state.phase = if state.last_visible {
            PresencePhase::Shown
        } else {
            PresencePhase::Hidden
        };
        state.last_sample = AnimSample::identity();
        return (state.last_sample, false);
    }
    if reduced {
        state.elapsed = end;
    } else if matches!(
        state.phase,
        PresencePhase::Entering | PresencePhase::Exiting
    ) {
        state.elapsed += dt.min(Duration::from_millis(250));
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
            return (state.last_sample, false);
        }
        _ => {}
    }
    let needs_frame = matches!(
        state.phase,
        PresencePhase::Entering | PresencePhase::Exiting
    );
    (sample, needs_frame)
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
    pub(super) phase_sink: Option<Rc<Cell<PresencePhase>>>,
    pub(super) on_phase: Option<PresencePhaseHandler>,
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
            phase_sink: None,
            on_phase: None,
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

    /// Write the current [`PresencePhase`] into `sink` whenever it updates.
    #[must_use]
    pub fn track_phase(mut self, sink: Rc<Cell<PresencePhase>>) -> PresenceView {
        self.phase_sink = Some(sink);
        self
    }

    /// Invoke `callback` whenever the [`PresencePhase`] changes.
    #[must_use]
    pub fn on_phase(mut self, callback: impl Fn(PresencePhase) + 'static) -> PresenceView {
        self.on_phase = Some(Rc::new(callback));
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

    pub(crate) fn phase_end(config: &AnimationConfig) -> Duration {
        let total = config
            .total_duration()
            .unwrap_or_else(|| Duration::from_millis(config.duration_ms.max(1)));
        Duration::from_millis(config.delay_ms) + total
    }

    fn report_phase(&self, phase: PresencePhase, changed: bool) {
        if let Some(sink) = &self.phase_sink {
            sink.set(phase);
        }
        if changed && let Some(callback) = &self.on_phase {
            callback(phase);
        }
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
        let instant = self.effective_preference().effective_in(cx) != MotionPreference::Full;
        let now = Instant::now();
        let (include, opacity, phase, changed) = if let Some(global_id) = id {
            window.with_element_state::<PresenceRuntime, (bool, Option<f32>, PresencePhase, bool)>(
                global_id,
                |state, _window| {
                    let mut state = state.unwrap_or_default();
                    sync_presence_visibility(&mut state, visible, instant, now);
                    let include = state.phase != PresencePhase::Hidden;
                    let opacity = state.last_sample.opacity;
                    let phase = state.phase;
                    let changed = state.last_reported != Some(phase);
                    state.last_reported = Some(phase);
                    ((include, opacity, phase, changed), state)
                },
            )
        } else {
            let phase = if visible {
                PresencePhase::Shown
            } else {
                PresencePhase::Hidden
            };
            (visible, None, phase, true)
        };
        self.report_phase(phase, changed);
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
        let effective_pref = preference.effective_in(cx);
        let (sample, phase, changed) = match id {
            Some(global_id) => window
                .with_element_state::<PresenceRuntime, (AnimSample, PresencePhase, bool)>(
                    global_id,
                    |state, w| {
                        let mut state = state.unwrap_or_default();
                        let dt = state
                            .last_tick
                            .map_or(Duration::ZERO, |t| now.duration_since(t));
                        state.last_tick = Some(now);
                        let (sample, needs_frame) =
                            advance_presence_phase(&mut state, &enter, &exit, effective_pref, dt);
                        if needs_frame {
                            request_frame_coalesced(w);
                        }
                        let phase = state.phase;
                        let changed = state.last_reported != Some(phase);
                        state.last_reported = Some(phase);
                        ((sample, phase, changed), state)
                    },
                ),
            None => (AnimSample::identity(), PresencePhase::Shown, false),
        };
        self.report_phase(phase, changed);
        if phase == PresencePhase::Hidden {
            request_layout.include_child = false;
            return sample;
        }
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
