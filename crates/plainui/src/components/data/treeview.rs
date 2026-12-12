//! TreeView: hierarchical items with indent guides, click and
//! keyboard expand/collapse, and controlled single selection.
//! TreeGrid (same file) reuses the exact flatten/expand core and
//! aligns the flattened rows to typed columns.
//!
//! Expansion state: effective expansion resolves as
//! handle override ([`TreeViewHandle`]) → controlled
//! `expanded_ids` → [`TreeItem::expanded`]. Toggling always
//! fires `on_toggle_expand(id, next)`; with a handle attached it
//! also records the override so the tree works uncontrolled.
//! Selection is controlled (`selected_id` + `on_select`) in
//! [`TreeView::new`]/[`TreeGrid::new`] mode. In uncontrolled
//! mode ([`TreeView::uncontrolled`]/[`TreeGrid::uncontrolled`])
//! the handle owns `selected_id` + `multi_selected` (stored
//! sorted/deduplicated) as well as the expansion overrides, and
//! wins over the `selected_id`/`multi_selected`/`expanded_ids`
//! props entirely (those props are ignored, including when the
//! handle selection is unset); interactions write through the
//! handle first and still fire the callbacks when set. Merely
//! attaching a handle via `.handle(..)` in controlled mode keeps
//! the historical expansion-only semantics (selection stays
//! prop-driven).
//! Optional multi-selection (`multiple` + `multi_selected` +
//! `on_multi_select`) toggles via Ctrl/Cmd+click or Ctrl+Space;
//! keyboard movement runs over the shared
//! [`crate::interaction::SelectionBehavior`] on the flattened rows.
//!
//! Accessibility: TreeView uses Tree/TreeItem (with
//! `selected`/`expanded` state exposed; Tree is registered as a
//! UIA selection container and TreeItem exposes SelectionItem +
//! Invoke, plus ExpandCollapse on parents via `expanded`).
//! TreeGrid deliberately keeps Grid/GridRow/GridCell for every
//! cell, including the tree column: the row wrapper owns the
//! semantic-action handler and the `GridItem` coordinates, so a
//! bare TreeItem cell (no handler, no Tree ancestor) would
//! advertise SelectionItem/ExpandCollapse without a dispatch
//! target on that node. TreeGrid stays a grid, not a tree, in
//! the accessibility tree.
//!
//! Rendering: TreeView and TreeGrid both virtualize the
//! flattened visible rows through GPUI `uniform_list` (like the
//! DataGrid body), so only visible rows build;
//! expansion/selection/keyboard semantics are unchanged.
//! TreeGrid's vertical list resolves the horizontal sizing the
//! same way DataGrid's does: the list sits inside the existing
//! fixed-total-width (`content_width`) wrapper inside
//! `overflow_x_scroll`, and each row carries that same
//! `content_width`, so the list's definite width and every
//! row's measured width are exactly the column total (the tree
//! column keeps its fixed px width) instead of fighting it.

use crate::accessibility::{
    AccessibilityInfo, SemanticRole, wrap_accessible, wrap_accessible_with_actions,
};
use crate::components::data::datagrid::{DataColumn, GridAlign};
use crate::interaction::SelectionBehavior;
use crate::semantic::SemanticColor;
use crate::semantic_actions::{ActionError, SemanticActionHandler};
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div, px, uniform_list,
};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

/// Selection handler receiving the selected item id.
pub type TreeSelectHandler = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;

/// Multi-selection handler receiving the new selected id set.
pub type TreeMultiSelectHandler = Rc<dyn Fn(Vec<String>, &mut Window, &mut App) + 'static>;

/// Expand/collapse handler receiving `(id, next_expanded)`.
pub type TreeToggleExpandHandler = Rc<dyn Fn(String, bool, &mut Window, &mut App) + 'static>;

/// Custom renderer for a row's label content:
/// `(id, label, depth, expanded, selected, window, cx)`.
/// Replaces only the label element; the component still emits
/// the indent guides + chevron, the selection background, and
/// the single accessible row node per row.
pub type TreeItemRenderer =
    Rc<dyn Fn(&str, &str, usize, bool, bool, &mut Window, &mut App) -> AnyElement + 'static>;

/// Custom TreeGrid value-cell renderer (columns 1..):
/// `(text, row, column, window, cx)`, mirroring DataGrid's
/// cell-renderer argument order. `row` is the flattened row
/// index; `column` is the actual column index (1-based here —
/// column 0 is the tree column, rendered via
/// [`TreeGrid::item_renderer`]).
pub type TreeGridCellRenderer =
    Rc<dyn Fn(&str, usize, usize, &mut Window, &mut App) -> AnyElement + 'static>;

/// One hierarchical tree item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeItem {
    /// Stable item id (selection/expansion identity).
    pub id: String,
    /// Display label (TreeView) / tree-column text (TreeGrid).
    pub label: String,
    /// Child items.
    pub children: Vec<TreeItem>,
    /// Default expanded state (see module docs for precedence).
    pub expanded: bool,
    /// Disabled item (unselectable; still shown).
    pub disabled: bool,
    /// Extra column cell texts for TreeGrid (column 1..).
    pub values: Vec<String>,
}

impl TreeItem {
    /// New leaf item.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> TreeItem {
        TreeItem {
            id: id.into(),
            label: label.into(),
            children: Vec::new(),
            expanded: false,
            disabled: false,
            values: Vec::new(),
        }
    }

    /// New parent item with `children`.
    #[must_use]
    pub fn with_children(
        id: impl Into<String>,
        label: impl Into<String>,
        children: Vec<TreeItem>,
    ) -> TreeItem {
        TreeItem {
            children,
            ..TreeItem::new(id, label)
        }
    }

    /// Child items.
    #[must_use]
    pub fn children(mut self, children: Vec<TreeItem>) -> TreeItem {
        self.children = children;
        self
    }

    /// Default expanded state.
    #[must_use]
    pub fn expanded(mut self, expanded: bool) -> TreeItem {
        self.expanded = expanded;
        self
    }

    /// Disabled item.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> TreeItem {
        self.disabled = disabled;
        self
    }

    /// Extra column cell texts (TreeGrid columns 1..; missing
    /// cells render empty).
    #[must_use]
    pub fn values(mut self, values: Vec<String>) -> TreeItem {
        self.values = values;
        self
    }

    /// Whether this item has children.
    #[must_use]
    pub fn has_children(&self) -> bool {
        !self.children.is_empty()
    }
}

/// Mutable payload behind [`TreeViewHandle`].
///
/// Compatibility note: the handle's public tuple field `.0`
/// previously held `Rc<RefCell<HashMap<String, bool>>>` directly.
/// It now holds this state struct, which dereferences to the
/// same expansion map (`state.get(id)`, `state.insert(..)`,
/// iteration, … keep working through `Deref`/`DerefMut`); only
/// code that *constructed* the field with a bare `HashMap` value
/// changes type. The `new()`/`default()` constructors and the
/// `override_for`/`set_expanded` methods are unchanged.
#[derive(Clone, Debug, Default)]
pub struct TreeViewHandleState {
    /// Expansion overrides (`id -> expanded`); reached through
    /// `Deref`/`DerefMut` on this state for compatibility.
    pub expanded: HashMap<String, bool>,
    /// Primary selected item id (`None` = nothing selected).
    pub selected_id: Option<String>,
    /// Multi-selected item ids (stored sorted/deduplicated).
    pub multi_selected: Vec<String>,
}

