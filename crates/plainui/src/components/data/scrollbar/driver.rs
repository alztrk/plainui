//! driver (split from `scrollbar.rs`; see the parent module docs).

use crate::lifecycle::path_key;
use crate::semantic::SemanticColor;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, Bounds, Div, Element as GpuiElement, ElementId, GlobalElementId,
    Hsla, InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseButton,
    MouseDownEvent, ParentElement, Pixels, Point, Render, ScrollHandle, Size, Stateful,
    StatefulInteractiveElement, Style, Styled, Window, div, point, px, relative, size,
};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

use super::area::*;
use super::area_render::*;
use super::core::*;

use super::*;

/// In-flight smooth-scroll animation (offsets are GPUI points:
/// components are <= 0 as the amount scrolled grows).
#[derive(Debug)]
pub(super) struct ScrollAnimation {
    pub(super) from: Point<Pixels>,
    pub(super) to: Point<Pixels>,
    pub(super) started: std::time::Instant,
    pub(super) duration: std::time::Duration,
}

/// Persistent per-area driver state (scroll areas are rebuilt
/// every frame, so animation state lives in a bounded registry
/// keyed by window + area id).
#[derive(Debug)]
pub(super) struct ScrollDriverState {
    pub(super) behavior: ScrollBehaviorConfig,
    pub(super) orientation: ScrollOrientation,
    pub(super) scroll_padding: ScrollPadding,
    pub(super) animation: Option<ScrollAnimation>,
    pub(super) last_offset: Option<Point<Pixels>>,
    pub(super) last_change: std::time::Instant,
}

impl ScrollDriverState {
    fn new(behavior: ScrollBehaviorConfig, orientation: ScrollOrientation) -> ScrollDriverState {
        ScrollDriverState {
            behavior,
            orientation,
            scroll_padding: ScrollPadding::default(),
            animation: None,
            last_offset: None,
            last_change: std::time::Instant::now(),
        }
    }

    fn snap_point(&self, handle: &ScrollHandle, offset: Point<Pixels>) -> Point<Pixels> {
        let Some(snap) = self.behavior.snap.filter(|snap| snap.is_enabled()) else {
            return offset;
        };
        let max_offset = handle.max_offset();
        let bounds = handle.bounds();
        let mut out = offset;
        if self.orientation != ScrollOrientation::Horizontal {
            let amount = (-f32::from(offset.y)).max(0.0);
            // Scroll padding supplies the snap anchor offset when
            // the snap config does not set its own padding.
            let mut axis_snap = snap;
            if axis_snap.padding.is_none() && self.scroll_padding.top > 0.0 {
                axis_snap.padding = Some(px(self.scroll_padding.top));
            }
            let snapped = axis_snap.snap_amount(
                amount,
                f32::from(max_offset.height),
                f32::from(bounds.size.height),
            );
            out.y = px(-snapped);
        }
        if self.orientation != ScrollOrientation::Vertical {
            let amount = (-f32::from(offset.x)).max(0.0);
            let mut axis_snap = snap;
            if axis_snap.padding.is_none() && self.scroll_padding.left > 0.0 {
                axis_snap.padding = Some(px(self.scroll_padding.left));
            }
            let snapped = axis_snap.snap_amount(
                amount,
                f32::from(max_offset.width),
                f32::from(bounds.size.width),
            );
            out.x = px(-snapped);
        }
        out
    }

    fn enqueue(&mut self, handle: &ScrollHandle, target: Point<Pixels>) {
        if !self.behavior.smooth || self.behavior.duration_ms == 0 {
            handle.set_offset(target);
            self.animation = None;
            self.last_offset = Some(target);
            self.last_change = std::time::Instant::now();
            return;
        }
        self.animation = Some(ScrollAnimation {
            from: handle.offset(),
            to: target,
            started: std::time::Instant::now(),
            duration: std::time::Duration::from_millis(self.behavior.duration_ms.max(1)),
        });
    }

