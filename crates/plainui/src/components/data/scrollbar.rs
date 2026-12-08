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
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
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

/// Anchor for scroll-snap points.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ScrollSnapAlign {
    /// Snap points start at the viewport's leading edge.
    #[default]
    Start,
    /// Snap points are centered in the viewport.
    Center,
    /// Snap points end at the viewport's trailing edge.
    End,
}

impl ScrollSnapAlign {
    fn anchor(self, viewport: f32, interval: f32, padding: f32) -> f32 {
        match self {
            ScrollSnapAlign::Start => padding,
            ScrollSnapAlign::Center => padding + ((viewport - interval) * 0.5).max(0.0),
            ScrollSnapAlign::End => padding + (viewport - interval).max(0.0),
        }
    }
}

/// Strictness of scroll snapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ScrollSnapStrictness {
    /// Snap when the resting offset is within `proximity` of a point.
    Proximity,
    /// Always rest on the nearest snap point.
    #[default]
    Mandatory,
}

/// Scroll-snap configuration: periodic snap points every
/// `interval` (logical px) along each scrolling axis.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollSnapConfig {
    /// Distance between snap points (logical px). `None` disables.
    pub interval: Option<Pixels>,
    /// Snap-point anchor.
    pub align: ScrollSnapAlign,
    /// Proximity vs mandatory behaviour.
    pub strictness: ScrollSnapStrictness,
    /// Extra distance (logical px) tolerated in proximity mode.
    /// `None` uses half the interval.
    pub proximity: Option<Pixels>,
    /// Leading offset (logical px) before the first snap point.
    pub padding: Option<Pixels>,
}

impl Default for ScrollSnapConfig {
    fn default() -> ScrollSnapConfig {
        ScrollSnapConfig {
            interval: None,
            align: ScrollSnapAlign::Start,
            strictness: ScrollSnapStrictness::Mandatory,
            proximity: None,
            padding: None,
        }
    }
}

impl ScrollSnapConfig {
    /// Snap points every `interval` logical px from the start.
    #[must_use]
    pub fn new(interval: Pixels) -> ScrollSnapConfig {
        ScrollSnapConfig {
            interval: Some(interval.max(px(1.0))),
            ..ScrollSnapConfig::default()
        }
    }

    /// Whether snapping is configured.
    #[must_use]
    pub fn is_enabled(&self) -> bool {
        self.interval
            .is_some_and(|interval| f32::from(interval) > 0.0)
    }

    /// Snap a non-negative scroll `amount` (0 = top/left) against
    /// `max_amount` within a `viewport` length. Returns the
    /// resting amount (`amount` itself in proximity mode when no
    /// snap point is close enough).
    #[must_use]
    pub fn snap_amount(&self, amount: f32, max_amount: f32, viewport: f32) -> f32 {
        let clamped = amount.clamp(0.0, max_amount.max(0.0));
        let Some(interval) = self.interval.map(f32::from).filter(|v| *v > 0.0) else {
            return clamped;
        };
        let padding = self.padding.map_or(0.0, f32::from);
        let anchor = self.align.anchor(viewport, interval, padding);
        let relative = clamped - anchor;
        let base = if relative <= 0.0 {
            0.0
        } else {
            (relative / interval).round()
        };
        let nearest = (anchor + base * interval).clamp(0.0, max_amount.max(0.0));
        match self.strictness {
            ScrollSnapStrictness::Mandatory => nearest,
            ScrollSnapStrictness::Proximity => {
                let tolerance = self.proximity.map_or(interval * 0.5, f32::from);
                if (nearest - clamped).abs() <= tolerance {
                    nearest
                } else {
                    clamped
                }
            }
        }
    }
}

