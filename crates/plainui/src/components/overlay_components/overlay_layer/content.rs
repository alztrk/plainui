//! content (split from `overlay_layer.rs`; see the parent module docs).

use crate::overlay::{OverlayConfig, OverlayFrame, compute_overlay};
use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, ContentMask, DefiniteLength, Display, Element,
    ElementId, GlobalElementId, HitboxBehavior, InspectorElementId, LayoutId, Length, Pixels,
    Position, Size, Style, Window, point, px, size,
};
use std::cell::RefCell;
use std::rc::Rc;

use super::api::*;

/// Deferred content element: computes the frame for its mode and
/// paints content clipped to it (with optional modal backdrop).
pub(super) struct OverlayContent {
    pub(super) content: AnyElement,
    pub(super) shared: Rc<RefCell<LayerShared>>,
    pub(super) config: OverlayConfig,
    pub(super) mode: LayerMode,
    pub(super) backdrop: Option<BackdropSpec>,
    pub(super) modal: bool,
    pub(super) drag_offset: f32,
    pub(super) resize_size: Option<f32>,
    pub(super) direction: crate::text_engine::ParagraphDirection,
}

pub(super) struct OverlayContentState {
    pub(super) content_layout: LayoutId,
}

pub(super) struct OverlayContentPrepaint {
    pub(super) frame: Option<OverlayFrame>,
}

impl OverlayContent {
    fn compute_frame(
        &self,
        anchor: Bounds<Pixels>,
        content_size: Size<Pixels>,
        viewport: Bounds<Pixels>,
    ) -> OverlayFrame {
        // Single placement computation site for anchored layers:
        // mirror Top/Bottom Start/End under a resolved RTL
        // direction before handing the config to the engine.
        let resolved =
            crate::responsive::TextLayoutDirection::from_paragraph_direction(self.direction);
        match self.mode {
            LayerMode::Anchored => {
                let config = mirror_overlay_config(self.config, resolved);
                compute_overlay(anchor, content_size, viewport, &config)
            }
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
                // Toast Start/End are logical: under RTL the
                // inline-start corner is the physical right.
                let at_start = position.is_start() ^ resolved.is_rtl();
                let x = if at_start {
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
        let mut style = Style {
            position: Position::Absolute,
            display: Display::Flex,
            ..Style::default()
        };
        // Edge modes fill the viewport along the docked axis: give
        // the container that definite size so `h_full()`/`w_full()`
        // surfaces inside resolve against it (the frame size alone
        // only clips; it does not size content layout).
        match self.mode {
            LayerMode::Edge(EdgeSide::Left | EdgeSide::Right) => {
                style.size.height = Length::Definite(DefiniteLength::Absolute(
                    AbsoluteLength::Pixels(window.viewport_size().height),
                ));
            }
            LayerMode::Edge(EdgeSide::Top | EdgeSide::Bottom) => {
                style.size.width = Length::Definite(DefiniteLength::Absolute(
                    AbsoluteLength::Pixels(window.viewport_size().width),
                ));
            }
            _ => {}
        }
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
