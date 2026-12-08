//! Motion Engine: shared animation/transition/spring/keyframe
//! infrastructure for every PlainUI component.
//!
//! Architecture in one paragraph: animations are *data*
//! ([`AnimationConfig`], [`Transition`], [`SpringConfig`],
//! [`Keyframe`] — all `Copy` and const-constructible, shareable
//! across components and projects) plus a small *runtime* driven by
//! a custom element ([`AnimatedView`]) whose state lives in GPUI
//! element state keyed by its `GlobalElementId`. Time comes from
//! `std::time::Instant` (monotonic); progress is computed from
//! elapsed wall time, never frame counts, so 60/120/144 Hz and
//! slow frames all produce identical durations. Frames are only
//! requested (`Window::request_animation_frame` — `refresh()` is a
//! no-op while drawing in GPUI 0.2.2) while an animation is
//! actually running — idle components cost nothing.
//!
//! Capability truth (GPUI 0.2.2 public API): **opacity** and
//! **translation** (element-offset painting) are real;
//! **scale/rotation transforms are not** exposed by GPUI's public
//! element API, so `scale`/`rotate` animation targets are computed
//! and reported by [`AnimationHandle::progress`] but not rendered
//! (see `.dev/docs/RENDERING_CAPABILITIES.md`). Colour/length/style-property
//! transitions are real via interpolated `Style` application in
//! components (see [`TransitionDriver`]).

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

/// How much motion is allowed (reduced-motion policy).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum MotionPreference {
    /// Follow the system preference. On Windows this queries the
    /// native "show animations" setting (`SPI_GETCLIENTAREAANIMATION`);
    /// elsewhere GPUI 0.2.2 exposes no reduced-motion query, so
    /// `System` resolves to `Full` unless `PLAINUI_REDUCED_MOTION`
    /// is set in the environment (the env override wins everywhere).
    #[default]
    System,
    /// Full motion.
    Full,
    /// Reduced: large transforms and decorative looping stop;
    /// state changes become instant (or a short fade where the
    /// component implements one); functional indicators keep
    /// their meaning.
    Reduced,
    /// Motion disabled entirely (instant state changes).
    Disabled,
}

impl MotionPreference {
    /// Effective mode: `Full`, `Reduced`, or `Disabled` semantics.
    #[must_use]
    pub fn effective(self) -> MotionPreference {
        match self {
            MotionPreference::System => {
                if std::env::var_os("PLAINUI_REDUCED_MOTION").is_some() || native_reduced_motion() {
                    MotionPreference::Reduced
                } else {
                    MotionPreference::Full
                }
            }
            other => other,
        }
    }

    /// Whether animations should run at all.
    #[must_use]
    pub fn animations_enabled(self) -> bool {
        !matches!(self.effective(), MotionPreference::Disabled)
    }
}

/// Native reduced-motion query. GPUI 0.2.2 has no
/// `App::reduce_motion` (that is GPUI `main`-only), and adding the
/// `windows` crate as a direct dependency for one settings call
/// would breach the no-new-dependencies bar (ARCHITECTURE §5);
/// the narrow FFI below is the justified exception. On
/// non-Windows targets there is no query, so this returns
/// `false` and the environment fallback decides.
#[cfg(windows)]
#[allow(unsafe_code)] // justified above: single Win32 settings query
fn native_reduced_motion() -> bool {
    // SAFETY: `SystemParametersInfoW` with
    // SPI_GETCLIENTAREAANIMATION writes a BOOL to `pvParam`; the
    // pointer is valid for the call and the buffer outlives it.
    unsafe {
        let mut animations_enabled: i32 = 0;
        let ok = SystemParametersInfoW(
            4162, // SPI_GETCLIENTAREAANIMATION
            0,
            std::ptr::from_mut(&mut animations_enabled).cast::<std::ffi::c_void>(),
            0,
        );
        ok != 0 && animations_enabled == 0
    }
}

#[cfg(not(windows))]
fn native_reduced_motion() -> bool {
    false
}

#[cfg(windows)]
#[allow(unsafe_code)] // justified above: single Win32 settings query
unsafe extern "system" {
    fn SystemParametersInfoW(
        action: u32,
        param: u32,
        result: *mut std::ffi::c_void,
        flags: u32,
    ) -> i32;
}

/// Global motion defaults (from `plainui.toml` `[motion]` or code).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionConfig {
    /// Master switch.
    pub enabled: bool,
    /// Reduced-motion preference.
    pub preference: MotionPreference,
    /// Default transition/animation duration (ms).
    pub default_duration_ms: u64,
    /// Default easing.
    pub default_easing: Easing,
}

impl Default for MotionConfig {
    fn default() -> MotionConfig {
        MotionConfig {
            enabled: true,
            preference: MotionPreference::System,
            default_duration_ms: 200,
            default_easing: Easing::EaseOut,
        }
    }
}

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

fn bounce_out(t: f32) -> f32 {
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

const fn clamp01(value: f32) -> f32 {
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

fn cubic_bezier_eval(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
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

trait OklchInterpolate {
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

/// Animatable style properties.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Property {
    /// Background colour.
    Background,
    /// Foreground colour.
    Foreground,
    /// Border colour.
    BorderColor,
    /// Opacity.
    Opacity,
    /// Scale (capability-gated, see module docs).
    Scale,
    /// Translate X (logical px).
    TranslateX,
    /// Translate Y (logical px).
    TranslateY,
    /// Rotation (degrees, capability-gated).
    Rotate,
    /// Border radius.
    BorderRadius,
    /// Border width.
    BorderWidth,
    /// Padding.
    Padding,
    /// Margin.
    Margin,
    /// Gap.
    Gap,
    /// Width.
    Width,
    /// Height.
    Height,
    /// Font size.
    FontSize,
    /// Shadow.
    Shadow,
}

impl Property {
    /// Parse a TOML/config property name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Property> {
        Some(
            match name.trim().to_lowercase().replace('-', "_").as_str() {
                "background" | "bg" => Property::Background,
                "foreground" | "text_color" => Property::Foreground,
                "border_color" => Property::BorderColor,
                "opacity" => Property::Opacity,
                "scale" => Property::Scale,
                "translate_x" => Property::TranslateX,
                "translate_y" => Property::TranslateY,
                "rotate" => Property::Rotate,
                "border_radius" | "radius" => Property::BorderRadius,
                "border_width" => Property::BorderWidth,
                "padding" => Property::Padding,
                "margin" => Property::Margin,
                "gap" => Property::Gap,
                "width" => Property::Width,
                "height" => Property::Height,
                "font_size" => Property::FontSize,
                "shadow" => Property::Shadow,
                _ => return None,
            },
        )
    }
}

/// Per-property timing override inside a [`Transition`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PropertyTransition {
    /// Property this override applies to.
    pub property: Property,
    /// Duration override (ms).
    pub duration_ms: Option<u64>,
    /// Delay override (ms).
    pub delay_ms: Option<u64>,
    /// Easing override.
    pub easing: Option<Easing>,
}

impl PropertyTransition {
    /// New override for `property`.
    #[must_use]
    pub const fn new(property: Property) -> PropertyTransition {
        PropertyTransition {
            property,
            duration_ms: None,
            delay_ms: None,
            easing: None,
        }
    }

    /// Duration for this property (ms).
    #[must_use]
    pub const fn duration(mut self, ms: u64) -> PropertyTransition {
        self.duration_ms = Some(ms);
        self
    }

    /// Delay for this property (ms).
    #[must_use]
    pub const fn delay(mut self, ms: u64) -> PropertyTransition {
        self.delay_ms = Some(ms);
        self
    }

    /// Easing for this property.
    #[must_use]
    pub const fn easing(mut self, easing: Easing) -> PropertyTransition {
        self.easing = Some(easing);
        self
    }
}

/// A reusable transition definition (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transition {
    /// Base duration (ms).
    pub duration_ms: u64,
    /// Base delay (ms).
    pub delay_ms: u64,
    /// Base easing.
    pub easing: Easing,
    /// Optional spring physics (wins over duration/easing when set).
    pub spring: Option<SpringConfig>,
    /// Property filter (`None` = all animatable properties).
    pub properties: Option<&'static [Property]>,
    /// Per-property overrides (max 4, see builder).
    pub overrides: [Option<PropertyTransition>; 4],
}

impl Transition {
    /// Empty transition (200ms ease-out defaults are *not* implied;
    /// duration starts at 200ms to match `MotionConfig` default).
    pub const fn new() -> Transition {
        Transition {
            duration_ms: 200,
            delay_ms: 0,
            easing: Easing::EaseOut,
            spring: None,
            properties: None,
            overrides: [None, None, None, None],
        }
    }

