//! PlainUI configuration engine: zero-config defaults, optional
//! `plainui.toml` (feature `toml-config`, on by default), and
//! programmatic [`PlainUIConfig`] overrides sharing one schema.
//!
//! Discovery order at initialization (first found wins):
//! 1. explicitly given path ([`PlainUI::init_with_config`])
//! 2. `$PLAINUI_CONFIG`
//! 3. `./plainui.toml` in the working directory
//! 4. `plainui.toml` next to the executable
//! 5. built-in defaults
//!
//! A found-but-invalid file is an error — discovery never silently
//! falls through to another file. The library never creates or
//! modifies config files, never scans directories recursively, and
//! never reads/parses config during rendering: parsing happens only
//! at init or an explicit [`PlainUI::reload`], which parses and
//! validates fully before atomically swapping the live config (a
//! bad reload leaves the working config untouched).
//!
//! Precedence, lowest to highest: built-in defaults → config file →
//! programmatic overrides → scoped config → scoped/explicit theme
//! and per-component builders.

#[cfg(feature = "toml-config")]
pub(crate) mod schema;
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
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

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
    pub button: ButtonDefaults,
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
    pub badge: crate::components::badge::BadgeConfig,
    /// Card defaults.
    pub card: crate::components::card::CardConfig,
    /// Checkbox defaults.
    pub checkbox: crate::components::checkbox::CheckboxConfig,
    /// Switch defaults.
    pub switch: crate::components::switch::SwitchConfig,
    /// Slider defaults.
    pub slider: crate::components::slider::SliderConfig,
    /// Separator defaults.
    pub separator: crate::components::separator::SeparatorConfig,
    /// Progress bar defaults.
    pub progress: crate::components::progress::ProgressBarConfig,
    /// Label defaults.
    pub label: crate::components::label::LabelConfig,
    /// Avatar defaults.
    pub avatar: crate::components::avatar::AvatarConfig,
    /// Spinner defaults.
    pub spinner: crate::components::spinner::SpinnerConfig,
    /// Skeleton defaults.
    pub skeleton: crate::components::skeleton::SkeletonConfig,
    /// Tabs defaults.
    pub tabs: crate::components::tabs::TabsConfig,
    /// Select defaults.
    pub select: crate::components::select::SelectConfig,
    /// Radio defaults (button + group).
    pub radio: crate::components::radio::RadioConfig,
    /// Text input defaults.
    pub input: crate::components::text_input::TextInputConfig,
    /// Collapsible defaults.
    pub collapsible: crate::components::collapsible::CollapsibleConfig,
    /// Accordion defaults.
    pub accordion: crate::components::collapsible::AccordionConfig,
    /// ListBox defaults.
    pub listbox: crate::components::listbox::ListBoxConfig,
    /// Number input defaults.
    pub number_input: crate::components::number_input::NumberInputConfig,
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
    pub popover: crate::components::overlays::PopoverConfig,
    /// Dialog defaults ([components.dialog]).
    pub dialog: crate::components::overlays::DialogConfig,
    /// Drawer defaults ([components.drawer]).
    pub drawer: crate::components::overlays::DrawerConfig,
    /// Dropdown-menu defaults ([components.dropdown_menu]).
    pub menu: crate::components::menus::MenuConfig,
    /// Hover-card defaults ([components.hover_card]).
    pub hover_card: crate::components::overlays::HoverCardConfig,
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

impl PlainUIConfig {
    /// New zero-config configuration (= built-in defaults).
    #[must_use]
    pub fn new() -> PlainUIConfig {
        PlainUIConfig::default()
    }

    /// Whether any token/colour/font/shadow override is present
    /// (the fast path checked on every theme resolution).
    #[must_use]
    pub fn has_overrides(&self) -> bool {
        !self.light_colors.is_empty()
            || !self.dark_colors.is_empty()
            || !self.radius_overrides.is_empty()
            || !self.border_overrides.is_empty()
            || self.spacing_unit.is_some()
            || self.font_family.is_some()
            || self.font_size_base.is_some()
            || self.line_height_multiplier.is_some()
            || self.font_weight_default.is_some()
            || self.shadow_opacity.is_some()
    }

    /// Set the default theme preference.
    #[must_use]
    pub fn theme_default(mut self, preference: ThemeDefault) -> PlainUIConfig {
        self.theme_default = Some(preference);
        self
    }

    /// Override one radius token (logical px).
    #[must_use]
    pub fn radius(mut self, radius: Radius, value_px: f32) -> PlainUIConfig {
        upsert(&mut self.radius_overrides, radius, value_px);
        self
    }

    /// Override one border-width token (logical px).
    #[must_use]
    pub fn border(mut self, width: BorderWidth, value_px: f32) -> PlainUIConfig {
        upsert(&mut self.border_overrides, width, value_px);
        self
    }

    /// Override the spacing unit (logical px per step).
    #[must_use]
    pub fn spacing_unit(mut self, unit: f32) -> PlainUIConfig {
        self.spacing_unit = Some(unit);
        self
    }

    /// Override the font family.
    #[must_use]
    pub fn font_family(mut self, family: impl Into<String>) -> PlainUIConfig {
        self.font_family = Some(family.into());
        self
    }

    /// Override the base font size (logical px).
    #[must_use]
    pub fn font_size(mut self, size_px: f32) -> PlainUIConfig {
        self.font_size_base = Some(size_px);
        self
    }

    /// Override the default font weight.
    #[must_use]
    pub fn font_weight(mut self, weight: crate::tokens::Weight) -> PlainUIConfig {
        self.font_weight_default = Some(weight);
        self
    }

    /// Override the line-height multiplier.
    #[must_use]
    pub fn line_height(mut self, multiplier: f32) -> PlainUIConfig {
        self.line_height_multiplier = Some(multiplier);
        self
    }

    /// Override the shadow opacity multiplier.
    #[must_use]
    pub fn shadow_opacity(mut self, multiplier: f32) -> PlainUIConfig {
        self.shadow_opacity = Some(multiplier);
        self
    }

    /// Override one semantic colour for light themes.
    #[must_use]
    pub fn light_color(mut self, role: SemanticColor, color: Hsla) -> PlainUIConfig {
        upsert(&mut self.light_colors, role, color);
        self
    }

    /// Override one semantic colour for dark themes.
    #[must_use]
    pub fn dark_color(mut self, role: SemanticColor, color: Hsla) -> PlainUIConfig {
        upsert(&mut self.dark_colors, role, color);
        self
    }

