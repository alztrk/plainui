//! Anchored overlay layer machinery shared by Popover, Dialog,
//! Drawer, menus, hover cards, and toasts.
//!
//! One custom element (`AnchoredLayer`) owns: trigger measurement
//! (transform-aware), deferred content painting through GPUI's
//! deferred path (clipped to the engine-computed frame), the
//! overlay stack (via [`crate::overlay`]), outside-click/Escape
//! dismissal listeners, focus-trap cycling, and enter/exit
//! transitions. Content is built per frame by a builder closure
//! that receives a [`LayerContext`] (theme, close/menu actions,
//! current opacity) during `request_layout`, so interactive
//! content (buttons, rows) is rebuilt with fresh handlers every
//! frame while runtime state lives in GPUI element state keyed by
//! the layer's `GlobalElementId` (explicit id or the structural
//! generated segment from the vendored GPUI patch).

use crate::overlay::{
    DismissConfig, DismissReason, OverlayConfig, OverlayFrame, OverlayKind, compute_overlay,
};
use crate::theme::Theme;
use gpui::{
    AnyElement, App, Bounds, ContentMask, Display, Element, ElementId, FocusHandle,
    GlobalElementId, Hitbox, HitboxBehavior, Hsla, InspectorElementId, IntoElement, LayoutId,
    MouseButton, MouseDownEvent, MouseUpEvent, Pixels, Point, Position, Size, Style, Window, point,
    px, size,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// Open/close change notification (controlled overlays).
pub type OpenChangeHandler = Rc<dyn Fn(bool, DismissReason, &mut Window, &mut App)>;

/// How an overlay is opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TriggerMode {
    /// Click toggles.
    #[default]
    Click,
    /// Hover (with optional delays from `OverlayConfig`).
    Hover,
    /// Focus of the trigger shows it.
    Focus,
    /// Secondary click opens at the cursor point.
    ContextMenu,
    /// No spontaneous opening (controlled/programmatic only).
    Programmatic,
}

/// Where content is placed relative to the anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayerMode {
    /// Anchored placement via the shared overlay engine.
    Anchored,
    /// Centered in the viewport (dialogs).
    Center,
    /// Docked to a viewport edge (drawers/sheets).
    Edge(EdgeSide),
    /// Stacked from a viewport corner (toasts).
    ToastCorner(ToastPosition, usize),
}

/// Viewport edge for drawers/sheets.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EdgeSide {
    /// Left edge.
    Left,
    /// Right edge.
    Right,
    /// Top edge.
    Top,
    /// Bottom edge.
    Bottom,
}

impl EdgeSide {
    /// Parse `left|right|top|bottom`.
    #[must_use]
    pub fn from_name(name: &str) -> Option<EdgeSide> {
        Some(match name.trim().to_lowercase().as_str() {
            "left" => EdgeSide::Left,
            "right" => EdgeSide::Right,
            "top" => EdgeSide::Top,
            "bottom" => EdgeSide::Bottom,
            _ => return None,
        })
    }

    /// Machine name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            EdgeSide::Left => "left",
            EdgeSide::Right => "right",
            EdgeSide::Top => "top",
            EdgeSide::Bottom => "bottom",
        }
    }
}

/// Toast stack corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ToastPosition {
    /// Top-left.
    TopStart,
    /// Top-center.
    TopCenter,
    /// Top-right.
    TopEnd,
    /// Bottom-left.
    BottomStart,
    /// Bottom-center.
    BottomCenter,
    /// Bottom-right (default).
    #[default]
    BottomEnd,
}

impl ToastPosition {
    /// Parse `top-start|top-center|top-end|bottom-start|bottom-center|bottom-end`
    /// (underscores accepted).
    #[must_use]
    pub fn from_name(name: &str) -> Option<ToastPosition> {
        Some(
            match name.trim().to_lowercase().replace('_', "-").as_str() {
                "top-start" => ToastPosition::TopStart,
                "top-center" => ToastPosition::TopCenter,
                "top-end" => ToastPosition::TopEnd,
                "bottom-start" => ToastPosition::BottomStart,
                "bottom-center" => ToastPosition::BottomCenter,
                "bottom-end" => ToastPosition::BottomEnd,
                _ => return None,
            },
        )
    }

    /// Machine name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            ToastPosition::TopStart => "top-start",
            ToastPosition::TopCenter => "top-center",
            ToastPosition::TopEnd => "top-end",
            ToastPosition::BottomStart => "bottom-start",
            ToastPosition::BottomCenter => "bottom-center",
            ToastPosition::BottomEnd => "bottom-end",
        }
    }

    fn is_top(self) -> bool {
        matches!(
            self,
            ToastPosition::TopStart | ToastPosition::TopCenter | ToastPosition::TopEnd
        )
    }

    fn is_start(self) -> bool {
        matches!(self, ToastPosition::TopStart | ToastPosition::BottomStart)
    }

    fn is_center(self) -> bool {
        matches!(self, ToastPosition::TopCenter | ToastPosition::BottomCenter)
    }
}

/// Modal backdrop treatment (resolved tint evaluated at build).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BackdropSpec {
    /// Backdrop blur radius in logical px (fx path).
    pub blur_radius: Option<f32>,
    /// Tint colour (straight alpha).
    pub tint: Hsla,
}

/// Per-frame state handed to content builders.
pub struct LayerContext {
    /// Resolved theme for content built this frame.
    pub theme: Theme,
    /// Close/open/menu actions bound to this layer.
    pub actions: LayerActions,
    /// Effective open state this frame.
    pub open: bool,
    /// Current menu highlight index.
    pub menu_index: usize,
    /// Open submenu item index, if any.
    pub submenu_index: Option<usize>,
    /// Exitfade progress multiplier (1.0 normally, → 0 while closing).
    pub opacity: f32,
    /// Focus handle for menu keyboard navigation (created by the
    /// layer for menu kinds; `None` otherwise).
    pub focus_handle: Option<FocusHandle>,
    /// Edge-panel drag-to-dismiss offset (outward-positive logical
    /// px; zero when not dragging).
    pub drag_offset: f32,
    /// Edge-panel resize thickness override (logical px), when a
    /// resize drag is active or has settled on a new size.
    pub resize_size: Option<f32>,
}

/// Actions bound to one layer instance (gid-captured; usable from
/// any event handler built this frame).
#[derive(Clone)]
pub struct LayerActions {
    gid: GlobalElementId,
    window_id: gpui::WindowId,
    controlled: Option<bool>,
    on_open_change: Option<OpenChangeHandler>,
    valid: bool,
}

impl LayerActions {
    /// Close with a reason.
    pub fn close(&self, window: &mut Window, cx: &mut App, reason: DismissReason) {
        self.set_open(window, cx, false, reason);
    }

    /// Open with a reason.
    pub fn open(&self, window: &mut Window, cx: &mut App, reason: DismissReason) {
        self.set_open(window, cx, true, reason);
    }

    /// Toggle open state.
    pub fn toggle(&self, window: &mut Window, cx: &mut App, reason: DismissReason) {
        let currently = self.is_open(window);
        self.set_open(window, cx, !currently, reason);
    }