    /// Advance animation/snap state for this frame. Requests a
    /// follow-up frame only while an animation runs or a snap is
    /// pending after scroll activity (bounded; never idle).
    fn tick(&mut self, handle: &ScrollHandle, window: &mut Window) {
        if let Some(animation) = &self.animation {
            let progress = (animation.started.elapsed().as_secs_f32()
                / animation.duration.as_secs_f32())
            .clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - progress).powi(3);
            let from = animation.from;
            let to = animation.to;
            let mixed = point(
                px(f32::from(from.x) + (f32::from(to.x) - f32::from(from.x)) * eased),
                px(f32::from(from.y) + (f32::from(to.y) - f32::from(from.y)) * eased),
            );
            handle.set_offset(mixed);
            self.last_offset = Some(mixed);
            self.last_change = std::time::Instant::now();
            if progress < 1.0 {
                crate::motion::request_frame_coalesced(window);
            } else {
                self.animation = None;
            }
            return;
        }
        let current = handle.offset();
        if self.last_offset != Some(current) {
            self.last_offset = Some(current);
            self.last_change = std::time::Instant::now();
        }
        let Some(snap) = self.behavior.snap.filter(|snap| snap.is_enabled()) else {
            return;
        };
        let _ = snap;
        if self.last_change.elapsed() < std::time::Duration::from_millis(60) {
            // Wait for scrolling to rest, then snap (bounded
            // follow-up frames only while activity just happened).
            crate::motion::request_frame_coalesced(window);
            return;
        }
        let snapped = self.snap_point(handle, current);
        if snapped != current {
            self.enqueue(handle, snapped);
            if self.behavior.smooth && self.animation.is_some() {
                crate::motion::request_frame_coalesced(window);
            }
        }
    }
}

pub(super) const SCROLL_DRIVER_CAP: usize = 64;

thread_local! {
    static SCROLL_DRIVER_STATES: RefCell<(HashMap<String, Rc<RefCell<ScrollDriverState>>>, VecDeque<String>)> =
        RefCell::new((HashMap::new(), VecDeque::new()));
}

pub(super) fn scroll_driver_key(window: &Window, id: &ElementId) -> String {
    format!("{:?}:{}", window.window_handle().window_id(), id)
}

/// Latest published scroll-viewport state for one window path
/// (consumed by sticky positioning to find its nearest scroll
/// ancestor). Bounded; entries expire after one frame generation.
#[derive(Clone, Debug)]
pub(crate) struct ScrollPublish {
    pub(crate) window_key: String,
    pub(crate) path: Vec<ElementId>,
    pub(crate) bounds: Bounds<Pixels>,
    /// Current scroll offset (components ≤ 0 as amount grows).
    pub(crate) offset: Point<Pixels>,
    /// Maximum scroll offset amounts (≥ 0).
    pub(crate) max_offset: Size<Pixels>,
    pub(super) generation: u64,
}

thread_local! {
    static SCROLL_PUBLISH: RefCell<(HashMap<String, ScrollPublish>, VecDeque<String>)> =
        RefCell::new((HashMap::new(), VecDeque::new()));
}

pub(super) fn publish_scroll_state(
    window: &Window,
    path: &[ElementId],
    bounds: Bounds<Pixels>,
    handle: &ScrollHandle,
) {
    if path.is_empty() {
        return;
    }
    let window_key = format!("{:?}", window.window_handle().window_id());
    let key = format!("{window_key}:{}", path_key(path));
    let entry = ScrollPublish {
        window_key,
        path: path.to_vec(),
        bounds,
        offset: handle.offset(),
        max_offset: handle.max_offset(),
        generation: crate::lifecycle::current_generation(),
    };
    SCROLL_PUBLISH.with(|registry| {
        let mut registry = registry.borrow_mut();
        let is_new = !registry.0.contains_key(&key);
        registry.0.insert(key.clone(), entry);
        if is_new {
            registry.1.push_back(key);
            while registry.0.len() > SCROLL_DRIVER_CAP {
                match registry.1.pop_front() {
                    Some(evict) => {
                        registry.0.remove(&evict);
                    }
                    None => break,
                }
            }
        }
    });
}

