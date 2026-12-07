//! Shared overlay positioning engine.
//!
//! Everything that floats above other content — tooltips today, and
//! popovers, dropdowns, selects, and context menus tomorrow — shares
//! one placement problem: given a trigger's real bounds, the floating
//! content's real size, and the window's usable area, pick a side and
//! a position that (a) never covers the trigger, (b) stays inside the
//! viewport when at all possible, and (c) degrades safely (shrink, or
//! hide) when the viewport cannot accommodate the content.
//!
//! This module is the pure-geometry core of that system. It knows
//! nothing about elements or painting; callers measure the trigger
//! and the content (GPUI element bounds), call [`compute_overlay`],
//! and paint the result at [`OverlayFrame::origin`] with
//! [`OverlayFrame::size`] as the size budget.
//!
//! # Modes
//!
//! - [`OverlayMode::Auto`] — adaptive: sides are tried in
//!   Top → Bottom → Right → Left order; the first side with enough
//!   room wins, otherwise the roomiest side is used (content shrinks
//!   to fit, or hides when there is no usable room at all).
//! - [`OverlayMode::Preferred`] — the requested placement first, then
//!   its opposite, then the remaining sides, subject to `auto_flip`.
//! - [`OverlayMode::Fixed`] — the requested placement only. The side
//!   and alignment never change; the content shrinks to the available
//!   space or hides. It is never flipped onto the trigger.
//! - [`OverlayMode::Custom`] — a manual placement: like `Preferred`
//!   but flipping/shifting stay off unless explicitly enabled, so
//!   caller-supplied offsets are honoured exactly. The hard safety
//!   rule still applies: a result intersecting the trigger is hidden.
//!
//! Auto-flip ([`OverlayConfig::auto_flip`]) and auto-shift
//! ([`OverlayConfig::auto_shift`], clamping the cross axis into the
//! viewport) are honoured in every mode that allows them.

use gpui::{Bounds, Pixels, Point, Size, point, px, size};
use std::time::Duration;

/// Default gap (logical px) between trigger and floating content.
pub const DEFAULT_OVERLAY_GAP: f32 = 8.0;
/// Default viewport padding (logical px) honoured when shifting.
pub const DEFAULT_OVERLAY_PADDING: f32 = 8.0;
/// Minimum main-axis size (logical px) for an overlay to be shown at
/// all; below this the overlay hides instead of crushing onto the
/// trigger.
pub const MIN_OVERLAY_SIZE: f32 = 16.0;

/// Which edge of the trigger an overlay sits on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OverlaySide {
    /// Above the trigger.
    Top,
    /// Below the trigger.
    Bottom,
    /// Left of the trigger.
    Left,
    /// Right of the trigger.
    Right,
}

impl OverlaySide {
    /// All sides.
    pub const ALL: [OverlaySide; 4] = [
        OverlaySide::Top,
        OverlaySide::Bottom,
        OverlaySide::Left,
        OverlaySide::Right,
    ];

    /// The side opposite this one (the flip target).
    #[must_use]
    pub const fn opposite(self) -> OverlaySide {
        match self {
            OverlaySide::Top => OverlaySide::Bottom,
            OverlaySide::Bottom => OverlaySide::Top,
            OverlaySide::Left => OverlaySide::Right,
            OverlaySide::Right => OverlaySide::Left,
        }
    }

    /// Whether this side's main axis is vertical (Top/Bottom).
    #[must_use]
    pub const fn is_vertical(self) -> bool {
        matches!(self, OverlaySide::Top | OverlaySide::Bottom)
    }
}

/// Alignment along the cross axis of a placement.
///
/// `Start` is the inline start (left for Top/Bottom, top for
/// Left/Right), `End` the inline end, `Center` the midpoint.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum OverlayAlignment {
    /// Aligned with the trigger's cross-axis start.
    Start,
    /// Centred on the trigger's cross-axis middle (default).
    #[default]
    Center,
    /// Aligned with the trigger's cross-axis end.
    End,
}

