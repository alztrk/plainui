//! Native Pointer Capture Engine (general-purpose drag infra).
//!
//! GPUI captures the mouse on every Windows mouse-down, which
//! already delivers moves outside the window to the window. This
//! engine adds explicit *ownership* on top: one owner per window
//! (drawer drags, slider/scrollbar drags, future drag-and-drop,
//! canvas/docking compositions), expected-release tracking, and
//! cleanup when capture is lost unexpectedly (stolen by another
//! window/app, deactivation, destruction) or cancelled with
//! Escape. Drag state never sticks: every loss path clears the
//! owner entry and invokes the owner's cleanup closure.
//!
//! Coordinate note: captured moves arrive as normal GPUI mouse
//! events in window-logical coordinates (possibly outside the
//! viewport bounds, including negative), already DPI-scaled by
//! the platform layer; transformed components keep localizing
//! through their captured paint transforms as before.

use gpui::{App, Window, WindowId};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Cleanup invoked when capture is lost or cancelled.
pub type CaptureLostHandler = Rc<dyn Fn(&mut Window, &mut App)>;

struct CaptureEntry {
    owner: String,
    on_lost: CaptureLostHandler,
}

thread_local! {
    static CAPTURES: RefCell<HashMap<WindowId, CaptureEntry>> = RefCell::new(HashMap::new());
    static INSTALLED_WINDOWS: RefCell<HashSet<WindowId>> = RefCell::new(HashSet::new());
}

fn ensure_lost_handler_installed(window: &mut Window) {
    let window_id = window.window_handle().window_id();
    let fresh = INSTALLED_WINDOWS.with(|installed| installed.borrow_mut().insert(window_id));
    if !fresh {
        return;
    }
    window.set_pointer_capture_lost_handler(Rc::new(|window: &mut Window, cx: &mut App| {
        let window_id = window.window_handle().window_id();
        let entry = CAPTURES.with(|captures| captures.borrow_mut().remove(&window_id));
        if let Some(entry) = entry {
            (entry.on_lost)(window, cx);
        }
    }));
}

/// Acquire pointer capture for `owner` (one owner per window).
/// Returns `false` when another owner already holds capture or
/// the window already has an owner. The `on_lost` closure runs
/// exactly once if capture is lost unexpectedly or cancelled via
/// [`cancel`]; normal release via [`release`] does not call it.
pub fn acquire(
    window: &mut Window,
    owner: impl Into<String>,
    on_lost: impl Fn(&mut Window, &mut App) + 'static,
) -> bool {
    ensure_lost_handler_installed(window);
    let window_id = window.window_handle().window_id();
    let owner = owner.into();
    let taken = CAPTURES.with(|captures| {
        let mut captures = captures.borrow_mut();
        if captures.contains_key(&window_id) {
            return true;
        }
        captures.insert(
            window_id,
            CaptureEntry {
                owner: owner.clone(),
                on_lost: Rc::new(on_lost),
            },
        );
        false
    });
    if taken {
        return false;
    }
    window.request_pointer_capture();
    true
}

/// Release capture held by `owner` (expected release; the lost
/// handler is *not* invoked). Returns whether this call owned it.
pub fn release(window: &mut Window, owner: &str) -> bool {
    let window_id = window.window_handle().window_id();
    let removed = CAPTURES.with(|captures| {
        let mut captures = captures.borrow_mut();
        match captures.get(&window_id) {
            Some(entry) if entry.owner == owner => {
                captures.remove(&window_id);
                true
            }
            _ => false,
        }
    });
    if removed {
        window.release_pointer_capture();
    }
    removed
}

/// Cancel capture held by `owner`: releases natively and invokes
/// the owner's lost/cleanup closure (e.g. Escape during a drag).
pub fn cancel(window: &mut Window, cx: &mut App, owner: &str) -> bool {
    let window_id = window.window_handle().window_id();
    let entry = CAPTURES.with(|captures| {
        let mut captures = captures.borrow_mut();
        match captures.get(&window_id) {
            Some(entry) if entry.owner == owner => captures.remove(&window_id),
            _ => None,
        }
    });
    match entry {
        Some(entry) => {
            window.release_pointer_capture();
            (entry.on_lost)(window, cx);
            true
        }
        None => false,
    }
}

/// Whether `owner` currently holds capture on this window.
#[must_use]
pub fn is_owner(window: &Window, owner: &str) -> bool {
    let window_id = window.window_handle().window_id();
    CAPTURES.with(|captures| {
        captures
            .borrow()
            .get(&window_id)
            .is_some_and(|entry| entry.owner == owner)
    })
}

/// Current capture owner for this window, if any.
#[must_use]
pub fn owner_of(window: &Window) -> Option<String> {
    let window_id = window.window_handle().window_id();
    CAPTURES.with(|captures| {
        captures
            .borrow()
            .get(&window_id)
            .map(|entry| entry.owner.clone())
    })
}

/// Drop bookkeeping for a closed window (called by owners on
/// teardown; the lost handler also clears on unexpected loss).
pub fn forget(window_id: WindowId) {
    CAPTURES.with(|captures| {
        captures.borrow_mut().remove(&window_id);
    });
    INSTALLED_WINDOWS.with(|installed| {
        installed.borrow_mut().retain(|id| *id != window_id);
    });
}