/// Scroll behaviour for a [`ScrollArea`]: smooth programmatic
/// scrolling and optional snapping after scrolling activity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollBehaviorConfig {
    /// Animate programmatic scrolls (semantic-action /
    /// `ScrollTo`) and snap adjustments instead of jumping.
    pub smooth: bool,
    /// Smooth-scroll duration (logical milliseconds).
    pub duration_ms: u64,
    /// Optional scroll snapping.
    pub snap: Option<ScrollSnapConfig>,
}

impl Default for ScrollBehaviorConfig {
    fn default() -> ScrollBehaviorConfig {
        ScrollBehaviorConfig {
            smooth: false,
            duration_ms: 240,
            snap: None,
        }
    }
}

impl ScrollBehaviorConfig {
    /// Instant scrolling without snapping.
    #[must_use]
    pub fn instant() -> ScrollBehaviorConfig {
        ScrollBehaviorConfig::default()
    }

    /// Smooth scrolling over `duration_ms`.
    #[must_use]
    pub fn smooth(duration_ms: u64) -> ScrollBehaviorConfig {
        ScrollBehaviorConfig {
            smooth: true,
            duration_ms,
            ..ScrollBehaviorConfig::default()
        }
    }

    /// Attach a snap config.
    #[must_use]
    pub fn with_snap(mut self, snap: ScrollSnapConfig) -> ScrollBehaviorConfig {
        self.snap = Some(snap);
        self
    }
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
    /// Scroll snapping (ScrollArea only).
    pub snap: Option<ScrollSnapConfig>,
    /// Smooth programmatic scrolling (ScrollArea only).
    pub smooth_scroll: Option<bool>,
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
            .on_mouse_up(MouseButton::Left, {
                let capture_owner = capture_owner.clone();
                move |_event: &gpui::MouseUpEvent, window, _cx| {
                    crate::pointer_capture::release(window, &capture_owner);
                }
            });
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

/// Insets (logical px) kept clear at the scrollport edges for
/// scroll-into-view and snap alignment — distinct from content
/// padding.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollPadding {
    /// Top inset.
    pub top: f32,
    /// Right inset.
    pub right: f32,
    /// Bottom inset.
    pub bottom: f32,
    /// Left inset.
    pub left: f32,
}

