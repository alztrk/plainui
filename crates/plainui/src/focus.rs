//! Window-scoped focus management on top of GPUI's `FocusHandle`
//! system (no parallel focus state: GPUI owns the actual focus;
//! this module only remembers scopes/history so overlays can trap
//! and restore, and so navigation helpers share one implementation).
//!
//! Lifecycle: scopes are pushed/popped by overlay components;
//! `lifecycle` sweeps drop stale history entries when components
//! unmount (generation-touched during paint via
//! [`crate::accessibility`] registration / explicit `track` calls).
//! All state is keyed by `WindowId` — windows never interfere.

use gpui::{FocusHandle, Window, WindowId};
use std::cell::RefCell;
use std::collections::HashMap;

/// Reusable focus behaviour defaults (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusConfig {
    /// Restore the pre-overlay focus when a modal scope closes.
    pub restore_on_close: bool,
    /// Tab/arrow keyboard navigation is active (master switch for
    /// roving helpers; GPUI's own tab stops always apply).
    pub keyboard_navigation: bool,
    /// Show focus-visible indicators for keyboard focus.
    pub focus_visible: bool,
}

impl Default for FocusConfig {
    fn default() -> FocusConfig {
        FocusConfig::new()
    }
}

impl FocusConfig {
    /// Defaults: restore on close, keyboard navigation on,
    /// focus-visible on.
    #[must_use]
    pub const fn new() -> FocusConfig {
        FocusConfig {
            restore_on_close: true,
            keyboard_navigation: true,
            focus_visible: true,
        }
    }

    /// Restore focus on scope close.
    #[must_use]
    pub const fn restore_on_close(mut self, value: bool) -> FocusConfig {
        self.restore_on_close = value;
        self
    }

    /// Keyboard navigation master switch.
    #[must_use]
    pub const fn keyboard_navigation(mut self, value: bool) -> FocusConfig {
        self.keyboard_navigation = value;
        self
    }

    /// Focus-visible indicators.
    #[must_use]
    pub const fn focus_visible(mut self, value: bool) -> FocusConfig {
        self.focus_visible = value;
        self
    }
}

/// Reusable focus-trap behaviour for modal overlays (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FocusTrapConfig {
    /// Trap Tab navigation inside the scope while active.
    pub enabled: bool,
    /// Restore previous focus on close.
    pub restore_on_close: bool,
    /// Index of the handle to focus on open (0 = first); clamped.
    pub initial_index: usize,
}

impl Default for FocusTrapConfig {
    fn default() -> FocusTrapConfig {
        FocusTrapConfig::new()
    }
}

impl FocusTrapConfig {
    /// Defaults: enabled, restore on close, initial focus first.
    #[must_use]
    pub const fn new() -> FocusTrapConfig {
        FocusTrapConfig {
            enabled: true,
            restore_on_close: true,
            initial_index: 0,
        }
    }

    /// Enable/disable trapping.
    #[must_use]
    pub const fn enabled(mut self, value: bool) -> FocusTrapConfig {
        self.enabled = value;
        self
    }

    /// Restore focus on close.
    #[must_use]
    pub const fn restore_on_close(mut self, value: bool) -> FocusTrapConfig {
        self.restore_on_close = value;
        self
    }

    /// Initial focus index within the scope.
    #[must_use]
    pub const fn initial_index(mut self, value: usize) -> FocusTrapConfig {
        self.initial_index = value;
        self
    }
}

#[derive(Clone)]
struct FocusScope {
    name: String,
    handles: Vec<FocusHandle>,
    previous: Option<FocusHandle>,
    generation: u64,
}

#[derive(Default)]
struct WindowFocusState {
    scopes: Vec<FocusScope>,
    history: Vec<FocusHandle>,
    last: Option<FocusHandle>,
    last_generation: u64,
}

thread_local! {
    static FOCUS_STATE: RefCell<HashMap<WindowId, WindowFocusState>> =
        RefCell::new(HashMap::new());
}

/// Hard cap for focus history (backstop; live entries are the
/// most recent handles only).
const HISTORY_CAP: usize = 64;

fn with_state<R>(window_id: WindowId, f: impl FnOnce(&mut WindowFocusState) -> R) -> R {
    FOCUS_STATE.with(|state| {
        let mut map = state.borrow_mut();
        f(map.entry(window_id).or_default())
    })
}

/// Record that `handle` currently holds focus (call from paint-time
/// focus checks). History is capped; only changes are recorded.
pub fn track(window: &Window, handle: &FocusHandle) {
    let window_id = window.window_handle().window_id();
    let generation = crate::lifecycle::current_generation();
    with_state(window_id, |state| {
        state.last_generation = generation;
        let same = state
            .last
            .as_ref()
            .is_some_and(|last| last.focus_id() == handle.focus_id());
        if !same {
            state.history.push(handle.clone());
            if state.history.len() > HISTORY_CAP {
                let excess = state.history.len() - HISTORY_CAP;
                state.history.drain(0..excess);
            }
            state.last = Some(handle.clone());
        }
    });
}

