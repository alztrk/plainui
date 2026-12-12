//! Frame-generation lifecycle for PlainUI's path-keyed
//! registries (container measurements, tooltip shared state).
//!
//! GPUI drops per-element state when an element leaves the tree,
//! but cross-element registries keyed by element-id path have no
//! such hook. Instead they are generation-swept: each painted frame
//! that touches a registry schedules a one-shot `Window::on_next_frame`
//! sweep (`FRAME_SWEEP_PENDING`) which advances a monotonic frame
//! generation and sweeps registries, dropping entries not touched
//! within the last frame — i.e. exactly the containers/tooltips
//! that stopped rendering. When the window stops painting, no new
//! sweep is scheduled and the window stays completely idle.

use gpui::{ElementId, Window, WindowId};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;

thread_local! {
    static FRAME_GENERATION: Cell<u64> = const { Cell::new(0) };
    static FRAME_SWEEP_PENDING: RefCell<HashSet<WindowId>> =
        RefCell::new(HashSet::new());
}

/// Stable string key for an element-id path (the shared identity
/// format for path-keyed registries: accessibility tree, container
/// measurements, scrollbar publish state, semantic actions).
#[must_use]
pub(crate) fn path_key(path: &[ElementId]) -> String {
    path.iter()
        .map(std::string::ToString::to_string)
        .collect::<Vec<_>>()
        .join("/")
}

/// Current frame generation (incremented once per painted frame
/// that schedules a sweep; monotonic across windows is fine —
/// registries only compare relative age).
#[must_use]
pub(crate) fn current_generation() -> u64 {
    FRAME_GENERATION.with(std::cell::Cell::get)
}

/// Schedule a one-shot post-frame sweep for `window` (coalesced per
/// painted frame). Call from any per-frame touch point (prepaint).
/// Once the sweep fires it does NOT re-register itself, so idle
/// windows incur zero vsync wakeups.
pub(crate) fn touch_frame(window: &Window) {
    let id = window.window_handle().window_id();
    let inserted = FRAME_SWEEP_PENDING.with(|set| set.borrow_mut().insert(id));
    if inserted {
        schedule_sweep(window, id);
    }
}

/// Drop pending-sweep tracking for a closed window.
pub(crate) fn clear_window(window_id: WindowId) {
    FRAME_SWEEP_PENDING.with(|set| {
        set.borrow_mut().remove(&window_id);
    });
}

fn schedule_sweep(window: &Window, window_id: WindowId) {
    window.on_next_frame(move |window, _cx| {
        FRAME_SWEEP_PENDING.with(|set| {
            set.borrow_mut().remove(&window_id);
        });
        FRAME_GENERATION.with(|cell| cell.set(cell.get() + 1));
        let generation = current_generation();
        crate::responsive::sweep_containers(generation);
        crate::responsive::sweep_observers(generation);
        crate::responsive::sweep_peers(generation);
        crate::components::tooltip::sweep_tooltips(generation);
        crate::accessibility::sweep_accessibility(generation);
        crate::semantic_actions::sweep_semantic_actions(generation);
        crate::accessibility::sync_uia_snapshot(window);
        crate::focus::sweep_focus(generation);
        crate::overlay::sweep_overlays(generation);
        crate::components::toast::sweep_toasts(generation);
    });
}
