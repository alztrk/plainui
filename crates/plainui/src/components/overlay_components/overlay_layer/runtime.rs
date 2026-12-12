//! runtime (split from `overlay_layer.rs`; see the parent module docs).

use crate::overlay::DismissReason;
use gpui::{Bounds, Hitbox, Pixels, Point, Task};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use super::api::*;

#[derive(Default)]
#[allow(clippy::struct_excessive_bools)] // open/initialized/drag/resize lifecycle flags are independent
pub(super) struct OverlayRuntime {
    pub(super) shared: std::rc::Rc<std::cell::RefCell<LayerShared>>,
    pub(super) menu_focus: Option<gpui::FocusHandle>,
    pub(super) open: bool,
    pub(super) initialized: bool,
    pub(super) was_open: bool,
    pub(super) closing_since: Option<Instant>,
    pub(super) opened_at: Option<Instant>,
    pub(super) hitbox: Option<Hitbox>,
    pub(super) anchor_point: Option<Point<Pixels>>,
    pub(super) menu_index: usize,
    pub(super) submenu_index: Option<usize>,
    pub(super) scope_pushed: bool,
    pub(super) pending_hide_since: Option<Instant>,
    pub(super) auto_deadline: Option<Instant>,
    pub(super) paused_remaining: Option<Duration>,
    pub(super) typeahead: String,
    pub(super) typeahead_at: Option<Instant>,
    pub(super) pending_show_since: Option<Instant>,
    pub(super) last_mouse: Option<Point<Pixels>>,
    pub(super) last_advance: Option<Instant>,
    pub(super) hover_anchor: Option<Point<Pixels>>,
    pub(super) pending_submenu: Option<(usize, Instant)>,
    pub(super) submenu_close_at: Option<Instant>,
    pub(super) wakeup_deadline: Option<Instant>,
    pub(super) wakeup_task: Option<Task<()>>,
    pub(super) wakeup_fired: Arc<AtomicBool>,
    pub(super) drag_active: bool,
    pub(super) drag_offset: f32,
    pub(super) drag_start: Option<Point<Pixels>>,
    pub(super) drag_last: Option<(Point<Pixels>, Instant)>,
    pub(super) drag_velocity: f32,
    pub(super) resizing: bool,
    pub(super) resize_start: Option<Point<Pixels>>,
    pub(super) resize_base: f32,
    pub(super) resize_size: Option<f32>,
    /// Persistent scroll handle for scrollable surface content
    /// (menus, palette results). Owned by the per-element
    /// runtime so the offset survives rebuilds without keyed
    /// window state or a caller-supplied handle.
    pub(super) scroll_handle: gpui::ScrollHandle,
}

pub(super) struct AdvanceOutcome {
    pub(super) visible: bool,
    pub(super) opacity: f32,
    pub(super) notify: Option<(bool, DismissReason)>,
    pub(super) anchor_bounds: Option<Bounds<Pixels>>,
    pub(super) drag_offset: f32,
    pub(super) resize_size: Option<f32>,
    pub(super) needs_frame: bool,
}

pub(super) fn point_in_triangle(
    p: Point<Pixels>,
    a: Point<Pixels>,
    b: Point<Pixels>,
    c: Point<Pixels>,
) -> bool {
    let sign = |p1: Point<Pixels>, p2: Point<Pixels>, p3: Point<Pixels>| {
        (f32::from(p1.x) - f32::from(p3.x)) * (f32::from(p2.y) - f32::from(p3.y))
            - (f32::from(p2.x) - f32::from(p3.x)) * (f32::from(p1.y) - f32::from(p3.y))
    };
    let d1 = sign(p, a, b);
    let d2 = sign(p, b, c);
    let d3 = sign(p, c, a);
    !((d1 < 0.0 || d2 < 0.0 || d3 < 0.0) && (d1 > 0.0 || d2 > 0.0 || d3 > 0.0))
}

/// Outward drag distance (logical px, clamped at zero) for an
/// edge panel: dragging toward its docked edge is positive.
pub(super) fn drag_outward(edge: EdgeSide, start: Point<Pixels>, pos: Point<Pixels>) -> f32 {
    let delta = match edge {
        EdgeSide::Right => f32::from(pos.x - start.x),
        EdgeSide::Left => f32::from(start.x - pos.x),
        EdgeSide::Bottom => f32::from(pos.y - start.y),
        EdgeSide::Top => f32::from(start.y - pos.y),
    };
    delta.max(0.0)
}

/// Resize delta (logical px): moving the inner edge away from
/// the docked edge grows the panel.
pub(super) fn resize_delta(edge: EdgeSide, start: Point<Pixels>, pos: Point<Pixels>) -> f32 {
    match edge {
        EdgeSide::Right => f32::from(start.x - pos.x),
        EdgeSide::Left => f32::from(pos.x - start.x),
        EdgeSide::Bottom => f32::from(start.y - pos.y),
        EdgeSide::Top => f32::from(pos.y - start.y),
    }
}

/// Panel thickness of `bounds` along `edge`'s axis.
pub(super) fn edge_thickness(edge: EdgeSide, bounds: Bounds<Pixels>) -> f32 {
    match edge {
        EdgeSide::Left | EdgeSide::Right => f32::from(bounds.size.width),
        EdgeSide::Top | EdgeSide::Bottom => f32::from(bounds.size.height),
    }
}

/// Whether `pos` is on the inner (resizable) edge of `bounds`.
pub(super) fn near_inner_edge(edge: EdgeSide, bounds: Bounds<Pixels>, pos: Point<Pixels>) -> bool {
    const GRAB: f32 = 10.0;
    match edge {
        EdgeSide::Right => f32::from(pos.x - bounds.origin.x).abs() <= GRAB,
        EdgeSide::Left => f32::from(bounds.right() - pos.x).abs() <= GRAB,
        EdgeSide::Bottom => f32::from(pos.y - bounds.origin.y).abs() <= GRAB,
        EdgeSide::Top => f32::from(bounds.bottom() - pos.y).abs() <= GRAB,
    }
}
