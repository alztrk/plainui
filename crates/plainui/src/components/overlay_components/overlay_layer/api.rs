//! api (split from `overlay_layer.rs`; see the parent module docs).

use crate::overlay::{DismissReason, OverlayConfig, OverlayMode, OverlayPlacement};
use crate::responsive::TextLayoutDirection;
use crate::theme::Theme;
use gpui::{
    AnyElement, App, Bounds, Element, FocusHandle, GlobalElementId, Hsla, IntoElement, Pixels,
    Point, Window,
};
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
    pub(super) gid: GlobalElementId,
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
