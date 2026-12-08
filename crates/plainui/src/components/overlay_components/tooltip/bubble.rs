//! bubble (split from `tooltip.rs`; see the parent module docs).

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

use super::component::*;
use super::element::*;
use super::layer::*;
use super::spec::*;
use super::state::*;
use super::tests::*;
use super::wrap::*;
use super::*;

/// The deferred bubble: measures its content, asks the overlay
/// engine for a frame (using the trigger bounds + visibility the
/// layer computed earlier this frame), and paints the content at
/// that position clipped to the computed frame. Nothing paints
/// unless a valid frame was computed from real measurements.
pub(super) struct OverlayBubble {
    pub(super) content: AnyElement,
    pub(super) config: OverlayConfig,
    pub(super) shared: Rc<RefCell<TooltipShared>>,
}

pub(super) struct OverlayBubbleState {
    pub(super) content_layout: LayoutId,
}

pub(super) struct OverlayBubblePrepaint {
    pub(super) frame: Option<OverlayFrame>,
}

impl Element for OverlayBubble {
    type RequestLayoutState = OverlayBubbleState;
    type PrepaintState = OverlayBubblePrepaint;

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
    ) -> (LayoutId, OverlayBubbleState) {
        let content_layout = self.content.request_layout(window, cx);
        let style = Style {
            position: Position::Absolute,
            display: Display::Flex,
            ..Style::default()
        };
        let layout_id = window.request_layout(style, [content_layout], cx);
        (layout_id, OverlayBubbleState { content_layout })
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut OverlayBubbleState,
        window: &mut Window,
        cx: &mut App,
    ) -> OverlayBubblePrepaint {
        let (trigger_bounds, visible) = {
            let shared = self.shared.borrow();
            (shared.trigger_bounds, shared.visible)
        };
        let frame = match (visible, trigger_bounds) {
            (true, Some(anchor)) => {
                let content_size = window.layout_bounds(request_layout.content_layout).size;
                let viewport = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
                let frame = compute_overlay(anchor, content_size, viewport, &self.config);
                frame.visible.then_some(frame)
            }
            _ => None,
        };
        match frame {
            Some(frame) => {
                let offset = point(
                    (frame.origin.x - bounds.origin.x).round(),
                    (frame.origin.y - bounds.origin.y).round(),
                );
                window.with_element_offset(offset, |window| {
                    self.content.prepaint(window, cx);
                });
                OverlayBubblePrepaint { frame: Some(frame) }
            }
            None => {
                self.content.prepaint(window, cx);
                OverlayBubblePrepaint { frame: None }
            }
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut OverlayBubbleState,
        prepaint: &mut OverlayBubblePrepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(frame) = prepaint.frame {
            // Clip to the engine-computed frame: the size budget is
            // applied in this same frame (no one-frame-late layout
            // constraint, no overflow past the viewport, and the
            // engine already guarantees no trigger overlap).
            window.with_content_mask(
                Some(ContentMask {
                    bounds: frame.bounds(),
                }),
                |window| {
                    self.content.paint(window, cx);
                },
            );
        }
    }
}

impl IntoElement for OverlayBubble {
    type Element = OverlayBubble;

    fn into_element(self) -> OverlayBubble {
        self
    }
}