impl std::ops::Deref for TreeViewHandleState {
    type Target = HashMap<String, bool>;
    fn deref(&self) -> &Self::Target {
        &self.expanded
    }
}

impl std::ops::DerefMut for TreeViewHandleState {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.expanded
    }
}

/// Sort + deduplicate `ids` in place (the order the handle
/// stores and — in uncontrolled mode — reports multi-selection).
fn normalize_ids(ids: &mut Vec<String>) {
    ids.sort();
    ids.dedup();
}

/// Shared uncontrolled state for [`TreeView`] / [`TreeGrid`]:
/// toggling records `id -> expanded` here so the tree
/// expands/collapses without owner round-trips (the
/// `on_toggle_expand` callback still fires). In uncontrolled
/// mode ([`TreeView::uncontrolled`]/[`TreeGrid::uncontrolled`])
/// the same handle also owns the primary selection and the
/// multi-selection; attached via `.handle(..)` alone it keeps
/// its historical expansion-only role (see module docs).
#[derive(Clone, Debug, Default)]
pub struct TreeViewHandle(pub Rc<RefCell<TreeViewHandleState>>);

impl TreeViewHandle {
    /// New handle (no overrides; `TreeItem::expanded` applies,
    /// nothing selected).
    #[must_use]
    pub fn new() -> TreeViewHandle {
        TreeViewHandle::default()
    }

    /// Recorded override for `id`, when any.
    #[must_use]
    pub fn override_for(&self, id: &str) -> Option<bool> {
        self.0.borrow().expanded.get(id).copied()
    }

    /// Set an expansion override.
    pub fn set_expanded(&self, id: impl Into<String>, expanded: bool) {
        self.0.borrow_mut().expanded.insert(id.into(), expanded);
    }

    /// Current primary selected item id (uncontrolled mode).
    #[must_use]
    pub fn selected_id(&self) -> Option<String> {
        self.0.borrow().selected_id.clone()
    }

    /// Set the primary selected item id (uncontrolled mode).
    pub fn set_selected_id(&self, selected_id: Option<String>) {
        self.0.borrow_mut().selected_id = selected_id;
    }

    /// Current multi-selected item ids (sorted, deduplicated).
    #[must_use]
    pub fn multi_selected(&self) -> Vec<String> {
        self.0.borrow().multi_selected.clone()
    }

    /// Set multi-selected item ids (stored sorted/deduplicated,
    /// matching the order reported in uncontrolled mode).
    pub fn set_multi_selected(&self, selected: Vec<String>) {
        let mut selected = selected;
        normalize_ids(&mut selected);
        self.0.borrow_mut().multi_selected = selected;
    }

    /// Toggle `id` in the multi-selection (stored
    /// sorted/deduplicated) and return the new set.
    pub fn toggle_multi_selected(&self, id: impl Into<String>) -> Vec<String> {
        let id = id.into();
        let mut state = self.0.borrow_mut();
        let mut next = toggle_id(&state.multi_selected, &id);
        normalize_ids(&mut next);
        state.multi_selected.clone_from(&next);
        next
    }
}

/// One visible row after flattening expanded parents.
#[derive(Clone, Debug)]
pub(crate) struct FlatTreeNode {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) values: Vec<String>,
    pub(crate) depth: usize,
    pub(crate) has_children: bool,
    pub(crate) expanded: bool,
    pub(crate) disabled: bool,
    pub(crate) parent_id: Option<String>,
}

/// Effective expansion for `item` under the shared precedence:
/// handle override → controlled `expanded_ids` → item default.
pub(crate) fn effective_expanded(
    item: &TreeItem,
    handle: Option<&TreeViewHandle>,
    expanded_ids: Option<&Vec<String>>,
) -> bool {
    if let Some(over) = handle.and_then(|h| h.override_for(&item.id)) {
        return over;
    }
    match expanded_ids {
        Some(ids) => ids.iter().any(|id| id == &item.id),
        None => item.expanded,
    }
}

/// Flatten `items` to visible rows (children of collapsed
/// parents are omitted). Shared by TreeView and TreeGrid.
pub(crate) fn flatten_tree(
    items: &[TreeItem],
    handle: Option<&TreeViewHandle>,
    expanded_ids: Option<&Vec<String>>,
) -> Vec<FlatTreeNode> {
    fn walk(
        items: &[TreeItem],
        depth: usize,
        parent_id: Option<&str>,
        handle: Option<&TreeViewHandle>,
        expanded_ids: Option<&Vec<String>>,
        out: &mut Vec<FlatTreeNode>,
    ) {
        for item in items {
            let expanded = effective_expanded(item, handle, expanded_ids);
            out.push(FlatTreeNode {
                id: item.id.clone(),
                label: item.label.clone(),
                values: item.values.clone(),
                depth,
                has_children: item.has_children(),
                expanded,
                disabled: item.disabled,
                parent_id: parent_id.map(str::to_owned),
            });
            if expanded {
                walk(
                    &item.children,
                    depth + 1,
                    Some(&item.id),
                    handle,
                    expanded_ids,
                    out,
                );
            }
        }
    }
    let mut out = Vec::new();
    walk(items, 0, None, handle, expanded_ids, &mut out);
    out
}

/// Indent-guide + chevron prefix for a tree row (shared).
fn tree_prefix(node: &FlatTreeNode, indent_px: f32, divider: gpui::Hsla) -> AnyElement {
    let mut guides = div().flex().flex_row().flex_none();
    for _ in 0..node.depth {
        guides = guides.child(
            div()
                .w(px(indent_px))
                .h_full()
                .border_l_1()
                .border_color(divider),
        );
    }
    let chevron = if !node.has_children {
        "   "
    } else if node.expanded {
        "▾ "
    } else {
        "▸ "
    };
    div()
        .flex()
        .flex_row()
        .flex_none()
        .items_center()
        .child(guides)
        .child(div().flex_none().child(chevron))
        .into_any_element()
}

/// Toggle multi-selection of `id` in `current` (sorted by flat order kept by caller input order).
fn toggle_id(current: &[String], id: &str) -> Vec<String> {
    let mut next: Vec<String> = current.to_vec();
    if let Some(pos) = next.iter().position(|existing| existing == id) {
        next.remove(pos);
    } else {
        next.push(id.to_string());
    }
    next
}

/// Shared tree behaviour state captured by click/keyboard handlers.
#[derive(Clone)]
#[allow(dead_code)] // expanded_ids kept for handler symmetry/future use
struct TreeHandlers {
    on_select: Option<TreeSelectHandler>,
    on_multi_select: Option<TreeMultiSelectHandler>,
    on_toggle_expand: Option<TreeToggleExpandHandler>,
    handle: Option<TreeViewHandle>,
    expanded_ids: Option<Vec<String>>,
    multi_selected: Vec<String>,
    multiple: bool,
    /// Uncontrolled mode: the handle owns selection (and the
    /// `multi_selected` snapshot above is the handle's set).
    uncontrolled: bool,
}

impl TreeHandlers {
    /// Whether selection interactions can be serviced at all
    /// (uncontrolled handle alone suffices — no callback needed).
    fn can_select(&self) -> bool {
        self.on_select.is_some() || (self.uncontrolled && self.handle.is_some())
    }

    fn can_multi(&self) -> bool {
        self.on_multi_select.is_some() || (self.uncontrolled && self.handle.is_some())
    }

