//! Accessibility Engine: semantic roles, accessible naming/state,
//! and a real window-scoped accessibility tree built from component
//! registrations during paint.
//!
//! Honesty boundary (see `ACCESSIBILITY.md`): this module provides
//! the platform-independent semantic model — roles, names,
//! descriptions, states, relationships, bounds, focus tracking —
//! plus a snapshot/inspector API over the live tree. On Windows
//! the tree is bridged to UI Automation
//! ([`AccessibilityPlatform::WindowsUiAutomation`]): fragment
//! navigation plus Invoke/Toggle/SelectionItem/ExpandCollapse/
//! Value/RangeValue patterns dispatched as synthetic input at
//! element centres. No UIA events are raised, and macOS/Linux
//! report `MetadataOnly`. Metadata alone is never reported as
//! screen-reader support on platforms without a provider.

use crate::style::Style;
use gpui::{
    AnyElement, App, Bounds, Display, Element, ElementId, FocusHandle, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Pixels, Position, SharedString, Style as GpuiStyle,
    Window, WindowId, point, px,
};
use std::cell::RefCell;
use std::collections::HashMap;

/// Typed semantic role, mapped per platform by native providers
/// (ARIA-like names, native meanings — see `ACCESSIBILITY.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum SemanticRole {
    /// Top-level window/application surface.
    Window,
    /// Application root grouping.
    Application,
    /// Generic grouping container.
    #[default]
    Group,
    /// Push button.
    Button,
    /// Toggle button (pressed state exposed).
    ToggleButton,
    /// Checkbox (checked/mixed state).
    Checkbox,
    /// Radio button (selected state).
    RadioButton,
    /// Radio group container.
    RadioGroup,
    /// Switch (checked state).
    Switch,
    /// Single-line text input.
    TextInput,
    /// Multi-line text area.
    TextArea,
    /// Static (non-interactive) text.
    StaticText,
    /// Form label associated with a control.
    Label,
    /// Image/graphic.
    Image,
    /// Link.
    Link,
    /// Slider (range value).
    Slider,
    /// Progress indicator (range value).
    ProgressBar,
    /// Scrollbar.
    Scrollbar,
    /// Tab (selected state).
    Tab,
    /// Tab list container.
    TabList,
    /// Tab panel content.
    TabPanel,
    /// List container.
    List,
    /// List item.
    ListItem,
    /// Menu container.
    Menu,
    /// Menu bar container.
    MenuBar,
    /// Menu item.
    MenuItem,
    /// Menu item with checkbox state.
    MenuItemCheckbox,
    /// Menu item with radio state.
    MenuItemRadio,
    /// Modal dialog surface.
    Dialog,
    /// Modal alert dialog surface.
    AlertDialog,
    /// Live-region alert announcement.
    Alert,
    /// Tooltip bubble.
    Tooltip,
    /// Combo box (select trigger).
    ComboBox,
    /// List box (option list).
    ListBox,
    /// Selectable option.
    Option,
    /// Decorative/semantic separator.
    Separator,
    /// Heading text.
    Heading,
    /// Status/live region text.
    Status,
    /// Toolbar container.
    Toolbar,
    /// Data grid container (rows/cells carry grid indices).
    Grid,
    /// Grid row.
    GridRow,
    /// Grid cell.
    GridCell,
}

impl SemanticRole {
    /// All roles.
    pub const ALL: [SemanticRole; 42] = [
        SemanticRole::Window,
        SemanticRole::Application,
        SemanticRole::Group,
        SemanticRole::Button,
        SemanticRole::ToggleButton,
        SemanticRole::Checkbox,
        SemanticRole::RadioButton,
        SemanticRole::RadioGroup,
        SemanticRole::Switch,
        SemanticRole::TextInput,
        SemanticRole::TextArea,
        SemanticRole::StaticText,
        SemanticRole::Label,
        SemanticRole::Image,
        SemanticRole::Link,
        SemanticRole::Slider,
        SemanticRole::ProgressBar,
        SemanticRole::Scrollbar,
        SemanticRole::Tab,
        SemanticRole::TabList,
        SemanticRole::TabPanel,
        SemanticRole::List,
        SemanticRole::ListItem,
        SemanticRole::Menu,
        SemanticRole::MenuBar,
        SemanticRole::MenuItem,
        SemanticRole::MenuItemCheckbox,
        SemanticRole::MenuItemRadio,
        SemanticRole::Dialog,
        SemanticRole::AlertDialog,
        SemanticRole::Alert,
        SemanticRole::Tooltip,
        SemanticRole::ComboBox,
        SemanticRole::ListBox,
        SemanticRole::Option,
        SemanticRole::Separator,
        SemanticRole::Heading,
        SemanticRole::Status,
        SemanticRole::Toolbar,
        SemanticRole::Grid,
        SemanticRole::GridRow,
        SemanticRole::GridCell,
    ];

