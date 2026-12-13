//! Showcase shell: page enum, application state, navigation,
//! and the page-dispatch render path.

use crate::docs::Docs;
use plainui::gpui::{
    App, AppContext, ClickEvent, Context, Div, Entity, FocusHandle, Hsla, IntoElement,
    ParentElement, ScrollHandle, Styled, WeakEntity, Window, div, px,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::{Theme, ThemeMode};
use plainui::tokens::{LineHeight, TextSize, Weight};

use crate::custom_editor::{CustomEditor, IconGlyphView};

/// Showcase page (foundation topics + one page per component).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[allow(clippy::enum_variant_names)] // names mirror components; Debug labels are headless-check page keys
pub enum Page {
    ComponentsOverview,
    FieldGroup,
    RadioGroup,
    Collapsible,
    SelectableText,
    TypographyText,
    CodeBlock,
    TextLink,
    Callout,
    Scrollbar,
    VirtualList,
    RichText,
    // Guide
    GettingStarted,
    Configuration,
    Styling,
    Layout,
    Responsive,
    Icons,
    Interaction,
    Utilities,
    Compositions,
    Reactive,
    Command,
    Routing,
    Shell,
    Assets,
    DevTools,
    DesignSystems,
    Recipes,
    // Foundation
    Colors,
    SemanticColors,
    Typography,
    Spacing,
    Radius,
    Shadows,
    Themes,
    Tokens,
    Motion,
    Effects,
    Connected,
    NativeRendering,
    GpuPlayground,
    Glass,
    // Components
    Button,
    IconButton,
    ButtonGroup,
    SplitButton,
    ToggleButton,
    Input,
    Textarea,
    Label,
    Checkbox,
    Radio,
    Switch,
    Slider,
    Select,
    Badge,
    Avatar,
    Card,
    Separator,
    Progress,
    Spinner,
    Skeleton,
    Tabs,
    Tooltip,
    ScrollArea,
    Accordion,
    ListBox,
    NumberInput,
    DragDrop,
    Virtualization,
    Charts,
    Sparkline,
    TextContent,
    Canvas,
    Accessibility,
    Overlays,
    Field,
    SearchField,
    TagsInput,
    PinInput,
    OtpInput,
    FileInput,
    EditableText,
    HotkeyInput,
    PasswordInput,
    MaskedInput,
    InputGroup,
    Calendar,
    DatePicker,
    DateRangePicker,
    TimePicker,
    Rating,
    SegmentedControl,
    ToggleGroup,
    Breadcrumb,
    Pagination,
    Stepper,
    CommandPalette,
    TreeViewPage,
    ListViewPage,
    PropertyGridPage,
    KanbanPage,
    DataTablePage,
    TablePage,
    TreeSelect,
    TransferList,
    CircularProgress,
    LoadingOverlay,
    EmptyState,
    Alert,
    Banner,
    Chip,
    Kbd,
    Timeline,
    AspectRatio,
    Combobox,
    Autocomplete,
    MultiSelect,
    AvatarGroup,
    RangeSlider,
    HoverCard,
    Popover,
    DropdownMenu,
    ContextMenu,
    DialogPage,
    AlertDialog,
    DrawerPage,
    SheetPage,
    ToastPage,
    ImagePage,
    Carousel,
    Toolbar,
    SplitPanel,
    MultiSplitPanel,
    ResizablePanel,
    TreeGridPage,
    SidebarPage,
    MenuBarPage,
    StatusBar,
    TitleBar,
    DockablePanelPage,
    FileExplorerPage,
    NavigationMenu,
    DataGridPage,
    Dropzone,
    ColorSwatchPage,
    ColorPalettePage,
    ColorInputPage,
    ColorPickerPage,
    SettingsSurface,
}

impl Page {
    #[must_use]
    #[allow(clippy::too_many_lines)] // one match arm per page
    pub const fn label(self) -> &'static str {
        match self {
            Page::ComponentsOverview => "Components",
            Page::FieldGroup => "Field Group",
            Page::RadioGroup => "Radio Group",
            Page::Collapsible => "Collapsible",
            Page::SelectableText => "Selectable Text",
            Page::TypographyText => "Typography Component",
            Page::CodeBlock => "Code Block",
            Page::TextLink => "Text Link",
            Page::Callout => "Callout",
            Page::Scrollbar => "Scrollbar",
            Page::VirtualList => "Virtual List",
            Page::RichText => "Rich Text",
            Page::GettingStarted => "Getting Started",
            Page::Configuration => "Configuration",
            Page::Styling => "Styling",
            Page::Layout => "Layout",
            Page::Responsive => "Responsive",
            Page::Icons => "Icons",
            Page::Interaction => "Interaction",
            Page::Utilities => "Utilities",
            Page::Compositions => "Compositions",
            Page::Reactive => "Reactive State & Forms",
            Page::Command => "Command Engine",
            Page::Routing => "Routing & Persistence",
            Page::Shell => "Application Shell",
            Page::Assets => "Assets, Fonts & i18n",
            Page::DevTools => "DevTools",
            Page::DesignSystems => "Design Systems",
            Page::Recipes => "Recipes Gallery",
            Page::Colors => "Colors",
            Page::SemanticColors => "Semantic Colors",
            Page::Typography => "Typography",
            Page::Spacing => "Spacing",
            Page::Radius => "Radius",
            Page::Shadows => "Shadows",
            Page::Themes => "Themes",
            Page::Tokens => "Tokens",
            Page::Motion => "Motion",
            Page::Effects => "Effects",
            Page::Connected => "Connected Components",
            Page::NativeRendering => "Native Rendering",
            Page::GpuPlayground => "GPU Playground",
            Page::Glass => "Glass Engine",
            Page::Button => "Button",
            Page::IconButton => "Icon Button",
            Page::ButtonGroup => "Button Group",
            Page::SplitButton => "Split Button",
            Page::ToggleButton => "Toggle Button",
            Page::Input => "Input",
            Page::Textarea => "Textarea",
            Page::Label => "Label",
            Page::Checkbox => "Checkbox",
            Page::Radio => "Radio Button",
            Page::Switch => "Switch",
            Page::Slider => "Slider",
            Page::Select => "Select",
            Page::Badge => "Badge",
            Page::Avatar => "Avatar",
            Page::Card => "Card",
            Page::Separator => "Separator",
            Page::Progress => "Progress Bar",
            Page::Spinner => "Spinner",
            Page::Skeleton => "Skeleton",
            Page::Tabs => "Tabs",
            Page::Tooltip => "Tooltip",
            Page::ScrollArea => "Scroll Area & Scrollbar",
            Page::Accordion => "Accordion & Collapsible",
            Page::ListBox => "ListBox",
            Page::NumberInput => "Number Input",
            Page::DragDrop => "Drag & Drop",
            Page::Virtualization => "Virtualization & Data",
            Page::Charts => "Charts",
            Page::Sparkline => "Sparkline",
            Page::TextContent => "Advanced Text",
            Page::Canvas => "Canvas & Vector",
            Page::Accessibility => "Accessibility",
            Page::Overlays => "Overlays",
            Page::Field => "Field",
            Page::SearchField => "Search Field",
            Page::TagsInput => "Tags Input",
            Page::PinInput => "PIN Input",
            Page::OtpInput => "OTP Input",
            Page::FileInput => "File Input",
            Page::EditableText => "Editable Text",
            Page::HotkeyInput => "Hotkey Input",
            Page::PasswordInput => "Password Input",
            Page::MaskedInput => "Masked Input",
            Page::InputGroup => "Input Group",
            Page::Calendar => "Calendar",
            Page::DatePicker => "Date Picker",
            Page::DateRangePicker => "Date Range Picker",
            Page::TimePicker => "Time Picker",
            Page::Rating => "Rating",
            Page::SegmentedControl => "Segmented Control",
            Page::ToggleGroup => "Toggle Group",
            Page::Breadcrumb => "Breadcrumb",
            Page::Pagination => "Pagination",
            Page::Stepper => "Stepper",
            Page::CommandPalette => "Command Palette",
            Page::TreeViewPage => "Tree View",
            Page::ListViewPage => "List View",
            Page::PropertyGridPage => "Property Grid",
            Page::KanbanPage => "Kanban",
            Page::DataTablePage => "Data Table",
            Page::TablePage => "Table",
            Page::TreeSelect => "Tree Select",
            Page::TransferList => "Transfer List",
            Page::CircularProgress => "Circular Progress",
            Page::LoadingOverlay => "Loading Overlay",
            Page::EmptyState => "Empty State",
            Page::Alert => "Alert",
            Page::Banner => "Banner",
            Page::Chip => "Chip",
            Page::Kbd => "Kbd",
            Page::Timeline => "Timeline",
            Page::AspectRatio => "Aspect Ratio",
            Page::Combobox => "Combobox",
            Page::Autocomplete => "Autocomplete",
            Page::MultiSelect => "Multi Select",
            Page::AvatarGroup => "Avatar Group",
            Page::RangeSlider => "Range Slider",
            Page::HoverCard => "Hover Card",
            Page::Popover => "Popover",
            Page::DropdownMenu => "Dropdown Menu",
            Page::ContextMenu => "Context Menu",
            Page::DialogPage => "Dialog",
            Page::AlertDialog => "Alert Dialog",
            Page::DrawerPage => "Drawer",
            Page::SheetPage => "Sheet",
            Page::ToastPage => "Toast",
            Page::ImagePage => "Image",
            Page::Carousel => "Carousel",
            Page::Toolbar => "Toolbar",
            Page::SplitPanel => "Split Panel",
            Page::MultiSplitPanel => "Multi Split Panel",
            Page::ResizablePanel => "Resizable Panel",
            Page::TreeGridPage => "Tree Grid",
            Page::SidebarPage => "Sidebar",
            Page::MenuBarPage => "Menu Bar",
            Page::StatusBar => "Status Bar",
            Page::TitleBar => "Title Bar",
            Page::DockablePanelPage => "Dockable Panel",
            Page::FileExplorerPage => "File Explorer",
            Page::NavigationMenu => "Navigation Menu",
            Page::DataGridPage => "Data Grid",
            Page::Dropzone => "Dropzone",
            Page::ColorSwatchPage => "Color Swatch",
            Page::ColorPalettePage => "Color Palette",
            Page::ColorInputPage => "Color Input",
            Page::ColorPickerPage => "Color Picker",
            Page::SettingsSurface => "Settings Surface",
        }
    }

    #[must_use]
    #[allow(clippy::too_many_lines)] // one match arm per page
    pub const fn description(self) -> &'static str {
        match self {
            Page::ComponentsOverview => {
                "Browse native PlainUI components, try the live examples and copy the Rust code."
            }
            Page::FieldGroup => "Group related fields under one title and description.",
            Page::RadioGroup => "Choose one value from a group of labeled options.",
            Page::Collapsible => "Reveal or hide the content of a single section.",
            Page::SelectableText => "Select and copy a portion of a read-only paragraph.",
            Page::TypographyText => "Apply a text style with a semantic variant.",
            Page::CodeBlock => "Show source code with line numbers and a copy action.",
            Page::TextLink => "Trigger an action from inline link text.",
            Page::Callout => "Highlight a note or warning within a page.",
            Page::Scrollbar => "Scroll a viewport using a linked vertical scrollbar.",
            Page::VirtualList => "Render only the fixed-height rows that are in view.",
            Page::RichText => "Combine regular and emphasized spans in one paragraph.",
            Page::GettingStarted => {
                "Install PlainUI, initialize it zero-config, and build the minimal example."
            }
            Page::Configuration => {
                "plainui.toml discovery, schema, programmatic overrides, and atomic reload."
            }
            Page::Styling => {
                "Reusable const styles, composition, conditional states, custom variants, and slots."
            }
            Page::Layout => {
                "Flex, Grid, stacks, centering, spacers, splits, and scoped containers."
            }
            Page::Responsive => {
                "Viewport breakpoints and container queries evaluated at layout time."
            }
            Page::Icons => {
                "Built-in icon packs (Lucide, Tabler, Phosphor, Fluent, Heroicons, Material Symbols, Iconoir, Bootstrap, Radix) with search, styles, semantic mapping, and custom SVG support."
            }
            Page::Interaction => {
                "Unified pointer, keyboard, and focus events with reusable handlers."
            }
            Page::Utilities => {
                "Typed utility styles: rem/auto lengths, logical properties, visibility modes, insets, text transforms, named grid areas, group conditions, observers, and scroll snapping."
            }
            Page::Compositions => {
                "Headless composition examples built from public primitives: settings card, connect card, and state-machine driven controls."
            }
            Page::Reactive => {
                "Signals, derived values, and batching drive this page; the form demo wires validated fields to text inputs with live errors and submit/reset."
            }
            Page::Command => {
                "Named commands with keybindings (Ctrl+I / Ctrl+D / Ctrl+0), command buttons, and a fuzzy palette over the shared registry."
            }
            Page::Routing => {
                "History router with guards, pattern matching and params, plus signal persistence in memory/file stores."
            }
            Page::Shell => {
                "Data-driven menu bar bound to the command registry (live shortcut hints + enablement), window config helpers, and platform capability facts."
            }
            Page::Assets => {
                "Embedded/memory/directory asset sources, runtime font registration helpers, and locale string tables with fallback, plurals, and number grouping."
            }
            Page::DevTools => {
                "Live diagnostics panel, bounded perf sampling, and the accessibility-tree inspector over the shared metadata/registry state."
            }
            Page::DesignSystems => {
                "Built-in design systems (Plain Modern, Material, Fluent, Cupertino, Minimal, Retro, Headless) — same behaviours, different tokens/themes/variants."
            }
            Page::Recipes => {
                "Copyable specialized designs built only from public API: color, gradient, glass, easing and shadow editors, a theme builder, and a floating dock."
            }
            Page::Colors => {
                "The original OKLCH palette: 15 families × steps 50–950, gamut-mapped to sRGB. Click a swatch to copy its hex value."
            }
            Page::SemanticColors => "Design roles components consume instead of raw shades.",
            Page::Typography => "Font sizes, weights, and line heights from the token scale.",
            Page::Spacing => "The spacing unit and density-adjusted scale.",
            Page::Radius => "Corner-radius steps from none to full.",
            Page::Shadows => "Elevation shadows coloured by the theme shadow role.",
            Page::Themes => "Light, dark, custom themes, and live accent switching.",
            Page::Tokens => "Every token value, with live density and spacing controls.",
            Page::Motion => {
                "Shared Motion Engine: enter/hover/focus animations, springs, stagger, presence, and programmatic control."
            }
            Page::Effects => {
                "Shared Effects Engine: linear gradients, layered shadows, glass/glow compositions, transforms, and capability truth."
            }
            Page::Connected => {
                "ConnectedComponentGeometry: shared outer shape for SplitButton/ButtonGroup — square junctions, one shared border."
            }
            Page::NativeRendering => {
                "Native Rendering Engine: advanced gradient textures, animated effect transitions, and the honest renderer capability matrix."
            }
            Page::GpuPlayground => {
                "Advanced GPU graphics: blend modes, isolation, masks, mesh gradients, shader materials, and live capability/diagnostic reporting (estimates, not measurements)."
            }
            Page::Glass => {
                "Independent Glass Engine: optical materials (backdrop blur, edge refraction, chromatic aberration, fresnel/specular terms) over a live gradient backdrop, with capability truth and reduced transparency."
            }
            Page::Button => "Variants, sizes, icons and states.",
            Page::IconButton => "Icon-only variants and states.",
            Page::ButtonGroup => "Joined controls with shared borders.",
            Page::SplitButton => "Primary action with an optional menu.",
            Page::ToggleButton => "Selected and unselected button states.",
            Page::Input => "Single-line editing, slots and validation.",
            Page::Textarea => "Multi-line text input.",
            Page::Label => "Form labels and selectable text.",
            Page::Checkbox => "Checked, indeterminate and disabled states.",
            Page::Radio => "Single-choice options.",
            Page::Switch => "On/off control.",
            Page::Slider => "Continuous, stepped and vertical values.",
            Page::Select => "Dropdown selection with keyboard support.",
            Page::Badge => "Status, dot, icon and size variants.",
            Page::Avatar => "Initials, sizes and custom content.",
            Page::Card => "Header, body and footer composition.",
            Page::Separator => "Horizontal and vertical dividers.",
            Page::Progress => "Determinate and indeterminate states.",
            Page::Spinner => "Spokes, dots and bars.",
            Page::Skeleton => "Loading layouts with adjustable pulse speed.",
            Page::Tabs => "Tab selection with keyboard navigation.",
            Page::Tooltip => "Placement, trigger and timing.",
            Page::ScrollArea => "Classic and overlay scrolling.",
            Page::Accordion => "Single-open, multi-open and collapsible items.",
            Page::ListBox => "Single and multiple selection with keyboard support.",
            Page::NumberInput => "Numeric entry, range limits, steps and hold-to-repeat.",
            Page::DragDrop => "Drag items into compatible targets.",
            Page::Virtualization => "Fixed-height and variable-height lists plus DataGrid.",
            Page::Charts => "Bar, line, area and pie charts.",
            Page::Sparkline => "Axisless mini trend lines, area fills and bars.",
            Page::TextContent => "Rich text, links, code and callouts.",
            Page::Canvas => "Native drawing with paths and shapes.",
            Page::Accessibility => "Accessible names, states and tree inspection.",
            Page::Overlays => "Menus, popovers, dialogs, drawers and toasts.",
            Page::Field => "Label, control, description and error layout.",
            Page::SearchField => "Search icon, clear action and loading state.",
            Page::TagsInput => "Chip tags with keyboard entry and limits.",
            Page::PinInput => "Masked PIN boxes over the OTP engine.",
            Page::OtpInput => "Six-box digit entry with paste support.",
            Page::FileInput => "Native file dialog selection.",
            Page::EditableText => "Click-to-edit inline text with validation.",
            Page::HotkeyInput => "Focus-scoped shortcut capture.",
            Page::PasswordInput => "Masked password field with visibility toggle.",
            Page::MaskedInput => "Pattern-formatted text entry.",
            Page::InputGroup => "Prefix/suffix addons around an input.",
            Page::Calendar => "Month grid with keyboard navigation.",
            Page::DatePicker => "Calendar popup date selection.",
            Page::DateRangePicker => "Start/end range selection.",
            Page::TimePicker => "Hour/minute selection.",
            Page::Rating => "Star rating with thresholds.",
            Page::SegmentedControl => "Mutually exclusive segment choice.",
            Page::ToggleGroup => "Grouped toggle buttons.",
            Page::Breadcrumb => "Hierarchical path navigation.",
            Page::Pagination => "Paged navigation with boundaries.",
            Page::Stepper => "Ordered steps indicator.",
            Page::CommandPalette => "Keyboard-first command search popup.",
            Page::TreeViewPage => "Hierarchical expandable rows.",
            Page::ListViewPage => "Virtualised plain list.",
            Page::PropertyGridPage => "Name/value property editor rows.",
            Page::KanbanPage => "Draggable card columns.",
            Page::DataTablePage => "Paged data table.",
            Page::TablePage => "Static data table.",
            Page::TreeSelect => "Hierarchical selection popup.",
            Page::TransferList => "Move items between two columns.",
            Page::CircularProgress => "Ring progress with centre label.",
            Page::LoadingOverlay => "Region-scoped busy scrim.",
            Page::EmptyState => "Empty-content placeholder.",
            Page::Alert => "Inline status alert.",
            Page::Banner => "Prominent page-level banner.",
            Page::Chip => "Compact removable label.",
            Page::Kbd => "Keyboard key cap.",
            Page::Timeline => "Chronological events.",
            Page::AspectRatio => "Ratio-constrained boxes.",
            Page::Combobox => "Editable combo selection.",
            Page::Autocomplete => "Text suggestions with highlighting.",
            Page::MultiSelect => "Multi-value dropdown with chips.",
            Page::AvatarGroup => "Overlapping avatar stack.",
            Page::RangeSlider => "Two-thumb range selection.",
            Page::HoverCard => "Preview card that follows hover.",
            Page::Popover => "Anchored floating content.",
            Page::DropdownMenu => "Menu with submenus, shortcuts and checks.",
            Page::ContextMenu => "Right-click menu.",
            Page::DialogPage => "Modal dialog with focus trap.",
            Page::AlertDialog => "Destructive-action confirmation.",
            Page::DrawerPage => "Edge-anchored sliding panel.",
            Page::SheetPage => "Edge sheet surface.",
            Page::ToastPage => "Transient notifications.",
            Page::ImagePage => "Local image sources and fit policies.",
            Page::Carousel => "Paged slides with indicators.",
            Page::Toolbar => "Action groups with separators.",
            Page::SplitPanel => "Two-pane split with draggable divider.",
            Page::MultiSplitPanel => {
                "Three or more resizable, collapsible panes with keyboard handles."
            }
            Page::ResizablePanel => "Ratio-based resizable panes.",
            Page::TreeGridPage => "Hierarchical rows with columns.",
            Page::SidebarPage => "Application navigation sidebar.",
            Page::MenuBarPage => "Top-level application menus.",
            Page::StatusBar => "Bottom status strip.",
            Page::TitleBar => "Window title area.",
            Page::DockablePanelPage => "Dockable, pinnable panel.",
            Page::FileExplorerPage => "Read-only project file listing.",
            Page::NavigationMenu => "Grouped navigation list.",
            Page::DataGridPage => "Sortable virtualized grid.",
            Page::Dropzone => "Drag-and-drop file area.",
            Page::ColorSwatchPage => "Single-colour preview.",
            Page::ColorPalettePage => "Selectable colour grid.",
            Page::ColorInputPage => "Swatch plus editable hex.",
            Page::ColorPickerPage => "HSLA picker with preview.",
            Page::SettingsSurface => {
                "SectionCard, SettingRow and SettingGroup preference surfaces."
            }
        }
    }
}