    /// Duration in milliseconds.
    #[must_use]
    pub const fn duration(mut self, ms: u64) -> Transition {
        self.duration_ms = ms;
        self
    }

    /// Delay in milliseconds.
    #[must_use]
    pub const fn delay(mut self, ms: u64) -> Transition {
        self.delay_ms = ms;
        self
    }

    /// Easing curve.
    #[must_use]
    pub const fn easing(mut self, easing: Easing) -> Transition {
        self.easing = easing;
        self
    }

    /// Ease-out shorthand.
    #[must_use]
    pub const fn ease_out(self) -> Transition {
        self.easing(Easing::EaseOut)
    }

    /// Ease-in-out shorthand.
    #[must_use]
    pub const fn ease_in_out(self) -> Transition {
        self.easing(Easing::EaseInOut)
    }

    /// Spring physics instead of duration/easing.
    #[must_use]
    pub const fn spring(mut self, spring: SpringConfig) -> Transition {
        self.spring = Some(spring);
        self
    }

    /// Restrict animation to these properties.
    #[must_use]
    pub const fn properties(mut self, properties: &'static [Property]) -> Transition {
        self.properties = Some(properties);
        self
    }

    /// Add a per-property override (max 4; extras are ignored —
    /// use the base timing for the rest).
    #[must_use]
    pub const fn property(mut self, entry: PropertyTransition) -> Transition {
        let mut i = 0;
        while i < 4 {
            if self.overrides[i].is_none() {
                self.overrides[i] = Some(entry);
                break;
            }
            i += 1;
        }
        self
    }

    /// Whether `property` is animated by this transition.
    #[must_use]
    pub fn allows(self, property: Property) -> bool {
        match self.properties {
            Some(list) => list.contains(&property),
            None => true,
        }
    }

    /// Resolved (duration, delay, easing) for a property.
    #[must_use]
    pub fn timing_for(self, property: Property) -> (Duration, Duration, Easing) {
        let mut duration = self.duration_ms;
        let mut delay = self.delay_ms;
        let mut easing = self.easing;
        for entry in self.overrides.iter().flatten() {
            if entry.property == property {
                if let Some(d) = entry.duration_ms {
                    duration = d;
                }
                if let Some(d) = entry.delay_ms {
                    delay = d;
                }
                if let Some(e) = entry.easing {
                    easing = e;
                }
            }
        }
        (
            Duration::from_millis(duration),
            Duration::from_millis(delay),
            easing,
        )
    }
}

/// Physical spring parameters (mass/stiffness/damping). Analytic
/// solution per damping regime — no easing-curve fakery.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringConfig {
    /// Mass (kg-equivalent, > 0).
    pub mass: f32,
    /// Stiffness (N/m-equivalent, > 0).
    pub stiffness: f32,
    /// Damping coefficient (>= 0).
    pub damping: f32,
    /// Rest displacement threshold (position space).
    pub rest_displacement: f32,
    /// Rest speed threshold (position/second).
    pub rest_speed: f32,
}

impl SpringConfig {
    /// Custom spring.
    pub const fn new() -> SpringConfig {
        SpringConfig::SMOOTH
    }

    /// Gentle preset.
    pub const GENTLE: SpringConfig = SpringConfig {
        mass: 1.0,
        stiffness: 120.0,
        damping: 14.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };
    /// Smooth preset.
    pub const SMOOTH: SpringConfig = SpringConfig {
        mass: 1.0,
        stiffness: 180.0,
        damping: 20.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };
    /// Responsive preset.
    pub const RESPONSIVE: SpringConfig = SpringConfig {
        mass: 1.0,
        stiffness: 300.0,
        damping: 26.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };
    /// Bouncy preset (underdamped, overshoots).
    pub const BOUNCY: SpringConfig = SpringConfig {
        mass: 1.0,
        stiffness: 300.0,
        damping: 12.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };
    /// Stiff preset.
    pub const STIFF: SpringConfig = SpringConfig {
        mass: 1.0,
        stiffness: 500.0,
        damping: 32.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };
    /// Slow preset.
    pub const SLOW: SpringConfig = SpringConfig {
        mass: 1.2,
        stiffness: 90.0,
        damping: 16.0,
        rest_displacement: 0.001,
        rest_speed: 0.001,
    };

    /// Mass.
    #[must_use]
    pub const fn mass(mut self, value: f32) -> SpringConfig {
        self.mass = value;
        self
    }

    /// Stiffness.
    #[must_use]
    pub const fn stiffness(mut self, value: f32) -> SpringConfig {
        self.stiffness = value;
        self
    }

    /// Damping.
    #[must_use]
    pub const fn damping(mut self, value: f32) -> SpringConfig {
        self.damping = value;
        self
    }

    /// Rest displacement threshold.
    #[must_use]
    pub const fn rest_displacement(mut self, value: f32) -> SpringConfig {
        self.rest_displacement = value;
        self
    }

    /// Rest speed threshold.
    #[must_use]
    pub const fn rest_speed(mut self, value: f32) -> SpringConfig {
        self.rest_speed = value;
        self
    }

    /// Evaluate the analytic spring at elapsed `t` seconds.
    /// Returns `(position, velocity)` for a unit step from `from`
    /// (position) with `velocity` towards `to`.
    #[must_use]
    pub fn eval(self, from: f32, velocity: f32, to: f32, t: f32) -> (f32, f32) {
        let mass = sanitize(self.mass).max(0.0001);
        let stiffness = sanitize(self.stiffness).max(0.0001);
        let damping = sanitize(self.damping).max(0.0);
        let t = sanitize(t).max(0.0);
        let y0 = from - to;
        let w0 = (stiffness / mass).sqrt();
        let zeta = damping / (2.0 * (stiffness * mass).sqrt());
        let (y, dy) = if (zeta - 1.0).abs() < 1e-6 {
            // Critically damped.
            let e = (-w0 * t).exp();
            let y = (y0 + (velocity + w0 * y0) * t) * e;
            let dy = (velocity * e) - w0 * (y0 + (velocity + w0 * y0) * t) * e;
            (y, dy)
        } else if zeta < 1.0 {
            let wd = w0 * (1.0 - zeta * zeta).sqrt();
            let e = (-zeta * w0 * t).exp();
            let a = y0;
            let b = (velocity + zeta * w0 * y0) / wd;
            let y = e * (a * (wd * t).cos() + b * (wd * t).sin());
            let dy = e
                * ((b * wd - zeta * w0 * a) * (wd * t).cos()
                    - (a * wd + zeta * w0 * b) * (wd * t).sin());
            (y, dy)
        } else {
            let sq = (zeta * zeta - 1.0).sqrt();
            let r1 = -w0 * (zeta + sq);
            let r2 = -w0 * (zeta - sq);
            let a = (velocity - r2 * y0) / (r1 - r2);
            let b = y0 - a;
            let y = a * (r1 * t).exp() + b * (r2 * t).exp();
            let dy = a * r1 * (r1 * t).exp() + b * r2 * (r2 * t).exp();
            (y, dy)
        };
        (sanitize(to + y), sanitize(dy))
    }

    /// Whether a spring segment is at rest (within thresholds).
    #[must_use]
    pub fn is_at_rest(self, position: f32, velocity: f32, target: f32) -> bool {
        (position - target).abs() <= self.rest_displacement.max(0.0)
            && velocity.abs() <= self.rest_speed.max(0.0)
    }
}

/// Repeat behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimationRepeat {
    /// Play once.
    Once,
    /// Play `n` total times (n >= 1).
    Count(u32),
    /// Loop forever.
    Forever,
}

/// Playback direction per cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum AnimationDirection {
    /// Start to end every cycle.
    #[default]
    Normal,
    /// End to start every cycle.
    Reverse,
    /// Alternate direction each cycle.
    Alternate,
    /// Alternate starting reversed.
    AlternateReverse,
}

/// Fill behaviour outside the active interval.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum AnimationFillMode {
    /// No fill (base values outside).
    #[default]
    None,
    /// Hold final value after finishing.
    Forwards,
    /// Hold first value during delay.
    Backwards,
    /// Both.
    Both,
}

/// One keyframe: normalized offset + the properties it defines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyframe {
    /// Normalized offset in [0, 1].
    pub offset: f32,
    /// Opacity at this keyframe.
    pub opacity: Option<f32>,
    /// Scale at this keyframe (capability-gated, see module docs).
    pub scale: Option<f32>,
    /// Translate X (logical px).
    pub translate_x: Option<f32>,
    /// Translate Y (logical px).
    pub translate_y: Option<f32>,
    /// Rotation (degrees; capability-gated).
    pub rotate: Option<f32>,
    /// Easing for the segment ending at this keyframe.
    pub easing: Option<Easing>,
}