impl ScrollPadding {
    /// Uniform padding on all sides.
    #[must_use]
    pub const fn all(value: f32) -> ScrollPadding {
        ScrollPadding {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Top inset builder.
    #[must_use]
    pub const fn top(mut self, value: f32) -> ScrollPadding {
        self.top = value.max(0.0);
        self
    }

    /// Bottom inset builder.
    #[must_use]
    pub const fn bottom(mut self, value: f32) -> ScrollPadding {
        self.bottom = value.max(0.0);
        self
    }

    /// Left inset builder.
    #[must_use]
    pub const fn left(mut self, value: f32) -> ScrollPadding {
        self.left = value.max(0.0);
        self
    }

    /// Right inset builder.
    #[must_use]
    pub const fn right(mut self, value: f32) -> ScrollPadding {
        self.right = value.max(0.0);
        self
    }
}

/// Per-target scroll margin (consumed by scroll-into-view
/// helpers; does not affect layout margins).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollMargin {
    /// Top margin.
    pub top: f32,
    /// Right margin.
    pub right: f32,
    /// Bottom margin.
    pub bottom: f32,
    /// Left margin.
    pub left: f32,
}

impl ScrollMargin {
    /// Uniform margin on all sides.
    #[must_use]
    pub const fn all(value: f32) -> ScrollMargin {
        ScrollMargin {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Resolve from a [`Style`](crate::style::Style)'s scroll-margin
    /// fields (px values; percentages/units resolve to 0 — use px
    /// margins for programmatic reveal).
    #[must_use]
    pub fn from_style(style: &crate::style::Style) -> ScrollMargin {
        fn px_of(value: Option<crate::style::StyleLength>) -> f32 {
            match value {
                Some(crate::style::StyleLength::Px(p)) => f32::from(p),
                _ => 0.0,
            }
        }
        let ltr = crate::style::current_direction() == crate::style::StyleDirection::Ltr;
        let inline_start = if ltr {
            style.scroll_margin_inline_start
        } else {
            style.scroll_margin_inline_end
        };
        let inline_end = if ltr {
            style.scroll_margin_inline_end
        } else {
            style.scroll_margin_inline_start
        };
        ScrollMargin {
            top: px_of(style.scroll_margin_top.or(style.scroll_margin_block_start)),
            right: px_of(style.scroll_margin_right.or(inline_end)),
            bottom: px_of(style.scroll_margin_bottom.or(style.scroll_margin_block_end)),
            left: px_of(style.scroll_margin_left.or(inline_start)),
        }
    }
}

/// Scroll the item at `item_index` into view (minimal movement),
/// expanded by `margin`. No-op for unknown indices.
pub fn scroll_item_into_view(handle: &ScrollHandle, item_index: usize, margin: ScrollMargin) {
    let Some(bounds) = handle.bounds_for_item(item_index) else {
        return;
    };
    let viewport = handle.bounds();
    let offset = handle.offset();
    let max_offset = handle.max_offset();
    let mut ox = -f32::from(offset.x);
    let mut oy = -f32::from(offset.y);
    let content_left = f32::from(bounds.origin.x - viewport.origin.x) + ox;
    let content_top = f32::from(bounds.origin.y - viewport.origin.y) + oy;
    let content_right = content_left + f32::from(bounds.size.width);
    let content_bottom = content_top + f32::from(bounds.size.height);
    let view_w = f32::from(viewport.size.width);
    let view_h = f32::from(viewport.size.height);
    if content_left - margin.left < ox {
        ox = content_left - margin.left;
    } else if content_right + margin.right > ox + view_w {
        ox = content_right + margin.right - view_w;
    }
    if content_top - margin.top < oy {
        oy = content_top - margin.top;
    } else if content_bottom + margin.bottom > oy + view_h {
        oy = content_bottom + margin.bottom - view_h;
    }
    ox = ox.clamp(0.0, f32::from(max_offset.width));
    oy = oy.clamp(0.0, f32::from(max_offset.height));
    handle.set_offset(gpui::point(px(-ox), px(-oy)));
}

/// Overscroll/chaining policy at scroll boundaries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum OverscrollBehavior {
    /// GPUI default: chaining follows platform behaviour.
    #[default]
    Auto,
    /// Stop propagation at the boundary in the scroll direction.
    Contain,
    /// Never propagate scroll gestures past this area.
    None,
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
    behavior: ScrollBehaviorConfig,
    scroll_padding: ScrollPadding,
    overscroll_x: OverscrollBehavior,
    overscroll_y: OverscrollBehavior,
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
            behavior: ScrollBehaviorConfig::default(),
            scroll_padding: ScrollPadding::default(),
            overscroll_x: OverscrollBehavior::Auto,
            overscroll_y: OverscrollBehavior::Auto,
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

    /// Scroll behaviour (smooth programmatic scrolling + snapping).
    #[must_use]
    pub fn scroll_behavior(mut self, behavior: ScrollBehaviorConfig) -> ScrollArea {
        self.behavior = behavior;
        self
    }

    /// Animate programmatic scrolls instead of jumping instantly.
    #[must_use]
    pub fn smooth_scroll(mut self, smooth: bool) -> ScrollArea {
        self.behavior.smooth = smooth;
        self
    }

    /// Snap the resting scroll offset to periodic points after
    /// scrolling activity (wheel, drag, or programmatic).
    #[must_use]
    pub fn scroll_snap(mut self, snap: ScrollSnapConfig) -> ScrollArea {
        self.behavior.snap = Some(snap);
        self
    }

    /// Scrollport insets kept clear for scroll-into-view and
    /// snap alignment (distinct from content padding).
    #[must_use]
    pub fn scroll_padding(mut self, padding: ScrollPadding) -> ScrollArea {
        self.scroll_padding = padding;
        self
    }

    /// Overscroll policy for both axes.
    #[must_use]
    pub fn overscroll(mut self, behavior: OverscrollBehavior) -> ScrollArea {
        self.overscroll_x = behavior;
        self.overscroll_y = behavior;
        self
    }

    /// Overscroll policy for the horizontal axis.
    #[must_use]
    pub fn overscroll_x(mut self, behavior: OverscrollBehavior) -> ScrollArea {
        self.overscroll_x = behavior;
        self
    }

    /// Overscroll policy for the vertical axis.
    #[must_use]
    pub fn overscroll_y(mut self, behavior: OverscrollBehavior) -> ScrollArea {
        self.overscroll_y = behavior;
        self
    }

    /// Accessibility semantics (the container registers scroll
    /// state for UIA Scroll/ScrollItem patterns).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> ScrollArea {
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
        if let Some(snap) = config.snap {
            self.behavior.snap = Some(snap);
        }
        if let Some(smooth_scroll) = config.smooth_scroll {
            self.behavior.smooth = smooth_scroll;
        }
        self
    }
}

/// In-flight smooth-scroll animation (offsets are GPUI points:
/// components are <= 0 as the amount scrolled grows).
#[derive(Debug)]
struct ScrollAnimation {
    from: Point<Pixels>,
    to: Point<Pixels>,
    started: std::time::Instant,
    duration: std::time::Duration,
}

/// Persistent per-area driver state (scroll areas are rebuilt
/// every frame, so animation state lives in a bounded registry
/// keyed by window + area id).
#[derive(Debug)]
struct ScrollDriverState {
    behavior: ScrollBehaviorConfig,
    orientation: ScrollOrientation,
    scroll_padding: ScrollPadding,
    animation: Option<ScrollAnimation>,
    last_offset: Option<Point<Pixels>>,
    last_change: std::time::Instant,
}

impl ScrollDriverState {
    fn new(behavior: ScrollBehaviorConfig, orientation: ScrollOrientation) -> ScrollDriverState {
        ScrollDriverState {
            behavior,
            orientation,
            scroll_padding: ScrollPadding::default(),
            animation: None,
            last_offset: None,
            last_change: std::time::Instant::now(),
        }
    }

