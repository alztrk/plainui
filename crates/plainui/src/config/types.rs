//! types (split from `mod.rs`; see the parent module docs).

use crate::components::scrollbar::{
    OverscrollBehavior, ScrollSnapAlign, ScrollbarStyle, ScrollbarVisibility,
};
use crate::components::tooltip::TooltipConfig;
use crate::overlay::OverlayPlacement;
use crate::semantic::SemanticColor;
use crate::style::Style;
use crate::theme::{Theme, ThemeMode};
use crate::tokens::{BorderWidth, Radius};
use gpui::Hsla;
use std::path::PathBuf;

/// Configuration error with a human-readable, actionable message.
#[derive(Debug, Clone, PartialEq)]
pub enum ConfigError {
    /// File could not be read.
    Io(String),
    /// Explicitly requested file does not exist.
    NotFound(PathBuf),
    /// TOML syntax problem (with line context).
    Parse(String),
    /// Schema/validation problem.
    Validation(String),
    /// TOML support compiled out (`toml-config` feature disabled).
    FeatureDisabled,
}

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConfigError::Io(message) => write!(f, "config io error: {message}"),
            ConfigError::NotFound(path) => {
                write!(f, "config file not found: {}", path.display())
            }
            ConfigError::Parse(message) => write!(f, "config parse error: {message}"),
            ConfigError::Validation(message) => {
                write!(f, "config validation error: {message}")
            }
            ConfigError::FeatureDisabled => write!(
                f,
                "TOML configuration is disabled (build with the `toml-config` feature)"
            ),
        }
    }
}

impl std::error::Error for ConfigError {}

/// Default-theme preference from config.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ThemeDefault {
    /// Follow the OS appearance (resolved per window by the app via
    /// `Theme::system(window)`; plain config cannot apply it before
    /// a window exists).
    System,
    /// Built-in light theme.
    #[default]
    Light,
    /// Built-in dark theme.
    Dark,
}

/// Tooltip behaviour defaults from config. `None` fields keep the
/// component-construction defaults (see `TooltipConfig`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TooltipDefaults {
    /// Preferred placement (`None` in the config file means Auto).
    pub placement: Option<OverlayPlacement>,
    /// Gap in logical px.
    pub gap: Option<f32>,
    /// Viewport padding in logical px.
    pub padding: Option<f32>,
    /// Show delay in milliseconds.
    pub hover_delay_ms: Option<u64>,
    /// Hide delay in milliseconds.
    pub hide_delay_ms: Option<u64>,
    /// Side flipping.
    pub auto_flip: Option<bool>,
    /// Cross-axis viewport clamping.
    pub auto_shift: Option<bool>,
}

/// Scrollbar behaviour defaults from config.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollbarDefaults {
    /// Scrollbar thickness in logical px.
    pub width: Option<f32>,
    /// Presentation style.
    pub style: Option<ScrollbarStyle>,
    /// Visibility behaviour.
    pub visibility: Option<ScrollbarVisibility>,
    /// Scroll-snap interval (logical px).
    pub snap_interval: Option<f32>,
    /// Scroll-snap anchor.
    pub snap_align: Option<ScrollSnapAlign>,
    /// Smooth programmatic scrolling.
    pub smooth_scroll: Option<bool>,
    /// Smooth-scroll duration (milliseconds).
    pub scroll_duration_ms: Option<u64>,
    /// Scrollport inset top (logical px).
    pub scroll_padding_top: Option<f32>,
    /// Scrollport inset right (logical px).
    pub scroll_padding_right: Option<f32>,
    /// Scrollport inset bottom (logical px).
    pub scroll_padding_bottom: Option<f32>,
    /// Scrollport inset left (logical px).
    pub scroll_padding_left: Option<f32>,
    /// Horizontal overscroll policy.
    pub overscroll_x: Option<OverscrollBehavior>,
    /// Vertical overscroll policy.
    pub overscroll_y: Option<OverscrollBehavior>,
}

/// Button component defaults from config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ButtonDefaults {
    /// Variant name (built-in or a `[variants.button.*]` custom name).
    pub variant: Option<String>,
    /// Size name (`xs|sm|md|lg|xl`).
    pub size: Option<String>,
    /// Radius token name.
    pub radius: Option<Radius>,
    /// Named animation preset applied on mount
    /// (`[animations.<name>]`; resolved at construction).
    pub motion: Option<String>,
    /// Named effect preset applied to the button surface
    /// (`[effects.<name>]`; resolved at construction).
    pub effect: Option<String>,
}

