//! Scrollbar: a customisable track/thumb bound to a GPUI
//! [`ScrollHandle`], plus [`ScrollArea`], which pairs a scrollable
//! viewport with one or two scrollbars.
//!
//! ```rust
//! use plainui::components::ScrollArea;
//! use plainui::gpui::{div, prelude::*, px};
//!
//! let area = ScrollArea::new("demo-scroll")
//!     .max_height(plainui::gpui::px(240.0))
//!     .child(div().h(px(600.0)).child("Tall content"));
//! ```

use crate::semantic::SemanticColor;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, Bounds, Div, Element as GpuiElement, ElementId, GlobalElementId,
    Hsla, InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseButton,
    MouseDownEvent, ParentElement, Pixels, Point, Render, ScrollHandle, Size, Stateful,
    StatefulInteractiveElement, Style, Styled, Window, div, point, px, relative, size,
};
use std::rc::Rc;

/// Scroll axis for [`Scrollbar`] / [`ScrollArea`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ScrollOrientation {
    /// Vertical scrolling (default).
    #[default]
    Vertical,
    /// Horizontal scrolling.
    Horizontal,
    /// Both axes (ScrollArea only).
    Both,
}

/// When scrollbars are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ScrollbarVisibility {
    /// Draw whenever the component renders (thumb fills the track
    /// when the content does not overflow).
    Always,
    /// Draw only when content overflows (auto behaviour, default).
    #[default]
    Auto,
    /// Draw only while scrolling or hovered: appears on scroll
    /// activity (offset change, dragging) and while the pointer is
    /// over the bar, fades out after [`AUTO_HIDE_QUIET`] of
    /// inactivity. Hidden entirely when content does not overflow.
    AutoHide,
    /// Never draw (native wheel scrolling still works in ScrollArea).
    Hidden,
}

/// How long an `AutoHide` scrollbar stays visible after the last
/// scroll activity (while not hovered).
pub const AUTO_HIDE_QUIET: std::time::Duration = std::time::Duration::from_millis(800);

/// Reusable scrollbar configuration (plain data; applied via
/// [`Scrollbar::config`] / [`ScrollArea::config`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollbarConfig {
    /// Track thickness (logical px).
    pub thickness: Option<Pixels>,
    /// Visibility behaviour.
    pub visibility: Option<ScrollbarVisibility>,
    /// Minimum thumb length (logical px).
    pub min_thumb: Option<Pixels>,
    /// Presentation style (ScrollArea only; ignored by standalone
    /// [`Scrollbar`] layout, which always reserves its own size).
    pub style: Option<ScrollbarStyle>,
}

fn thumb_geometry(
    track_len: f32,
    viewport_len: f32,
    max_offset: f32,
    scroll_amount: f32,
    min_thumb: f32,
) -> (f32, f32) {
    if track_len <= 0.0 || viewport_len <= 0.0 || max_offset <= 0.0 {
        return (0.0, track_len.max(0.0));
    }
    let content_len = viewport_len + max_offset;
    let thumb_len = (track_len * viewport_len / content_len)
        .max(min_thumb)
        .min(track_len);
    let travel = track_len - thumb_len;
    let pos = if travel > 0.0 {
        (scroll_amount / max_offset).clamp(0.0, 1.0) * travel
    } else {
        0.0
    };
    (pos, thumb_len)
}

/// A draggable scrollbar bound to a [`ScrollHandle`].
pub struct Scrollbar {
    id: ElementId,
    theme: Option<Theme>,
    orientation: ScrollOrientation,
    handle: ScrollHandle,
    thickness: Option<Pixels>,
    track_color: Option<Hsla>,
    thumb_color: Option<Hsla>,
    min_thumb: Pixels,
    visibility: ScrollbarVisibility,
}

impl std::fmt::Debug for Scrollbar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Scrollbar")
            .field("orientation", &self.orientation)
            .finish_non_exhaustive()
    }
}

impl Scrollbar {
    /// Vertical scrollbar for `handle`.
    #[must_use]
    pub fn vertical(id: impl Into<ElementId>, handle: ScrollHandle) -> Scrollbar {
        Scrollbar {
            id: id.into(),
            theme: None,
            orientation: ScrollOrientation::Vertical,
            handle,
            thickness: None,
            track_color: None,
            thumb_color: None,
            min_thumb: px(24.0),
            visibility: ScrollbarVisibility::Always,
        }
    }

