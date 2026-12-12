//! Typography: a thin token-preset text component.
//!
//! No `Typography` component existed before (`TypographyTokens` /
//! `TypographyConfig` / `TypographyPreset` are token/style/config
//! types, not components; `Label` already covers ad-hoc
//! size/weight text). This component adds the named presets —
//! display / heading / title / body / caption — mapped onto theme
//! tokens, with per-instance size/weight/colour overrides.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};
use gpui::{AnyElement, ElementId, IntoElement, ParentElement, div};

/// Named typography preset (token size/weight/leading bundle).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TypographyVariant {
    /// Largest display text (`3xl`, bold, tight).
    Display,
    /// Section heading (`xl`, semibold, snug).
    Heading,
    /// Card/panel title (`lg`, semibold, snug).
    Title,
    /// Default body text (`base`, normal, normal).
    #[default]
    Body,
    /// Small muted caption (`xs`, normal, snug, muted foreground).
    Caption,
}

impl TypographyVariant {
    fn preset(self) -> (TextSize, Weight, LineHeight, SemanticColor) {
        match self {
            TypographyVariant::Display => (
                TextSize::ThreeXl,
                Weight::Bold,
                LineHeight::Tight,
                SemanticColor::Foreground,
            ),
            TypographyVariant::Heading => (
                TextSize::Xl,
                Weight::SemiBold,
                LineHeight::Snug,
                SemanticColor::Foreground,
            ),
            TypographyVariant::Title => (
                TextSize::Lg,
                Weight::SemiBold,
                LineHeight::Snug,
                SemanticColor::Foreground,
            ),
            TypographyVariant::Body => (
                TextSize::Base,
                Weight::Normal,
                LineHeight::Normal,
                SemanticColor::Foreground,
            ),
            TypographyVariant::Caption => (
                TextSize::Xs,
                Weight::Normal,
                LineHeight::Snug,
                SemanticColor::MutedForeground,
            ),
        }
    }

    const fn role(self) -> crate::accessibility::SemanticRole {
        match self {
            TypographyVariant::Display | TypographyVariant::Heading => {
                crate::accessibility::SemanticRole::Heading
            }
            _ => crate::accessibility::SemanticRole::StaticText,
        }
    }
}

/// Reusable typography configuration (static data only). Apply with
/// `.config(..)`: only set fields are applied, later builders
/// override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TypographyConfig {
    /// Preset variant.
    pub variant: Option<TypographyVariant>,
    /// Size override.
    pub size: Option<TextSize>,
    /// Weight override.
    pub weight: Option<Weight>,
    /// Colour role override.
    pub color: Option<SemanticColor>,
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
}

