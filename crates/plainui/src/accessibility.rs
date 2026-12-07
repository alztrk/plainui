//! Accessibility Engine: semantic roles, accessible naming/state,
//! and a real window-scoped accessibility tree built from component
//! registrations during paint.
//!
//! Honesty boundary (see `ACCESSIBILITY.md`): this module provides
//! the platform-independent semantic model — roles, names,
//! descriptions, states, relationships, bounds, focus tracking —
//! plus a snapshot/inspector API over the live tree. Native screen
//! reader bridging (Windows UI Automation, macOS Accessibility,
//! Linux AT-SPI) is **not** claimed: [`AccessibilityPlatform::current`]
//! reports `MetadataOnly` until a native provider lands, and the
//! showcase inspector says so. Metadata alone is never reported as
//! screen-reader support.

use crate::style::Style;
use gpui::{
    AnyElement, App, Bounds, Display, Element, ElementId, FocusHandle, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Pixels, Position, SharedString,
    Style as GpuiStyle, Window, WindowId, point, px,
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
}

impl SemanticRole {
    /// All roles.
    pub const ALL: [SemanticRole; 39] = [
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
    /// Disabled state.
    pub disabled: bool,
    /// Value text (sliders, progress, inputs: current value).
    pub value_text: Option<SharedString>,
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
}

thread_local! {
    /// Nodes grouped by window. Per-window vectors keep the
    /// per-frame registration path allocation-free when unchanged:
    /// lookup compares path slices in place and only clones on
    /// insert/change.
    static ACCESSIBILITY_REGISTRY: RefCell<HashMap<WindowId, Vec<AccessibilityNode>>> =
        RefCell::new(HashMap::new());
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
        && a.disabled == b.disabled
        && a.value_text == b.value_text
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
            if existing.bounds != bounds || !same_semantics(&existing.info, info) {
                let mut updated = info.clone();
                updated.generation = generation;
                existing.info = updated;
                existing.bounds = bounds;
            }
            return;
        }
        let mut info = info.clone();
        info.generation = generation;
        nodes.push(AccessibilityNode {
            window: window_id,
            path: path.to_vec(),
            info,
            bounds,
        });
    });
}

/// Frame-generation sweep (called from the lifecycle callback):
/// drop nodes whose components stopped rendering.
pub(crate) fn sweep_accessibility(generation: u64) {
    ACCESSIBILITY_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        registry.retain(|_, nodes| {
            nodes.retain(|node| generation.saturating_sub(node.info.generation) <= 1);
            !nodes.is_empty()
        });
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

fn path_key(path: &[ElementId]) -> String {
    path.iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join("/")
}

/// Number of live nodes for a window (diagnostics/inspector).
#[must_use]
pub fn node_count(window_id: WindowId) -> usize {
    ACCESSIBILITY_REGISTRY.with(|registry| {
        registry
            .borrow()
            .get(&window_id)
            .map_or(0, Vec::len)
    })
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
    /// Windows UI Automation provider (future).
    WindowsUiAutomation,
    /// macOS Accessibility API (future).
    MacOsAccessibility,
    /// Linux AT-SPI (future).
    LinuxAtSpi,
}

impl AccessibilityPlatform {
    /// Support available on this build: semantic metadata only.
    /// Native providers are tracked as blocked work in
    /// `ACCESSIBILITY.md` — never reported as available early.
    #[must_use]
    pub const fn current() -> AccessibilityPlatform {
        AccessibilityPlatform::MetadataOnly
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
            register_node(window, global_id, &self.info, screen_bounds);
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
