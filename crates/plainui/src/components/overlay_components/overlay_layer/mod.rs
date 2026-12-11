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

use crate::overlay::DismissReason;
use gpui::{App, Window};
use std::rc::Rc;

/// Open/close change notification (controlled overlays).
pub type OpenChangeHandler = Rc<dyn Fn(bool, DismissReason, &mut Window, &mut App)>;

mod api;
mod content;
mod drag;
mod layer;
mod runtime;
pub use api::{
    BackdropSpec, EdgeSide, LayerActions, LayerContext, LayerMode, OverlayContentBuilder,
    ToastPosition, TriggerMode, mirror_overlay_config, mirror_placement,
};
pub use drag::DragSpec;
pub use layer::AnchoredLayer;
