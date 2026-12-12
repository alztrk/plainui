//! animation (split from `mod.rs`; see the parent module docs).

use std::time::Duration;

use super::easing::*;
use super::transition::*;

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
    #[must_use]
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
    #[must_use]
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

impl Default for AnimationConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl AnimationConfig {
    /// New animation config (200ms, ease-out, play once).
    #[must_use]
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

    /// Fade-in preset (see [`fade`]).
    #[must_use]
    pub const fn fade() -> AnimationConfig {
        fade()
    }

    /// Slide-up entrance preset (see [`slide_up`]).
    #[must_use]
    pub const fn slide_up() -> AnimationConfig {
        slide_up()
    }

    /// Pulsing scale/opacity preset (see [`pulse`]).
    #[must_use]
    pub const fn pulse() -> AnimationConfig {
        pulse()
    }

    /// One-shot shine preset (see [`shine`]).
    #[must_use]
    pub const fn shine() -> AnimationConfig {
        shine()
    }

    /// Looping shimmer preset (see [`shimmer`]).
    #[must_use]
    pub const fn shimmer() -> AnimationConfig {
        shimmer()
    }

    /// Ripple preset (see [`ripple`]).
    #[must_use]
    pub const fn ripple() -> AnimationConfig {
        ripple()
    }

    /// Shake preset (see [`shake`]).
    #[must_use]
    pub const fn shake() -> AnimationConfig {
        shake()
    }

    /// Hover/focus lift preset (see [`lift`]).
    #[must_use]
    pub const fn lift() -> AnimationConfig {
        lift()
    }

    /// Spring lift preset (see [`lift_spring`]).
    #[must_use]
    pub const fn lift_spring() -> AnimationConfig {
        lift_spring()
    }