    /// Set open state (uncontrolled state + change notification).
    pub fn set_open(&self, window: &mut Window, cx: &mut App, open: bool, reason: DismissReason) {
        if self.valid && self.controlled.is_none() {
            let gid = self.gid.clone();
            window.with_element_state::<OverlayRuntime, ()>(&gid, |state, _window| {
                let mut state = state.unwrap_or_default();
                state.open = open;
                state.initialized = true;
                ((), state)
            });
        }
        if let Some(handler) = &self.on_open_change {
            handler(open, reason, window, cx);
        }
        crate::motion::request_frame_coalesced(window);
    }

    /// Current effective open state.
    #[must_use]
    pub fn is_open(&self, window: &mut Window) -> bool {
        if let Some(controlled) = self.controlled {
            return controlled;
        }
        if !self.valid {
            return false;
        }
        window.with_element_state::<OverlayRuntime, bool>(&self.gid, |state, _window| {
            let state = state.unwrap_or_default();
            (state.open, state)
        })
    }

    /// Set the menu highlight index.
    pub fn set_menu_index(&self, window: &mut Window, index: usize) {
        if !self.valid {
            return;
        }
        window.with_element_state::<OverlayRuntime, ()>(&self.gid, |state, _window| {
            let mut state = state.unwrap_or_default();
            state.menu_index = index;
            ((), state)
        });
        crate::motion::request_frame_coalesced(window);
    }

    /// Current menu highlight index.
    #[must_use]
    pub fn menu_index(&self, window: &mut Window) -> usize {
        if !self.valid {
            return 0;
        }
        window.with_element_state::<OverlayRuntime, usize>(&self.gid, |state, _window| {
            let state = state.unwrap_or_default();
            (state.menu_index, state)
        })
    }

    /// Set the open submenu item (immediate; clears any pending
    /// hover-intent timers).
    pub fn set_submenu(&self, window: &mut Window, index: Option<usize>) {
        if !self.valid {
            return;
        }
        window.with_element_state::<OverlayRuntime, ()>(&self.gid, |state, _window| {
            let mut state = state.unwrap_or_default();
            state.submenu_index = index;
            state.pending_submenu = None;
            state.submenu_close_at = None;
            ((), state)
        });
        crate::motion::request_frame_coalesced(window);
    }

    /// Schedule a submenu open after `delay` (hover intent).
    /// Entering another row or leaving cancels/replaces it via
    /// [`Self::schedule_submenu_close`] / a new schedule.
    pub fn schedule_submenu_open(&self, window: &mut Window, index: usize, delay: Duration) {
        if !self.valid {
            return;
        }
        if delay.is_zero() {
            self.set_submenu(window, Some(index));
            return;
        }
        let deadline = Instant::now() + delay;
        window.with_element_state::<OverlayRuntime, ()>(&self.gid, |state, _window| {
            let mut state = state.unwrap_or_default();
            state.pending_submenu = Some((index, deadline));
            state.submenu_close_at = None;
            ((), state)
        });
        crate::motion::request_frame_coalesced(window);
    }

    /// Schedule the open submenu to close after `delay` (hover
    /// intent). No-op when nothing is open; entering the submenu
    /// surface calls [`Self::cancel_submenu_close`].
    pub fn schedule_submenu_close(&self, window: &mut Window, delay: Duration) {
        if !self.valid {
            return;
        }
        if delay.is_zero() {
            self.set_submenu(window, None);
            return;
        }
        let deadline = Instant::now() + delay;
        window.with_element_state::<OverlayRuntime, ()>(&self.gid, |state, _window| {
            let mut state = state.unwrap_or_default();
            state.pending_submenu = None;
            if state.submenu_index.is_some() && state.submenu_close_at.is_none() {
                state.submenu_close_at = Some(deadline);
            }
            ((), state)
        });
        crate::motion::request_frame_coalesced(window);
    }

    /// Cancel a pending submenu close (pointer reached the
    /// submenu surface, including the safe-triangle crossing).
    pub fn cancel_submenu_close(&self, window: &mut Window) {
        if !self.valid {
            return;
        }
        window.with_element_state::<OverlayRuntime, ()>(&self.gid, |state, _window| {
            let mut state = state.unwrap_or_default();
            state.submenu_close_at = None;
            ((), state)
        });
    }

    /// Typeahead search: append `ch` to the rolling buffer
    /// (800 ms expiry) and find the next entry (from `entries`,
    /// raw index + lowercase label) after the current index whose
    /// label starts with the buffer. Updates the menu index.
    pub fn typeahead(
        &self,
        window: &mut Window,
        ch: char,
        entries: &[(usize, String)],
    ) -> Option<usize> {
        if !self.valid || entries.is_empty() {
            return None;
        }
        let gid = self.gid.clone();
        window.with_element_state::<OverlayRuntime, Option<usize>>(&gid, |state, _window| {
            let mut state = state.unwrap_or_default();
            let now = Instant::now();
            let fresh = state
                .typeahead_at
                .is_some_and(|at| now.duration_since(at) < Duration::from_millis(800));
            let mut buffer = if fresh {
                std::mem::take(&mut state.typeahead)
            } else {
                String::new()
            };
            buffer.push(ch.to_lowercase().next().unwrap_or(ch));
            state.typeahead = buffer.clone();
            state.typeahead_at = Some(now);
            let start = state.menu_index;
            let order: Vec<usize> = (0..entries.len())
                .map(|offset| (start + 1 + offset) % entries.len())
                .collect();
            let mut found = None;
            for pos in order {
                let (raw_index, label) = &entries[pos];
                if label.starts_with(&buffer) {
                    found = Some(*raw_index);
                    break;
                }
            }
            if let Some(index) = found {
                state.menu_index = index;
            }
            (found, state)
        })
    }

    /// Owning window id.
    #[must_use]
    pub const fn window_id(&self) -> gpui::WindowId {
        self.window_id
    }

    /// Set the context-menu anchor point (window coordinates).
    pub fn set_anchor_point(&self, window: &mut Window, cx: &mut App, point: Point<Pixels>) {
        if !self.valid {
            return;
        }
        window.with_element_state::<OverlayRuntime, ()>(&self.gid, |state, _window| {
            let mut state = state.unwrap_or_default();
            state.anchor_point = Some(point);
            state.open = true;
            state.initialized = true;
            ((), state)
        });
        if let Some(handler) = &self.on_open_change {
            handler(true, DismissReason::Programmatic, window, cx);
        }
        crate::motion::request_frame_coalesced(window);
    }
}

/// Content builder invoked during layout (fresh element per frame).
pub type OverlayContentBuilder = Rc<dyn Fn(&LayerContext) -> AnyElement>;

#[derive(Default)]
pub(crate) struct LayerShared {
    pub anchor_bounds: Option<Bounds<Pixels>>,
    pub content_bounds: Option<Bounds<Pixels>>,
    pub visible: bool,
    pub generation: u64,
    /// Drawer drag offset (outward-positive, logical px).
    pub drag_offset: f32,
    /// Drawer resize thickness override (logical px).
    pub resize_size: Option<f32>,
}

/// Drag-to-dismiss / resize behaviour for edge panels (drawers).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DragSpec {
    /// Docked edge.
    pub edge: EdgeSide,
    /// Dismiss distance threshold (logical px).
    pub threshold_px: f32,
    /// Dismiss velocity threshold (logical px/ms).
    pub velocity_px_per_ms: f32,
    /// Edge-drag resizing enabled.
    pub resizable: bool,
    /// Minimum panel thickness (logical px).
    pub min_size: Option<f32>,
    /// Maximum panel thickness (logical px).
    pub max_size: Option<f32>,
    /// Snap points for resize release (logical px).
    pub snap_points: &'static [f32],
}