impl Keyframe {
    /// New keyframe at normalized `offset`.
    pub const fn new(offset: f32) -> Keyframe {
        Keyframe {
            offset,
            opacity: None,
            scale: None,
            translate_x: None,
            translate_y: None,
            rotate: None,
            easing: None,
        }
    }

    /// Opacity at this keyframe.
    #[must_use]
    pub const fn opacity(mut self, value: f32) -> Keyframe {
        self.opacity = Some(value);
        self
    }

    /// Scale at this keyframe.
    #[must_use]
    pub const fn scale(mut self, value: f32) -> Keyframe {
        self.scale = Some(value);
        self
    }

    /// Translate X (logical px) at this keyframe.
    #[must_use]
    pub const fn translate_x(mut self, value: f32) -> Keyframe {
        self.translate_x = Some(value);
        self
    }

    /// Translate Y (logical px) at this keyframe.
    #[must_use]
    pub const fn translate_y(mut self, value: f32) -> Keyframe {
        self.translate_y = Some(value);
        self
    }

    /// Rotation (degrees) at this keyframe.
    #[must_use]
    pub const fn rotate(mut self, degrees: f32) -> Keyframe {
        self.rotate = Some(degrees);
        self
    }

    /// Easing for the segment ending at this keyframe.
    #[must_use]
    pub const fn ease(mut self, easing: Easing) -> Keyframe {
        self.easing = Some(easing);
        self
    }
}

/// A sampled animation frame: resolved property values at a moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AnimSample {
    /// Opacity (None = untouched).
    pub opacity: Option<f32>,
    /// Scale (None = untouched; capability-gated at render).
    pub scale: Option<f32>,
    /// Translate X (logical px).
    pub translate_x: f32,
    /// Translate Y (logical px).
    pub translate_y: f32,
    /// Rotation degrees (capability-gated at render).
    pub rotate: f32,
    /// Overall eased progress 0..1 (for handles/reporting).
    pub progress: f32,
}

impl AnimSample {
    /// Identity sample (no visual change).
    pub const fn identity() -> AnimSample {
        AnimSample {
            opacity: None,
            scale: None,
            translate_x: 0.0,
            translate_y: 0.0,
            rotate: 0.0,
            progress: 0.0,
        }
    }
}

/// Scroll-linked motion mapping: converts a scroll amount
/// (logical px scrolled) inside `[range_start, range_end]` to a
/// clamped, eased progress in `[0, 1]`. Pure data — evaluated by
/// layout elements against the shared scroll registry, so no
/// extra animation loop or frames are produced when scrolling
/// is idle (reduced-motion: progress is forced to the end/final
/// state by [`ScrollMotion::progress`]'s caller policy — see
/// `MotionPreference`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollMotion {
    /// Scroll amount mapped to progress 0.
    pub range_start: f32,
    /// Scroll amount mapped to progress 1.
    pub range_end: f32,
    /// Easing applied to the raw progress.
    pub easing: Easing,
    /// Whether progress may exceed [0, 1] outside the range
    /// (unclamped extrapolation; default false = clamped).
    pub unclamped: bool,
}

impl Default for ScrollMotion {
    fn default() -> ScrollMotion {
        ScrollMotion {
            range_start: 0.0,
            range_end: 300.0,
            easing: Easing::Linear,
            unclamped: false,
        }
    }
}

impl ScrollMotion {
    /// New mapping over `[range_start, range_end]` (linear).
    #[must_use]
    pub const fn new(range_start: f32, range_end: f32) -> ScrollMotion {
        ScrollMotion {
            range_start,
            range_end,
            easing: Easing::Linear,
            unclamped: false,
        }
    }

    /// Easing override.
    #[must_use]
    pub const fn easing(mut self, easing: Easing) -> ScrollMotion {
        self.easing = easing;
        self
    }

    /// Allow extrapolation outside the range.
    #[must_use]
    pub const fn unclamped(mut self, value: bool) -> ScrollMotion {
        self.unclamped = value;
        self
    }

    /// Progress for a scroll `amount` (logical px scrolled ≥ 0).
    #[must_use]
    pub fn progress(self, amount: f32) -> f32 {
        let span = self.range_end - self.range_start;
        if span == 0.0 || !span.is_finite() {
            return if amount >= self.range_end { 1.0 } else { 0.0 };
        }
        let raw = (amount - self.range_start) / span;
        let raw = if self.unclamped {
            raw
        } else {
            raw.clamp(0.0, 1.0)
        };
        self.easing.eval(raw)
    }

    /// Map a scroll amount into `[from, to]` through this mapping.
    #[must_use]
    pub fn map(self, amount: f32, from: f32, to: f32) -> f32 {
        from + (to - from) * self.progress(amount)
    }
}

/// Reusable animation definition (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AnimationConfig {
    /// Duration of one cycle (ms).
    pub duration_ms: u64,
    /// Delay before the first cycle starts (ms).
    pub delay_ms: u64,
    /// Easing applied to overall progress (target mode) or as the
    /// per-segment default (keyframe mode).
    pub easing: Easing,
    /// Repeat behaviour.
    pub repeat: AnimationRepeat,
    /// Direction per cycle.
    pub direction: AnimationDirection,
    /// Fill behaviour outside the active interval.
    pub fill: AnimationFillMode,
    /// Optional spring physics (takes over duration/easing when set;
    /// keyframes still win when present).
    pub spring: Option<SpringConfig>,
    /// Keyframes (empty = target-value mode).
    pub keyframes: &'static [Keyframe],
    /// Playback speed multiplier.
    pub speed: f32,
    /// Target opacity (target mode).
    pub opacity: Option<f32>,
    /// Target scale (target mode; capability-gated at render).
    pub scale: Option<f32>,
    /// Target translate X, logical px (target mode).
    pub translate_x: Option<f32>,
    /// Target translate Y, logical px (target mode).
    pub translate_y: Option<f32>,
    /// Target rotation, degrees (target mode; capability-gated).
    pub rotate: Option<f32>,
    /// FLIP layout animation: when the element's layout bounds
    /// change between frames, animate transform from the previous
    /// bounds to the new ones (paint-only; layout itself snaps).
    pub layout_flip: bool,
}

impl AnimationConfig {
    /// New animation config (200ms, ease-out, play once).
    pub const fn new() -> AnimationConfig {
        AnimationConfig {
            duration_ms: 200,
            delay_ms: 0,
            easing: Easing::EaseOut,
            repeat: AnimationRepeat::Once,
            direction: AnimationDirection::Normal,
            fill: AnimationFillMode::None,
            spring: None,
            keyframes: &[],
            speed: 1.0,
            opacity: None,
            scale: None,
            translate_x: None,
            translate_y: None,
            rotate: None,
            layout_flip: false,
        }
    }

    /// Duration of one cycle in milliseconds.
    #[must_use]
    pub const fn duration(mut self, ms: u64) -> AnimationConfig {
        self.duration_ms = ms;
        self
    }

    /// Delay before starting, in milliseconds.
    #[must_use]
    pub const fn delay(mut self, ms: u64) -> AnimationConfig {
        self.delay_ms = ms;
        self
    }

    /// Easing curve.
    #[must_use]
    pub const fn easing(mut self, easing: Easing) -> AnimationConfig {
        self.easing = easing;
        self
    }

    /// Ease-out shorthand.
    #[must_use]
    pub const fn ease_out(self) -> AnimationConfig {
        self.easing(Easing::EaseOut)
    }

    /// Ease-in-out shorthand.
    #[must_use]
    pub const fn ease_in_out(self) -> AnimationConfig {
        self.easing(Easing::EaseInOut)
    }

    /// Repeat forever.
    #[must_use]
    pub const fn repeat_forever(mut self) -> AnimationConfig {
        self.repeat = AnimationRepeat::Forever;
        self
    }

    /// Repeat `count` total times.
    #[must_use]
    pub const fn repeat_count(mut self, count: u32) -> AnimationConfig {
        self.repeat = AnimationRepeat::Count(if count == 0 { 1 } else { count });
        self
    }

    /// Playback direction per cycle.
    #[must_use]
    pub const fn direction(mut self, direction: AnimationDirection) -> AnimationConfig {
        self.direction = direction;
        self
    }

    /// Alternate direction each cycle.
    #[must_use]
    pub const fn alternate(mut self) -> AnimationConfig {
        self.direction = AnimationDirection::Alternate;
        self
    }

    /// Fill mode outside the active interval.
    #[must_use]
    pub const fn fill(mut self, fill: AnimationFillMode) -> AnimationConfig {
        self.fill = fill;
        self
    }

    /// Hold the final frame after finishing.
    #[must_use]
    pub const fn fill_forwards(mut self) -> AnimationConfig {
        self.fill = AnimationFillMode::Forwards;
        self
    }

