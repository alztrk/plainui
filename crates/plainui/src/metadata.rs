//! Component metadata registry: static, data-only facts about the
//! built-in components (accessibility role, interactivity, focus
//! and disabled behaviour, documentation anchor). Shared by the
//! showcase gallery and downstream tooling; behaviour stays in the
//! components themselves — this module never changes rendering.

use crate::accessibility::SemanticRole;

/// Static facts about one built-in component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComponentMetadata {
    /// Component name (e.g. `"Button"`).
    pub name: &'static str,
    /// Defining Rust module path.
    pub module_path: &'static str,
    /// Accessibility role registered by the component.
    pub role: SemanticRole,
    /// Accepts pointer/keyboard activation or value input.
    pub interactive: bool,
    /// Can receive keyboard focus.
    pub focusable: bool,
    /// Has a disabled state.
    pub has_disabled: bool,
    /// Documentation anchor (doc file, relative to the repo root).
    pub docs: &'static str,
}

const fn entry(
    name: &'static str,
    module_path: &'static str,
    role: SemanticRole,
    interactive: bool,
    focusable: bool,
    has_disabled: bool,
    docs: &'static str,
) -> ComponentMetadata {
    ComponentMetadata {
        name,
        module_path,
        role,
        interactive,
        focusable,
        has_disabled,
        docs,
    }
}

/// Registry of built-in components (sorted by name).
pub static COMPONENT_METADATA: &[ComponentMetadata] = &[
    entry(
        "AlertDialog",
        "plainui::components::overlays",
        SemanticRole::AlertDialog,
        true,
        true,
        false,
        "OVERLAYS.md",
    ),
    entry(
        "Avatar",
        "plainui::components::avatar",
        SemanticRole::Image,
        false,
        false,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "Badge",
        "plainui::components::badge",
        SemanticRole::StaticText,
        false,
        false,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "Button",
        "plainui::components::button",
        SemanticRole::Button,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "Card",
        "plainui::components::card",
        SemanticRole::Group,
        false,
        false,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "Checkbox",
        "plainui::components::checkbox",
        SemanticRole::Checkbox,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "ContextMenu",
        "plainui::components::menus",
        SemanticRole::Menu,
        true,
        true,
        true,
        "OVERLAYS.md",
    ),
    entry(
        "Dialog",
        "plainui::components::overlays",
        SemanticRole::Dialog,
        true,
        true,
        false,
        "OVERLAYS.md",
    ),
    entry(
        "Drawer",
        "plainui::components::overlays",
        SemanticRole::Dialog,
        true,
        true,
        false,
        "OVERLAYS.md",
    ),
    entry(
        "DropdownMenu",
        "plainui::components::menus",
        SemanticRole::Menu,
        true,
        true,
        true,
        "OVERLAYS.md",
    ),
    entry(
        "HoverCard",
        "plainui::components::overlays",
        SemanticRole::Group,
        false,
        false,
        false,
        "OVERLAYS.md",
    ),
    entry(
        "IconButton",
        "plainui::components::button",
        SemanticRole::Button,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "Input",
        "plainui::components::text_input",
        SemanticRole::TextInput,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "Label",
        "plainui::components::label",
        SemanticRole::Label,
        false,
        false,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "Popover",
        "plainui::components::overlays",
        SemanticRole::Group,
        true,
        true,
        false,
        "OVERLAYS.md",
    ),
    entry(
        "ProgressBar",
        "plainui::components::progress",
        SemanticRole::ProgressBar,
        false,
        false,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "RadioButton",
        "plainui::components::radio",
        SemanticRole::RadioButton,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "RadioGroup",
        "plainui::components::radio",
        SemanticRole::RadioGroup,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "ScrollArea",
        "plainui::components::scrollbar",
        SemanticRole::Group,
        true,
        false,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "Scrollbar",
        "plainui::components::scrollbar",
        SemanticRole::Scrollbar,
        true,
        false,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "Select",
        "plainui::components::select",
        SemanticRole::ComboBox,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "SelectableText",
        "plainui::components::selectable_text",
        SemanticRole::StaticText,
        true,
        true,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "Separator",
        "plainui::components::separator",
        SemanticRole::Group,
        false,
        false,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "Sheet",
        "plainui::components::overlays",
        SemanticRole::Dialog,
        true,
        true,
        false,
        "OVERLAYS.md",
    ),
    entry(
        "Skeleton",
        "plainui::components::skeleton",
        SemanticRole::Group,
        false,
        false,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "Slider",
        "plainui::components::slider",
        SemanticRole::Slider,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "Spinner",
        "plainui::components::spinner",
        SemanticRole::ProgressBar,
        false,
        false,
        false,
        "ACCESSIBILITY.md",
    ),
    entry(
        "Switch",
        "plainui::components::switch",
        SemanticRole::Switch,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "Tabs",
        "plainui::components::tabs",
        SemanticRole::TabList,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "Textarea",
        "plainui::components::text_input",
        SemanticRole::TextArea,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "Toast",
        "plainui::components::toast",
        SemanticRole::Status,
        true,
        false,
        false,
        "OVERLAYS.md",
    ),
    entry(
        "ToggleButton",
        "plainui::components::button",
        SemanticRole::ToggleButton,
        true,
        true,
        true,
        "SEMANTIC_ACTIONS.md",
    ),
    entry(
        "Tooltip",
        "plainui::components::tooltip",
        SemanticRole::Tooltip,
        false,
        false,
        false,
        "OVERLAYS.md",
    ),
];

/// All built-in component metadata (sorted by name).
#[must_use]
pub fn component_metadata() -> &'static [ComponentMetadata] {
    COMPONENT_METADATA
}

/// Metadata for one component by name.
#[must_use]
pub fn metadata_for(name: &str) -> Option<&'static ComponentMetadata> {
    COMPONENT_METADATA.iter().find(|entry| entry.name == name)
}

/// Number of registered components.
#[must_use]
pub fn metadata_count() -> usize {
    COMPONENT_METADATA.len()
}