    fn snap_point(&self, handle: &ScrollHandle, offset: Point<Pixels>) -> Point<Pixels> {
        let Some(snap) = self.behavior.snap.filter(|snap| snap.is_enabled()) else {
            return offset;
        };
        let max_offset = handle.max_offset();
        let bounds = handle.bounds();
        let mut out = offset;
        if self.orientation != ScrollOrientation::Horizontal {
            let amount = (-f32::from(offset.y)).max(0.0);
            // Scroll padding supplies the snap anchor offset when
            // the snap config does not set its own padding.
            let mut axis_snap = snap;
            if axis_snap.padding.is_none() && self.scroll_padding.top > 0.0 {
                axis_snap.padding = Some(px(self.scroll_padding.top));
            }
            let snapped = axis_snap.snap_amount(
                amount,
                f32::from(max_offset.height),
                f32::from(bounds.size.height),
            );
            out.y = px(-snapped);
        }
        if self.orientation != ScrollOrientation::Vertical {
            let amount = (-f32::from(offset.x)).max(0.0);
            let mut axis_snap = snap;
            if axis_snap.padding.is_none() && self.scroll_padding.left > 0.0 {
                axis_snap.padding = Some(px(self.scroll_padding.left));
            }
            let snapped = axis_snap.snap_amount(
                amount,
                f32::from(max_offset.width),
                f32::from(bounds.size.width),
            );
            out.x = px(-snapped);
        }
        out
    }

