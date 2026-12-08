//! driver (split from `mod.rs`; see the parent module docs).

use crate::colors::Oklch;
use crate::style::{Style, StyleColor};
use gpui::{
    AnyElement, App, Bounds, Display, Div, Element, ElementId, FocusHandle, GlobalElementId, Hsla,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Position,
    Stateful, StatefulInteractiveElement, Style as GpuiStyle, Styled, Window, div, point, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::animated_view::*;
use super::animation::*;
use super::easing::*;
use super::playback::*;
use super::preference::*;
use super::presence::*;
use super::transition::*;
use super::*;

/// What starts an animation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AnimationTrigger {
    /// Runs once when the element first appears.
    #[default]
    Mount,
    /// Runs while hovered (reverses from current value on leave).
    Hover,
    /// Runs while focused (needs a focus handle).
    Focus,
    /// Runs while pressed.
    Active,
    /// Runs immediately and loops per config (programmatic handle shared).
    Always,
    /// Controlled exclusively through an [`AnimationHandle`].
    Programmatic,
}

/// Stagger ordering.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StaggerOrder {
    /// First child first.
    #[default]
    Forward,
    /// Last child first.
    Reverse,
    /// Center child first, then outward.
    CenterOut,
}

/// Reusable stagger definition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StaggerConfig {
    /// Per-item delay step (ms).
    pub delay_ms: u64,
    /// Order items start in.
    pub order: StaggerOrder,
    /// Animation each item plays.
    pub animation: AnimationConfig,
}

impl StaggerConfig {
    /// New stagger definition.
    pub const fn new() -> StaggerConfig {
        StaggerConfig {
            delay_ms: 35,
            order: StaggerOrder::Forward,
            animation: AnimationConfig::new(),
        }
    }

    /// Per-item delay step (ms).
    #[must_use]
    pub const fn delay(mut self, ms: u64) -> StaggerConfig {
        self.delay_ms = ms;
        self
    }

    /// Start order.
    #[must_use]
    pub const fn order(mut self, order: StaggerOrder) -> StaggerConfig {
        self.order = order;
        self
    }

    /// Animation each item plays.
    #[must_use]
    pub const fn animation(mut self, animation: AnimationConfig) -> StaggerConfig {
        self.animation = animation;
        self
    }

    /// Delay offset (ms) for child `index` of `count`.
    #[must_use]
    pub fn delay_for(self, index: usize, count: usize) -> u64 {
        if count == 0 {
            return 0;
        }
        let rank = match self.order {
            StaggerOrder::Forward => index,
            StaggerOrder::Reverse => count - 1 - index,
            StaggerOrder::CenterOut => {
                let center = (count as f32 - 1.0) / 2.0;
                let dist = (index as f32 - center).abs();
                // Pairs equidistant from center start together, then outward.
                (dist * 2.0).ceil() as usize
            }
        };
        self.delay_ms.saturating_mul(rank as u64)
    }
}

impl Default for StaggerConfig {
    fn default() -> StaggerConfig {
        StaggerConfig::new()
    }
}