    /// Register/replace a named style preset.
    #[must_use]
    pub fn style_preset(mut self, name: impl Into<String>, preset: StylePreset) -> PlainUIConfig {
        upsert(&mut self.styles, name.into(), preset);
        self
    }

    /// Register/replace a named tooltip definition.
    #[must_use]
    pub fn tooltip_preset(
        mut self,
        name: impl Into<String>,
        config: TooltipConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.tooltips, name.into(), config);
        self
    }

    /// Register/replace a named custom theme.
    #[must_use]
    pub fn theme_preset(mut self, name: impl Into<String>, theme: Theme) -> PlainUIConfig {
        upsert(&mut self.themes, name.into(), theme);
        self
    }

    /// Look up a named style preset.
    #[must_use]
    pub fn style_preset_named(&self, name: &str) -> Option<StylePreset> {
        self.styles
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// Register/replace a named headless behaviour preset.
    #[must_use]
    pub fn behavior_preset(
        mut self,
        name: impl Into<String>,
        preset: crate::interaction::BehaviorPreset,
    ) -> PlainUIConfig {
        upsert(&mut self.behavior_presets, name.into(), preset);
        self
    }

    /// Register/replace a named button structural variant.
    #[must_use]
    pub fn button_structure(
        mut self,
        name: impl Into<String>,
        structure: crate::components::button::ButtonStructure,
    ) -> PlainUIConfig {
        upsert(&mut self.button_structures, name.into(), structure);
        self
    }

    /// Look up a named button structural variant.
    #[must_use]
    pub fn button_structure_named(
        &self,
        name: &str,
    ) -> Option<crate::components::button::ButtonStructure> {
        self.button_structures
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named button behavioral variant.
    #[must_use]
    pub fn button_behavior(
        mut self,
        name: impl Into<String>,
        behavior: crate::components::button::ButtonBehavior,
    ) -> PlainUIConfig {
        upsert(&mut self.button_behaviors, name.into(), behavior);
        self
    }

    /// Look up a named button behavioral variant.
    #[must_use]
    pub fn button_behavior_named(
        &self,
        name: &str,
    ) -> Option<crate::components::button::ButtonBehavior> {
        self.button_behaviors
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Look up a named headless behaviour preset.
    #[must_use]
    pub fn behavior_preset_named(&self, name: &str) -> Option<crate::interaction::BehaviorPreset> {
        self.behavior_presets
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Look up a named tooltip definition.
    #[must_use]
    pub fn tooltip_named(&self, name: &str) -> Option<TooltipConfig> {
        self.tooltips
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Look up a named custom theme.
    #[must_use]
    pub fn theme_named(&self, name: &str) -> Option<Theme> {
        self.themes
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// Look up a custom button variant style by name.
    #[must_use]
    pub fn button_variant_named(&self, name: &str) -> Option<Style> {
        self.button_variants
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Look up a generic custom variant style by (component, name).
    #[must_use]
    pub fn custom_variant_named(&self, component: &str, name: &str) -> Option<Style> {
        self.component_variants
            .iter()
            .find(|(c, n, _)| c == component && n == name)
            .map(|(_, _, style)| *style)
    }

    /// Register/replace a named custom shader preset.
    #[must_use]
    pub fn shader_preset(
        mut self,
        name: impl Into<String>,
        config: crate::shaders::ShaderConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.shaders, name.into(), config);
        self
    }

    /// Look up a named custom shader preset.
    #[must_use]
    pub fn shader_named(&self, name: &str) -> Option<crate::shaders::ShaderConfig> {
        self.shaders
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named sampler preset.
    #[must_use]
    pub fn sampler_preset(
        mut self,
        name: impl Into<String>,
        sampler: crate::shaders::SamplerConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.samplers, name.into(), sampler);
        self
    }

    /// Look up a named sampler preset.
    #[must_use]
    pub fn sampler_named(&self, name: &str) -> Option<crate::shaders::SamplerConfig> {
        self.samplers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named shader material preset.
    #[must_use]
    pub fn material_preset(
        mut self,
        name: impl Into<String>,
        material: crate::shaders::ShaderMaterial,
    ) -> PlainUIConfig {
        upsert(&mut self.materials, name.into(), material);
        self
    }

    /// Look up a named shader material preset.
    #[must_use]
    pub fn material_named(&self, name: &str) -> Option<crate::shaders::ShaderMaterial> {
        self.materials
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// Register/replace a named layout preset.
    #[must_use]
    pub fn layout_preset(
        mut self,
        name: impl Into<String>,
        config: crate::layout::LayoutConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.layouts, name.into(), config);
        self
    }

    /// Look up a named layout preset.
    #[must_use]
    pub fn layout_named(&self, name: &str) -> Option<crate::layout::LayoutConfig> {
        self.layouts
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named grid preset.
    #[must_use]
    pub fn grid_preset(
        mut self,
        name: impl Into<String>,
        config: crate::layout::GridConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.grids, name.into(), config);
        self
    }

    /// Look up a named grid preset.
    #[must_use]
    pub fn grid_named(&self, name: &str) -> Option<crate::layout::GridConfig> {
        self.grids
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// Register/replace a named popover preset.
    #[must_use]
    pub fn popover_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::overlays::PopoverConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.popovers, name.into(), config);
        self
    }

    /// Look up a named popover preset.
    #[must_use]
    pub fn popover_named(&self, name: &str) -> Option<crate::components::overlays::PopoverConfig> {
        self.popovers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// The `[components.popover] preset` name, if set.
    #[must_use]
    pub fn popover_preset_name(&self) -> Option<&str> {
        self.popover_preset.as_deref()
    }

    /// Register/replace a named dialog preset.
    #[must_use]
    pub fn dialog_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::overlays::DialogConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.dialogs, name.into(), config);
        self
    }

    /// Look up a named dialog preset.
    #[must_use]
    pub fn dialog_named(&self, name: &str) -> Option<crate::components::overlays::DialogConfig> {
        self.dialogs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// The `[components.dialog] preset` name, if set.
    #[must_use]
    pub fn dialog_preset_name(&self) -> Option<&str> {
        self.dialog_preset.as_deref()
    }

    /// Register/replace a named drawer preset.
    #[must_use]
    pub fn drawer_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::overlays::DrawerConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.drawers, name.into(), config);
        self
    }

    /// Look up a named drawer preset.
    #[must_use]
    pub fn drawer_named(&self, name: &str) -> Option<crate::components::overlays::DrawerConfig> {
        self.drawers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// The `[components.drawer] preset` name, if set.
    #[must_use]
    pub fn drawer_preset_name(&self) -> Option<&str> {
        self.drawer_preset.as_deref()
    }

    /// Register/replace a named hover-card preset.
    #[must_use]
    pub fn hover_card_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::overlays::HoverCardConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.hover_cards, name.into(), config);
        self
    }

    /// Look up a named hover-card preset.
    #[must_use]
    pub fn hover_card_named(
        &self,
        name: &str,
    ) -> Option<crate::components::overlays::HoverCardConfig> {
        self.hover_cards
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// The `[components.hover_card] preset` name, if set.
    #[must_use]
    pub fn hover_card_preset_name(&self) -> Option<&str> {
        self.hover_card_preset.as_deref()
    }

    /// Register/replace a named menu preset.
    #[must_use]
    pub fn menu_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::menus::MenuConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.menus, name.into(), config);
        self
    }

    /// Look up a named menu preset.
    #[must_use]
    pub fn menu_named(&self, name: &str) -> Option<crate::components::menus::MenuConfig> {
        self.menus.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }

    /// The `[components.dropdown_menu] preset` name, if set.
    #[must_use]
    pub fn menu_preset_name(&self) -> Option<&str> {
        self.menu_preset.as_deref()
    }

    /// Register/replace a named select preset.
    #[must_use]
    pub fn select_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::select::SelectConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.selects, name.into(), config);
        self
    }

    /// Popover defaults (merged over built-ins at construction).
    #[must_use]
    pub fn popover_defaults(
        mut self,
        config: crate::components::overlays::PopoverConfig,
    ) -> PlainUIConfig {
        self.popover = self.popover.merged(config);
        self
    }

    /// Dialog defaults (merged over built-ins at construction).
    #[must_use]
    pub fn dialog_defaults(
        mut self,
        config: crate::components::overlays::DialogConfig,
    ) -> PlainUIConfig {
        self.dialog = self.dialog.merged(config);
        self
    }

    /// Drawer defaults (merged over built-ins at construction).
    #[must_use]
    pub fn drawer_defaults(
        mut self,
        config: crate::components::overlays::DrawerConfig,
    ) -> PlainUIConfig {
        self.drawer = self.drawer.merged(config);
        self
    }

    /// Dropdown-menu defaults (merged over built-ins at construction).
    #[must_use]
    pub fn menu_defaults(mut self, config: crate::components::menus::MenuConfig) -> PlainUIConfig {
        self.menu = self.menu.merged(config);
        self
    }

    /// Hover-card defaults (merged over built-ins at construction).
    #[must_use]
    pub fn hover_card_defaults(
        mut self,
        config: crate::components::overlays::HoverCardConfig,
    ) -> PlainUIConfig {
        self.hover_card = self.hover_card.merged(config);
        self
    }

    /// Global default icon pack for `Icon::semantic(..)` icons.
    #[must_use]
    pub fn icons(mut self, pack: crate::icons::IconPack) -> PlainUIConfig {
        self.icon_pack = Some(pack);
        self
    }

    /// Semantic icon override (wins over the pack mapping).
    #[must_use]
    pub fn icon_semantic(
        mut self,
        role: crate::icons::SemanticIcon,
        source: impl Into<crate::icons::IconSource>,
    ) -> PlainUIConfig {
        let source = source.into();
        match self.icon_semantic.iter_mut().find(|(r, _)| *r == role) {
            Some(existing) => existing.1 = source,
            None => self.icon_semantic.push((role, source)),
        }
        self
    }

    /// Default size/stroke applied to semantic icons that don't
    /// set their own.
    #[must_use]
    pub fn icon_defaults(mut self, size: Option<f32>, stroke: Option<f32>) -> PlainUIConfig {
        self.icon_default_size = size;
        self.icon_default_stroke = stroke;
        self
    }

    /// Look up a named select preset.
    #[must_use]
    pub fn select_named(&self, name: &str) -> Option<crate::components::select::SelectConfig> {
        self.selects
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// The `[components.select] preset` name, if set.
    #[must_use]
    pub fn select_preset_name(&self) -> Option<&str> {
        self.select_preset.as_deref()
    }

    /// Set global motion defaults (whole-struct override).
    #[must_use]
    pub fn motion(mut self, motion: crate::motion::MotionConfig) -> PlainUIConfig {
        self.motion = motion;
        self
    }

    /// Register/replace a named easing curve.
    #[must_use]
    pub fn easing_preset(
        mut self,
        name: impl Into<String>,
        easing: crate::motion::Easing,
    ) -> PlainUIConfig {
        upsert(&mut self.easings, name.into(), easing);
        self
    }

    /// Look up a named easing curve (built-in names also resolve
    /// through [`crate::motion::Easing::from_name`]).
    #[must_use]
    pub fn easing_named(&self, name: &str) -> Option<crate::motion::Easing> {
        self.easings
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
            .or_else(|| crate::motion::Easing::from_name(name))
    }

    /// Register/replace a named transition.
    #[must_use]
    pub fn transition_preset(
        mut self,
        name: impl Into<String>,
        transition: crate::motion::Transition,
    ) -> PlainUIConfig {
        upsert(&mut self.transitions, name.into(), transition);
        self
    }

    /// Look up a named transition.
    #[must_use]
    pub fn transition_named(&self, name: &str) -> Option<crate::motion::Transition> {
        self.transitions
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named spring.
    #[must_use]
    pub fn spring_preset(
        mut self,
        name: impl Into<String>,
        spring: crate::motion::SpringConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.springs, name.into(), spring);
        self
    }

    /// Look up a named spring (built-in preset names also resolve).
    #[must_use]
    pub fn spring_named(&self, name: &str) -> Option<crate::motion::SpringConfig> {
        self.springs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
            .or_else(|| match name.trim().to_lowercase().as_str() {
                "gentle" => Some(crate::motion::SpringConfig::GENTLE),
                "smooth" => Some(crate::motion::SpringConfig::SMOOTH),
                "responsive" => Some(crate::motion::SpringConfig::RESPONSIVE),
                "bouncy" => Some(crate::motion::SpringConfig::BOUNCY),
                "stiff" => Some(crate::motion::SpringConfig::STIFF),
                "slow" => Some(crate::motion::SpringConfig::SLOW),
                _ => None,
            })
    }

    /// Register/replace a named animation.
    #[must_use]
    pub fn animation_preset(
        mut self,
        name: impl Into<String>,
        animation: crate::motion::AnimationConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.animations, name.into(), animation);
        self
    }

    /// Look up a named animation.
    #[must_use]
    pub fn animation_named(&self, name: &str) -> Option<crate::motion::AnimationConfig> {
        self.animations
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named stagger definition.
    #[must_use]
    pub fn stagger_preset(
        mut self,
        name: impl Into<String>,
        stagger: crate::motion::StaggerConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.staggers, name.into(), stagger);
        self
    }

    /// Look up a named stagger definition.
    #[must_use]
    pub fn stagger_named(&self, name: &str) -> Option<crate::motion::StaggerConfig> {
        self.staggers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named gradient.
    #[must_use]
    pub fn gradient_preset(
        mut self,
        name: impl Into<String>,
        gradient: crate::effects::GradientConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.gradients, name.into(), gradient);
        self
    }

    /// Look up a named gradient.
    #[must_use]
    pub fn gradient_named(&self, name: &str) -> Option<crate::effects::GradientConfig> {
        self.gradients
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named effect stack.
    #[must_use]
    pub fn effect_preset(
        mut self,
        name: impl Into<String>,
        effect: crate::effects::EffectConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.effects, name.into(), effect);
        self
    }

    /// Look up a named effect stack.
    #[must_use]
    pub fn effect_named(&self, name: &str) -> Option<crate::effects::EffectConfig> {
        self.effects
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named transform.
    #[must_use]
    pub fn transform_preset(
        mut self,
        name: impl Into<String>,
        transform: crate::effects::TransformConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.transforms, name.into(), transform);
        self
    }

    /// Look up a named transform.
    #[must_use]
    pub fn transform_named(&self, name: &str) -> Option<crate::effects::TransformConfig> {
        self.transforms
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named colour filter (stored data;
    /// filters are not rendered — see `EffectCapabilities`).
    #[must_use]
    pub fn filter_preset(
        mut self,
        name: impl Into<String>,
        filter: crate::effects::ColorFilterConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.filters, name.into(), filter);
        self
    }

    /// Look up a named colour filter.
    #[must_use]
    pub fn filter_named(&self, name: &str) -> Option<crate::effects::ColorFilterConfig> {
        self.filters
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named advanced gradient.
    #[must_use]
    pub fn advanced_gradient_preset(
        mut self,
        name: impl Into<String>,
        gradient: crate::effects::AdvancedGradientConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.advanced_gradients, name.into(), gradient);
        self
    }

    /// Look up a named advanced gradient.
    #[must_use]
    pub fn advanced_gradient_named(
        &self,
        name: &str,
    ) -> Option<crate::effects::AdvancedGradientConfig> {
        self.advanced_gradients
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named glass configuration.
    #[must_use]
    pub fn glass_preset(
        mut self,
        name: impl Into<String>,
        glass: crate::effects::GlassConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.glasses, name.into(), glass);
        self
    }

    /// Look up a named glass configuration.
    #[must_use]
    pub fn glass_named(&self, name: &str) -> Option<crate::effects::GlassConfig> {
        self.glasses
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named glass-engine material.
    #[must_use]
    pub fn glass_material_preset(
        mut self,
        name: impl Into<String>,
        material: crate::glass::GlassMaterial,
    ) -> PlainUIConfig {
        upsert(&mut self.glass_materials, name.into(), material);
        self
    }

    /// Register/replace a named command override.
    #[must_use]
    pub fn command_preset(
        mut self,
        name: impl Into<String>,
        command: crate::command::CommandOverride,
    ) -> PlainUIConfig {
        upsert(&mut self.commands, name.into(), command);
        self
    }

    /// Look up a named command override by command id.
    #[must_use]
    pub fn command_named(&self, id: &str) -> Option<crate::command::CommandOverride> {
        self.commands
            .iter()
            .find(|(n, _)| n == id)
            .map(|(_, v)| v.clone())
    }

    /// Look up a named glass-engine material.
    #[must_use]
    pub fn glass_material_named(&self, name: &str) -> Option<crate::glass::GlassMaterial> {
        self.glass_materials
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Set rendering engine limits (whole-struct override).
    #[must_use]
    pub fn rendering(mut self, rendering: crate::rendering::RenderingConfig) -> PlainUIConfig {
        self.rendering = rendering;
        self
    }

    /// Register/replace a named typography preset.
    #[must_use]
    pub fn typography_preset(
        mut self,
        name: impl Into<String>,
        preset: TypographyPreset,
    ) -> PlainUIConfig {
        upsert(&mut self.typographies, name.into(), preset);
        self
    }

    /// Look up a named typography preset.
    #[must_use]
    pub fn typography_named(&self, name: &str) -> Option<TypographyPreset> {
        self.typographies
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// Register/replace a named shadow preset.
    #[must_use]
    pub fn shadow_preset(mut self, name: impl Into<String>, preset: ShadowPreset) -> PlainUIConfig {
        upsert(&mut self.shadows, name.into(), preset);
        self
    }

    /// Look up a named shadow preset.
    #[must_use]
    pub fn shadow_named(&self, name: &str) -> Option<ShadowPreset> {
        self.shadows
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named colour palette.
    #[must_use]
    pub fn palette_preset(
        mut self,
        name: impl Into<String>,
        preset: PalettePreset,
    ) -> PlainUIConfig {
        upsert(&mut self.palettes, name.into(), preset);
        self
    }

    /// Look up a named colour palette.
    #[must_use]
    pub fn palette_named(&self, name: &str) -> Option<PalettePreset> {
        self.palettes
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// Register/replace a named container-query condition.
    #[must_use]
    pub fn container_query_preset(
        mut self,
        name: impl Into<String>,
        condition: crate::responsive::ContainerCondition,
    ) -> PlainUIConfig {
        upsert(&mut self.container_queries, name.into(), condition);
        self
    }

    /// Look up a named container-query condition.
    #[must_use]
    pub fn container_query_named(
        &self,
        name: &str,
    ) -> Option<crate::responsive::ContainerCondition> {
        self.container_queries
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Register/replace a named icon configuration.
    #[must_use]
    pub fn icon_preset(
        mut self,
        name: impl Into<String>,
        config: crate::icons::IconConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.icons, name.into(), config);
        self
    }

    /// Look up a named icon configuration.
    #[must_use]
    pub fn icon_config_named(&self, name: &str) -> Option<crate::icons::IconConfig> {
        self.icons.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
    }

    /// Register/replace a named responsive condition.
    #[must_use]
    pub fn responsive_preset(
        mut self,
        name: impl Into<String>,
        condition: crate::responsive::ResponsiveCondition,
    ) -> PlainUIConfig {
        upsert(&mut self.responsive_conditions, name.into(), condition);
        self
    }

    /// Look up a named responsive condition.
    #[must_use]
    pub fn responsive_named(&self, name: &str) -> Option<crate::responsive::ResponsiveCondition> {
        self.responsive_conditions
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Look up a custom badge variant style by name.
    #[must_use]
    pub fn badge_variant_named(&self, name: &str) -> Option<Style> {
        self.badge_variants
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Look up a custom tabs variant style by name.
    #[must_use]
    pub fn tabs_variant_named(&self, name: &str) -> Option<Style> {
        self.tabs_variants
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| *v)
    }

    /// Breakpoint width by name (config override or built-in default).
    #[must_use]
    pub fn breakpoint_width(&self, name: &str) -> Option<f32> {
        if let Some((_, value)) = self.breakpoints.iter().find(|(n, _)| n == name) {
            return Some(*value);
        }
        default_breakpoint(name)
    }

    /// Merge programmatic overrides over this config, field by field:
    /// set scalar fields in `overrides` win; vec entries replace by
    /// key or append.
    #[must_use]
    pub fn merge_overrides(mut self, overrides: PlainUIConfig) -> PlainUIConfig {
        if overrides.theme_default.is_some() {
            self.theme_default = overrides.theme_default;
        }
        merge_vec(&mut self.light_colors, overrides.light_colors);
        merge_vec(&mut self.dark_colors, overrides.dark_colors);
        merge_vec(&mut self.radius_overrides, overrides.radius_overrides);
        merge_vec(&mut self.border_overrides, overrides.border_overrides);
        merge_vec(&mut self.styles, overrides.styles);
        merge_vec(&mut self.behavior_presets, overrides.behavior_presets);
        merge_vec(&mut self.samplers, overrides.samplers);
        merge_vec(&mut self.materials, overrides.materials);
        merge_vec(&mut self.button_structures, overrides.button_structures);
        merge_vec(&mut self.button_behaviors, overrides.button_behaviors);
        merge_vec(&mut self.tooltips, overrides.tooltips);
        merge_vec(&mut self.themes, overrides.themes);
        merge_vec(&mut self.button_variants, overrides.button_variants);
        merge_vec(&mut self.breakpoints, overrides.breakpoints);
        merge_vec(&mut self.layouts, overrides.layouts);
        for (component, name, style) in overrides.component_variants {
            if let Some(existing) = self
                .component_variants
                .iter_mut()
                .find(|(c, n, _)| *c == component && *n == name)
            {
                existing.2 = style;
            } else {
                self.component_variants.push((component, name, style));
            }
        }
        merge_vec(&mut self.grids, overrides.grids);
        merge_vec(&mut self.popovers, overrides.popovers);
        merge_vec(&mut self.dialogs, overrides.dialogs);
        merge_vec(&mut self.drawers, overrides.drawers);
        merge_vec(&mut self.hover_cards, overrides.hover_cards);
        if overrides.popover_preset.is_some() {
            self.popover_preset = overrides.popover_preset;
        }
        if overrides.dialog_preset.is_some() {
            self.dialog_preset = overrides.dialog_preset;
        }
        if overrides.drawer_preset.is_some() {
            self.drawer_preset = overrides.drawer_preset;
        }
        if overrides.hover_card_preset.is_some() {
            self.hover_card_preset = overrides.hover_card_preset;
        }
        merge_vec(&mut self.menus, overrides.menus);
        if overrides.menu_preset.is_some() {
            self.menu_preset = overrides.menu_preset;
        }
        merge_vec(&mut self.selects, overrides.selects);
        if overrides.select_preset.is_some() {
            self.select_preset = overrides.select_preset;
        }
        if overrides.popover != crate::components::overlays::PopoverConfig::new() {
            self.popover = self.popover.merged(overrides.popover);
        }
        if overrides.dialog != crate::components::overlays::DialogConfig::new() {
            self.dialog = self.dialog.merged(overrides.dialog);
        }
        if overrides.drawer != crate::components::overlays::DrawerConfig::new() {
            self.drawer = self.drawer.merged(overrides.drawer);
        }
        if overrides.menu != crate::components::menus::MenuConfig::new() {
            self.menu = self.menu.merged(overrides.menu);
        }
        if overrides.hover_card != crate::components::overlays::HoverCardConfig::new() {
            self.hover_card = self.hover_card.merged(overrides.hover_card);
        }
        if overrides.icon_pack.is_some() {
            self.icon_pack = overrides.icon_pack;
        }
        for (role, source) in overrides.icon_semantic {
            match self.icon_semantic.iter_mut().find(|(r, _)| *r == role) {
                Some(existing) => existing.1 = source,
                None => self.icon_semantic.push((role, source)),
            }
        }
        if overrides.icon_default_size.is_some() {
            self.icon_default_size = overrides.icon_default_size;
        }
        if overrides.icon_default_stroke.is_some() {
            self.icon_default_stroke = overrides.icon_default_stroke;
        }
        if overrides.motion != crate::motion::MotionConfig::default() {
            self.motion = overrides.motion;
        }
        merge_vec(&mut self.easings, overrides.easings);
        merge_vec(&mut self.transitions, overrides.transitions);
        merge_vec(&mut self.springs, overrides.springs);
        merge_vec(&mut self.animations, overrides.animations);
        merge_vec(&mut self.staggers, overrides.staggers);
        merge_vec(&mut self.gradients, overrides.gradients);
        merge_vec(&mut self.effects, overrides.effects);
        merge_vec(&mut self.transforms, overrides.transforms);
        merge_vec(&mut self.filters, overrides.filters);
        merge_vec(&mut self.advanced_gradients, overrides.advanced_gradients);
        merge_vec(&mut self.glasses, overrides.glasses);
        merge_vec(&mut self.glass_materials, overrides.glass_materials);
        merge_vec(&mut self.commands, overrides.commands);
        if overrides.rendering != crate::rendering::RenderingConfig::default() {
            self.rendering = overrides.rendering;
        }
        if overrides.accessibility != crate::accessibility::AccessibilityConfig::new() {
            self.accessibility = overrides.accessibility;
        }
        if overrides.focus != crate::focus::FocusConfig::new() {
            self.focus = overrides.focus;
        }
        if overrides.notifications != crate::components::toast::NotificationDefaults::default() {
            self.notifications = overrides.notifications;
        }
        if overrides.overlay_defaults != crate::overlay::OverlayDefaults::default() {
            self.overlay_defaults = overrides.overlay_defaults;
        }
        if overrides.spacing_unit.is_some() {
            self.spacing_unit = overrides.spacing_unit;
        }
        if overrides.font_family.is_some() {
            self.font_family = overrides.font_family;
        }
        if overrides.font_size_base.is_some() {
            self.font_size_base = overrides.font_size_base;
        }
        if overrides.line_height_multiplier.is_some() {
            self.line_height_multiplier = overrides.line_height_multiplier;
        }
        if overrides.font_weight_default.is_some() {
            self.font_weight_default = overrides.font_weight_default;
        }
        if overrides.shadow_opacity.is_some() {
            self.shadow_opacity = overrides.shadow_opacity;
        }
        let tooltip = &overrides.tooltip;
        if tooltip.placement.is_some() {
            self.tooltip.placement = tooltip.placement;
        }
        if tooltip.gap.is_some() {
            self.tooltip.gap = tooltip.gap;
        }
        if tooltip.padding.is_some() {
            self.tooltip.padding = tooltip.padding;
        }
        if tooltip.hover_delay_ms.is_some() {
            self.tooltip.hover_delay_ms = tooltip.hover_delay_ms;
        }
        if tooltip.hide_delay_ms.is_some() {
            self.tooltip.hide_delay_ms = tooltip.hide_delay_ms;
        }
        if tooltip.auto_flip.is_some() {
            self.tooltip.auto_flip = tooltip.auto_flip;
        }
        if tooltip.auto_shift.is_some() {
            self.tooltip.auto_shift = tooltip.auto_shift;
        }
        let scrollbar = &overrides.scrollbar;
        if scrollbar.width.is_some() {
            self.scrollbar.width = scrollbar.width;
        }
        if scrollbar.style.is_some() {
            self.scrollbar.style = scrollbar.style;
        }
        if scrollbar.visibility.is_some() {
            self.scrollbar.visibility = scrollbar.visibility;
        }
        if scrollbar.snap_interval.is_some() {
            self.scrollbar.snap_interval = scrollbar.snap_interval;
        }
        if scrollbar.snap_align.is_some() {
            self.scrollbar.snap_align = scrollbar.snap_align;
        }
        if scrollbar.smooth_scroll.is_some() {
            self.scrollbar.smooth_scroll = scrollbar.smooth_scroll;
        }
        if scrollbar.scroll_duration_ms.is_some() {
            self.scrollbar.scroll_duration_ms = scrollbar.scroll_duration_ms;
        }
        if scrollbar.scroll_padding_top.is_some() {
            self.scrollbar.scroll_padding_top = scrollbar.scroll_padding_top;
        }
        if scrollbar.scroll_padding_right.is_some() {
            self.scrollbar.scroll_padding_right = scrollbar.scroll_padding_right;
        }
        if scrollbar.scroll_padding_bottom.is_some() {
            self.scrollbar.scroll_padding_bottom = scrollbar.scroll_padding_bottom;
        }
        if scrollbar.scroll_padding_left.is_some() {
            self.scrollbar.scroll_padding_left = scrollbar.scroll_padding_left;
        }
        if scrollbar.overscroll_x.is_some() {
            self.scrollbar.overscroll_x = scrollbar.overscroll_x;
        }
        if scrollbar.overscroll_y.is_some() {
            self.scrollbar.overscroll_y = scrollbar.overscroll_y;
        }
        let button = &overrides.button;
        if button.variant.is_some() {
            self.button.variant.clone_from(&button.variant);
        }
        if button.size.is_some() {
            self.button.size.clone_from(&button.size);
        }
        if button.radius.is_some() {
            self.button.radius = button.radius;
        }
        if button.motion.is_some() {
            self.button.motion.clone_from(&button.motion);
        }
        if button.effect.is_some() {
            self.button.effect.clone_from(&button.effect);
        }
        merge_vec(&mut self.typographies, overrides.typographies);
        merge_vec(&mut self.shadows, overrides.shadows);
        merge_vec(&mut self.palettes, overrides.palettes);
        merge_vec(&mut self.container_queries, overrides.container_queries);
        merge_vec(&mut self.icons, overrides.icons);
        merge_vec(
            &mut self.responsive_conditions,
            overrides.responsive_conditions,
        );
        merge_vec(&mut self.badge_variants, overrides.badge_variants);
        merge_vec(&mut self.shaders, overrides.shaders);
        merge_vec(&mut self.tabs_variants, overrides.tabs_variants);
        self.badge = merge_component_config(self.badge, overrides.badge);
        self.card = merge_component_config(self.card, overrides.card);
        self.checkbox = merge_component_config(self.checkbox, overrides.checkbox);
        self.switch = merge_component_config(self.switch, overrides.switch);
        self.slider = merge_component_config(self.slider, overrides.slider);
        self.separator = merge_component_config(self.separator, overrides.separator);
        self.progress = merge_component_config(self.progress, overrides.progress);
        self.label = merge_component_config(self.label, overrides.label);
        self.avatar = merge_component_config(self.avatar, overrides.avatar);
        self.spinner = merge_component_config(self.spinner, overrides.spinner);
        self.skeleton = merge_component_config(self.skeleton, overrides.skeleton);
        self.tabs = merge_component_config(self.tabs, overrides.tabs);
        self.select = merge_component_config(self.select, overrides.select);
        self.radio = merge_component_config(self.radio, overrides.radio);
        self.input = merge_component_config(self.input, overrides.input);
        self.collapsible = merge_component_config(self.collapsible, overrides.collapsible);
        self.accordion = merge_component_config(self.accordion, overrides.accordion);
        self.listbox = merge_component_config(self.listbox, overrides.listbox);
        self.number_input = merge_component_config(self.number_input, overrides.number_input);
        self
    }
}

fn upsert<K: PartialEq, V>(vec: &mut Vec<(K, V)>, key: K, value: V) {
    if let Some(existing) = vec.iter_mut().find(|(k, _)| *k == key) {
        existing.1 = value;
    } else {
        vec.push((key, value));
    }
}

/// Merge two component configs of the same type field-wise via
/// their `merge_overrides`-style per-type helper trait object shim:
/// implemented per config type below through macro-like explicit
/// functions generated by `merge_component_config_for!` invocations
/// in each component module is overkill — instead each config type
/// provides `merged(other)` used here.
fn merge_component_config<C>(base: C, overrides: C) -> C
where
    C: ComponentConfigMerge,
{
    base.merged(overrides)
}

/// Field-wise merge contract for component config structs.
pub trait ComponentConfigMerge: Sized {
    /// Merge `other` over `self` (set fields in `other` win).
    fn merged(self, other: Self) -> Self;
}

fn merge_vec<K: PartialEq + Clone, V: Clone>(base: &mut Vec<(K, V)>, overrides: Vec<(K, V)>) {
    for (key, value) in overrides {
        upsert(base, key, value);
    }
}

/// Built-in breakpoint widths (logical px) when not overridden.
#[must_use]
pub fn default_breakpoint(name: &str) -> Option<f32> {
    Some(match name {
        "sm" => 640.0,
        "md" => 768.0,
        "lg" => 1024.0,
        "xl" => 1280.0,
        "2xl" => 1536.0,
        _ => return None,
    })
}

thread_local! {
    static CURRENT_CONFIG: RefCell<Rc<PlainUIConfig>> =
        RefCell::new(Rc::new(PlainUIConfig::default()));
    static CONFIG_SCOPES: RefCell<Vec<Rc<PlainUIConfig>>> = RefCell::new(Vec::new());
}

/// The live configuration (scoped override if inside a scope, else
/// the process configuration). Cheap: an `Rc` clone.
#[must_use]
pub fn current() -> Rc<PlainUIConfig> {
    CONFIG_SCOPES.with(|scopes| {
        if let Some(top) = scopes.borrow().last() {
            return top.clone();
        }
        CURRENT_CONFIG.with(|current| current.borrow().clone())
    })
}

/// RAII guard for a scoped configuration (panic-safe pop on drop).
pub(crate) struct ScopedConfigGuard;

impl ScopedConfigGuard {
    /// Push `config` onto the scope stack.
    pub(crate) fn new(config: &Rc<PlainUIConfig>) -> ScopedConfigGuard {
        CONFIG_SCOPES.with(|scopes| scopes.borrow_mut().push(config.clone()));
        ScopedConfigGuard
    }
}

impl Drop for ScopedConfigGuard {
    fn drop(&mut self) {
        CONFIG_SCOPES.with(|scopes| {
            scopes.borrow_mut().pop();
        });
    }
}

/// Run `f` with `config` as the active scoped configuration.
pub(crate) fn with_scoped_config<R>(config: &Rc<PlainUIConfig>, f: impl FnOnce() -> R) -> R {
    let _guard = ScopedConfigGuard::new(config);
    f()
}

fn set_current(config: PlainUIConfig) {
    CURRENT_CONFIG.with(|current| {
        *current.borrow_mut() = Rc::new(config);
    });
}

/// Apply this config's token/colour/font/shadow overrides to a
/// resolved theme. Called on every theme resolution; fast-path
/// returns immediately when nothing is overridden.
pub(crate) fn apply_config_overrides(theme: &mut Theme) {
    let config = current();
    if !config.has_overrides() {
        return;
    }
    let colors = match theme.mode {
        ThemeMode::Light => &config.light_colors,
        ThemeMode::Dark => &config.dark_colors,
    };
    for (role, color) in colors {
        theme.colors.set(*role, *color);
    }
    for (radius, value) in &config.radius_overrides {
        match radius {
            Radius::None => theme.tokens.radius_none = *value,
            Radius::Xs => theme.tokens.radius_xs = *value,
            Radius::Sm => theme.tokens.radius_sm = *value,
            Radius::Md => theme.tokens.radius_md = *value,
            Radius::Lg => theme.tokens.radius_lg = *value,
            Radius::Xl => theme.tokens.radius_xl = *value,
            Radius::TwoXl => theme.tokens.radius_2xl = *value,
            Radius::Full => {}
        }
    }
    for (width, value) in &config.border_overrides {
        match width {
            BorderWidth::None => theme.tokens.border_none = *value,
            BorderWidth::Hairline => theme.tokens.border_hairline = *value,
            BorderWidth::Thin => theme.tokens.border_thin = *value,
            BorderWidth::Medium => theme.tokens.border_medium = *value,
            BorderWidth::Thick => theme.tokens.border_thick = *value,
        }
    }
    if let Some(unit) = config.spacing_unit {
        theme.tokens.spacing_unit = unit;
    }
    if let Some(family) = &config.font_family {
        theme.tokens.typography.font_family = Some(family.clone().into());
    }
    if let Some(size) = config.font_size_base {
        theme.tokens.typography.size_base = size;
    }
    if let Some(multiplier) = config.line_height_multiplier {
        theme.tokens.typography.line_height_normal = theme.tokens.typography.size_base * multiplier;
    }
    if let Some(multiplier) = config.shadow_opacity {
        theme.colors.shadow.a = (theme.colors.shadow.a * multiplier).clamp(0.0, 1.0);
    }
}

/// Namespace for initialization entry points.
pub struct PlainUI;

impl PlainUI {
    /// Initialize with auto-discovery (see module docs): explicit
    /// env/cwd/executable-adjacent `plainui.toml` if present, else
    /// built-in defaults. Call once at application startup.
    ///
    /// `theme.default = "system"` cannot be applied before a window
    /// exists; for that preference call
    /// `set_global_theme(Theme::system(window))` from your root view
    /// (or use light/dark here).
    pub fn init(cx: &mut gpui::App) -> Result<(), ConfigError> {
        let _ = cx;
        PlainUI::builder().init()
    }

    /// Initialize from an explicit config file path (must exist).
    pub fn init_with_config(
        path: impl AsRef<std::path::Path>,
        cx: &mut gpui::App,
    ) -> Result<(), ConfigError> {
        let _ = cx;
        let config = load_config_file(path.as_ref())?;
        apply_config(config);
        Ok(())
    }

    /// Start a customized initialization.
    #[must_use]
    pub fn builder() -> PlainUIBuilder {
        PlainUIBuilder {
            auto_discover: true,
            path: None,
            overrides: None,
        }
    }

    /// Re-run discovery and atomically swap the live config.
    /// The new config is fully parsed and validated first; on error
    /// the current config stays in effect.
    pub fn reload(cx: &mut gpui::App) -> Result<(), ConfigError> {
        let _ = cx;
        let config = discover_config()?;
        apply_config(config);
        Ok(())
    }

    /// Reload from an explicit path (atomically, see [`PlainUI::reload`]).
    pub fn reload_with_config(
        path: impl AsRef<std::path::Path>,
        cx: &mut gpui::App,
    ) -> Result<(), ConfigError> {
        let _ = cx;
        let config = load_config_file(path.as_ref())?;
        apply_config(config);
        Ok(())
    }

    /// The live configuration.
    #[must_use]
    pub fn config() -> Rc<PlainUIConfig> {
        current()
    }
}

fn apply_config(config: PlainUIConfig) {
    crate::rendering::set_rendering_config(config.rendering);
    match config.theme_default {
        Some(ThemeDefault::Light) => crate::theme::set_global_theme(Theme::light()),
        Some(ThemeDefault::Dark) => crate::theme::set_global_theme(Theme::dark()),
        _ => {}
    }
    set_current(config);
}

/// Customizable initialization.
pub struct PlainUIBuilder {
    auto_discover: bool,
    path: Option<PathBuf>,
    overrides: Option<PlainUIConfig>,
}

impl PlainUIBuilder {
    /// Enable/disable automatic discovery (default enabled).
    /// With discovery off and no explicit path, built-in defaults
    /// (plus any programmatic overrides) are used.
    #[must_use]
    pub fn auto_discover(mut self, enabled: bool) -> PlainUIBuilder {
        self.auto_discover = enabled;
        self
    }

    /// Explicit config file (takes precedence over discovery).
    #[must_use]
    pub fn config_path(mut self, path: impl Into<PathBuf>) -> PlainUIBuilder {
        self.path = Some(path.into());
        self
    }

    /// Programmatic overrides merged over the discovered config.
    #[must_use]
    pub fn overrides(mut self, config: PlainUIConfig) -> PlainUIBuilder {
        self.overrides = Some(config);
        self
    }

    /// Initialize the library.
    pub fn init(self) -> Result<(), ConfigError> {
        let mut config = if let Some(path) = &self.path {
            load_config_file(path)?
        } else if self.auto_discover {
            discover_config()?
        } else {
            PlainUIConfig::default()
        };
        if let Some(overrides) = self.overrides {
            config = config.merge_overrides(overrides);
        }
        apply_config(config);
        Ok(())
    }
}

#[cfg(feature = "toml-config")]
fn load_config_file(path: &std::path::Path) -> Result<PlainUIConfig, ConfigError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| ConfigError::Io(format!("{}: {e}", path.display())))?;
    from_toml_str(&text)
}

#[cfg(not(feature = "toml-config"))]
fn load_config_file(_path: &std::path::Path) -> Result<PlainUIConfig, ConfigError> {
    Err(ConfigError::FeatureDisabled)
}

#[cfg(feature = "toml-config")]
fn discover_config() -> Result<PlainUIConfig, ConfigError> {
    if let Ok(env_path) = std::env::var("PLAINUI_CONFIG") {
        let path = PathBuf::from(env_path);
        if !path.exists() {
            return Err(ConfigError::NotFound(path));
        }
        return load_config_file(&path);
    }
    let cwd_path = PathBuf::from("plainui.toml");
    if cwd_path.exists() {
        return load_config_file(&cwd_path);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let exe_path = dir.join("plainui.toml");
            if exe_path.exists() {
                return load_config_file(&exe_path);
            }
        }
    }
    Ok(PlainUIConfig::default())
}

#[cfg(not(feature = "toml-config"))]
fn discover_config() -> Result<PlainUIConfig, ConfigError> {
    Ok(PlainUIConfig::default())
}

/// Parse a config from TOML text (schema v1). Used at init/reload
/// only — never during rendering.
pub fn from_toml_str(_input: &str) -> Result<PlainUIConfig, ConfigError> {
    #[cfg(feature = "toml-config")]
    {
        crate::config_schema::from_toml_str(_input)
    }
    #[cfg(not(feature = "toml-config"))]
    {
        Err(ConfigError::FeatureDisabled)
    }
}

/// Parse a colour from `#RRGGBB` / `#RRGGBBAA` (or a semantic role
/// name when `role_names` is set by the schema mapping).
#[cfg(feature = "toml-config")]
pub(crate) fn parse_hex_color(raw: &str) -> Option<Hsla> {
    crate::colors::parse_hex(raw).map(Into::into)
}

/// Validate and map a placement name (`auto`, `top-start`, …).
#[cfg(feature = "toml-config")]
pub(crate) fn parse_placement_name(raw: &str) -> Option<Option<OverlayPlacement>> {
    let normalized = raw.trim().to_lowercase().replace('_', "-");
    if normalized == "auto" {
        return Some(None);
    }
    let placement = match normalized.as_str() {
        "top" => OverlayPlacement::Top,
        "top-start" => OverlayPlacement::TopStart,
        "top-end" => OverlayPlacement::TopEnd,
        "bottom" => OverlayPlacement::Bottom,
        "bottom-start" => OverlayPlacement::BottomStart,
        "bottom-end" => OverlayPlacement::BottomEnd,
        "left" => OverlayPlacement::Left,
        "left-start" => OverlayPlacement::LeftStart,
        "left-end" => OverlayPlacement::LeftEnd,
        "right" => OverlayPlacement::Right,
        "right-start" => OverlayPlacement::RightStart,
        "right-end" => OverlayPlacement::RightEnd,
        _ => return None,
    };
    Some(Some(placement))
}

/// Radius token by config name.
#[cfg(feature = "toml-config")]
pub(crate) fn radius_from_name(raw: &str) -> Option<Radius> {
    Some(match raw.trim().to_lowercase().as_str() {
        "none" => Radius::None,
        "xs" => Radius::Xs,
        "sm" => Radius::Sm,
        "md" => Radius::Md,
        "lg" => Radius::Lg,
        "xl" => Radius::Xl,
        "2xl" => Radius::TwoXl,
        "full" => Radius::Full,
        _ => return None,
    })
}

/// Border width token by config name.
#[cfg(feature = "toml-config")]
pub(crate) fn border_from_name(raw: &str) -> Option<BorderWidth> {
    Some(match raw.trim().to_lowercase().as_str() {
        "none" => BorderWidth::None,
        "hairline" => BorderWidth::Hairline,
        "thin" => BorderWidth::Thin,
        "medium" => BorderWidth::Medium,
        "thick" => BorderWidth::Thick,
        _ => return None,
    })
}

/// Shadow level by config name.
#[cfg(feature = "toml-config")]
pub(crate) fn shadow_from_name(raw: &str) -> Option<crate::tokens::ShadowLevel> {
    use crate::tokens::ShadowLevel;
    Some(match raw.trim().to_lowercase().as_str() {
        "none" => ShadowLevel::None,
        "xs" => ShadowLevel::Xs,
        "sm" => ShadowLevel::Sm,
        "md" => ShadowLevel::Md,
        "lg" => ShadowLevel::Lg,
        "xl" => ShadowLevel::Xl,
        "2xl" => ShadowLevel::TwoXl,
        _ => return None,
    })
}
