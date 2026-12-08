//! positioned (split from `layout.rs`; see the parent module docs).

use crate::config::PlainUIConfig;
use crate::responsive::{ContainerCondition, ContainerMeasure, ResponsiveCondition};
use crate::style::{Style, StyleDirection, StyleLength};
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AlignContent, AlignItems, AlignSelf, App, Bounds, DefiniteLength, Display, Div, Element,
    ElementId, FlexDirection, FlexWrap, GlobalElementId, InspectorElementId, InteractiveElement,
    IntoElement, JustifyContent, LayoutId, ParentElement, Pixels, Refineable, Size,
    Style as GpuiStyle, StyleRefinement, Styled, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use super::container::*;
use super::flex::*;
use super::grid::*;
use super::intrinsic_inline::*;
use super::primitives::*;
use super::stack_box::*;
use super::*;

/// Resolve a positioning inset to logical px. Percentages and
/// container units resolve against the given bases (viewport for
/// fixed, scrollport for sticky); viewport units against the
/// window; intrinsic/auto insets resolve to `None`.
pub(super) fn resolve_position_inset(
    value: StyleLength,
    base_width: f32,
    base_height: f32,
    window: &Window,
) -> Option<f32> {
    let viewport = window.viewport_size();
    let vw = f32::from(viewport.width);
    let vh = f32::from(viewport.height);
    Some(match value {
        StyleLength::Px(p) => f32::from(p),
        StyleLength::Rems(r) => f32::from(r * window.rem_size()),
        StyleLength::Percent(f) => f * base_width,
        StyleLength::ViewportWidth(f) => f * vw,
        StyleLength::ViewportHeight(f) => f * vh,
        StyleLength::ViewportMin(f) => f * vw.min(vh),
        StyleLength::ViewportMax(f) => f * vw.max(vh),
        StyleLength::ContainerWidth(f) => f * base_width,
        StyleLength::ContainerHeight(f) => f * base_height,
        StyleLength::ContainerMin(f) => f * base_width.min(base_height),
        StyleLength::ContainerMax(f) => f * base_width.max(base_height),
        StyleLength::ContainerInline(f) => f * base_width,
        StyleLength::ContainerBlock(f) => f * base_height,
        StyleLength::Auto
        | StyleLength::MinContent
        | StyleLength::MaxContent
        | StyleLength::FitContent(_) => return None,
    })
}

pub(super) fn resolve_position_inset_y(
    value: StyleLength,
    base_width: f32,
    base_height: f32,
    window: &Window,
) -> Option<f32> {
    // Percent insets on the block axis resolve against height.
    let viewport = window.viewport_size();
    let vw = f32::from(viewport.width);
    let vh = f32::from(viewport.height);
    Some(match value {
        StyleLength::Px(p) => f32::from(p),
        StyleLength::Rems(r) => f32::from(r * window.rem_size()),
        StyleLength::Percent(f) => f * base_height,
        StyleLength::ViewportWidth(f) => f * vw,
        StyleLength::ViewportHeight(f) => f * vh,
        StyleLength::ViewportMin(f) => f * vw.min(vh),
        StyleLength::ViewportMax(f) => f * vw.max(vh),
        StyleLength::ContainerWidth(f) => f * base_width,
        StyleLength::ContainerHeight(f) => f * base_height,
        StyleLength::ContainerMin(f) => f * base_width.min(base_height),
        StyleLength::ContainerMax(f) => f * base_width.max(base_height),
        StyleLength::ContainerInline(f) => f * base_width,
        StyleLength::ContainerBlock(f) => f * base_height,
        StyleLength::Auto
        | StyleLength::MinContent
        | StyleLength::MaxContent
        | StyleLength::FitContent(_) => return None,
    })
}

/// Nearest scroll viewport bounds for `own_path`: longest proper
/// path prefix among PlainUI `ScrollArea` publications and raw
/// GPUI scroll contexts recorded this frame.
pub(crate) fn nearest_scroll_bounds(
    window: &Window,
    own_path: &[ElementId],
) -> Option<Bounds<Pixels>> {
    nearest_scroll_state(window, own_path).map(|(bounds, _, _)| bounds)
}