    /// Spring physics (overrides duration/easing timing).
    #[must_use]
    pub const fn spring(mut self, spring: SpringConfig) -> AnimationConfig {
        self.spring = Some(spring);
        self
    }

    /// Keyframes (static slice — no per-frame allocation).
    #[must_use]
    pub const fn keyframes(mut self, keyframes: &'static [Keyframe]) -> AnimationConfig {
        self.keyframes = keyframes;
        self
    }

    /// Playback speed multiplier (> 0; non-positive treated as 1).
    #[must_use]
    pub const fn speed(mut self, speed: f32) -> AnimationConfig {
        self.speed = speed;
        self
    }

    /// Target opacity.
    #[must_use]
    pub const fn opacity(mut self, value: f32) -> AnimationConfig {
        self.opacity = Some(value);
        self
    }

    /// Target scale.
    #[must_use]
    pub const fn scale(mut self, value: f32) -> AnimationConfig {
        self.scale = Some(value);
        self
    }

    /// Target translate X (logical px).
    #[must_use]
    pub const fn translate_x(mut self, value: f32) -> AnimationConfig {
        self.translate_x = Some(value);
        self
    }

    /// Target translate Y (logical px).
    #[must_use]
    pub const fn translate_y(mut self, value: f32) -> AnimationConfig {
        self.translate_y = Some(value);
        self
    }

    /// Target rotation (degrees).
    #[must_use]
    pub const fn rotate(mut self, degrees: f32) -> AnimationConfig {
        self.rotate = Some(degrees);
        self
    }

    /// Enable FLIP layout animation (see `layout_flip` field).
    #[must_use]
    pub const fn flip_layout(mut self) -> AnimationConfig {
        self.layout_flip = true;
        self
    }

    fn effective_speed(self) -> f32 {
        let speed = sanitize(self.speed);
        if speed > 0.0 { speed } else { 1.0 }
    }

    /// Total active duration including repeats (`None` = forever).
    #[must_use]
    pub fn total_duration(self) -> Option<Duration> {
        match self.repeat {
            AnimationRepeat::Forever => None,
            AnimationRepeat::Once => Some(Duration::from_millis(self.duration_ms)),
            AnimationRepeat::Count(n) => Some(Duration::from_millis(
                self.duration_ms.saturating_mul(n as u64),
            )),
        }
    }

    /// Sample at elapsed time since animation start (delay included
    /// in `elapsed`). Returns `None` when the animation should not
    /// be applied at this instant (before delay without backwards
    /// fill, or after finish without forwards fill) — callers then
    /// render the un-animated state. Spring configs are sampled by
    /// the element runtime (velocity-aware); this pure function
    /// evaluates a spring from rest.
    #[must_use]
    pub fn sample(self, elapsed: Duration) -> Option<AnimSample> {
        let delay = Duration::from_millis(self.delay_ms);
        if elapsed < delay {
            return match self.fill {
                AnimationFillMode::Backwards | AnimationFillMode::Both => {
                    Some(self.sample_at_progress(0.0, 0))
                }
                _ => None,
            };
        }
        let active = elapsed - delay;
        if let Some(spring) = self.spring {
            if !self.keyframes.is_empty() {
                return self.sample_timed(active);
            }
            let seconds = active.as_secs_f32() * self.effective_speed();
            let (position, _velocity) = spring.eval(0.0, 0.0, 1.0, seconds);
            let eased = sanitize(position);
            return Some(self.apply_progress(eased));
        }
        self.sample_timed(active)
    }

    fn sample_timed(self, active: Duration) -> Option<AnimSample> {
        let duration = Duration::from_millis(self.duration_ms.max(1));
        let cycle_index = (active.as_secs_f64() / duration.as_secs_f64()).floor() as u32;
        let total = self.total_duration();
        if let Some(total) = total {
            if active >= total {
                return match self.fill {
                    AnimationFillMode::Forwards | AnimationFillMode::Both => {
                        let last_cycle = match self.repeat {
                            AnimationRepeat::Count(n) => n.saturating_sub(1),
                            _ => 0,
                        };
                        Some(self.sample_at_progress(1.0, last_cycle))
                    }
                    _ => None,
                };
            }
        }
        let cycle_t = (active.as_secs_f64() / duration.as_secs_f64()).fract() as f32;
        Some(self.sample_at_progress(cycle_t, cycle_index))
    }

    /// Sample at normalized cycle time `t` in cycle `cycle`.
    #[must_use]
    pub fn sample_at_progress(self, t: f32, cycle: u32) -> AnimSample {
        let directed = match self.direction {
            AnimationDirection::Normal => t,
            AnimationDirection::Reverse => 1.0 - t,
            AnimationDirection::Alternate => {
                if cycle % 2 == 0 {
                    t
                } else {
                    1.0 - t
                }
            }
            AnimationDirection::AlternateReverse => {
                if cycle % 2 == 0 {
                    1.0 - t
                } else {
                    t
                }
            }
        };
        if self.keyframes.is_empty() {
            let eased = self.easing.eval(directed);
            return self.apply_progress(eased);
        }
        sample_keyframes(self.keyframes, directed, self.easing, self)
    }

    fn apply_progress(self, eased: f32) -> AnimSample {
        AnimSample {
            opacity: self.opacity.map(|target| 1.0f32.interpolate(target, eased)),
            scale: self.scale.map(|target| 1.0f32.interpolate(target, eased)),
            translate_x: self.translate_x.unwrap_or(0.0) * eased,
            translate_y: self.translate_y.unwrap_or(0.0) * eased,
            rotate: self.rotate.unwrap_or(0.0) * eased,
            progress: eased,
        }
    }
}

fn sample_keyframes(
    keyframes: &'static [Keyframe],
    t: f32,
    default_easing: Easing,
    base: AnimationConfig,
) -> AnimSample {
    // Per-property tracks: find surrounding keyframes defining it.
    let track = |pick: &dyn Fn(&Keyframe) -> Option<f32>| -> Option<f32> {
        let mut prev: Option<(f32, f32)> = None;
        let mut next: Option<(f32, f32, Option<Easing>)> = None;
        for kf in keyframes {
            if let Some(value) = pick(kf) {
                if kf.offset <= t {
                    prev = Some((kf.offset, value));
                } else if next.is_none() {
                    next = Some((kf.offset, value, kf.easing));
                }
            }
        }
        match (prev, next) {
            (Some((a_off, a)), Some((b_off, b, easing))) => {
                if b_off <= a_off {
                    Some(b)
                } else {
                    let local = ((t - a_off) / (b_off - a_off)).clamp(0.0, 1.0);
                    let eased = easing.unwrap_or(default_easing).eval(local);
                    Some(a.interpolate(b, eased))
                }
            }
            (Some((_, a)), None) => Some(a),
            (None, Some((_, b, _))) => Some(b),
            (None, None) => None,
        }
    };
    AnimSample {
        opacity: track(&|kf| kf.opacity).or(base.opacity),
        scale: track(&|kf| kf.scale).or(base.scale),
        translate_x: track(&|kf| kf.translate_x).unwrap_or(0.0),
        translate_y: track(&|kf| kf.translate_y).unwrap_or(0.0),
        rotate: track(&|kf| kf.rotate).unwrap_or(0.0),
        progress: t,
    }
}

/// Playback state read back through an [`AnimationHandle`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AnimationPlayback {
    /// Never started.
    Idle,
    /// Currently advancing.
    Playing,
    /// Paused (progress frozen, resumable).
    Paused,
    /// Finished naturally.
    Finished,
    /// Cancelled/stopped by the user.
    Cancelled,
}

#[derive(Default)]
struct AnimationControl {
    generation: u64,
    paused: bool,
    cancelled: bool,
    reversed: bool,
    speed_override: Option<f32>,
    seek_to: Option<Duration>,
    playback: AnimationPlayback,
    progress: f32,
}

impl Default for AnimationPlayback {
    fn default() -> AnimationPlayback {
        AnimationPlayback::Idle
    }
}

/// Programmatic animation controller. Clone the handle into the
/// animation (`.handle(..)`); elements observe control changes
/// each frame. Handles are cheap `Rc` clones of shared control
/// state — the *config* stays immutable data.
#[derive(Clone)]
pub struct AnimationHandle {
    control: Rc<RefCell<AnimationControl>>,
}

impl AnimationHandle {
    /// New handle (idle).
    #[must_use]
    pub fn new() -> AnimationHandle {
        AnimationHandle {
            control: Rc::new(RefCell::new(AnimationControl::default())),
        }
    }

    /// Start (or restart) playback from the beginning.
    pub fn play(&self) {
        let mut control = self.control.borrow_mut();
        control.generation += 1;
        control.paused = false;
        control.cancelled = false;
        control.seek_to = Some(Duration::ZERO);
        control.playback = AnimationPlayback::Playing;
    }