/// Normalize a search string for matching: lowercase alphanumerics
/// only, so "range slider", "range-slider" and "rangeslider" all
/// compare equal.
pub(crate) fn normalize_search(text: &str) -> String {
    text.chars()
        .filter(char::is_ascii_alphanumeric)
        .flat_map(char::to_lowercase)
        .collect()
}

pub(crate) fn page_matches_query(page: Page, normalized_query: &str) -> bool {
    if normalized_query.is_empty() {
        return true;
    }
    if normalize_search(page.label()).contains(normalized_query)
        || normalize_search(page.category()).contains(normalized_query)
    {
        return true;
    }
    page_aliases(page)
        .iter()
        .any(|alias| normalize_search(alias).contains(normalized_query))
}

/// Extra search keywords for nested demos hosted on a page
/// (e.g. HoverCard lives on the Overlays page). Sidebar filter
/// and search-submit both match against these.
pub(crate) fn page_aliases(page: Page) -> &'static [&'static str] {
    match page {
        Page::Overlays => &[
            "hovercard",
            "hover card",
            "context menu",
            "contextmenu",
            "dropdown",
            "dropdown menu",
            "popover",
            "dialog",
            "alert dialog",
            "drawer",
            "toast",
            "menu",
        ],
        Page::Avatar => &["avatargroup", "avatar group"],
        Page::Slider => &["rangeslider", "range slider"],
        Page::Select => &["combobox", "autocomplete", "multiselect", "multi-select"],
        Page::Input => &["password input", "masked input", "password"],
        Page::ScrollArea => &["scrollbar"],
        Page::Virtualization => &["datagrid", "data grid", "virtual list", "table"],
        Page::Sparkline => &["sparkline", "mini chart", "trend", "inline chart"],
        Page::Tabs => &["segmented"],
        Page::Accordion => &["collapsible"],
        Page::DragDrop => &["drag", "drop"],
        Page::Field => &["form field", "fieldgroup", "field group"],
        Page::PinInput => &["pin", "otp", "pininput"],
        Page::OtpInput => &["otp", "one-time code", "otpinput"],
        Page::PasswordInput => &["password", "passwordinput"],
        Page::MaskedInput => &["masked", "maskedinput", "mask"],
        Page::SearchField => &["search", "searchfield", "search field"],
        Page::TagsInput => &["tags", "tagsinput", "tag input"],
        Page::FileInput => &["file", "dropzone", "upload", "fileinput"],
        Page::EditableText => &["editable", "inline edit"],
        Page::HotkeyInput => &["hotkey", "shortcut", "keybinding"],
        Page::TreeSelect => &["treeselect", "tree select"],
        Page::TransferList => &["transfer", "transferlist", "dual list"],
        Page::ColorPickerPage => &[
            "color",
            "colour",
            "picker",
            "colorpicker",
            "color picker",
            "colour picker",
        ],
        Page::CircularProgress => &["circular", "ring progress", "progressring"],
        Page::LoadingOverlay => &["loading overlay", "busy"],
        Page::Combobox => &["combobox", "combo box"],
        Page::Autocomplete => &["autocomplete", "suggest"],
        Page::MultiSelect => &["multiselect", "multi-select", "multi select"],
        Page::SegmentedControl => &["segmented", "segmentedcontrol"],
        Page::ToggleGroup => &["togglegroup", "toggle group"],
        Page::RangeSlider => &["rangeslider", "range slider", "range-slider"],
        Page::HoverCard => &["hovercard", "hover card", "hover"],
        Page::DropdownMenu => &["dropdown", "dropdownmenu", "dropdown menu"],
        Page::ContextMenu => &["contextmenu", "context menu"],
        Page::DialogPage => &["dialog", "modal"],
        Page::AlertDialog => &["alertdialog", "alert dialog"],
        Page::DrawerPage => &["drawer"],
        Page::SheetPage => &["sheet"],
        Page::ToastPage => &["toast", "notification"],
        Page::ImagePage => &["image", "picture"],
        Page::TreeGridPage => &["treegrid", "tree grid"],
        Page::DataGridPage => &["datagrid", "data grid"],
        Page::Dropzone => &["dropzone", "file drop"],
        Page::ColorInputPage => &["colorinput", "color input", "hex"],
        Page::ColorPalettePage => &["colorpalette", "palette"],
        Page::ColorSwatchPage => &["colorswatch", "swatch"],
        Page::SettingsSurface => &[
            "settings",
            "settingrow",
            "setting row",
            "sectioncard",
            "section card",
            "settinggroup",
            "setting group",
            "preferences",
        ],
        Page::MultiSplitPanel => &[
            "multisplit",
            "multi split",
            "multisplitpanel",
            "split",
            "panes",
            "resizable",
            "divider",
        ],
        Page::Canvas => &["vector", "drawing"],
        _ => &[],
    }
}