/// Nearest scroll state (bounds, offset, max offset) for a path.
pub(super) fn nearest_scroll_state(
    window: &Window,
    own_path: &[ElementId],
) -> Option<(Bounds<Pixels>, gpui::Point<Pixels>, Size<Pixels>)> {
    let mut best: Option<(usize, Bounds<Pixels>, gpui::Point<Pixels>, Size<Pixels>)> = None;
    if let Some(publish) = crate::components::scrollbar::lookup_scroll_for_path(window, own_path) {
        best = Some((
            publish.path.len(),
            publish.bounds,
            publish.offset,
            publish.max_offset,
        ));
    }
    for context in window.scroll_contexts() {
        if context.path.len() < own_path.len()
            && own_path[..context.path.len()] == context.path[..]
            && best
                .as_ref()
                .is_none_or(|(len, _, _, _)| context.path.len() > *len)
        {
            best = Some((
                context.path.len(),
                context.bounds,
                context.offset,
                context.max_offset,
            ));
        }
    }
    best.map(|(_, bounds, offset, max_offset)| (bounds, offset, max_offset))
}

pub(super) fn position_insets_from_style(
    style: &Style,
) -> (
    Option<StyleLength>,
    Option<StyleLength>,
    Option<StyleLength>,
    Option<StyleLength>,
) {
    let ltr = crate::style::current_direction() == StyleDirection::Ltr;
    let inline_start = if ltr {
        style.inset_inline_start
    } else {
        style.inset_inline_end
    };
    let inline_end = if ltr {
        style.inset_inline_end
    } else {
        style.inset_inline_start
    };
    (
        style.inset_top.or(style.inset_block_start),
        style.inset_right.or(inline_end),
        style.inset_bottom.or(style.inset_block_end),
        style.inset_left.or(inline_start),
    )
}

/// Viewport-fixed positioning element: removed from flow, pinned
/// to the window viewport regardless of ancestor scrolling (the
/// prepaint shift cancels ancestor scroll offsets and clears
/// ancestor content masks, so hit-testing, paint, and semantics
/// all use the fixed bounds). Percentage insets resolve against
/// the viewport.
pub struct Fixed {
    pub(super) child: Option<gpui::AnyElement>,
    pub(super) style: Style,
    pub(super) theme: Option<Theme>,
    pub(super) top: Option<StyleLength>,
    pub(super) right: Option<StyleLength>,
    pub(super) bottom: Option<StyleLength>,
    pub(super) left: Option<StyleLength>,
}

impl Fixed {
    /// New empty fixed element.
    #[must_use]
    pub fn new() -> Fixed {
        Fixed {
            child: None,
            style: Style::new(),
            theme: None,
            top: None,
            right: None,
            bottom: None,
            left: None,
        }
    }

    /// Wrap `child` as fixed content.
    #[must_use]
    pub fn wrapped(child: impl IntoElement) -> Fixed {
        Fixed::new().child(child)
    }

    pub(crate) fn from_style(style: Style, child: gpui::AnyElement) -> Fixed {
        let (top, right, bottom, left) = position_insets_from_style(&style);
        Fixed {
            child: Some(child),
            style,
            theme: None,
            top,
            right,
            bottom,
            left,
        }
    }