    /// Pause at the current progress.
    pub fn pause(&self) {
        let mut control = self.control.borrow_mut();
        control.paused = true;
        if control.playback == AnimationPlayback::Playing {
            control.playback = AnimationPlayback::Paused;
        }
    }

    /// Resume after [`AnimationHandle::pause`] (continues from the
    /// frozen progress; the generation is *not* bumped, so the
    /// element does not restart).
    pub fn resume(&self) {
        let mut control = self.control.borrow_mut();
        control.paused = false;
        if control.playback == AnimationPlayback::Paused
            || control.playback == AnimationPlayback::Idle
        {
            control.playback = AnimationPlayback::Playing;
        }
    }

    /// Stop and cancel (element returns to its un-animated state).
    pub fn stop(&self) {
        self.cancel();
    }

    /// Cancel playback.
    pub fn cancel(&self) {
        let mut control = self.control.borrow_mut();
        control.cancelled = true;
        control.paused = false;
        control.playback = AnimationPlayback::Cancelled;
        control.generation += 1;
    }

    /// Restart from the beginning.
    pub fn restart(&self) {
        self.play();
    }

    /// Reverse direction from the current progress (`reverse`
    /// toggles: a second call reverses back). The elapsed position
    /// is kept — playback rewinds along the same analytic
    /// trajectory instead of jumping.
    pub fn reverse(&self) {
        let mut control = self.control.borrow_mut();
        control.seek_to = None;
        control.reversed = !control.reversed;
        control.generation += 1;
        if control.playback == AnimationPlayback::Paused {
            control.playback = AnimationPlayback::Playing;
            control.paused = false;
        }
    }

    /// Seek to an elapsed position (clamped to the animation span
    /// when finite).
    pub fn seek(&self, position: Duration) {
        let mut control = self.control.borrow_mut();
        control.seek_to = Some(position);
        control.generation += 1;
        if control.playback == AnimationPlayback::Idle
            || control.playback == AnimationPlayback::Finished
            || control.playback == AnimationPlayback::Cancelled
        {
            control.playback = AnimationPlayback::Paused;
        }
    }

    /// Override playback speed (multiplier).
    pub fn set_speed(&self, speed: f32) {
        self.control.borrow_mut().speed_override = Some(speed.max(0.0));
    }

    /// Current eased progress as last reported by the element.
    #[must_use]
    pub fn progress(&self) -> f32 {
        self.control.borrow().progress
    }

    /// Current playback state as last reported by the element.
    #[must_use]
    pub fn state(&self) -> AnimationPlayback {
        self.control.borrow().playback
    }

    /// Whether playback finished naturally.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        self.control.borrow().playback == AnimationPlayback::Finished
    }
}

impl Default for AnimationHandle {
    fn default() -> AnimationHandle {
        AnimationHandle::new()
    }
}

impl std::fmt::Debug for AnimationHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AnimationHandle")
            .field("state", &self.state())
            .field("progress", &self.progress())
            .finish_non_exhaustive()
    }
}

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
    from: Style,
    to: Style,
    transition: Transition,
    started: Instant,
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

#[derive(Clone, Copy)]
struct FlipDelta {
    dx: f32,
    dy: f32,
    sx: f32,
    sy: f32,
}

#[derive(Default)]
struct AnimatedRuntime {
    elapsed: Duration,
    last_tick: Option<Instant>,
    last_generation: u64,
    last_reversed: bool,
    cancelled: bool,
    started: bool,
    last_sample: AnimSample,
    last_bounds: Option<Bounds<Pixels>>,
    flip: Option<FlipDelta>,
}

/// Custom element backing [`MotionExt`]: computes the animated
/// sample each frame from monotonic elapsed time (never frame
/// counts), applies opacity at layout (the previous frame's
/// sample — documented one-frame note in the module docs) and
/// translation at paint (exact current frame via element offset).
/// Scale/rotation are computed into the sample and reported via
/// [`AnimationHandle::progress`] but not rendered (no public
/// transform API in GPUI 0.2.2).
pub struct AnimatedView {
    id: Option<ElementId>,
    child: AnyElement,
    config: AnimationConfig,
    trigger: AnimationTrigger,
    focus_handle: Option<FocusHandle>,
    handle: Option<AnimationHandle>,
    preference: Option<MotionPreference>,
    hovered: Rc<Cell<bool>>,
    pressed: Rc<Cell<bool>>,
}

/// Layout state for [`AnimatedView`].
pub struct AnimatedViewState {
    /// Layout id of the animated child.
    pub child_layout: LayoutId,
    /// Sample computed at layout time (identity until prepaint).
    pub sample: AnimSample,
}

impl AnimatedView {
    /// Wrap `child` with an animation. `id` is the element-state
    /// identity (must be unique among siblings, like GPUI's own
    /// `with_animation` id).
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        child: AnyElement,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> AnimatedView {
        AnimatedView::with_identity(Some(id.into()), child, config, trigger)
    }

