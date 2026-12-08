//! presets_motion_effects (split from `mod.rs`; see the parent module docs).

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
use super::presets_misc::*;
use super::presets_overlay::*;
use super::scoped::*;
use super::types::*;
use super::*;

impl PlainUIConfig {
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
}