    /// Horizontal scrollbar for `handle`.
    #[must_use]
    pub fn horizontal(id: impl Into<ElementId>, handle: ScrollHandle) -> Scrollbar {
        Scrollbar {
            id: id.into(),
            theme: None,
            orientation: ScrollOrientation::Horizontal,
            handle,
            thickness: None,
            track_color: None,
            thumb_color: None,
            min_thumb: px(24.0),
            visibility: ScrollbarVisibility::Always,
        }
    }

    /// Orientation override.
    #[must_use]
    pub fn orientation(mut self, orientation: ScrollOrientation) -> Scrollbar {
        self.orientation = orientation;
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Scrollbar {
        self.theme = Some(theme);
        self
    }

    /// Track thickness in px (default: spacing token × 2).
    #[must_use]
    pub fn thickness(mut self, thickness: Pixels) -> Scrollbar {
        self.thickness = Some(thickness.max(px(4.0)));
        self
    }

    /// Track colour override.
    #[must_use]
    pub fn track_color(mut self, color: Hsla) -> Scrollbar {
        self.track_color = Some(color);
        self
    }

    /// Thumb colour override.
    #[must_use]
    pub fn thumb_color(mut self, color: Hsla) -> Scrollbar {
        self.thumb_color = Some(color);
        self
    }

    /// Visibility behaviour (standalone scrollbars default to Always;
    /// ScrollArea forwards its own setting here).
    #[must_use]
    pub fn visibility(mut self, visibility: ScrollbarVisibility) -> Scrollbar {
        self.visibility = visibility;
        self
    }

    /// Minimum thumb length in px.
    #[must_use]
    pub fn min_thumb(mut self, min_thumb: Pixels) -> Scrollbar {
        self.min_thumb = min_thumb.max(px(8.0));
        self
    }

    /// Apply a reusable [`ScrollbarConfig`] (set fields win).
    #[must_use]
    pub fn config(mut self, config: ScrollbarConfig) -> Scrollbar {
        if let Some(thickness) = config.thickness {
            self.thickness = Some(thickness.max(px(4.0)));
        }
        if let Some(visibility) = config.visibility {
            self.visibility = visibility;
        }
        if let Some(min_thumb) = config.min_thumb {
            self.min_thumb = min_thumb.max(px(8.0));
        }
        self
    }
}

struct ScrollbarDrag;

struct ScrollbarDragGhost;

impl Render for ScrollbarDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Mutable runtime state shared between the scrollbar root
/// (created per build) and its paint element: scroll-activity
/// tracking for `AutoHide` plus last-seen geometry so a changed
/// overflow extent can schedule exactly one corrective frame.
#[derive(Debug)]
struct ScrollbarRuntime {
    last_offset: Point<Pixels>,
    last_activity: std::time::Instant,
    last_max_offset: Size<Pixels>,
    last_painted_bounds: Bounds<Pixels>,
}

impl ScrollbarRuntime {
    fn new() -> ScrollbarRuntime {
        ScrollbarRuntime {
            last_offset: point(px(0.0), px(0.0)),
            last_activity: std::time::Instant::now(),
            last_max_offset: size(px(0.0), px(0.0)),
            last_painted_bounds: Bounds::new(point(px(0.0), px(0.0)), size(px(0.0), px(0.0))),
        }
    }

