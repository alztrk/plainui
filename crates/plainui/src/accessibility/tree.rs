//! tree (split from `mod.rs`; see the parent module docs).

use gpui::{Bounds, ElementId, Pixels, Window, WindowId};
use std::cell::RefCell;
use std::collections::HashMap;

use super::config::*;
use super::queries::*;

/// One node of the live accessibility tree snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct AccessibilityNode {
    /// Owning window.
    pub window: WindowId,
    /// Element path (stable identity within the window).
    pub path: Vec<ElementId>,
    /// Resolved semantics.
    pub info: AccessibilityInfo,
    /// Screen-space bounds (transform applied).
    pub bounds: Bounds<Pixels>,
    /// Whether the tracked focus handle was focused at last paint.
    pub focused: bool,
    /// Whether the component carries a focus handle at all.
    pub focusable: bool,
}

#[derive(Default)]
pub(super) struct WindowAccessibilityTree {
    pub(super) nodes: Vec<AccessibilityNode>,
    /// O(1) lookup by element-id path into `nodes` (`Vec<ElementId>`
    /// borrows as `&[ElementId]`, keeping per-frame hits allocation-free).
    pub(super) index_by_path: HashMap<Vec<ElementId>, usize>,
}

impl WindowAccessibilityTree {
    fn rebuild_index(&mut self) {
        self.index_by_path.clear();
        self.index_by_path.reserve(self.nodes.len());
        for (idx, node) in self.nodes.iter().enumerate() {
            self.index_by_path.insert(node.path.clone(), idx);
        }
    }
}

thread_local! {
    /// Nodes grouped by window with an O(1) path index. Per-frame
    /// registration hits are allocation-free and avoid O(N²) linear
    /// scans across large trees.
    pub(super) static ACCESSIBILITY_REGISTRY: RefCell<HashMap<WindowId, WindowAccessibilityTree>> =
        RefCell::new(HashMap::new());
    /// Windows whose tree changed since the last UIA snapshot
    /// publish (dirty tracking: unchanged trees skip the build).
    pub(super) static UIA_DIRTY: RefCell<std::collections::HashSet<WindowId>> =
        RefCell::new(std::collections::HashSet::new());
    /// Windows that have published at least one snapshot.
    pub(super) static UIA_SYNCED: RefCell<std::collections::HashSet<WindowId>> =
        RefCell::new(std::collections::HashSet::new());
}

pub(super) fn mark_uia_dirty(window_id: WindowId) {
    UIA_DIRTY.with(|dirty| {
        dirty.borrow_mut().insert(window_id);
    });
}

pub(super) fn same_semantics(a: &AccessibilityInfo, b: &AccessibilityInfo) -> bool {
    a.role == b.role
        && a.name == b.name
        && a.description == b.description
        && a.labelled_by == b.labelled_by
        && a.described_by == b.described_by
        && a.error_description == b.error_description
        && a.hidden == b.hidden
        && a.decorative == b.decorative
        && a.required == b.required
        && a.invalid == b.invalid
        && a.read_only == b.read_only
        && a.expanded == b.expanded
        && a.selected == b.selected
        && a.checked == b.checked
        && a.current == b.current
        && a.indeterminate == b.indeterminate
        && a.selection_required == b.selection_required
        && a.can_select_multiple == b.can_select_multiple
        && a.disabled == b.disabled
        && a.value_text == b.value_text
        && a.value_min == b.value_min
        && a.value_max == b.value_max
        && a.value_now == b.value_now
        && a.text_value == b.text_value
        && a.selection_start == b.selection_start
        && a.selection_end == b.selection_end
        && a.scroll_offset_x == b.scroll_offset_x
        && a.scroll_offset_y == b.scroll_offset_y
        && a.scroll_viewport_width == b.scroll_viewport_width
        && a.scroll_viewport_height == b.scroll_viewport_height
        && a.scroll_content_width == b.scroll_content_width
        && a.scroll_content_height == b.scroll_content_height
        && a.grid_row == b.grid_row
        && a.grid_column == b.grid_column
        && a.grid_row_span == b.grid_row_span
        && a.grid_column_span == b.grid_column_span
        && a.focus_visible_style == b.focus_visible_style
}

