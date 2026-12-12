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

use gpui::{Bounds, ElementId, Pixels, Point, Size, WindowId, point, px, size};
use std::cell::RefCell;
use std::collections::HashMap;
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

    /// Parse a placement name (`top`, `top-start`, `bottom-end`, …;
    /// underscores accepted; also accepts `auto` → `None` sentinel
    /// handled by callers via [`OverlayPlacement::from_name`] only
    /// for concrete placements).
    #[must_use]
    pub fn from_name(name: &str) -> Option<OverlayPlacement> {
        Some(
            match name.trim().to_lowercase().replace('_', "-").as_str() {
                "top" => OverlayPlacement::Top,
                "top-start" => OverlayPlacement::TopStart,
                "top-end" => OverlayPlacement::TopEnd,
                "bottom" => OverlayPlacement::Bottom,
                "bottom-start" => OverlayPlacement::BottomStart,
                "bottom-end" => OverlayPlacement::BottomEnd,
                "left" => OverlayPlacement::Left,
                "left-start" => OverlayPlacement::LeftStart,
                "left-end" => OverlayPlacement::LeftEnd,
                "right" => OverlayPlacement::Right,
                "right-start" => OverlayPlacement::RightStart,
                "right-end" => OverlayPlacement::RightEnd,
                _ => return None,
            },
        )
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
    #[must_use]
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
        OverlayMode::Preferred(_) | OverlayMode::Custom(_) | OverlayMode::Auto => {
            if config.auto_flip { 4 } else { 1 }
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
#[allow(clippy::too_many_lines)] // placement geometry computed in one pass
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

/// Global overlay defaults from `[overlays]` / `[overlays.defaults]`
/// TOML. Applied by overlay components when their own config still
/// carries the built-in defaults (explicit config wins).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OverlayDefaults {
    /// Viewport padding (logical px).
    pub padding: Option<f32>,
    /// Anchor gap (logical px).
    pub gap: Option<f32>,
    /// Preferred placement (applied when mode is `Auto`).
    pub placement: Option<OverlayPlacement>,
    /// Collision: allow side flipping.
    pub auto_flip: Option<bool>,
    /// Collision: allow cross-axis shifting.
    pub auto_shift: Option<bool>,
    /// Dismiss on Escape.
    pub dismiss_on_escape: Option<bool>,
}

impl OverlayDefaults {
    /// Apply to a component's overlay/dismiss configs (explicit
    /// non-default values win).
    pub fn apply(&self, config: &mut OverlayConfig, dismiss: &mut DismissConfig) {
        if let Some(padding) = self.padding
            && f32::from(config.padding) == DEFAULT_OVERLAY_PADDING
        {
            config.padding = px(padding);
        }
        if let Some(gap) = self.gap
            && f32::from(config.gap) == DEFAULT_OVERLAY_GAP
        {
            config.gap = px(gap);
        }
        if let Some(placement) = self.placement
            && config.mode == OverlayMode::Auto
        {
            config.mode = OverlayMode::Preferred(placement);
        }
        if let Some(flip) = self.auto_flip {
            config.auto_flip = flip;
        }
        if let Some(shift) = self.auto_shift {
            config.auto_shift = shift;
        }
        if let Some(escape) = self.dismiss_on_escape
            && dismiss.on_escape
        {
            dismiss.on_escape = escape;
        }
    }
}

/// Why an overlay closed (typed dismissal reasons).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DismissReason {
    /// Escape key.
    Escape,
    /// Pointer press outside the overlay (and its trigger).
    OutsideClick,
    /// Focus moved outside the overlay scope.
    FocusOutside,
    /// Anchor left the tree/viewport or became zero-size.
    AnchorGone,
    /// Scroll behaviour closed it.
    Scroll,
    /// Window deactivated.
    WindowDeactivated,
    /// Programmatic close (API/close button/action).
    Programmatic,
    /// Auto-close timeout elapsed.
    Timeout,
    /// A selection/action completed.
    ActionSelected,
    /// Trigger toggled it closed.
    TriggerToggle,
    /// Drag/swipe gesture dismissed it (edge panels).
    Swipe,
}