    /// Wrap `child` with structural (positional) identity: GPUI
    /// assigns a generated segment by draw order, so runtime
    /// state is per tree position — stable for static trees and
    /// independent of content, shifting when siblings are
    /// inserted, removed, or reordered. Prefer an explicit id
    /// (or a component `.key(..)`) for dynamic lists.
    #[must_use]
    pub fn new_idless(
        child: AnyElement,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> AnimatedView {
        AnimatedView::with_identity(None, child, config, trigger)
    }

    fn with_identity(
        id: Option<ElementId>,
        child: AnyElement,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> AnimatedView {
        AnimatedView {
            id,
            child,
            config,
            trigger,
            focus_handle: None,
            handle: None,
            preference: None,
            hovered: Rc::new(Cell::new(false)),
            pressed: Rc::new(Cell::new(false)),
        }
    }

    /// Focus handle for `Focus` triggers.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> AnimatedView {
        self.focus_handle = Some(handle);
        self
    }

    /// Programmatic control handle.
    #[must_use]
    pub fn handle(mut self, handle: AnimationHandle) -> AnimatedView {
        self.handle = Some(handle);
        self
    }

    /// Reduced-motion preference override for this view.
    #[must_use]
    pub fn preference(mut self, preference: MotionPreference) -> AnimatedView {
        self.preference = Some(preference);
        self
    }

    fn effective_preference(&self) -> MotionPreference {
        if let Some(p) = self.preference {
            return p;
        }
        let config = crate::config::current();
        if !config.motion.enabled {
            return MotionPreference::Disabled;
        }
        config.motion.preference
    }

    fn end_elapsed(&self) -> Duration {
        let total = self
            .config
            .total_duration()
            .unwrap_or_else(|| Duration::from_millis(self.config.duration_ms.max(1)));
        Duration::from_millis(self.config.delay_ms) + total
    }

    fn sample_at_elapsed(&self, elapsed: Duration) -> AnimSample {
        if self.config.spring.is_some() && self.config.keyframes.is_empty() {
            let spring = self.config.spring.unwrap_or(SpringConfig::SMOOTH);
            let active = elapsed.saturating_sub(Duration::from_millis(self.config.delay_ms));
            let (position, _) = spring.eval(0.0, 0.0, 1.0, active.as_secs_f32());
            return self.config.apply_progress(sanitize(position));
        }
        self.config
            .sample(elapsed)
            .unwrap_or_else(AnimSample::identity)
    }

    fn scrub_sample(&self, elapsed: Duration, span: Duration) -> AnimSample {
        if self.config.spring.is_some() && self.config.keyframes.is_empty() {
            let spring = self.config.spring.unwrap_or(SpringConfig::SMOOTH);
            let (position, _) = spring.eval(0.0, 0.0, 1.0, elapsed.as_secs_f32());
            return self.config.apply_progress(sanitize(position));
        }
        let raw = if span.is_zero() {
            1.0
        } else {
            (elapsed.as_secs_f32() / span.as_secs_f32()).clamp(0.0, 1.0)
        };
        self.config.sample_at_progress(raw, 0)
    }

    fn report(&self, sample: AnimSample, paused: bool, finished: bool, cancelled: bool) {
        if let Some(handle) = &self.handle {
            let mut control = handle.control.borrow_mut();
            if !cancelled {
                control.progress = sample.progress;
            }
            control.playback = if cancelled {
                AnimationPlayback::Cancelled
            } else if finished {
                AnimationPlayback::Finished
            } else if paused {
                AnimationPlayback::Paused
            } else {
                AnimationPlayback::Playing
            };
        }
    }

    fn advance(
        &self,
        state: &mut AnimatedRuntime,
        active: bool,
        now: Instant,
        window: &mut Window,
        bounds: Bounds<Pixels>,
    ) -> AnimSample {
        // FLIP detection: layout bounds moved/resized since last
        // frame while no flip is in flight.
        if self.config.layout_flip {
            if let Some(prev) = state.last_bounds {
                let moved = (f32::from(bounds.origin.x - prev.origin.x)).abs() > 0.5
                    || (f32::from(bounds.origin.y - prev.origin.y)).abs() > 0.5
                    || (f32::from(bounds.size.width - prev.size.width)).abs() > 0.5
                    || (f32::from(bounds.size.height - prev.size.height)).abs() > 0.5;
                if moved && state.flip.is_none() {
                    state.flip = Some(FlipDelta {
                        dx: f32::from(prev.origin.x - bounds.origin.x),
                        dy: f32::from(prev.origin.y - bounds.origin.y),
                        sx: if f32::from(bounds.size.width) > 0.0 {
                            f32::from(prev.size.width) / f32::from(bounds.size.width)
                        } else {
                            1.0
                        },
                        sy: if f32::from(bounds.size.height) > 0.0 {
                            f32::from(prev.size.height) / f32::from(bounds.size.height)
                        } else {
                            1.0
                        },
                    });
                    state.elapsed = Duration::ZERO;
                    state.started = true;
                }
            }
            state.last_bounds = Some(bounds);
        }
        let mut sample = self.advance_inner(state, active, now, window);
        if let Some(flip) = state.flip {
            let progress = sanitize(sample.progress).clamp(0.0, 1.0);
            let k = 1.0 - progress;
            sample.translate_x += flip.dx * k;
            sample.translate_y += flip.dy * k;
            let base_scale = sample.scale.unwrap_or(1.0);
            sample.scale = Some(
                base_scale
                    * (flip.sx.interpolate(1.0, progress) + flip.sy.interpolate(1.0, progress))
                    / 2.0,
            );
            if progress >= 1.0 {
                state.flip = None;
            }
            state.last_sample = sample;
        }
        sample
    }

    fn advance_inner(
        &self,
        state: &mut AnimatedRuntime,
        active: bool,
        now: Instant,
        window: &mut Window,
    ) -> AnimSample {
        let preference = self.effective_preference();
        if !preference.animations_enabled() {
            state.last_sample = AnimSample::identity();
            self.report(state.last_sample, false, false, true);
            return state.last_sample;
        }
        let reduced = preference.effective() == MotionPreference::Reduced;

        // Handle control channel.
        let mut paused = false;
        let mut speed = self.config.effective_speed();
        if let Some(handle) = &self.handle {
            let mut control = handle.control.borrow_mut();
            if control.seek_to.is_some() {
                state.elapsed = control.seek_to.take().unwrap_or(Duration::ZERO);
                state.cancelled = false;
                state.started = true;
            }
            let reversed_changed = control.reversed != state.last_reversed;
            if reversed_changed {
                state.last_reversed = control.reversed;
            }
            if control.generation != state.last_generation {
                state.last_generation = control.generation;
                if !control.cancelled && !reversed_changed && control.seek_to.is_none() {
                    // play()/restart(): start over.
                    state.elapsed = Duration::ZERO;
                    state.started = true;
                    state.cancelled = false;
                }
            }
            if control.cancelled {
                state.cancelled = true;
            }
            paused = control.paused;
            if let Some(s) = control.speed_override {
                if s > 0.0 {
                    speed = s;
                }
            }
        }

        let dt = state.last_tick.map_or(Duration::ZERO, |t| {
            now.duration_since(t).min(Duration::from_millis(250))
        });
        state.last_tick = Some(now);

        if state.cancelled {
            state.last_sample = AnimSample::identity();
            self.report(state.last_sample, paused, false, true);
            return state.last_sample;
        }
        if paused {
            let sample = self.sample_at_elapsed(state.elapsed);
            state.last_sample = sample;
            self.report(sample, true, false, false);
            return sample;
        }

        let scrub = matches!(
            self.trigger,
            AnimationTrigger::Hover | AnimationTrigger::Focus | AnimationTrigger::Active
        );
        if scrub {
            state.started = true;
            let span = Duration::from_millis(self.config.duration_ms.max(1));
            if reduced {
                state.elapsed = if active && !state.last_reversed {
                    span
                } else if active {
                    Duration::ZERO
                } else {
                    Duration::ZERO
                };
            } else {
                let delta = dt.mul_f32(speed);
                let forward = active != state.last_reversed;
                if forward {
                    state.elapsed = (state.elapsed + delta).min(span);
                } else {
                    state.elapsed = state.elapsed.saturating_sub(delta);
                }
            }
            let sample = self.scrub_sample(state.elapsed, span);
            state.last_sample = sample;
            let moving =
                (active && state.elapsed < span) || (!active && state.elapsed > Duration::ZERO);
            self.report(sample, false, !moving && state.elapsed >= span, false);
            if moving {
                // NOTE: Window::refresh() is a no-op while drawing
                // (GPUI invalidator gate); request_animation_frame
                // is the mechanism that schedules the next frame
                // from inside prepaint (same as GPUI's own
                // AnimationElement). Coalesced per window.
                request_frame_coalesced(window);
            }
            return sample;
        }

        if !state.started {
            match self.trigger {
                AnimationTrigger::Mount | AnimationTrigger::Always => state.started = true,
                AnimationTrigger::Programmatic => {}
                AnimationTrigger::Hover | AnimationTrigger::Focus | AnimationTrigger::Active => {
                    state.started = true;
                }
            }
        }
        if !state.started {
            state.last_sample = AnimSample::identity();
            return state.last_sample;
        }
        if reduced {
            state.elapsed = self.end_elapsed();
            let sample = self.sample_at_elapsed(state.elapsed);
            state.last_sample = sample;
            self.report(sample, false, true, false);
            return sample;
        }
        if state.last_reversed {
            state.elapsed = state.elapsed.saturating_sub(dt.mul_f32(speed));
        } else {
            state.elapsed += dt.mul_f32(speed);
        }
        let finished = self.config.total_duration().is_some_and(|total| {
            state.elapsed >= Duration::from_millis(self.config.delay_ms) + total
        });
        let sample = self.sample_at_elapsed(state.elapsed);
        state.last_sample = sample;
        self.report(sample, false, finished, false);
        if !finished {
            request_frame_coalesced(window);
        }
        sample
    }
}

/// Forward paint matrix for an animation sample about the
/// element centre (translate ∘ rotate ∘ scale), shared by
/// prepaint hit-testing and paint compositing.
fn sample_matrix(bounds: Bounds<Pixels>, sample: &AnimSample) -> crate::rendering::Transform2D {
    use crate::rendering::Transform2D;
    let center = bounds.center();
    let (ccx, ccy) = (f32::from(center.x), f32::from(center.y));
    let scale = sample.scale.unwrap_or(1.0);
    Transform2D::translation(sample.translate_x, sample.translate_y)
        .compose(Transform2D::translation(ccx, ccy))
        .compose(Transform2D::rotate_degrees(sample.rotate))
        .compose(Transform2D::scale(scale, scale))
        .compose(Transform2D::translation(-ccx, -ccy))
}

impl Element for AnimatedView {
    type RequestLayoutState = AnimatedViewState;
    type PrepaintState = AnimSample;

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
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
    ) -> (LayoutId, AnimatedViewState) {
        // Previous frame's sample drives layout opacity (the
        // current sample is computed in prepaint, where bounds
        // are known). One-frame note: opacity lags one frame
        // behind a fast translate; both converge next frame.
        let opacity = match id {
            Some(global_id) => window.with_element_state::<AnimatedRuntime, Option<f32>>(
                global_id,
                |state, _window| {
                    let state = state.unwrap_or_default();
                    let opacity = state.last_sample.opacity;
                    (opacity, state)
                },
            ),
            None => None,
        };
        let child_layout = self.child.request_layout(window, cx);
        let style = GpuiStyle {
            position: Position::Relative,
            display: Display::Flex,
            opacity,
            ..GpuiStyle::default()
        };
        let layout_id = window.request_layout(style, [child_layout], cx);
        (
            layout_id,
            AnimatedViewState {
                child_layout,
                sample: AnimSample::identity(),
            },
        )
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut AnimatedViewState,
        window: &mut Window,
        cx: &mut App,
    ) -> AnimSample {
        let active = match self.trigger {
            AnimationTrigger::Hover => {
                self.hovered.get() || bounds.contains(&window.mouse_position())
            }
            AnimationTrigger::Focus => self
                .focus_handle
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window)),
            AnimationTrigger::Active => self.pressed.get(),
            _ => false,
        };
        let now = Instant::now();
        let sample = match id {
            Some(global_id) => {
                let view: &AnimatedView = self;
                window.with_element_state::<AnimatedRuntime, AnimSample>(global_id, |state, w| {
                    let mut state = state.unwrap_or_default();
                    let sample = view.advance(&mut state, active, now, w, bounds);
                    (sample, state)
                })
            }
            None => {
                // Stateless fallback (no element id): trigger state
                // still renders, but elapsed time cannot persist.
                let mut state = AnimatedRuntime::default();
                self.advance(&mut state, active, now, window, bounds)
            }
        };
        let offset = point(px(sample.translate_x), px(sample.translate_y));
        let scale_now = sample.scale.unwrap_or(1.0);
        let nontrivial = (scale_now - 1.0).abs() > 1e-6 || sample.rotate.abs() > 1e-6;
        if nontrivial && window.fx_supported() {
            // Transformed hit-testing: hitboxes inserted during
            // child prepaint carry the inverse paint matrix.
            let matrix = sample_matrix(bounds, &sample);
            window.with_transformed_hitbox(crate::effects::to_gpui_matrix(matrix), |window| {
                self.child.prepaint(window, cx);
            });
        } else if offset.x != px(0.0) || offset.y != px(0.0) {
            window.with_element_offset(offset, |window| {
                self.child.prepaint(window, cx);
            });
        } else {
            self.child.prepaint(window, cx);
        }
        sample
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut AnimatedViewState,
        prepaint: &mut AnimSample,
        window: &mut Window,
        cx: &mut App,
    ) {
        let sample = *prepaint;
        let scale = sample.scale.unwrap_or(1.0);
        let nontrivial = (scale - 1.0).abs() > 1e-6 || sample.rotate.abs() > 1e-6;
        let offset = point(px(sample.translate_x), px(sample.translate_y));
        if nontrivial && window.fx_supported() {
            // Real subtree transform: capture the child offscreen
            // and composite it scaled/rotated about the centre
            // (translation included in the same matrix).
            let matrix = sample_matrix(bounds, &sample);
            let dest = crate::effects::transformed_bounds(bounds, matrix);
            let token = window.fx_begin_capture();
            self.child.paint(window, cx);
            window.fx_end_capture(
                token,
                dest,
                gpui::Corners {
                    top_left: px(0.0),
                    top_right: px(0.0),
                    bottom_right: px(0.0),
                    bottom_left: px(0.0),
                },
                crate::effects::to_gpui_matrix(matrix),
                px(0.0),
                gpui::Window::FX_IDENTITY_COLOR_MATRIX,
                1.0,
                1,
                0,
                [0.0; 4],
                [0.0; 4],
                0,
            );
        } else if offset.x != px(0.0) || offset.y != px(0.0) {
            window.with_element_offset(offset, |window| {
                self.child.paint(window, cx);
            });
        } else {
            self.child.paint(window, cx);
        }
    }
}