impl DragSpec {
    /// Defaults for an edge: 80px / 0.5px-per-ms thresholds.
    #[must_use]
    pub const fn new(edge: EdgeSide) -> DragSpec {
        DragSpec {
            edge,
            threshold_px: 80.0,
            velocity_px_per_ms: 0.5,
            resizable: false,
            min_size: None,
            max_size: None,
            snap_points: &[],
        }
    }

    /// Dismiss distance threshold.
    #[must_use]
    pub const fn threshold_px(mut self, value: f32) -> DragSpec {
        self.threshold_px = value;
        self
    }

    /// Dismiss velocity threshold.
    #[must_use]
    pub const fn velocity_px_per_ms(mut self, value: f32) -> DragSpec {
        self.velocity_px_per_ms = value;
        self
    }

    /// Enable edge resizing.
    #[must_use]
    pub const fn resizable(mut self, value: bool) -> DragSpec {
        self.resizable = value;
        self
    }

    /// Minimum thickness.
    #[must_use]
    pub const fn min_size(mut self, value: f32) -> DragSpec {
        self.min_size = Some(value);
        self
    }

    /// Maximum thickness.
    #[must_use]
    pub const fn max_size(mut self, value: f32) -> DragSpec {
        self.max_size = Some(value);
        self
    }

    /// Snap points (logical px).
    #[must_use]
    pub const fn snap_points(mut self, points: &'static [f32]) -> DragSpec {
        self.snap_points = points;
        self
    }
}

#[derive(Default)]
struct OverlayRuntime {
    open: bool,
    initialized: bool,
    was_open: bool,
    closing_since: Option<Instant>,
    opened_at: Option<Instant>,
    hitbox: Option<Hitbox>,
    anchor_point: Option<Point<Pixels>>,
    menu_index: usize,
    submenu_index: Option<usize>,
    scope_pushed: bool,
    pending_hide_since: Option<Instant>,
    auto_deadline: Option<Instant>,
    paused_remaining: Option<Duration>,
    typeahead: String,
    typeahead_at: Option<Instant>,
    pending_show_since: Option<Instant>,
    last_mouse: Option<Point<Pixels>>,
    last_advance: Option<Instant>,
    hover_anchor: Option<Point<Pixels>>,
    pending_submenu: Option<(usize, Instant)>,
    submenu_close_at: Option<Instant>,
    drag_active: bool,
    drag_offset: f32,
    drag_start: Option<Point<Pixels>>,
    drag_last: Option<(Point<Pixels>, Instant)>,
    drag_velocity: f32,
    resizing: bool,
    resize_start: Option<Point<Pixels>>,
    resize_base: f32,
    resize_size: Option<f32>,
}

struct AdvanceOutcome {
    visible: bool,
    opacity: f32,
    notify: Option<(bool, DismissReason)>,
    anchor_bounds: Option<Bounds<Pixels>>,
    drag_offset: f32,
    resize_size: Option<f32>,
    needs_frame: bool,
}