/// Interpolate two [`Style`] values under a [`Transition`].
///
/// Properties listed in the transition animate with their resolved
/// timing (per-property overrides included); properties *not*
/// listed jump straight to the `to` value — the same rule CSS
/// transitions use. Colour properties interpolate in OKLCH when
/// both endpoints are concrete/palette colours (see
/// [`Interpolate for StyleColor`]); semantic-role colours with
/// different roles switch discretely at the midpoint. Lengths
/// interpolate only when both endpoints use the same unit kind
/// (px with px, percent with percent). Non-animatable fields
/// (font family/weight, cursor, …) take the `to` value
/// immediately. With a spring set, every property follows the
/// same analytic spring progress (per-property duration/easing
/// overrides are ignored in spring mode).
#[must_use]
pub fn interpolate_style(
    from: Style,
    to: Style,
    transition: Transition,
    elapsed: Duration,
) -> Style {
    let progress = |property: Property| -> f32 {
        if !transition.allows(property) {
            return 1.0;
        }
        let (duration, delay, easing) = transition.timing_for(property);
        if let Some(spring) = transition.spring {
            let secs = elapsed.saturating_sub(delay).as_secs_f32();
            let (position, _) = spring.eval(0.0, 0.0, 1.0, secs);
            return position;
        }
        if duration.is_zero() {
            return 1.0;
        }
        let t = ((elapsed.as_secs_f32() - delay.as_secs_f32()) / duration.as_secs_f32())
            .clamp(0.0, 1.0);
        easing.eval(t)
    };
    let color =
        |property: Property, a: Option<StyleColor>, b: Option<StyleColor>| -> Option<StyleColor> {
            match (a, b) {
                (Some(x), Some(y)) if transition.allows(property) => {
                    Some(x.interpolate(y, progress(property)))
                }
                (Some(x), None) => Some(x),
                (_, Some(y)) => Some(y),
                (None, None) => None,
            }
        };
    let px_value = |property: Property, a: Option<Pixels>, b: Option<Pixels>| -> Option<Pixels> {
        match (a, b) {
            (Some(x), Some(y)) if transition.allows(property) => {
                Some(x.interpolate(y, progress(property)))
            }
            (Some(x), None) => Some(x),
            (_, Some(y)) => Some(y),
            (None, None) => None,
        }
    };
    let length = |property: Property,
                  a: Option<crate::style::StyleLength>,
                  b: Option<crate::style::StyleLength>|
     -> Option<crate::style::StyleLength> {
        use crate::style::StyleLength;
        match (a, b) {
            (Some(x), Some(y)) if transition.allows(property) => {
                let t = progress(property);
                Some(match (x, y) {
                    (StyleLength::Px(px_a), StyleLength::Px(px_b)) => {
                        StyleLength::Px(px_a.interpolate(px_b, t))
                    }
                    (StyleLength::Percent(f_a), StyleLength::Percent(f_b)) => {
                        StyleLength::Percent(f_a.interpolate(f_b, t))
                    }
                    _ if t < 0.5 => x,
                    _ => y,
                })
            }
            (Some(x), None) => Some(x),
            (_, Some(y)) => Some(y),
            (None, None) => None,
        }
    };
    let mut out = Style::new();
    out.background = color(Property::Background, from.background, to.background);
    out.foreground = color(Property::Foreground, from.foreground, to.foreground);
    out.border_color = color(Property::BorderColor, from.border_color, to.border_color);
    out.border_width = px_value(Property::BorderWidth, from.border_width, to.border_width);
    out.radius = px_value(Property::BorderRadius, from.radius, to.radius);
    out.padding = px_value(Property::Padding, from.padding, to.padding);
    out.margin = px_value(Property::Margin, from.margin, to.margin);
    out.gap = px_value(Property::Gap, from.gap, to.gap);
    out.font_size = px_value(Property::FontSize, from.font_size, to.font_size);
    out.width = length(Property::Width, from.width, to.width);
    out.height = length(Property::Height, from.height, to.height);
    out.opacity = match (from.opacity, to.opacity) {
        (Some(a), Some(b)) if transition.allows(Property::Opacity) => Some(
            a.interpolate(b, progress(Property::Opacity))
                .clamp(0.0, 1.0),
        ),
        (Some(a), None) => Some(a),
        (_, b) => b,
    };
    out.shadow = if progress(Property::Shadow) < 0.5 {
        from.shadow
    } else {
        to.shadow.or(from.shadow)
    };
    // Non-animatable fields switch to the target immediately.
    out.border_top = to.border_top.or(from.border_top);
    out.border_right = to.border_right.or(from.border_right);
    out.border_bottom = to.border_bottom.or(from.border_bottom);
    out.border_left = to.border_left.or(from.border_left);
    out.radius_tl = to.radius_tl.or(from.radius_tl);
    out.radius_tr = to.radius_tr.or(from.radius_tr);
    out.radius_br = to.radius_br.or(from.radius_br);
    out.radius_bl = to.radius_bl.or(from.radius_bl);
    out.padding_x = to.padding_x.or(from.padding_x);
    out.padding_y = to.padding_y.or(from.padding_y);
    out.padding_top = to.padding_top.or(from.padding_top);
    out.padding_right = to.padding_right.or(from.padding_right);
    out.padding_bottom = to.padding_bottom.or(from.padding_bottom);
    out.padding_left = to.padding_left.or(from.padding_left);
    out.margin_x = to.margin_x.or(from.margin_x);
    out.margin_y = to.margin_y.or(from.margin_y);
    out.margin_top = to.margin_top.or(from.margin_top);
    out.margin_right = to.margin_right.or(from.margin_right);
    out.margin_bottom = to.margin_bottom.or(from.margin_bottom);
    out.margin_left = to.margin_left.or(from.margin_left);
    out.row_gap = to.row_gap.or(from.row_gap);
    out.column_gap = to.column_gap.or(from.column_gap);
    out.min_width = to.min_width.or(from.min_width);
    out.min_height = to.min_height.or(from.min_height);
    out.max_width = to.max_width.or(from.max_width);
    out.max_height = to.max_height.or(from.max_height);
    out.aspect_ratio = to.aspect_ratio.or(from.aspect_ratio);
    out.font_family = to.font_family.or(from.font_family);
    out.font_weight = to.font_weight.or(from.font_weight);
    out.font_style = to.font_style.or(from.font_style);
    out.line_height = to.line_height.or(from.line_height);
    out.text_align = to.text_align.or(from.text_align);
    out.underline = to.underline.or(from.underline);
    out.strikethrough = to.strikethrough.or(from.strikethrough);
    out.overflow_x = to.overflow_x.or(from.overflow_x);
    out.overflow_y = to.overflow_y.or(from.overflow_y);
    out.cursor = to.cursor.or(from.cursor);
    out.visible = to.visible.or(from.visible);
    out
}

