//! preference (split from `mod.rs`; see the parent module docs).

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
use super::playback::*;
use super::presence::*;
use super::transition::*;
use super::*;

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
pub(super) fn native_reduced_motion() -> bool {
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
pub(super) fn native_reduced_motion() -> bool {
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