fn point_in_triangle(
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
fn drag_outward(edge: EdgeSide, start: Point<Pixels>, pos: Point<Pixels>) -> f32 {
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
fn resize_delta(edge: EdgeSide, start: Point<Pixels>, pos: Point<Pixels>) -> f32 {
    match edge {
        EdgeSide::Right => f32::from(start.x - pos.x),
        EdgeSide::Left => f32::from(pos.x - start.x),
        EdgeSide::Bottom => f32::from(start.y - pos.y),
        EdgeSide::Top => f32::from(pos.y - start.y),
    }
}

/// Panel thickness of `bounds` along `edge`'s axis.
fn edge_thickness(edge: EdgeSide, bounds: Bounds<Pixels>) -> f32 {
    match edge {
        EdgeSide::Left | EdgeSide::Right => f32::from(bounds.size.width),
        EdgeSide::Top | EdgeSide::Bottom => f32::from(bounds.size.height),
    }
}

/// Whether `pos` is on the inner (resizable) edge of `bounds`.
fn near_inner_edge(edge: EdgeSide, bounds: Bounds<Pixels>, pos: Point<Pixels>) -> bool {
    const GRAB: f32 = 10.0;
    match edge {
        EdgeSide::Right => f32::from(pos.x - bounds.origin.x).abs() <= GRAB,
        EdgeSide::Left => f32::from(bounds.right() - pos.x).abs() <= GRAB,
        EdgeSide::Bottom => f32::from(pos.y - bounds.origin.y).abs() <= GRAB,
        EdgeSide::Top => f32::from(bounds.bottom() - pos.y).abs() <= GRAB,
    }
}

/// The anchored overlay layer element.
pub struct AnchoredLayer {
    trigger: AnyElement,
    builder: OverlayContentBuilder,
    shared: Rc<RefCell<LayerShared>>,
    config: OverlayConfig,
    dismiss: DismissConfig,
    kind: OverlayKind,
    mode: LayerMode,
    backdrop: Option<BackdropSpec>,
    id_hint: Option<ElementId>,
    controlled_open: Option<bool>,
    on_open_change: Option<OpenChangeHandler>,
    trigger_mode: TriggerMode,
    trigger_focus: Option<FocusHandle>,
    focus_handles: Vec<FocusHandle>,
    trap: crate::focus::FocusTrapConfig,
    modal: bool,
    initial_open: bool,
    auto_close: Option<Duration>,
    pause_on_hover: bool,
    exit_duration: Duration,
    theme: Option<Theme>,
    stack_name: String,
    menu_focus: Option<FocusHandle>,
    deferred: Option<AnyElement>,
    drag: Option<DragSpec>,
}

impl AnchoredLayer {
    /// Build a layer (used by overlay components in this crate).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        trigger: AnyElement,
        builder: OverlayContentBuilder,
        config: OverlayConfig,
        dismiss: DismissConfig,
        kind: OverlayKind,
        mode: LayerMode,
    ) -> AnchoredLayer {
        AnchoredLayer {
            trigger,
            builder,
            shared: Rc::new(RefCell::new(LayerShared::default())),
            config,
            dismiss,
            kind,
            mode,
            backdrop: None,
            id_hint: None,
            controlled_open: None,
            on_open_change: None,
            trigger_mode: TriggerMode::Click,
            trigger_focus: None,
            focus_handles: Vec::new(),
            trap: crate::focus::FocusTrapConfig::new(),
            modal: false,
            initial_open: false,
            auto_close: None,
            pause_on_hover: false,
            exit_duration: Duration::ZERO,
            theme: None,
            stack_name: String::new(),
            menu_focus: None,
            deferred: None,
            drag: None,
        }
    }

    /// Edge-panel drag-to-dismiss / resize spec (drawers only;
    /// ignored for other layer modes).
    pub(crate) fn drag(mut self, drag: Option<DragSpec>) -> AnchoredLayer {
        self.drag = drag;
        self
    }

    pub(crate) fn backdrop(mut self, backdrop: Option<BackdropSpec>) -> AnchoredLayer {
        self.backdrop = backdrop;
        self
    }

    pub(crate) fn id_hint(mut self, id: Option<ElementId>) -> AnchoredLayer {
        self.id_hint = id;
        self
    }

    pub(crate) fn controlled(
        mut self,
        open: Option<bool>,
        on_open_change: Option<OpenChangeHandler>,
    ) -> AnchoredLayer {
        self.controlled_open = open;
        self.on_open_change = on_open_change;
        self
    }

    pub(crate) fn trigger_mode(mut self, mode: TriggerMode) -> AnchoredLayer {
        self.trigger_mode = mode;
        self
    }

    pub(crate) fn trigger_focus(mut self, handle: Option<FocusHandle>) -> AnchoredLayer {
        self.trigger_focus = handle;
        self
    }

    pub(crate) fn focus_handles(mut self, handles: Vec<FocusHandle>) -> AnchoredLayer {
        self.focus_handles = handles;
        self
    }

    pub(crate) fn trap(mut self, trap: crate::focus::FocusTrapConfig) -> AnchoredLayer {
        self.trap = trap;
        self
    }

    pub(crate) fn modal(mut self, modal: bool) -> AnchoredLayer {
        self.modal = modal;
        self
    }

    pub(crate) fn initial_open(mut self, open: bool) -> AnchoredLayer {
        self.initial_open = open;
        self
    }

    pub(crate) fn auto_close(mut self, auto_close: Option<Duration>) -> AnchoredLayer {
        self.auto_close = auto_close;
        self
    }

    pub(crate) fn pause_on_hover(mut self, value: bool) -> AnchoredLayer {
        self.pause_on_hover = value;
        self
    }

    pub(crate) fn exit_duration(mut self, duration: Duration) -> AnchoredLayer {
        self.exit_duration = duration;
        self
    }

    pub(crate) fn theme(mut self, theme: Option<Theme>) -> AnchoredLayer {
        self.theme = theme;
        self
    }

    pub(crate) fn stack_name(mut self, name: impl Into<String>) -> AnchoredLayer {
        self.stack_name = name.into();
        self
    }

    fn actions_for(&self, gid: Option<&GlobalElementId>, window: &Window) -> LayerActions {
        LayerActions {
            gid: gid.cloned().unwrap_or_default(),
            window_id: window.window_handle().window_id(),
            controlled: self.controlled_open,
            on_open_change: self.on_open_change.clone(),
            valid: gid.is_some(),
        }
    }

    fn priority(&self) -> usize {
        match self.kind {
            OverlayKind::Tooltip => 2,
            OverlayKind::Anchored | OverlayKind::HoverCard => 3,
            OverlayKind::Menu => 4,
            OverlayKind::Drawer => 5,
            OverlayKind::ModalDialog | OverlayKind::AlertDialog => 6,
            OverlayKind::Notification => 7,
        }
    }
}

pub struct LayerLayoutState {
    pub trigger_layout: LayoutId,
    pub content_layout: bool,
}

impl Element for AnchoredLayer {
    type RequestLayoutState = LayerLayoutState;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id_hint.clone()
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
    ) -> (LayoutId, LayerLayoutState) {
        crate::lifecycle::touch_frame(window);
        let trigger_layout = self.trigger.request_layout(window, cx);
        let (rt_open, menu_index, submenu_index, closing_opacity, drag_offset_now, resize_now) =
            match id {
                Some(gid) => window.with_element_state::<
                    OverlayRuntime,
                    (bool, usize, Option<usize>, f32, f32, Option<f32>),
                >(gid, |state, _window| {
                    let state = state.unwrap_or_default();
                    let opacity = match (state.closing_since, self.exit_duration) {
                        (Some(since), exit) if !exit.is_zero() => {
                            1.0 - (since.elapsed().as_secs_f32() / exit.as_secs_f32())
                                .clamp(0.0, 1.0)
                        }
                        _ => 1.0,
                    };
                    (
                        (
                            state.open,
                            state.menu_index,
                            state.submenu_index,
                            opacity,
                            state.drag_offset,
                            state.resize_size,
                        ),
                        state,
                    )
                }),
                None => (self.initial_open, 0, None, 1.0, 0.0, None),
            };
        let effective_open = self.controlled_open.unwrap_or(rt_open);
        let shared = self.shared.borrow();
        let hover_active = self.trigger_mode == TriggerMode::Hover
            && (shared
                .anchor_bounds
                .is_some_and(|bounds| bounds.contains(&window.mouse_position()))
                || shared
                    .content_bounds
                    .is_some_and(|bounds| bounds.contains(&window.mouse_position()))
                || self
                    .trigger_focus
                    .as_ref()
                    .is_some_and(|handle| handle.is_focused(window)));
        let prev_visible = shared.visible;
        drop(shared);
        let focus_active = self.trigger_mode == TriggerMode::Focus
            && self
                .trigger_focus
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window));
        let may_show = effective_open || prev_visible || hover_active || focus_active;
        let content_layout = if may_show {
            if matches!(self.kind, OverlayKind::Menu) && self.menu_focus.is_none() {
                self.menu_focus = Some(cx.focus_handle());
            }
            let actions = self.actions_for(id, window);
            let ctx = LayerContext {
                theme: crate::theme::resolve_theme(self.theme.clone()),
                actions,
                open: effective_open,
                menu_index,
                submenu_index,
                opacity: closing_opacity,
                focus_handle: self.menu_focus.clone(),
                drag_offset: drag_offset_now,
                resize_size: resize_now,
            };
            let content = (self.builder)(&ctx);
            let mut deferred = gpui::deferred(OverlayContent {
                content,
                shared: self.shared.clone(),
                config: self.config,
                mode: self.mode,
                backdrop: self.backdrop,
                modal: self.modal,
                drag_offset: drag_offset_now,
                resize_size: resize_now,
            })
            .with_priority(self.priority())
            .into_any_element();
            let layout = deferred.request_layout(window, cx);
            self.deferred = Some(deferred);
            Some(layout)
        } else {
            self.deferred = None;
            None
        };
        let style = Style {
            position: Position::Relative,
            display: Display::Flex,
            ..Style::default()
        };
        let mut child_layouts = vec![trigger_layout];
        if let Some(content_layout) = content_layout {
            child_layouts.push(content_layout);
        }
        let layout_id = window.request_layout(style, child_layouts, cx);
        (
            layout_id,
            LayerLayoutState {
                trigger_layout,
                content_layout: content_layout.is_some(),
            },
        )
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut LayerLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        crate::lifecycle::touch_frame(window);
        let trigger_bounds = window.layout_bounds(request_layout.trigger_layout);
        let current = window.current_transform();
        let forward = crate::rendering::Transform2D {
            a: current.rotation_scale[0][0],
            c: current.rotation_scale[0][1],
            b: current.rotation_scale[1][0],
            d: current.rotation_scale[1][1],
            e: current.translation[0],
            f: current.translation[1],
        };
        let screen_anchor = if forward.is_identity() {
            trigger_bounds
        } else {
            crate::effects::transformed_bounds(trigger_bounds, forward)
        };
        let config = self.config;
        let dismiss = self.dismiss;
        let controlled = self.controlled_open;
        let modal = self.modal;
        let kind = self.kind;
        let trigger_mode = self.trigger_mode;
        let auto_close = self.auto_close;
        let pause_on_hover = self.pause_on_hover;
        let exit_duration = self.exit_duration;
        let trap = self.trap;
        let initial_open = self.initial_open;
        let focus_handles = self.focus_handles.clone();
        let stack_name = self.stack_name.clone();
        let menu_focus = self.menu_focus.clone();
        let trigger_focus = self.trigger_focus.clone();
        let window_id = window.window_handle().window_id();
        let mouse = window.mouse_position();
        let viewport = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
        let shared_anchor = self.shared.borrow().anchor_bounds;
        let shared_content = self.shared.borrow().content_bounds;
        let outcome = match id {
            Some(gid) => {
                let gid_owned = gid.clone();
                window.with_element_state::<OverlayRuntime, AdvanceOutcome>(
                    &gid_owned,
                    |state, window| {
                        let mut state = state.unwrap_or_default();
                        if !state.initialized {
                            state.initialized = true;
                            state.open = initial_open;
                            state.was_open = initial_open;
                        }
                        if trigger_mode == TriggerMode::ContextMenu {
                            if let Some(point) = state.anchor_point {
                                // anchor rect overridden below
                                let _ = point;
                            }
                        }
                        let trigger_hovered = state
                            .hitbox
                            .as_ref()
                            .is_some_and(|hitbox| hitbox.is_hovered(window))
                            || screen_anchor.contains(&mouse);
                        let content_hovered =
                            shared_content.is_some_and(|bounds| bounds.contains(&mouse));
                        let mut needs_frame = false;
                        // Safe triangle: while the pointer travels
                        // from the last trigger/content position
                        // toward the content, crossing the gap
                        // between them must not start the hide timer.
                        let in_safe_triangle = match (state.hover_anchor, shared_content) {
                            (Some(_apex), Some(_content)) if content_hovered => false,
                            (Some(apex), Some(content)) => {
                                let corners = [
                                    point(content.origin.x, content.origin.y),
                                    point(content.right(), content.origin.y),
                                    point(content.origin.x, content.bottom()),
                                    point(content.right(), content.bottom()),
                                ];
                                // The two content corners nearest the
                                // apex form the base of the safe region.
                                let mut sorted = corners;
                                sorted.sort_by(|a, b| {
                                    let da = (f32::from(a.x - apex.x)).powi(2)
                                        + (f32::from(a.y - apex.y)).powi(2);
                                    let db = (f32::from(b.x - apex.x)).powi(2)
                                        + (f32::from(b.y - apex.y)).powi(2);
                                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                                });
                                point_in_triangle(mouse, apex, sorted[0], sorted[1])
                            }
                            _ => false,
                        };
                        if trigger_hovered || content_hovered {
                            state.hover_anchor = Some(mouse);
                        }
                        state.last_mouse = Some(mouse);
                        state.last_advance = Some(Instant::now());
                        let mut requested = controlled.unwrap_or(state.open);
                        if trigger_mode == TriggerMode::Hover {
                            let focused = trigger_focus
                                .as_ref()
                                .is_some_and(|handle| handle.is_focused(window));
                            let active =
                                trigger_hovered || content_hovered || focused || in_safe_triangle;
                            if active {
                                // Show delay (hover intent): the
                                // pointer must dwell before opening.
                                // Cancellation is implicit: leaving
                                // clears `pending_show_since` below.
                                if config.hover_delay.is_zero() {
                                    state.pending_show_since = None;
                                    requested = true;
                                } else {
                                    match state.pending_show_since {
                                        None => {
                                            state.pending_show_since = Some(Instant::now());
                                            requested = state.was_open;
                                            needs_frame = true;
                                        }
                                        Some(since) if since.elapsed() >= config.hover_delay => {
                                            state.pending_show_since = None;
                                            requested = true;
                                        }
                                        Some(_) => {
                                            requested = state.was_open;
                                            needs_frame = true;
                                        }
                                    }
                                }
                            } else {
                                state.pending_show_since = None;
                                requested = false;
                            }
                        } else if trigger_mode == TriggerMode::Focus {
                            requested = trigger_focus
                                .as_ref()
                                .is_some_and(|handle| handle.is_focused(window));
                        }
                        // Submenu hover-intent timers (menus).
                        if let Some((index, deadline)) = state.pending_submenu {
                            if Instant::now() >= deadline {
                                state.submenu_index = Some(index);
                                state.pending_submenu = None;
                                state.submenu_close_at = None;
                            } else {
                                needs_frame = true;
                            }
                        }
                        if let Some(deadline) = state.submenu_close_at {
                            if Instant::now() >= deadline {
                                state.submenu_index = None;
                                state.submenu_close_at = None;
                                state.pending_submenu = None;
                            } else {
                                needs_frame = true;
                            }
                        }
                        // Scroll behaviour: close on anchor movement.
                        let mut notify: Option<(bool, DismissReason)> = None;
                        if let Some(prev) = shared_anchor {
                            let moved = (prev.origin.x - screen_anchor.origin.x).abs() > px(0.5)
                                || (prev.origin.y - screen_anchor.origin.y).abs() > px(0.5);
                            if moved
                                && requested
                                && dismiss.on_scroll == crate::overlay::ScrollBehavior::Close
                            {
                                requested = false;
                                if controlled.is_none() {
                                    state.open = false;
                                }
                                notify = Some((false, DismissReason::Scroll));
                            }
                        }
                        // Auto-close timeout (with hover pause).
                        if requested {
                            if pause_on_hover && trigger_hovered {
                                if let Some(deadline) = state.auto_deadline.take() {
                                    state.paused_remaining =
                                        Some(deadline.saturating_duration_since(Instant::now()));
                                }
                            } else if let Some(deadline) = state.auto_deadline {
                                if Instant::now() >= deadline {
                                    requested = false;
                                    state.auto_deadline = None;
                                    state.paused_remaining = None;
                                    if controlled.is_none() {
                                        state.open = false;
                                    }
                                    notify = Some((false, DismissReason::Timeout));
                                }
                            }
                            if pause_on_hover
                                && !trigger_hovered
                                && state.auto_deadline.is_none()
                                && let Some(remaining) = state.paused_remaining.take()
                            {
                                state.auto_deadline = Some(Instant::now() + remaining);
                            }
                        }
                        // Hover hide delay grace.
                        if trigger_mode == TriggerMode::Hover && !requested && state.was_open {
                            match state.pending_hide_since {
                                None => {
                                    state.pending_hide_since = Some(Instant::now());
                                    requested = true;
                                    needs_frame = true;
                                }
                                Some(since) => {
                                    if since.elapsed() >= config.hide_delay {
                                        state.pending_hide_since = None;
                                        // fall through: requested stays false
                                    } else {
                                        requested = true;
                                        needs_frame = true;
                                    }
                                }
                            }
                        } else if requested {
                            state.pending_hide_since = None;
                        }
                        // Exit transition still animating: keep
                        // frames coming until it settles.
                        if state.closing_since.is_some() {
                            needs_frame = true;
                        }
                        let just_opened = requested && !state.was_open;
                        let just_closed = !requested && state.was_open;
                        if just_opened {
                            state.opened_at = Some(Instant::now());
                            state.closing_since = None;
                            if let Some(duration) = auto_close {
                                state.auto_deadline = Some(Instant::now() + duration);
                            }
                            crate::overlay::stack_push(window_id, gid_owned.to_vec(), kind);
                            if modal || trap.enabled {
                                crate::focus::push_scope(
                                    window,
                                    stack_name.clone(),
                                    focus_handles.clone(),
                                );
                                state.scope_pushed = true;
                                if !focus_handles.is_empty() {
                                    crate::focus::focus_index(window, trap.initial_index);
                                }
                            }
                            if matches!(kind, OverlayKind::Menu) {
                                if let Some(handle) = &menu_focus {
                                    handle.focus(window);
                                }
                            }
                        }
                        if just_closed {
                            state.closing_since = Some(Instant::now());
                            if controlled.is_none() {
                                state.open = false;
                            }
                        }
                        let closing = state.closing_since.is_some()
                            && (!exit_duration.is_zero()
                                || state.closing_since.unwrap().elapsed() < exit_duration);
                        let visible = requested || closing;
                        let opacity = match (state.closing_since, exit_duration) {
                            (Some(since), exit) if !exit.is_zero() => {
                                1.0 - (since.elapsed().as_secs_f32() / exit.as_secs_f32())
                                    .clamp(0.0, 1.0)
                            }
                            _ => 1.0,
                        };
                        if !visible && state.closing_since.is_some() {
                            state.closing_since = None;
                            state.was_open = false;
                            state.auto_deadline = None;
                            state.paused_remaining = None;
                            crate::overlay::stack_pop(window_id, &gid_owned[..]);
                            if state.scope_pushed {
                                state.scope_pushed = false;
                                let previous = crate::focus::pop_scope(window);
                                if trap.restore_on_close
                                    && crate::config::current().focus.restore_on_close
                                    && let Some(handle) = previous
                                {
                                    handle.focus(window);
                                }
                            }
                        }
                        if visible {
                            crate::overlay::stack_touch(window_id, &gid_owned[..]);
                            state.was_open = true;
                        }
                        let anchor_bounds = match state.anchor_point {
                            Some(p) if trigger_mode == TriggerMode::ContextMenu => {
                                Bounds::new(p, size(px(1.0), px(1.0)))
                            }
                            _ => screen_anchor,
                        };
                        (
                            AdvanceOutcome {
                                visible,
                                opacity,
                                notify,
                                anchor_bounds: Some(anchor_bounds),
                                drag_offset: state.drag_offset,
                                resize_size: state.resize_size,
                                needs_frame,
                            },
                            state,
                        )
                    },
                )
            }
            None => AdvanceOutcome {
                visible: controlled.unwrap_or(initial_open),
                opacity: 1.0,
                notify: None,
                anchor_bounds: Some(screen_anchor),
                drag_offset: 0.0,
                resize_size: None,
                needs_frame: false,
            },
        };
        let _ = outcome.opacity;
        if let Some((open, reason)) = outcome.notify {
            if let Some(handler) = &self.on_open_change {
                handler(open, reason, window, cx);
            }
        }
        {
            let mut shared = self.shared.borrow_mut();
            let anchor_visible = outcome.anchor_bounds.is_some_and(|anchor| {
                anchor.right() > viewport.origin.x
                    && anchor.left() < viewport.right()
                    && anchor.bottom() > viewport.origin.y
                    && anchor.top() < viewport.bottom()
            });
            shared.anchor_bounds = outcome.anchor_bounds;
            shared.visible = outcome.visible
                && (dismiss.on_scroll != crate::overlay::ScrollBehavior::HideWhenAnchorLeaves
                    || anchor_visible);
            shared.drag_offset = outcome.drag_offset;
            shared.resize_size = outcome.resize_size;
            shared.generation = crate::lifecycle::current_generation();
        }
        if outcome.needs_frame {
            crate::motion::request_frame_coalesced(window);
        }
        if self.deferred.is_some() && request_layout.content_layout {
            if let Some(deferred) = self.deferred.as_mut() {
                deferred.prepaint(window, cx);
            }
        }
        self.trigger.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut LayerLayoutState,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.trigger.paint(window, cx);
        let Some(gid) = id else { return };
        // Trigger hitbox for next-frame hover/toggle detection.
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        {
            let gid_owned = gid.clone();
            let hitbox_clone = hitbox.clone();
            window.with_element_state::<OverlayRuntime, ()>(&gid_owned, |state, _window| {
                let mut state = state.unwrap_or_default();
                state.hitbox = Some(hitbox_clone);
                ((), state)
            });
        }
        let actions = self.actions_for(Some(gid), window);
        let shared = self.shared.clone();
        let dismiss = self.dismiss;
        let trigger_mode = self.trigger_mode;
        let modal = self.modal;
        let trap = self.trap;
        let window_id = window.window_handle().window_id();
        let path: Vec<ElementId> = gid.to_vec();
        // Outside-click dismissal (capture, before target handlers).
        {
            let actions = actions.clone();
            let shared = shared.clone();
            let path = path.clone();
            let hitbox = hitbox.clone();
            window.on_mouse_event(move |_event: &MouseDownEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Capture {
                    return;
                }
                if trigger_mode == TriggerMode::ContextMenu {
                    return;
                }
                let visible = shared.borrow().visible;
                if !visible || !dismiss.on_outside_click {
                    return;
                }
                if !crate::overlay::stack_is_top(window_id, &path) {
                    return;
                }
                let pos = window.mouse_position();
                let in_content = shared
                    .borrow()
                    .content_bounds
                    .is_some_and(|bounds| bounds.contains(&pos));
                if !in_content && !hitbox.is_hovered(window) {
                    actions.close(window, cx, DismissReason::OutsideClick);
                    if !dismiss.propagate_outside_click {
                        cx.stop_propagation();
                    }
                }
            });
        }
        // Trigger toggle (click) / context-menu open (right-down).
        {
            let actions = actions.clone();
            let hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, _phase, window, cx| {
                if trigger_mode == TriggerMode::Click
                    && event.button == MouseButton::Left
                    && hitbox.is_hovered(window)
                {
                    actions.toggle(window, cx, DismissReason::TriggerToggle);
                }
            });
        }
        if trigger_mode == TriggerMode::ContextMenu {
            let actions = actions.clone();
            let hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, _phase, window, cx| {
                if event.button == MouseButton::Right && hitbox.is_hovered(window) {
                    actions.set_anchor_point(window, cx, window.mouse_position());
                    cx.stop_propagation();
                }
            });
        }
        // Context-menu keyboard open (Shift+F10 / Menu key while
        // the trigger holds focus).
        if trigger_mode == TriggerMode::ContextMenu {
            let actions = actions.clone();
            let hitbox = hitbox.clone();
            let trigger_focus = self.trigger_focus.clone();
            window.on_key_event(move |event: &gpui::KeyDownEvent, _phase, window, cx| {
                let is_menu_key = (event.keystroke.key == "f10" && event.keystroke.modifiers.shift)
                    || event.keystroke.key == "menu";
                if !is_menu_key {
                    return;
                }
                let focused = trigger_focus
                    .as_ref()
                    .is_some_and(|handle| handle.is_focused(window));
                if !focused {
                    return;
                }
                let origin = hitbox.bounds.origin;
                actions.set_anchor_point(window, cx, point(origin.x + px(8.0), origin.y + px(8.0)));
                cx.stop_propagation();
            });
        }
        // Edge-panel drag-to-dismiss / resize. Pointer capture is
        // owned through the shared Pointer Capture Engine: moves
        // outside the window, capture loss and Escape all clean up
        // drag state instead of leaving it stuck.
        let capture_owner = format!("overlay-drag:{path:?}");
        if let Some(spec) = self.drag {
            let shared_drag = shared.clone();
            let gid_down = gid.clone();
            let owner_down = capture_owner.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, _phase, window, _cx| {
                if event.button != MouseButton::Left {
                    return;
                }
                let pos = window.mouse_position();
                let Some(content) = shared_drag.borrow().content_bounds else {
                    return;
                };
                if !content.contains(&pos) {
                    return;
                }
                let resizing = spec.resizable && near_inner_edge(spec.edge, content, pos);
                let lost_gid = gid_down.clone();
                let lost_owner = owner_down.clone();
                let acquired = crate::pointer_capture::acquire(
                    window,
                    owner_down.clone(),
                    move |window, _cx| {
                        let _ = &lost_owner;
                        window.with_element_state::<OverlayRuntime, ()>(
                            &lost_gid,
                            |state, _window| {
                                let mut state = state.unwrap_or_default();
                                state.drag_active = false;
                                state.resizing = false;
                                state.drag_offset = 0.0;
                                state.drag_start = None;
                                state.drag_last = None;
                                state.resize_start = None;
                                ((), state)
                            },
                        );
                        crate::motion::request_frame_coalesced(window);
                    },
                );
                if !acquired {
                    return;
                }
                let now = Instant::now();
                window.with_element_state::<OverlayRuntime, ()>(&gid_down, |state, _window| {
                    let mut state = state.unwrap_or_default();
                    if resizing {
                        state.resizing = true;
                        state.resize_start = Some(pos);
                        state.resize_base = state
                            .resize_size
                            .unwrap_or_else(|| edge_thickness(spec.edge, content));
                        state.drag_active = false;
                    } else {
                        state.drag_active = true;
                        state.drag_start = Some(pos);
                        state.drag_last = Some((pos, now));
                        state.drag_velocity = 0.0;
                        state.drag_offset = 0.0;
                    }
                    ((), state)
                });
                crate::motion::request_frame_coalesced(window);
            });
            let shared_move = shared.clone();
            let gid_move = gid.clone();
            window.on_mouse_event(move |_event: &gpui::MouseMoveEvent, _phase, window, _cx| {
                let pos = window.mouse_position();
                let viewport = window.viewport_size();
                let max_thickness = match spec.edge {
                    EdgeSide::Left | EdgeSide::Right => f32::from(viewport.width),
                    EdgeSide::Top | EdgeSide::Bottom => f32::from(viewport.height),
                };
                let mut active = false;
                window.with_element_state::<OverlayRuntime, ()>(&gid_move, |state, _window| {
                    let mut state = state.unwrap_or_default();
                    if state.resizing {
                        active = true;
                        if let Some(start) = state.resize_start {
                            let min = spec.min_size.unwrap_or(80.0);
                            let max = spec.max_size.unwrap_or(max_thickness).min(max_thickness);
                            state.resize_size = Some(
                                (state.resize_base + resize_delta(spec.edge, start, pos))
                                    .clamp(min, max.max(min)),
                            );
                        }
                    } else if state.drag_active {
                        active = true;
                        if let Some(start) = state.drag_start {
                            let outward = drag_outward(spec.edge, start, pos);
                            let now = Instant::now();
                            if let Some((last_pos, last_at)) = state.drag_last {
                                let elapsed_ms = now.duration_since(last_at).as_secs_f32() * 1000.0;
                                if elapsed_ms > 0.0 {
                                    let last_outward = drag_outward(spec.edge, start, last_pos);
                                    let velocity = (outward - last_outward) / elapsed_ms;
                                    state.drag_velocity =
                                        state.drag_velocity * 0.6 + velocity * 0.4;
                                }
                            }
                            state.drag_last = Some((pos, now));
                            state.drag_offset = outward;
                        }
                    }
                    ((), state)
                });
                let _ = &shared_move;
                if active {
                    crate::motion::request_frame_coalesced(window);
                }
            });
            let actions_up = actions.clone();
            let gid_up = gid.clone();
            let owner_up = capture_owner.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, _phase, window, cx| {
                if event.button != MouseButton::Left {
                    return;
                }
                crate::pointer_capture::release(window, &owner_up);
                let mut dismiss = false;
                let mut was_active = false;
                window.with_element_state::<OverlayRuntime, ()>(&gid_up, |state, _window| {
                    let mut state = state.unwrap_or_default();
                    if state.resizing {
                        was_active = true;
                        state.resizing = false;
                        state.resize_start = None;
                        // Snap to the nearest snap point within reach.
                        if let Some(current) = state.resize_size {
                            if let Some((_, nearest)) = spec
                                .snap_points
                                .iter()
                                .map(|&point| ((point - current).abs(), point))
                                .min_by(|a, b| {
                                    a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal)
                                })
                                .filter(|(distance, _)| *distance <= 16.0)
                            {
                                state.resize_size = Some(nearest);
                            }
                        }
                    } else if state.drag_active {
                        was_active = true;
                        state.drag_active = false;
                        state.drag_start = None;
                        state.drag_last = None;
                        dismiss = state.drag_offset >= spec.threshold_px
                            || (state.drag_velocity >= spec.velocity_px_per_ms
                                && state.drag_offset >= 16.0);
                        if !dismiss {
                            state.drag_offset = 0.0;
                        }
                        state.drag_velocity = 0.0;
                    }
                    ((), state)
                });
                if dismiss {
                    actions_up.close(window, cx, DismissReason::Swipe);
                } else if was_active {
                    crate::motion::request_frame_coalesced(window);
                }
            });
        }
        // Escape + focus-trap tab cycling (capture).
        {
            let actions = actions.clone();
            let shared = shared.clone();
            let path = path.clone();
            let drag_gid = gid.clone();
            let drag_owner = capture_owner.clone();
            window.on_key_event(move |event: &gpui::KeyDownEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Capture {
                    return;
                }
                let visible = shared.borrow().visible;
                if !visible || !crate::overlay::stack_is_top(window_id, &path) {
                    return;
                }
                // Escape during an active edge-panel drag/resize
                // cancels the drag (releasing capture) instead of
                // dismissing the panel.
                if event.keystroke.key == "escape"
                    && crate::pointer_capture::is_owner(window, &drag_owner)
                {
                    window.with_element_state::<OverlayRuntime, ()>(
                        &drag_gid,
                        |state, _window| {
                            let mut state = state.unwrap_or_default();
                            state.drag_active = false;
                            state.resizing = false;
                            state.drag_offset = 0.0;
                            state.drag_start = None;
                            state.drag_last = None;
                            state.resize_start = None;
                            ((), state)
                        },
                    );
                    crate::pointer_capture::release(window, &drag_owner);
                    crate::motion::request_frame_coalesced(window);
                    cx.stop_propagation();
                    return;
                }
                if event.keystroke.key == "escape" && dismiss.on_escape {
                    actions.close(window, cx, DismissReason::Escape);
                    cx.stop_propagation();
                    return;
                }
                if modal && trap.enabled && event.keystroke.key == "tab" {
                    crate::focus::cycle(window, !event.keystroke.modifiers.shift);
                    cx.stop_propagation();
                }
            });
        }
    }
}