/// What happens to an anchored overlay when its anchor scrolls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ScrollBehavior {
    /// Recompute placement next frame (default).
    #[default]
    Reposition,
    /// Close when the anchor moves.
    Close,
    /// Keep the last computed frame.
    KeepOpen,
    /// Hide while the anchor is outside the viewport, re-show on return.
    HideWhenAnchorLeaves,
}

/// Dismissal behaviour for overlays (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent dismissal flags
pub struct DismissConfig {
    /// Close on Escape (topmost overlay only).
    pub on_escape: bool,
    /// Close on outside pointer press.
    pub on_outside_click: bool,
    /// Let the outside press continue to elements below (default false).
    pub propagate_outside_click: bool,
    /// Close when focus leaves the overlay scope.
    pub on_focus_outside: bool,
    /// Scroll behaviour.
    pub on_scroll: ScrollBehavior,
    /// Auto-close after this duration from open.
    pub timeout: Option<Duration>,
}

impl Default for DismissConfig {
    fn default() -> DismissConfig {
        DismissConfig::new()
    }
}

impl DismissConfig {
    /// Defaults: escape + outside-click on, no propagation, no
    /// focus-outside close, reposition on scroll, no timeout.
    #[must_use]
    pub const fn new() -> DismissConfig {
        DismissConfig {
            on_escape: true,
            on_outside_click: true,
            propagate_outside_click: false,
            on_focus_outside: false,
            on_scroll: ScrollBehavior::Reposition,
            timeout: None,
        }
    }

    /// Non-dismissable (modal-alert style): nothing closes it
    /// except programmatic/action paths.
    #[must_use]
    pub const fn strict() -> DismissConfig {
        DismissConfig {
            on_escape: false,
            on_outside_click: false,
            propagate_outside_click: false,
            on_focus_outside: false,
            on_scroll: ScrollBehavior::Reposition,
            timeout: None,
        }
    }

    /// Close on Escape.
    #[must_use]
    pub const fn on_escape(mut self, value: bool) -> DismissConfig {
        self.on_escape = value;
        self
    }

    /// Close on outside click.
    #[must_use]
    pub const fn on_outside_click(mut self, value: bool) -> DismissConfig {
        self.on_outside_click = value;
        self
    }

    /// Let outside clicks propagate to elements below.
    #[must_use]
    pub const fn propagate_outside_click(mut self, value: bool) -> DismissConfig {
        self.propagate_outside_click = value;
        self
    }

    /// Close on focus outside.
    #[must_use]
    pub const fn on_focus_outside(mut self, value: bool) -> DismissConfig {
        self.on_focus_outside = value;
        self
    }

    /// Scroll behaviour.
    #[must_use]
    pub const fn on_scroll(mut self, value: ScrollBehavior) -> DismissConfig {
        self.on_scroll = value;
        self
    }

    /// Auto-close timeout.
    #[must_use]
    pub const fn timeout(mut self, value: Option<Duration>) -> DismissConfig {
        self.timeout = value;
        self
    }
}

/// Category of an overlay in the stack (z-order/ownership rules
/// are derived per kind: modals block, menus nest, tooltips float).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum OverlayKind {
    /// Non-modal anchored surface (popover).
    #[default]
    Anchored,
    /// Dropdown/context menu.
    Menu,
    /// Hover card (interactive tooltip successor).
    HoverCard,
    /// Tooltip bubble.
    Tooltip,
    /// Modal dialog (blocks background interaction).
    ModalDialog,
    /// Modal alert dialog.
    AlertDialog,
    /// Edge drawer/sheet (modal or not by config).
    Drawer,
    /// Toast notification.
    Notification,
}