    /// Stable machine name (config/TOML).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            SemanticRole::Window => "window",
            SemanticRole::Application => "application",
            SemanticRole::Group => "group",
            SemanticRole::Button => "button",
            SemanticRole::ToggleButton => "toggle-button",
            SemanticRole::Checkbox => "checkbox",
            SemanticRole::RadioButton => "radio-button",
            SemanticRole::RadioGroup => "radio-group",
            SemanticRole::Switch => "switch",
            SemanticRole::TextInput => "text-input",
            SemanticRole::TextArea => "text-area",
            SemanticRole::StaticText => "static-text",
            SemanticRole::Label => "label",
            SemanticRole::Image => "image",
            SemanticRole::Link => "link",
            SemanticRole::Slider => "slider",
            SemanticRole::ProgressBar => "progress-bar",
            SemanticRole::Scrollbar => "scrollbar",
            SemanticRole::Tab => "tab",
            SemanticRole::TabList => "tab-list",
            SemanticRole::TabPanel => "tab-panel",
            SemanticRole::List => "list",
            SemanticRole::ListItem => "list-item",
            SemanticRole::Menu => "menu",
            SemanticRole::MenuBar => "menu-bar",
            SemanticRole::MenuItem => "menu-item",
            SemanticRole::MenuItemCheckbox => "menu-item-checkbox",
            SemanticRole::MenuItemRadio => "menu-item-radio",
            SemanticRole::Dialog => "dialog",
            SemanticRole::AlertDialog => "alert-dialog",
            SemanticRole::Alert => "alert",
            SemanticRole::Tooltip => "tooltip",
            SemanticRole::ComboBox => "combo-box",
            SemanticRole::ListBox => "list-box",
            SemanticRole::Option => "option",
            SemanticRole::Separator => "separator",
            SemanticRole::Heading => "heading",
            SemanticRole::Status => "status",
            SemanticRole::Toolbar => "toolbar",
            SemanticRole::Grid => "grid",
            SemanticRole::GridRow => "grid-row",
            SemanticRole::GridCell => "grid-cell",
        }
    }

    /// Parse a machine name (`button`, `toggle-button`, `text-input`, …;
    /// underscores accepted).
    #[must_use]
    pub fn from_name(name: &str) -> Option<SemanticRole> {
        let normalized = name.trim().to_lowercase().replace('_', "-");
        SemanticRole::ALL
            .iter()
            .copied()
            .find(|role| role.name() == normalized)
    }
}

/// High-contrast preference (`[accessibility] high_contrast`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HighContrastPreference {
    /// Follow the OS setting where queryable (Windows; `false`
    /// elsewhere until a native query exists).
    #[default]
    System,
    /// Force high-contrast treatment.
    On,
    /// Never apply high-contrast treatment.
    Off,
}

impl HighContrastPreference {
    /// Parse `system|on|off` (also `true|false`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<HighContrastPreference> {
        Some(match name.trim().to_lowercase().as_str() {
            "system" | "auto" => HighContrastPreference::System,
            "on" | "true" | "yes" => HighContrastPreference::On,
            "off" | "false" | "no" => HighContrastPreference::Off,
            _ => return None,
        })
    }

    /// Effective value right now.
    #[must_use]
    pub fn effective(self) -> bool {
        match self {
            HighContrastPreference::System => system_high_contrast().unwrap_or(false),
            HighContrastPreference::On => true,
            HighContrastPreference::Off => false,
        }
    }
}

/// Query the OS high-contrast setting where a native query exists.
/// Windows: `SPI_GETHIGHCONTRAST` (`HCF_HIGHCONTRASTON` flag).
/// Other platforms: `None` (unknown — callers fall back).
#[must_use]
pub fn system_high_contrast() -> Option<bool> {
    #[cfg(windows)]
    {
        high_contrast_windows()
    }
    #[cfg(not(windows))]
    {
        None
    }
}

