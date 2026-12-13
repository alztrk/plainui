//! presets_core (split from `mod.rs`; see the parent module docs).

use crate::components::tooltip::TooltipConfig;
use crate::semantic::SemanticColor;
use crate::style::Style;
use crate::theme::Theme;
use crate::tokens::{BorderWidth, Radius};
use gpui::Hsla;

use super::merge::*;
use super::types::*;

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

    /// Set the high-contrast theme override policy.
    #[must_use]
    pub const fn high_contrast_policy(
        mut self,
        policy: crate::theme::HighContrastThemePolicy,
    ) -> PlainUIConfig {
        self.high_contrast_policy = Some(policy);
        self
    }

    /// Effective high-contrast theme policy (defaults to
    /// [`HighContrastThemePolicy::AdaptAllThemes`](crate::theme::HighContrastThemePolicy::AdaptAllThemes)).
    #[must_use]
    pub fn effective_high_contrast_policy(&self) -> crate::theme::HighContrastThemePolicy {
        self.high_contrast_policy.unwrap_or_default()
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
}