    /// Whether the bar should be visible this frame.
    fn is_visible(&self, visibility: ScrollbarVisibility, max_amount: f32, hovered: bool) -> bool {
        match visibility {
            ScrollbarVisibility::Always => true,
            ScrollbarVisibility::Hidden => false,
            ScrollbarVisibility::Auto => max_amount > 0.0,
            ScrollbarVisibility::AutoHide => {
                max_amount > 0.0 && (hovered || self.last_activity.elapsed() < AUTO_HIDE_QUIET)
            }
        }
    }
}

struct ScrollbarPaint {
    orientation: ScrollOrientation,
    handle: ScrollHandle,
    theme: Theme,
    thickness: Pixels,
    track_color: Option<Hsla>,
    thumb_color: Option<Hsla>,
    min_thumb: Pixels,
    visibility: ScrollbarVisibility,
    bounds_sink: Rc<std::cell::RefCell<Option<Bounds<Pixels>>>>,
    runtime: Rc<std::cell::RefCell<ScrollbarRuntime>>,
}

impl IntoElement for ScrollbarPaint {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl GpuiElement for ScrollbarPaint {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        match self.orientation {
            ScrollOrientation::Vertical | ScrollOrientation::Both => {
                style.size.width = self.thickness.into();
                style.size.height = relative(1.0).into();
            }
            ScrollOrientation::Horizontal => {
                style.size.width = relative(1.0).into();
                style.size.height = self.thickness.into();
            }
        }
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        // Scroll-activity tracking + one-shot corrective frames.
        // NOTE: never call Window::refresh() from here — it is a
        // no-op while drawing in GPUI 0.2.2; request_animation_frame
        // is the in-draw scheduling mechanism.
        let offset = self.handle.offset();
        let max_offset = self.handle.max_offset();
        let hovered = bounds.contains(&window.mouse_position());
        let mut runtime = self.runtime.borrow_mut();
        let moved = (f32::from(offset.x - runtime.last_offset.x)).abs() > 0.01
            || (f32::from(offset.y - runtime.last_offset.y)).abs() > 0.01;
        if moved {
            runtime.last_offset = offset;
            runtime.last_activity = std::time::Instant::now();
        }
        let extent_changed = max_offset != runtime.last_max_offset
            || bounds.size != runtime.last_painted_bounds.size;
        if extent_changed {
            runtime.last_max_offset = max_offset;
            runtime.last_painted_bounds = bounds;
        }
        let vertical = self.orientation != ScrollOrientation::Horizontal;
        let max_amount = if vertical {
            f32::from(max_offset.height)
        } else {
            f32::from(max_offset.width)
        };
        let visible = runtime.is_visible(self.visibility, max_amount, hovered);
        // Schedule a follow-up frame when (a) the overflow extent
        // just changed (first-frame values can lag one layout), or
        // (b) an AutoHide bar is counting down to hide while not
        // hovered (bounded: stops as soon as it hides).
        let counting_down = self.visibility == ScrollbarVisibility::AutoHide
            && visible
            && !hovered
            && max_amount > 0.0;
        if extent_changed || counting_down {
            crate::motion::request_frame_coalesced(window);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        let colors = &self.theme.colors;
        let track = self
            .track_color
            .unwrap_or_else(|| colors.get(SemanticColor::Muted));
        let thumb_base = self
            .thumb_color
            .unwrap_or_else(|| colors.get(SemanticColor::MutedForeground));
        let vertical = self.orientation != ScrollOrientation::Horizontal;
        let viewport = self.handle.bounds();
        let max_offset = self.handle.max_offset();
        let offset = self.handle.offset();
        let (track_len, viewport_len, max_amount, amount) = if vertical {
            (
                f32::from(bounds.size.height),
                f32::from(viewport.size.height),
                f32::from(max_offset.height),
                f32::from(-offset.y),
            )
        } else {
            (
                f32::from(bounds.size.width),
                f32::from(viewport.size.width),
                f32::from(max_offset.width),
                f32::from(-offset.x),
            )
        };
        *self.bounds_sink.borrow_mut() = Some(bounds);
        // Visibility gate (Hidden previously fell through and still
        // painted — fixed): Always drawings; Auto only on overflow;
        // AutoHide only on overflow while active/hovered.
        let bar_hovered = bounds.contains(&window.mouse_position());
        let show = self
            .runtime
            .borrow()
            .is_visible(self.visibility, max_amount, bar_hovered);
        if !show {
            return;
        }
        let radius = self.thickness * 0.5;
        window.paint_quad(gpui::fill(bounds, track).corner_radii(radius));
        // No overflow (Always mode): thumb_geometry yields a
        // full-track thumb below — painted as documented instead
        // of skipping the thumb entirely.
        let (pos, thumb_len) = thumb_geometry(
            track_len,
            viewport_len,
            max_amount,
            amount,
            f32::from(self.min_thumb),
        );
        let thumb_bounds = if vertical {
            Bounds::new(
                point(bounds.origin.x, bounds.origin.y + px(pos)),
                size(bounds.size.width, px(thumb_len)),
            )
        } else {
            Bounds::new(
                point(bounds.origin.x + px(pos), bounds.origin.y),
                size(px(thumb_len), bounds.size.height),
            )
        };
        let hovered = window.mouse_position().x >= thumb_bounds.left()
            && window.mouse_position().x <= thumb_bounds.right()
            && window.mouse_position().y >= thumb_bounds.top()
            && window.mouse_position().y <= thumb_bounds.bottom();
        let thumb = if hovered {
            colors.hover_over(thumb_base)
        } else {
            thumb_base
        };
        window.paint_quad(gpui::fill(thumb_bounds, thumb).corner_radii(radius));
    }
}

impl IntoElement for Scrollbar {
    type Element = Stateful<Div>;