/// A named reusable style bundle: base style plus conditional
/// sub-styles (from `[styles.<name>]` and its `.hover`/`.focus`/
/// `.active`/`.disabled` subtables in TOML), plus typed
/// scope conditions parsed from `[styles.<name>.conditions.*]`
/// tables (peer/structural/state conditions applied through
/// `StyleScope::preset`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StylePreset {
    /// Base style.
    pub style: Style,
    /// Hover style.
    pub hover: Style,
    /// Focus style.
    pub focus: Style,
    /// Active style.
    pub active: Style,
    /// Disabled style.
    pub disabled: Style,
    /// Typed conditional styles (later rules win per field
    /// when applied through a `StyleScope`).
    pub conditions: Vec<(crate::responsive::ScopeCondition, Style)>,
}

impl StylePreset {
    /// New empty preset.
    #[must_use]
    pub fn new() -> StylePreset {
        StylePreset {
            style: Style::new(),
            hover: Style::new(),
            focus: Style::new(),
            active: Style::new(),
            disabled: Style::new(),
            conditions: Vec::new(),
        }
    }

    /// Append a typed conditional style.
    #[must_use]
    pub fn condition(
        mut self,
        condition: crate::responsive::ScopeCondition,
        style: Style,
    ) -> StylePreset {
        self.conditions.push((condition, style));
        self
    }

    /// Base style.
    #[must_use]
    pub const fn style(mut self, style: Style) -> StylePreset {
        self.style = style;
        self
    }

    /// Hover style.
    #[must_use]
    pub const fn hover(mut self, style: Style) -> StylePreset {
        self.hover = style;
        self
    }

    /// Focus style.
    #[must_use]
    pub const fn focus(mut self, style: Style) -> StylePreset {
        self.focus = style;
        self
    }

    /// Active style.
    #[must_use]
    pub const fn active(mut self, style: Style) -> StylePreset {
        self.active = style;
        self
    }

    /// Disabled style.
    #[must_use]
    pub const fn disabled(mut self, style: Style) -> StylePreset {
        self.disabled = style;
        self
    }
}

/// Named typography preset (static data).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TypographyPreset {
    /// Font family name.
    pub font_family: Option<String>,
    /// Font size (logical px).
    pub font_size: Option<f32>,
    /// Line-height multiplier (× font size).
    pub line_height: Option<f32>,
}

/// Named shadow preset (static data).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ShadowPreset {
    /// Shadow level.
    pub level: Option<crate::tokens::ShadowLevel>,
    /// Opacity multiplier for the shadow colour.
    pub opacity: Option<f32>,
}

/// Named colour palette: semantic overrides per polarity.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PalettePreset {
    /// Light-theme role overrides.
    pub light: Vec<(SemanticColor, Hsla)>,
    /// Dark-theme role overrides.
    pub dark: Vec<(SemanticColor, Hsla)>,
}

/// Apply a [`PalettePreset`] to a theme (by the theme's polarity).
pub fn apply_palette(theme: &mut Theme, preset: &PalettePreset) {
    let overrides = match theme.mode {
        ThemeMode::Light => &preset.light,
        ThemeMode::Dark => &preset.dark,
    };
    for (role, color) in overrides {
        theme.colors.set(*role, *color);
    }
}

