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
    ScrollMotion,
};
pub(crate) use driver::request_frame_coalesced;
pub use driver::{
    AnimationTrigger, StaggerConfig, StaggerOrder, TransitionDriver, interpolate_style,
};
pub use easing::{Easing, Interpolate, sanitize};
pub use playback::{AnimationHandle, AnimationPlayback};
pub use preference::{MotionConfig, MotionPreference};
pub use presence::{PresenceLayout, PresenceView, staggered_animation};
pub use transition::{Property, PropertyTransition, SpringConfig, Transition};