    /// Child content.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Fixed {
        let theme = self.theme.clone();
        self.child = Some(child_scoped(&theme, &None, || child.into_any_element()));
        self
    }

    /// Unified style for the fixed element's own box (its size,
    /// padding, background, …). Insets come from the inset
    /// builders or the style's inset fields.
    #[must_use]
    pub fn style(mut self, style: Style) -> Fixed {
        self.style = self.style.merge(style);
        let (top, right, bottom, left) = position_insets_from_style(&self.style);
        if self.top.is_none() {
            self.top = top;
        }
        if self.right.is_none() {
            self.right = right;
        }
        if self.bottom.is_none() {
            self.bottom = bottom;
        }
        if self.left.is_none() {
            self.left = left;
        }
        self
    }

    /// Explicit theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Fixed {
        self.theme = Some(theme);
        self
    }

    /// Top inset (logical px).
    #[must_use]
    pub fn top(mut self, value: f32) -> Fixed {
        self.top = Some(StyleLength::Px(px(value)));
        self
    }

    /// Right inset (logical px).
    #[must_use]
    pub fn right(mut self, value: f32) -> Fixed {
        self.right = Some(StyleLength::Px(px(value)));
        self
    }

    /// Bottom inset (logical px).
    #[must_use]
    pub fn bottom(mut self, value: f32) -> Fixed {
        self.bottom = Some(StyleLength::Px(px(value)));
        self
    }

    /// Left inset (logical px).
    #[must_use]
    pub fn left(mut self, value: f32) -> Fixed {
        self.left = Some(StyleLength::Px(px(value)));
        self
    }

    /// All insets (logical px).
    #[must_use]
    pub fn inset(self, value: f32) -> Fixed {
        self.top(value).right(value).bottom(value).left(value)
    }

    /// Stacking level among siblings.
    #[must_use]
    pub fn z_index(mut self, value: i32) -> Fixed {
        self.style = self.style.z_index(value);
        self
    }

    /// Logical inline-start inset (resolved at call time).
    #[must_use]
    pub fn inset_inline_start(mut self, value: f32) -> Fixed {
        if crate::style::current_direction() == StyleDirection::Ltr {
            self.left = Some(StyleLength::Px(px(value)));
        } else {
            self.right = Some(StyleLength::Px(px(value)));
        }
        self
    }

    /// Logical inline-end inset.
    #[must_use]
    pub fn inset_inline_end(mut self, value: f32) -> Fixed {
        if crate::style::current_direction() == StyleDirection::Ltr {
            self.right = Some(StyleLength::Px(px(value)));
        } else {
            self.left = Some(StyleLength::Px(px(value)));
        }
        self
    }
}

impl Default for Fixed {
    fn default() -> Fixed {
        Fixed::new()
    }
}

impl Element for Fixed {
    type RequestLayoutState = ();
    type PrepaintState = ();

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
    ) -> (LayoutId, ()) {
        let theme = resolve_theme(self.theme.clone());
        let child_layout = self
            .child
            .as_mut()
            .map(|child| child.request_layout(window, cx));
        let mut refinement = self.style.to_refinement(&theme);
        refinement.display = Some(Display::Flex);
        refinement.position = Some(gpui::Position::Absolute);
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        let layout_id = match child_layout {
            Some(child_layout) => window.request_layout(style, [child_layout], cx),
            None => window.request_layout(style, [], cx),
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(child) = &mut self.child else {
            return;
        };
        let viewport = window.viewport_size();
        let vw = f32::from(viewport.width);
        let vh = f32::from(viewport.height);
        let mut desired = bounds.origin;
        if let Some(left) = self
            .left
            .and_then(|v| resolve_position_inset(v, vw, vh, window))
        {
            desired.x = px(left);
        } else if let Some(right) = self
            .right
            .and_then(|v| resolve_position_inset(v, vw, vh, window))
        {
            desired.x = px(vw - f32::from(bounds.size.width) - right);
        }
        if let Some(top) = self
            .top
            .and_then(|v| resolve_position_inset_y(v, vw, vh, window))
        {
            desired.y = px(top);
        } else if let Some(bottom) = self
            .bottom
            .and_then(|v| resolve_position_inset_y(v, vw, vh, window))
        {
            desired.y = px(vh - f32::from(bounds.size.height) - bottom);
        }
        let shift = desired - bounds.origin;
        if shift.x == px(0.0) && shift.y == px(0.0) {
            child.prepaint(window, cx);
        } else {
            window.with_cleared_content_mask(|window| {
                window.with_element_offset(shift, |window| {
                    child.prepaint(window, cx);
                });
            });
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            window.with_cleared_content_mask(|window| {
                child.paint(window, cx);
            });
        }
    }
}

impl IntoElement for Fixed {
    type Element = Fixed;

    fn into_element(self) -> Fixed {
        self
    }
}

/// Scroll-sticky positioning element: in flow normally; when
/// scrolling would move it past its inset inside the nearest
/// ancestor `ScrollArea`, it pins to the inset, releasing at its
/// parent's bounds. Outside a scroll container it behaves as
/// relative content. Elements larger than the scrollport pin
/// their start edge (the far edge is unreachable by scrolling,
/// as in CSS).
pub struct Sticky {
    pub(super) child: Option<gpui::AnyElement>,
    pub(super) style: Style,
    pub(super) theme: Option<Theme>,
    pub(super) top: Option<StyleLength>,
    pub(super) right: Option<StyleLength>,
    pub(super) bottom: Option<StyleLength>,
    pub(super) left: Option<StyleLength>,
}