impl IntoElement for AnchoredLayer {
    type Element = AnchoredLayer;

    fn into_element(self) -> AnchoredLayer {
        self
    }
}

/// Deferred content element: computes the frame for its mode and
/// paints content clipped to it (with optional modal backdrop).
struct OverlayContent {
    content: AnyElement,
    shared: Rc<RefCell<LayerShared>>,
    config: OverlayConfig,
    mode: LayerMode,
    backdrop: Option<BackdropSpec>,
    modal: bool,
    drag_offset: f32,
    resize_size: Option<f32>,
}

struct OverlayContentState {
    content_layout: LayoutId,
}

struct OverlayContentPrepaint {
    frame: Option<OverlayFrame>,
}

impl OverlayContent {
    fn compute_frame(
        &self,
        anchor: Bounds<Pixels>,
        content_size: Size<Pixels>,
        viewport: Bounds<Pixels>,
    ) -> OverlayFrame {
        match self.mode {
            LayerMode::Anchored => compute_overlay(anchor, content_size, viewport, &self.config),
            LayerMode::Center => {
                let pad = f32::from(self.config.padding);
                let width = content_size
                    .width
                    .min((viewport.size.width - px(pad * 2.0)).max(px(0.0)));
                let height = content_size
                    .height
                    .min((viewport.size.height - px(pad * 2.0)).max(px(0.0)));
                OverlayFrame {
                    origin: point(
                        viewport.origin.x + (viewport.size.width - width) / 2.0,
                        viewport.origin.y + (viewport.size.height - height) / 2.0,
                    ),
                    size: size(width, height),
                    placement: crate::overlay::OverlayPlacement::Bottom,
                    visible: width > px(0.0) && height > px(0.0),
                }
            }
            LayerMode::Edge(side) => {
                let pad = f32::from(self.config.padding);
                let drag = px(self.drag_offset.max(0.0));
                let (width, height, origin) = match side {
                    EdgeSide::Right => {
                        let w = self
                            .resize_size
                            .map(px)
                            .unwrap_or(content_size.width)
                            .min((viewport.size.width - px(pad * 2.0)).max(px(0.0)));
                        let h = viewport.size.height;
                        (
                            w,
                            h,
                            point(
                                viewport.origin.x + viewport.size.width - w + drag,
                                viewport.origin.y,
                            ),
                        )
                    }
                    EdgeSide::Left => {
                        let w = self
                            .resize_size
                            .map(px)
                            .unwrap_or(content_size.width)
                            .min((viewport.size.width - px(pad * 2.0)).max(px(0.0)));
                        let h = viewport.size.height;
                        (w, h, point(viewport.origin.x - drag, viewport.origin.y))
                    }
                    EdgeSide::Top => {
                        let h = self
                            .resize_size
                            .map(px)
                            .unwrap_or(content_size.height)
                            .min((viewport.size.height - px(pad * 2.0)).max(px(0.0)));
                        let w = viewport.size.width;
                        (w, h, point(viewport.origin.x, viewport.origin.y - drag))
                    }
                    EdgeSide::Bottom => {
                        let h = self
                            .resize_size
                            .map(px)
                            .unwrap_or(content_size.height)
                            .min((viewport.size.height - px(pad * 2.0)).max(px(0.0)));
                        let w = viewport.size.width;
                        (
                            w,
                            h,
                            point(
                                viewport.origin.x,
                                viewport.origin.y + viewport.size.height - h + drag,
                            ),
                        )
                    }
                };
                OverlayFrame {
                    origin,
                    size: size(width, height),
                    placement: crate::overlay::OverlayPlacement::Bottom,
                    visible: width > px(0.0) && height > px(0.0),
                }
            }
            LayerMode::ToastCorner(position, index) => {
                let pad = f32::from(self.config.padding);
                let gap = 8.0f32;
                let width = content_size
                    .width
                    .min((viewport.size.width - px(pad * 2.0)).max(px(0.0)));
                let height = content_size
                    .height
                    .min((viewport.size.height - px(pad * 2.0)).max(px(0.0)));
                let stack_offset = px((f32::from(height) + gap) * index as f32);
                let x = if position.is_start() {
                    viewport.origin.x + px(pad)
                } else if position.is_center() {
                    viewport.origin.x + (viewport.size.width - width) / 2.0
                } else {
                    viewport.origin.x + viewport.size.width - px(pad) - width
                };
                let y = if position.is_top() {
                    viewport.origin.y + px(pad) + stack_offset
                } else {
                    viewport.origin.y + viewport.size.height - px(pad) - height - stack_offset
                };
                OverlayFrame {
                    origin: point(x, y),
                    size: size(width, height),
                    placement: crate::overlay::OverlayPlacement::Bottom,
                    visible: width > px(0.0) && height > px(0.0),
                }
            }
        }
    }
}