impl IntoElement for AnimatedView {
    type Element = AnimatedView;

    fn into_element(self) -> AnimatedView {
        self
    }
}

/// Extension trait: animate any element (PlainUI components and raw
/// GPUI elements alike). The `id` is the animation's element-state
/// identity and must be unique among siblings (same rule as GPUI's
/// own `with_animation`).
pub trait MotionExt: Sized {
    /// Attach an animation with an explicit trigger.
    fn animate(
        self,
        id: impl Into<ElementId>,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> Animated<Self>;
    /// Animate on mount (enter animation).
    fn animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self>;
    /// Animate on mount (alias emphasis for enter transitions).
    fn enter_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self>;
    /// Animate while hovered (scrubs 0→1, reverses on leave).
    fn hover_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self>;
    /// Animate while pressed (scrubs 0→1, reverses on release).
    fn active_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self>;
    /// Animate while focused (needs the component's focus handle).
    fn focus_animation(
        self,
        id: impl Into<ElementId>,
        config: AnimationConfig,
        handle: FocusHandle,
    ) -> Animated<Self>;
    /// Paint-translation layout animation (GPUI 0.2.2 has no FLIP
    /// layout animation; size changes apply instantly next frame,
    /// position animates as a paint offset).
    fn layout_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self>;
}

impl<E> MotionExt for E
where
    E: IntoElement + 'static,
{
    fn animate(
        self,
        id: impl Into<ElementId>,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> Animated<Self> {
        Animated {
            child: self,
            id: id.into(),
            config,
            trigger,
            focus_handle: None,
            handle: None,
            preference: None,
        }
    }

    fn animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self> {
        self.animate(id, config, AnimationTrigger::Mount)
    }

    fn enter_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self> {
        self.animate(id, config, AnimationTrigger::Mount)
    }

    fn hover_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self> {
        self.animate(id, config, AnimationTrigger::Hover)
    }

    fn active_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self> {
        self.animate(id, config, AnimationTrigger::Active)
    }

    fn focus_animation(
        self,
        id: impl Into<ElementId>,
        config: AnimationConfig,
        handle: FocusHandle,
    ) -> Animated<Self> {
        let mut animated = self.animate(id, config, AnimationTrigger::Focus);
        animated.focus_handle = Some(handle);
        animated
    }

    fn layout_animation(self, id: impl Into<ElementId>, config: AnimationConfig) -> Animated<Self> {
        self.animate(id, config, AnimationTrigger::Mount)
    }
}

/// Element with an animation attached (see [`MotionExt`]).
pub struct Animated<E> {
    child: E,
    id: ElementId,
    config: AnimationConfig,
    trigger: AnimationTrigger,
    focus_handle: Option<FocusHandle>,
    handle: Option<AnimationHandle>,
    preference: Option<MotionPreference>,
}

impl<E> std::fmt::Debug for Animated<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Animated").finish_non_exhaustive()
    }
}

impl<E> Animated<E> {
    /// Programmatic control handle for this animation.
    #[must_use]
    pub fn handle(mut self, handle: AnimationHandle) -> Animated<E> {
        self.handle = Some(handle);
        self
    }

    /// Reduced-motion preference override for this view.
    #[must_use]
    pub fn preference(mut self, preference: MotionPreference) -> Animated<E> {
        self.preference = Some(preference);
        self
    }
}

pub(crate) fn derived_element_id(id: &ElementId, suffix: &str) -> ElementId {
    match id {
        ElementId::Name(name) => {
            ElementId::Name(gpui::SharedString::from(format!("{name}#{suffix}")))
        }
        _ => ElementId::Name(gpui::SharedString::from(format!("plainui-{suffix}"))),
    }
}

impl<E> IntoElement for Animated<E>
where
    E: IntoElement + 'static,
{
    type Element = Stateful<gpui::Div>;

    fn into_element(self) -> Stateful<gpui::Div> {
        let element = self.child.into_element();
        let mut view = AnimatedView::new(
            derived_element_id(&self.id, "motion"),
            element.into_any_element(),
            self.config,
            self.trigger,
        );
        view.focus_handle = self.focus_handle;
        view.handle = self.handle;
        view.preference = self.preference;
        let hovered = view.hovered.clone();
        let pressed = view.pressed.clone();
        let view_id = self.id.clone();
        let mut root = <Div as InteractiveElement>::id(div().relative().child(view), view_id);
        root = root
            .on_hover(move |is_hovered, window, _cx| {
                if hovered.get() != *is_hovered {
                    hovered.set(*is_hovered);
                    window.refresh();
                }
            })
            .on_mouse_down(gpui::MouseButton::Left, {
                let pressed = pressed.clone();
                move |_event, window, _cx| {
                    if !pressed.get() {
                        pressed.set(true);
                        window.refresh();
                    }
                }
            })
            .on_mouse_up(gpui::MouseButton::Left, {
                let pressed = pressed.clone();
                move |_event, window, _cx| {
                    if pressed.get() {
                        pressed.set(false);
                        window.refresh();
                    }
                }
            })
            .on_mouse_up_out(gpui::MouseButton::Left, move |_event, window, _cx| {
                if pressed.get() {
                    pressed.set(false);
                    window.refresh();
                }
            });
        root
    }
}

/// Wrap a built element with config-level motion/effect (used by
/// components that carry `motion`/`effect` in their reusable
/// config structs). Identity derives from the component's own id
/// when it has one; `None` uses structural (positional) identity
/// via the idless views — independent per tree position and
/// unaffected by content changes (see `AnimatedView::new_idless`).
pub(crate) fn wrap_config_motion_effect(
    element: AnyElement,
    id: Option<&ElementId>,
    motion: Option<(AnimationConfig, AnimationTrigger)>,
    effect: Option<crate::effects::EffectConfig>,
    theme: Option<crate::theme::Theme>,
) -> AnyElement {
    let mut element = element;
    if let Some(effect) = effect {
        let mut view = match id {
            Some(id) => {
                crate::effects::EffectView::new(derived_element_id(id, "effect"), element, effect)
            }
            None => crate::effects::EffectView::new_idless(element, effect),
        };
        if let Some(theme) = theme.clone() {
            view = view.theme(theme);
        }
        element = view.into_any_element();
    }
    if let Some((config, trigger)) = motion {
        element = match id {
            Some(id) => {
                AnimatedView::new(derived_element_id(id, "motion"), element, config, trigger)
            }
            None => AnimatedView::new_idless(element, config, trigger),
        }
        .into_any_element();
    }
    element
}

