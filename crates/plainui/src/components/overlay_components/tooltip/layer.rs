//! layer (split from `tooltip.rs`; see the parent module docs).

use crate::overlay::{
    DEFAULT_OVERLAY_GAP, OverlayConfig, OverlayFrame, OverlayMode, OverlayPlacement,
    compute_overlay,
};
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, Bounds, ContentMask, Display, Div, Element, ElementId, FocusHandle,
    GlobalElementId, InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement,
    Pixels, Point, Position, Stateful, Style, Styled, Task, Window, div, point, px,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::bubble::*;
use super::component::*;
use super::element::*;
use super::spec::*;
use super::state::*;
use super::tests::*;
use super::wrap::*;
use super::*;

/// Frame data handed from the layer (main tree) to the deferred
/// bubble element within the same frame: the layer's prepaint runs
/// first and writes it, the bubble's prepaint runs later and reads
/// it. Created per build; carries no cross-frame identity.
#[derive(Default)]
pub(super) struct TooltipShared {
    pub(super) trigger_bounds: Option<Bounds<Pixels>>,
    pub(super) visible: bool,
    /// Last frame generation this trigger was constructed in
    /// (lifecycle sweep input).
    pub(super) generation: u64,
}

/// Per-element runtime state, owned by GPUI's element-state store
/// keyed by this layer's `GlobalElementId`. GPUI drops the state
/// (and with it the timer task, cancelling it) as soon as the layer
/// is not rendered in consecutive frames.
#[derive(Default)]
pub(super) struct TooltipElementState {
    pub(super) phase: TooltipPhase,
    pub(super) deadline: Option<Instant>,
    pub(super) task: Option<Task<()>>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum TooltipPhase {
    #[default]
    Hidden,
    PendingShow,
    Visible,
    PendingHide,
}

/// Advance the show/hide state machine. `spawn` schedules a refresh
/// after the given delay (a GPUI timer task); replacing/clearing the
/// stored task cancels the pending timer (dropping a GPUI `Task`
/// cancels it). Returns whether the bubble may be painted now.
pub(super) fn advance_tooltip_state(
    state: &mut TooltipElementState,
    active: bool,
    config: &OverlayConfig,
    mut spawn: impl FnMut(Duration) -> Task<()>,
) -> bool {
    let now = Instant::now();
    match state.phase {
        TooltipPhase::Hidden if active => {
            if config.hover_delay.is_zero() {
                state.phase = TooltipPhase::Visible;
            } else {
                state.phase = TooltipPhase::PendingShow;
                state.deadline = Some(now + config.hover_delay);
                state.task = Some(spawn(config.hover_delay));
            }
        }
        TooltipPhase::PendingShow => {
            if !active {
                state.phase = TooltipPhase::Hidden;
                state.task = None;
                state.deadline = None;
            } else if state.deadline.is_some_and(|deadline| now >= deadline) {
                state.phase = TooltipPhase::Visible;
                state.task = None;
                state.deadline = None;
            }
        }
        TooltipPhase::Visible if !active => {
            if config.hide_delay.is_zero() {
                state.phase = TooltipPhase::Hidden;
            } else {
                state.phase = TooltipPhase::PendingHide;
                state.deadline = Some(now + config.hide_delay);
                state.task = Some(spawn(config.hide_delay));
            }
        }
        TooltipPhase::PendingHide => {
            if active {
                state.phase = TooltipPhase::Visible;
                state.task = None;
                state.deadline = None;
            } else if state.deadline.is_some_and(|deadline| now >= deadline) {
                state.phase = TooltipPhase::Hidden;
                state.task = None;
                state.deadline = None;
            }
        }
        _ => {}
    }
    state.phase == TooltipPhase::Visible
}

/// The tooltip root element: trigger plus deferred bubble.
///
/// `id()` returns the trigger-derived element id (or the explicit
/// tooltip id), so GPUI assigns this layer a stable `GlobalElementId`
/// and its [`TooltipElementState`] persists across frames for exactly
/// the lifetime of the trigger's presence in the tree.
pub struct TooltipLayer {
    pub(super) trigger: AnyElement,
    pub(super) bubble: AnyElement,
    pub(super) config: OverlayConfig,
    pub(super) shared: Rc<RefCell<TooltipShared>>,
    pub(super) hovered_cell: Rc<Cell<bool>>,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) id_hint: Option<ElementId>,
}

/// Layout state for [`TooltipLayer`] (trigger layout id).
pub struct TooltipLayerState {
    /// Layout id of the wrapped trigger element.
    pub trigger_layout: LayoutId,
    /// Whether the deferred bubble was laid out this frame
    /// (prepaint must drive it so `Deferred` can defer-draw).
    pub bubble_layout: bool,
}