#[cfg(windows)]
#[allow(unsafe_code)] // justified: single Win32 settings query (see reduced-motion in motion.rs)
fn high_contrast_windows() -> Option<bool> {
    #[repr(C)]
    struct HighContrast {
        cb_size: u32,
        flags: u32,
        default_scheme: *mut u16,
    }
    // SAFETY: SPI_GETHIGHCONTRAST with a correctly sized struct;
    // the buffer outlives the call and is only read afterwards.
    unsafe {
        let mut hc = HighContrast {
            cb_size: std::mem::size_of::<HighContrast>() as u32,
            flags: 0,
            default_scheme: std::ptr::null_mut(),
        };
        let ok = SystemParametersInfoW(
            66, // SPI_GETHIGHCONTRAST
            std::mem::size_of::<HighContrast>() as u32,
            std::ptr::from_mut(&mut hc).cast::<std::ffi::c_void>(),
            0,
        );
        if ok == 0 {
            None
        } else {
            Some(hc.flags & 0x0000_0001 != 0) // HCF_HIGHCONTRASTON
        }
    }
}

#[cfg(windows)]
#[allow(unsafe_code)] // justified: single Win32 settings query
unsafe extern "system" {
    fn SystemParametersInfoW(
        action: u32,
        param: u32,
        result: *mut std::ffi::c_void,
        flags: u32,
    ) -> i32;
}

/// Reusable accessibility defaults (const-friendly static data;
/// runtime/dynamic text goes through `AccessibilityInfo` builders
/// on components). Merge rule: only set fields override.
#[derive(Clone, Copy, Debug, PartialEq)]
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
    fn accessibility(mut self, config: AccessibilityConfig) -> Self {
        let field = self.accessibility_field();
        *field = field.merged(config);
        self
    }
}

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

thread_local! {
    /// Nodes grouped by window. Per-window vectors keep the
    /// per-frame registration path allocation-free when unchanged:
    /// lookup compares path slices in place and only clones on
    /// insert/change.
    static ACCESSIBILITY_REGISTRY: RefCell<HashMap<WindowId, Vec<AccessibilityNode>>> =
        RefCell::new(HashMap::new());
    /// Windows whose tree changed since the last UIA snapshot
    /// publish (dirty tracking: unchanged trees skip the build).
    static UIA_DIRTY: RefCell<std::collections::HashSet<WindowId>> =
        RefCell::new(std::collections::HashSet::new());
    /// Windows that have published at least one snapshot.
    static UIA_SYNCED: RefCell<std::collections::HashSet<WindowId>> =
        RefCell::new(std::collections::HashSet::new());
}

fn mark_uia_dirty(window_id: WindowId) {
    UIA_DIRTY.with(|dirty| {
        dirty.borrow_mut().insert(window_id);
    });
}