impl Element for OverlayContent {
    type RequestLayoutState = OverlayContentState;
    type PrepaintState = OverlayContentPrepaint;

    fn id(&self) -> Option<ElementId> {
        None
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
    ) -> (LayoutId, OverlayContentState) {
        let content_layout = self.content.request_layout(window, cx);
        let style = Style {
            position: Position::Absolute,
            display: Display::Flex,
            ..Style::default()
        };
        let layout_id = window.request_layout(style, [content_layout], cx);
        (layout_id, OverlayContentState { content_layout })
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut OverlayContentState,
        window: &mut Window,
        cx: &mut App,
    ) -> OverlayContentPrepaint {
        let (anchor, visible) = {
            let shared = self.shared.borrow();
            (shared.anchor_bounds, shared.visible)
        };
        let frame = match (visible, anchor) {
            (true, Some(anchor)) => {
                let content_size = window.layout_bounds(request_layout.content_layout).size;
                let viewport = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
                let frame = self.compute_frame(anchor, content_size, viewport);
                frame.visible.then_some(frame)
            }
            _ => None,
        };
        if let Some(frame) = frame {
            self.shared.borrow_mut().content_bounds = Some(frame.bounds());
            if self.backdrop.is_some() && self.modal {
                let viewport = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
                window.insert_hitbox(viewport, HitboxBehavior::BlockMouse);
            }
            let offset = point(
                (frame.origin.x - bounds.origin.x).round(),
                (frame.origin.y - bounds.origin.y).round(),
            );
            window.with_element_offset(offset, |window| {
                self.content.prepaint(window, cx);
            });
            OverlayContentPrepaint { frame: Some(frame) }
        } else {
            self.content.prepaint(window, cx);
            OverlayContentPrepaint { frame: None }
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut OverlayContentState,
        prepaint: &mut OverlayContentPrepaint,
        window: &mut Window,
        _cx: &mut App,
    ) {
        let Some(frame) = prepaint.frame else {
            return;
        };
        if let Some(backdrop) = &self.backdrop {
            let viewport = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
            if let Some(radius) = backdrop.blur_radius {
                if window.fx_supported() {
                    window.paint_fx_quad(gpui::FxQuadInput {
                        bounds: viewport,
                        source_bounds: viewport,
                        corner_radii: gpui::Corners::default(),
                        transform: gpui::TransformationMatrix::unit(),
                        color_matrix: gpui::Window::FX_IDENTITY_COLOR_MATRIX,
                        blur_radius: px(radius),
                        blur_quality: 1,
                        inner_kind: 0,
                        inner_color: [0.0; 4],
                        inner_params: [0.0; 4],
                        opacity: 1.0,
                    });
                }
            }
            window.paint_quad(gpui::fill(viewport, backdrop.tint));
        }
        window.with_content_mask(
            Some(ContentMask {
                bounds: frame.bounds(),
            }),
            |window| {
                self.content.paint(window, _cx);
            },
        );
    }
}

impl IntoElement for OverlayContent {
    type Element = OverlayContent;

    fn into_element(self) -> OverlayContent {
        self
    }
}
