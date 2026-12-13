//! api (split from `overlay_layer.rs`; see the parent module docs).

use crate::overlay::{DismissReason, OverlayConfig, OverlayMode, OverlayPlacement};
use crate::responsive::TextLayoutDirection;
use crate::theme::Theme;
use gpui::{AnyElement, App, Bounds, FocusHandle, Hsla, Pixels, Point, Window};
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::runtime::*;
use super::*;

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

    pub(crate) fn is_top(self) -> bool {
        matches!(
            self,
            ToastPosition::TopStart | ToastPosition::TopCenter | ToastPosition::TopEnd
        )
    }

    pub(crate) fn is_start(self) -> bool {
        matches!(self, ToastPosition::TopStart | ToastPosition::BottomStart)
    }

    pub(crate) fn is_center(self) -> bool {
        matches!(self, ToastPosition::TopCenter | ToastPosition::BottomCenter)
    }
}

/// Mirror an anchored placement for a resolved writing
/// direction.
///
/// The shared overlay engine (`compute_overlay`) treats
/// `Start` as the physical left edge for Top/Bottom placements
/// and as the physical top edge for Left/Right placements.
/// Under RTL the *inline* start is the right edge, so
/// Top/Bottom `Start`↔`End` swap. Left/Right placements keep
/// their side (physical) and their vertical Start/End (top/
/// bottom), which inline direction does not affect. LTR (the
/// default) returns the placement unchanged. `Auto` mode has
/// no requested placement and is unaffected (see
/// [`mirror_overlay_config`]).
#[must_use]
pub fn mirror_placement(
    placement: OverlayPlacement,
    direction: TextLayoutDirection,
) -> OverlayPlacement {
    if !direction.is_rtl() {
        return placement;
    }
    match placement {
        OverlayPlacement::TopStart => OverlayPlacement::TopEnd,
        OverlayPlacement::TopEnd => OverlayPlacement::TopStart,
        OverlayPlacement::BottomStart => OverlayPlacement::BottomEnd,
        OverlayPlacement::BottomEnd => OverlayPlacement::BottomStart,
        other => other,
    }
}

/// [`mirror_placement`] applied to an [`OverlayConfig`]'s mode:
/// `Preferred`/`Fixed`/`Custom` placements mirror under RTL;
/// `Auto` (no requested placement) and all other fields are
/// unchanged.
#[must_use]
pub fn mirror_overlay_config(
    mut config: OverlayConfig,
    direction: TextLayoutDirection,
) -> OverlayConfig {
    config.mode = match config.mode {
        OverlayMode::Preferred(placement) => {
            OverlayMode::Preferred(mirror_placement(placement, direction))
        }
        OverlayMode::Fixed(placement) => OverlayMode::Fixed(mirror_placement(placement, direction)),
        OverlayMode::Custom(placement) => {
            OverlayMode::Custom(mirror_placement(placement, direction))
        }
        OverlayMode::Auto => OverlayMode::Auto,
    };
    config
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
    /// Last measured width for panels opened from a control.
    pub trigger_width: Option<Pixels>,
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
    /// Viewport size this frame (for viewport-relative caps such
    /// as menu/palette max heights and widths).
    pub viewport: gpui::Size<Pixels>,
    /// Persistent per-layer scroll handle (menus, palette
    /// results): the offset survives surface rebuilds.
    pub scroll_handle: gpui::ScrollHandle,
}

/// Actions bound to one layer instance (gid-captured; usable from
/// any event handler built this frame).
#[derive(Clone)]
pub struct LayerActions {
    pub(super) runtime: Rc<std::cell::RefCell<OverlayRuntime>>,
    pub(super) window_id: gpui::WindowId,
    pub(super) controlled: Option<bool>,
    pub(super) on_open_change: Option<OpenChangeHandler>,
    pub(super) valid: bool,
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
            let mut state = self.runtime.borrow_mut();
            state.open = open;
            state.initialized = true;
        }
        if let Some(handler) = &self.on_open_change {
            handler(open, reason, window, cx);
        }
        window.refresh();
        crate::motion::request_frame_coalesced(window);
    }

    pub(crate) fn contains_pointer(&self, window: &Window) -> bool {
        self.runtime
            .borrow()
            .shared
            .borrow()
            .content_bounds
            .is_some_and(|bounds| bounds.contains(&window.mouse_position()))
    }

    /// Current effective open state.
    #[must_use]
    pub fn is_open(&self, _window: &mut Window) -> bool {
        if let Some(controlled) = self.controlled {
            return controlled;
        }
        if !self.valid {
            return false;
        }
        self.runtime.borrow().open
    }

    /// Set the menu highlight index.
    pub fn set_menu_index(&self, window: &mut Window, index: usize) {
        if !self.valid {
            return;
        }
        {
            let mut state = self.runtime.borrow_mut();
            state.menu_index = index;
        }
        crate::motion::request_frame_coalesced(window);
    }

    /// Current menu highlight index.
    #[must_use]
    pub fn menu_index(&self, _window: &mut Window) -> usize {
        if !self.valid {
            return 0;
        }
        self.runtime.borrow().menu_index
    }

    /// Set the open submenu item (immediate; clears any pending
    /// hover-intent timers).
    pub fn set_submenu(&self, window: &mut Window, index: Option<usize>) {
        if !self.valid {
            return;
        }
        {
            let mut state = self.runtime.borrow_mut();
            state.submenu_index = index;
            state.pending_submenu = None;
            state.submenu_close_at = None;
        }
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
        {
            let mut state = self.runtime.borrow_mut();
            state.pending_submenu = Some((index, deadline));
            state.submenu_close_at = None;
        }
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
        {
            let mut state = self.runtime.borrow_mut();
            state.pending_submenu = None;
            if state.submenu_index.is_some() && state.submenu_close_at.is_none() {
                state.submenu_close_at = Some(deadline);
            }
        }
        crate::motion::request_frame_coalesced(window);
    }

    /// Cancel a pending submenu close (pointer reached the
    /// submenu surface, including the safe-triangle crossing).
    pub fn cancel_submenu_close(&self, _window: &mut Window) {
        if !self.valid {
            return;
        }
        {
            let mut state = self.runtime.borrow_mut();
            state.submenu_close_at = None;
        }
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

        let mut state = self.runtime.borrow_mut();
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
        state.typeahead.clone_from(&buffer);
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
        if found.is_some() {
            window.refresh();
        }
        found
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
        {
            let mut state = self.runtime.borrow_mut();
            state.anchor_point = Some(point);
            state.open = true;
            state.initialized = true;
        }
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
