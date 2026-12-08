//! drag (split from `overlay_layer.rs`; see the parent module docs).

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

use super::api::*;
use super::content::*;
use super::layer::*;
use super::runtime::*;
use super::*;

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