/// The whole PlainUI configuration. Zero-config: `PlainUIConfig::default()`
/// is a fully working configuration; set only what you need.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlainUIConfig {
    /// Default theme preference.
    pub theme_default: Option<ThemeDefault>,
    /// Policy governing automatic OS high-contrast adaptation over manual
    /// themes (`[theme] high_contrast_policy` or
    /// `[accessibility] high_contrast_policy`).
    pub high_contrast_policy: Option<crate::theme::HighContrastThemePolicy>,
    /// Semantic colour overrides for light themes.
    pub light_colors: Vec<(SemanticColor, Hsla)>,
    /// Semantic colour overrides for dark themes.
    pub dark_colors: Vec<(SemanticColor, Hsla)>,
    /// Radius token overrides.
    pub radius_overrides: Vec<(Radius, f32)>,
    /// Border-width token overrides.
    pub border_overrides: Vec<(BorderWidth, f32)>,
    /// Spacing unit override (logical px per step).
    pub spacing_unit: Option<f32>,
    /// Font family override.
    pub font_family: Option<String>,
    /// Base font-size override (logical px).
    pub font_size_base: Option<f32>,
    /// Line-height multiplier override (× base font size).
    pub line_height_multiplier: Option<f32>,
    /// Default font weight for components built without an explicit
    /// weight (currently applied by Label and text inputs at
    /// construction time).
    pub font_weight_default: Option<crate::tokens::Weight>,
    /// Shadow opacity multiplier.
    pub shadow_opacity: Option<f32>,
    /// Tooltip defaults.
    pub tooltip: TooltipDefaults,
    /// Scrollbar defaults.
    pub scrollbar: ScrollbarDefaults,
    /// Button defaults.
    pub button: Box<ButtonDefaults>,
    /// Named style presets.
    pub styles: Vec<(String, StylePreset)>,
    /// Named headless behaviour presets.
    pub behavior_presets: Vec<(String, crate::interaction::BehaviorPreset)>,
    /// Named button structural variants.
    pub button_structures: Vec<(String, crate::components::button::ButtonStructure)>,
    /// Named button behavioral variants.
    pub button_behaviors: Vec<(String, crate::components::button::ButtonBehavior)>,
    /// Named tooltip definitions.
    pub tooltips: Vec<(String, TooltipConfig)>,
    /// Named custom themes.
    pub themes: Vec<(String, Theme)>,
    /// Named custom button variants (style payloads).
    pub button_variants: Vec<(String, Style)>,
    /// Breakpoint width overrides (logical px by name).
    pub breakpoints: Vec<(String, f32)>,
    /// Per-component defaults (applied at construction where the
    /// component has no explicit constructor value for the field).
    pub badge: Box<crate::components::badge::BadgeConfig>,
    /// Card defaults.
    pub card: Box<crate::components::card::CardConfig>,
    /// Checkbox defaults.
    pub checkbox: Box<crate::components::checkbox::CheckboxConfig>,
    /// Switch defaults.
    pub switch: Box<crate::components::switch::SwitchConfig>,
    /// Slider defaults.
    pub slider: Box<crate::components::slider::SliderConfig>,
    /// Separator defaults.
    pub separator: Box<crate::components::separator::SeparatorConfig>,
    /// Progress bar defaults.
    pub progress: Box<crate::components::progress::ProgressBarConfig>,
    /// Label defaults.
    pub label: Box<crate::components::label::LabelConfig>,
    /// Avatar defaults.
    pub avatar: Box<crate::components::avatar::AvatarConfig>,
    /// Spinner defaults.
    pub spinner: Box<crate::components::spinner::SpinnerConfig>,
    /// Skeleton defaults.
    pub skeleton: Box<crate::components::skeleton::SkeletonConfig>,
    /// Tabs defaults.
    pub tabs: Box<crate::components::tabs::TabsConfig>,
    /// Select defaults.
    pub select: Box<crate::components::select::SelectConfig>,
    /// Radio defaults (button + group).
    pub radio: Box<crate::components::radio::RadioConfig>,
    /// Text input defaults.
    pub input: Box<crate::components::text_input::TextInputConfig>,
    /// Collapsible defaults.
    pub collapsible: Box<crate::components::collapsible::CollapsibleConfig>,
    /// Accordion defaults.
    pub accordion: Box<crate::components::collapsible::AccordionConfig>,
    /// ListBox defaults.
    pub listbox: Box<crate::components::listbox::ListBoxConfig>,
    /// Number input defaults.
    pub number_input: Box<crate::components::number_input::NumberInputConfig>,
    /// Alert defaults ([components.alert]).
    pub alert: Box<crate::components::alert::AlertConfig>,
    /// Banner defaults ([components.banner]; shares `AlertConfig`).
    pub banner: Box<crate::components::alert::AlertConfig>,
    /// Aspect-ratio defaults ([components.aspect_ratio]).
    pub aspect_ratio: Box<crate::components::aspect_ratio::AspectRatioConfig>,
    /// Avatar-group defaults ([components.avatar_group]).
    pub avatar_group: Box<crate::components::avatar_group::AvatarGroupConfig>,
    /// Chip defaults ([components.chip]).
    pub chip: Box<crate::components::chip::ChipConfig>,
    /// Empty-state defaults ([components.empty_state]).
    pub empty_state: Box<crate::components::empty_state::EmptyStateConfig>,
    /// Image defaults ([components.image]).
    pub image: Box<crate::components::image::ImageConfig>,
    /// Kbd defaults ([components.kbd]).
    pub kbd: Box<crate::components::kbd::KbdConfig>,
    /// Rating defaults ([components.rating]).
    pub rating: Box<crate::components::rating::RatingConfig>,
    /// Timeline defaults ([components.timeline]).
    pub timeline: Box<crate::components::timeline::TimelineConfig>,
    /// Typography defaults ([components.typography]).
    pub typography: Box<crate::components::typography::TypographyConfig>,
    /// Carousel defaults ([components.carousel]).
    pub carousel: Box<crate::components::carousel::CarouselConfig>,
    /// Breadcrumb defaults ([components.breadcrumb]).
    pub breadcrumb: Box<crate::components::breadcrumb::BreadcrumbConfig>,
    /// Pagination defaults ([components.pagination]).
    pub pagination: Box<crate::components::pagination::PaginationConfig>,
    /// Stepper defaults ([components.stepper]).
    pub stepper: Box<crate::components::stepper::StepperConfig>,
    /// Navigation-menu defaults ([components.navigation_menu]).
    pub navigation_menu: Box<crate::components::navigation_menu::NavigationMenuConfig>,
    /// Password-input defaults ([components.password_input]).
    pub password_input: Box<crate::components::forms::password_input::PasswordInputConfig>,
    /// Masked-input defaults ([components.masked_input]).
    pub masked_input: Box<crate::components::forms::masked_input::MaskedInputConfig>,
    /// Sidebar defaults ([components.sidebar]).
    pub sidebar: Box<crate::components::sidebar::SidebarConfig>,
    /// Toolbar defaults ([components.toolbar]).
    pub toolbar: Box<crate::components::toolbar::ToolbarConfig>,
    /// Status-bar defaults ([components.status_bar]).
    pub status_bar: Box<crate::components::status_bar::StatusBarConfig>,
    /// Title-bar defaults ([components.title_bar]).
    pub title_bar: Box<crate::components::title_bar::TitleBarConfig>,
    /// Split-panel defaults ([components.split_panel]).
    pub split_panel: Box<crate::components::split_panel::SplitPanelConfig>,
    /// Multi-split-panel defaults ([components.multi_split_panel]).
    pub multi_split_panel: Box<crate::components::multi_split_panel::MultiSplitPanelConfig>,
    /// Resizable-panel defaults ([components.resizable_panel]).
    pub resizable_panel: Box<crate::components::resizable_panel::ResizablePanelConfig>,
    /// Dockable-panel defaults ([components.dockable_panel]).
    pub dockable_panel: Box<crate::components::dockable_panel::DockablePanelConfig>,
    /// Sheet defaults ([components.sheet]).
    pub sheet: Box<crate::components::overlays::SheetConfig>,
    /// Combobox defaults ([components.combobox]).
    pub combobox: Box<crate::components::forms::combobox::ComboboxConfig>,
    /// Multi-select defaults ([components.multi_select]).
    pub multi_select: Box<crate::components::forms::multi_select::MultiSelectConfig>,
    /// Autocomplete defaults ([components.autocomplete]).
    pub autocomplete: Box<crate::components::forms::autocomplete::AutocompleteConfig>,
    /// Toggle-group defaults ([components.toggle_group]).
    pub toggle_group: Box<crate::components::button::ToggleGroupConfig>,
    /// Segmented-control defaults ([components.segmented_control]).
    pub segmented_control: Box<crate::components::button::SegmentedControlConfig>,
    /// Input-group defaults ([components.input_group]).
    pub input_group: Box<crate::components::forms::input_group::InputGroupConfig>,
    /// OTP-input defaults ([components.otp_input]).
    pub otp_input: Box<crate::components::forms::otp_input::OTPInputConfig>,
    /// Range-slider defaults ([components.range_slider]).
    pub range_slider: Box<crate::components::forms::range_slider::RangeSliderConfig>,
    /// Calendar defaults ([components.calendar]).
    pub calendar: Box<crate::components::forms::date_time::CalendarConfig>,
    /// Date-picker defaults ([components.date_picker]).
    pub date_picker: Box<crate::components::forms::date_time::DatePickerConfig>,
    /// Time-picker defaults ([components.time_picker]).
    pub time_picker: Box<crate::components::forms::date_time::TimePickerConfig>,
    /// Date-range-picker defaults ([components.date_range_picker]).
    pub date_range_picker: Box<crate::components::forms::date_time::DateRangePickerConfig>,
    /// Command-palette defaults ([components.command_palette]).
    pub command_palette:
        Box<crate::components::overlay_components::command_palette::CommandPaletteConfig>,
    /// List-view defaults ([components.list_view]).
    pub list_view: Box<crate::components::data::listview::ListViewConfig>,
    /// Table defaults ([components.table]).
    pub table: Box<crate::components::data::table::TableConfig>,
    /// Data-table defaults ([components.data_table]).
    pub data_table: Box<crate::components::data::datatable::DataTableConfig>,
    /// Tree-view defaults ([components.tree_view]).
    pub tree_view: Box<crate::components::data::treeview::TreeViewConfig>,
    /// Tree-grid defaults ([components.tree_grid]).
    pub tree_grid: Box<crate::components::data::treeview::TreeGridConfig>,
    /// Property-grid defaults ([components.property_grid]).
    pub property_grid: Box<crate::components::data::propertygrid::PropertyGridConfig>,
    /// File-explorer defaults ([components.file_explorer]).
    pub file_explorer: Box<crate::components::data::fileexplorer::FileExplorerConfig>,
    /// Kanban defaults ([components.kanban]).
    pub kanban: Box<crate::components::data::kanban::KanbanConfig>,
    /// Data-grid defaults ([components.data_grid]).
    pub data_grid: Box<crate::components::data::datagrid::DataGridConfig>,
    /// Split-button defaults ([components.split_button]).
    pub split_button: Box<crate::components::button::SplitButtonConfig>,
    /// Button-group defaults ([components.button_group]).
    pub button_group: Box<crate::components::button::ButtonGroupConfig>,
    /// Selectable-text defaults ([components.selectable_text]).
    pub selectable_text: Box<crate::components::forms::selectable_text::SelectableTextConfig>,
    /// Named typography presets.
    pub typographies: Vec<(String, TypographyPreset)>,
    /// Named shadow presets.
    pub shadows: Vec<(String, ShadowPreset)>,
    /// Named colour palettes (light/dark semantic overrides).
    pub palettes: Vec<(String, PalettePreset)>,
    /// Named container-query conditions.
    pub container_queries: Vec<(String, crate::responsive::ContainerCondition)>,
    /// Named icon configurations.
    pub icons: Vec<(String, crate::icons::IconConfig)>,
    /// Named responsive conditions.
    pub responsive_conditions: Vec<(String, crate::responsive::ResponsiveCondition)>,
    /// Named custom badge variants.
    pub badge_variants: Vec<(String, Style)>,
    /// Named custom shaders.
    pub shaders: Vec<(String, crate::shaders::ShaderConfig)>,
    /// Named sampler presets.
    pub samplers: Vec<(String, crate::shaders::SamplerConfig)>,
    /// Named shader material presets.
    pub materials: Vec<(String, crate::shaders::ShaderMaterial)>,
    /// Named custom tabs variants.
    pub tabs_variants: Vec<(String, Style)>,
    /// Named layout presets ([layouts.<name>]).
    pub layouts: Vec<(String, crate::layout::LayoutConfig)>,
    /// Generic custom-variant styles by (component, name)
    /// (`[variants.<component>.<name>]` for components without a
    /// dedicated registry field).
    pub component_variants: Vec<(String, String, Style)>,
    /// Named grid presets ([grids.<name>]).
    pub grids: Vec<(String, crate::layout::GridConfig)>,
    /// Named popover presets ([popovers.<name>]).
    pub popovers: Vec<(String, crate::components::overlays::PopoverConfig)>,
    /// Named dialog presets ([dialogs.<name>]).
    pub dialogs: Vec<(String, crate::components::overlays::DialogConfig)>,
    /// Named drawer presets ([drawers.<name>]).
    pub drawers: Vec<(String, crate::components::overlays::DrawerConfig)>,
    /// Named hover-card presets ([hover_cards.<name>]).
    pub hover_cards: Vec<(String, crate::components::overlays::HoverCardConfig)>,
    /// Default popover preset name (`[components.popover] preset`).
    pub popover_preset: Option<String>,
    /// Default dialog preset name (`[components.dialog] preset`).
    pub dialog_preset: Option<String>,
    /// Default drawer preset name (`[components.drawer] preset`).
    pub drawer_preset: Option<String>,
    /// Default hover-card preset name (`[components.hover_card] preset`).
    pub hover_card_preset: Option<String>,
    /// Named menu presets ([menus.<name>]).
    pub menus: Vec<(String, crate::components::menus::MenuConfig)>,
    /// Default menu preset name (`[components.dropdown_menu] preset`).
    pub menu_preset: Option<String>,
    /// Named select presets ([selects.<name>]).
    pub selects: Vec<(String, crate::components::select::SelectConfig)>,
    /// Default select preset name (`[components.select] preset`).
    pub select_preset: Option<String>,
    /// Popover defaults ([components.popover]).
    pub popover: Box<crate::components::overlays::PopoverConfig>,
    /// Dialog defaults ([components.dialog]).
    pub dialog: Box<crate::components::overlays::DialogConfig>,
    /// Drawer defaults ([components.drawer]).
    pub drawer: Box<crate::components::overlays::DrawerConfig>,
    /// Dropdown-menu defaults ([components.dropdown_menu]).
    pub menu: Box<crate::components::menus::MenuConfig>,
    /// Hover-card defaults ([components.hover_card]).
    pub hover_card: Box<crate::components::overlays::HoverCardConfig>,
    /// Global default icon pack for semantic icons ([icons] pack).
    pub icon_pack: Option<crate::icons::IconPack>,
    /// Semantic icon overrides ([icons.semantic]).
    pub icon_semantic: Vec<(crate::icons::SemanticIcon, crate::icons::IconSource)>,
    /// Default icon size for semantic icons ([icons] size).
    pub icon_default_size: Option<f32>,
    /// Default stroke width for semantic icons ([icons] stroke).
    pub icon_default_stroke: Option<f32>,
    /// Global motion defaults ([motion]).
    pub motion: crate::motion::MotionConfig,
    /// Named easing curves ([easings.<name>]).
    pub easings: Vec<(String, crate::motion::Easing)>,
    /// Named transitions ([transitions.<name>]).
    pub transitions: Vec<(String, crate::motion::Transition)>,
    /// Named springs ([springs.<name>]).
    pub springs: Vec<(String, crate::motion::SpringConfig)>,
    /// Named animations ([animations.<name>]).
    pub animations: Vec<(String, crate::motion::AnimationConfig)>,
    /// Named stagger definitions ([stagger.<name>]).
    pub staggers: Vec<(String, crate::motion::StaggerConfig)>,
    /// Named gradients ([gradients.<name>]).
    pub gradients: Vec<(String, crate::effects::GradientConfig)>,
    /// Named effect stacks ([effects.<name>]).
    pub effects: Vec<(String, crate::effects::EffectConfig)>,
    /// Named transforms ([transforms.<name>]).
    pub transforms: Vec<(String, crate::effects::TransformConfig)>,
    /// Named colour filters ([filters.<name>]; stored data —
    /// see `EffectCapabilities`, filters are not rendered).
    pub filters: Vec<(String, crate::effects::ColorFilterConfig)>,
    /// Named advanced gradients (programmatic presets; TOML uses
    /// [gradients.*] for two-stop linear — advanced shapes are
    /// code-first, see EFFECTS.md).
    pub advanced_gradients: Vec<(String, crate::effects::AdvancedGradientConfig)>,
    /// Named glass configurations (programmatic presets).
    pub glasses: Vec<(String, crate::effects::GlassConfig)>,
    /// Named glass-engine materials ([glass.<name>]).
    pub glass_materials: Vec<(String, crate::glass::GlassMaterial)>,
    /// Named command metadata overrides ([commands.<id>];
    /// handlers stay in code — see `crate::command`).
    pub commands: Vec<(String, crate::command::CommandOverride)>,
    /// Rendering engine limits ([rendering]).
    pub rendering: crate::rendering::RenderingConfig,
    /// Accessibility defaults ([accessibility]).
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Focus behaviour defaults ([focus]).
    pub focus: crate::focus::FocusConfig,
    /// Notification defaults ([notifications]).
    pub notifications: crate::components::toast::NotificationDefaults,
    /// Global overlay defaults ([overlays] / [overlays.defaults]).
    pub overlay_defaults: crate::overlay::OverlayDefaults,
}
