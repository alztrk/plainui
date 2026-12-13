//! uia (split from `mod.rs`; see the parent module docs).

use gpui::{Bounds, Window, point, px};
use std::collections::HashMap;

use super::queries::*;
use super::role::*;
use super::tree::*;

/// UIA `AriaProperties` text for an `aria-current` state:
/// `current=<value>` (e.g. `current=page`), `None` when unset.
/// The Windows provider publishes this verbatim through
/// `UIA_AriaPropertiesPropertyId`.
#[must_use]
pub(crate) fn aria_properties_text(current: Option<super::role::AriaCurrent>) -> Option<String> {
    current.map(|value| format!("current={}", value.name()))
}

/// UIA control-type id for a semantic role (Windows provider).
#[must_use]
pub fn uia_control_type(role: SemanticRole) -> i32 {
    use SemanticRole as R;
    match role {
        R::Window | R::Application | R::Dialog | R::AlertDialog => 50032, // Window
        R::Group | R::RadioGroup | R::Navigation => 50026,                // Group
        R::Button | R::ToggleButton => 50000,                             // Button
        R::Checkbox | R::Switch => 50002,                                 // CheckBox
        R::RadioButton => 50013,                                          // RadioButton
        R::TextInput | R::TextArea => 50004,                              // Edit
        R::StaticText | R::Label | R::Heading | R::Alert | R::Status => 50020, // Text
        R::Image => 50006,                                                // Image
        R::Link => 50005,                                                 // Hyperlink
        R::Slider => 50015,                                               // Slider
        R::ProgressBar => 50012,                                          // ProgressBar
        R::Scrollbar => 50014,                                            // ScrollBar
        R::Tab => 50019,                                                  // TabItem
        R::TabList => 50018,                                              // Tab
        R::TabPanel => 50033,                                             // Pane
        R::List | R::ListBox => 50008,                                    // List
        R::ListItem | R::Option => 50007,                                 // ListItem
        // NOTE: Tree/TreeItem are 50023/50024 in UIA
        // (`UIA_TreeControlTypeId`/`UIA_TreeItemControlTypeId`);
        // 50020 is Text and 50022 is ToolTip (both mapped above).
        R::Tree => 50023,                                              // Tree
        R::TreeItem => 50024,                                          // TreeItem
        R::Menu => 50009,                                              // Menu
        R::MenuBar => 50010,                                           // MenuBar
        R::MenuItem | R::MenuItemCheckbox | R::MenuItemRadio => 50011, // MenuItem
        R::Tooltip => 50022,                                           // ToolTip
        R::ComboBox => 50003,                                          // ComboBox
        R::Separator => 50038,                                         // Separator
        R::Toolbar => 50021,                                           // ToolBar
        R::Grid => 50029,                                              // Grid
        R::GridRow | R::GridCell => 50028,                             // DataItem
    }
}

pub(super) fn role_has_invoke(role: SemanticRole) -> bool {
    matches!(
        role,
        SemanticRole::Button
            | SemanticRole::ToggleButton
            | SemanticRole::Checkbox
            | SemanticRole::Switch
            | SemanticRole::RadioButton
            | SemanticRole::MenuItem
            | SemanticRole::MenuItemCheckbox
            | SemanticRole::MenuItemRadio
            | SemanticRole::Tab
            | SemanticRole::Option
            | SemanticRole::ListItem
            | SemanticRole::TreeItem
            | SemanticRole::Link
    )
}

pub(super) fn role_has_toggle(role: SemanticRole) -> bool {
    matches!(
        role,
        SemanticRole::ToggleButton
            | SemanticRole::Checkbox
            | SemanticRole::Switch
            | SemanticRole::MenuItemCheckbox
    )
}

pub(super) fn role_is_control(role: SemanticRole) -> bool {
    !matches!(
        role,
        SemanticRole::Group
            | SemanticRole::RadioGroup
            | SemanticRole::Navigation
            | SemanticRole::TabList
            | SemanticRole::TabPanel
            | SemanticRole::List
            | SemanticRole::ListBox
            | SemanticRole::Tree
            | SemanticRole::Menu
            | SemanticRole::MenuBar
            | SemanticRole::Application
            | SemanticRole::Toolbar
            | SemanticRole::Grid
    )
}

