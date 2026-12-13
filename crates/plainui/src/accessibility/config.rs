//! config (split from `mod.rs`; see the parent module docs).

use crate::style::Style;
use gpui::SharedString;

use super::role::*;

/// Reusable accessibility defaults (const-friendly static data;
/// runtime/dynamic text goes through `AccessibilityInfo` builders
/// on components). Merge rule: only set fields override.
#[derive(Clone, Copy, Debug, PartialEq)]
#[allow(clippy::struct_excessive_bools)] // independent per-field accessibility state flags
pub struct AccessibilityConfig {
    /// Master switch for registration (default `true`).
    pub enabled: bool,
    /// High-contrast preference (default follows the OS).
    pub high_contrast: HighContrastPreference,
    /// Semantic role override.
    pub role: Option<SemanticRole>,
    /// Accessible name (static).
    pub label: Option<&'static str>,
    /// Accessible description (static).
    pub description: Option<&'static str>,
    /// Id of the node providing the name (relationship).
    pub labelled_by: Option<&'static str>,
    /// Id of the node providing the description (relationship).
    pub described_by: Option<&'static str>,
    /// Error text announced with invalid state (static).
    pub error_description: Option<&'static str>,
    /// Exclude from the accessibility tree entirely.
    pub hidden: bool,
    /// Decorative content: never registered as a node.
    pub decorative: bool,
    /// Required-field state.
    pub required: bool,
    /// Invalid state (with `error_description` where relevant).
    pub invalid: bool,
    /// Read-only state.
    pub read_only: bool,
    /// Expanded state (disclosure/overlay triggers).
    pub expanded: Option<bool>,
    /// Selected state.
    pub selected: Option<bool>,
    /// Checked state.
    pub checked: Option<bool>,
    /// `aria-current` state (the current item within a container,
    /// e.g. the current breadcrumb page).
    pub current: Option<AriaCurrent>,
    /// Focus-visible indicator style (painted when keyboard focus).
    pub focus_visible_style: Option<Style>,
}

impl Default for AccessibilityConfig {
    fn default() -> AccessibilityConfig {
        AccessibilityConfig::new()
    }
}

impl AccessibilityConfig {
    /// Empty defaults (enabled, nothing else set).
    #[must_use]
    pub const fn new() -> AccessibilityConfig {
        AccessibilityConfig {
            enabled: true,
            high_contrast: HighContrastPreference::System,
            role: None,
            label: None,
            description: None,
            labelled_by: None,
            described_by: None,
            error_description: None,
            hidden: false,
            decorative: false,
            required: false,
            invalid: false,
            read_only: false,
            expanded: None,
            selected: None,
            checked: None,
            current: None,
            focus_visible_style: None,
        }
    }

    /// Master switch.
    #[must_use]
    pub const fn enabled(mut self, value: bool) -> AccessibilityConfig {
        self.enabled = value;
        self
    }

    /// High-contrast preference.
    #[must_use]
    pub const fn high_contrast(mut self, value: HighContrastPreference) -> AccessibilityConfig {
        self.high_contrast = value;
        self
    }

    /// Effective high-contrast state right now.
    #[must_use]
    pub fn effective_high_contrast(&self) -> bool {
        self.high_contrast.effective()
    }

    /// Semantic role override.
    #[must_use]
    pub const fn role(mut self, role: SemanticRole) -> AccessibilityConfig {
        self.role = Some(role);
        self
    }

    /// Accessible name.
    #[must_use]
    pub const fn label(mut self, label: &'static str) -> AccessibilityConfig {
        self.label = Some(label);
        self
    }

    /// Accessible description.
    #[must_use]
    pub const fn description(mut self, description: &'static str) -> AccessibilityConfig {
        self.description = Some(description);
        self
    }

    /// Name-providing relationship (target node id).
    #[must_use]
    pub const fn labelled_by(mut self, id: &'static str) -> AccessibilityConfig {
        self.labelled_by = Some(id);
        self
    }

    /// Description-providing relationship (target node id).
    #[must_use]
    pub const fn described_by(mut self, id: &'static str) -> AccessibilityConfig {
        self.described_by = Some(id);
        self
    }

    /// Error text for invalid state.
    #[must_use]
    pub const fn error_description(mut self, text: &'static str) -> AccessibilityConfig {
        self.error_description = Some(text);
        self
    }

    /// Exclude from the accessibility tree.
    #[must_use]
    pub const fn hidden(mut self, value: bool) -> AccessibilityConfig {
        self.hidden = value;
        self
    }

    /// Mark decorative (never registered).
    #[must_use]
    pub const fn decorative(mut self, value: bool) -> AccessibilityConfig {
        self.decorative = value;
        self
    }