#[allow(clippy::too_many_lines)] // theme assembly in one pass
pub(crate) fn showcase_theme(mode: ThemeMode) -> Theme {
    use SemanticColor::{
        Background, Border, Disabled, DisabledForeground, Divider, Foreground, Input, InputBorder,
        InputForeground, Muted, MutedForeground, Secondary, SecondaryForeground, Surface,
        SurfaceElevated, SurfaceElevatedForeground, SurfaceForeground, SurfaceSunken,
    };
    // Library built-in themes with the neutral surface/text/border
    // roles remapped onto the warm STONE palette family (chromatic
    // roles — primary, accent, status, selection — stay library
    // defaults). Stone hexes mirror `colors_palette_data::STONE`;
    // text pairs compute to AA+ in both modes and borders reach
    // ~3:1 against their surfaces.
    let mut theme = Theme::from_mode(mode);
    let (name, neutral, border_hex): (&str, &[(SemanticColor, u32)], u32) = match mode {
        ThemeMode::Light => (
            "PlainUI Light",
            &[
                (Background, 0xf1ece8),
                (Foreground, 0x332c26),
                (Surface, 0xffffff),
                (SurfaceForeground, 0x332c26),
                (SurfaceElevated, 0xf9f6f4),
                (SurfaceElevatedForeground, 0x201b17),
                (SurfaceSunken, 0xe3dbd4),
                (Secondary, 0xe3dbd4),
                (SecondaryForeground, 0x332c26),
                (Muted, 0xe3dbd4),
                (MutedForeground, 0x63574d),
                (Border, 0x998b7f),
                (Input, 0xffffff),
                (InputForeground, 0x332c26),
                (InputBorder, 0x7e7065),
                (Disabled, 0xe3dbd4),
                (DisabledForeground, 0x998b7f),
            ],
            0x998b7f,
        ),
        ThemeMode::Dark => (
            "PlainUI Stone",
            &[
                (Background, 0x201b17),
                (Foreground, 0xf9f6f4),
                (Surface, 0x332c26),
                (SurfaceForeground, 0xf9f6f4),
                (SurfaceElevated, 0x4a4038),
                (SurfaceElevatedForeground, 0xf9f6f4),
                (Secondary, 0x4a4038),
                (SecondaryForeground, 0xf1ece8),
                (Muted, 0x4a4038),
                (MutedForeground, 0xcec3bb),
                (Border, 0x998b7f),
                (Input, 0x201b17),
                (InputForeground, 0xf9f6f4),
                (InputBorder, 0xb4a79c),
                (Disabled, 0x4a4038),
                (DisabledForeground, 0x998b7f),
            ],
            0x998b7f,
        ),
    };
    theme.name = name.to_string();
    for (role, hex) in neutral {
        theme
            .colors
            .set(*role, plainui::gpui::Hsla::from(plainui::gpui::rgb(*hex)));
    }
    theme.colors.set(
        Divider,
        plainui::gpui::Hsla {
            a: 0.6,
            ..plainui::gpui::Hsla::from(plainui::gpui::rgb(border_hex))
        },
    );
    if mode == ThemeMode::Dark {
        // Sunken one notch below Background (both STONE 950-based).
        let base = plainui::gpui::Hsla::from(plainui::gpui::rgb(0x201b17));
        theme.colors.set(
            SurfaceSunken,
            plainui::gpui::Hsla {
                l: base.l * 0.7,
                ..base
            },
        );
    }
    theme
}

