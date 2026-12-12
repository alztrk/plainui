//! preference (split from `mod.rs`; see the parent module docs).

use std::sync::atomic::{AtomicBool, Ordering};

use super::easing::*;

/// Cached result of the most recent GPUI `App::reduce_motion()`
/// observation so context-less [`MotionPreference::effective`] calls
/// reflect the app-wide setting across all platforms.
static APP_REDUCE_MOTION: AtomicBool = AtomicBool::new(false);

/// Synchronize the cached GPUI reduced-motion flag from `cx`.
pub(crate) fn sync_app_reduce_motion(cx: &gpui::App) -> bool {
    let reduced = cx.reduce_motion();
    APP_REDUCE_MOTION.store(reduced, Ordering::Relaxed);
    reduced
}

/// How much motion is allowed (reduced-motion policy).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum MotionPreference {
    /// Follow the system preference. Queries GPUI's
    /// [`gpui::App::reduce_motion`] (cross-platform, via
    /// [`Self::effective_in`] or cached after app init/draw), falls
    /// back to Windows' native `SPI_GETCLIENTAREAANIMATION` setting
    /// when called without an `App`, and honours the
    /// `PLAINUI_REDUCED_MOTION` environment override everywhere.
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
    /// Effective mode: `Full`, `Reduced`, or `Disabled` semantics
    /// (uses the last synchronized `App::reduce_motion` value plus
    /// the OS/env queries when an `&App` is not in scope).
    #[must_use]
    pub fn effective(self) -> MotionPreference {
        match self {
            MotionPreference::System => {
                if std::env::var_os("PLAINUI_REDUCED_MOTION").is_some()
                    || APP_REDUCE_MOTION.load(Ordering::Relaxed)
                    || native_reduced_motion()
                {
                    MotionPreference::Reduced
                } else {
                    MotionPreference::Full
                }
            }
            other => other,
        }
    }

    /// Effective mode evaluated against GPUI's live
    /// [`gpui::App::reduce_motion`] state (preferred whenever `cx`
    /// is available, and also refreshes the cached value for
    /// [`Self::effective`]).
    #[must_use]
    pub fn effective_in(self, cx: &gpui::App) -> MotionPreference {
        let app_reduced = sync_app_reduce_motion(cx);
        match self {
            MotionPreference::System => {
                if std::env::var_os("PLAINUI_REDUCED_MOTION").is_some()
                    || app_reduced
                    || native_reduced_motion()
                {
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

    /// Whether animations should run at all, evaluated against `cx`.
    #[must_use]
    pub fn animations_enabled_in(self, cx: &gpui::App) -> bool {
        !matches!(self.effective_in(cx), MotionPreference::Disabled)
    }
}

/// Native reduced-motion fallback for context-less [`MotionPreference::effective`]
/// calls on Windows before or outside a GPUI `App` (queries
/// `SPI_GETCLIENTAREAANIMATION` without adding the `windows` crate as
/// a direct dependency). On non-Windows targets GPUI's
/// `App::reduce_motion` and `PLAINUI_REDUCED_MOTION` drive `System`.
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