/// Register/update one node's info + bounds from paint. When the
/// node is unchanged this costs one slice comparison and a
/// generation touch (no allocation, no clone).
pub(crate) fn register_node(
    window: &Window,
    path: &[ElementId],
    info: &AccessibilityInfo,
    bounds: Bounds<Pixels>,
    focused: bool,
    focusable: bool,
) {
    if !info.should_register() {
        return;
    }
    let window_id = window.window_handle().window_id();
    let generation = crate::lifecycle::current_generation();
    ACCESSIBILITY_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let tree = registry.entry(window_id).or_default();
        if let Some(&idx) = tree.index_by_path.get(path)
            && let Some(existing) = tree.nodes.get_mut(idx)
        {
            existing.info.generation = generation;
            if existing.bounds != bounds
                || existing.focused != focused
                || existing.focusable != focusable
                || !same_semantics(&existing.info, info)
            {
                let mut updated = info.clone();
                updated.generation = generation;
                existing.info = updated;
                existing.bounds = bounds;
                existing.focused = focused;
                existing.focusable = focusable;
                mark_uia_dirty(window_id);
            }
            return;
        }
        let mut info = info.clone();
        info.generation = generation;
        mark_uia_dirty(window_id);
        let idx = tree.nodes.len();
        let owned_path = path.to_vec();
        tree.index_by_path.insert(owned_path.clone(), idx);
        tree.nodes.push(AccessibilityNode {
            window: window_id,
            path: owned_path,
            info,
            bounds,
            focused,
            focusable,
        });
    });
}

/// Frame-generation sweep (called from the lifecycle callback):
/// drop nodes whose components stopped rendering.
pub(crate) fn sweep_accessibility(generation: u64) {
    ACCESSIBILITY_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let mut changed_windows = Vec::new();
        registry.retain(|&id, tree| {
            let len_before = tree.nodes.len();
            tree.nodes
                .retain(|node| generation.saturating_sub(node.info.generation) <= 1);
            let len_after = tree.nodes.len();
            if len_after != len_before {
                changed_windows.push(id);
                if len_after > 0 {
                    tree.rebuild_index();
                }
            }
            len_after > 0
        });
        for id in changed_windows {
            mark_uia_dirty(id);
        }
    });
}

/// Snapshot of one window's accessibility tree, ordered
/// deterministically (parent paths before children, then path
/// order). Used by the showcase inspector and future native
/// providers; cost is O(n log n) per call, never per frame unless
/// the caller asks.
#[must_use]
pub fn accessibility_tree(window_id: WindowId) -> Vec<AccessibilityNode> {
    let nodes: Vec<AccessibilityNode> = ACCESSIBILITY_REGISTRY.with(|registry| {
        registry
            .borrow()
            .get(&window_id)
            .map_or_default(|tree| tree.nodes.clone())
    });
    let mut keyed: Vec<(usize, String, AccessibilityNode)> = nodes
        .into_iter()
        .map(|node| {
            let len = node.path.len();
            let key = path_key(&node.path);
            (len, key, node)
        })
        .collect();
    keyed.sort_by(|(len_a, key_a, _), (len_b, key_b, _)| {
        len_a.cmp(len_b).then_with(|| key_a.cmp(key_b))
    });
    keyed.into_iter().map(|(_, _, node)| node).collect()
}

#[cfg(test)]
#[allow(clippy::module_inception)] // Rust test-module convention
mod tests {
    use super::super::SemanticRole;
    use super::super::role::AriaCurrent;
    use super::*;

    // T3.9: a `current` (aria-current) change must be a semantic
    // change so `register_node` marks the window UIA-dirty.
    #[test]
    fn current_change_makes_semantics_differ() {
        let base = AccessibilityInfo::for_role(SemanticRole::Link);
        let current = AccessibilityInfo::for_role(SemanticRole::Link).current(AriaCurrent::Page);
        assert!(same_semantics(&base, &base));
        assert!(
            !same_semantics(&base, &current),
            "None -> Some(Page) must differ"
        );
        assert!(same_semantics(&current, &current.clone()));
    }
}
