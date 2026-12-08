//! core (split from `scrollbar.rs`; see the parent module docs).

use crate::lifecycle::path_key;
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

use super::area::*;
use super::area_render::*;
use super::driver::*;

use super::*;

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

pub(super) fn thumb_geometry(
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
    pub(super) id: ElementId,
    pub(super) theme: Option<Theme>,
    pub(super) orientation: ScrollOrientation,
    pub(super) handle: ScrollHandle,
    pub(super) thickness: Option<Pixels>,
    pub(super) track_color: Option<Hsla>,
    pub(super) thumb_color: Option<Hsla>,
    pub(super) min_thumb: Pixels,
    pub(super) visibility: ScrollbarVisibility,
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

pub(super) struct ScrollbarDrag;

pub(super) struct ScrollbarDragGhost;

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
pub(super) struct ScrollbarRuntime {
    pub(super) last_offset: Point<Pixels>,
    pub(super) last_activity: std::time::Instant,
    pub(super) last_max_offset: Size<Pixels>,
    pub(super) last_painted_bounds: Bounds<Pixels>,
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

pub(super) struct ScrollbarPaint {
    pub(super) orientation: ScrollOrientation,
    pub(super) handle: ScrollHandle,
    pub(super) theme: Theme,
    pub(super) thickness: Pixels,
    pub(super) track_color: Option<Hsla>,
    pub(super) thumb_color: Option<Hsla>,
    pub(super) min_thumb: Pixels,
    pub(super) visibility: ScrollbarVisibility,
    pub(super) bounds_sink: Rc<std::cell::RefCell<Option<Bounds<Pixels>>>>,
    pub(super) runtime: Rc<std::cell::RefCell<ScrollbarRuntime>>,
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