impl TypographyConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> TypographyConfig {
        TypographyConfig {
            variant: None,
            size: None,
            weight: None,
            color: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set variant.
    #[must_use]
    pub const fn variant(mut self, value: TypographyVariant) -> TypographyConfig {
        self.variant = Some(value);
        self
    }

    /// Set size.
    #[must_use]
    pub const fn size(mut self, value: TextSize) -> TypographyConfig {
        self.size = Some(value);
        self
    }

    /// Set weight.
    #[must_use]
    pub const fn weight(mut self, value: Weight) -> TypographyConfig {
        self.weight = Some(value);
        self
    }

    /// Set color.
    #[must_use]
    pub const fn color(mut self, value: SemanticColor) -> TypographyConfig {
        self.color = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> TypographyConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TypographyConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> TypographyConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> TypographyConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> TypographyConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> TypographyConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Token-preset styled text. Prefer `Label` for form labels and
/// ad-hoc text; use `Typography` when a named preset reads better.
pub struct Typography {
    theme: Option<Theme>,
    text: gpui::SharedString,
    variant: TypographyVariant,
    size_override: Option<TextSize>,
    weight_override: Option<Weight>,
    color_override: Option<SemanticColor>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Typography {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Typography")
            .field("variant", &self.variant)
            .field("text", &self.text)
            .finish_non_exhaustive()
    }
}

impl Typography {
    /// New body-variant text.
    #[must_use]
    pub fn new(text: impl Into<gpui::SharedString>) -> Typography {
        Typography::with_variant(text, TypographyVariant::Body)
    }

    /// New text in `variant`.
    #[must_use]
    pub fn with_variant(
        text: impl Into<gpui::SharedString>,
        variant: TypographyVariant,
    ) -> Typography {
        let typography = Typography {
            theme: None,
            text: text.into(),
            variant,
            size_override: None,
            weight_override: None,
            color_override: None,
            styles: StyleProps::default(),
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(variant.role()),
        };
        let mut defaults = (*crate::config::current().typography).clone();
        defaults.variant = None;
        typography.config(defaults)
    }

    /// Display preset (`3xl`/bold/tight).
    #[must_use]
    pub fn display(text: impl Into<gpui::SharedString>) -> Typography {
        Typography::with_variant(text, TypographyVariant::Display)
    }

    /// Heading preset (`xl`/semibold/snug).
    #[must_use]
    pub fn heading(text: impl Into<gpui::SharedString>) -> Typography {
        Typography::with_variant(text, TypographyVariant::Heading)
    }

    /// Title preset (`lg`/semibold/snug).
    #[must_use]
    pub fn title(text: impl Into<gpui::SharedString>) -> Typography {
        Typography::with_variant(text, TypographyVariant::Title)
    }

    /// Caption preset (`xs`/normal/snug, muted).
    #[must_use]
    pub fn caption(text: impl Into<gpui::SharedString>) -> Typography {
        Typography::with_variant(text, TypographyVariant::Caption)
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Typography {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Typography {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Typography {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Typography {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Typography {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Typography {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Typography {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Typography {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`TypographyConfig`]: only set fields are
    /// applied; later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: TypographyConfig) -> Typography {
        if let Some(v) = config.variant {
            self.variant = v;
            self.accessibility.role = self.variant.role();
        }
        if let Some(v) = config.size {
            self.size_override = Some(v);
        }
        if let Some(v) = config.weight {
            self.weight_override = Some(v);
        }
        if let Some(v) = config.color {
            self.color_override = Some(v);
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Typography {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> Typography {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Typography {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Typography {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Typography {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect state.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Typography {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Typography {
        self.identity = Some(key.into());
        self
    }

    /// Preset variant (also updates the default accessible role).
    #[must_use]
    pub fn variant(mut self, variant: TypographyVariant) -> Typography {
        self.variant = variant;
        self.accessibility.role = variant.role();
        self
    }

    /// Font-size override over the preset.
    #[must_use]
    pub fn size(mut self, size: TextSize) -> Typography {
        self.size_override = Some(size);
        self
    }

    /// Font-weight override over the preset.
    #[must_use]
    pub fn weight(mut self, weight: Weight) -> Typography {
        self.weight_override = Some(weight);
        self
    }

    /// Colour-role override over the preset.
    #[must_use]
    pub fn color(mut self, color: SemanticColor) -> Typography {
        self.color_override = Some(color);
        self
    }
}

impl IntoElement for Typography {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name = Some(self.text.clone());
        }
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let (preset_size, preset_weight, leading, preset_color) = self.variant.preset();
        let size = self.size_override.unwrap_or(preset_size);
        let weight = self.weight_override.unwrap_or(preset_weight);
        let color = self.color_override.unwrap_or(preset_color);
        let element = div()
            .typography_token(&theme.tokens, size, weight, leading)
            .text_theme(&theme, color)
            .child(self.text.clone());
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                self.styles
                    .apply_all(element, &theme, false)
                    .into_any_element(),
                comp_id.as_ref(),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            None,
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for TypographyConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for TypographyConfig {
    fn merged(self, other: TypographyConfig) -> TypographyConfig {
        TypographyConfig {
            variant: other.variant.or(self.variant),
            size: other.size.or(self.size),
            weight: other.weight.or(self.weight),
            color: other.color.or(self.color),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}
