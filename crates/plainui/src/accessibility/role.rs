//! role (split from `mod.rs`; see the parent module docs).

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
    /// Hierarchical tree container.
    Tree,
    /// Hierarchical tree item (selected/expanded state exposed).
    TreeItem,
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
    /// Navigation landmark container (e.g. a breadcrumb trail).
    Navigation,
}

impl SemanticRole {
    /// All roles.
    pub const ALL: [SemanticRole; 45] = [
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
        SemanticRole::Tree,
        SemanticRole::TreeItem,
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
        SemanticRole::Navigation,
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
            SemanticRole::Tree => "tree",
            SemanticRole::TreeItem => "tree-item",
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
            SemanticRole::Navigation => "navigation",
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

/// WAI-ARIA 1.2 `aria-current` value set: marks the element
/// that represents the current item within a container
/// (e.g. the current page in a breadcrumb trail).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AriaCurrent {
    /// Current page within a set of pages.
    Page,
    /// Current step within a process.
    Step,
    /// Current item within a navigational context.
    Location,
    /// Current date within a collection of dates.
    Date,
    /// Current time within a collection of times.
    Time,
    /// Current item in general (untyped truth).
    True,
}

impl AriaCurrent {
    /// All values (WAI-ARIA order).
    pub const ALL: [AriaCurrent; 6] = [
        AriaCurrent::Page,
        AriaCurrent::Step,
        AriaCurrent::Location,
        AriaCurrent::Date,
        AriaCurrent::Time,
        AriaCurrent::True,
    ];

    /// Stable machine name (config/TOML, `aria-current` value).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            AriaCurrent::Page => "page",
            AriaCurrent::Step => "step",
            AriaCurrent::Location => "location",
            AriaCurrent::Date => "date",
            AriaCurrent::Time => "time",
            AriaCurrent::True => "true",
        }
    }

    /// Parse a machine name (`page`, `step`, `location`, `date`,
    /// `time`, `true`; underscores accepted).
    #[must_use]
    pub fn from_name(name: &str) -> Option<AriaCurrent> {
        let normalized = name.trim().to_lowercase().replace('_', "-");
        AriaCurrent::ALL
            .iter()
            .copied()
            .find(|value| value.name() == normalized)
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
pub(super) fn high_contrast_windows() -> Option<bool> {
    #[repr(C)]
    struct HighContrast {
        pub(super) cb_size: u32,
        pub(super) flags: u32,
        pub(super) default_scheme: *mut u16,
    }
    // SAFETY: SPI_GETHIGHCONTRAST with a correctly sized struct;
    // the buffer outlives the call and is only read afterwards.
    unsafe {
        let mut hc = HighContrast {
            cb_size: u32::try_from(std::mem::size_of::<HighContrast>()).unwrap_or(u32::MAX),
            flags: 0,
            default_scheme: std::ptr::null_mut(),
        };
        let ok = SystemParametersInfoW(
            66, // SPI_GETHIGHCONTRAST
            u32::try_from(std::mem::size_of::<HighContrast>()).unwrap_or(u32::MAX),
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