    #[allow(clippy::too_many_lines)] // paint + pointer/drag wiring in one pass
    fn into_element(self) -> Stateful<Div> {
        let theme = resolve_theme(self.theme.clone());
        let thickness = self.thickness.unwrap_or_else(|| {
            crate::config::current()
                .scrollbar
                .width
                .map_or_else(|| theme.tokens.spacing(2.0), px)
        });
        let vertical = self.orientation != ScrollOrientation::Horizontal;
        let mut element = div()
            .id(self.id.clone())
            .relative()
            .cursor(gpui::CursorStyle::PointingHand);
        element = if vertical {
            element.w(thickness).h_full()
        } else {
            element.w_full().h(thickness)
        };
        let bounds_sink: Rc<std::cell::RefCell<Option<Bounds<Pixels>>>> =
            Rc::new(std::cell::RefCell::new(None));
        element = element.child(ScrollbarPaint {
            orientation: self.orientation,
            handle: self.handle.clone(),
            theme: theme.clone(),
            thickness,
            track_color: self.track_color,
            thumb_color: self.thumb_color,
            min_thumb: self.min_thumb,
            visibility: self.visibility,
            bounds_sink: bounds_sink.clone(),
            runtime: Rc::new(std::cell::RefCell::new(ScrollbarRuntime::new())),
        });
        let handle = self.handle.clone();
        let paint_bounds_sink = bounds_sink.clone();
        let apply_at = {
            let handle = handle.clone();
            move |fraction: f32, bounds: Bounds<Pixels>| {
                let max_offset = handle.max_offset();
                let viewport = handle.bounds();
                let (max_amount, viewport_len) = if vertical {
                    (
                        f32::from(max_offset.height),
                        f32::from(viewport.size.height),
                    )
                } else {
                    (f32::from(max_offset.width), f32::from(viewport.size.width))
                };
                if max_amount <= 0.0 {
                    return;
                }
                let track_len = if vertical {
                    f32::from(bounds.size.height)
                } else {
                    f32::from(bounds.size.width)
                };
                let content_len = viewport_len + max_amount;
                let thumb_len = (track_len * viewport_len / content_len)
                    .max(24.0)
                    .min(track_len);
                let travel = (track_len - thumb_len).max(0.0);
                let amount = if travel > 0.0 {
                    ((fraction.clamp(0.0, 1.0) * track_len - thumb_len * 0.5) / travel) * max_amount
                } else {
                    0.0
                }
                .clamp(0.0, max_amount);
                let current = handle.offset();
                let next = if vertical {
                    point(current.x, px(-amount))
                } else {
                    point(px(-amount), current.y)
                };
                handle.set_offset(next);
            }
        };
        let apply_down = apply_at.clone();
        let capture_owner = format!("scrollbar:{:?}", self.id);
        let down_owner = capture_owner.clone();
        element = element
            .on_mouse_down(
                MouseButton::Left,
                move |event: &MouseDownEvent, _window, _cx| {
                    crate::pointer_capture::acquire(_window, down_owner.clone(), |_w, _c| {});
                    if let Some(bounds) = *paint_bounds_sink.borrow() {
                        let track_len = if vertical {
                            f32::from(bounds.size.height)
                        } else {
                            f32::from(bounds.size.width)
                        };
                        if track_len > 0.0 {
                            let along = if vertical {
                                f32::from(event.position.y - bounds.top())
                            } else {
                                f32::from(event.position.x - bounds.left())
                            };
                            apply_down(along / track_len, bounds);
                        }
                    }
                },
            )
            .on_drag(ScrollbarDrag, |_value, _offset, _window, cx| {
                cx.new(|_cx| ScrollbarDragGhost)
            })
            .on_drag_move::<ScrollbarDrag>(move |event, _window, _cx| {
                let bounds = event.bounds;
                let track_len = if vertical {
                    f32::from(bounds.size.height)
                } else {
                    f32::from(bounds.size.width)
                };
                if track_len <= 0.0 {
                    return;
                }
                let along = if vertical {
                    f32::from(event.event.position.y - bounds.top())
                } else {
                    f32::from(event.event.position.x - bounds.left())
                };
                apply_at(along / track_len, bounds);
            })
            .on_mouse_up(
                MouseButton::Left,
                {
                    let capture_owner = capture_owner.clone();
                    move |_event: &gpui::MouseUpEvent, window, _cx| {
                        crate::pointer_capture::release(window, &capture_owner);
                    }
                },
            );
        element
    }
}

/// How a [`ScrollArea`] presents its scrollbars.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ScrollbarStyle {
    /// Classic: scrollbars occupy layout space beside/below the viewport.
    #[default]
    Classic,
    /// Overlay: scrollbars float over the viewport edges (absolute,
    /// no layout space consumed).
    Overlay,
}

/// Scrollable viewport with optional side scrollbars.
pub struct ScrollArea {
    id: ElementId,
    theme: Option<Theme>,
    orientation: ScrollOrientation,
    handle: ScrollHandle,
    content: Option<AnyElement>,
    max_width: Option<Pixels>,
    max_height: Option<Pixels>,
    thickness: Option<Pixels>,
    visibility: ScrollbarVisibility,
    style: ScrollbarStyle,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for ScrollArea {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScrollArea")
            .field("orientation", &self.orientation)
            .field("visibility", &self.visibility)
            .finish_non_exhaustive()
    }
}

impl ScrollArea {
    /// New vertical scroll area with its own [`ScrollHandle`].
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> ScrollArea {
        ScrollArea {
            id: id.into(),
            theme: None,
            orientation: ScrollOrientation::Vertical,
            handle: ScrollHandle::new(),
            content: None,
            max_width: None,
            max_height: None,
            thickness: None,
            visibility: ScrollbarVisibility::Auto,
            style: ScrollbarStyle::Classic,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        }
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ScrollArea {
        self.theme = Some(theme);
        self
    }

    /// Scroll vertically (default).
    #[must_use]
    pub fn vertical(mut self) -> ScrollArea {
        self.orientation = ScrollOrientation::Vertical;
        self
    }

    /// Scroll horizontally.
    #[must_use]
    pub fn horizontal(mut self) -> ScrollArea {
        self.orientation = ScrollOrientation::Horizontal;
        self
    }

    /// Scroll on both axes.
    #[must_use]
    pub fn both(mut self) -> ScrollArea {
        self.orientation = ScrollOrientation::Both;
        self
    }

    /// Use an existing scroll handle (shared control/scrolling).
    #[must_use]
    pub fn scroll_handle(mut self, handle: ScrollHandle) -> ScrollArea {
        self.handle = handle;
        self
    }

    /// The scroll handle backing this area (for programmatic control).
    #[must_use]
    pub fn handle(&self) -> ScrollHandle {
        self.handle.clone()
    }

    /// Content element.
    #[must_use]
    pub fn child(mut self, content: impl IntoElement) -> ScrollArea {
        self.content = Some(content.into_any_element());
        self
    }

    /// Maximum width (defaults to filling the parent).
    #[must_use]
    pub fn max_width(mut self, width: Pixels) -> ScrollArea {
        self.max_width = Some(width);
        self
    }

    /// Maximum height (defaults to filling the parent).
    #[must_use]
    pub fn max_height(mut self, height: Pixels) -> ScrollArea {
        self.max_height = Some(height);
        self
    }

    /// Scrollbar thickness override.
    #[must_use]
    pub fn thickness(mut self, thickness: Pixels) -> ScrollArea {
        self.thickness = Some(thickness);
        self
    }

    /// Scrollbar presentation: classic (layout space) or overlay
    /// (floating over the viewport edges).
    #[must_use]
    pub fn scrollbar_style(mut self, style: ScrollbarStyle) -> ScrollArea {
        self.style = style;
        self
    }

    /// Scrollbar visibility (`Auto` default: only when overflowing).
    #[must_use]
    pub fn scrollbar_visibility(mut self, visibility: ScrollbarVisibility) -> ScrollArea {
        self.visibility = visibility;
        self
    }

    /// Accessibility semantics (the container registers scroll
    /// state for UIA Scroll/ScrollItem patterns).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> ScrollArea {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name for the scroll container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> ScrollArea {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Apply a reusable [`ScrollbarConfig`] (set fields win;
    /// `style` maps to [`ScrollbarStyle`]).
    #[must_use]
    pub fn config(mut self, config: ScrollbarConfig) -> ScrollArea {
        if let Some(thickness) = config.thickness {
            self.thickness = Some(thickness);
        }
        if let Some(visibility) = config.visibility {
            self.visibility = visibility;
        }
        if let Some(style) = config.style {
            self.style = style;
        }
        self
    }
}

impl IntoElement for ScrollArea {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        // Accessibility: scroll-state registration (dynamic) +
        // semantic ScrollTo/ScrollIntoView handler on the real
        // ScrollHandle (shared with the visible scrollbars).
        let scroll_info = self.accessibility.clone();
        let dynamic_handle = self.handle.clone();
        let semantic_handle = self.handle.clone();
        let wrap_root = move |root: Div| -> AnyElement {
            let dynamic_handle = dynamic_handle.clone();
            crate::accessibility::AccessibleElement::with_dynamic(
                root.into_any_element(),
                scroll_info.clone(),
                None,
                move |info, _window, _cx| {
                    let offset = dynamic_handle.offset();
                    let max_offset = dynamic_handle.max_offset();
                    let viewport = dynamic_handle.bounds();
                    info.scroll_offset_x = Some(f64::from(-f32::from(offset.x)));
                    info.scroll_offset_y = Some(f64::from(-f32::from(offset.y)));
                    info.scroll_viewport_width = Some(f64::from(f32::from(viewport.size.width)));
                    info.scroll_viewport_height =
                        Some(f64::from(f32::from(viewport.size.height)));
                    info.scroll_content_width = Some(
                        f64::from(f32::from(viewport.size.width))
                            + f64::from(f32::from(max_offset.width)),
                    );
                    info.scroll_content_height = Some(
                        f64::from(f32::from(viewport.size.height))
                            + f64::from(f32::from(max_offset.height)),
                    );
                },
            )
            .semantic_action(move |action, container_bounds, window, _cx| {
                use crate::semantic_actions::{ActionError, SemanticAction};
                let handle = &semantic_handle;
                let current = handle.offset();
                let max_offset = handle.max_offset();
                match action {
                    SemanticAction::ScrollTo {
                        horizontal_percent,
                        vertical_percent,
                    } => {
                        let new_x = match horizontal_percent {
                            Some(percent) => px(
                                (-(percent.clamp(0.0, 100.0) / 100.0)
                                    * f64::from(f32::from(max_offset.width)))
                                    as f32,
                            ),
                            None => current.x,
                        };
                        let new_y = match vertical_percent {
                            Some(percent) => px(
                                (-(percent.clamp(0.0, 100.0) / 100.0)
                                    * f64::from(f32::from(max_offset.height)))
                                    as f32,
                            ),
                            None => current.y,
                        };
                        handle.set_offset(gpui::point(new_x, new_y));
                        Ok(())
                    }
                    SemanticAction::ScrollIntoView {
                        target_automation_id,
                    } => {
                        // Dispatched to the container with the item's
                        // automation id (UIA ScrollItem): reveal the
                        // item's current bounds inside the viewport.
                        let Some(target_id) = target_automation_id else {
                            return Err(ActionError::Unsupported);
                        };
                        let window_id = window.window_handle().window_id();
                        let tree = crate::accessibility::accessibility_tree(window_id);
                        let Some(child) = tree
                            .iter()
                            .find(|node| {
                                crate::accessibility::path_key(&node.path) == target_id
                            })
                        else {
                            return Err(ActionError::NotRegistered);
                        };
                        let child_bounds = child.bounds;
                        let viewport = handle.bounds();
                        let mut offset_x = -f32::from(current.x);
                        let mut offset_y = -f32::from(current.y);
                        let child_left =
                            f32::from(child_bounds.origin.x - container_bounds.origin.x)
                                + offset_x;
                        let child_top =
                            f32::from(child_bounds.origin.y - container_bounds.origin.y)
                                + offset_y;
                        let child_right = child_left + f32::from(child_bounds.size.width);
                        let child_bottom = child_top + f32::from(child_bounds.size.height);
                        let view_w = f32::from(viewport.size.width);
                        let view_h = f32::from(viewport.size.height);
                        if child_left < offset_x {
                            offset_x = child_left;
                        } else if child_right > offset_x + view_w {
                            offset_x = child_right - view_w;
                        }
                        if child_top < offset_y {
                            offset_y = child_top;
                        } else if child_bottom > offset_y + view_h {
                            offset_y = child_bottom - view_h;
                        }
                        let new_x = (-offset_x).clamp(-f32::from(max_offset.width), 0.0);
                        let new_y = (-offset_y).clamp(-f32::from(max_offset.height), 0.0);
                        handle.set_offset(gpui::point(px(new_x), px(new_y)));
                        Ok(())
                    }
                    _ => Err(ActionError::Unsupported),
                }
            })
            .into_any_element()
        };
        let effective_visibility = if self.visibility == ScrollbarVisibility::Auto {
            crate::config::current()
                .scrollbar
                .visibility
                .unwrap_or(ScrollbarVisibility::Auto)
        } else {
            self.visibility
        };
        let effective_style = if self.style == ScrollbarStyle::Classic {
            crate::config::current()
                .scrollbar
                .style
                .unwrap_or(ScrollbarStyle::Classic)
        } else {
            self.style
        };
        let show_vertical = effective_visibility != ScrollbarVisibility::Hidden;
        let show_horizontal = effective_visibility != ScrollbarVisibility::Hidden;
        let content = self.content.unwrap_or_else(|| div().into_any_element());
        let mut viewport = div()
            .id((self.id.clone(), "viewport"))
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0));
        viewport = match self.orientation {
            ScrollOrientation::Vertical | ScrollOrientation::Both => viewport.overflow_y_scroll(),
            ScrollOrientation::Horizontal => viewport,
        };
        viewport = match self.orientation {
            ScrollOrientation::Horizontal | ScrollOrientation::Both => viewport.overflow_x_scroll(),
            ScrollOrientation::Vertical => viewport,
        };
        viewport = viewport.track_scroll(&self.handle).child(content);
        let vbar = |id: ElementId, theme: &Theme, thickness: Option<Pixels>| {
            let mut bar = Scrollbar::vertical(id, self.handle.clone())
                .theme(theme.clone())
                .visibility(effective_visibility);
            if let Some(thickness) = thickness {
                bar = bar.thickness(thickness);
            }
            bar
        };
        let hbar = |id: ElementId, theme: &Theme, thickness: Option<Pixels>| {
            let mut bar = Scrollbar::horizontal(id, self.handle.clone())
                .theme(theme.clone())
                .visibility(effective_visibility);
            if let Some(thickness) = thickness {
                bar = bar.thickness(thickness);
            }
            bar
        };
        if effective_style == ScrollbarStyle::Overlay {
            let thickness = self.thickness.unwrap_or_else(|| theme.tokens.spacing(2.0));
            let mut stack = div()
                .relative()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .child(viewport.absolute().inset_0());
            if self.orientation != ScrollOrientation::Horizontal && show_vertical {
                stack = stack.child(
                    div()
                        .absolute()
                        .right_0()
                        .top_0()
                        .bottom_0()
                        .w(thickness)
                        .child(vbar(
                            (self.id.clone(), "vbar").into(),
                            &theme,
                            self.thickness,
                        )),
                );
            }
            if self.orientation != ScrollOrientation::Vertical && show_horizontal {
                stack = stack.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(thickness)
                        .child(hbar(
                            (self.id.clone(), "hbar").into(),
                            &theme,
                            self.thickness,
                        )),
                );
            }
            let mut root = div().relative().flex().flex_col().child(stack);
            if let Some(width) = self.max_width {
                root = root.w(width);
            } else {
                root = root.w_full();
            }
            if let Some(height) = self.max_height {
                root = root.h(height);
            } else {
                // Definite height chain: without this the viewport
                // grows to content height, max_offset stays 0, and
                // Auto/AutoHide bars never appear in bounded parents.
                root = root.h_full().min_h(px(0.0));
            }
            return wrap_root(root);
        }
        let mut root = div().flex().flex_col().min_h(px(0.0));
        if let Some(width) = self.max_width {
            root = root.w(width);
        } else {
            root = root.w_full();
        }
        if let Some(height) = self.max_height {
            root = root.h(height);
        } else {
            // Definite height chain (see overlay branch): bounded
            // parents constrain the viewport so overflow (and thus
            // the scrollbar) can actually occur.
            root = root.h_full();
        }
        let both = self.orientation == ScrollOrientation::Both;
        let vertical_only = self.orientation == ScrollOrientation::Vertical;
        let horizontal_only = self.orientation == ScrollOrientation::Horizontal;
        if horizontal_only {
            root = root.child(viewport).child(
                div()
                    .w_full()
                    .h(self.thickness.unwrap_or_else(|| theme.tokens.spacing(2.0)))
                    .child(hbar(
                        (self.id.clone(), "hbar").into(),
                        &theme,
                        self.thickness,
                    )),
            );
        } else if both {
            let mut row = div()
                .flex_1()
                .min_h(px(0.0))
                .flex()
                .flex_row()
                .child(viewport);
            if show_vertical {
                row = row.child(
                    div()
                        .w(self.thickness.unwrap_or_else(|| theme.tokens.spacing(2.0)))
                        .h_full()
                        .child(vbar(
                            (self.id.clone(), "vbar").into(),
                            &theme,
                            self.thickness,
                        )),
                );
            }
            root = root.child(row);
            if show_horizontal {
                root = root.child(
                    div()
                        .w_full()
                        .h(self.thickness.unwrap_or_else(|| theme.tokens.spacing(2.0)))
                        .child(hbar(
                            (self.id.clone(), "hbar").into(),
                            &theme,
                            self.thickness,
                        )),
                );
            }
        } else if vertical_only {
            root = root.flex().flex_row().child(viewport).child(
                div()
                    .w(self.thickness.unwrap_or_else(|| theme.tokens.spacing(2.0)))
                    .h_full()
                    .child(vbar(
                        (self.id.clone(), "vbar").into(),
                        &theme,
                        self.thickness,
                    )),
            );
        }
        wrap_root(root)
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    #[test]
    fn thumb_geometry_scales_and_clamps() {
        // No overflow: full-track thumb.
        let (pos, len) = thumb_geometry(100.0, 100.0, 0.0, 0.0, 24.0);
        assert_eq!(len, 100.0);
        assert_eq!(pos, 0.0);
        // 100 viewport of 400 content: 25% thumb.
        let (pos, len) = thumb_geometry(100.0, 100.0, 300.0, 0.0, 24.0);
        assert_eq!(len, 25.0);
        assert_eq!(pos, 0.0);
        let (pos, _len) = thumb_geometry(100.0, 100.0, 300.0, 300.0, 24.0);
        assert_eq!(pos, 75.0);
        let (pos, _len) = thumb_geometry(100.0, 100.0, 300.0, 150.0, 24.0);
        assert_eq!(pos, 37.5);
        // Minimum thumb length respected.
        let (_pos, len) = thumb_geometry(100.0, 10.0, 1000.0, 0.0, 30.0);
        assert_eq!(len, 30.0);
    }
}