impl Sticky {
    /// New empty sticky element.
    #[must_use]
    pub fn new() -> Sticky {
        Sticky {
            child: None,
            style: Style::new(),
            theme: None,
            top: None,
            right: None,
            bottom: None,
            left: None,
        }
    }

    /// Wrap `child` as sticky content.
    #[must_use]
    pub fn wrapped(child: impl IntoElement) -> Sticky {
        Sticky::new().child(child)
    }

    pub(crate) fn from_style(style: Style, child: gpui::AnyElement) -> Sticky {
        let (top, right, bottom, left) = position_insets_from_style(&style);
        Sticky {
            child: Some(child),
            style,
            theme: None,
            top,
            right,
            bottom,
            left,
        }
    }

    /// Child content.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Sticky {
        let theme = self.theme.clone();
        self.child = Some(child_scoped(&theme, &None, || child.into_any_element()));
        self
    }

    /// Unified style for the sticky element's own box.
    #[must_use]
    pub fn style(mut self, style: Style) -> Sticky {
        self.style = self.style.merge(style);
        let (top, right, bottom, left) = position_insets_from_style(&self.style);
        if self.top.is_none() {
            self.top = top;
        }
        if self.right.is_none() {
            self.right = right;
        }
        if self.bottom.is_none() {
            self.bottom = bottom;
        }
        if self.left.is_none() {
            self.left = left;
        }
        self
    }

    /// Explicit theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Sticky {
        self.theme = Some(theme);
        self
    }

    /// Top inset (logical px) at which the element pins.
    #[must_use]
    pub fn top(mut self, value: f32) -> Sticky {
        self.top = Some(StyleLength::Px(px(value)));
        self
    }

    /// Right inset (logical px).
    #[must_use]
    pub fn right(mut self, value: f32) -> Sticky {
        self.right = Some(StyleLength::Px(px(value)));
        self
    }

    /// Bottom inset (logical px).
    #[must_use]
    pub fn bottom(mut self, value: f32) -> Sticky {
        self.bottom = Some(StyleLength::Px(px(value)));
        self
    }

    /// Left inset (logical px).
    #[must_use]
    pub fn left(mut self, value: f32) -> Sticky {
        self.left = Some(StyleLength::Px(px(value)));
        self
    }

    /// Stacking level among siblings.
    #[must_use]
    pub fn z_index(mut self, value: i32) -> Sticky {
        self.style = self.style.z_index(value);
        self
    }

    /// Logical inline-start inset (resolved at call time).
    #[must_use]
    pub fn inset_inline_start(mut self, value: f32) -> Sticky {
        if crate::style::current_direction() == StyleDirection::Ltr {
            self.left = Some(StyleLength::Px(px(value)));
        } else {
            self.right = Some(StyleLength::Px(px(value)));
        }
        self
    }

    /// Logical inline-end inset.
    #[must_use]
    pub fn inset_inline_end(mut self, value: f32) -> Sticky {
        if crate::style::current_direction() == StyleDirection::Ltr {
            self.right = Some(StyleLength::Px(px(value)));
        } else {
            self.left = Some(StyleLength::Px(px(value)));
        }
        self
    }

    /// Logical block-start inset (= top).
    #[must_use]
    pub fn inset_block_start(mut self, value: f32) -> Sticky {
        self.top = Some(StyleLength::Px(px(value)));
        self
    }

    /// Logical block-end inset (= bottom).
    #[must_use]
    pub fn inset_block_end(mut self, value: f32) -> Sticky {
        self.bottom = Some(StyleLength::Px(px(value)));
        self
    }
}

impl Default for Sticky {
    fn default() -> Sticky {
        Sticky::new()
    }
}