/// A placement: a side plus a cross-axis alignment (12 in total).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum OverlayPlacement {
    /// Above, centred.
    #[default]
    Top,
    /// Above, aligned to the trigger's start (left).
    TopStart,
    /// Above, aligned to the trigger's end (right).
    TopEnd,
    /// Below, centred.
    Bottom,
    /// Below, aligned to the trigger's start (left).
    BottomStart,
    /// Below, aligned to the trigger's end (right).
    BottomEnd,
    /// Left, centred.
    Left,
    /// Left, aligned to the trigger's start (top).
    LeftStart,
    /// Left, aligned to the trigger's end (bottom).
    LeftEnd,
    /// Right, centred.
    Right,
    /// Right, aligned to the trigger's start (top).
    RightStart,
    /// Right, aligned to the trigger's end (bottom).
    RightEnd,
}

impl OverlayPlacement {
    /// All twelve placements.
    pub const ALL: [OverlayPlacement; 12] = [
        OverlayPlacement::Top,
        OverlayPlacement::TopStart,
        OverlayPlacement::TopEnd,
        OverlayPlacement::Bottom,
        OverlayPlacement::BottomStart,
        OverlayPlacement::BottomEnd,
        OverlayPlacement::Left,
        OverlayPlacement::LeftStart,
        OverlayPlacement::LeftEnd,
        OverlayPlacement::Right,
        OverlayPlacement::RightStart,
        OverlayPlacement::RightEnd,
    ];

    /// The side of this placement.
    #[must_use]
    pub const fn side(self) -> OverlaySide {
        match self {
            OverlayPlacement::Top | OverlayPlacement::TopStart | OverlayPlacement::TopEnd => {
                OverlaySide::Top
            }
            OverlayPlacement::Bottom
            | OverlayPlacement::BottomStart
            | OverlayPlacement::BottomEnd => OverlaySide::Bottom,
            OverlayPlacement::Left | OverlayPlacement::LeftStart | OverlayPlacement::LeftEnd => {
                OverlaySide::Left
            }
            OverlayPlacement::Right | OverlayPlacement::RightStart | OverlayPlacement::RightEnd => {
                OverlaySide::Right
            }
        }
    }

    /// The cross-axis alignment of this placement.
    #[must_use]
    pub const fn alignment(self) -> OverlayAlignment {
        match self {
            OverlayPlacement::Top
            | OverlayPlacement::Bottom
            | OverlayPlacement::Left
            | OverlayPlacement::Right => OverlayAlignment::Center,
            OverlayPlacement::TopStart
            | OverlayPlacement::BottomStart
            | OverlayPlacement::LeftStart
            | OverlayPlacement::RightStart => OverlayAlignment::Start,
            OverlayPlacement::TopEnd
            | OverlayPlacement::BottomEnd
            | OverlayPlacement::LeftEnd
            | OverlayPlacement::RightEnd => OverlayAlignment::End,
        }
    }

    /// Placement for a side/alignment pair.
    #[must_use]
    pub const fn from_side_alignment(side: OverlaySide, alignment: OverlayAlignment) -> Self {
        match (side, alignment) {
            (OverlaySide::Top, OverlayAlignment::Start) => OverlayPlacement::TopStart,
            (OverlaySide::Top, OverlayAlignment::End) => OverlayPlacement::TopEnd,
            (OverlaySide::Top, OverlayAlignment::Center) => OverlayPlacement::Top,
            (OverlaySide::Bottom, OverlayAlignment::Start) => OverlayPlacement::BottomStart,
            (OverlaySide::Bottom, OverlayAlignment::End) => OverlayPlacement::BottomEnd,
            (OverlaySide::Bottom, OverlayAlignment::Center) => OverlayPlacement::Bottom,
            (OverlaySide::Left, OverlayAlignment::Start) => OverlayPlacement::LeftStart,
            (OverlaySide::Left, OverlayAlignment::End) => OverlayPlacement::LeftEnd,
            (OverlaySide::Left, OverlayAlignment::Center) => OverlayPlacement::Left,
            (OverlaySide::Right, OverlayAlignment::Start) => OverlayPlacement::RightStart,
            (OverlaySide::Right, OverlayAlignment::End) => OverlayPlacement::RightEnd,
            (OverlaySide::Right, OverlayAlignment::Center) => OverlayPlacement::Right,
        }
    }