/// Showcase application state. Underscore-prefixed entity fields are
/// demo inputs created once in `new`.
#[allow(clippy::struct_excessive_bools)] // independent demo toggles
pub struct Showcase {
    pub(crate) docs: Docs,
    pub(crate) page: Page,
    pub(crate) theme: Theme,
    pub(crate) search_input: Entity<TextInputState>,
    pub(crate) name_input: Entity<TextInputState>,
    pub(crate) password_input: Entity<TextInputState>,
    pub(crate) readonly_input: Entity<TextInputState>,
    pub(crate) disabled_input: Entity<TextInputState>,
    pub(crate) textarea_input: Entity<TextInputState>,
    pub(crate) slot_input: Entity<TextInputState>,
    pub(crate) rtl_input: Entity<TextInputState>,
    pub(crate) rtl_mixed_input: Entity<TextInputState>,
    // Retained to keep the slot view entities alive (the input
    // holds AnyView clones; these fields are the owners).
    #[allow(dead_code)]
    pub(crate) slot_leading: Entity<IconGlyphView>,
    #[allow(dead_code)]
    pub(crate) slot_trailing: Entity<IconGlyphView>,
    pub(crate) selectable_para: Entity<SelectableTextState>,
    pub(crate) clicks: u32,
    pub(crate) last_event: String,
    pub(crate) agree: CheckboxState,
    pub(crate) updates_handle: CheckboxHandle,
    pub(crate) radio_value: &'static str,
    pub(crate) switch_handle: SwitchHandle,
    pub(crate) loading_period_ms: u64,
    pub(crate) slider_value: f32,
    pub(crate) vertical_value: f32,
    pub(crate) slider_snapped: f32,
    pub(crate) select_value: Option<&'static str>,
    pub(crate) select_open: bool,
    pub(crate) select_highlight: usize,
    pub(crate) city_demo: crate::pages::city_demo::CityDemo,
    pub(crate) tabs_selected: usize,
    pub(crate) progress_percent: f32,
    pub(crate) toggle_on: bool,
    pub(crate) split_open: bool,
    pub(crate) password_open: bool,
    pub(crate) nav_scroll: ScrollHandle,
    pub(crate) content_scroll: ScrollHandle,
    /// Narrow-window sidebar overlay state (ignored at wide widths).
    pub(crate) nav_open: bool,
    pub(crate) range_handle: plainui::components::forms::RangeSliderHandle,
    pub(crate) range_focus: FocusHandle,
    pub(crate) combobox_input: Entity<TextInputState>,
    pub(crate) combo_value: Option<&'static str>,
    pub(crate) combo_open: bool,
    pub(crate) combo_highlight: usize,
    pub(crate) autocomplete_input: Entity<TextInputState>,
    pub(crate) autocomplete_handle: AutocompleteHandle,
    pub(crate) multiselect_handle: MultiSelectHandle<&'static str>,
    pub(crate) input_group_input: Entity<TextInputState>,
    pub(crate) otp_handle: plainui::components::forms::OTPInputHandle,
    pub(crate) segmented_selected: usize,
    pub(crate) toggle_group_selected: Vec<usize>,
    pub(crate) rating_handle: RatingHandle,
    pub(crate) calendar_handle: CalendarHandle,
    pub(crate) date_picker_handle: DatePickerHandle,
    pub(crate) time_picker_handle: TimePickerHandle,
    pub(crate) date_range_handle: DateRangeHandle,
    pub(crate) pagination_current: usize,
    pub(crate) listview_handle: ListViewHandle,
    pub(crate) treeview_handle: TreeViewHandle,
    pub(crate) palette_open: bool,
    pub(crate) search_field: Entity<SearchFieldState>,
    pub(crate) search_field_disabled: Entity<SearchFieldState>,
    pub(crate) tags_input: Entity<TagsInputState>,
    pub(crate) editable_text: Entity<EditableTextState>,
    pub(crate) hotkey_input: Entity<HotkeyInputState>,
    pub(crate) file_input: Entity<FileInputState>,
    pub(crate) tree_select: Entity<TreeSelectState>,
    pub(crate) transfer_list: Entity<TransferListState>,
    pub(crate) password_state: Entity<PasswordInputState>,
    pub(crate) masked_state: Entity<MaskedInputState>,
    pub(crate) pin_handle: PinInputHandle,
    pub(crate) pin_focus: FocusHandle,
    pub(crate) color_handle: ColorPickerHandle,
    pub(crate) color_dropdown: Entity<ColorPickerDropdownState>,
    pub(crate) color_input: Entity<TextInputState>,
    pub(crate) field_input: Entity<TextInputState>,
    pub(crate) loading_demo: bool,
    pub(crate) sheet_open: bool,
    pub(crate) carousel_handle: CarouselHandle,
    pub(crate) autogrow_input: Entity<TextInputState>,
    pub(crate) toggle_focus: FocusHandle,
    pub(crate) switch_focus: FocusHandle,
    pub(crate) tabs_focus: FocusHandle,
    pub(crate) select_focus: FocusHandle,
    pub(crate) slider_focus: FocusHandle,
    pub(crate) vertical_focus: FocusHandle,
    pub(crate) checkbox_focus: FocusHandle,
    pub(crate) split_focus: FocusHandle,
    pub(crate) multi_split_h: MultiSplitPanelHandle,
    pub(crate) multi_split_h_focus: Vec<FocusHandle>,
    pub(crate) multi_split_v: MultiSplitPanelHandle,
    pub(crate) multi_split_v_focus: Vec<FocusHandle>,
    pub(crate) multi_split_nested: MultiSplitPanelHandle,
    pub(crate) context_focus: FocusHandle,
    pub(crate) tooltip_focus: FocusHandle,
    pub(crate) slider_handle: SliderHandle,
    pub(crate) accordion_handle: AccordionHandle,
    pub(crate) multi_accordion: AccordionHandle,
    pub(crate) collapsible_handle: CollapsibleHandle,
    pub(crate) settings_detail: CollapsibleHandle,
    pub(crate) settings_autostart: SwitchHandle,
    pub(crate) settings_autohide: SwitchHandle,
    pub(crate) settings_position: SelectHandle<&'static str>,
    pub(crate) listbox_handle: ListBoxHandle,
    pub(crate) listbox_multi_handle: ListBoxHandle,
    pub(crate) listbox_focus: FocusHandle,
    pub(crate) number_input: Entity<NumberInputState>,
    pub(crate) number_input_fast: Entity<NumberInputState>,
    pub(crate) virtual_scroll: plainui::gpui::UniformListScrollHandle,
    pub(crate) variable_state: gpui::ListState,
    pub(crate) grid_scroll: plainui::gpui::UniformListScrollHandle,
    pub(crate) grid_rows: Vec<Vec<String>>,
    pub(crate) grid_sort: Option<SortState>,
    pub(crate) grid_selected: Option<usize>,
    pub(crate) grid_focus: FocusHandle,
    pub(crate) dnd_session: DragSession<String>,
    pub(crate) dnd_basket: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    pub(crate) dnd_favorites: std::rc::Rc<std::cell::RefCell<Vec<String>>>,
    pub(crate) _dnd_binding: Option<Subscription>,
    pub(crate) counter_signal: Signal<i32>,
    pub(crate) doubled_signal: Signal<i32>,
    pub(crate) translator: Translator,
    pub(crate) window_id_cached: Option<gpui::WindowId>,
    // Recipe editor state (uncontrolled slider handles; the
    // Recipes page reads them at render and previews live).
    pub(crate) recipe_color_h: SliderHandle,
    pub(crate) recipe_color_s: SliderHandle,
    pub(crate) recipe_color_l: SliderHandle,
    pub(crate) recipe_grad_angle: SliderHandle,
    pub(crate) recipe_grad_mid: SliderHandle,
    pub(crate) recipe_glass_blur: SliderHandle,
    pub(crate) recipe_glass_refr: SliderHandle,
    pub(crate) recipe_glass_thick: SliderHandle,
    pub(crate) recipe_glass_chroma: SliderHandle,
    pub(crate) recipe_glass_fres: SliderHandle,
    pub(crate) glass_elevation: ElevationTransition,
    pub(crate) recipe_ease_x1: SliderHandle,
    pub(crate) recipe_ease_y1: SliderHandle,
    pub(crate) recipe_ease_x2: SliderHandle,
    pub(crate) recipe_ease_y2: SliderHandle,
    pub(crate) recipe_shadow_off: SliderHandle,
    pub(crate) recipe_shadow_blur: SliderHandle,
    pub(crate) recipe_shadow_spread: SliderHandle,
    pub(crate) recipe_shadow_opacity: SliderHandle,
    pub(crate) recipe_theme_hue: SliderHandle,
    pub(crate) recipe_theme_radius: SliderHandle,
    pub(crate) recipe_theme_density: SliderHandle,
    pub(crate) recipe_radial_open: bool,
    pub(crate) recipe_nodes: std::rc::Rc<std::cell::RefCell<Vec<(f32, f32, String)>>>,
    pub(crate) recipe_node_drag: std::rc::Rc<std::cell::RefCell<Option<(usize, f32, f32)>>>,
    pub(crate) router: Router,
    pub(crate) admin_allowed: std::rc::Rc<std::cell::Cell<bool>>,
    pub(crate) persist_store: std::rc::Rc<MemoryStore>,
    pub(crate) _router_binding: Option<PersistBinding<String>>,
    pub(crate) _counter_binding: Option<PersistBinding<i32>>,
    pub(crate) form: Form,
    pub(crate) form_name: FormField<String>,
    pub(crate) form_age: FormField<f32>,
    pub(crate) form_name_input: Entity<TextInputState>,
    pub(crate) form_age_input: Entity<TextInputState>,
    // Held for lifetime: dropping either subscription unbinds
    // the field-to-text-input sync.
    pub(crate) command_search_input: Entity<TextInputState>,
    pub(crate) _form_name_binding: Option<Subscription>,
    pub(crate) _form_age_binding: Option<Subscription>,
    pub(crate) motion_visible: bool,
    pub(crate) motion_handle: AnimationHandle,
    pub(crate) motion_focus: FocusHandle,
    pub(crate) transition_active: bool,
    pub(crate) dialog_open: bool,
    pub(crate) alert_open: bool,
    pub(crate) drawer_open: bool,
    pub(crate) glass_flyout_handle: GlassFlyoutHandle,
    pub(crate) glass_flyout_focus: FocusHandle,
    pub(crate) glass_flyout_volume: SliderHandle,
    pub(crate) glass_flyout_mute: SwitchHandle,
    pub(crate) glass_flyout_enabled: bool,
    pub(crate) glass_flyout_reduced: bool,
    pub(crate) glass_flyout_placement: OverlayPlacement,
    pub(crate) glass_flyout_collision: FlyoutCollision,
    pub(crate) icon_search_input: Entity<TextInputState>,
    pub(crate) icon_pack: IconPack,
    pub(crate) icon_style_index: usize,
    pub(crate) icon_size: f32,
    pub(crate) icon_page: usize,
    pub(crate) icon_color_index: usize,
    pub(crate) icon_stroke: f32,
    pub(crate) custom_toggle: ToggleBehavior,
    pub(crate) custom_editor: Entity<CustomEditor>,
    pub(crate) preset_toggle: ToggleBehavior,
    pub(crate) selection_behavior: SelectionBehavior,
    pub(crate) expandable_behavior: ExpandableBehavior,
    pub(crate) range_behavior: RangeBehavior,
}

