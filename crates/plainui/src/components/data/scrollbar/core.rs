//! core (split from `scrollbar.rs`; see the parent module docs).

use crate::semantic::SemanticColor;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, Bounds, Element as GpuiElement, ElementId, FocusHandle,
    GlobalElementId, Hsla, InspectorElementId, InteractiveElement, IntoElement, LayoutId,
    MouseButton, MouseDownEvent, ParentElement, Pixels, Point, Render, ScrollHandle, Size,
    StatefulInteractiveElement, Style, Styled, Window, div, point, px, relative, size,
};
use std::rc::Rc;

use super::area::*;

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
    /// Make the standalone scrollbar keyboard-focusable without a
    /// caller-supplied handle (an internal handle is derived from
    /// the element id; see [`Scrollbar::tab_focus`]).
    pub tab_focus: Option<bool>,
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

/// Line step (logical px) for arrow-key / semantic increment
/// scrolling of a standalone scrollbar or focused `ScrollArea`.
pub(super) const SCROLL_LINE_STEP: f32 = 40.0;

/// Set absolute scroll amounts (≥ 0) on the scrolling axes of
/// `orientation` (`None` keeps the current axis), clamped to the
/// handle's maxima. Returns whether the offset changed. This is
/// the single offset path shared by keyboard handling and the
/// semantic actions (`ScrollTo`/`SetValue`/`Increment`/
/// `Decrement`) of standalone scrollbars and scroll areas.
#[allow(clippy::float_cmp)] // exact compare is the change detector (unchanged-offset shortcut)
pub(super) fn set_scroll_amounts(
    handle: &ScrollTarget,
    orientation: ScrollOrientation,
    amount_x: Option<f32>,
    amount_y: Option<f32>,
) -> bool {
    let max_offset = handle.max_offset();
    let current = handle.offset();
    let scroll_x = matches!(
        orientation,
        ScrollOrientation::Horizontal | ScrollOrientation::Both
    );
    let scroll_y = matches!(
        orientation,
        ScrollOrientation::Vertical | ScrollOrientation::Both
    );
    let new_x = if scroll_x {
        amount_x
            .unwrap_or_else(|| -f32::from(current.x))
            .clamp(0.0, f32::from(max_offset.x).max(0.0))
    } else {
        -f32::from(current.x)
    };
    let new_y = if scroll_y {
        amount_y
            .unwrap_or_else(|| -f32::from(current.y))
            .clamp(0.0, f32::from(max_offset.y).max(0.0))
    } else {
        -f32::from(current.y)
    };
    if new_x == -f32::from(current.x) && new_y == -f32::from(current.y) {
        return false;
    }
    handle.set_offset(point(px(-new_x), px(-new_y)));
    true
}

/// Apply a navigation key to a scroll handle per orientation:
/// arrows step by line on their axis, PageUp/PageDown step by the
/// viewport length of the primary axis (vertical unless the bar
/// is horizontal-only), Home/End jump to the start/end of every
/// scrolling axis. Returns whether the offset changed.
pub(super) fn apply_scroll_key(
    handle: &ScrollTarget,
    orientation: ScrollOrientation,
    key: &str,
) -> bool {
    let offset = handle.offset();
    let max_offset = handle.max_offset();
    let bounds = handle.bounds();
    let amount_x = -f32::from(offset.x);
    let amount_y = -f32::from(offset.y);
    let scroll_x = matches!(
        orientation,
        ScrollOrientation::Horizontal | ScrollOrientation::Both
    );
    let scroll_y = matches!(
        orientation,
        ScrollOrientation::Vertical | ScrollOrientation::Both
    );
    let (new_x, new_y) = match key {
        "down" if scroll_y => (None, Some(amount_y + SCROLL_LINE_STEP)),
        "up" if scroll_y => (None, Some(amount_y - SCROLL_LINE_STEP)),
        "right" if scroll_x => (Some(amount_x + SCROLL_LINE_STEP), None),
        "left" if scroll_x => (Some(amount_x - SCROLL_LINE_STEP), None),
        "pagedown" if scroll_y => (None, Some(amount_y + f32::from(bounds.size.height))),
        "pageup" if scroll_y => (None, Some(amount_y - f32::from(bounds.size.height))),
        "pagedown" if scroll_x => (Some(amount_x + f32::from(bounds.size.width)), None),
        "pageup" if scroll_x => (Some(amount_x - f32::from(bounds.size.width)), None),
        "home" => (scroll_x.then_some(0.0), scroll_y.then_some(0.0)),
        "end" => (
            scroll_x.then_some(f32::from(max_offset.x)),
            scroll_y.then_some(f32::from(max_offset.y)),
        ),
        _ => return false,
    };
    set_scroll_amounts(handle, orientation, new_x, new_y)
}