/// Animation for stagger item `index` of `count` under `stagger`
/// (the shared animation with its per-item delay applied).
#[must_use]
pub fn staggered_animation(stagger: StaggerConfig, index: usize, count: usize) -> AnimationConfig {
    let extra = stagger.delay_for(index, count);
    stagger
        .animation
        .delay(stagger.animation.delay_ms.saturating_add(extra))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PresencePhase {
    Hidden,
    Entering,
    Shown,
    Exiting,
}

#[derive(Default)]
struct PresenceRuntime {
    phase: PresencePhase,
    initialized: bool,
    last_visible: bool,
    elapsed: Duration,
    last_tick: Option<Instant>,
    last_sample: AnimSample,
}

impl Default for PresencePhase {
    fn default() -> PresencePhase {
        PresencePhase::Hidden
    }
}

/// Enter/exit presence host: while `visible` flips false, the
/// child stays mounted for the exit animation and is removed from
/// layout the frame after it finishes (GPUI rebuilds the tree
/// every frame, so the wrapper — not a retained scene graph — is
/// what keeps the exiting element alive).
pub struct PresenceView {
    id: Option<ElementId>,
    child: AnyElement,
    visible: bool,
    enter: AnimationConfig,
    exit: AnimationConfig,
    preference: Option<MotionPreference>,
}

/// Layout state for [`PresenceView`].
pub struct PresenceLayout {
    /// Whether the child is included in this frame's layout.
    pub include_child: bool,
}

impl PresenceView {
    /// Wrap `child` with enter/exit presence behaviour.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, visible: bool, child: AnyElement) -> PresenceView {
        PresenceView::with_identity(Some(id.into()), visible, child)
    }

    /// Wrap `child` with structural (positional) identity (see
    /// [`AnimatedView::new_idless`]).
    #[must_use]
    pub fn new_idless(visible: bool, child: AnyElement) -> PresenceView {
        PresenceView::with_identity(None, visible, child)
    }

    fn with_identity(id: Option<ElementId>, visible: bool, child: AnyElement) -> PresenceView {
        PresenceView {
            id,
            child,
            visible,
            enter: AnimationConfig::new()
                .duration(200)
                .opacity(1.0)
                .fill_forwards(),
            exit: AnimationConfig::new()
                .duration(150)
                .opacity(0.0)
                .fill_forwards(),
            preference: None,
        }
    }

    /// Enter animation configuration.
    #[must_use]
    pub fn enter(mut self, config: AnimationConfig) -> PresenceView {
        self.enter = config;
        self
    }

    /// Exit animation configuration.
    #[must_use]
    pub fn exit(mut self, config: AnimationConfig) -> PresenceView {
        self.exit = config;
        self
    }

    /// Reduced-motion preference override.
    #[must_use]
    pub fn preference(mut self, preference: MotionPreference) -> PresenceView {
        self.preference = Some(preference);
        self
    }

    fn effective_preference(&self) -> MotionPreference {
        if let Some(p) = self.preference {
            return p;
        }
        let config = crate::config::current();
        if !config.motion.enabled {
            return MotionPreference::Disabled;
        }
        config.motion.preference
    }

    fn phase_end(config: &AnimationConfig) -> Duration {
        let total = config
            .total_duration()
            .unwrap_or_else(|| Duration::from_millis(config.duration_ms.max(1)));
        Duration::from_millis(config.delay_ms) + total
    }
}

impl Element for PresenceView {
    type RequestLayoutState = PresenceLayout;
    type PrepaintState = AnimSample;

    fn id(&self) -> Option<ElementId> {
        self.id.clone()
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
    ) -> (LayoutId, PresenceLayout) {
        let visible = self.visible;
        let (include, opacity) = match id {
            Some(global_id) => window.with_element_state::<PresenceRuntime, (bool, Option<f32>)>(
                global_id,
                |state, _window| {
                    let mut state = state.unwrap_or_default();
                    if !state.initialized {
                        state.initialized = true;
                        state.last_visible = visible;
                        state.phase = if visible {
                            PresencePhase::Entering
                        } else {
                            PresencePhase::Hidden
                        };
                        state.elapsed = Duration::ZERO;
                        state.last_tick = Some(Instant::now());
                    } else if visible != state.last_visible {
                        state.last_visible = visible;
                        state.elapsed = Duration::ZERO;
                        state.last_tick = Some(Instant::now());
                        state.phase = if visible {
                            PresencePhase::Entering
                        } else {
                            PresencePhase::Exiting
                        };
                    }
                    let include = state.phase != PresencePhase::Hidden;
                    let opacity = state.last_sample.opacity;
                    ((include, opacity), state)
                },
            ),
            None => (visible, None),
        };
        if include {
            let child_layout = self.child.request_layout(window, cx);
            let style = GpuiStyle {
                position: Position::Relative,
                display: Display::Flex,
                opacity,
                ..GpuiStyle::default()
            };
            let layout_id = window.request_layout(style, [child_layout], cx);
            (
                layout_id,
                PresenceLayout {
                    include_child: true,
                },
            )
        } else {
            let style = GpuiStyle {
                display: Display::Flex,
                ..GpuiStyle::default()
            };
            let layout_id = window.request_layout(style, [], cx);
            (
                layout_id,
                PresenceLayout {
                    include_child: false,
                },
            )
        }
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut PresenceLayout,
        window: &mut Window,
        cx: &mut App,
    ) -> AnimSample {
        if !request_layout.include_child {
            return AnimSample::identity();
        }
        let preference = self.effective_preference();
        let enter = self.enter;
        let exit = self.exit;
        let now = Instant::now();
        let reduced = preference.effective() == MotionPreference::Reduced;
        let disabled = !preference.animations_enabled();
        let sample = match id {
            Some(global_id) => {
                window.with_element_state::<PresenceRuntime, AnimSample>(global_id, |state, w| {
                    let mut state = state.unwrap_or_default();
                    let dt = state.last_tick.map_or(Duration::ZERO, |t| {
                        now.duration_since(t).min(Duration::from_millis(250))
                    });
                    state.last_tick = Some(now);
                    let (config, end) = match state.phase {
                        PresencePhase::Exiting => (exit, PresenceView::phase_end(&exit)),
                        _ => (enter, PresenceView::phase_end(&enter)),
                    };
                    if disabled {
                        state.phase = if state.last_visible {
                            PresencePhase::Shown
                        } else {
                            PresencePhase::Hidden
                        };
                        state.last_sample = AnimSample::identity();
                        return (state.last_sample, state);
                    }
                    if reduced {
                        state.elapsed = end;
                    } else if matches!(
                        state.phase,
                        PresencePhase::Entering | PresencePhase::Exiting
                    ) {
                        state.elapsed += dt;
                    }
                    let sample = config
                        .sample(state.elapsed)
                        .unwrap_or_else(AnimSample::identity);
                    state.last_sample = sample;
                    match state.phase {
                        PresencePhase::Entering if state.elapsed >= end => {
                            state.phase = PresencePhase::Shown;
                        }
                        PresencePhase::Exiting if state.elapsed >= end => {
                            state.phase = PresencePhase::Hidden;
                            state.last_sample.opacity = Some(0.0);
                            return (state.last_sample, state);
                        }
                        _ => {}
                    }
                    if matches!(
                        state.phase,
                        PresencePhase::Entering | PresencePhase::Exiting
                    ) {
                        request_frame_coalesced(w);
                    }
                    (sample, state)
                })
            }
            None => AnimSample::identity(),
        };
        let offset = point(px(sample.translate_x), px(sample.translate_y));
        if offset.x != px(0.0) || offset.y != px(0.0) {
            window.with_element_offset(offset, |window| {
                self.child.prepaint(window, cx);
            });
        } else {
            self.child.prepaint(window, cx);
        }
        sample
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut PresenceLayout,
        prepaint: &mut AnimSample,
        window: &mut Window,
        cx: &mut App,
    ) {
        if request_layout.include_child {
            let sample = *prepaint;
            let offset = point(px(sample.translate_x), px(sample.translate_y));
            if offset.x != px(0.0) || offset.y != px(0.0) {
                window.with_element_offset(offset, |window| {
                    self.child.paint(window, cx);
                });
            } else {
                self.child.paint(window, cx);
            }
        }
    }
}

impl IntoElement for PresenceView {
    type Element = PresenceView;

    fn into_element(self) -> PresenceView {
        self
    }
}