fn same_semantics(a: &AccessibilityInfo, b: &AccessibilityInfo) -> bool {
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
        let nodes = registry.entry(window_id).or_default();
        if let Some(existing) = nodes.iter_mut().find(|node| node.path == path) {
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
        nodes.push(AccessibilityNode {
            window: window_id,
            path: path.to_vec(),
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
        let before: HashMap<WindowId, usize> = registry
            .iter()
            .map(|(id, nodes)| (*id, nodes.len()))
            .collect();
        registry.retain(|_, nodes| {
            nodes.retain(|node| generation.saturating_sub(node.info.generation) <= 1);
            !nodes.is_empty()
        });
        for (id, len_before) in before {
            let len_after = registry.get(&id).map_or(0, Vec::len);
            if len_after != len_before {
                mark_uia_dirty(id);
            }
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
    let mut nodes: Vec<AccessibilityNode> = ACCESSIBILITY_REGISTRY.with(|registry| {
        registry
            .borrow()
            .get(&window_id)
            .cloned()
            .unwrap_or_default()
    });
    nodes.sort_by(|a, b| {
        a.path
            .len()
            .cmp(&b.path.len())
            .then_with(|| path_key(&a.path).cmp(&path_key(&b.path)))
    });
    nodes
}

/// UIA control-type id for a semantic role (Windows provider).
#[must_use]
pub fn uia_control_type(role: SemanticRole) -> i32 {
    use SemanticRole as R;
    match role {
        R::Window | R::Application | R::Dialog | R::AlertDialog => 50032, // Window
        R::Group | R::RadioGroup => 50026,                                // Group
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
        R::Menu => 50009,                                                 // Menu
        R::MenuBar => 50010,                                              // MenuBar
        R::MenuItem | R::MenuItemCheckbox | R::MenuItemRadio => 50011,    // MenuItem
        R::Tooltip => 50022,                                              // ToolTip
        R::ComboBox => 50003,                                             // ComboBox
        R::Separator => 50038,                                            // Separator
        R::Toolbar => 50021,                                              // ToolBar
        R::Grid => 50029,                                                 // Grid
        R::GridRow | R::GridCell => 50028,                                // DataItem
    }
}

fn role_has_invoke(role: SemanticRole) -> bool {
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
            | SemanticRole::Link
    )
}

fn role_has_toggle(role: SemanticRole) -> bool {
    matches!(
        role,
        SemanticRole::ToggleButton
            | SemanticRole::Checkbox
            | SemanticRole::Switch
            | SemanticRole::MenuItemCheckbox
    )
}

fn role_is_control(role: SemanticRole) -> bool {
    !matches!(
        role,
        SemanticRole::Group
            | SemanticRole::RadioGroup
            | SemanticRole::TabList
            | SemanticRole::TabPanel
            | SemanticRole::List
            | SemanticRole::ListBox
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
            let text = info.text_value.as_ref().map(|text| text.to_string());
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
            let grid = match (
                info.grid_row,
                info.grid_column,
                info.grid_row_span,
                info.grid_column_span,
            ) {
                (Some(row), Some(column), Some(row_span), Some(column_span)) => {
                    Some(gpui::UiaGridInfo {
                        row,
                        column,
                        row_span,
                        column_span,
                    })
                }
                _ => None,
            };
            snapshot.push(gpui::UiaSnapshotNode {
                control_type: uia_control_type(role),
                name: info
                    .name
                    .as_ref()
                    .map(|name| name.to_string())
                    .unwrap_or_default(),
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
                value_text: info.value_text.as_ref().map(|text| text.to_string()),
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
                        | SemanticRole::RadioGroup
                ),
                can_select_multiple: info.can_select_multiple,
                is_selection_required: info.selection_required,
                grid,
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
        UIA_DIRTY.with(|dirty| {
            dirty.borrow_mut().remove(&window_id);
        });
        UIA_SYNCED.with(|synced| {
            synced.borrow_mut().insert(window_id);
        });
        window.set_uia_snapshot(snapshot);
    }
}

/// Automation id for an element path (the stable runtime
/// identity used by UIA and semantic-action dispatch).
#[must_use]
pub fn path_automation_id(path: &[ElementId]) -> String {
    path_key(path)
}

pub(crate) fn path_key(path: &[ElementId]) -> String {
    path.iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join("/")
}

/// Number of live nodes for a window (diagnostics/inspector).
#[must_use]
pub fn node_count(window_id: WindowId) -> usize {
    ACCESSIBILITY_REGISTRY.with(|registry| registry.borrow().get(&window_id).map_or(0, Vec::len))
}

/// Drop all nodes for a window (window-close cleanup).
pub fn clear_window(window_id: WindowId) {
    ACCESSIBILITY_REGISTRY.with(|registry| {
        registry.borrow_mut().remove(&window_id);
    });
}

/// Native accessibility platform support actually implemented.
/// `MetadataOnly` = semantic tree only, no OS bridge yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccessibilityPlatform {
    /// Semantic model + tree only; no screen-reader bridge.
    MetadataOnly,
    /// Windows UI Automation provider (fragment tree + control
    /// patterns over synthetic input; no UIA events).
    WindowsUiAutomation,
    /// macOS Accessibility API (future).
    MacOsAccessibility,
    /// Linux AT-SPI (future).
    LinuxAtSpi,
}

impl AccessibilityPlatform {
    /// Support available on this build: on Windows the live tree
    /// is bridged to UI Automation (fragment navigation +
    /// Invoke/Toggle/SelectionItem/ExpandCollapse/Value/
    /// RangeValue patterns via synthetic input at element
    /// centres); elsewhere semantic metadata only. Native events
    /// are not raised on any platform.
    #[must_use]
    pub const fn current() -> AccessibilityPlatform {
        #[cfg(target_os = "windows")]
        {
            AccessibilityPlatform::WindowsUiAutomation
        }
        #[cfg(not(target_os = "windows"))]
        {
            AccessibilityPlatform::MetadataOnly
        }
    }
}

/// WCAG contrast level thresholds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContrastLevel {
    /// AA, normal text (4.5:1).
    AaNormal,
    /// AA, large text (3:1).
    AaLarge,
    /// AAA, normal text (7:1).
    AaaNormal,
    /// AAA, large text (4.5:1).
    AaaLarge,
}

impl ContrastLevel {
    /// Minimum contrast ratio.
    #[must_use]
    pub const fn ratio(self) -> f32 {
        match self {
            ContrastLevel::AaNormal | ContrastLevel::AaaLarge => 4.5,
            ContrastLevel::AaLarge => 3.0,
            ContrastLevel::AaaNormal => 7.0,
        }
    }
}

/// WCAG relative luminance of an `Hsla` colour.
#[must_use]
pub fn relative_luminance(color: Hsla) -> f32 {
    let rgba = crate::rendering::hsla_to_rgba8(color);
    let channel = |value: u8| -> f32 {
        let c = f32::from(value) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(rgba[0]) + 0.7152 * channel(rgba[1]) + 0.0722 * channel(rgba[2])
}

/// WCAG contrast ratio between two colours (1.0..=21.0).
#[must_use]
pub fn contrast_ratio(first: Hsla, second: Hsla) -> f32 {
    let l1 = relative_luminance(first);
    let l2 = relative_luminance(second);
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (lighter + 0.05) / (darker + 0.05)
}

/// Whether `foreground` on `background` meets a WCAG level.
/// (Helper only — no theme is claimed accessible by default.)
#[must_use]
pub fn meets_contrast(foreground: Hsla, background: Hsla, level: ContrastLevel) -> bool {
    contrast_ratio(foreground, background) >= level.ratio()
}

/// Transparent wrapper element: registers its accessibility node
/// during prepaint (with transformed bounds), paints the child,
/// then paints a focus-visible indicator when the tracked handle
/// is focused via keyboard modality.
pub struct AccessibleElement {
    child: AnyElement,
    info: AccessibilityInfo,
    focus_handle: Option<FocusHandle>,
    /// Optional per-paint refresh of live state fields (checked,
    /// value, selected, ...) from entity-backed component state.
    dynamic: Option<std::rc::Rc<dyn Fn(&mut AccessibilityInfo, &mut Window, &mut App)>>,
    /// Optional semantic-action handler (mouse/keyboard/UIA/
    /// programmatic shared activation contract).
    semantic_action: Option<crate::semantic_actions::SemanticActionHandler>,
}

impl AccessibleElement {
    /// Wrap `child` with resolved accessibility info.
    #[must_use]
    pub fn new(
        child: AnyElement,
        info: AccessibilityInfo,
        focus_handle: Option<FocusHandle>,
    ) -> AccessibleElement {
        AccessibleElement {
            child,
            info,
            focus_handle,
            dynamic: None,
            semantic_action: None,
        }
    }

    /// Attach a semantic-action handler (shared activation
    /// contract; see `crate::semantic_actions`).
    #[must_use]
    pub fn semantic_action(
        mut self,
        handler: impl Fn(
            crate::semantic_actions::SemanticAction,
            Bounds<Pixels>,
            &mut Window,
            &mut App,
        ) -> Result<(), crate::semantic_actions::ActionError>
        + 'static,
    ) -> AccessibleElement {
        self.semantic_action = Some(std::rc::Rc::new(handler));
        self
    }

    /// Wrap with a per-paint dynamic-state refresher (runs in
    /// prepaint with the live window/app, e.g. entity state).
    #[must_use]
    pub fn with_dynamic(
        child: AnyElement,
        info: AccessibilityInfo,
        focus_handle: Option<FocusHandle>,
        dynamic: impl Fn(&mut AccessibilityInfo, &mut Window, &mut App) + 'static,
    ) -> AccessibleElement {
        AccessibleElement {
            child,
            info,
            focus_handle,
            dynamic: Some(std::rc::Rc::new(dynamic)),
            semantic_action: None,
        }
    }
}

impl Element for AccessibleElement {
    type RequestLayoutState = gpui::LayoutId;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, gpui::LayoutId) {
        let child_layout = self.child.request_layout(window, cx);
        let style = GpuiStyle {
            position: Position::Relative,
            display: Display::Flex,
            flex_direction: gpui::FlexDirection::Column,
            ..GpuiStyle::default()
        };
        let layout_id = window.request_layout(style, [child_layout], cx);
        (layout_id, child_layout)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut gpui::LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) {
        crate::lifecycle::touch_frame(window);
        if let Some(global_id) = id {
            let current = window.current_transform();
            let forward = crate::rendering::Transform2D {
                a: current.rotation_scale[0][0],
                c: current.rotation_scale[0][1],
                b: current.rotation_scale[1][0],
                d: current.rotation_scale[1][1],
                e: current.translation[0],
                f: current.translation[1],
            };
            let screen_bounds = if forward.is_identity() {
                bounds
            } else {
                crate::effects::transformed_bounds(bounds, forward)
            };
            let mut info = self.info.clone();
            if let Some(dynamic) = &self.dynamic {
                dynamic(&mut info, window, cx);
            }
            let focused = self
                .focus_handle
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window));
            if let Some(handler) = &self.semantic_action {
                crate::semantic_actions::register(
                    window,
                    global_id,
                    screen_bounds,
                    self.focus_handle.clone(),
                    handler,
                );
            }
            register_node(
                window,
                global_id,
                &info,
                screen_bounds,
                focused,
                self.focus_handle.is_some(),
            );
            if let Some(handle) = &self.focus_handle {
                if handle.is_focused(window) {
                    crate::focus::track(window, handle);
                }
            }
        }
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut gpui::LayoutId,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
        let Some(style) = &self.info.focus_visible_style else {
            return;
        };
        let Some(handle) = &self.focus_handle else {
            return;
        };
        if !handle.is_focused(window) || !window.shows_focus_visible() {
            return;
        }
        let theme = crate::theme::resolve_theme(None);
        let width = style.border_width.unwrap_or(px(2.0));
        let color = style
            .border_color
            .map_or(theme.colors.focus_ring, |c| c.resolve(&theme));
        let radius = style.radius.unwrap_or(px(0.0));
        let inflated = Bounds::new(
            point(bounds.origin.x - width, bounds.origin.y - width),
            gpui::size(
                bounds.size.width + width * 2.0,
                bounds.size.height + width * 2.0,
            ),
        );
        let mut quad = gpui::fill(inflated, gpui::transparent_black());
        quad.corner_radii = gpui::Corners {
            top_left: radius,
            top_right: radius,
            bottom_right: radius,
            bottom_left: radius,
        }
        .into();
        quad.border_widths = gpui::Edges::all(width);
        quad.border_color = color;
        window.paint_quad(quad);
    }
}

