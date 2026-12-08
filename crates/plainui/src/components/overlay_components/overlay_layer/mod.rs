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

mod api;
mod content;
mod drag;
mod layer;
mod runtime;
pub(crate) use api::LayerShared;
pub use api::{
    BackdropSpec, EdgeSide, LayerActions, LayerContext, LayerMode, OverlayContentBuilder,
    ToastPosition, TriggerMode,
};
pub use drag::DragSpec;
pub use layer::{AnchoredLayer, LayerLayoutState};
