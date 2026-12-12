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

use gpui::{App, Bounds, FocusHandle, Pixels, Window, WindowId};
use std::cell::RefCell;
use std::collections::HashMap;

/// Reusable focus behaviour defaults (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent focus-behaviour flags
pub struct FocusConfig {
    /// Restore the pre-overlay focus when a modal scope closes.
    pub restore_on_close: bool,
    /// Tab/arrow keyboard navigation is active (master switch for
    /// roving helpers; GPUI's own tab stops always apply).
    pub keyboard_navigation: bool,
    /// Show focus-visible indicators for keyboard focus.
    pub focus_visible: bool,
    /// Directional (spatial) arrow navigation enabled.
    pub directional_navigation: bool,
    /// Wrap around at edges during spatial navigation.
    pub wrap_navigation: bool,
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
            directional_navigation: true,
            wrap_navigation: true,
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

    /// Directional (spatial) navigation.
    #[must_use]
    pub const fn directional_navigation(mut self, value: bool) -> FocusConfig {
        self.directional_navigation = value;
        self
    }

    /// Wrap around edges during spatial navigation.
    #[must_use]
    pub const fn wrap_navigation(mut self, value: bool) -> FocusConfig {
        self.wrap_navigation = value;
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
pub fn push_scope(window: &Window, name: impl Into<String>, handles: Vec<FocusHandle>) -> usize {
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
#[must_use]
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
pub fn cycle(window: &mut Window, cx: &mut App, forward: bool) -> bool {
    let window_id = window.window_handle().window_id();
    let (handles, _name) = FOCUS_STATE.with(|state| {
        let map = state.borrow();
        match map.get(&window_id).and_then(|state| state.scopes.last()) {
            Some(scope) if !scope.handles.is_empty() => (scope.handles.clone(), scope.name.clone()),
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
    handles[next].focus(window, cx);
    track(window, &handles[next]);
    true
}

/// Focus the `index`-th handle of the top scope (clamped).
pub fn focus_index(window: &mut Window, cx: &mut App, index: usize) -> bool {
    let window_id = window.window_handle().window_id();
    let handle = FOCUS_STATE.with(|state| {
        let map = state.borrow();
        map.get(&window_id)
            .and_then(|state| state.scopes.last())
            .and_then(|scope| scope.handles.get(index).cloned())
    });
    match handle {
        Some(handle) => {
            handle.focus(window, cx);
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

/// Cardinal direction for spatial navigation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    /// Left.
    Left,
    /// Right.
    Right,
    /// Up.
    Up,
    /// Down.
    Down,
}

impl Direction {
    /// Parse a GPUI key name (`left|right|up|down`).
    #[must_use]
    pub fn from_key_name(key: &str) -> Option<Direction> {
        Some(match key {
            "left" => Direction::Left,
            "right" => Direction::Right,
            "up" => Direction::Up,
            "down" => Direction::Down,
            _ => return None,
        })
    }
}

/// Reusable directional-navigation policy (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NavigationConfig {
    /// Master switch for spatial navigation helpers.
    pub enabled: bool,
    /// Wrap around at edges.
    pub wrap: bool,
    /// Skip disabled/hidden candidates.
    pub skip_disabled: bool,
}

impl Default for NavigationConfig {
    fn default() -> NavigationConfig {
        NavigationConfig::new()
    }
}

impl NavigationConfig {
    /// Defaults: enabled, wrap on, skip disabled on.
    #[must_use]
    pub const fn new() -> NavigationConfig {
        NavigationConfig {
            enabled: true,
            wrap: true,
            skip_disabled: true,
        }
    }

    /// Master switch.
    #[must_use]
    pub const fn enabled(mut self, value: bool) -> NavigationConfig {
        self.enabled = value;
        self
    }

    /// Wrap at edges.
    #[must_use]
    pub const fn wrap(mut self, value: bool) -> NavigationConfig {
        self.wrap = value;
        self
    }

    /// Skip disabled/hidden candidates.
    #[must_use]
    pub const fn skip_disabled(mut self, value: bool) -> NavigationConfig {
        self.skip_disabled = value;
        self
    }
}

/// Pick the spatial successor index in `candidates` (bounds +
/// enabled flag) moving `direction` from `current` bounds
/// (`None` = no current focus). Pure geometry: real (possibly
/// transformed) bounds feed the scoring, perpendicular distance
/// is weighted double (nearest-direction wins over nearest-overall).
#[must_use]
pub fn spatial_next(
    current: Option<Bounds<Pixels>>,
    direction: Direction,
    wrap: bool,
    candidates: &[(Bounds<Pixels>, bool)],
) -> Option<usize> {
    let enabled: Vec<usize> = candidates
        .iter()
        .enumerate()
        .filter(|(_, (_, enabled))| *enabled)
        .map(|(index, _)| index)
        .collect();
    if enabled.is_empty() {
        return None;
    }
    let center = |bounds: &Bounds<Pixels>| {
        let c = bounds.center();
        (f32::from(c.x), f32::from(c.y))
    };
    let primary = |bounds: &Bounds<Pixels>| {
        let (x, y) = center(bounds);
        match direction {
            Direction::Left | Direction::Right => x,
            Direction::Up | Direction::Down => y,
        }
    };
    let secondary = |bounds: &Bounds<Pixels>| {
        let (x, y) = center(bounds);
        match direction {
            Direction::Left | Direction::Right => y,
            Direction::Up | Direction::Down => x,
        }
    };
    let forward = matches!(direction, Direction::Right | Direction::Down);
    let Some(current_bounds) = current else {
        // No current: enter from the leading edge.
        let mut ordered = enabled.clone();
        ordered.sort_by(|&a, &b| {
            let (pa, pb) = (primary(&candidates[a].0), primary(&candidates[b].0));
            let (sa, sb) = (secondary(&candidates[a].0), secondary(&candidates[b].0));
            if forward {
                pa.partial_cmp(&pb)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal))
            } else {
                pb.partial_cmp(&pa)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal))
            }
        });
        return ordered.first().copied();
    };
    let (cx, cy) = center(&current_bounds);
    let mut best: Option<(f32, f32, usize)> = None;
    for &index in &enabled {
        let bounds = &candidates[index].0;
        let (x, y) = center(bounds);
        let (primary_delta, perp_delta) = match direction {
            Direction::Right => (x - cx, (y - cy).abs()),
            Direction::Left => (cx - x, (y - cy).abs()),
            Direction::Down => (y - cy, (x - cx).abs()),
            Direction::Up => (cy - y, (x - cx).abs()),
        };
        if primary_delta <= 0.0 {
            continue;
        }
        // Primary-axis gap (0 when ranges overlap on that axis).
        let gap = match direction {
            Direction::Right => f32::from(bounds.origin.x - current_bounds.right()).max(0.0),
            Direction::Left => f32::from(current_bounds.origin.x - bounds.right()).max(0.0),
            Direction::Down => f32::from(bounds.origin.y - current_bounds.bottom()).max(0.0),
            Direction::Up => f32::from(current_bounds.origin.y - bounds.bottom()).max(0.0),
        };
        let score = gap + perp_delta * 2.0;
        let entry = (score, perp_delta, index);
        if best.is_none_or(|current_best| entry < current_best) {
            best = Some(entry);
        }
    }
    if let Some((_, _, index)) = best {
        return Some(index);
    }
    if !wrap {
        return None;
    }
    // Wrap: extreme candidate on the opposite side.
    let mut ordered = enabled;
    ordered.sort_by(|&a, &b| {
        let (pa, pb) = (primary(&candidates[a].0), primary(&candidates[b].0));
        if forward {
            pa.partial_cmp(&pb).unwrap_or(std::cmp::Ordering::Equal)
        } else {
            pb.partial_cmp(&pa).unwrap_or(std::cmp::Ordering::Equal)
        }
    });
    ordered.first().copied()
}

/// Move focus spatially. `candidates` are (handle, bounds, enabled)
/// in tab order; when a focus scope is active, candidates are
/// filtered to its handles. Returns whether focus moved.
pub fn spatial_focus(
    window: &mut Window,
    cx: &mut App,
    direction: Direction,
    wrap: bool,
    candidates: &[(FocusHandle, Bounds<Pixels>, bool)],
) -> bool {
    let window_id = window.window_handle().window_id();
    let scope_ids: Vec<gpui::FocusId> = FOCUS_STATE.with(|state| {
        state
            .borrow()
            .get(&window_id)
            .and_then(|state| state.scopes.last())
            .map_or_default(|scope| {
                scope
                    .handles
                    .iter()
                    .map(gpui::FocusHandle::focus_id)
                    .collect()
            })
    });
    let filtered: Vec<(FocusHandle, Bounds<Pixels>, bool)> = candidates
        .iter()
        .filter(|(handle, _, _)| scope_ids.is_empty() || scope_ids.contains(&handle.focus_id()))
        .cloned()
        .collect();
    if filtered.is_empty() {
        return false;
    }
    let current = filtered
        .iter()
        .find(|(handle, _, _)| handle.is_focused(window))
        .map(|(_, bounds, _)| *bounds);
    let simple: Vec<(Bounds<Pixels>, bool)> = filtered
        .iter()
        .map(|(_, bounds, enabled)| (*bounds, *enabled))
        .collect();
    let Some(index) = spatial_next(current, direction, wrap, &simple) else {
        return false;
    };
    let handle = filtered[index].0.clone();
    handle.focus(window, cx);
    track(window, &handle);
    true
}

/// Handle an arrow key spatially from the active config
/// (`[focus]`): returns `true` when the key was consumed.
/// Text-editing components keep their own arrow behaviour by
/// handling keys before calling this (or not calling it).
pub fn handle_directional_key(
    window: &mut Window,
    cx: &mut App,
    key: &str,
    candidates: &[(FocusHandle, Bounds<Pixels>, bool)],
) -> bool {
    let config = crate::config::current().focus;
    if !config.directional_navigation {
        return false;
    }
    let Some(direction) = Direction::from_key_name(key) else {
        return false;
    };
    spatial_focus(window, cx, direction, config.wrap_navigation, candidates)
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
