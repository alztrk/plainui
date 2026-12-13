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
//! no-op while drawing in GPUI) while an animation is
//! actually running — idle components cost nothing.
//!
//! Capability truth (GPUI public API): **opacity** and
//! **translation** (element-offset painting) are real on every
//! window. **Scale/rotation** are not in GPUI's public element
//! API, but on fx-supported windows (`Window::fx_supported()`)
//! [`AnimatedView`] captures and composites the subtree with the
//! scale/rotate matrix, so those targets render for real;
//! elsewhere they are computed and reported by
//! [`AnimationHandle::progress`] but not painted (check
//! `EffectCapabilities::for_window`). Colour/length/style-property
//! transitions are real via interpolated `Style` application in
//! components (see [`TransitionDriver`]).
//!
//! Named presets ([`fade`], [`slide_up`], [`pulse`], [`shine`],
//! [`shimmer`], [`ripple`], [`shake`], [`lift`], [`lift_spring`])
//! are plain [`AnimationConfig`] constructors built from those
//! channels — composable with every builder and the existing
//! triggers/handles, no separate engine.

mod animated_view;
mod animation;
mod driver;
mod easing;
mod playback;
mod preference;
mod presence;
mod transition;
pub use animated_view::{Animated, AnimatedView, AnimatedViewState, MotionExt};
pub(crate) use animated_view::{derived_element_id, wrap_config_motion_effect};
pub use animation::{
    AnimSample, AnimationConfig, AnimationDirection, AnimationFillMode, AnimationRepeat, Keyframe,
    ScrollMotion, fade, lift, lift_spring, pulse, ripple, shake, shimmer, shine, slide_up,
};
pub(crate) use driver::request_frame_coalesced;
pub use driver::{
    AnimationTrigger, StaggerConfig, StaggerOrder, TransitionDriver, interpolate_style,
};
pub use easing::{Easing, Interpolate, sanitize};
pub use playback::{AnimationHandle, AnimationPlayback};
pub(crate) use preference::sync_app_reduce_motion;
pub use preference::{MotionConfig, MotionPreference};
pub use presence::{
    PresenceLayout, PresencePhase, PresencePhaseHandler, PresenceView, staggered_animation,
};
#[cfg(test)]
pub(crate) use presence::{PresenceRuntime, advance_presence_phase, sync_presence_visibility};
pub use transition::{Property, PropertyTransition, SpringConfig, Transition};