struct StackEntry {
    /// Stable identity: the layer's element path with GPUI's
    /// per-frame generated segments (`"plainui-generated"`
    /// positional counters, which shift whenever the tree shape
    /// changes) removed. Explicit ids and entity `View` segments
    /// are stable across renders, so two `Select("language")`
    /// controls under different stable parents (explicit ids or
    /// entity views) get distinct keys without any global manual
    /// id generation. When every segment is generated, the key
    /// falls back to the full path (previous behaviour).
    /// Reusable containers should carry a stable id or be entity
    /// views for full separation — the same rule GPUI element
    /// state already imposes.
    key: Vec<ElementId>,
    kind: OverlayKind,
    generation: u64,
}

fn is_generated_segment(id: &ElementId) -> bool {
    matches!(id, ElementId::NamedInteger(name, _) if name.as_ref() == "plainui-generated")
}

fn stack_key(path: &[ElementId]) -> Vec<ElementId> {
    let stable: Vec<ElementId> = path
        .iter()
        .filter(|segment| !is_generated_segment(segment))
        .cloned()
        .collect();
    if stable.is_empty() {
        path.to_vec()
    } else {
        stable
    }
}

thread_local! {
    static OVERLAY_STACK: RefCell<HashMap<WindowId, Vec<StackEntry>>> =
        RefCell::new(HashMap::new());
}

/// Push an overlay onto its window's stack (called on open
/// transition). Re-pushing the same identity is a no-op touch.
#[allow(clippy::needless_pass_by_value)] // pub(crate) call shape shared with the overlay layer, which hands over a freshly built path
pub(crate) fn stack_push(window_id: WindowId, path: Vec<ElementId>, kind: OverlayKind) {
    let generation = crate::lifecycle::current_generation();
    let key = stack_key(&path);
    OVERLAY_STACK.with(|stack| {
        let mut stack = stack.borrow_mut();
        let entries = stack.entry(window_id).or_default();
        if let Some(pos) = entries.iter().position(|e| e.key == key) {
            // Re-push moves the entry to the end: the most recently
            // opened/touched overlay is the topmost by definition,
            // even if stale entries from unmounted layers linger.
            let mut existing = entries.remove(pos);
            existing.generation = generation;
            existing.kind = kind;
            entries.push(existing);
        } else {
            entries.push(StackEntry {
                key,
                kind,
                generation,
            });
        }
    });
}

/// Touch an open overlay's stack entry (per-frame while visible).
pub(crate) fn stack_touch(window_id: WindowId, path: &[ElementId]) {
    let generation = crate::lifecycle::current_generation();
    let key = stack_key(path);
    OVERLAY_STACK.with(|stack| {
        if let Some(entries) = stack.borrow_mut().get_mut(&window_id)
            && let Some(entry) = entries.iter_mut().find(|e| e.key == key)
        {
            entry.generation = generation;
        }
    });
}

/// Remove the topmost overlay whose key ends with `key` (last
/// path segment). Used by owners that unmount a child overlay
/// (menus' submenu layers) whose own advance will never run
/// again to pop. Only the last match is removed, so identically
/// keyed overlays owned elsewhere keep their entries.
pub(crate) fn stack_pop_key(window_id: WindowId, key: &ElementId) {
    OVERLAY_STACK.with(|stack| {
        if let Some(entries) = stack.borrow_mut().get_mut(&window_id)
            && let Some(pos) = entries.iter().rposition(|e| e.key.last() == Some(key))
        {
            entries.remove(pos);
        }
    });
}