    /// Required state.
    #[must_use]
    pub const fn required(mut self, value: bool) -> AccessibilityConfig {
        self.required = value;
        self
    }

    /// Invalid state.
    #[must_use]
    pub const fn invalid(mut self, value: bool) -> AccessibilityConfig {
        self.invalid = value;
        self
    }

    /// Read-only state.
    #[must_use]
    pub const fn read_only(mut self, value: bool) -> AccessibilityConfig {
        self.read_only = value;
        self
    }

    /// Expanded state.
    #[must_use]
    pub const fn expanded(mut self, value: Option<bool>) -> AccessibilityConfig {
        self.expanded = value;
        self
    }

    /// Selected state.
    #[must_use]
    pub const fn selected(mut self, value: Option<bool>) -> AccessibilityConfig {
        self.selected = value;
        self
    }

    /// Checked state.
    #[must_use]
    pub const fn checked(mut self, value: Option<bool>) -> AccessibilityConfig {
        self.checked = value;
        self
    }

    /// `aria-current` state (set fields win in merges).
    #[must_use]
    pub const fn current(mut self, value: Option<AriaCurrent>) -> AccessibilityConfig {
        self.current = value;
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub const fn focus_visible_style(mut self, style: Style) -> AccessibilityConfig {
        self.focus_visible_style = Some(style);
        self
    }
}

/// Resolved runtime accessibility information for one component
/// instance (role + name/description + live state). Built from the
/// component's own semantics, then merged with
/// [`AccessibilityConfig`]s (later merges win per set field).
#[derive(Clone, Debug, PartialEq, Default)]
#[allow(clippy::struct_excessive_bools)] // independent per-field accessibility state flags
pub struct AccessibilityInfo {
    /// Semantic role.
    pub role: SemanticRole,
    /// Accessible name.
    pub name: Option<SharedString>,
    /// Accessible description.
    pub description: Option<SharedString>,
    /// Name-providing relationship target.
    pub labelled_by: Option<SharedString>,
    /// Description-providing relationship target.
    pub described_by: Option<SharedString>,
    /// Error text (announced with invalid state).
    pub error_description: Option<SharedString>,
    /// Excluded from the tree.
    pub hidden: bool,
    /// Decorative (never registered).
    pub decorative: bool,
    /// Required state.
    pub required: bool,
    /// Invalid state.
    pub invalid: bool,
    /// Read-only state.
    pub read_only: bool,
    /// Expanded state.
    pub expanded: Option<bool>,
    /// Selected state.
    pub selected: Option<bool>,
    /// Checked state.
    pub checked: Option<bool>,
    /// `aria-current` state: the current item within a container
    /// (e.g. the current page in a breadcrumb trail).
    pub current: Option<AriaCurrent>,
    /// Indeterminate (mixed) checked state.
    pub indeterminate: bool,
    /// Selection container requires a selection (tabs/radio groups).
    pub selection_required: bool,
    /// Selection container supports multi-selection.
    pub can_select_multiple: bool,
    /// Disabled state.
    pub disabled: bool,
    /// Value text (sliders, progress, inputs: current value).
    pub value_text: Option<SharedString>,
    /// Range-value minimum (sliders/progress).
    pub value_min: Option<f64>,
    /// Range-value maximum (sliders/progress).
    pub value_max: Option<f64>,
    /// Range-value current value (sliders/progress).
    pub value_now: Option<f64>,
    /// Document text for the UIA Text pattern (never set for
    /// password fields).
    pub text_value: Option<SharedString>,
    /// Text selection start (UTF-8 byte offset).
    pub selection_start: Option<usize>,
    /// Text selection end (UTF-8 byte offset).
    pub selection_end: Option<usize>,
    /// Scroll container: horizontal scrolled amount (logical px).
    pub scroll_offset_x: Option<f64>,
    /// Scroll container: vertical scrolled amount (logical px).
    pub scroll_offset_y: Option<f64>,
    /// Scroll container: viewport width (logical px).
    pub scroll_viewport_width: Option<f64>,
    /// Scroll container: viewport height (logical px).
    pub scroll_viewport_height: Option<f64>,
    /// Scroll container: content width (logical px).
    pub scroll_content_width: Option<f64>,
    /// Scroll container: content height (logical px).
    pub scroll_content_height: Option<f64>,
    /// Grid row index (emitted by `DataGrid`; header row is -1).
    pub grid_row: Option<i32>,
    /// Grid foundation: column index.
    pub grid_column: Option<i32>,
    /// Grid foundation: row span.
    pub grid_row_span: Option<i32>,
    /// Grid foundation: column span.
    pub grid_column_span: Option<i32>,
    /// Focus-visible indicator style.
    pub focus_visible_style: Option<Style>,
    pub(crate) generation: u64,
}

impl AccessibilityInfo {
    /// Info for a role with no name/states.
    #[must_use]
    pub fn for_role(role: SemanticRole) -> AccessibilityInfo {
        AccessibilityInfo {
            role,
            ..AccessibilityInfo::default()
        }
    }