#[derive(Clone)]
pub(super) enum ScrollTarget {
    Viewport(ScrollHandle),
    List(gpui::ListState),
}

impl ScrollTarget {
    fn bounds(&self) -> Bounds<Pixels> {
        match self {
            Self::Viewport(handle) => handle.bounds(),
            Self::List(list) => list.viewport_bounds(),
        }
    }
    fn max_offset(&self) -> Point<Pixels> {
        match self {
            Self::Viewport(handle) => handle.max_offset(),
            Self::List(list) => list.max_offset_for_scrollbar(),
        }
    }
    fn offset(&self) -> Point<Pixels> {
        match self {
            Self::Viewport(handle) => handle.offset(),
            Self::List(list) => list.scroll_px_offset_for_scrollbar(),
        }
    }
    fn set_offset(&self, offset: Point<Pixels>) {
        match self {
            Self::Viewport(handle) => handle.set_offset(offset),
            Self::List(list) => list.set_offset_from_scrollbar(offset),
        }
    }
    fn end_drag(&self) {
        if let Self::List(list) = self {
            list.scrollbar_drag_ended();
        }
    }
}

/// A draggable scrollbar bound to a scroll viewport or virtual list.
pub struct Scrollbar {
    pub(super) id: ElementId,
    pub(super) theme: Option<Theme>,
    pub(super) orientation: ScrollOrientation,
    pub(super) handle: ScrollTarget,
    pub(super) thickness: Option<Pixels>,
    pub(super) track_color: Option<Hsla>,
    pub(super) thumb_color: Option<Hsla>,
    pub(super) min_thumb: Pixels,
    pub(super) visibility: ScrollbarVisibility,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) tab_focus: bool,
    pub(super) accessibility: crate::accessibility::AccessibilityInfo,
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
        Self::new(
            id,
            ScrollTarget::Viewport(handle),
            ScrollOrientation::Vertical,
        )
    }

    /// Bind to a fixed-height virtual list using its public scroll handle.
    #[must_use]
    pub fn vertical_uniform(
        id: impl Into<ElementId>,
        list: &gpui::UniformListScrollHandle,
    ) -> Scrollbar {
        Self::vertical(id, list.0.borrow().base_handle.clone())
    }

    /// Bind to the same state as a variable-height list.
    #[must_use]
    pub fn vertical_list(id: impl Into<ElementId>, list: gpui::ListState) -> Scrollbar {
        Self::new(id, ScrollTarget::List(list), ScrollOrientation::Vertical)
    }

    /// Horizontal scrollbar for `handle`.
    #[must_use]
    pub fn horizontal(id: impl Into<ElementId>, handle: ScrollHandle) -> Scrollbar {
        Self::new(
            id,
            ScrollTarget::Viewport(handle),
            ScrollOrientation::Horizontal,
        )
    }

    fn new(
        id: impl Into<ElementId>,
        handle: ScrollTarget,
        orientation: ScrollOrientation,
    ) -> Scrollbar {
        Scrollbar {
            id: id.into(),
            theme: None,
            orientation,
            handle,
            thickness: None,
            track_color: None,
            thumb_color: None,
            min_thumb: px(24.0),
            visibility: ScrollbarVisibility::Always,
            focus_handle: None,
            tab_focus: false,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Scrollbar,
            ),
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

    /// Focus handle: makes the standalone scrollbar a tab stop
    /// whose arrow/Page/Home/End keys scroll the bound handle
    /// (per orientation), and enables the semantic `Focus`
    /// action. Without a handle, opt in with [`Scrollbar::tab_focus`]
    /// instead (internal id-derived handle; keyboard works, but
    /// semantic `Focus`/focus-visible need an explicit handle).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Scrollbar {
        self.focus_handle = Some(handle);
        self
    }

    /// Opt-in tab focus without a caller-supplied handle: GPUI
    /// derives and persists an internal focus handle from this
    /// scrollbar's element id (`.focusable()`), so the bar joins
    /// the tab order and arrow/Page/Home/End keys scroll the
    /// bound handle. Default `false` (mouse/drag only, exactly as
    /// before — internal `ScrollArea` bars never opt in).
    #[must_use]
    pub fn tab_focus(mut self, focus: bool) -> Scrollbar {
        self.tab_focus = focus;
        self
    }

    /// Accessibility semantics. The standalone scrollbar registers
    /// a `Scrollbar`-role node (the existing
    /// [`SemanticRole::Scrollbar`](crate::accessibility::SemanticRole::Scrollbar),
    /// UIA ScrollBar) with live scroll amounts/range value, and a
    /// semantic handler for `ScrollTo`, `SetValue` (percent),
    /// `Increment` and `Decrement` (line step on the primary axis).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Scrollbar {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (default: `"Vertical scrollbar"` /
    /// `"Horizontal scrollbar"` by orientation).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Scrollbar {
        self.accessibility.name = Some(label.into());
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
        if let Some(tab_focus) = config.tab_focus {
            self.tab_focus = tab_focus;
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
    grab: Option<f32>,
    pub(super) last_offset: Point<Pixels>,
    pub(super) last_activity: std::time::Instant,
    pub(super) last_max_offset: Size<Pixels>,
    pub(super) last_painted_bounds: Bounds<Pixels>,
}