/// Build the Windows UI Automation snapshot for `window` from the
/// live tree and publish it to GPUI's provider (Windows only;
/// no-op elsewhere). Called once per frame from the lifecycle
/// sweep; the platform setter compares before storing.
#[allow(
    clippy::too_many_lines,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap
)] // one-pass snapshot build; UTF-16 offset is bounded by the text length and fits i32
pub(crate) fn sync_uia_snapshot(window: &mut Window) {
    // Semantic-action dispatch works on every platform (UIA is
    // just one caller); install once per window.
    crate::semantic_actions::ensure_installed(window);
    #[cfg(not(target_os = "windows"))]
    {
        let _ = window;
    }
    #[cfg(target_os = "windows")]
    {
        let window_id = window.window_handle().window_id();
        // Dirty tracking: unchanged trees skip the snapshot build
        // entirely (the platform setter also compares, but avoids
        // the per-frame clone/sort/string work).
        let already_synced = UIA_SYNCED.with(|synced| synced.borrow().contains(&window_id));
        let dirty = UIA_DIRTY.with(|dirty| dirty.borrow().contains(&window_id));
        if already_synced && !dirty {
            return;
        }
        let snapshot = build_uia_snapshot(window);
        UIA_DIRTY.with(|dirty| {
            dirty.borrow_mut().remove(&window_id);
        });
        UIA_SYNCED.with(|synced| {
            synced.borrow_mut().insert(window_id);
        });
        window.set_uia_snapshot(snapshot);
    }
}