impl Element for Sticky {
    type RequestLayoutState = ();
    type PrepaintState = ();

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
    ) -> (LayoutId, ()) {
        let theme = resolve_theme(self.theme.clone());
        let child_layout = self
            .child
            .as_mut()
            .map(|child| child.request_layout(window, cx));
        let mut refinement = self.style.to_refinement(&theme);
        refinement.display = Some(Display::Flex);
        refinement.position = Some(gpui::Position::Relative);
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        let layout_id = match child_layout {
            Some(child_layout) => window.request_layout(style, [child_layout], cx),
            None => window.request_layout(style, [], cx),
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(child) = &mut self.child else {
            return;
        };
        let mut shift = gpui::Point::default();
        let own_path: Vec<ElementId> = id.map_or_else(Vec::new, |gid| gid.to_vec());
        if let Some(scroll_bounds) = nearest_scroll_bounds(window, &own_path) {
            let parent = window.parent_layout_bounds();
            let base_w = f32::from(scroll_bounds.size.width);
            let base_h = f32::from(scroll_bounds.size.height);
            // Vertical pinning.
            if let Some(top) = self
                .top
                .and_then(|v| resolve_position_inset_y(v, base_w, base_h, window))
            {
                let limit = f32::from(scroll_bounds.origin.y) + top;
                let natural = f32::from(bounds.origin.y);
                if natural < limit {
                    let mut desired = limit;
                    if let Some(parent) = parent {
                        desired =
                            desired.min(f32::from(parent.bottom()) - f32::from(bounds.size.height));
                    }
                    desired = desired.max(natural);
                    shift.y = px(desired - natural);
                }
            } else if let Some(bottom) = self
                .bottom
                .and_then(|v| resolve_position_inset_y(v, base_w, base_h, window))
            {
                let limit = f32::from(scroll_bounds.bottom()) - bottom;
                let natural = f32::from(bounds.bottom());
                if natural > limit {
                    let mut desired = limit;
                    if let Some(parent) = parent {
                        desired =
                            desired.max(f32::from(parent.origin.y) + f32::from(bounds.size.height));
                    }
                    desired = desired.min(natural);
                    shift.y = px(desired - natural);
                }
            }
            // Horizontal pinning.
            if let Some(left) = self
                .left
                .and_then(|v| resolve_position_inset(v, base_w, base_h, window))
            {
                let limit = f32::from(scroll_bounds.origin.x) + left;
                let natural = f32::from(bounds.origin.x);
                if natural < limit {
                    let mut desired = limit;
                    if let Some(parent) = parent {
                        desired = desired
                            .min(f32::from(parent.bottom_right().x) - f32::from(bounds.size.width));
                    }
                    desired = desired.max(natural);
                    shift.x = px(desired - natural);
                }
            } else if let Some(right) = self
                .right
                .and_then(|v| resolve_position_inset(v, base_w, base_h, window))
            {
                let limit = f32::from(scroll_bounds.bottom_right().x) - right;
                let natural = f32::from(bounds.bottom_right().x);
                if natural > limit {
                    let mut desired = limit;
                    if let Some(parent) = parent {
                        desired =
                            desired.max(f32::from(parent.origin.x) + f32::from(bounds.size.width));
                    }
                    desired = desired.min(natural);
                    shift.x = px(desired - natural);
                }
            }
        }
        if shift.x == px(0.0) && shift.y == px(0.0) {
            child.prepaint(window, cx);
        } else {
            window.with_element_offset(shift, |window| {
                child.prepaint(window, cx);
            });
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

impl IntoElement for Sticky {
    type Element = Sticky;

    fn into_element(self) -> Sticky {
        self
    }
}

/// Scroll axis for [`ScrollLinked`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ScrollLinkedAxis {
    /// Vertical scrolling (default).
    #[default]
    Vertical,
    /// Horizontal scrolling.
    Horizontal,
}

/// Scroll-linked motion element: maps the nearest ancestor
/// scroll container's offset through a [`ScrollMotion`] range
/// into opacity and/or a relative translation of the child.
/// Evaluation happens at layout time against the shared scroll
/// registry — no animation loop, no frames while scrolling is
/// idle, and the child's layout slot is preserved (translation
/// is a relative inset shift). Reduced motion: when the motion
/// engine reports reduced motion, progress jumps to the final
/// (range-end) state instead of tracking scroll.
pub struct ScrollLinked {
    pub(super) child: Option<gpui::AnyElement>,
    pub(super) style: Style,
    pub(super) theme: Option<Theme>,
    pub(super) motion: crate::motion::ScrollMotion,
    pub(super) axis: ScrollLinkedAxis,
    pub(super) opacity: Option<(f32, f32)>,
    pub(super) translate_y: Option<(f32, f32)>,
    pub(super) translate_x: Option<(f32, f32)>,
}

impl ScrollLinked {
    /// New empty scroll-linked element (range 0..300, vertical).
    #[must_use]
    pub fn new() -> ScrollLinked {
        ScrollLinked {
            child: None,
            style: Style::new(),
            theme: None,
            motion: crate::motion::ScrollMotion::default(),
            axis: ScrollLinkedAxis::Vertical,
            opacity: None,
            translate_y: None,
            translate_x: None,
        }
    }

    /// Wrap `child`.
    #[must_use]
    pub fn wrapped(child: impl IntoElement) -> ScrollLinked {
        ScrollLinked::new().child(child)
    }

    /// Child content.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> ScrollLinked {
        let theme = self.theme.clone();
        self.child = Some(child_scoped(&theme, &None, || child.into_any_element()));
        self
    }

    /// Base style for the wrapper box.
    #[must_use]
    pub fn style(mut self, style: Style) -> ScrollLinked {
        self.style = self.style.merge(style);
        self
    }

    /// Explicit theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ScrollLinked {
        self.theme = Some(theme);
        self
    }

    /// Scroll-motion mapping (range + easing).
    #[must_use]
    pub fn motion(mut self, motion: crate::motion::ScrollMotion) -> ScrollLinked {
        self.motion = motion;
        self
    }

    /// Scroll amount range mapped to progress 0..1.
    #[must_use]
    pub fn range(mut self, start: f32, end: f32) -> ScrollLinked {
        self.motion.range_start = start;
        self.motion.range_end = end;
        self
    }

    /// Axis to track.
    #[must_use]
    pub fn axis(mut self, axis: ScrollLinkedAxis) -> ScrollLinked {
        self.axis = axis;
        self
    }

    /// Opacity mapped from progress (from → to).
    #[must_use]
    pub fn opacity(mut self, from: f32, to: f32) -> ScrollLinked {
        self.opacity = Some((from, to));
        self
    }

    /// Vertical translation in px mapped from progress.
    #[must_use]
    pub fn translate_y(mut self, from: f32, to: f32) -> ScrollLinked {
        self.translate_y = Some((from, to));
        self
    }

    /// Horizontal translation in px mapped from progress.
    #[must_use]
    pub fn translate_x(mut self, from: f32, to: f32) -> ScrollLinked {
        self.translate_x = Some((from, to));
        self
    }
}