    /// The flipped placement: opposite side, same alignment.
    #[must_use]
    pub const fn opposite(self) -> OverlayPlacement {
        OverlayPlacement::from_side_alignment(self.side().opposite(), self.alignment())
    }
}

/// How an overlay chooses its placement.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum OverlayMode {
    /// Adaptive auto placement (the default): pick by available space.
    #[default]
    Auto,
    /// Prefer a placement; flipping/shifting may move it.
    Preferred(OverlayPlacement),
    /// Hard placement: the requested placement never changes.
    Fixed(OverlayPlacement),
    /// Manual placement with caller offsets honoured exactly;
    /// flipping/shifting only when explicitly enabled.
    Custom(OverlayPlacement),
}

impl OverlayMode {
    /// The requested placement, if this mode has one (`Auto` has none).
    #[must_use]
    pub const fn placement(self) -> Option<OverlayPlacement> {
        match self {
            OverlayMode::Auto => None,
            OverlayMode::Preferred(placement)
            | OverlayMode::Fixed(placement)
            | OverlayMode::Custom(placement) => Some(placement),
        }
    }

    /// Whether this mode may ever switch sides.
    #[must_use]
    pub const fn allows_flip(self) -> bool {
        !matches!(self, OverlayMode::Fixed(_))
    }
}

/// Full placement configuration for an overlay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayConfig {
    /// Placement mode (default `Auto`).
    pub mode: OverlayMode,
    /// Gap in logical px between trigger and overlay (default 8).
    pub gap: Pixels,
    /// Viewport padding in logical px honoured when shifting (default 8).
    pub padding: Pixels,
    /// Extra offset applied after placement, in logical px.
    pub offset: Point<Pixels>,
    /// Allow switching to the opposite side when space is insufficient.
    pub auto_flip: bool,
    /// Clamp the cross axis into the viewport.
    pub auto_shift: bool,
    /// Delay before showing once the trigger becomes active
    /// (hovered or focused). Default zero (immediate).
    pub hover_delay: Duration,
    /// Delay before hiding once the trigger becomes inactive.
    /// Default zero (immediate).
    pub hide_delay: Duration,
}

impl OverlayConfig {
    /// The default configuration: adaptive Auto, 8px gap/padding,
    /// no offset, flip and shift enabled.
    pub const DEFAULT: OverlayConfig = OverlayConfig {
        mode: OverlayMode::Auto,
        gap: px(DEFAULT_OVERLAY_GAP),
        padding: px(DEFAULT_OVERLAY_PADDING),
        offset: point(px(0.0), px(0.0)),
        auto_flip: true,
        auto_shift: true,
        hover_delay: Duration::ZERO,
        hide_delay: Duration::ZERO,
    };

    /// New default configuration.
    #[must_use]
    pub const fn new() -> OverlayConfig {
        OverlayConfig::DEFAULT
    }

    /// Adaptive auto placement.
    #[must_use]
    pub const fn auto(mut self) -> OverlayConfig {
        self.mode = OverlayMode::Auto;
        self
    }

    /// Prefer `placement` (flipping/shifting still allowed).
    #[must_use]
    pub const fn preferred(mut self, placement: OverlayPlacement) -> OverlayConfig {
        self.mode = OverlayMode::Preferred(placement);
        self
    }

    /// Shortcut for [`OverlayConfig::preferred`].
    #[must_use]
    pub const fn placement(self, placement: OverlayPlacement) -> OverlayConfig {
        self.preferred(placement)
    }

    /// Fixed placement: never changes side or alignment.
    #[must_use]
    pub const fn fixed(mut self, placement: OverlayPlacement) -> OverlayConfig {
        self.mode = OverlayMode::Fixed(placement);
        self
    }

    /// Custom (manual) placement: flipping and shifting are switched
    /// off unless re-enabled, so offsets are honoured exactly.
    #[must_use]
    pub const fn custom(mut self, placement: OverlayPlacement) -> OverlayConfig {
        self.mode = OverlayMode::Custom(placement);
        self.auto_flip = false;
        self.auto_shift = false;
        self
    }

