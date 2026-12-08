//! easing (split from `mod.rs`; see the parent module docs).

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
use super::driver::*;
use super::playback::*;
use super::preference::*;
use super::presence::*;
use super::transition::*;
use super::*;

/// Easing curves. All evaluation is allocation-free; cubic-bezier
/// is solved numerically (bisection on the parametric curve, which
/// is stable for the required x-monotonic control points —
/// control x values outside [0, 1] are clamped at construction).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Easing {
    /// Constant speed.
    Linear,
    /// CSS `ease` = cubic-bezier(0.25, 0.1, 0.25, 1.0).
    Ease,
    /// Accelerating.
    EaseIn,
    /// Decelerating.
    EaseOut,
    /// Accelerate then decelerate.
    EaseInOut,
    /// Quadratic in.
    QuadIn,
    /// Quadratic out.
    QuadOut,
    /// Quadratic in-out.
    QuadInOut,
    /// Cubic in.
    CubicIn,
    /// Cubic out.
    CubicOut,
    /// Cubic in-out.
    CubicInOut,
    /// Quartic in.
    QuartIn,
    /// Quartic out.
    QuartOut,
    /// Quartic in-out.
    QuartInOut,
    /// Quintic in.
    QuintIn,
    /// Quintic out.
    QuintOut,
    /// Quintic in-out.
    QuintInOut,
    /// Sine in.
    SineIn,
    /// Sine out.
    SineOut,
    /// Sine in-out.
    SineInOut,
    /// Exponential in.
    ExpoIn,
    /// Exponential out.
    ExpoOut,
    /// Exponential in-out.
    ExpoInOut,
    /// Circular in.
    CircIn,
    /// Circular out.
    CircOut,
    /// Circular in-out.
    CircInOut,
    /// Back in (overshoot backward).
    BackIn,
    /// Back out (overshoot forward).
    BackOut,
    /// Back in-out.
    BackInOut,
    /// Elastic out decay.
    ElasticOut,
    /// Bounce out.
    BounceOut,
    /// Custom cubic-bezier control points (x clamped to [0, 1]).
    CubicBezier(f32, f32, f32, f32),
    /// Stepped progression: `n` steps.
    Steps(u32),
}

impl Easing {
    /// Standard curve (material-style emphasized): cubic-bezier(0.2, 0, 0, 1).
    pub const STANDARD: Easing = Easing::CubicBezier(0.2, 0.0, 0.0, 1.0);