impl Default for ScrollLinked {
    fn default() -> ScrollLinked {
        ScrollLinked::new()
    }
}

impl Element for ScrollLinked {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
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
    ) -> (LayoutId, ()) {
        let theme = resolve_theme(self.theme.clone());
        let own_path: Vec<ElementId> = id.map_or_else(Vec::new, |gid| gid.to_vec());
        let amount = nearest_scroll_state(window, &own_path)
            .map(|(_, offset, _)| match self.axis {
                ScrollLinkedAxis::Vertical => -f32::from(offset.y),
                ScrollLinkedAxis::Horizontal => -f32::from(offset.x),
            })
            .unwrap_or(0.0)
            .max(0.0);
        let reduced = crate::config::current().motion.preference.effective()
            != crate::motion::MotionPreference::Full;
        let progress = if reduced {
            1.0
        } else {
            self.motion.progress(amount)
        };
        let mut style = self.style;
        if let Some((from, to)) = self.opacity {
            style.opacity = Some(from + (to - from) * progress);
        }
        let mut refinement = style.to_refinement(&theme);
        refinement.display = Some(Display::Flex);
        refinement.position = Some(gpui::Position::Relative);
        if let Some((from, to)) = self.translate_y {
            let value = from + (to - from) * progress;
            refinement.inset.top =
                Some(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(value))).into());
        }
        if let Some((from, to)) = self.translate_x {
            let value = from + (to - from) * progress;
            refinement.inset.left =
                Some(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(value))).into());
        }
        let mut gpui_style = GpuiStyle::default();
        gpui_style.refine(&refinement);
        let layout_id = match &mut self.child {
            Some(child) => {
                let child_layout = child.request_layout(window, cx);
                window.request_layout(gpui_style, [child_layout], cx)
            }
            None => window.request_layout(gpui_style, [], cx),
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

impl IntoElement for ScrollLinked {
    type Element = ScrollLinked;

    fn into_element(self) -> ScrollLinked {
        self
    }
}
