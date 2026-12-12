//! Frame-generation lifecycle for PlainUI's path-keyed
//! registries (container measurements, tooltip shared state).
//!
//! GPUI drops per-element state when an element leaves the tree,
//! but cross-element registries keyed by element-id path have no
//! such hook. Instead they are generation-swept: a recurring
//! `Window::on_next_frame` callback (registered once per window,
//! from any registry touch point) advances a monotonic frame
//! generation and sweeps registries, dropping entries not touched
//! within the last frame — i.e. exactly the containers/tooltips
//! that stopped rendering. Live entries are touched every frame
//! they render, so active state is never evicted by caps (the
//! FIFO caps remain only as unbounded-growth backstops).

use gpui::{ElementId, Window};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;

thread_local! {
    static FRAME_GENERATION: Cell<u64> = const { Cell::new(0) };
    static REGISTERED_WINDOWS: RefCell<HashSet<gpui::WindowId>> =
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

/// Current frame generation (incremented once per rendered frame
/// per registered window; monotonic across windows is fine —
/// registries only compare relative age).
#[must_use]
pub(crate) fn current_generation() -> u64 {
    FRAME_GENERATION.with(std::cell::Cell::get)
}

/// Register the recurring frame sweep for `window`'s frames
/// (idempotent). Call from any per-frame touch point
/// (prepaint). The callback re-registers itself each frame while
/// the window lives; cost is one hashset probe per call site.
pub(crate) fn touch_frame(window: &Window) {
    let id = window.window_handle().window_id();
    let inserted = REGISTERED_WINDOWS.with(|set| set.borrow_mut().insert(id));
    if inserted {
        register_sweep(window);
    }
}

fn register_sweep(window: &Window) {
    window.on_next_frame(|window, _cx| {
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
        // Recur: keep sweeping for this window's lifetime.
        register_sweep(window);
    });
}