    /// Custom cubic-bezier easing (x coordinates clamped to [0, 1]).
    #[must_use]
    pub const fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32) -> Easing {
        Easing::CubicBezier(clamp01(x1), y1, clamp01(x2), y2)
    }

    /// Stepped easing with `steps` steps (minimum 1).
    #[must_use]
    pub const fn steps(steps: u32) -> Easing {
        Easing::Steps(if steps == 0 { 1 } else { steps })
    }

    /// Linear.
    #[must_use]
    pub const fn linear() -> Easing {
        Easing::Linear
    }

    /// Ease.
    #[must_use]
    pub const fn ease() -> Easing {
        Easing::Ease
    }

    /// Ease-in.
    #[must_use]
    pub const fn ease_in() -> Easing {
        Easing::EaseIn
    }

    /// Ease-out.
    #[must_use]
    pub const fn ease_out() -> Easing {
        Easing::EaseOut
    }

    /// Ease-in-out.
    #[must_use]
    pub const fn ease_in_out() -> Easing {
        Easing::EaseInOut
    }

    /// Named easing by config name (`linear`, `ease-out`, `standard`, …).
    #[must_use]
    pub fn from_name(name: &str) -> Option<Easing> {
        Some(
            match name.trim().to_lowercase().replace('_', "-").as_str() {
                "linear" => Easing::Linear,
                "ease" => Easing::Ease,
                "ease-in" => Easing::EaseIn,
                "ease-out" => Easing::EaseOut,
                "ease-in-out" => Easing::EaseInOut,
                "standard" => Easing::STANDARD,
                "quad-in" => Easing::QuadIn,
                "quad-out" => Easing::QuadOut,
                "quad-in-out" => Easing::QuadInOut,
                "cubic-in" => Easing::CubicIn,
                "cubic-out" => Easing::CubicOut,
                "cubic-in-out" => Easing::CubicInOut,
                "quart-in" => Easing::QuartIn,
                "quart-out" => Easing::QuartOut,
                "quart-in-out" => Easing::QuartInOut,
                "quint-in" => Easing::QuintIn,
                "quint-out" => Easing::QuintOut,
                "quint-in-out" => Easing::QuintInOut,
                "sine-in" => Easing::SineIn,
                "sine-out" => Easing::SineOut,
                "sine-in-out" => Easing::SineInOut,
                "expo-in" => Easing::ExpoIn,
                "expo-out" => Easing::ExpoOut,
                "expo-in-out" => Easing::ExpoInOut,
                "circ-in" => Easing::CircIn,
                "circ-out" => Easing::CircOut,
                "circ-in-out" => Easing::CircInOut,
                "back-in" => Easing::BackIn,
                "back-out" => Easing::BackOut,
                "back-in-out" => Easing::BackInOut,
                "elastic-out" => Easing::ElasticOut,
                "bounce-out" => Easing::BounceOut,
                _ => return None,
            },
        )
    }

    /// Evaluate at normalized time `t` (clamped to [0, 1] first).
    /// Output may overshoot [0, 1] for back/elastic curves — that is
    /// the point of those curves; scalar consumers clamp as needed.
    #[must_use]
    pub fn eval(self, t: f32) -> f32 {
        let t = sanitize(t).clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::Ease => cubic_bezier_eval(0.25, 0.1, 0.25, 1.0, t),
            Easing::EaseIn => cubic_bezier_eval(0.42, 0.0, 1.0, 1.0, t),
            Easing::EaseOut => cubic_bezier_eval(0.0, 0.0, 0.58, 1.0, t),
            Easing::EaseInOut => cubic_bezier_eval(0.42, 0.0, 0.58, 1.0, t),
            Easing::QuadIn => t * t,
            Easing::QuadOut => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::QuadInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(2) / 2.0
                }
            }
            Easing::CubicIn => t.powi(3),
            Easing::CubicOut => 1.0 - (1.0 - t).powi(3),
            Easing::CubicInOut => {
                if t < 0.5 {
                    4.0 * t.powi(3)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) / 2.0
                }
            }
            Easing::QuartIn => t.powi(4),
            Easing::QuartOut => 1.0 - (1.0 - t).powi(4),
            Easing::QuartInOut => {
                if t < 0.5 {
                    8.0 * t.powi(4)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(4) / 2.0
                }
            }
            Easing::QuintIn => t.powi(5),
            Easing::QuintOut => 1.0 - (1.0 - t).powi(5),
            Easing::QuintInOut => {
                if t < 0.5 {
                    16.0 * t.powi(5)
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(5) / 2.0
                }
            }
            Easing::SineIn => 1.0 - (t * std::f32::consts::FRAC_PI_2).cos(),
            Easing::SineOut => (t * std::f32::consts::FRAC_PI_2).sin(),
            Easing::SineInOut => -((std::f32::consts::PI * t).cos() - 1.0) / 2.0,
            Easing::ExpoIn => {
                if t == 0.0 {
                    0.0
                } else {
                    2.0f32.powf(10.0 * t - 10.0)
                }
            }
            Easing::ExpoOut => {
                if t == 1.0 {
                    1.0
                } else {
                    1.0 - 2.0f32.powf(-10.0 * t)
                }
            }
            Easing::ExpoInOut => {
                if t == 0.0 {
                    0.0
                } else if t == 1.0 {
                    1.0
                } else if t < 0.5 {
                    2.0f32.powf(20.0 * t - 10.0) / 2.0
                } else {
                    (2.0 - 2.0f32.powf(-20.0 * t + 10.0)) / 2.0
                }
            }
            Easing::CircIn => 1.0 - (1.0 - t * t).sqrt(),
            Easing::CircOut => (1.0 - (t - 1.0) * (t - 1.0)).sqrt(),
            Easing::CircInOut => {
                if t < 0.5 {
                    (1.0 - (1.0 - 2.0 * t).powi(2)).sqrt() / 2.0
                } else {
                    ((1.0 - (2.0 * t - 2.0).powi(2)).sqrt() + 1.0) / 2.0
                }
            }
            Easing::BackIn => {
                const C1: f32 = 1.70158;
                const C3: f32 = C1 + 1.0;
                C3 * t * t * t - C1 * t * t
            }
            Easing::BackOut => {
                const C1: f32 = 1.70158;
                const C3: f32 = C1 + 1.0;
                1.0 + C3 * (t - 1.0).powi(3) + C1 * (t - 1.0).powi(2)
            }
            Easing::BackInOut => {
                const C1: f32 = 1.70158;
                const C2: f32 = C1 * 1.525;
                if t < 0.5 {
                    ((2.0 * t).powi(2) * ((C2 + 1.0) * 2.0 * t - C2)) / 2.0
                } else {
                    (((2.0 * t - 2.0).powi(2)) * ((C2 + 1.0) * (t * 2.0 - 2.0) + C2) + 2.0) / 2.0
                }
            }
            Easing::ElasticOut => {
                if t == 0.0 {
                    0.0
                } else if t == 1.0 {
                    1.0
                } else {
                    let c4 = (2.0 * std::f32::consts::PI) / 3.0;
                    2.0f32.powf(-10.0 * t) * (c4 * t).sin() + 1.0
                }
            }
            Easing::BounceOut => bounce_out(t),
            Easing::CubicBezier(x1, y1, x2, y2) => cubic_bezier_eval(x1, y1, x2, y2, t),
            Easing::Steps(steps) => {
                let steps = steps.max(1) as f32;
                if t >= 1.0 {
                    1.0
                } else {
                    (t * steps).floor() / steps
                }
            }
        }
    }
}