/// Register window-closed cleanup for the overlay stack (once
/// per window). Uses `App::on_window_closed` (a multi-observer
/// subscription list) — deliberately NOT
/// `Window::on_window_should_close`: the Windows backend stores
/// that callback in a single slot, so registering ours would
/// silently replace the host application's own close guard
/// (e.g. an unsaved-changes prompt), and vice versa. The
/// subscription is kept in the registry until the window actually
/// closes, then dropped, so closed windows leave no residue in
/// either registry.
pub(crate) fn ensure_window_close_cleanup(window: &gpui::Window, cx: &gpui::App) {
    thread_local! {
        static REGISTERED: RefCell<std::collections::HashMap<WindowId, gpui::Subscription>> =
            RefCell::new(std::collections::HashMap::new());
    }
    let window_id = window.window_handle().window_id();
    let fresh = REGISTERED.with(|map| !map.borrow().contains_key(&window_id));
    if fresh {
        let subscription = cx.on_window_closed(move |_app, closed_id| {
            if closed_id == window_id {
                stack_clear(window_id);
                crate::accessibility::clear_window(window_id);
                crate::pointer_capture::forget(window_id);
                crate::lifecycle::clear_window(window_id);
                crate::components::carousel::clear_window(window_id);
                crate::charts::clear_window(window_id);
                REGISTERED.with(|map| {
                    map.borrow_mut().remove(&window_id);
                });
            }
        });
        REGISTERED.with(|map| {
            map.borrow_mut().insert(window_id, subscription);
        });
    }
}

/// Remove an overlay from the stack (close transition
/// completed), cascading to entries activated after it: a layer
/// that closes unmounts its descendant overlays with it, and
/// their own advance may never run again to pop them (the
/// unmount-while-open leak). Truncation is safe here because
/// activation order means everything after the popped entry was
/// opened inside it.
pub(crate) fn stack_pop(window_id: WindowId, path: &[ElementId]) {
    let key = stack_key(path);
    OVERLAY_STACK.with(|stack| {
        if let Some(entries) = stack.borrow_mut().get_mut(&window_id)
            && let Some(pos) = entries.iter().position(|e| e.key == key)
        {
            entries.truncate(pos);
        }
    });
}

/// Whether `path` is the topmost overlay for its window.
///
/// Topmost = last by *activation* order (push/re-push position).
/// Render generation (`stack_touch`) deliberately does NOT
/// participate: GPUI skips prepaint for clean subtrees, so a live
/// child overlay may stop being touched while its parent keeps
/// redrawing — generation recency would then wrongly promote the
/// parent above the still-open child (e.g. Escape dismissing a
/// Dialog while its Select popup is open). Stale entries are *not*
/// handled by recency either: owners pop explicitly when a layer
/// closes (`stack_pop` at close-complete in the layer advance) or
/// when they unmount a child layer whose advance will never run
/// again (`stack_pop_key`, used for menu submenus). A layer that is
/// unmounted while open without going through its close transition
/// can leave one stale entry behind; it is bounded (push dedupes by
/// key) and removed on window close (`stack_clear`).
#[must_use]
pub(crate) fn stack_is_top(window_id: WindowId, path: &[ElementId]) -> bool {
    let key = stack_key(path);
    OVERLAY_STACK.with(|stack| {
        let stack = stack.borrow();
        let Some(entries) = stack.get(&window_id) else {
            return false;
        };
        entries.last().is_some_and(|top| top.key == key)
    })
}

/// Depth of a window's overlay stack (nested overlays count).
#[must_use]
pub fn stack_depth(window_id: WindowId) -> usize {
    OVERLAY_STACK.with(|stack| stack.borrow().get(&window_id).map_or(0, Vec::len))
}

/// Drop all stack state for a window (window-close cleanup).
pub fn stack_clear(window_id: WindowId) {
    OVERLAY_STACK.with(|stack| {
        stack.borrow_mut().remove(&window_id);
    });
}

/// Lifecycle sweep: drop entries whose overlays stopped rendering.
pub(crate) fn sweep_overlays(_generation: u64) {
    // Intentionally a no-op for the overlay stack. Entries are
    // removed by `stack_pop` when an overlay finishes closing.
    // Generation-based eviction is unsound here: GPUI skips
    // prepaint for clean subtrees across many frames, so a visible
    // layer's entry stops being touched while it is still open and
    // was evicted within 2 frames, permanently breaking
    // `stack_is_top` (outside-click/Escape dismissal). Retention is
    // bounded by distinct layer identities (push dedupes by key).
}
