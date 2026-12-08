//! playback (split from `mod.rs`; see the parent module docs).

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
use super::easing::*;
use super::preference::*;
use super::presence::*;
use super::transition::*;
use super::*;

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
pub(super) struct AnimationControl {
    pub(super) generation: u64,
    pub(super) paused: bool,
    pub(super) cancelled: bool,
    pub(super) reversed: bool,
    pub(super) speed_override: Option<f32>,
    pub(super) seek_to: Option<Duration>,
    pub(super) playback: AnimationPlayback,
    pub(super) progress: f32,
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
    pub(super) control: Rc<RefCell<AnimationControl>>,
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