    pub(crate) fn effective_speed(self) -> f32 {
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
                self.duration_ms.saturating_mul(u64::from(n)),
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
    /// # Panics
    ///
    /// The `checked_sub(delay).unwrap()` is reached only when
    /// `elapsed >= delay` (earlier elapsed times return above), so it
    /// does not panic in practice.
    #[allow(clippy::unwrap_used)] // elapsed >= delay is guaranteed by the guard above (see doc comment)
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
        let active = elapsed.checked_sub(delay).unwrap();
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

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // active/duration ratio is >= 0 (saturates at u32::MAX); fract is in 0..1
    fn sample_timed(self, active: Duration) -> Option<AnimSample> {
        let duration = Duration::from_millis(self.duration_ms.max(1));
        let cycle_index = (active.as_secs_f64() / duration.as_secs_f64()).floor() as u32;
        let total = self.total_duration();
        if let Some(total) = total
            && active >= total
        {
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
                if cycle.is_multiple_of(2) {
                    t
                } else {
                    1.0 - t
                }
            }
            AnimationDirection::AlternateReverse => {
                if cycle.is_multiple_of(2) {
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

    pub(crate) fn apply_progress(self, eased: f32) -> AnimSample {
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

// ---------------------------------------------------------------------------
// Named motion presets: plain `AnimationConfig` constructors (const,
// composable with every builder above). Entrance presets are keyframed
// (start offset -> identity); looping presets repeat forever; `lift`
// is target-mode (identity -> lifted) for Hover/Focus/Active triggers.
// Scale-bearing presets render on fx-supported windows (see module
// docs) and degrade to reported-but-unpainted elsewhere.

const FADE_KEYFRAMES: [Keyframe; 2] = [
    Keyframe::new(0.0).opacity(0.0),
    Keyframe::new(1.0).opacity(1.0),
];

const SLIDE_UP_KEYFRAMES: [Keyframe; 2] = [
    Keyframe::new(0.0).opacity(0.0).translate_y(16.0),
    Keyframe::new(1.0).opacity(1.0).translate_y(0.0),
];

const PULSE_KEYFRAMES: [Keyframe; 3] = [
    Keyframe::new(0.0).opacity(1.0).scale(1.0),
    Keyframe::new(0.5).opacity(0.85).scale(1.05),
    Keyframe::new(1.0).opacity(1.0).scale(1.0),
];

const SHINE_KEYFRAMES: [Keyframe; 3] = [
    Keyframe::new(0.0).opacity(0.35).translate_x(-14.0),
    Keyframe::new(0.5).opacity(1.0).translate_x(0.0),
    Keyframe::new(1.0).opacity(0.35).translate_x(14.0),
];

const SHIMMER_KEYFRAMES: [Keyframe; 3] = [
    Keyframe::new(0.0).opacity(0.45),
    Keyframe::new(0.5).opacity(1.0),
    Keyframe::new(1.0).opacity(0.45),
];

const RIPPLE_KEYFRAMES: [Keyframe; 3] = [
    Keyframe::new(0.0).opacity(0.6).scale(0.92),
    Keyframe::new(0.6).opacity(1.0).scale(1.04),
    Keyframe::new(1.0).opacity(1.0).scale(1.0),
];

const SHAKE_KEYFRAMES: [Keyframe; 8] = [
    Keyframe::new(0.0).translate_x(0.0),
    Keyframe::new(0.125).translate_x(-8.0),
    Keyframe::new(0.25).translate_x(8.0),
    Keyframe::new(0.375).translate_x(-6.0),
    Keyframe::new(0.5).translate_x(6.0),
    Keyframe::new(0.625).translate_x(-3.0),
    Keyframe::new(0.75).translate_x(3.0),
    Keyframe::new(1.0).translate_x(0.0),
];

/// Fade-in entrance: opacity 0 -> 1 over 250ms (ease-out, holds the
/// first frame during any delay and the last frame after finishing).
#[must_use]
pub const fn fade() -> AnimationConfig {
    AnimationConfig::new()
        .duration(250)
        .easing(Easing::EaseOut)
        .fill(AnimationFillMode::Both)
        .keyframes(&FADE_KEYFRAMES)
}

/// Slide-up entrance: rises 16 logical px into place while fading
/// in over 300ms (ease-out, fill both).
#[must_use]
pub const fn slide_up() -> AnimationConfig {
    AnimationConfig::new()
        .duration(300)
        .easing(Easing::EaseOut)
        .fill(AnimationFillMode::Both)
        .keyframes(&SLIDE_UP_KEYFRAMES)
}

/// Looping pulse: scale 1.0 -> 1.05 -> 1.0 with a matching opacity
/// dip, 1200ms per cycle, forever. The scale part renders on
/// fx-supported windows only.
#[must_use]
pub const fn pulse() -> AnimationConfig {
    AnimationConfig::new()
        .duration(1200)
        .easing(Easing::EaseInOut)
        .repeat_forever()
        .keyframes(&PULSE_KEYFRAMES)
}

/// One-shot shine: sweeps +-14 logical px while the opacity peaks
/// mid-sweep, 800ms (ease-in-out, fill both). `AnimationConfig` has
/// no background/gradient channel, so this animates the element's
/// own opacity/translation — apply it to a highlight overlay child
/// for a sweep effect; it does not paint a moving gradient.
#[must_use]
pub const fn shine() -> AnimationConfig {
    AnimationConfig::new()
        .duration(800)
        .easing(Easing::EaseInOut)
        .fill(AnimationFillMode::Both)
        .keyframes(&SHINE_KEYFRAMES)
}

/// Looping shimmer: opacity oscillates 0.45 -> 1.0 -> 0.45, 1600ms
/// per cycle, forever. Intended for a translucent overlay child
/// (the skeleton-placeholder pattern); like [`shine`], it animates
/// opacity only — no background sweep is implied.
#[must_use]
pub const fn shimmer() -> AnimationConfig {
    AnimationConfig::new()
        .duration(1600)
        .easing(Easing::EaseInOut)
        .repeat_forever()
        .keyframes(&SHIMMER_KEYFRAMES)
}

/// Ripple: scale settles 0.92 -> 1.04 -> 1.0 while opacity recovers
/// to 1, 600ms (ease-out, fill both), played once. Transform-only:
/// no expanding ring/background is painted (that needs the effects
/// engine, not an `AnimationConfig`); the scale part renders on
/// fx-supported windows only.
#[must_use]
pub const fn ripple() -> AnimationConfig {
    AnimationConfig::new()
        .duration(600)
        .easing(Easing::EaseOut)
        .fill(AnimationFillMode::Both)
        .keyframes(&RIPPLE_KEYFRAMES)
}

/// Shake: damped horizontal oscillation (+-8 logical px decaying
/// to rest), 450ms (ease-out default per segment, fill both),
/// played once.
#[must_use]
pub const fn shake() -> AnimationConfig {
    AnimationConfig::new()
        .duration(450)
        .easing(Easing::EaseOut)
        .fill(AnimationFillMode::Both)
        .keyframes(&SHAKE_KEYFRAMES)
}

/// Lift: target-mode rise of 4 logical px plus a 1.02 scale over
/// 180ms (ease-out, holds the lifted state after finishing) —
/// intended for `Hover`/`Focus`/`Active` triggers, which scrub
/// back to rest on release. The scale part renders on
/// fx-supported windows only.
#[must_use]
pub const fn lift() -> AnimationConfig {
    AnimationConfig::new()
        .duration(180)
        .easing(Easing::EaseOut)
        .fill_forwards()
        .translate_y(-4.0)
        .scale(1.02)
}

/// Spring lift: [`lift`] with [`SpringConfig::SMOOTH`] physics
/// (the spring takes over the easing/duration timing in target
/// mode). Keyframed presets have no spring variant because the
/// spring sampler ignores keyframes, direction and repeat.
#[must_use]
pub const fn lift_spring() -> AnimationConfig {
    lift().duration(600).spring(SpringConfig::SMOOTH)
}

pub(super) fn sample_keyframes(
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