    fn enqueue(&mut self, handle: &ScrollHandle, target: Point<Pixels>) {
        if !self.behavior.smooth || self.behavior.duration_ms == 0 {
            handle.set_offset(target);
            self.animation = None;
            self.last_offset = Some(target);
            self.last_change = std::time::Instant::now();
            return;
        }
        self.animation = Some(ScrollAnimation {
            from: handle.offset(),
            to: target,
            started: std::time::Instant::now(),
            duration: std::time::Duration::from_millis(self.behavior.duration_ms.max(1)),
        });
    }

    /// Advance animation/snap state for this frame. Requests a
    /// follow-up frame only while an animation runs or a snap is
    /// pending after scroll activity (bounded; never idle).
    fn tick(&mut self, handle: &ScrollHandle, window: &mut Window) {
        if let Some(animation) = &self.animation {
            let progress = (animation.started.elapsed().as_secs_f32()
                / animation.duration.as_secs_f32())
            .clamp(0.0, 1.0);
            let eased = 1.0 - (1.0 - progress).powi(3);
            let from = animation.from;
            let to = animation.to;
            let mixed = point(
                px(f32::from(from.x) + (f32::from(to.x) - f32::from(from.x)) * eased),
                px(f32::from(from.y) + (f32::from(to.y) - f32::from(from.y)) * eased),
            );
            handle.set_offset(mixed);
            self.last_offset = Some(mixed);
            self.last_change = std::time::Instant::now();
            if progress < 1.0 {
                crate::motion::request_frame_coalesced(window);
            } else {
                self.animation = None;
            }
            return;
        }
        let current = handle.offset();
        if self.last_offset != Some(current) {
            self.last_offset = Some(current);
            self.last_change = std::time::Instant::now();
        }
        let Some(snap) = self.behavior.snap.filter(|snap| snap.is_enabled()) else {
            return;
        };
        let _ = snap;
        if self.last_change.elapsed() < std::time::Duration::from_millis(60) {
            // Wait for scrolling to rest, then snap (bounded
            // follow-up frames only while activity just happened).
            crate::motion::request_frame_coalesced(window);
            return;
        }
        let snapped = self.snap_point(handle, current);
        if snapped != current {
            self.enqueue(handle, snapped);
            if self.behavior.smooth && self.animation.is_some() {
                crate::motion::request_frame_coalesced(window);
            }
        }
    }
}

const SCROLL_DRIVER_CAP: usize = 64;

thread_local! {
    static SCROLL_DRIVER_STATES: RefCell<(HashMap<String, Rc<RefCell<ScrollDriverState>>>, VecDeque<String>)> =
        RefCell::new((HashMap::new(), VecDeque::new()));
}

fn scroll_driver_key(window: &Window, id: &ElementId) -> String {
    format!("{:?}:{}", window.window_handle().window_id(), id)
}

/// Latest published scroll-viewport state for one window path
/// (consumed by sticky positioning to find its nearest scroll
/// ancestor). Bounded; entries expire after one frame generation.
#[derive(Clone, Debug)]
pub(crate) struct ScrollPublish {
    pub(crate) window_key: String,
    pub(crate) path: Vec<ElementId>,
    pub(crate) bounds: Bounds<Pixels>,
    /// Current scroll offset (components ≤ 0 as amount grows).
    pub(crate) offset: Point<Pixels>,
    /// Maximum scroll offset amounts (≥ 0).
    pub(crate) max_offset: Size<Pixels>,
    generation: u64,
}

thread_local! {
    static SCROLL_PUBLISH: RefCell<(HashMap<String, ScrollPublish>, VecDeque<String>)> =
        RefCell::new((HashMap::new(), VecDeque::new()));
}

fn path_key(path: &[ElementId]) -> String {
    path.iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join("/")
}

fn publish_scroll_state(
    window: &Window,
    path: &[ElementId],
    bounds: Bounds<Pixels>,
    handle: &ScrollHandle,
) {
    if path.is_empty() {
        return;
    }
    let window_key = format!("{:?}", window.window_handle().window_id());
    let key = format!("{window_key}:{}", path_key(path));
    let entry = ScrollPublish {
        window_key,
        path: path.to_vec(),
        bounds,
        offset: handle.offset(),
        max_offset: handle.max_offset(),
        generation: crate::lifecycle::current_generation(),
    };
    SCROLL_PUBLISH.with(|registry| {
        let mut registry = registry.borrow_mut();
        let is_new = !registry.0.contains_key(&key);
        registry.0.insert(key.clone(), entry);
        if is_new {
            registry.1.push_back(key);
            while registry.0.len() > SCROLL_DRIVER_CAP {
                match registry.1.pop_front() {
                    Some(evict) => {
                        registry.0.remove(&evict);
                    }
                    None => break,
                }
            }
        }
    });
}

/// Nearest ancestor scroll viewport for an element at `own_path`
/// (longest proper prefix published this frame generation).
#[must_use]
pub(crate) fn lookup_scroll_for_path(
    window: &Window,
    own_path: &[ElementId],
) -> Option<ScrollPublish> {
    let window_key = format!("{:?}", window.window_handle().window_id());
    let generation = crate::lifecycle::current_generation();
    SCROLL_PUBLISH.with(|registry| {
        let registry = registry.borrow();
        let mut best: Option<&ScrollPublish> = None;
        for entry in registry.0.values() {
            if entry.window_key != window_key
                || generation.saturating_sub(entry.generation) > 1
                || entry.path.len() >= own_path.len()
            {
                continue;
            }
            if own_path[..entry.path.len()] == entry.path[..]
                && best.is_none_or(|current| entry.path.len() > current.path.len())
            {
                best = Some(entry);
            }
        }
        best.cloned()
    })
}

fn scroll_driver_state(
    key: &str,
    behavior: ScrollBehaviorConfig,
    orientation: ScrollOrientation,
) -> Rc<RefCell<ScrollDriverState>> {
    SCROLL_DRIVER_STATES.with(|states| {
        let mut states = states.borrow_mut();
        if let Some(state) = states.0.get(key) {
            return Rc::clone(state);
        }
        let state = Rc::new(RefCell::new(ScrollDriverState::new(behavior, orientation)));
        states.0.insert(key.to_string(), Rc::clone(&state));
        states.1.push_back(key.to_string());
        while states.0.len() > SCROLL_DRIVER_CAP {
            match states.1.pop_front() {
                Some(evict) => {
                    states.0.remove(&evict);
                }
                None => break,
            }
        }
        state
    })
}

fn apply_scroll_target(
    window: &Window,
    id: &ElementId,
    handle: &ScrollHandle,
    behavior: ScrollBehaviorConfig,
    orientation: ScrollOrientation,
    target: Point<Pixels>,
) {
    if behavior.smooth {
        let key = scroll_driver_key(window, id);
        scroll_driver_state(&key, behavior, orientation)
            .borrow_mut()
            .enqueue(handle, target);
    } else {
        handle.set_offset(target);
    }
}

/// Applies smooth scrolling / snapping around a scroll viewport.
struct ScrollDriver {
    child: AnyElement,
    id: ElementId,
    handle: ScrollHandle,
    behavior: ScrollBehaviorConfig,
    orientation: ScrollOrientation,
    padding: ScrollPadding,
}

impl IntoElement for ScrollDriver {
    type Element = Self;

