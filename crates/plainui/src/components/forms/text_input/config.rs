//! config (split from `text_input.rs`; see the parent module docs).

use crate::style::StyleProps;
use crate::tokens::TextSize;

/// Reusable text input configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TextInputConfig {
    /// Placeholder text.
    pub placeholder: Option<&'static str>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Read-only state.
    pub readonly: Option<bool>,
    /// Password masking.
    pub password: Option<bool>,
    /// Font size token.
    pub font_size: Option<TextSize>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl TextInputConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> TextInputConfig {
        TextInputConfig {
            placeholder: None,
            disabled: None,
            readonly: None,
            password: None,
            font_size: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set placeholder.
    #[must_use]
    pub const fn placeholder(mut self, value: &'static str) -> TextInputConfig {
        self.placeholder = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> TextInputConfig {
        self.disabled = Some(value);
        self
    }

    /// Set readonly.
    #[must_use]
    pub const fn readonly(mut self, value: bool) -> TextInputConfig {
        self.readonly = Some(value);
        self
    }

    /// Set password.
    #[must_use]
    pub const fn password(mut self, value: bool) -> TextInputConfig {
        self.password = Some(value);
        self
    }

    /// Set font_size.
    #[must_use]
    pub const fn font_size(mut self, value: TextSize) -> TextInputConfig {
        self.font_size = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TextInputConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TextInputConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TextInputConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> TextInputConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> TextInputConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> TextInputConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}