    fn select(&self, id: &str, disabled: bool, window: &mut Window, cx: &mut App) {
        if disabled {
            return;
        }
        // Write through the handle first (uncontrolled), then
        // fire the callback when set — either alone suffices.
        if self.uncontrolled
            && let Some(handle) = &self.handle
        {
            handle.set_selected_id(Some(id.to_string()));
        }
        if let Some(handler) = &self.on_select {
            handler(id.to_string(), window, cx);
        }
    }

    /// Toggle `id` in the multi-selection: writes through the
    /// handle first (uncontrolled, sorted/deduplicated), then
    /// fires `on_multi_select` with the same set when set.
    /// Returns whether the interaction was serviced.
    fn toggle_multi(&self, id: &str, window: &mut Window, cx: &mut App) -> bool {
        if !self.can_multi() {
            return false;
        }
        let mut next = toggle_id(&self.multi_selected, id);
        if self.uncontrolled {
            normalize_ids(&mut next);
            if let Some(handle) = &self.handle {
                handle.set_multi_selected(next.clone());
            }
        }
        if let Some(multi) = &self.on_multi_select {
            multi(next, window, cx);
        }
        true
    }

    /// Remove `id` from the multi-selection (semantic
    /// `RemoveFromSelection`); same write-through/fire order
    /// and return contract as [`Self::toggle_multi`].
    fn remove_multi(&self, id: &str, window: &mut Window, cx: &mut App) -> bool {
        if !self.can_multi() {
            return false;
        }
        let mut next: Vec<String> = self
            .multi_selected
            .iter()
            .filter(|existing| existing.as_str() != id)
            .cloned()
            .collect();
        if self.uncontrolled {
            normalize_ids(&mut next);
            if let Some(handle) = &self.handle {
                handle.set_multi_selected(next.clone());
            }
        }
        if let Some(multi) = &self.on_multi_select {
            multi(next, window, cx);
        }
        true
    }

    fn toggle_expand(&self, id: &str, next: bool, window: &mut Window, cx: &mut App) {
        if let Some(handle) = &self.handle {
            handle.set_expanded(id.to_string(), next);
        }
        if let Some(handler) = &self.on_toggle_expand {
            handler(id.to_string(), next, window, cx);
        }
    }
}

/// Keyboard handling shared by TreeView (operates on ids):
/// Up/Down move (SelectionBehavior), Right expands / enters
/// first child, Left collapses / goes to parent, Enter/Space
/// toggles a parent (selects a leaf), Home/End jump.
fn tree_key_down(
    flat: &[FlatTreeNode],
    handlers: &TreeHandlers,
    selected_id: Option<&String>,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if flat.is_empty() {
        return;
    }
    let current_ix = selected_id
        .and_then(|id| flat.iter().position(|node| &node.id == id))
        .unwrap_or(0);
    let node = &flat[current_ix];
    let id = node.id.clone();
    let disabled = node.disabled;
    match event.keystroke.key.as_str() {
        "down" | "up" => {
            let mut behavior = SelectionBehavior::new(flat.len()).wrap(false);
            for (ix, flat_node) in flat.iter().enumerate() {
                if flat_node.disabled {
                    behavior.set_disabled(ix, true);
                }
            }
            behavior.sync_selected(Some(current_ix));
            let next = if event.keystroke.key.as_str() == "down" {
                behavior.move_next()
            } else {
                behavior.move_previous()
            };
            if let Some(ix) = next {
                handlers.select(&flat[ix].id, flat[ix].disabled, window, cx);
            }
        }
        "home" => {
            if let Some(first) = flat.iter().find(|node| !node.disabled) {
                handlers.select(&first.id, false, window, cx);
            }
        }
        "end" => {
            if let Some(last) = flat.iter().rev().find(|node| !node.disabled) {
                handlers.select(&last.id, false, window, cx);
            }
        }
        "right" => {
            if node.has_children && !node.expanded {
                handlers.toggle_expand(&id, true, window, cx);
            } else if node.has_children
                && node.expanded
                && let Some(child) = flat.get(current_ix + 1)
                && child.depth > node.depth
            {
                handlers.select(&child.id, child.disabled, window, cx);
            }
        }
        "left" => {
            if node.has_children && node.expanded {
                handlers.toggle_expand(&id, false, window, cx);
            } else if let Some(parent) = &node.parent_id {
                let parent_ix = flat.iter().position(|candidate| &candidate.id == parent);
                if let Some(parent_node) = parent_ix.and_then(|ix| flat.get(ix)) {
                    handlers.select(&parent_node.id, parent_node.disabled, window, cx);
                }
            }
        }
        "enter" | "space" => {
            if event.keystroke.key.as_str() == "space" && handlers.multiple {
                handlers.toggle_multi(&id, window, cx);
                return;
            }
            if node.has_children {
                handlers.toggle_expand(&id, !node.expanded, window, cx);
            } else {
                handlers.select(&id, disabled, window, cx);
            }
        }
        _ => {}
    }
}