impl IntoElement for AccessibleElement {
    type Element = AccessibleElement;

    fn into_element(self) -> AccessibleElement {
        self
    }
}

/// Wrap `element` with accessibility registration when the info
/// should produce a node or carries a focus-visible style;
/// hidden/decorative info passes the element through untouched
/// (zero-cost for purely decorative content).
#[must_use]
pub fn wrap_accessible(
    element: AnyElement,
    info: AccessibilityInfo,
    focus_handle: Option<FocusHandle>,
) -> AnyElement {
    if info.should_register() || info.focus_visible_style.is_some() {
        AccessibleElement::new(element, info, focus_handle).into_any_element()
    } else {
        element
    }
}

/// Wrap with a semantic-action handler: mouse, keyboard,
/// accessibility (UIA patterns) and programmatic dispatch all run
/// this one handler (see `crate::semantic_actions`). Custom
/// components use this to expose activation without going through
/// pointer coordinates.
#[must_use]
pub fn wrap_accessible_with_actions(
    element: AnyElement,
    info: AccessibilityInfo,
    focus_handle: Option<FocusHandle>,
    handler: crate::semantic_actions::SemanticActionHandler,
) -> AnyElement {
    if info.should_register() || info.focus_visible_style.is_some() {
        AccessibleElement::new(element, info, focus_handle)
            .semantic_action(move |action, bounds, window, cx| handler(action, bounds, window, cx))
            .into_any_element()
    } else {
        element
    }
}

/// Like [`wrap_accessible`] but refreshes live state fields from
/// entity-backed state on every paint (text inputs, handles read
/// through the app context, ...).
#[must_use]
pub fn wrap_accessible_dynamic(
    element: AnyElement,
    info: AccessibilityInfo,
    focus_handle: Option<FocusHandle>,
    dynamic: impl Fn(&mut AccessibilityInfo, &mut Window, &mut App) + 'static,
) -> AnyElement {
    if info.should_register() || info.focus_visible_style.is_some() {
        AccessibleElement::with_dynamic(element, info, focus_handle, dynamic).into_any_element()
    } else {
        element
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_names_round_trip() {
        for role in SemanticRole::ALL {
            assert_eq!(SemanticRole::from_name(role.name()), Some(role));
        }
    }
}