    /// Gap between trigger and overlay, in logical px.
    #[must_use]
    pub const fn gap(mut self, gap: Pixels) -> OverlayConfig {
        self.gap = gap;
        self
    }

    /// Gap from a raw logical-pixel value.
    #[must_use]
    pub const fn gap_px(mut self, gap: f32) -> OverlayConfig {
        self.gap = px(gap);
        self
    }

    /// Viewport padding honoured when shifting, in logical px.
    #[must_use]
    pub const fn padding(mut self, padding: Pixels) -> OverlayConfig {
        self.padding = padding;
        self
    }

    /// Extra offset applied after placement.
    #[must_use]
    pub const fn offset(mut self, offset: Point<Pixels>) -> OverlayConfig {
        self.offset = offset;
        self
    }

    /// Extra X/Y offset applied after placement.
    #[must_use]
    pub const fn offset_xy(mut self, x: Pixels, y: Pixels) -> OverlayConfig {
        self.offset = point(x, y);
        self
    }

    /// Enable/disable side flipping.
    #[must_use]
    pub const fn auto_flip(mut self, enabled: bool) -> OverlayConfig {
        self.auto_flip = enabled;
        self
    }

    /// Enable/disable cross-axis viewport clamping.
    #[must_use]
    pub const fn auto_shift(mut self, enabled: bool) -> OverlayConfig {
        self.auto_shift = enabled;
        self
    }

    /// Delay before showing once the trigger becomes active.
    #[must_use]
    pub const fn hover_delay(mut self, delay: Duration) -> OverlayConfig {
        self.hover_delay = delay;
        self
    }

    /// Delay before hiding once the trigger becomes inactive.
    #[must_use]
    pub const fn hide_delay(mut self, delay: Duration) -> OverlayConfig {
        self.hide_delay = delay;
        self
    }
}

impl Default for OverlayConfig {
    fn default() -> OverlayConfig {
        OverlayConfig::DEFAULT
    }
}

/// The result of [`compute_overlay`]: where to paint, how much room
/// the content has, which placement won, and whether to show at all.
///
/// When `visible` is false the caller must not paint the overlay
/// (insufficient room, or every candidate would cover the trigger).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OverlayFrame {
    /// Window-space origin of the overlay's top-left corner.
    pub origin: Point<Pixels>,
    /// Size budget for the content (may be smaller than requested
    /// when the overlay had to shrink to fit).
    pub size: Size<Pixels>,
    /// The placement that produced this frame.
    pub placement: OverlayPlacement,
    /// Whether the overlay may be painted.
    pub visible: bool,
}

impl OverlayFrame {
    /// The frame as bounds.
    #[must_use]
    pub fn bounds(self) -> Bounds<Pixels> {
        Bounds::new(self.origin, self.size)
    }

    /// A hidden, zero-size frame (nothing may be painted).
    pub const fn hidden() -> OverlayFrame {
        OverlayFrame {
            origin: point(px(0.0), px(0.0)),
            size: size(px(0.0), px(0.0)),
            placement: OverlayPlacement::Top,
            visible: false,
        }
    }
}

#[derive(Clone, Copy)]
struct Rect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

impl Rect {
    fn right(self) -> f32 {
        self.x + self.w
    }
    fn bottom(self) -> f32 {
        self.y + self.h
    }
    fn intersects(self, other: Rect) -> bool {
        self.x < other.right()
            && other.x < self.right()
            && self.y < other.bottom()
            && other.y < self.bottom()
    }
}

fn to_rect(bounds: Bounds<Pixels>) -> Rect {
    Rect {
        x: f32::from(bounds.origin.x),
        y: f32::from(bounds.origin.y),
        w: f32::from(bounds.size.width),
        h: f32::from(bounds.size.height),
    }
}