/// Build the UIA snapshot nodes for `window` from the live tree
/// (cross-platform: [`gpui::UiaSnapshotNode`] is a plain data
/// type; only the Windows provider consumes it). Split from
/// [`sync_uia_snapshot`] so the mapping is unit-testable.
#[must_use]
#[allow(
    clippy::too_many_lines,
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap
)] // one-pass snapshot build; UTF-16 offset is bounded by the text length and fits i32
pub(crate) fn build_uia_snapshot(window: &mut Window) -> Vec<gpui::UiaSnapshotNode> {
    let window_id = window.window_handle().window_id();
    let viewport = window.viewport_size();
    let viewport_bounds = Bounds::new(point(px(0.0), px(0.0)), viewport);
    let nodes = accessibility_tree(window_id);
    let mut snapshot: Vec<gpui::UiaSnapshotNode> = Vec::with_capacity(nodes.len() + 1);
    snapshot.push(gpui::UiaSnapshotNode {
        control_type: uia_control_type(SemanticRole::Window),
        name: String::new(),
        automation_id: "plainui-window-root".to_owned(),
        bounds: viewport_bounds,
        parent: None,
        is_control_element: true,
        is_enabled: true,
        is_keyboard_focusable: false,
        has_keyboard_focus: false,
        is_offscreen: false,
        is_window_root: true,
        ..Default::default()
    });
    // Path -> snapshot index (root occupies index 0).
    let mut index_by_path: HashMap<String, usize> = HashMap::new();
    for (position, node) in nodes.iter().enumerate() {
        index_by_path.insert(path_key(&node.path), position + 1);
    }
    for node in &nodes {
        let info = &node.info;
        // Longest registered proper prefix is the parent.
        let mut parent = 0usize;
        for prefix_len in (1..node.path.len()).rev() {
            if let Some(&index) = index_by_path.get(&path_key(&node.path[..prefix_len])) {
                parent = index;
                break;
            }
        }
        let role = info.role;
        let toggle_state = if role_has_toggle(role) {
            Some(if info.indeterminate {
                2
            } else {
                match info.checked {
                    Some(true) => 1,
                    _ => 0,
                }
            })
        } else {
            None
        };
        let is_selected = matches!(
            role,
            SemanticRole::RadioButton
                | SemanticRole::Tab
                | SemanticRole::Option
                | SemanticRole::ListItem
                | SemanticRole::TreeItem
                | SemanticRole::MenuItemRadio
        )
        .then(|| info.selected.unwrap_or(false));
        let range_value = match (info.value_min, info.value_max, info.value_now) {
            (Some(min), Some(max), Some(now)) => Some((
                min,
                max,
                now,
                role == SemanticRole::ProgressBar || info.read_only,
            )),
            _ => None,
        };
        let text = info
            .text_value
            .as_ref()
            .map(std::string::ToString::to_string);
        let text_selection_utf16 = match (&text, info.selection_start, info.selection_end) {
            (Some(text), Some(start), Some(end)) => {
                let to_utf16 = |offset: usize| -> i32 {
                    crate::text_mapping::utf16_offset_for_byte(text, offset) as i32
                };
                Some((to_utf16(start), to_utf16(end)))
            }
            _ => None,
        };
        let scroll = match (
            info.scroll_offset_x,
            info.scroll_offset_y,
            info.scroll_viewport_width,
            info.scroll_viewport_height,
            info.scroll_content_width,
            info.scroll_content_height,
        ) {
            (Some(offset_x), Some(offset_y), Some(vw), Some(vh), Some(cw), Some(ch)) => {
                Some(gpui::UiaScrollInfo {
                    offset_x,
                    offset_y,
                    viewport_width: vw,
                    viewport_height: vh,
                    content_width: cw,
                    content_height: ch,
                })
            }
            _ => None,
        };
        // GridItem needs row+column; spans default to 1 when
        // unset (and clamp to the UIA minimum of 1). Row-only
        // nodes (DataGrid GridRow intermediates carry no
        // column) still get no grid info, so they never
        // masquerade as the cell at column 0 in GetItem.
        // Header cells keep row = -1 here; the Windows
        // provider excludes them from 0-based grid indexing.
        let grid = match (info.grid_row, info.grid_column) {
            (Some(row), Some(column)) => Some(gpui::UiaGridInfo {
                row,
                column,
                row_span: info.grid_row_span.unwrap_or(1).max(1),
                column_span: info.grid_column_span.unwrap_or(1).max(1),
            }),
            _ => None,
        };
        snapshot.push(gpui::UiaSnapshotNode {
            control_type: uia_control_type(role),
            name: info
                .name
                .as_ref()
                .map_or_default(std::string::ToString::to_string),
            automation_id: path_key(&node.path),
            bounds: node.bounds,
            parent: Some(parent),
            is_control_element: role_is_control(role),
            is_enabled: !info.disabled,
            is_keyboard_focusable: node.focusable,
            has_keyboard_focus: node.focused,
            is_offscreen: !node.bounds.intersects(&viewport_bounds),
            is_window_root: false,
            has_invoke: role_has_invoke(role),
            toggle_state,
            is_selected,
            has_expand_collapse: info.expanded.is_some()
                || matches!(role, SemanticRole::ComboBox | SemanticRole::MenuItem),
            is_expanded: info.expanded.unwrap_or(false),
            value_text: info
                .value_text
                .as_ref()
                .map(std::string::ToString::to_string),
            value_is_read_only: info.read_only,
            range_value,
            text,
            text_selection_utf16,
            scroll,
            scroll_container: None,
            has_selection_container: matches!(
                role,
                SemanticRole::TabList
                    | SemanticRole::List
                    | SemanticRole::ListBox
                    | SemanticRole::Tree
                    | SemanticRole::RadioGroup
            ),
            can_select_multiple: info.can_select_multiple,
            is_selection_required: info.selection_required,
            grid,
            aria_properties: aria_properties_text(info.current),
        });
    }
    // Second pass: nearest scroll-container ancestor per node.
    for index in 1..snapshot.len() {
        let mut cursor = snapshot[index].parent;
        while let Some(parent) = cursor {
            if snapshot[parent].scroll.is_some() {
                snapshot[index].scroll_container = Some(parent);
                break;
            }
            cursor = snapshot[parent].parent;
        }
    }
    snapshot
}