impl Showcase {
    #[allow(clippy::too_many_lines)] // demo state assembly in one pass
    pub(crate) fn new(cx: &mut Context<Self>) -> Showcase {
        let theme = showcase_theme(ThemeMode::Dark);
        plainui::theme::set_global_theme(theme.clone());
        // Custom-editor keymap (same action types as text
        // inputs, scoped to the editor's own key context).
        {
            use plainui::components::text_input::{
                Backspace, Copy, Cut, Delete, End, Enter, Home, Left, Paste, Redo, Right,
                SelectAll, SelectLeft, SelectRight, Undo,
            };
            cx.bind_keys([
                plainui::gpui::KeyBinding::new(
                    "backspace",
                    Backspace,
                    Some("ShowcaseCustomEditor"),
                ),
                plainui::gpui::KeyBinding::new("delete", Delete, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("left", Left, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("right", Right, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new(
                    "shift-left",
                    SelectLeft,
                    Some("ShowcaseCustomEditor"),
                ),
                plainui::gpui::KeyBinding::new(
                    "shift-right",
                    SelectRight,
                    Some("ShowcaseCustomEditor"),
                ),
                plainui::gpui::KeyBinding::new("ctrl-a", SelectAll, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("home", Home, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("end", End, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("enter", Enter, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("ctrl-z", Undo, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("ctrl-shift-z", Redo, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("ctrl-c", Copy, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("ctrl-x", Cut, Some("ShowcaseCustomEditor")),
                plainui::gpui::KeyBinding::new("ctrl-v", Paste, Some("ShowcaseCustomEditor")),
            ]);
        }
        let docs = Docs::new(cx);
        let search_input = docs.filter.read(cx).text_input();
        let name_input = cx.new(|cx| TextInputState::new(cx).placeholder("Type something…"));
        let icon_search_input =
            cx.new(|cx| TextInputState::new(cx).placeholder("Search icons by name…"));
        let password_input = cx.new(|cx| {
            TextInputState::new(cx)
                .password(true)
                .placeholder("Password")
        });
        let readonly_input = cx.new(|cx| {
            TextInputState::new(cx)
                .initial_value("Read-only value")
                .readonly(true)
        });
        let disabled_input = cx.new(|cx| {
            TextInputState::new(cx)
                .initial_value("Disabled")
                .disabled(true)
        });
        let textarea_input = cx.new(|cx| {
            TextInputState::multiline(cx, 4)
                .resize_rows(2, 12)
                .resize_width(px(420.0), px(200.0)..=px(720.0))
                .initial_value("Two editable lines.\nContinue typing here.")
                .placeholder("Write something…")
        });
        let combobox_input = cx.new(|cx| TextInputState::new(cx).placeholder("Search fruits…"));
        let autocomplete_input =
            cx.new(|cx| TextInputState::new(cx).placeholder("Start typing a fruit…"));
        let input_group_input = cx.new(|cx| TextInputState::new(cx).placeholder("0.00"));
        let autogrow_input = cx.new(|cx| {
            TextInputState::multiline(cx, 2)
                .auto_grow(2, 6)
                .character_limit(120)
                .show_character_count(true)
                .placeholder("Type to grow (max 6 rows, 120 chars)…")
        });
        // RTL demos: Auto direction resolves from the first
        // strong character (Hebrew -> RTL, right-aligned);
        // the mixed input pins an explicit RTL base
        // direction so the digit runs embed as LTR inside
        // the RTL paragraph (bidi run reordering).
        let rtl_input = cx.new(|cx| {
            TextInputState::new(cx)
                .initial_value("שלום עולם")
                .placeholder("RTL text…")
        });
        let rtl_mixed_input = cx.new(|cx| {
            TextInputState::new(cx)
                .initial_value("123 שלום 456")
                .paragraph_direction(ParagraphDirection::Rtl)
        });
        let number_weak = Self::weak(cx);
        let number_input = cx.new(|cx| {
            NumberInputState::new(cx, 0.0, 100.0, 25.0)
                .step(5.0)
                .placeholder("0–100")
                .on_change(move |value, _window, app| {
                    let _ = number_weak.update(app, |this, cx| {
                        this.last_event = format!("NumberInput: {value}");
                        cx.notify();
                    });
                })
        });
        let number_fast_weak = Self::weak(cx);
        let number_input_fast = cx.new(|cx| {
            NumberInputState::new(cx, -10.0, 10.0, 0.0)
                .step(1.0)
                .repeat_delay(std::time::Duration::from_millis(250))
                .repeat_interval(std::time::Duration::from_millis(40))
                .placeholder("-10–10")
                .on_change(move |value, _window, app| {
                    let _ = number_fast_weak.update(app, |this, cx| {
                        this.last_event = format!("NumberInput (bounded): {value}");
                        cx.notify();
                    });
                })
        });
        let counter_signal = Signal::new(0i32);
        let doubled_signal = counter_signal.derive(|n| *n * 2);
        let persist_store = std::rc::Rc::new(MemoryStore::new());
        let counter_binding = Some(persist_signal(
            &counter_signal,
            persist_store.clone(),
            "demo.counter",
            cx,
            |value: &i32| value.to_string(),
            |raw: &str| raw.parse::<i32>().ok(),
        ));
        let translator = {
            let table = StringTable::new(Locale::language_only("en"));
            table.extend(
                &Locale::language_only("en"),
                [
                    ("hello", "Hello"),
                    ("welcome", "Welcome, {name}!"),
                    ("items_one", "{count} item"),
                    ("items_other", "{count} items"),
                ],
            );
            table.extend(
                &Locale::language_only("tr"),
                [
                    ("hello", "Merhaba"),
                    ("welcome", "Hoş geldin, {name}!"),
                    ("items_one", "{count} öğe"),
                    ("items_other", "{count} öğe"),
                ],
            );
            table.extend(
                &Locale::language_only("de"),
                [
                    ("hello", "Hallo"),
                    ("welcome", "Willkommen, {name}!"),
                    ("items_one", "{count} Element"),
                    ("items_other", "{count} Elemente"),
                ],
            );
            Translator::new_default(table)
        };
        let router = Router::new("/");
        let admin_allowed = std::rc::Rc::new(std::cell::Cell::new(false));
        {
            let allowed = admin_allowed.clone();
            router.add_guard(move |_from, to| to != "/admin" || allowed.get());
        }
        let router_binding = Some(persist_router(
            &router,
            persist_store.clone(),
            "demo.route",
            cx,
        ));
        let form_name =
            FormField::new("name", String::new()).validator("required", required_validator());
        let form_age =
            FormField::new("age", 0.0f32).validator("range", range_validator(0.0, 150.0));
        let form = Form::new().add(form_name.clone()).add(form_age.clone());
        let form_name_input = cx.new(|cx| {
            TextInputState::new(cx)
                .placeholder("Your name")
                .on_change(form_name.text_on_change())
        });
        let form_age_input = cx.new(|cx| {
            TextInputState::new(cx)
                .placeholder("Age")
                .on_change(form_age.text_on_change())
        });
        let form_name_binding = Some(form_name.bind_text_input(&form_name_input, cx));
        let form_age_binding = Some(form_age.bind_text_input(&form_age_input, cx));
        let command_search_input =
            cx.new(|cx| TextInputState::new(cx).placeholder("Filter commands…"));
        {
            let cmd_weak = Self::weak(cx);
            let cmd_counter = counter_signal.clone();
            register_command(
                Command::new("demo.increment", "Increment counter")
                    .category("Demo")
                    .keybinding("ctrl-i"),
                move |_window, app| {
                    cmd_counter.set(cmd_counter.get() + 1, app);
                    let _ = cmd_weak.update(app, |this, cx| {
                        this.last_event = "Command demo.increment".to_string();
                        cx.notify();
                    });
                },
            );
            let cmd_weak = Self::weak(cx);
            let cmd_counter = counter_signal.clone();
            register_command(
                Command::new("demo.decrement", "Decrement counter")
                    .category("Demo")
                    .keybinding("ctrl-d"),
                move |_window, app| {
                    cmd_counter.set(cmd_counter.get() - 1, app);
                    let _ = cmd_weak.update(app, |this, cx| {
                        this.last_event = "Command demo.decrement".to_string();
                        cx.notify();
                    });
                },
            );
            let cmd_weak = Self::weak(cx);
            let cmd_counter = counter_signal.clone();
            register_command(
                Command::new("demo.reset", "Reset counter")
                    .category("Demo")
                    .keybinding("ctrl-0"),
                move |_window, app| {
                    cmd_counter.set(0, app);
                    let _ = cmd_weak.update(app, |this, cx| {
                        this.last_event = "Command demo.reset".to_string();
                        cx.notify();
                    });
                },
            );
            register_command(
                Command::new("demo.disabled", "Always disabled")
                    .category("Demo")
                    .enabled(false),
                |_window, _cx| {},
            );
            install_global_listener(cx);
            let _skipped = global_registry().bind_keys(cx);
        }
        let dnd_session = DragSession::<String>::new();
        let dnd_binding = Some(dnd_session.hover.bind_view(Self::weak(cx)));
        let dnd_basket: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let dnd_favorites: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let slot_leading = cx.new(|_| IconGlyphView {
            icon: plainui::icons::IconKind::Search,
        });
        let slot_trailing = cx.new(|_| IconGlyphView {
            icon: plainui::icons::IconKind::X,
        });
        let slot_input = cx.new(|cx| {
            TextInputState::new(cx)
                .placeholder("Search with slots…")
                .leading(slot_leading.clone())
                .trailing(slot_trailing.clone())
        });
        let selectable_para =
            cx.new(|cx| SelectableTextState::new(cx, "Drag across this sample text to select it."));
        for entity in [
            &search_input,
            &name_input,
            &password_input,
            &textarea_input,
            &slot_input,
            &icon_search_input,
            &rtl_input,
            &rtl_mixed_input,
        ] {
            cx.observe(entity, |_this, _entity, cx| cx.notify())
                .detach();
        }
        let search_field = cx.new(|cx| SearchFieldState::new(cx).placeholder("Search components…"));
        let search_field_disabled = cx.new(|cx| {
            SearchFieldState::new(cx)
                .placeholder("Search")
                .disabled(true)
        });
        let tags_input = cx.new(|cx| {
            TagsInputState::new(cx, vec!["design".to_string(), "rust".to_string()])
                .max_tags(8)
                .max_length(24)
        });
        let editable_text = cx.new(|cx| EditableTextState::new(cx, "Inline editable title"));
        let hotkey_input = cx.new(HotkeyInputState::new);
        let file_input = cx.new(|cx| FileInputState::new(cx).multiple(true));
        let tree_select = cx.new(|cx| {
            TreeSelectState::new(
                cx,
                "tree-select-demo",
                vec![
                    TreeItem::with_children(
                        "docs",
                        "Documentation",
                        vec![
                            TreeItem::new("guide", "Guide"),
                            TreeItem::new("api", "API Reference"),
                        ],
                    ),
                    TreeItem::with_children(
                        "components",
                        "Components",
                        vec![
                            TreeItem::new("button", "Button"),
                            TreeItem::new("dialog", "Dialog"),
                            TreeItem::new("slider", "Slider"),
                        ],
                    ),
                ],
            )
            .initial_value(vec!["api".to_string()])
        });
        let transfer_list = cx.new(|cx| {
            TransferListState::new(
                cx,
                vec![
                    "Alpha".to_string(),
                    "Beta".to_string(),
                    "Gamma".to_string(),
                    "Delta".to_string(),
                ],
                vec!["Omega".to_string()],
            )
            .disabled_items(vec!["Beta".to_string()])
        });
        let password_state = cx.new(|cx| PasswordInputState::new(cx).placeholder("Password"));
        let masked_state =
            cx.new(|cx| MaskedInputState::new(cx, "0000-00").placeholder("Serial number"));
        let color_input = cx.new(|cx| TextInputState::new(cx).placeholder("#RRGGBB"));
        let field_input = cx.new(|cx| TextInputState::new(cx).placeholder("ada@example.com"));
        cx.observe(&search_field, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&search_field_disabled, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&tags_input, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&editable_text, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&hotkey_input, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&file_input, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&tree_select, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&transfer_list, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&password_state, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&masked_state, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&color_input, |_this, _entity, cx| cx.notify())
            .detach();
        cx.observe(&field_input, |_this, _entity, cx| cx.notify())
            .detach();
        // Optional deep link for testing/screenshots:
        // PLAINUI_SHOWCASE_PAGE=<label> (case-insensitive, e.g. "Input").
        let initial_page = std::env::var("PLAINUI_SHOWCASE_PAGE")
            .ok()
            .and_then(|name| {
                Page::all().find(|page| page.label().eq_ignore_ascii_case(name.trim()))
            })
            .unwrap_or(Page::ComponentsOverview);
        Showcase {
            docs,
            page: initial_page,
            theme,
            search_input,
            name_input,
            password_input,
            readonly_input,
            disabled_input,
            textarea_input,
            slot_input,
            rtl_input,
            rtl_mixed_input,
            slot_leading,
            slot_trailing,
            selectable_para,
            clicks: 0,
            last_event: String::new(),
            agree: CheckboxState::new(false),
            updates_handle: CheckboxHandle::new(true),
            radio_value: "a",
            switch_handle: SwitchHandle::new(true),
            loading_period_ms: 1200,
            slider_value: 40.0,
            vertical_value: 40.0,
            slider_snapped: 60.0,
            select_value: Some("option-b"),
            select_open: false,
            select_highlight: 1,
            city_demo: crate::pages::city_demo::CityDemo::new(cx),
            tabs_selected: 0,
            progress_percent: 72.0,
            toggle_on: true,
            split_open: false,
            password_open: false,
            nav_scroll: ScrollHandle::new(),
            content_scroll: ScrollHandle::new(),
            nav_open: false,
            range_handle: plainui::components::forms::RangeSliderHandle::new((20.0, 80.0)),
            range_focus: cx.focus_handle(),
            combobox_input,
            combo_value: None,
            combo_open: false,
            combo_highlight: 0,
            autocomplete_input,
            autocomplete_handle: AutocompleteHandle::new(String::new()),
            multiselect_handle: MultiSelectHandle::new(Vec::new()),
            input_group_input,
            otp_handle: plainui::components::forms::OTPInputHandle::new(String::new()),
            segmented_selected: 0,
            toggle_group_selected: vec![0],
            rating_handle: RatingHandle::new(3.0),
            calendar_handle: CalendarHandle::new(Some(PlainDate::today())),
            date_picker_handle: DatePickerHandle::new(None),
            time_picker_handle: TimePickerHandle::new(None),
            date_range_handle: DateRangeHandle::new(None),
            pagination_current: 1,
            listview_handle: ListViewHandle::new(),
            treeview_handle: TreeViewHandle::new(),
            palette_open: false,
            search_field,
            search_field_disabled,
            tags_input,
            editable_text,
            hotkey_input,
            file_input,
            tree_select,
            transfer_list,
            password_state,
            masked_state,
            pin_handle: PinInputHandle::new(String::new()),
            pin_focus: cx.focus_handle(),
            color_handle: ColorPickerHandle::new(Hsla {
                h: 0.58,
                s: 0.65,
                l: 0.55,
                a: 1.0,
            }),
            color_dropdown: cx.new(|cx| {
                ColorPickerDropdownState::new(
                    cx,
                    Hsla {
                        h: 0.58,
                        s: 0.65,
                        l: 0.55,
                        a: 1.0,
                    },
                )
            }),
            color_input,
            field_input,
            loading_demo: false,
            sheet_open: false,
            carousel_handle: CarouselHandle::new(0),
            autogrow_input,
            toggle_focus: cx.focus_handle(),
            switch_focus: cx.focus_handle(),
            tabs_focus: cx.focus_handle(),
            select_focus: cx.focus_handle(),
            slider_focus: cx.focus_handle(),
            vertical_focus: cx.focus_handle(),
            checkbox_focus: cx.focus_handle(),
            split_focus: cx.focus_handle(),
            context_focus: cx.focus_handle(),
            tooltip_focus: cx.focus_handle(),
            slider_handle: SliderHandle::new(35.0),
            accordion_handle: AccordionHandle::new(),
            multi_accordion: {
                let handle = AccordionHandle::new();
                handle.set_open(vec![true, false]);
                handle
            },
            listbox_handle: ListBoxHandle::new(),
            listbox_multi_handle: ListBoxHandle::new(),
            listbox_focus: cx.focus_handle(),
            number_input,
            number_input_fast,
            virtual_scroll: plainui::gpui::UniformListScrollHandle::new(),
            variable_state: variable_list_state(200, gpui::ListAlignment::Top, 60.0)
                .with_uniform_item_height(px(42.0)),
            grid_scroll: plainui::gpui::UniformListScrollHandle::new(),
            grid_rows: vec![
                vec!["Row 1".into(), "Text".into(), "92".into()],
                vec!["Row 2".into(), "Number".into(), "78".into()],
                vec!["Row 3".into(), "Text".into(), "88".into()],
                vec!["Row 4".into(), "Boolean".into(), "64".into()],
                vec!["Row 5".into(), "Number".into(), "95".into()],
                vec!["Row 6".into(), "Text".into(), "71".into()],
            ],
            grid_sort: None,
            grid_selected: None,
            grid_focus: cx.focus_handle(),
            dnd_session,
            dnd_basket,
            dnd_favorites,
            _dnd_binding: dnd_binding,
            counter_signal,
            doubled_signal,
            translator,
            window_id_cached: None,
            recipe_color_h: SliderHandle::new(210.0),
            recipe_color_s: SliderHandle::new(0.6),
            recipe_color_l: SliderHandle::new(0.55),
            recipe_grad_angle: SliderHandle::new(35.0),
            recipe_grad_mid: SliderHandle::new(0.5),
            recipe_glass_blur: SliderHandle::new(18.0),
            recipe_glass_refr: SliderHandle::new(4.0),
            recipe_glass_thick: SliderHandle::new(8.0),
            recipe_glass_chroma: SliderHandle::new(0.4),
            recipe_glass_fres: SliderHandle::new(0.35),
            glass_elevation: ElevationTransition::new(Elevation::Raised),
            recipe_ease_x1: SliderHandle::new(0.25),
            recipe_ease_y1: SliderHandle::new(0.1),
            recipe_ease_x2: SliderHandle::new(0.25),
            recipe_ease_y2: SliderHandle::new(1.0),
            recipe_shadow_off: SliderHandle::new(8.0),
            recipe_shadow_blur: SliderHandle::new(24.0),
            recipe_shadow_spread: SliderHandle::new(0.0),
            recipe_shadow_opacity: SliderHandle::new(0.25),
            recipe_theme_hue: SliderHandle::new(210.0),
            recipe_theme_radius: SliderHandle::new(1.0),
            recipe_theme_density: SliderHandle::new(1.0),
            recipe_radial_open: false,
            recipe_nodes: std::rc::Rc::new(std::cell::RefCell::new(vec![
                (32.0, 40.0, "Source".to_string()),
                (224.0, 128.0, "Transform".to_string()),
                (416.0, 56.0, "Output".to_string()),
            ])),
            recipe_node_drag: std::rc::Rc::new(std::cell::RefCell::new(None)),
            router,
            admin_allowed,
            persist_store,
            _router_binding: router_binding,
            _counter_binding: counter_binding,
            form,
            form_name,
            form_age,
            form_name_input,
            form_age_input,
            command_search_input,
            _form_name_binding: form_name_binding,
            _form_age_binding: form_age_binding,
            collapsible_handle: CollapsibleHandle::new(false),
            settings_detail: CollapsibleHandle::new(false),
            settings_autostart: SwitchHandle::new(true),
            settings_autohide: SwitchHandle::new(false),
            settings_position: SelectHandle::new(Some("pos-bottom")),
            multi_split_h: MultiSplitPanelHandle::new(&[0.22, 0.50, 0.28]),
            multi_split_h_focus: vec![cx.focus_handle(), cx.focus_handle()],
            multi_split_v: MultiSplitPanelHandle::new(&[0.25, 0.45, 0.30]),
            multi_split_v_focus: vec![cx.focus_handle(), cx.focus_handle()],
            multi_split_nested: MultiSplitPanelHandle::new(&[0.34, 0.33, 0.33]),
            motion_visible: true,
            motion_handle: AnimationHandle::new(),
            motion_focus: cx.focus_handle(),
            transition_active: false,
            dialog_open: false,
            alert_open: false,
            drawer_open: false,
            glass_flyout_handle: GlassFlyoutHandle::new(cx),
            glass_flyout_focus: cx.focus_handle(),
            glass_flyout_volume: SliderHandle::new(68.0),
            glass_flyout_mute: SwitchHandle::new(false),
            glass_flyout_enabled: true,
            glass_flyout_reduced: false,
            glass_flyout_placement: OverlayPlacement::Top,
            glass_flyout_collision: FlyoutCollision::Flip,
            icon_search_input,
            icon_pack: IconPack::Lucide,
            icon_style_index: 0,
            icon_size: 24.0,
            icon_page: 0,
            icon_color_index: 0,
            icon_stroke: 1.5,
            custom_toggle: ToggleBehavior::uncontrolled(TriState::Unchecked),
            custom_editor: cx.new(CustomEditor::new),
            preset_toggle: BehaviorPreset {
                kind: Some("toggle"),
                checked: Some(TriState::Unchecked),
                allow_indeterminate: Some(true),
                ..BehaviorPreset::new()
            }
            .toggle_behavior(),
            selection_behavior: SelectionBehavior::new(3).required(true),
            expandable_behavior: ExpandableBehavior::new(),
            range_behavior: RangeBehavior::new(0.0, 100.0, 40.0).with_step(5.0),
        }
    }

    /// Apply a new theme everywhere (showcase + demo input entities).
    pub(crate) fn apply_theme(&mut self, theme: &Theme, cx: &mut Context<Self>) {
        self.theme = theme.clone();
        plainui::theme::set_global_theme(theme.clone());
        self.clicks += 1;
        for input in [
            &self.search_input,
            &self.name_input,
            &self.password_input,
            &self.readonly_input,
            &self.disabled_input,
            &self.textarea_input,
        ] {
            input.update(cx, |state, cx| state.set_theme(theme.clone(), cx));
        }
        self.selectable_para
            .update(cx, |state, cx| state.set_theme(theme.clone(), cx));
        cx.notify();
    }

    /// Weak handle for constructing handlers that update this view.
    pub(crate) fn weak(cx: &Context<Self>) -> WeakEntity<Self> {
        cx.entity().downgrade()
    }

    /// Click handler that counts clicks and records `message`.
    pub(crate) fn click_log(
        cx: &Context<Self>,
        message: &'static str,
    ) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
        let weak = Self::weak(cx);
        move |_event, _window, app| {
            let _ = weak.update(app, |this, cx| {
                this.clicks += 1;
                this.last_event = message.to_string();
                cx.notify();
            });
        }
    }

    pub(crate) fn section(&self, title: &str, body: impl IntoElement) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(3.0))
            .child(
                div()
                    .typography_token(
                        &theme.tokens,
                        TextSize::Lg,
                        Weight::SemiBold,
                        LineHeight::Snug,
                    )
                    .text_theme(theme, SemanticColor::Foreground)
                    .child(title.to_string()),
            )
            .child(body)
    }

    /// `section` with the body wrapped in the `preview` frame.
    /// Heading treatment is identical to `section` (delegates to it);
    /// the framed variant differs only by the preview frame.
    pub(crate) fn section_framed(&self, title: &str, body: impl IntoElement) -> Div {
        self.section(title, self.preview(body))
    }

    pub(crate) fn preview(&self, body: impl IntoElement) -> Div {
        let theme = &self.theme;
        div()
            .min_w_0()
            .max_w_full()
            .p(theme.tokens.spacing(6.0))
            .rounded_token(&theme.tokens, plainui::tokens::Radius::Xl)
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .bg(theme.colors.get(SemanticColor::Surface))
            .shadow_theme(theme, plainui::tokens::ShadowLevel::Sm)
            .child(body)
    }

    #[allow(clippy::too_many_lines)] // Exhaustive dispatch for every live page.
    pub(crate) fn page_content(&mut self, cx: &mut Context<Self>) -> Div {
        match self.page {
            Page::ComponentsOverview => self.directory(cx),
            Page::FieldGroup => self.preview(
                FieldGroup::new()
                    .title("Profile")
                    .child(Field::new("Name").control(self.name_input.clone()))
                    .child(Field::new("Email").control(self.field_input.clone())),
            ),
            Page::Collapsible => self.preview(
                Collapsible::uncontrolled(
                    "details",
                    "Delivery details",
                    self.collapsible_handle.clone(),
                )
                .child(Label::new("Free shipping on all orders.")),
            ),
            Page::SelectableText => self.preview(self.selectable_para.clone()),
            Page::TypographyText => self.preview(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(Typography::new("Documentation").variant(TypographyVariant::Heading))
                    .child(Typography::new("A short paragraph of body text.")),
            ),
            Page::CodeBlock => self.preview(crate::pages::helpers::snippet(
                &self.theme,
                "let n = 42;\nlet doubled = n * 2;",
            )),
            Page::TextLink => self.preview(
                TextLink::new("docs-link-example", "View docs").on_click(|_, cx| {
                    let _ = notify_toast(cx, ToastData::info("Link activated"));
                }),
            ),
            Page::Callout => self.preview(
                Callout::new(CalloutVariant::Info)
                    .title("Tip")
                    .child(Label::new("Press Ctrl+K to search.")),
            ),
            Page::Scrollbar => self.scrollbar_example(),
            Page::VirtualList => self.preview(
                div().h(px(240.0)).child(
                    VirtualList::new("virtual-rows", 1000, 32.0)
                        .scroll_handle(self.virtual_scroll.clone())
                        .item(|i, _, _| {
                            div()
                                .h(px(32.0))
                                .child(format!("Row {i}"))
                                .into_any_element()
                        }),
                ),
            ),
            Page::RichText => self.preview(
                RichText::new()
                    .span("Learn ")
                    .push(TextSpan::strong("PlainUI"))
                    .span(" with ")
                    .push(TextSpan::emphasis("live examples.")),
            ),
            Page::GettingStarted => self.getting_started_page(),
            Page::Configuration => self.configuration_page(cx),
            Page::Styling => self.styling_page(),
            Page::Layout => self.layout_page(),
            Page::Responsive => self.responsive_page(),
            Page::Icons => self.icons_page(cx),
            Page::Interaction => self.interaction_page(cx),
            Page::Utilities => self.utilities_page(cx),
            Page::Compositions => self.compositions_page(cx),
            Page::Reactive => self.reactive_page(cx),
            Page::Command => self.command_page(cx),
            Page::Routing => self.routing_page(cx),
            Page::Shell => self.shell_page(cx),
            Page::Assets => self.assets_page(cx),
            Page::DevTools => self.devtools_page(cx),
            Page::DesignSystems => self.design_systems_page(cx),
            Page::Recipes => self.recipes_page(cx),
            Page::GpuPlayground => self.gpu_playground_page(),
            Page::Glass => self.glass_page(cx),
            Page::Colors => self.colors_page(cx),
            Page::SemanticColors => self.semantic_page(),
            Page::Typography => self.typography_page(),
            Page::Spacing => self.spacing_page(),
            Page::Radius => self.radius_page(),
            Page::Shadows => self.shadows_page(),
            Page::Themes => self.themes_page(cx),
            Page::Tokens => self.tokens_page(cx),
            Page::Motion => self.motion_page(cx),
            Page::Effects => self.effects_page(),
            Page::Connected => self.connected_page(cx),
            Page::NativeRendering => self.native_rendering_page(cx),
            Page::Button => self.button_page(cx),
            Page::IconButton => self.icon_button_page(cx),
            Page::ButtonGroup => self.button_group_page(cx),
            Page::SplitButton => self.split_button_page(cx),
            Page::ToggleButton => self.toggle_button_page(cx),
            Page::Input => self.input_page(cx),
            Page::Textarea => self.textarea_page(cx),
            Page::Label => self.label_page(cx),
            Page::Checkbox => self.checkbox_page(cx),
            Page::Radio | Page::RadioGroup => self.radio_page(cx),
            Page::Switch => self.switch_page(cx),
            Page::Slider => self.slider_page(cx),
            Page::Select => self.select_page(cx),
            Page::Badge => self.badge_page(),
            Page::Avatar => self.avatar_page(),
            Page::Card => self.card_page(cx),
            Page::Separator => self.separator_page(),
            Page::Progress => self.progress_page(cx),
            Page::Spinner => self.spinner_page(cx),
            Page::Skeleton => self.skeleton_page(cx),
            Page::Tabs => self.tabs_page(cx),
            Page::Tooltip => self.tooltip_page(),
            Page::ScrollArea => self.scroll_area_page(),
            Page::Accordion => self.accordion_page(cx),
            Page::ListBox => self.listbox_page(cx),
            Page::NumberInput => self.number_input_page(cx),
            Page::DragDrop => self.dragdrop_page(cx),
            Page::Virtualization => self.virtualization_page(cx),
            Page::Charts => self.charts_page(cx),
            Page::Sparkline => self.sparkline_page(cx),
            Page::TextContent => self.textcontent_page(cx),
            Page::Canvas => self.canvas_page(cx),
            Page::Accessibility => self.accessibility_page(cx),
            Page::Field => self.field_page(cx),
            Page::SearchField => self.search_field_page(cx),
            Page::TagsInput => self.tags_input_page(cx),
            Page::PinInput => self.pin_input_page(cx),
            Page::OtpInput => self.otp_page(cx),
            Page::FileInput => self.file_input_page(cx),
            Page::EditableText => self.editable_text_page(cx),
            Page::HotkeyInput => self.hotkey_page(cx),
            Page::PasswordInput => self.password_input_page(cx),
            Page::MaskedInput => self.masked_input_page(cx),
            Page::InputGroup => self.input_group_page(cx),
            Page::Calendar => self.calendar_page(cx),
            Page::DatePicker => self.date_picker_page(cx),
            Page::DateRangePicker => self.date_range_picker_page(cx),
            Page::TimePicker => self.time_picker_page(cx),
            Page::Rating => self.rating_page(cx),
            Page::SegmentedControl => self.segmented_control_page(cx),
            Page::ToggleGroup => self.toggle_group_page(cx),
            Page::Breadcrumb => self.breadcrumb_page(cx),
            Page::Pagination => self.pagination_page(cx),
            Page::Stepper => self.stepper_page(cx),
            Page::CommandPalette => self.command_palette_page(cx),
            Page::TreeViewPage => self.tree_view_page(cx),
            Page::ListViewPage => self.list_view_page(cx),
            Page::PropertyGridPage => self.property_grid_page(cx),
            Page::KanbanPage => self.kanban_page(cx),
            Page::DataTablePage => self.data_table_page(cx),
            Page::TablePage => self.table_page(cx),
            Page::TreeSelect => self.tree_select_page(cx),
            Page::TransferList => self.transfer_list_page(cx),
            Page::CircularProgress => self.circular_progress_page(cx),
            Page::LoadingOverlay => self.loading_overlay_page(cx),
            Page::EmptyState => self.empty_state_page(cx),
            Page::Alert => self.alert_page(cx),
            Page::Banner => self.banner_page(cx),
            Page::Chip => self.chip_page(cx),
            Page::Kbd => self.kbd_page(cx),
            Page::Timeline => self.timeline_page(cx),
            Page::AspectRatio => self.aspect_ratio_page(cx),
            Page::Combobox => self.combobox_page(cx),
            Page::Autocomplete => self.autocomplete_page(cx),
            Page::MultiSelect => self.multi_select_page(cx),
            Page::AvatarGroup => self.avatar_group_page(cx),
            Page::RangeSlider => self.range_slider_page(cx),
            Page::HoverCard => self.hover_card_page(cx),
            Page::Popover => self.popover_page(cx),
            Page::DropdownMenu => self.dropdown_menu_page(cx),
            Page::ContextMenu => self.context_menu_page(cx),
            Page::DialogPage => self.dialog_page(cx),
            Page::AlertDialog => self.alert_dialog_page(cx),
            Page::DrawerPage => self.drawer_page(cx),
            Page::SheetPage => self.sheet_page(cx),
            Page::ToastPage => self.toast_page(cx),
            Page::ImagePage => self.image_page(cx),
            Page::Carousel => self.carousel_page(cx),
            Page::Toolbar => self.toolbar_page(cx),
            Page::SplitPanel => self.split_panel_page(cx),
            Page::MultiSplitPanel => self.multi_split_panel_page(cx),
            Page::ResizablePanel => self.resizable_panel_page(cx),
            Page::TreeGridPage => self.tree_grid_page(cx),
            Page::SidebarPage => self.sidebar_page(),
            Page::MenuBarPage => self.menu_bar_page(cx),
            Page::StatusBar => self.status_bar_page(),
            Page::TitleBar => self.title_bar_page(),
            Page::DockablePanelPage => self.dockable_panel_page(),
            Page::FileExplorerPage => self.file_explorer_page(),
            Page::NavigationMenu => self.navigation_menu_page(cx),
            Page::DataGridPage => self.data_grid_page(cx),
            Page::Dropzone => self.dropzone_page(cx),
            Page::ColorSwatchPage => self.color_swatch_page(cx),
            Page::ColorPalettePage => self.color_palette_page(cx),
            Page::ColorInputPage => self.color_input_page(cx),
            Page::ColorPickerPage => self.color_picker_page(cx),
            Page::SettingsSurface => self.settings_surface_page(cx),
            Page::Overlays => self.overlays_page(cx),
        }
    }
}
