//! presets_misc (split from `mod.rs`; see the parent module docs).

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

use super::init::*;
use super::merge::*;
use super::name_parsing::*;
use super::presets_core::*;
use super::presets_motion_effects::*;
use super::presets_overlay::*;
use super::scoped::*;
use super::types::*;
use super::*;

impl PlainUIConfig {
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
}