/// Available main-axis space (logical px) on `side`: the distance
/// from the viewport edge (minus `padding`) to the trigger edge,
/// minus `gap`. Negative when the trigger hugs a viewport edge.
#[must_use]
pub fn available_space(
    anchor: Bounds<Pixels>,
    viewport: Bounds<Pixels>,
    side: OverlaySide,
    gap: Pixels,
    padding: Pixels,
) -> f32 {
    let anchor = to_rect(anchor);
    let viewport = to_rect(viewport);
    let gap = f32::from(gap);
    let padding = f32::from(padding);
    match side {
        OverlaySide::Top => anchor.y - viewport.y - padding - gap,
        OverlaySide::Bottom => viewport.bottom() - anchor.bottom() - padding - gap,
        OverlaySide::Left => anchor.x - viewport.x - padding - gap,
        OverlaySide::Right => viewport.right() - anchor.right() - padding - gap,
    }
}

fn candidates(config: &OverlayConfig) -> [(OverlaySide, OverlayAlignment); 4] {
    let center = OverlayAlignment::Center;
    match config.mode {
        OverlayMode::Auto => {
            if config.auto_flip {
                [
                    (OverlaySide::Top, center),
                    (OverlaySide::Bottom, center),
                    (OverlaySide::Right, center),
                    (OverlaySide::Left, center),
                ]
            } else {
                [
                    (OverlaySide::Top, center),
                    (OverlaySide::Top, center),
                    (OverlaySide::Top, center),
                    (OverlaySide::Top, center),
                ]
            }
        }
        OverlayMode::Preferred(placement) | OverlayMode::Custom(placement) => {
            let first = (placement.side(), placement.alignment());
            if config.auto_flip {
                let flipped = (placement.side().opposite(), placement.alignment());
                let rest: Vec<(OverlaySide, OverlayAlignment)> = OverlaySide::ALL
                    .iter()
                    .copied()
                    .filter(|side| *side != first.0 && *side != flipped.0)
                    .map(|side| (side, center))
                    .collect();
                let fallback = (OverlaySide::Top, center);
                [
                    first,
                    flipped,
                    rest.first().copied().unwrap_or(fallback),
                    rest.get(1).copied().unwrap_or(fallback),
                ]
            } else {
                [first, first, first, first]
            }
        }
        OverlayMode::Fixed(placement) => {
            let only = (placement.side(), placement.alignment());
            [only, only, only, only]
        }
    }
}

fn candidate_count(config: &OverlayConfig) -> usize {
    match config.mode {
        OverlayMode::Fixed(_) => 1,
        OverlayMode::Preferred(_) | OverlayMode::Custom(_) => {
            if config.auto_flip {
                4
            } else {
                1
            }
        }
        OverlayMode::Auto => {
            if config.auto_flip {
                4
            } else {
                1
            }
        }
    }
}