pub(super) fn bounce_out(t: f32) -> f32 {
    const N1: f32 = 7.5625;
    const D1: f32 = 2.75;
    if t < 1.0 / D1 {
        N1 * t * t
    } else if t < 2.0 / D1 {
        let t = t - 1.5 / D1;
        N1 * t * t + 0.75
    } else if t < 2.5 / D1 {
        let t = t - 2.25 / D1;
        N1 * t * t + 0.9375
    } else {
        let t = t - 2.625 / D1;
        N1 * t * t + 0.984375
    }
}

pub(super) const fn clamp01(value: f32) -> f32 {
    if value < 0.0 {
        0.0
    } else if value > 1.0 {
        1.0
    } else {
        value
    }
}

/// Replace non-finite values deterministically (render pipeline
/// must never see NaN/Infinity).
#[must_use]
pub fn sanitize(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else if value.is_infinite() {
        if value > 0.0 { 1.0 } else { 0.0 }
    } else {
        value
    }
}

pub(super) fn cubic_bezier_eval(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    // Solve x(u) = t for u in [0,1] by bisection (monotonic for
    // clamped x control points), then return y(u).
    let sample_x = |u: f32| {
        let v = 1.0 - u;
        3.0 * v * v * u * x1 + 3.0 * v * u * u * x2 + u * u * u
    };
    let sample_y = |u: f32| {
        let v = 1.0 - u;
        3.0 * v * v * u * y1 + 3.0 * v * u * u * y2 + u * u * u
    };
    let mut lo = 0.0f32;
    let mut hi = 1.0f32;
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if sample_x(mid) < t {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    sample_y((lo + hi) / 2.0)
}

/// Interpolation contract for animatable values.
pub trait Interpolate: Copy {
    /// Interpolate from `self` to `other` at `t` (0..1, may overshoot
    /// for back/elastic easings).
    fn interpolate(self, other: Self, t: f32) -> Self;
}

impl Interpolate for f32 {
    fn interpolate(self, other: f32, t: f32) -> f32 {
        let t = sanitize(t);
        sanitize(self + (other - self) * t)
    }
}

impl Interpolate for Pixels {
    fn interpolate(self, other: Pixels, t: f32) -> Pixels {
        px(f32::from(self).interpolate(f32::from(other), t))
    }
}

impl Interpolate for Hsla {
    /// OKLCH interpolation with shortest-path hue wrapping and
    /// premultiplied-style alpha handling (alpha lerped linearly;
    /// when either endpoint is fully transparent its chromatic
    /// components are borrowed from the other endpoint, the
    /// standard powerless-component rule). Result is gamut-mapped
    /// back to sRGB by the OKLCH→HSLA conversion.
    fn interpolate(self, other: Hsla, t: f32) -> Hsla {
        let t = sanitize(t);
        let from = Oklch::from(self);
        let to = Oklch::from(other);
        // Powerless hue: transparent endpoint borrows the other's hue/chroma.
        if self.a <= 0.0 && other.a > 0.0 {
            let fixed = Oklch {
                l: from.l,
                c: to.c,
                h: to.h,
                alpha: from.alpha,
            };
            return fixed.interpolate_color(to, t);
        }
        if other.a <= 0.0 && self.a > 0.0 {
            let fixed_to = Oklch {
                l: to.l,
                c: from.c,
                h: from.h,
                alpha: to.alpha,
            };
            return from.interpolate_color(fixed_to, t);
        }
        from.interpolate_color(to, t)
    }
}

pub(super) trait OklchInterpolate {
    fn interpolate_color(self, to: Oklch, t: f32) -> Hsla;
}

impl OklchInterpolate for Oklch {
    fn interpolate_color(self, to: Oklch, t: f32) -> Hsla {
        let mut dh = to.h - self.h;
        while dh > 180.0 {
            dh -= 360.0;
        }
        while dh < -180.0 {
            dh += 360.0;
        }
        let mixed = Oklch {
            l: self.l.interpolate(to.l, t),
            c: self.c.interpolate(to.c, t).max(0.0),
            h: (self.h + dh * sanitize(t)).rem_euclid(360.0),
            alpha: self.alpha.interpolate(to.alpha, t).clamp(0.0, 1.0),
        };
        Hsla::from(mixed)
    }
}

impl Interpolate for StyleColor {
    /// Same-kind colours interpolate (semantic roles only when
    /// equal — different roles are discrete); mixed kinds switch
    /// discretely at t = 0.5 (documented discrete behaviour).
    fn interpolate(self, other: StyleColor, t: f32) -> StyleColor {
        match (self, other) {
            (StyleColor::Custom(a), StyleColor::Custom(b)) => {
                StyleColor::Custom(a.interpolate(b, t))
            }
            (StyleColor::Palette(fa, sa), StyleColor::Palette(fb, sb)) => {
                let a: Hsla = fa.get(sa).into();
                let b: Hsla = fb.get(sb).into();
                StyleColor::Custom(a.interpolate(b, t))
            }
            (StyleColor::Semantic(a), StyleColor::Semantic(b)) if a == b => self,
            _ if sanitize(t) < 0.5 => self,
            _ => other,
        }
    }
}