/// Reusable treeview configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeViewConfig {
    /// Uniform row height in logical px.
    pub row_height: Option<f32>,
    /// Per-level indent in logical px.
    pub indent_px: Option<f32>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl TreeViewConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> TreeViewConfig {
        TreeViewConfig {
            row_height: None,
            indent_px: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set row_height.
    #[must_use]
    pub const fn row_height(mut self, value: f32) -> TreeViewConfig {
        self.row_height = Some(value);
        self
    }

    /// Set indent_px.
    #[must_use]
    pub const fn indent_px(mut self, value: f32) -> TreeViewConfig {
        self.indent_px = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TreeViewConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TreeViewConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TreeViewConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> TreeViewConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> TreeViewConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> TreeViewConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> TreeViewConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Hierarchical tree with indent guides and controlled selection.
pub struct TreeView {
    id: ElementId,
    items: Vec<TreeItem>,
    selected_id: Option<String>,
    on_select: Option<TreeSelectHandler>,
    multiple: bool,
    multi_selected: Vec<String>,
    on_multi_select: Option<TreeMultiSelectHandler>,
    expanded_ids: Option<Vec<String>>,
    on_toggle_expand: Option<TreeToggleExpandHandler>,
    handle: Option<TreeViewHandle>,
    /// Set only by [`TreeView::uncontrolled`]: the handle owns
    /// selection + multi-selection and wins over the props.
    uncontrolled: bool,
    item_renderer: Option<TreeItemRenderer>,
    indent_px: f32,
    row_height: f32,
    focus_handle: Option<FocusHandle>,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for TreeView {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TreeView")
            .field("items", &self.items.len())
            .field("selected_id", &self.selected_id)
            .finish_non_exhaustive()
    }
}

impl TreeView {
    /// New tree over `items` (no selection). The active
    /// global/scoped config is applied over the built-in defaults,
    /// so explicit `.config(..)`/builders still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, items: Vec<TreeItem>) -> TreeView {
        let mut tree_view = TreeView {
            id: id.into(),
            items,
            selected_id: None,
            on_select: None,
            multiple: false,
            multi_selected: Vec::new(),
            on_multi_select: None,
            expanded_ids: None,
            on_toggle_expand: None,
            handle: None,
            uncontrolled: false,
            item_renderer: None,
            indent_px: 16.0,
            row_height: 32.0,
            focus_handle: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Tree),
        };
        let defaults = crate::config::current().tree_view.clone();
        if let Some(v) = defaults.row_height {
            tree_view.row_height = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(v) = defaults.indent_px {
            tree_view.indent_px = crate::motion::sanitize(v).max(0.0);
        }
        if let Some(motion) = defaults.motion {
            tree_view.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            tree_view.effect = Some(*effect);
        }
        tree_view.config((*crate::config::current().tree_view).clone())
    }

    /// Uncontrolled tree backed by a shared [`TreeViewHandle`]:
    /// the handle's `selected_id` / `multi_selected` /
    /// expansion overrides are read each render and **win over**
    /// the [`Self::selected_id`] / [`Self::multi_selected`] /
    /// [`Self::expanded_ids`] props (those props are ignored
    /// entirely in this mode, including when the handle selection
    /// is unset). Clicks (incl. Ctrl/Cmd multi-toggle), keyboard
    /// navigation, and semantic Select/AddToSelection/
    /// RemoveFromSelection write through the handle first and
    /// still fire `on_select` / `on_multi_select` /
    /// `on_toggle_expand` when set (either alone suffices).
    /// Global/scoped config defaults are applied exactly as in
    /// [`Self::new`]. Attaching a handle via [`Self::handle`]
    /// alone does **not** enter this mode (expansion-only, as
    /// before).
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        handle: TreeViewHandle,
        items: Vec<TreeItem>,
    ) -> TreeView {
        TreeView {
            uncontrolled: true,
            handle: Some(handle),
            ..TreeView::new(id, items)
        }
    }

    /// Controlled selected item id. Ignored entirely in
    /// uncontrolled mode ([`Self::uncontrolled`]: the handle wins).
    #[must_use]
    pub fn selected_id(mut self, selected_id: Option<String>) -> TreeView {
        self.selected_id = selected_id;
        self
    }

    /// Selection handler (click, keyboard, semantic Select).
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> TreeView {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Multi-selection mode (Ctrl/Cmd+click or Ctrl+Space toggles).
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> TreeView {
        self.multiple = multiple;
        self
    }

    /// Controlled multi-selected ids (union-rendered with `selected_id`).
    /// Ignored entirely in uncontrolled mode ([`Self::uncontrolled`]:
    /// the handle wins).
    #[must_use]
    pub fn multi_selected(mut self, selected: Vec<String>) -> TreeView {
        self.multi_selected = selected;
        self
    }

    /// Multi-selection handler.
    #[must_use]
    pub fn on_multi_select(
        mut self,
        handler: impl Fn(Vec<String>, &mut Window, &mut App) + 'static,
    ) -> TreeView {
        self.on_multi_select = Some(Rc::new(handler));
        self
    }

    /// Controlled expanded ids (replaces `TreeItem::expanded`
    /// defaults when set; handle overrides still win).
    /// Ignored entirely in uncontrolled mode ([`Self::uncontrolled`]:
    /// only handle overrides and item defaults apply).
    #[must_use]
    pub fn expanded_ids(mut self, expanded_ids: Vec<String>) -> TreeView {
        self.expanded_ids = Some(expanded_ids);
        self
    }

    /// Expand/collapse handler `(id, next_expanded)`.
    #[must_use]
    pub fn on_toggle_expand(
        mut self,
        handler: impl Fn(String, bool, &mut Window, &mut App) + 'static,
    ) -> TreeView {
        self.on_toggle_expand = Some(Rc::new(handler));
        self
    }

    /// Shared handle recording expansion overrides on toggle.
    /// Expansion-only in controlled mode: selection stays
    /// prop-driven (see [`Self::uncontrolled`] for handle-owned
    /// selection).
    #[must_use]
    pub fn handle(mut self, handle: TreeViewHandle) -> TreeView {
        self.handle = Some(handle);
        self
    }

    /// Custom renderer for each row's label content
    /// `(id, label, depth, expanded, selected, window, cx)`;
    /// defaults to plain text labels. The component still emits
    /// the indent guides + chevron, the selection background,
    /// and the single TreeItem accessible node per row, so the
    /// renderer must not add its own accessible row wrapper.
    #[must_use]
    pub fn item_renderer(
        mut self,
        renderer: impl Fn(&str, &str, usize, bool, bool, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> TreeView {
        self.item_renderer = Some(Rc::new(renderer));
        self
    }

    /// Indent width per depth level in logical px (default 16).
    #[must_use]
    pub fn indent_px(mut self, indent: f32) -> TreeView {
        self.indent_px = crate::motion::sanitize(indent).max(0.0);
        self
    }

    /// Row height in logical px (default 32).
    #[must_use]
    pub fn row_height(mut self, height: f32) -> TreeView {
        self.row_height = crate::motion::sanitize(height).max(1.0);
        self
    }

    /// Focus handle for keyboard navigation (tab stop).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> TreeView {
        self.focus_handle = Some(handle);
        self
    }

    /// Apply a reusable [`TreeViewConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: TreeViewConfig) -> TreeView {
        if let Some(v) = config.row_height {
            self.row_height = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(v) = config.indent_px {
            self.indent_px = crate::motion::sanitize(v).max(0.0);
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> TreeView {
        self.theme = Some(theme);
        self
    }

    /// Motion with explicit trigger (whole-tree config-level motion).
    #[must_use]
    pub fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TreeView {
        self.motion = Some((config, trigger));
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> TreeView {
        self.motion = Some((config, crate::motion::AnimationTrigger::Mount));
        self
    }

    /// Surface effect for the whole tree.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> TreeView {
        self.effect = Some(effect);
        self
    }

    /// Reusable style overrides for the tree container.
    #[must_use]
    pub fn style(mut self, style: crate::style::Style) -> TreeView {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name for the tree container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> TreeView {
        self.accessibility.name = Some(label.into());
        self
    }
}

impl IntoElement for TreeView {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // row assembly + selection/keyboard wiring in one pass
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        // Uncontrolled precedence: the handle owns selection +
        // multi-selection (and `expanded_ids` is ignored), even
        // when the handle selection is unset.
        let uncontrolled = self.uncontrolled && self.handle.is_some();
        let effective_expanded_ids: Option<&Vec<String>> = if uncontrolled {
            None
        } else {
            self.expanded_ids.as_ref()
        };
        let flat = flatten_tree(&self.items, self.handle.as_ref(), effective_expanded_ids);
        let selected_id: Option<String> = match (&self.handle, uncontrolled) {
            (Some(handle), true) => handle.selected_id(),
            _ => self.selected_id.clone(),
        };
        let multi_selected: Vec<String> = match (&self.handle, uncontrolled) {
            (Some(handle), true) => handle.multi_selected(),
            _ => self.multi_selected.clone(),
        };
        let handlers = TreeHandlers {
            on_select: self.on_select.clone(),
            on_multi_select: self.on_multi_select.clone(),
            on_toggle_expand: self.on_toggle_expand.clone(),
            handle: self.handle.clone(),
            expanded_ids: self.expanded_ids.clone(),
            multi_selected: multi_selected.clone(),
            multiple: self.multiple,
            uncontrolled,
        };
        let indent_px = self.indent_px;
        let row_height = px(self.row_height.max(1.0));

        // Body rows via GPUI uniform_list virtualization (only
        // visible flattened rows build), mirroring DataGrid.
        let body_rows = flat.clone();
        let body_handlers = handlers.clone();
        let body_colors = colors.clone();
        let body_tokens = tokens.clone();
        let body_comp_id = comp_id.clone();
        let body_selected = selected_id.clone();
        let body_multi = multi_selected.clone();
        let body_item_renderer = self.item_renderer.clone();
        let body_id = (comp_id.clone(), "body");
        let body = uniform_list(body_id, body_rows.len(), move |range, window, cx| {
            let handlers = &body_handlers;
            let mut out = Vec::with_capacity(range.end.saturating_sub(range.start));
            for row_ix in range {
                let node = &body_rows[row_ix];
                let is_selected = body_selected.as_deref() == Some(node.id.as_str())
                    || body_multi.iter().any(|id| id == &node.id);
                let label_content: AnyElement = match &body_item_renderer {
                    Some(renderer) => renderer(
                        &node.id,
                        &node.label,
                        node.depth,
                        node.expanded,
                        is_selected,
                        window,
                        cx,
                    ),
                    None => div()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(node.label.clone())
                        .into_any_element(),
                };
                let mut row_element = div()
                    .id(ElementId::NamedChild(
                        Arc::new(ElementId::NamedChild(
                            Arc::new(body_comp_id.clone()),
                            "row".into(),
                        )),
                        node.id.clone().into(),
                    ))
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(row_height)
                    .px(body_tokens.spacing(1.0))
                    .cursor(
                        if handlers.on_select.is_some()
                            || handlers.uncontrolled
                            || node.has_children
                        {
                            CursorStyle::PointingHand
                        } else {
                            CursorStyle::Arrow
                        },
                    )
                    .text_color(if is_selected {
                        body_colors.get(SemanticColor::PrimaryForeground)
                    } else if node.disabled {
                        body_colors.get(SemanticColor::MutedForeground)
                    } else {
                        body_colors.get(SemanticColor::Foreground)
                    })
                    .child(tree_prefix(
                        node,
                        indent_px,
                        body_colors.get(SemanticColor::Divider),
                    ))
                    .child(label_content);
                if is_selected {
                    row_element = row_element.bg(body_colors.primary);
                }
                if handlers.on_select.is_some()
                    || handlers.on_multi_select.is_some()
                    || handlers.on_toggle_expand.is_some()
                    || handlers.handle.is_some()
                {
                    let click_handlers = TreeHandlers {
                        on_select: handlers.on_select.clone(),
                        on_multi_select: handlers.on_multi_select.clone(),
                        on_toggle_expand: handlers.on_toggle_expand.clone(),
                        handle: handlers.handle.clone(),
                        expanded_ids: handlers.expanded_ids.clone(),
                        multi_selected: handlers.multi_selected.clone(),
                        multiple: handlers.multiple,
                        uncontrolled: handlers.uncontrolled,
                    };
                    let node_id = node.id.clone();
                    let node_has_children = node.has_children;
                    let node_expanded = node.expanded;
                    let node_disabled = node.disabled;
                    row_element = row_element.on_click(move |event, window, cx| {
                        let modifiers = match event {
                            gpui::ClickEvent::Mouse(mouse) => mouse.up.modifiers,
                            _ => gpui::Modifiers::default(),
                        };
                        if click_handlers.multiple && modifiers.secondary(cx) {
                            if !node_disabled {
                                click_handlers.toggle_multi(&node_id, window, cx);
                            }
                            return;
                        }
                        click_handlers.select(&node_id, node_disabled, window, cx);
                        if node_has_children {
                            click_handlers.toggle_expand(&node_id, !node_expanded, window, cx);
                        }
                    });
                }
                let mut row_info = AccessibilityInfo::for_role(SemanticRole::TreeItem);
                row_info.name = Some(node.label.clone().into());
                row_info.selected = Some(is_selected);
                if node.has_children {
                    row_info.expanded = Some(node.expanded);
                }
                row_info.disabled = node.disabled;
                let row_handler: SemanticActionHandler = {
                    let click_handlers = TreeHandlers {
                        on_select: handlers.on_select.clone(),
                        on_multi_select: handlers.on_multi_select.clone(),
                        on_toggle_expand: handlers.on_toggle_expand.clone(),
                        handle: handlers.handle.clone(),
                        expanded_ids: handlers.expanded_ids.clone(),
                        multi_selected: handlers.multi_selected.clone(),
                        multiple: handlers.multiple,
                        uncontrolled: handlers.uncontrolled,
                    };
                    let node_id = node.id.clone();
                    let node_has_children = node.has_children;
                    let node_expanded = node.expanded;
                    Rc::new(move |action, _bounds, window, cx| {
                        use crate::semantic_actions::SemanticAction as Action;
                        let is_invoke = action == Action::Invoke;
                        match action {
                            Action::Select | Action::Invoke => {
                                // Invoke on a parent toggles expansion
                                // (standard tree contract); Select picks.
                                if is_invoke && node_has_children {
                                    click_handlers.toggle_expand(
                                        &node_id,
                                        !node_expanded,
                                        window,
                                        cx,
                                    );
                                    Ok(())
                                } else if click_handlers.can_select() {
                                    click_handlers.select(&node_id, false, window, cx);
                                    Ok(())
                                } else {
                                    Err(ActionError::Unsupported)
                                }
                            }
                            Action::Expand => {
                                click_handlers.toggle_expand(&node_id, true, window, cx);
                                Ok(())
                            }
                            Action::Collapse | Action::Dismiss => {
                                click_handlers.toggle_expand(&node_id, false, window, cx);
                                Ok(())
                            }
                            Action::AddToSelection => {
                                if click_handlers.toggle_multi(&node_id, window, cx) {
                                    Ok(())
                                } else {
                                    Err(ActionError::Unsupported)
                                }
                            }
                            Action::RemoveFromSelection => {
                                if click_handlers.remove_multi(&node_id, window, cx) {
                                    Ok(())
                                } else {
                                    Err(ActionError::Unsupported)
                                }
                            }
                            _ => Err(ActionError::Unsupported),
                        }
                    })
                };
                out.push(wrap_accessible_with_actions(
                    row_element.into_any_element(),
                    row_info,
                    None,
                    row_handler,
                ));
            }
            out
        })
        .h_full();
        let body_wrap = div().flex_1().min_h(px(0.0)).child(body);

        let kb_flat = flat.clone();
        let kb_selected = selected_id.clone();
        let mut column = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .child(body_wrap);
        if let Some(focus) = &self.focus_handle {
            column = column.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            column = column.focus(move |style| style.border_color(ring));
        }
        if self.focus_handle.is_some() {
            column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                tree_key_down(&kb_flat, &handlers, kb_selected.as_ref(), event, window, cx);
            });
        }
        let element = self
            .styles
            .apply_all(column, &theme, false)
            .into_any_element();
        wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                element,
                Some(&comp_id),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            self.accessibility.clone(),
            self.focus_handle.clone(),
        )
    }
}

/// Reusable treegrid configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
/// Mirrors [`TreeViewConfig`]'s core fields plus the same
/// row-height/indent scalars. There is deliberately no
/// column-default field: columns (with their widths) are
/// required `TreeGrid::new` arguments and no column-width
/// builder exists to seed a default from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreeGridConfig {
    /// Uniform row height in logical px.
    pub row_height: Option<f32>,
    /// Per-level indent in logical px.
    pub indent_px: Option<f32>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl TreeGridConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> TreeGridConfig {
        TreeGridConfig {
            row_height: None,
            indent_px: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set row_height.
    #[must_use]
    pub const fn row_height(mut self, value: f32) -> TreeGridConfig {
        self.row_height = Some(value);
        self
    }

    /// Set indent_px.
    #[must_use]
    pub const fn indent_px(mut self, value: f32) -> TreeGridConfig {
        self.indent_px = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TreeGridConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TreeGridConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TreeGridConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> TreeGridConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> TreeGridConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> TreeGridConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> TreeGridConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Tree rows aligned to columns: the first [`DataColumn`] is the
/// tree column (indent guides + chevron + label, fixed px width);
/// remaining columns render [`TreeItem::values`] cells at their
/// column widths. Reuses TreeView's flatten/expand/keyboard core
/// verbatim in this file. Accessibility: Grid/GridRow/GridCell
/// for all cells including the tree column (see module docs).
pub struct TreeGrid {
    id: ElementId,
    items: Vec<TreeItem>,
    columns: Vec<DataColumn>,
    selected_id: Option<String>,
    on_select: Option<TreeSelectHandler>,
    multiple: bool,
    multi_selected: Vec<String>,
    on_multi_select: Option<TreeMultiSelectHandler>,
    expanded_ids: Option<Vec<String>>,
    on_toggle_expand: Option<TreeToggleExpandHandler>,
    handle: Option<TreeViewHandle>,
    /// Set only by [`TreeGrid::uncontrolled`]: the handle owns
    /// selection + multi-selection and wins over the props.
    uncontrolled: bool,
    item_renderer: Option<TreeItemRenderer>,
    cell_renderer: Option<TreeGridCellRenderer>,
    indent_px: f32,
    row_height: f32,
    focus_handle: Option<FocusHandle>,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for TreeGrid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TreeGrid")
            .field("items", &self.items.len())
            .field("columns", &self.columns.len())
            .field("selected_id", &self.selected_id)
            .finish_non_exhaustive()
    }
}

impl TreeGrid {
    /// New tree grid. `columns[0]` is the tree column; item
    /// `values[i]` fills `columns[i + 1]`. With no columns, rows
    /// render as a single auto-width tree cell. The active
    /// global/scoped config is applied over the built-in defaults,
    /// so explicit `.config(..)`/builders still win.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        items: Vec<TreeItem>,
        columns: Vec<DataColumn>,
    ) -> TreeGrid {
        let mut tree_grid = TreeGrid {
            id: id.into(),
            items,
            columns,
            selected_id: None,
            on_select: None,
            multiple: false,
            multi_selected: Vec::new(),
            on_multi_select: None,
            expanded_ids: None,
            on_toggle_expand: None,
            handle: None,
            uncontrolled: false,
            item_renderer: None,
            cell_renderer: None,
            indent_px: 16.0,
            row_height: 36.0,
            focus_handle: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Grid),
        };
        let defaults = crate::config::current().tree_grid.clone();
        if let Some(v) = defaults.row_height {
            tree_grid.row_height = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(v) = defaults.indent_px {
            tree_grid.indent_px = crate::motion::sanitize(v).max(0.0);
        }
        if let Some(motion) = defaults.motion {
            tree_grid.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            tree_grid.effect = Some(*effect);
        }
        tree_grid.config((*crate::config::current().tree_grid).clone())
    }

    /// Uncontrolled tree grid backed by a shared [`TreeViewHandle`]
    /// (mirrors [`Self::new`]'s argument order with the handle
    /// inserted after `id`): the handle's `selected_id` /
    /// `multi_selected` / expansion overrides are read each render
    /// and **win over** the [`Self::selected_id`] /
    /// [`Self::multi_selected`] / [`Self::expanded_ids`] props
    /// (ignored entirely in this mode, including when the handle
    /// selection is unset). Clicks (incl. Ctrl/Cmd multi-toggle),
    /// keyboard navigation, and semantic Select/AddToSelection/
    /// RemoveFromSelection write through the handle first and
    /// still fire `on_select` / `on_multi_select` /
    /// `on_toggle_expand` when set. Global/scoped config defaults
    /// are applied exactly as in [`Self::new`]. Attaching a handle
    /// via [`Self::handle`] alone does **not** enter this mode
    /// (expansion-only, as before).
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        handle: TreeViewHandle,
        items: Vec<TreeItem>,
        columns: Vec<DataColumn>,
    ) -> TreeGrid {
        TreeGrid {
            uncontrolled: true,
            handle: Some(handle),
            ..TreeGrid::new(id, items, columns)
        }
    }

    /// Controlled selected item id. Ignored entirely in
    /// uncontrolled mode ([`Self::uncontrolled`]: the handle wins).
    #[must_use]
    pub fn selected_id(mut self, selected_id: Option<String>) -> TreeGrid {
        self.selected_id = selected_id;
        self
    }

    /// Selection handler (click, keyboard, semantic Select).
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> TreeGrid {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Multi-selection mode (Ctrl/Cmd+click or Ctrl+Space toggles).
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> TreeGrid {
        self.multiple = multiple;
        self
    }

    /// Controlled multi-selected ids. Ignored entirely in
    /// uncontrolled mode ([`Self::uncontrolled`]: the handle wins).
    #[must_use]
    pub fn multi_selected(mut self, selected: Vec<String>) -> TreeGrid {
        self.multi_selected = selected;
        self
    }

    /// Multi-selection handler.
    #[must_use]
    pub fn on_multi_select(
        mut self,
        handler: impl Fn(Vec<String>, &mut Window, &mut App) + 'static,
    ) -> TreeGrid {
        self.on_multi_select = Some(Rc::new(handler));
        self
    }

    /// Controlled expanded ids (handle overrides still win).
    /// Ignored entirely in uncontrolled mode
    /// ([`Self::uncontrolled`]: only handle overrides and item
    /// defaults apply).
    #[must_use]
    pub fn expanded_ids(mut self, expanded_ids: Vec<String>) -> TreeGrid {
        self.expanded_ids = Some(expanded_ids);
        self
    }

    /// Expand/collapse handler `(id, next_expanded)`.
    #[must_use]
    pub fn on_toggle_expand(
        mut self,
        handler: impl Fn(String, bool, &mut Window, &mut App) + 'static,
    ) -> TreeGrid {
        self.on_toggle_expand = Some(Rc::new(handler));
        self
    }

    /// Shared handle recording expansion overrides on toggle.
    /// Expansion-only in controlled mode: selection stays
    /// prop-driven (see [`Self::uncontrolled`] for handle-owned
    /// selection).
    #[must_use]
    pub fn handle(mut self, handle: TreeViewHandle) -> TreeGrid {
        self.handle = Some(handle);
        self
    }

    /// Custom renderer for the tree column's label content
    /// `(id, label, depth, expanded, selected, window, cx)`;
    /// defaults to plain text labels. The component still emits
    /// the indent guides + chevron inside the fixed-width tree
    /// cell, the selection background, and the single GridCell
    /// accessible node per cell, so the renderer must not add
    /// its own accessible cell wrapper.
    #[must_use]
    pub fn item_renderer(
        mut self,
        renderer: impl Fn(&str, &str, usize, bool, bool, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> TreeGrid {
        self.item_renderer = Some(Rc::new(renderer));
        self
    }

    /// Custom renderer for value cells (columns 1..)
    /// `(text, row, column, window, cx)`; defaults to plain
    /// text cells, mirroring DataGrid's `cell_renderer`. The
    /// renderer output sits inside the component's
    /// fixed-width, aligned cell frame; the single GridCell
    /// accessible node per cell is still emitted by the
    /// component. Column 0 (the tree column) is not passed to
    /// this renderer — use [`TreeGrid::item_renderer`] there.
    #[must_use]
    pub fn cell_renderer(
        mut self,
        renderer: impl Fn(&str, usize, usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> TreeGrid {
        self.cell_renderer = Some(Rc::new(renderer));
        self
    }

    /// Indent width per depth level in logical px (default 16).
    #[must_use]
    pub fn indent_px(mut self, indent: f32) -> TreeGrid {
        self.indent_px = crate::motion::sanitize(indent).max(0.0);
        self
    }

    /// Row height in logical px (default 36).
    #[must_use]
    pub fn row_height(mut self, height: f32) -> TreeGrid {
        self.row_height = crate::motion::sanitize(height).max(1.0);
        self
    }

    /// Focus handle for keyboard navigation (tab stop).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> TreeGrid {
        self.focus_handle = Some(handle);
        self
    }

    /// Apply a reusable [`TreeGridConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: TreeGridConfig) -> TreeGrid {
        if let Some(v) = config.row_height {
            self.row_height = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(v) = config.indent_px {
            self.indent_px = crate::motion::sanitize(v).max(0.0);
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> TreeGrid {
        self.theme = Some(theme);
        self
    }

    /// Motion with explicit trigger (whole-grid config-level motion).
    #[must_use]
    pub fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TreeGrid {
        self.motion = Some((config, trigger));
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> TreeGrid {
        self.motion = Some((config, crate::motion::AnimationTrigger::Mount));
        self
    }

    /// Surface effect for the whole grid.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> TreeGrid {
        self.effect = Some(effect);
        self
    }

    /// Reusable style overrides for the grid container.
    #[must_use]
    pub fn style(mut self, style: crate::style::Style) -> TreeGrid {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name for the grid container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> TreeGrid {
        self.accessibility.name = Some(label.into());
        self
    }
}

fn grid_cell_align<E>(cell: E, align: GridAlign) -> E
where
    E: Styled,
{
    match align {
        GridAlign::Start => cell.justify_start(),
        GridAlign::Center => cell.justify_center(),
        GridAlign::End => cell.justify_end(),
    }
}

impl IntoElement for TreeGrid {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // grid row/cell assembly + selection wiring in one pass
    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        // Uncontrolled precedence: see TreeView (handle owns
        // selection + multi-selection; `expanded_ids` ignored).
        let uncontrolled = self.uncontrolled && self.handle.is_some();
        let effective_expanded_ids: Option<&Vec<String>> = if uncontrolled {
            None
        } else {
            self.expanded_ids.as_ref()
        };
        let flat = flatten_tree(&self.items, self.handle.as_ref(), effective_expanded_ids);
        let selected_id: Option<String> = match (&self.handle, uncontrolled) {
            (Some(handle), true) => handle.selected_id(),
            _ => self.selected_id.clone(),
        };
        let multi_selected: Vec<String> = match (&self.handle, uncontrolled) {
            (Some(handle), true) => handle.multi_selected(),
            _ => self.multi_selected.clone(),
        };
        let handlers = TreeHandlers {
            on_select: self.on_select.clone(),
            on_multi_select: self.on_multi_select.clone(),
            on_toggle_expand: self.on_toggle_expand.clone(),
            handle: self.handle.clone(),
            expanded_ids: self.expanded_ids.clone(),
            multi_selected: multi_selected.clone(),
            multiple: self.multiple,
            uncontrolled,
        };
        let indent_px = self.indent_px;
        let row_height = px(self.row_height.max(1.0));
        let columns = self.columns.clone();

        // Header row (index -1).
        let mut header = div()
            .flex()
            .flex_row()
            .items_center()
            .border_b_1()
            .border_color(colors.get(SemanticColor::Border));
        for (column_ix, column) in columns.iter().enumerate() {
            let label = column.label.clone();
            let cell = div()
                .id(ElementId::NamedChild(
                    Arc::new(ElementId::NamedChild(
                        Arc::new(comp_id.clone()),
                        "header".into(),
                    )),
                    column_ix.to_string().into(),
                ))
                .flex()
                .flex_none()
                .w(px(column.width.max(1.0)))
                .items_center()
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(2.0))
                .text_color(colors.get(SemanticColor::MutedForeground))
                .child(label.clone());
            let cell = grid_cell_align(cell, column.align);
            let mut cell_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
            cell_info.name = Some(label.into());
            cell_info.grid_row = Some(-1);
            cell_info.grid_column = Some(i32::try_from(column_ix).unwrap_or(i32::MAX));
            cell_info.grid_row_span = Some(1);
            cell_info.grid_column_span = Some(1);
            header = header.child(wrap_accessible(cell.into_any_element(), cell_info, None));
        }

        // Body rows via GPUI uniform_list virtualization,
        // mirroring DataGrid: the list lives inside the same
        // fixed-total-width wrapper inside overflow_x_scroll
        // (below), and each row carries w(content_width) so its
        // measured width is the column total under any available
        // space. a11y grid_row spans use the flat index, exactly
        // as the plain column did.
        let total_width: f32 = columns.iter().map(|column| column.width).sum();
        let content_width = px(total_width.max(1.0));
        let has_columns = !columns.is_empty();
        let body_rows = flat.clone();
        let body_handlers = handlers.clone();
        let body_colors = colors.clone();
        let body_tokens = tokens.clone();
        let body_comp_id = comp_id.clone();
        let body_selected = selected_id.clone();
        let body_multi = multi_selected.clone();
        let body_columns = columns.clone();
        let body_item_renderer = self.item_renderer.clone();
        let body_cell_renderer = self.cell_renderer.clone();
        let body_id = (comp_id.clone(), "body");
        let body = uniform_list(body_id, body_rows.len(), move |range, window, cx| {
            let handlers = &body_handlers;
            let colors = &body_colors;
            let tokens = &body_tokens;
            let comp_id = &body_comp_id;
            let selected_id = &body_selected;
            let multi_selected = &body_multi;
            let columns = &body_columns;
            let mut out = Vec::with_capacity(range.end.saturating_sub(range.start));
            for row_ix in range {
                let node = &body_rows[row_ix];
                let is_selected = selected_id.as_deref() == Some(node.id.as_str())
                    || multi_selected.iter().any(|id| id == &node.id);
                let mut row_element = div()
                    .id(ElementId::NamedChild(
                        Arc::new(ElementId::NamedChild(
                            Arc::new(comp_id.clone()),
                            "row".into(),
                        )),
                        node.id.clone().into(),
                    ))
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(row_height)
                    .cursor(
                        if handlers.on_select.is_some()
                            || handlers.uncontrolled
                            || node.has_children
                        {
                            CursorStyle::PointingHand
                        } else {
                            CursorStyle::Arrow
                        },
                    )
                    .text_color(if is_selected {
                        colors.get(SemanticColor::PrimaryForeground)
                    } else if node.disabled {
                        colors.get(SemanticColor::MutedForeground)
                    } else {
                        colors.get(SemanticColor::Foreground)
                    });
                if has_columns {
                    row_element = row_element.w(content_width);
                }
                if is_selected {
                    row_element = row_element.bg(colors.primary);
                }
                // Tree cell (column 0) or the whole row when no columns.
                let label_content: AnyElement = match &body_item_renderer {
                    Some(renderer) => renderer(
                        &node.id,
                        &node.label,
                        node.depth,
                        node.expanded,
                        is_selected,
                        window,
                        cx,
                    ),
                    None => div().child(node.label.clone()).into_any_element(),
                };
                let tree_cell_width = columns.first().map(|column| column.width);
                let mut tree_cell = div()
                    .flex()
                    .flex_row()
                    .flex_none()
                    .items_center()
                    .px(tokens.spacing(1.0))
                    .child(tree_prefix(
                        node,
                        indent_px,
                        colors.get(SemanticColor::Divider),
                    ))
                    .child(label_content);
                if let Some(width) = tree_cell_width {
                    tree_cell = tree_cell.w(px(width.max(1.0))).overflow_hidden();
                }
                let mut tree_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
                tree_info.name = Some(node.label.clone().into());
                tree_info.grid_row = Some(i32::try_from(row_ix).unwrap_or(i32::MAX));
                tree_info.grid_column = Some(0);
                tree_info.grid_row_span = Some(1);
                tree_info.grid_column_span = Some(1);
                row_element = row_element.child(wrap_accessible(
                    tree_cell.into_any_element(),
                    tree_info,
                    None,
                ));
                for (column_ix, column) in columns.iter().skip(1).enumerate() {
                    let text = node.values.get(column_ix).cloned().unwrap_or_default();
                    let cell_content: AnyElement = match &body_cell_renderer {
                        Some(renderer) => renderer(&text, row_ix, column_ix + 1, window, cx),
                        None => div().child(text.clone()).into_any_element(),
                    };
                    let cell_div = div()
                        .flex()
                        .flex_none()
                        .w(px(column.width.max(1.0)))
                        .items_center()
                        .px(tokens.spacing(2.0))
                        .child(cell_content);
                    let cell_div = grid_cell_align(cell_div, column.align);
                    let mut cell_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
                    cell_info.name = Some(text.into());
                    cell_info.grid_row = Some(i32::try_from(row_ix).unwrap_or(i32::MAX));
                    cell_info.grid_column = Some(i32::try_from(column_ix + 1).unwrap_or(i32::MAX));
                    cell_info.grid_row_span = Some(1);
                    cell_info.grid_column_span = Some(1);
                    row_element = row_element.child(wrap_accessible(
                        cell_div.into_any_element(),
                        cell_info,
                        None,
                    ));
                }
                if handlers.on_select.is_some()
                    || handlers.on_multi_select.is_some()
                    || handlers.on_toggle_expand.is_some()
                    || handlers.handle.is_some()
                {
                    let click_handlers = TreeHandlers {
                        on_select: handlers.on_select.clone(),
                        on_multi_select: handlers.on_multi_select.clone(),
                        on_toggle_expand: handlers.on_toggle_expand.clone(),
                        handle: handlers.handle.clone(),
                        expanded_ids: handlers.expanded_ids.clone(),
                        multi_selected: handlers.multi_selected.clone(),
                        multiple: handlers.multiple,
                        uncontrolled: handlers.uncontrolled,
                    };
                    let node_id = node.id.clone();
                    let node_has_children = node.has_children;
                    let node_expanded = node.expanded;
                    let node_disabled = node.disabled;
                    row_element = row_element.on_click(move |event, window, cx| {
                        let modifiers = match event {
                            gpui::ClickEvent::Mouse(mouse) => mouse.up.modifiers,
                            _ => gpui::Modifiers::default(),
                        };
                        if click_handlers.multiple && modifiers.secondary(cx) {
                            if !node_disabled {
                                click_handlers.toggle_multi(&node_id, window, cx);
                            }
                            return;
                        }
                        click_handlers.select(&node_id, node_disabled, window, cx);
                        if node_has_children {
                            click_handlers.toggle_expand(&node_id, !node_expanded, window, cx);
                        }
                    });
                }
                let mut row_info = AccessibilityInfo::for_role(SemanticRole::GridRow);
                row_info.grid_row = Some(i32::try_from(row_ix).unwrap_or(i32::MAX));
                row_info.grid_row_span = Some(1);
                row_info.grid_column_span = Some(1);
                row_info.selected = Some(is_selected);
                if node.has_children {
                    row_info.expanded = Some(node.expanded);
                }
                let row_handler: SemanticActionHandler = {
                    let click_handlers = TreeHandlers {
                        on_select: handlers.on_select.clone(),
                        on_multi_select: handlers.on_multi_select.clone(),
                        on_toggle_expand: handlers.on_toggle_expand.clone(),
                        handle: handlers.handle.clone(),
                        expanded_ids: handlers.expanded_ids.clone(),
                        multi_selected: handlers.multi_selected.clone(),
                        multiple: handlers.multiple,
                        uncontrolled: handlers.uncontrolled,
                    };
                    let node_id = node.id.clone();
                    let node_has_children = node.has_children;
                    let node_expanded = node.expanded;
                    Rc::new(move |action, _bounds, window, cx| {
                        use crate::semantic_actions::SemanticAction as Action;
                        let is_invoke = action == Action::Invoke;
                        match action {
                            Action::Select | Action::Invoke => {
                                if is_invoke && node_has_children {
                                    click_handlers.toggle_expand(
                                        &node_id,
                                        !node_expanded,
                                        window,
                                        cx,
                                    );
                                    Ok(())
                                } else if click_handlers.can_select() {
                                    click_handlers.select(&node_id, false, window, cx);
                                    Ok(())
                                } else {
                                    Err(ActionError::Unsupported)
                                }
                            }
                            Action::Expand => {
                                click_handlers.toggle_expand(&node_id, true, window, cx);
                                Ok(())
                            }
                            Action::Collapse | Action::Dismiss => {
                                click_handlers.toggle_expand(&node_id, false, window, cx);
                                Ok(())
                            }
                            Action::AddToSelection => {
                                if click_handlers.toggle_multi(&node_id, window, cx) {
                                    Ok(())
                                } else {
                                    Err(ActionError::Unsupported)
                                }
                            }
                            Action::RemoveFromSelection => {
                                if click_handlers.remove_multi(&node_id, window, cx) {
                                    Ok(())
                                } else {
                                    Err(ActionError::Unsupported)
                                }
                            }
                            _ => Err(ActionError::Unsupported),
                        }
                    })
                };
                out.push(wrap_accessible_with_actions(
                    row_element.into_any_element(),
                    row_info,
                    None,
                    row_handler,
                ));
            }
            out
        })
        .h_full();
        let body_wrap = div().flex_1().min_h(px(0.0)).child(body);

        let kb_flat = flat.clone();
        let kb_selected = selected_id.clone();
        let mut column = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .child(header)
            .child(body_wrap);
        if let Some(focus) = &self.focus_handle {
            column = column.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            column = column.focus(move |style| style.border_color(ring));
        }
        if self.focus_handle.is_some() {
            column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                tree_key_down(&kb_flat, &handlers, kb_selected.as_ref(), event, window, cx);
            });
        }
        let sized = if columns.is_empty() {
            column
        } else {
            div()
                .id((comp_id.clone(), "scroll-x"))
                .overflow_x_scroll()
                .h_full()
                .child(div().w(px(total_width.max(1.0))).h_full().child(column))
        };
        let element = self
            .styles
            .apply_all(sized, &theme, false)
            .into_any_element();
        wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                element,
                Some(&comp_id),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            self.accessibility.clone(),
            self.focus_handle.clone(),
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for TreeViewConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for TreeViewConfig {
    fn merged(self, other: TreeViewConfig) -> TreeViewConfig {
        TreeViewConfig {
            row_height: other.row_height.or(self.row_height),
            indent_px: other.indent_px.or(self.indent_px),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for TreeGridConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for TreeGridConfig {
    fn merged(self, other: TreeGridConfig) -> TreeGridConfig {
        TreeGridConfig {
            row_height: other.row_height.or(self.row_height),
            indent_px: other.indent_px.or(self.indent_px),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}