/// Nearest ancestor scroll viewport for an element at `own_path`
/// (longest proper prefix published this frame generation).
#[must_use]
pub(crate) fn lookup_scroll_for_path(
    window: &Window,
    own_path: &[ElementId],
) -> Option<ScrollPublish> {
    let window_key = format!("{:?}", window.window_handle().window_id());
    let generation = crate::lifecycle::current_generation();
    SCROLL_PUBLISH.with(|registry| {
        let registry = registry.borrow();
        let mut best: Option<&ScrollPublish> = None;
        for entry in registry.0.values() {
            if entry.window_key != window_key
                || generation.saturating_sub(entry.generation) > 1
                || entry.path.len() >= own_path.len()
            {
                continue;
            }
            if own_path[..entry.path.len()] == entry.path[..]
                && best.is_none_or(|current| entry.path.len() > current.path.len())
            {
                best = Some(entry);
            }
        }
        best.cloned()
    })
}

pub(super) fn scroll_driver_state(
    key: &str,
    behavior: ScrollBehaviorConfig,
    orientation: ScrollOrientation,
) -> Rc<RefCell<ScrollDriverState>> {
    SCROLL_DRIVER_STATES.with(|states| {
        let mut states = states.borrow_mut();
        if let Some(state) = states.0.get(key) {
            return Rc::clone(state);
        }
        let state = Rc::new(RefCell::new(ScrollDriverState::new(behavior, orientation)));
        states.0.insert(key.to_string(), Rc::clone(&state));
        states.1.push_back(key.to_string());
        while states.0.len() > SCROLL_DRIVER_CAP {
            match states.1.pop_front() {
                Some(evict) => {
                    states.0.remove(&evict);
                }
                None => break,
            }
        }
        state
    })
}

pub(super) fn apply_scroll_target(
    window: &Window,
    id: &ElementId,
    handle: &ScrollHandle,
    behavior: ScrollBehaviorConfig,
    orientation: ScrollOrientation,
    target: Point<Pixels>,
) {
    if behavior.smooth {
        let key = scroll_driver_key(window, id);
        scroll_driver_state(&key, behavior, orientation)
            .borrow_mut()
            .enqueue(handle, target);
    } else {
        handle.set_offset(target);
    }
}

/// Applies smooth scrolling / snapping around a scroll viewport.
pub(super) struct ScrollDriver {
    pub(super) child: AnyElement,
    pub(super) id: ElementId,
    pub(super) handle: ScrollHandle,
    pub(super) behavior: ScrollBehaviorConfig,
    pub(super) orientation: ScrollOrientation,
    pub(super) padding: ScrollPadding,
}

impl IntoElement for ScrollDriver {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl GpuiElement for ScrollDriver {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let child_layout = self.child.request_layout(window, cx);
        let mut style = Style::default();
        style.display = gpui::Display::Flex;
        style.flex_direction = gpui::FlexDirection::Column;
        style.flex_grow = 1.0;
        style.flex_shrink = 1.0;
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        style.min_size.width = px(0.0).into();
        style.min_size.height = px(0.0).into();
        (window.request_layout(style, [child_layout], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        let key = scroll_driver_key(window, &self.id);
        let state = scroll_driver_state(&key, self.behavior, self.orientation);
        let handle = self.handle.clone();
        {
            let mut state = state.borrow_mut();
            state.behavior = self.behavior;
            state.orientation = self.orientation;
            state.scroll_padding = self.padding;
            state.tick(&handle, window);
        }
        // Publish viewport state for sticky positioning lookups
        // (path-prefix = nearest scroll ancestor).
        if let Some(global_id) = id {
            let path: Vec<ElementId> = global_id.iter().cloned().collect();
            publish_scroll_state(window, &path, bounds, &handle);
        }
        self.child.prepaint(window, _cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