/// Stateful style-transition driver for entity-backed components:
/// holds `from`/`to` styles plus the start instant, samples the
/// interpolated style each frame, and retargets mid-flight without
/// a visual jump (the current interpolated style becomes the new
/// `from`). Plain value components rebuilt every frame have
/// nowhere to keep this state — those use [`MotionExt`] hover
/// scrubbing instead (see module docs).
#[derive(Clone, Debug)]
pub struct TransitionDriver {
    pub(super) from: Style,
    pub(super) to: Style,
    pub(super) transition: Transition,
    pub(super) started: Instant,
}

impl TransitionDriver {
    /// Start a transition from `from` to `to` now.
    #[must_use]
    pub fn new(from: Style, to: Style, transition: Transition) -> TransitionDriver {
        TransitionDriver {
            from,
            to,
            transition,
            started: Instant::now(),
        }
    }

    /// Start a transition at an explicit instant (deterministic
    /// sampling for owners that drive time themselves).
    #[must_use]
    pub fn at(
        from: Style,
        to: Style,
        transition: Transition,
        started: Instant,
    ) -> TransitionDriver {
        TransitionDriver {
            from,
            to,
            transition,
            started,
        }
    }

    /// Retarget mid-flight: the style interpolated at this instant
    /// becomes the new start, the clock restarts — no jump.
    pub fn retarget(&mut self, to: Style) {
        self.from = self.value_at(Instant::now());
        self.to = to;
        self.started = Instant::now();
    }

    /// The interpolated style at `now`.
    #[must_use]
    pub fn value_at(&self, now: Instant) -> Style {
        interpolate_style(
            self.from,
            self.to,
            self.transition,
            now.duration_since(self.started),
        )
    }

    /// Base-timing progress at `now` (0..1 clamp for timed
    /// transitions; spring position otherwise).
    #[must_use]
    pub fn progress_at(&self, now: Instant) -> f32 {
        let elapsed = now.duration_since(self.started);
        if let Some(spring) = self.transition.spring {
            let (position, _) = spring.eval(0.0, 0.0, 1.0, elapsed.as_secs_f32());
            return position;
        }
        let duration = Duration::from_millis(self.transition.duration_ms.max(1));
        let delay = Duration::from_millis(self.transition.delay_ms);
        ((elapsed.as_secs_f32() - delay.as_secs_f32()) / duration.as_secs_f32()).clamp(0.0, 1.0)
    }

    /// Whether the transition has settled at `now`.
    #[must_use]
    pub fn is_finished_at(&self, now: Instant) -> bool {
        let elapsed = now.duration_since(self.started);
        if let Some(spring) = self.transition.spring {
            let (position, velocity) = spring.eval(0.0, 0.0, 1.0, elapsed.as_secs_f32());
            return spring.is_at_rest(position, velocity, 1.0);
        }
        elapsed
            >= Duration::from_millis(self.transition.delay_ms)
                + Duration::from_millis(self.transition.duration_ms)
    }

    /// Target style this driver is heading to.
    #[must_use]
    pub fn target(&self) -> Style {
        self.to
    }
}

/// Window-scoped frame scheduler (Faz 9): coalesces per-element
/// `request_animation_frame` calls into at most one pending frame
/// request per window per tick. Elements that are running call
/// this from prepaint; idle windows schedule nothing.
pub(crate) fn request_frame_coalesced(window: &Window) {
    let id = window.window_handle().window_id();
    let should_request = FRAME_PENDING.with(|pending| pending.borrow_mut().insert(id));
    if should_request {
        window.request_animation_frame();
        window.on_next_frame(move |_window, _cx| {
            FRAME_PENDING.with(|pending| {
                pending.borrow_mut().remove(&id);
            });
        });
    }
}

thread_local! {
    static FRAME_PENDING: RefCell<std::collections::HashSet<gpui::WindowId>> =
        RefCell::new(std::collections::HashSet::new());
}