impl ScrollbarRuntime {
    fn new() -> ScrollbarRuntime {
        ScrollbarRuntime {
            grab: None,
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
    pub(super) handle: ScrollTarget,
    pub(super) theme: Theme,
    pub(super) thickness: Pixels,
    pub(super) track_color: Option<Hsla>,
    pub(super) thumb_color: Option<Hsla>,
    pub(super) min_thumb: Pixels,
    pub(super) visibility: ScrollbarVisibility,
    pub(super) bounds_sink: Rc<std::cell::RefCell<Option<Bounds<Pixels>>>>,
    pub(super) runtime: Rc<std::cell::RefCell<ScrollbarRuntime>>,
}

impl GpuiElement for ScrollbarPaint {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some("scrollbar-track".into())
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
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        if let Some(id) = id {
            window.with_element_state(
                id,
                |previous: Option<Rc<std::cell::RefCell<ScrollbarRuntime>>>, _| {
                    if let Some(previous) = previous
                        && !Rc::ptr_eq(&previous, &self.runtime)
                    {
                        self.runtime.swap(&previous);
                    }
                    ((), self.runtime.clone())
                },
            );
        }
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
        let extent_changed = gpui::Size::from(max_offset) != runtime.last_max_offset
            || bounds.size != runtime.last_painted_bounds.size;
        if extent_changed {
            runtime.last_max_offset = max_offset.into();
            runtime.last_painted_bounds = bounds;
        }
        let vertical = self.orientation != ScrollOrientation::Horizontal;
        let max_amount = if vertical {
            f32::from(max_offset.y)
        } else {
            f32::from(max_offset.x)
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
                f32::from(max_offset.y),
                f32::from(-offset.y),
            )
        } else {
            (
                f32::from(bounds.size.width),
                f32::from(viewport.size.width),
                f32::from(max_offset.x),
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
    type Element = AnyElement;

    #[allow(clippy::too_many_lines, clippy::cast_possible_truncation)] // paint + pointer/drag wiring in one pass; percent casts are clamped 0..=100 then scaled to a 0..=1 fraction
    fn into_element(self) -> AnyElement {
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
            .flex_none()
            .on_hover(|_, window, _| window.refresh())
            .cursor(gpui::CursorStyle::PointingHand);
        element = if vertical {
            element.w(thickness).h_full()
        } else {
            element.w_full().h(thickness)
        };
        // Keyboard focus (opt-in): an explicit handle wins; with
        // `.tab_focus(true)` GPUI derives/persists an internal
        // handle from this element's id. Keys drive the same
        // offset path as the drag (`set_scroll_amounts` via
        // `apply_scroll_key`), per orientation.
        let keyboard_focus = self.focus_handle.is_some() || self.tab_focus;
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() && a11y_info.should_register() {
            a11y_info.name = Some(gpui::SharedString::from(match self.orientation {
                ScrollOrientation::Horizontal => "Horizontal scrollbar",
                ScrollOrientation::Vertical | ScrollOrientation::Both => "Vertical scrollbar",
            }));
        }
        let a11y_focus_handle = self.focus_handle.clone();
        let semantic_scroll_handle = self.handle.clone();
        let semantic_orientation = self.orientation;
        if keyboard_focus {
            if let Some(focus_handle) = &self.focus_handle {
                element = element.track_focus(focus_handle).tab_stop(true);
            } else {
                element = element.focusable().tab_stop(true);
            }
            let key_handle = self.handle.clone();
            let key_orientation = self.orientation;
            element = element.on_key_down(move |event, window, _cx| {
                if apply_scroll_key(&key_handle, key_orientation, &event.keystroke.key) {
                    window.refresh();
                }
            });
        }
        let bounds_sink: Rc<std::cell::RefCell<Option<Bounds<Pixels>>>> =
            Rc::new(std::cell::RefCell::new(None));
        let runtime = Rc::new(std::cell::RefCell::new(ScrollbarRuntime::new()));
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
            runtime: runtime.clone(),
        });
        let handle = self.handle.clone();
        let apply_at = {
            let handle = handle.clone();
            move |pointer: Point<Pixels>, bounds: Bounds<Pixels>, pressed: bool| {
                let offset = handle.offset();
                let max = handle.max_offset();
                let viewport = handle.bounds();
                let (track, view, limit, current, along) = if vertical {
                    (
                        bounds.size.height,
                        viewport.size.height,
                        max.y,
                        -offset.y,
                        pointer.y - bounds.top(),
                    )
                } else {
                    (
                        bounds.size.width,
                        viewport.size.width,
                        max.x,
                        -offset.x,
                        pointer.x - bounds.left(),
                    )
                };
                let (start, len) = thumb_geometry(
                    track.into(),
                    view.into(),
                    limit.into(),
                    current.into(),
                    self.min_thumb.into(),
                );
                let travel = f32::from(track) - len;
                if travel <= 0.0 {
                    return;
                }
                let along = f32::from(along);
                if pressed {
                    runtime.borrow_mut().grab = Some(if (start..=start + len).contains(&along) {
                        along - start
                    } else {
                        len * 0.5
                    });
                }
                let Some(grip) = runtime.borrow().grab else {
                    return;
                };
                let amount = -limit * ((along - grip) / travel).clamp(0.0, 1.0);
                handle.set_offset(if vertical {
                    point(offset.x, amount)
                } else {
                    point(amount, offset.y)
                });
            }
        };
        let owner = format!("scrollbar:{:?}", self.id);
        let release = {
            let owner = owner.clone();
            let handle = handle.clone();
            move |_: &gpui::MouseUpEvent, window: &mut Window, _: &mut App| {
                if crate::pointer_capture::release(window, &owner) {
                    handle.end_drag();
                    window.refresh();
                }
            }
        };
        let down_owner = owner.clone();
        let apply_down = apply_at.clone();
        if self.visibility != ScrollbarVisibility::Hidden {
            element = element
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, _| {
                        let Some(bounds) = *bounds_sink.borrow() else {
                            return;
                        };
                        let lost = handle.clone();
                        if !crate::pointer_capture::acquire(
                            window,
                            down_owner.clone(),
                            move |_, _| lost.end_drag(),
                        ) {
                            return;
                        }
                        if let ScrollTarget::List(list) = &handle {
                            list.scrollbar_drag_started();
                        }
                        apply_down(event.position, bounds, true);
                        window.refresh();
                    },
                )
                .on_drag(ScrollbarDrag, |_, _, _, cx| cx.new(|_| ScrollbarDragGhost))
                .on_drag_move::<ScrollbarDrag>(move |event, window, _| {
                    if crate::pointer_capture::is_owner(window, &owner) {
                        apply_at(event.event.position, event.bounds, false);
                        window.refresh();
                    }
                })
                .on_mouse_up(MouseButton::Left, release.clone())
                .on_mouse_up_out(MouseButton::Left, release);
        }
        let element: AnyElement = element.into_any_element();
        // Accessibility: `Scrollbar`-role node with live scroll
        // amounts + range value (percent of the primary axis),
        // and a semantic handler (`ScrollTo`, `SetValue` percent,
        // `Increment`/`Decrement` line step) driving the same
        // offset path as drag/keyboard. Skipped entirely for
        // hidden/decorative info, like `wrap_accessible`.
        if !a11y_info.should_register() && a11y_info.focus_visible_style.is_none() {
            return element;
        }
        let dynamic_handle = semantic_scroll_handle.clone();
        let dynamic_orientation = semantic_orientation;
        crate::accessibility::AccessibleElement::with_dynamic(
            element,
            a11y_info,
            a11y_focus_handle,
            move |info, _window, _cx| {
                let offset = dynamic_handle.offset();
                let max_offset = dynamic_handle.max_offset();
                let viewport = dynamic_handle.bounds();
                let amount_x = -f32::from(offset.x);
                let amount_y = -f32::from(offset.y);
                let max_x = f32::from(max_offset.x);
                let max_y = f32::from(max_offset.y);
                info.scroll_offset_x = Some(f64::from(amount_x));
                info.scroll_offset_y = Some(f64::from(amount_y));
                info.scroll_viewport_width = Some(f64::from(f32::from(viewport.size.width)));
                info.scroll_viewport_height = Some(f64::from(f32::from(viewport.size.height)));
                info.scroll_content_width =
                    Some(f64::from(f32::from(viewport.size.width)) + f64::from(max_x));
                info.scroll_content_height =
                    Some(f64::from(f32::from(viewport.size.height)) + f64::from(max_y));
                // Range value: percent along the primary axis
                // (vertical unless horizontal-only; `Both` uses
                // the vertical axis, matching `apply_scroll_key`).
                let (amount, max) = if dynamic_orientation == ScrollOrientation::Horizontal {
                    (amount_x, max_x)
                } else {
                    (amount_y, max_y)
                };
                info.value_min = Some(0.0);
                info.value_max = Some(100.0);
                info.value_now = Some(if max > 0.0 {
                    f64::from((amount / max).clamp(0.0, 1.0) * 100.0)
                } else {
                    0.0
                });
            },
        )
        .semantic_action(move |action, _bounds, _window, _cx| {
            use crate::semantic_actions::{ActionError, SemanticAction};
            let handle = &semantic_scroll_handle;
            let orientation = semantic_orientation;
            let offset = handle.offset();
            let max_offset = handle.max_offset();
            let primary_horizontal = orientation == ScrollOrientation::Horizontal;
            match action {
                SemanticAction::Increment => {
                    let amount_x = -f32::from(offset.x);
                    let amount_y = -f32::from(offset.y);
                    if primary_horizontal {
                        set_scroll_amounts(
                            handle,
                            orientation,
                            Some(amount_x + SCROLL_LINE_STEP),
                            None,
                        );
                    } else {
                        set_scroll_amounts(
                            handle,
                            orientation,
                            None,
                            Some(amount_y + SCROLL_LINE_STEP),
                        );
                    }
                    Ok(())
                }
                SemanticAction::Decrement => {
                    let amount_x = -f32::from(offset.x);
                    let amount_y = -f32::from(offset.y);
                    if primary_horizontal {
                        set_scroll_amounts(
                            handle,
                            orientation,
                            Some(amount_x - SCROLL_LINE_STEP),
                            None,
                        );
                    } else {
                        set_scroll_amounts(
                            handle,
                            orientation,
                            None,
                            Some(amount_y - SCROLL_LINE_STEP),
                        );
                    }
                    Ok(())
                }
                SemanticAction::SetValue(percent) => {
                    if !percent.is_finite() {
                        return Err(ActionError::InvalidValue);
                    }
                    let fraction = (percent.clamp(0.0, 100.0) / 100.0) as f32;
                    if primary_horizontal {
                        set_scroll_amounts(
                            handle,
                            orientation,
                            Some(fraction * f32::from(max_offset.x)),
                            None,
                        );
                    } else {
                        set_scroll_amounts(
                            handle,
                            orientation,
                            None,
                            Some(fraction * f32::from(max_offset.y)),
                        );
                    }
                    Ok(())
                }
                SemanticAction::ScrollTo {
                    horizontal_percent,
                    vertical_percent,
                } => {
                    let amount_x = horizontal_percent.map(|percent| {
                        ((percent.clamp(0.0, 100.0) / 100.0) as f32) * f32::from(max_offset.x)
                    });
                    let amount_y = vertical_percent.map(|percent| {
                        ((percent.clamp(0.0, 100.0) / 100.0) as f32) * f32::from(max_offset.y)
                    });
                    if amount_x.is_none() && amount_y.is_none() {
                        return Err(ActionError::InvalidValue);
                    }
                    set_scroll_amounts(handle, orientation, amount_x, amount_y);
                    Ok(())
                }
                _ => Err(ActionError::Unsupported),
            }
        })
        .into_any_element()
    }
}