    fn into_element(self) -> Self {
        self
    }
}

impl GpuiElement for ScrollDriver {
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
        let child_layout = self.child.request_layout(window, cx);
        let mut style = Style::default();
        style.display = gpui::Display::Flex;
        style.flex_direction = gpui::FlexDirection::Column;
        style.flex_grow = 1.0;
        style.flex_shrink = 1.0;
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        style.min_size.width = px(0.0).into();
        style.min_size.height = px(0.0).into();
        (window.request_layout(style, [child_layout], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        let key = scroll_driver_key(window, &self.id);
        let state = scroll_driver_state(&key, self.behavior, self.orientation);
        let handle = self.handle.clone();
        {
            let mut state = state.borrow_mut();
            state.behavior = self.behavior;
            state.orientation = self.orientation;
            state.scroll_padding = self.padding;
            state.tick(&handle, window);
        }
        // Publish viewport state for sticky positioning lookups
        // (path-prefix = nearest scroll ancestor).
        if let Some(global_id) = id {
            let path: Vec<ElementId> = global_id.iter().cloned().collect();
            publish_scroll_state(window, &path, bounds, &handle);
        }
        self.child.prepaint(window, _cx);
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
        self.child.paint(window, cx);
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
        // Config defaults fill in behaviour the builder left unset.
        let mut effective_behavior = self.behavior;
        {
            let defaults = crate::config::current().scrollbar;
            if !effective_behavior.smooth {
                if let Some(smooth) = defaults.smooth_scroll {
                    effective_behavior.smooth = smooth;
                }
            }
            if effective_behavior.snap.is_none() {
                if let Some(interval) = defaults.snap_interval {
                    effective_behavior.snap = Some(ScrollSnapConfig {
                        interval: Some(px(interval)),
                        align: defaults.snap_align.unwrap_or_default(),
                        ..ScrollSnapConfig::default()
                    });
                }
            }
            if self.behavior.duration_ms == 240 {
                if let Some(duration) = defaults.scroll_duration_ms {
                    effective_behavior.duration_ms = duration;
                }
            }
        }
        // Config scroll-padding/overscroll defaults fill in
        // builder-unset (zero/auto) fields.
        let mut effective_padding = self.scroll_padding;
        {
            let defaults = crate::config::current().scrollbar;
            if effective_padding.top == 0.0 {
                if let Some(v) = defaults.scroll_padding_top {
                    effective_padding.top = v;
                }
            }
            if effective_padding.right == 0.0 {
                if let Some(v) = defaults.scroll_padding_right {
                    effective_padding.right = v;
                }
            }
            if effective_padding.bottom == 0.0 {
                if let Some(v) = defaults.scroll_padding_bottom {
                    effective_padding.bottom = v;
                }
            }
            if effective_padding.left == 0.0 {
                if let Some(v) = defaults.scroll_padding_left {
                    effective_padding.left = v;
                }
            }
        }
        let effective_overscroll_x = if self.overscroll_x == OverscrollBehavior::Auto {
            crate::config::current()
                .scrollbar
                .overscroll_x
                .unwrap_or(OverscrollBehavior::Auto)
        } else {
            self.overscroll_x
        };
        let effective_overscroll_y = if self.overscroll_y == OverscrollBehavior::Auto {
            crate::config::current()
                .scrollbar
                .overscroll_y
                .unwrap_or(OverscrollBehavior::Auto)
        } else {
            self.overscroll_y
        };
        let scroll_behavior = effective_behavior;
        let scroll_padding = effective_padding;
        let scroll_area_id = self.id.clone();
        let scroll_orientation = self.orientation;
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
                    info.scroll_viewport_height = Some(f64::from(f32::from(viewport.size.height)));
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
                            Some(percent) => px((-(percent.clamp(0.0, 100.0) / 100.0)
                                * f64::from(f32::from(max_offset.width)))
                                as f32),
                            None => current.x,
                        };
                        let new_y = match vertical_percent {
                            Some(percent) => px((-(percent.clamp(0.0, 100.0) / 100.0)
                                * f64::from(f32::from(max_offset.height)))
                                as f32),
                            None => current.y,
                        };
                        apply_scroll_target(
                            window,
                            &scroll_area_id,
                            handle,
                            scroll_behavior,
                            scroll_orientation,
                            gpui::point(new_x, new_y),
                        );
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
                            .find(|node| crate::accessibility::path_key(&node.path) == target_id)
                        else {
                            return Err(ActionError::NotRegistered);
                        };
                        let child_bounds = child.bounds;
                        let viewport = handle.bounds();
                        let mut offset_x = -f32::from(current.x);
                        let mut offset_y = -f32::from(current.y);
                        let child_left =
                            f32::from(child_bounds.origin.x - container_bounds.origin.x) + offset_x;
                        let child_top =
                            f32::from(child_bounds.origin.y - container_bounds.origin.y) + offset_y;
                        let child_right = child_left + f32::from(child_bounds.size.width);
                        let child_bottom = child_top + f32::from(child_bounds.size.height);
                        let view_w = f32::from(viewport.size.width);
                        let view_h = f32::from(viewport.size.height);
                        // Scroll padding shrinks the effective
                        // viewport for reveal purposes.
                        if child_left - scroll_padding.left < offset_x {
                            offset_x = child_left - scroll_padding.left;
                        } else if child_right + scroll_padding.right > offset_x + view_w {
                            offset_x = child_right + scroll_padding.right - view_w;
                        }
                        if child_top - scroll_padding.top < offset_y {
                            offset_y = child_top - scroll_padding.top;
                        } else if child_bottom + scroll_padding.bottom > offset_y + view_h {
                            offset_y = child_bottom + scroll_padding.bottom - view_h;
                        }
                        let new_x = (-offset_x).clamp(-f32::from(max_offset.width), 0.0);
                        let new_y = (-offset_y).clamp(-f32::from(max_offset.height), 0.0);
                        apply_scroll_target(
                            window,
                            &scroll_area_id,
                            handle,
                            scroll_behavior,
                            scroll_orientation,
                            gpui::point(px(new_x), px(new_y)),
                        );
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
        if effective_overscroll_x != OverscrollBehavior::Auto
            || effective_overscroll_y != OverscrollBehavior::Auto
        {
            let wheel_handle = self.handle.clone();
            let overscroll_x = effective_overscroll_x;
            let overscroll_y = effective_overscroll_y;
            viewport = viewport.on_scroll_wheel(move |event, window, cx| {
                let delta = event.delta.pixel_delta(window.line_height());
                let offset = wheel_handle.offset();
                let max_offset = wheel_handle.max_offset();
                let mut stop = false;
                if overscroll_y != OverscrollBehavior::Auto {
                    if delta.y < px(0.0)
                        && -f32::from(offset.y) >= f32::from(max_offset.height) - 0.5
                    {
                        stop = true;
                    }
                    if delta.y > px(0.0) && offset.y >= px(0.0) {
                        stop = true;
                    }
                    if overscroll_y == OverscrollBehavior::None
                        && (delta.y < px(0.0) || delta.y > px(0.0))
                    {
                        stop = true;
                    }
                }
                if overscroll_x != OverscrollBehavior::Auto {
                    if delta.x < px(0.0)
                        && -f32::from(offset.x) >= f32::from(max_offset.width) - 0.5
                    {
                        stop = true;
                    }
                    if delta.x > px(0.0) && offset.x >= px(0.0) {
                        stop = true;
                    }
                    if overscroll_x == OverscrollBehavior::None
                        && (delta.x < px(0.0) || delta.x > px(0.0))
                    {
                        stop = true;
                    }
                }
                if stop {
                    cx.stop_propagation();
                }
            });
        }
        // The driver always wraps the viewport: with behaviour
        // defaults it only tracks/publishes scroll state (used by
        // sticky positioning); smooth/snap tick only when enabled.
        let viewport_el: AnyElement = ScrollDriver {
            child: viewport.into_any_element(),
            id: self.id.clone(),
            handle: self.handle.clone(),
            behavior: effective_behavior,
            orientation: self.orientation,
            padding: effective_padding,
        }
        .into_any_element();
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
                .child(div().absolute().inset_0().child(viewport_el));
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
            root = root.child(viewport_el).child(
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
                .child(viewport_el);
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
            root = root.flex().flex_row().child(viewport_el).child(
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