/// Compute where an overlay of `content` size should be painted for a
/// trigger at `anchor` inside `viewport`, under `config`.
///
/// Pure geometry: no GPUI window access, no allocation. Recompute on
/// every frame in which any input may have changed (scroll, resize,
/// DPI, trigger movement, content resize) — the result is cheap.
#[must_use]
pub fn compute_overlay(
    anchor: Bounds<Pixels>,
    content: Size<Pixels>,
    viewport: Bounds<Pixels>,
    config: &OverlayConfig,
) -> OverlayFrame {
    let anchor = to_rect(anchor);
    let viewport = to_rect(viewport);
    let content = Rect {
        x: 0.0,
        y: 0.0,
        w: f32::from(content.width),
        h: f32::from(content.height),
    };
    let gap = f32::from(config.gap);
    let padding = f32::from(config.padding);
    let offset_x = f32::from(config.offset.x);
    let offset_y = f32::from(config.offset.y);

    let hidden = |placement: OverlayPlacement| OverlayFrame {
        origin: point(px(anchor.x), px(anchor.y)),
        size: size(px(content.w), px(content.h)),
        placement,
        visible: false,
    };

    if anchor.w <= 0.0 || anchor.h <= 0.0 || content.w <= 0.0 || content.h <= 0.0 {
        return hidden(OverlayPlacement::Top);
    }

    let cands = candidates(config);
    let count = candidate_count(config);

    let available = |side: OverlaySide| -> f32 {
        match side {
            OverlaySide::Top => anchor.y - viewport.y - padding - gap,
            OverlaySide::Bottom => viewport.bottom() - anchor.bottom() - padding - gap,
            OverlaySide::Left => anchor.x - viewport.x - padding - gap,
            OverlaySide::Right => viewport.right() - anchor.right() - padding - gap,
        }
    };
    let needed = |side: OverlaySide| -> f32 {
        if side.is_vertical() {
            content.h
        } else {
            content.w
        }
    };

    // First candidate whose side has room; otherwise the roomiest.
    let mut chosen = cands[0];
    let mut chosen_available = available(chosen.0);
    for &(side, alignment) in &cands[..count] {
        let avail = available(side);
        if avail >= needed(side) {
            chosen = (side, alignment);
            chosen_available = avail;
            break;
        }
        if avail > chosen_available {
            chosen = (side, alignment);
            chosen_available = avail;
        }
    }
    let placement = OverlayPlacement::from_side_alignment(chosen.0, chosen.1);

    if chosen_available < MIN_OVERLAY_SIZE {
        return hidden(placement);
    }

    // Size budget: shrink the main axis to the available room, and
    // the cross axis to the viewport (minus padding on both ends).
    let (main_size, cross_size) = match chosen.0 {
        OverlaySide::Top | OverlaySide::Bottom => (
            content.h.min(chosen_available),
            content.w.min((viewport.w - padding * 2.0).max(0.0)),
        ),
        OverlaySide::Left | OverlaySide::Right => (
            content.w.min(chosen_available),
            content.h.min((viewport.h - padding * 2.0).max(0.0)),
        ),
    };
    if main_size < MIN_OVERLAY_SIZE || cross_size <= 0.0 {
        return hidden(placement);
    }
    let (width, height) = match chosen.0 {
        OverlaySide::Top | OverlaySide::Bottom => (cross_size, main_size),
        OverlaySide::Left | OverlaySide::Right => (main_size, cross_size),
    };

    let center_cross = match chosen.0 {
        OverlaySide::Top | OverlaySide::Bottom => anchor.x + anchor.w / 2.0,
        OverlaySide::Left | OverlaySide::Right => anchor.y + anchor.h / 2.0,
    };
    let anchor_min_cross = match chosen.0 {
        OverlaySide::Top | OverlaySide::Bottom => anchor.x,
        OverlaySide::Left | OverlaySide::Right => anchor.y,
    };
    let anchor_max_cross = match chosen.0 {
        OverlaySide::Top | OverlaySide::Bottom => anchor.right(),
        OverlaySide::Left | OverlaySide::Right => anchor.bottom(),
    };
    let cross = match chosen.1 {
        OverlayAlignment::Start => anchor_min_cross,
        OverlayAlignment::Center => center_cross - cross_size / 2.0,
        OverlayAlignment::End => anchor_max_cross - cross_size,
    };
    // Caller offsets apply on both axes (before shifting).
    let (mut x, mut y) = match chosen.0 {
        OverlaySide::Top => (cross + offset_x, anchor.y - gap - height + offset_y),
        OverlaySide::Bottom => (cross + offset_x, anchor.bottom() + gap + offset_y),
        OverlaySide::Left => (anchor.x - gap - width + offset_x, cross + offset_y),
        OverlaySide::Right => (anchor.right() + gap + offset_x, cross + offset_y),
    };

    if config.auto_shift {
        match chosen.0 {
            OverlaySide::Top | OverlaySide::Bottom => {
                let min_x = viewport.x + padding;
                let max_x = viewport.right() - padding - width;
                if max_x >= min_x {
                    x = x.clamp(min_x, max_x);
                }
            }
            OverlaySide::Left | OverlaySide::Right => {
                let min_y = viewport.y + padding;
                let max_y = viewport.bottom() - padding - height;
                if max_y >= min_y {
                    y = y.clamp(min_y, max_y);
                }
            }
        }
    }

    let frame = Rect {
        x,
        y,
        w: width,
        h: height,
    };
    // Hard safety rule: never paint over the trigger. User offsets
    // (Custom mode) can push a bubble onto it — hide instead.
    if frame.intersects(anchor) {
        return hidden(placement);
    }

    OverlayFrame {
        origin: point(px(x), px(y)),
        size: size(px(width), px(height)),
        placement,
        visible: true,
    }
}
