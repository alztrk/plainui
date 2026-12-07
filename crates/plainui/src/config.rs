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

use crate::components::scrollbar::{ScrollbarStyle, ScrollbarVisibility};
use crate::components::tooltip::TooltipConfig;
use crate::overlay::OverlayPlacement;
use crate::semantic::SemanticColor;
use crate::style::Style;
use crate::theme::{Theme, ThemeMode};
use crate::tokens::{BorderWidth, Radius, ShadowLevel};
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
}

/// A named reusable style bundle: base style plus conditional
/// sub-styles (from `[styles.<name>]` and its `.hover`/`.focus`/
/// `.active`/`.disabled` subtables in TOML).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
}

impl StylePreset {
    /// New empty preset.
    pub const fn new() -> StylePreset {
        StylePreset {
            style: Style::new(),
            hover: Style::new(),
            focus: Style::new(),
            active: Style::new(),
            disabled: Style::new(),
        }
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
    /// Named custom tabs variants.
    pub tabs_variants: Vec<(String, Style)>,
    /// Named layout presets ([layouts.<name>]).
    pub layouts: Vec<(String, crate::layout::LayoutConfig)>,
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
        self.styles.iter().find(|(n, _)| n == name).map(|(_, v)| *v)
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
        merge_vec(&mut self.tooltips, overrides.tooltips);
        merge_vec(&mut self.themes, overrides.themes);
        merge_vec(&mut self.button_variants, overrides.button_variants);
        merge_vec(&mut self.breakpoints, overrides.breakpoints);
        merge_vec(&mut self.layouts, overrides.layouts);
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
pub(crate) fn parse_hex_color(raw: &str) -> Option<Hsla> {
    crate::colors::parse_hex(raw).map(Into::into)
}

/// Validate and map a placement name (`auto`, `top-start`, …).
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
pub(crate) fn shadow_from_name(raw: &str) -> Option<ShadowLevel> {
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