impl Element for TooltipLayer {
    type RequestLayoutState = TooltipLayerState;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id_hint.clone()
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
    ) -> (LayoutId, TooltipLayerState) {
        let trigger_layout = self.trigger.request_layout(window, cx);
        // Skip bubble layout only while certainly hidden (previous
        // frame said invisible AND the trigger is inactive *now*):
        // the deferred bubble subtree is laid out whenever it may
        // be painted this frame. Activity is re-evaluated at layout
        // time from the previous frame's trigger bounds + current
        // mouse/focus, so a hover entry includes the bubble in the
        // same frame instead of depending on a follow-up frame.
        // Stateless triggers (no element id) have no persistent
        // shared/cell state across constructions, so they ALWAYS
        // lay out the bubble (correctness first; documented cost).
        let stateless = self.id_hint.is_none();
        let active_now = (self
            .focus_handle
            .as_ref()
            .is_some_and(|handle| handle.is_focused(window)))
            || self
                .shared
                .borrow()
                .trigger_bounds
                .is_some_and(|bounds| bounds.contains(&window.mouse_position()));
        let layout_bubble =
            stateless || active_now || self.shared.borrow().visible || self.hovered_cell.get();
        let bubble_layout = if layout_bubble {
            Some(self.bubble.request_layout(window, cx))
        } else {
            None
        };
        let style = Style {
            position: Position::Relative,
            display: Display::Flex,
            ..Style::default()
        };
        let mut child_layouts = vec![trigger_layout];
        if let Some(bubble_layout) = bubble_layout {
            child_layouts.push(bubble_layout);
        }
        let layout_id = window.request_layout(style, child_layouts, cx);
        (
            layout_id,
            TooltipLayerState {
                trigger_layout,
                bubble_layout: bubble_layout.is_some(),
            },
        )
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut TooltipLayerState,
        window: &mut Window,
        cx: &mut App,
    ) {
        crate::lifecycle::touch_frame(window);
        let trigger_bounds = window.layout_bounds(request_layout.trigger_layout);
        // Transformed-subtree support: hover is tested in local
        // space (inverse paint transform), while overlay
        // anchoring uses the transformed screen-space bounds.
        let current = window.current_transform();
        let forward = crate::rendering::Transform2D {
            a: current.rotation_scale[0][0],
            c: current.rotation_scale[0][1],
            b: current.rotation_scale[1][0],
            d: current.rotation_scale[1][1],
            e: current.translation[0],
            f: current.translation[1],
        };
        let (hovered, anchor_bounds) = if forward.is_identity() {
            (
                trigger_bounds.contains(&window.mouse_position()),
                trigger_bounds,
            )
        } else {
            let local_mouse = forward.inverse().map_or(window.mouse_position(), |inv| {
                inv.apply(window.mouse_position())
            });
            (
                trigger_bounds.contains(&local_mouse),
                crate::effects::transformed_bounds(trigger_bounds, forward),
            )
        };
        let focused = self
            .focus_handle
            .as_ref()
            .is_some_and(|handle| handle.is_focused(window));
        let active = hovered || focused;
        self.hovered_cell.set(active);

        let visible = match id {
            Some(global_id) => {
                let app: &App = cx;
                let config = self.config;
                window.with_element_state::<TooltipElementState, bool>(
                    global_id,
                    |state, _window| {
                        let mut state = state.unwrap_or_default();
                        let spawn = |delay: Duration| {
                            app.spawn(async move |acx| {
                                acx.background_executor().timer(delay).await;
                                let _ = acx.refresh();
                            })
                        };
                        let visible = advance_tooltip_state(&mut state, active, &config, spawn);
                        (visible, state)
                    },
                )
            }
            // Stateless trigger (no element id): no persistent state,
            // so delays cannot be honoured — hover/focus still works
            // immediately from this frame's measurements.
            None => active,
        };

        {
            let mut shared = self.shared.borrow_mut();
            let was_visible = shared.visible;
            shared.trigger_bounds = Some(anchor_bounds);
            shared.visible = visible;
            drop(shared);
            if was_visible != visible {
                // Bubble layout inclusion changes next frame.
                // NOTE: Window::refresh() is a no-op while drawing
                // in GPUI 0.2.2 (invalidator gate) — the previous
                // code relied on it from prepaint, so a flip on an
                // idle window never scheduled the follow-up frame
                // and the tooltip stayed hidden until unrelated
                // mouse movement. request_animation_frame is the
                // correct in-draw scheduling mechanism.
                crate::motion::request_frame_coalesced(window);
            }
        }
        self.trigger.prepaint(window, cx);
        // Drive the deferred bubble's prepaint so GPUI collects it
        // via Deferred::prepaint -> defer_draw (audit fix: without
        // this the bubble subtree is laid out but never deferred,
        // prepainted, or painted).
        if request_layout.bubble_layout {
            self.bubble.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut TooltipLayerState,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.trigger.paint(window, cx);
        // The bubble is a deferred child: painted by GPUI after the
        // main tree, outside parent clipping.
    }
}

impl IntoElement for TooltipLayer {
    type Element = TooltipLayer;

    fn into_element(self) -> TooltipLayer {
        self
    }
}
