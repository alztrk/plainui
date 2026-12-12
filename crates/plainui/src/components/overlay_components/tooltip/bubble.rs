//! bubble (split from `tooltip.rs`; see the parent module docs).

use crate::overlay::{OverlayConfig, OverlayFrame, compute_overlay};
use gpui::{
    AnyElement, App, Bounds, ContentMask, Display, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, LayoutId, PathBuilder, Pixels, Position, Style, Window, point, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use super::layer::*;

/// The deferred bubble: measures its content, asks the overlay
/// engine for a frame (using the trigger bounds + visibility the
/// layer computed earlier this frame), and paints the content at
/// that position clipped to the computed frame. Nothing paints
/// unless a valid frame was computed from real measurements.
pub(super) struct OverlayBubble {
    pub(super) content: AnyElement,
    pub(super) config: OverlayConfig,
    pub(super) direction: crate::text_engine::ParagraphDirection,
    pub(super) shared: Rc<RefCell<TooltipShared>>,
    /// Bubble background colour for the placement arrow.
    pub(super) arrow_color: Hsla,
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
                // Tooltip placement mirrors through the same
                // shared helper as anchored layers (separate
                // compute site, same semantics).
                let config = crate::components::overlay_layer::mirror_overlay_config(
                    self.config,
                    crate::responsive::TextLayoutDirection::from_paragraph_direction(
                        self.direction,
                    ),
                );
                let frame = compute_overlay(anchor, content_size, viewport, &config);
                frame.visible.then_some(frame)
            }
            _ => None,
        };
        if let Some(frame) = frame {
            let offset = point(
                (frame.origin.x - bounds.origin.x).round(),
                (frame.origin.y - bounds.origin.y).round(),
            );
            window.with_element_offset(offset, |window| {
                self.content.prepaint(window, cx);
            });
            OverlayBubblePrepaint { frame: Some(frame) }
        } else {
            self.content.prepaint(window, cx);
            OverlayBubblePrepaint { frame: None }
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
            // Arrow on the trigger-facing edge, centred on the
            // bubble edge (painted under the bubble so the base
            // half is covered by the bubble background).
            paint_arrow(window, frame, self.arrow_color);
            // Clip to the engine-computed frame expanded by the
            // Md shadow reservation so the soft shadow edge is
            // not cut at the frame edge (paint-only mask; the
            // frame size budget is unchanged).
            let frame_bounds = frame.bounds();
            let margin = px(20.0);
            let mask_bounds = Bounds::new(
                point(
                    frame_bounds.origin.x - margin,
                    frame_bounds.origin.y - margin,
                ),
                gpui::size(
                    frame_bounds.size.width + margin * 2.0,
                    frame_bounds.size.height + margin * 2.0,
                ),
            );
            window.with_content_mask(
                Some(ContentMask {
                    bounds: mask_bounds,
                }),
                |window| {
                    self.content.paint(window, cx);
                },
            );
        }
    }
}

/// Small triangle on the placement-facing edge of the bubble
/// (centred on that edge), pointing toward the trigger.
fn paint_arrow(window: &mut Window, frame: OverlayFrame, color: Hsla) {
    use crate::overlay::OverlayPlacement;
    let bounds = frame.bounds();
    let half_base = px(5.0);
    let reach = px(6.0);
    let (tip, base_a, base_b) = match frame.placement {
        // Bubble below the trigger: arrow on its top edge.
        OverlayPlacement::Bottom | OverlayPlacement::BottomStart | OverlayPlacement::BottomEnd => {
            let cx = bounds.origin.x + bounds.size.width / 2.0;
            (
                point(cx, bounds.origin.y - reach),
                point(cx - half_base, bounds.origin.y + px(1.0)),
                point(cx + half_base, bounds.origin.y + px(1.0)),
            )
        }
        // Bubble above the trigger: arrow on its bottom edge.
        OverlayPlacement::Top | OverlayPlacement::TopStart | OverlayPlacement::TopEnd => {
            let cx = bounds.origin.x + bounds.size.width / 2.0;
            (
                point(cx, bounds.bottom() + reach),
                point(cx - half_base, bounds.bottom() - px(1.0)),
                point(cx + half_base, bounds.bottom() - px(1.0)),
            )
        }
        // Bubble left of the trigger: arrow on its right edge.
        OverlayPlacement::Left | OverlayPlacement::LeftStart | OverlayPlacement::LeftEnd => {
            let cy = bounds.origin.y + bounds.size.height / 2.0;
            (
                point(bounds.right() + reach, cy),
                point(bounds.right() - px(1.0), cy - half_base),
                point(bounds.right() - px(1.0), cy + half_base),
            )
        }
        // Bubble right of the trigger: arrow on its left edge.
        OverlayPlacement::Right | OverlayPlacement::RightStart | OverlayPlacement::RightEnd => {
            let cy = bounds.origin.y + bounds.size.height / 2.0;
            (
                point(bounds.origin.x - reach, cy),
                point(bounds.origin.x + px(1.0), cy - half_base),
                point(bounds.origin.x + px(1.0), cy + half_base),
            )
        }
    };
    let mut builder = PathBuilder::fill();
    builder.move_to(base_a);
    builder.line_to(tip);
    builder.line_to(base_b);
    builder.close();
    if let Ok(path) = builder.build() {
        window.paint_path(path, color);
    }
}
