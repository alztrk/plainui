//! content (split from `overlay_layer.rs`; see the parent module docs).

use crate::overlay::{OverlayConfig, OverlayFrame, compute_overlay};
use gpui::{
    AbsoluteLength, AnyElement, App, Bounds, ContentMask, DefiniteLength, Display, Element,
    ElementId, GlobalElementId, HitboxBehavior, InspectorElementId, LayoutId, Length, Pixels,
    Position, Size, Style, Window, point, px, size,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use super::api::*;

// Per-frame recorded toast heights for cumulative corner
// stacking: keyed by (window, corner, layer generation),
// filled in stack order during prepaint (a host prepaints its
// toast layers sequentially, index 0 first), so a later toast
// offsets by the sum of its predecessors' heights.
thread_local! {
    static TOAST_HEIGHTS: RefCell<
        HashMap<(gpui::WindowId, ToastPosition, u64), Vec<f32>>,
    > = RefCell::new(HashMap::new());
}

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
    /// Exit-fade multiplier (same value the panel fades with);
    /// the backdrop tint/blur follow it so the scrim fades
    /// together with the panel instead of popping.
    pub(super) opacity: f32,
    /// Paint-mask margin reserving room for the surface shadow
    /// (paint-only; hit-testing uses element hitboxes, and the
    /// recorded content bounds stay the unexpanded frame).
    pub(super) shadow_margin: Pixels,
    /// Corner-stack gap between toasts (spacing token).
    pub(super) toast_gap: Pixels,
}

pub(super) struct OverlayContentState {
    pub(super) content_layout: LayoutId,
}

pub(super) struct OverlayContentPrepaint {
    pub(super) frame: Option<OverlayFrame>,
}

impl OverlayContent {
    #[allow(clippy::too_many_lines)] // placement geometry in one pass
    fn compute_frame(
        &self,
        anchor: Bounds<Pixels>,
        content_size: Size<Pixels>,
        viewport: Bounds<Pixels>,
        window_id: gpui::WindowId,
        generation: u64,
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
                            .map_or(content_size.width, px)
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
                            .map_or(content_size.width, px)
                            .min((viewport.size.width - px(pad * 2.0)).max(px(0.0)));
                        let h = viewport.size.height;
                        (w, h, point(viewport.origin.x - drag, viewport.origin.y))
                    }
                    EdgeSide::Top => {
                        let h = self
                            .resize_size
                            .map_or(content_size.height, px)
                            .min((viewport.size.height - px(pad * 2.0)).max(px(0.0)));
                        let w = viewport.size.width;
                        (w, h, point(viewport.origin.x, viewport.origin.y - drag))
                    }
                    EdgeSide::Bottom => {
                        let h = self
                            .resize_size
                            .map_or(content_size.height, px)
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
                let gap = f32::from(self.toast_gap);
                let width = content_size
                    .width
                    .min((viewport.size.width - px(pad * 2.0)).max(px(0.0)));
                let height = content_size
                    .height
                    .min((viewport.size.height - px(pad * 2.0)).max(px(0.0)));
                // Cumulative stacking: offset by the recorded
                // heights of preceding siblings in this corner
                // (plus one gap each). Falls back to the own-
                // height estimate when predecessors have not
                // recorded yet this frame (e.g. reordered paint).
                let stack_offset = TOAST_HEIGHTS.with(|heights| {
                    let mut heights = heights.borrow_mut();
                    if index == 0 {
                        heights.retain(|(id, pos, _), _| *id != window_id || *pos != position);
                        heights.insert((window_id, position, generation), vec![f32::from(height)]);
                        return px(0.0);
                    }
                    let key = (window_id, position, generation);
                    let preceding: Option<f32> = heights
                        .get(&key)
                        .filter(|hs| hs.len() >= index)
                        .map(|hs| hs[..index].iter().sum::<f32>() + gap * index as f32);
                    let recorded = heights.entry(key).or_default();
                    if recorded.len() == index {
                        recorded.push(f32::from(height));
                    } else if recorded.len() > index {
                        recorded[index] = f32::from(height);
                    }
                    preceding.map_or(px((f32::from(height) + gap) * index as f32), px)
                });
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
                let frame = self.compute_frame(
                    anchor,
                    content_size,
                    viewport,
                    window.window_handle().window_id(),
                    crate::lifecycle::current_generation(),
                );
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
        cx: &mut App,
    ) {
        let Some(frame) = prepaint.frame else {
            return;
        };
        if let Some(backdrop) = &self.backdrop {
            let viewport = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
            if let Some(radius) = backdrop.blur_radius
                && window.fx_supported()
            {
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
                    opacity: self.opacity.clamp(0.0, 1.0),
                });
            }
            let mut tint = backdrop.tint;
            tint.a *= self.opacity.clamp(0.0, 1.0);
            window.paint_quad(gpui::fill(viewport, tint));
        }
        // Expand the paint mask by the shadow reservation so
        // the surface shadow (blur+offset reaching past the
        // frame) is not cut at the frame edge. The mask is
        // paint-only, content position is unchanged, and the
        // recorded content bounds (hit/hover logic) keep using
        // the unexpanded frame.
        let margin = self.shadow_margin;
        let frame_bounds = frame.bounds();
        let mask_bounds = Bounds::new(
            point(
                frame_bounds.origin.x - margin,
                frame_bounds.origin.y - margin,
            ),
            size(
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
