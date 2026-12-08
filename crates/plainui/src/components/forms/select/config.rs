//! config (split from `select.rs`; see the parent module docs).

use crate::components::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

use super::builder::*;
use super::render::*;
use super::*;

/// Reusable select configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
/// Controlled select dropdown.
pub struct SelectConfig {
    /// Placeholder text.
    pub placeholder: Option<&'static str>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Static tooltip definition.
    pub tooltip: Option<crate::components::tooltip::TooltipConfig>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<crate::effects::EffectConfig>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
    /// Popup placement/collision configuration.
    pub overlay: crate::overlay::OverlayConfig,
    /// Popup dismissal behaviour.
    pub dismiss: crate::overlay::DismissConfig,
}

impl SelectConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> SelectConfig {
        SelectConfig {
            placeholder: None,
            disabled: None,
            tooltip: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            overlay: crate::overlay::OverlayConfig::new()
                .preferred(crate::overlay::OverlayPlacement::BottomStart)
                .gap_px(4.0),
            dismiss: crate::overlay::DismissConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set placeholder.
    #[must_use]
    pub const fn placeholder(mut self, value: &'static str) -> SelectConfig {
        self.placeholder = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> SelectConfig {
        self.disabled = Some(value);
        self
    }

    /// Set tooltip.
    #[must_use]
    pub const fn tooltip(
        mut self,
        value: crate::components::tooltip::TooltipConfig,
    ) -> SelectConfig {
        self.tooltip = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> SelectConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> SelectConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> SelectConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub const fn effect(mut self, effect: crate::effects::EffectConfig) -> SelectConfig {
        self.effect = Some(effect);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> SelectConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> SelectConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(effect);
        }
        self
    }

    /// Popup placement/collision configuration.
    #[must_use]
    pub const fn overlay(mut self, overlay: crate::overlay::OverlayConfig) -> SelectConfig {
        self.overlay = overlay;
        self
    }

    /// Preferred popup placement.
    #[must_use]
    pub const fn placement(mut self, placement: crate::overlay::OverlayPlacement) -> SelectConfig {
        self.overlay = self.overlay.preferred(placement);
        self
    }

    /// Popup dismissal behaviour.
    #[must_use]
    pub const fn dismiss(mut self, dismiss: crate::overlay::DismissConfig) -> SelectConfig {
        self.dismiss = dismiss;
        self
    }
}