    /// Merge a reusable config over this info (set fields win;
    /// `enabled = false` hides the node).
    pub fn merge_config(&mut self, config: &AccessibilityConfig) {
        if !config.enabled {
            self.hidden = true;
        }
        if let Some(role) = config.role {
            self.role = role;
        }
        if let Some(label) = config.label {
            self.name = Some(label.into());
        }
        if let Some(description) = config.description {
            self.description = Some(description.into());
        }
        if let Some(target) = config.labelled_by {
            self.labelled_by = Some(target.into());
        }
        if let Some(target) = config.described_by {
            self.described_by = Some(target.into());
        }
        if let Some(error) = config.error_description {
            self.error_description = Some(error.into());
        }
        self.hidden |= config.hidden;
        self.decorative |= config.decorative;
        self.required |= config.required;
        self.invalid |= config.invalid;
        self.read_only |= config.read_only;
        if config.expanded.is_some() {
            self.expanded = config.expanded;
        }
        if config.selected.is_some() {
            self.selected = config.selected;
        }
        if config.checked.is_some() {
            self.checked = config.checked;
        }
        if config.current.is_some() {
            self.current = config.current;
        }
        if config.focus_visible_style.is_some() {
            self.focus_visible_style = config.focus_visible_style;
        }
    }

    /// Set the accessible name.
    #[must_use]
    pub fn name(mut self, name: impl Into<SharedString>) -> AccessibilityInfo {
        self.name = Some(name.into());
        self
    }

    /// Set the accessible description.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> AccessibilityInfo {
        self.description = Some(description.into());
        self
    }

    /// Whether this info should produce a tree node.
    #[must_use]
    pub fn should_register(&self) -> bool {
        !self.hidden && !self.decorative
    }

    /// Mark decorative (excluded from the tree).
    #[must_use]
    pub fn decorative(mut self, value: bool) -> AccessibilityInfo {
        self.decorative = value;
        self
    }

    /// Hide from the accessibility tree.
    #[must_use]
    pub fn hidden(mut self, value: bool) -> AccessibilityInfo {
        self.hidden = value;
        self
    }

    /// Set required state.
    #[must_use]
    pub fn required(mut self, value: bool) -> AccessibilityInfo {
        self.required = value;
        self
    }

    /// Set disabled state.
    #[must_use]
    pub fn disabled(mut self, value: bool) -> AccessibilityInfo {
        self.disabled = value;
        self
    }

    /// Set the `aria-current` state.
    #[must_use]
    pub const fn current(mut self, value: AriaCurrent) -> AccessibilityInfo {
        self.current = Some(value);
        self
    }
}

impl AccessibilityConfig {
    /// Merge `other` over `self` (set fields win; boolean state
    /// flags OR together; `enabled` requires both).
    #[must_use]
    pub fn merged(self, other: AccessibilityConfig) -> AccessibilityConfig {
        AccessibilityConfig {
            enabled: self.enabled && other.enabled,
            high_contrast: other.high_contrast,
            role: other.role.or(self.role),
            label: other.label.or(self.label),
            description: other.description.or(self.description),
            labelled_by: other.labelled_by.or(self.labelled_by),
            described_by: other.described_by.or(self.described_by),
            error_description: other.error_description.or(self.error_description),
            hidden: self.hidden || other.hidden,
            decorative: self.decorative || other.decorative,
            required: self.required || other.required,
            invalid: self.invalid || other.invalid,
            read_only: self.read_only || other.read_only,
            expanded: other.expanded.or(self.expanded),
            selected: other.selected.or(self.selected),
            checked: other.checked.or(self.checked),
            current: other.current.or(self.current),
            focus_visible_style: other.focus_visible_style.or(self.focus_visible_style),
        }
    }
}

/// Shared accessor so every component config exposes the same
/// `.accessibility(..)` builder without repeating bodies.
pub trait ComponentAccessibilityConfig: Sized {
    /// The accessibility defaults field.
    fn accessibility_field(&mut self) -> &mut AccessibilityConfig;

    /// Set accessibility defaults (merged over any previous).
    #[must_use]
    fn accessibility(mut self, config: AccessibilityConfig) -> Self {
        let field = self.accessibility_field();
        *field = field.merged(config);
        self
    }
}