/// The most recently tracked focused handle for this window.
#[must_use]
pub fn last_focused(window: &Window) -> Option<FocusHandle> {
    let window_id = window.window_handle().window_id();
    FOCUS_STATE.with(|state| {
        state
            .borrow()
            .get(&window_id)
            .and_then(|state| state.last.clone())
    })
}

/// Push a focus scope (overlay open). `previous` is captured from
/// the tracked focus at push time for later restoration.
pub fn push_scope(
    window: &Window,
    name: impl Into<String>,
    handles: Vec<FocusHandle>,
) -> usize {
    let window_id = window.window_handle().window_id();
    let generation = crate::lifecycle::current_generation();
    let previous = last_focused(window);
    with_state(window_id, |state| {
        state.last_generation = generation;
        state.scopes.push(FocusScope {
            name: name.into(),
            handles,
            previous,
            generation,
        });
        state.scopes.len()
    })
}

/// Pop the top scope (overlay close); returns the handle to
/// restore (the scope's captured previous focus), if any.
pub fn pop_scope(window: &Window) -> Option<FocusHandle> {
    let window_id = window.window_handle().window_id();
    FOCUS_STATE.with(|state| {
        state
            .borrow_mut()
            .get_mut(&window_id)
            .and_then(|state| state.scopes.pop())
            .and_then(|scope| scope.previous)
    })
}

/// Number of active scopes for this window (nested overlays).
#[must_use]
pub fn scope_depth(window: &Window) -> usize {
    let window_id = window.window_handle().window_id();
    FOCUS_STATE.with(|state| {
        state
            .borrow()
            .get(&window_id)
            .map_or(0, |state| state.scopes.len())
    })
}

/// Move focus within the top scope (Tab trap cycling). Returns
/// whether focus moved. Disabled items are skipped by callers
/// filtering `handles` at scope creation (handles are cloned, so
/// disabled state is the caller's snapshot — see `ACCESSIBILITY.md`).
pub fn cycle(window: &mut Window, forward: bool) -> bool {
    let window_id = window.window_handle().window_id();
    let (handles, _name) = FOCUS_STATE.with(|state| {
        let map = state.borrow();
        match map.get(&window_id).and_then(|state| state.scopes.last()) {
            Some(scope) if !scope.handles.is_empty() => {
                (scope.handles.clone(), scope.name.clone())
            }
            _ => (Vec::new(), String::new()),
        }
    });
    if handles.is_empty() {
        return false;
    }
    let current = handles.iter().position(|h| h.is_focused(window));
    let next = match current {
        Some(index) => {
            if forward {
                (index + 1) % handles.len()
            } else if index == 0 {
                handles.len() - 1
            } else {
                index - 1
            }
        }
        None => {
            if forward {
                0
            } else {
                handles.len() - 1
            }
        }
    };
    handles[next].focus(window);
    track(window, &handles[next]);
    true
}

/// Focus the `index`-th handle of the top scope (clamped).
pub fn focus_index(window: &mut Window, index: usize) -> bool {
    let window_id = window.window_handle().window_id();
    let handle = FOCUS_STATE.with(|state| {
        let map = state.borrow();
        map.get(&window_id)
            .and_then(|state| state.scopes.last())
            .and_then(|scope| scope.handles.get(index).cloned())
    });
    match handle {
        Some(handle) => {
            handle.focus(window);
            track(window, &handle);
            true
        }
        None => false,
    }
}

/// Drop all focus state for a window (window-close cleanup).
pub fn clear_window(window_id: WindowId) {
    FOCUS_STATE.with(|state| {
        state.borrow_mut().remove(&window_id);
    });
}

/// Lifecycle sweep: drop windows whose focus state went untouched
/// (closed windows), and scopes from unmounted overlays.
pub(crate) fn sweep_focus(generation: u64) {
    FOCUS_STATE.with(|state| {
        let mut map = state.borrow_mut();
        map.retain(|_, state| generation.saturating_sub(state.last_generation) <= 1);
        for state in map.values_mut() {
            state
                .scopes
                .retain(|scope| generation.saturating_sub(scope.generation) <= 1);
        }
    });
}

/// Shared roving-index math for menus/tabs/radio groups/select:
/// arrows move (wrapping), Home/End jump, PageUp/PageDown step by
/// ten (clamped). Returns `None` for unrelated keys or empty lists.
#[must_use]
pub fn roving_index(current: usize, len: usize, key: &str) -> Option<usize> {
    if len == 0 {
        return None;
    }
    let current = current.min(len - 1);
    Some(match key {
        "down" | "right" => (current + 1) % len,
        "up" | "left" => {
            if current == 0 {
                len - 1
            } else {
                current - 1
            }
        }
        "home" => 0,
        "end" => len - 1,
        "pageup" => current.saturating_sub(10),
        "pagedown" => (current + 10).min(len - 1),
        _ => return None,
    })
}
