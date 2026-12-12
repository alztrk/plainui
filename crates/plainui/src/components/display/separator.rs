//! Separator: a horizontal or vertical divider line.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{AnyElement, ElementId, IntoElement, Styled, div};

/// Separator orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Orientation {
    /// Horizontal line (default).
    #[default]
    Horizontal,
    /// Vertical line.
    Vertical,
}

/// Reusable separator configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
/// A thin divider between content sections.
pub struct SeparatorConfig {
    /// Orientation.
    pub orientation: Option<Orientation>,
    /// Decorative flag.
    pub decorative: Option<bool>,
    /// Colour role.
    pub role: Option<SemanticColor>,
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

impl SeparatorConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> SeparatorConfig {
        SeparatorConfig {
            orientation: None,
            decorative: None,
            role: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set orientation.
    #[must_use]
    pub const fn orientation(mut self, value: Orientation) -> SeparatorConfig {
        self.orientation = Some(value);
        self
    }

    /// Set decorative.
    #[must_use]
    pub const fn decorative(mut self, value: bool) -> SeparatorConfig {
        self.decorative = Some(value);
        self
    }

    /// Set role.
    #[must_use]
    pub const fn role(mut self, value: SemanticColor) -> SeparatorConfig {
        self.role = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> SeparatorConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> SeparatorConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> SeparatorConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> SeparatorConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> SeparatorConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> SeparatorConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}
/// Horizontal or vertical divider.
#[derive(Clone, Debug)]
pub struct Separator {
    theme: Option<Theme>,
    orientation: Orientation,
    /// Whether the separator is purely decorative (stored for the
    /// future accessibility layer; GPUI 0.2.2 has no element role API).
    decorative: bool,
    role: SemanticColor,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl Separator {
    /// New horizontal separator.
    #[must_use]
    pub fn new() -> Separator {
        let mut separator = Separator {
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Separator,
            )
            .decorative(true),
            theme: None,
            orientation: Orientation::Horizontal,
            decorative: true,
            role: SemanticColor::Divider,
            identity: None,
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().separator.clone();
        if let Some(orientation) = defaults.orientation {
            separator.orientation = orientation;
        }
        if let Some(decorative) = defaults.decorative {
            separator.decorative = decorative;
        }
        if let Some(role) = defaults.role {
            separator.role = role;
        }
        if let Some(motion) = defaults.motion {
            separator.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            separator.effect = Some(*effect);
        }
        separator.config((*crate::config::current().separator).clone())
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Separator {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Separator {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Separator {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Separator {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Separator {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Separator {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Separator {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Separator {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`SeparatorConfig`]: only set fields are applied;
    /// later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: SeparatorConfig) -> Separator {
        if let Some(v) = config.orientation {
            self.orientation = v;
        }
        if let Some(v) = config.decorative {
            self.decorative = v;
        }
        if let Some(v) = config.role {
            self.role = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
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
    pub fn theme(mut self, theme: Theme) -> Separator {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Separator {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Separator {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Separator {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Separator {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> Separator {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Explicit element identity for config-level motion/effect
    /// state (defaults to structural (positional) identity; set this when several instances of
    /// this component carry motion/effect).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Separator {
        self.identity = Some(id.into());
        self
    }
    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`; prefer keys in dynamic lists so
    /// identity survives reordering).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Separator {
        self.identity = Some(key.into());
        self
    }

    /// Orientation.
    #[must_use]
    pub fn orientation(mut self, orientation: Orientation) -> Separator {
        self.orientation = orientation;
        self
    }

    /// Semantic (non-decorative) separator.
    #[must_use]
    pub fn decorative(mut self, decorative: bool) -> Separator {
        self.decorative = decorative;
        self
    }

    /// Whether this separator is decorative.
    #[must_use]
    pub const fn is_decorative(&self) -> bool {
        self.decorative
    }

    /// Colour role (defaults to `Divider`).
    #[must_use]
    pub fn role(mut self, role: SemanticColor) -> Separator {
        self.role = role;
        self
    }
}

impl Default for Separator {
    fn default() -> Separator {
        Separator::new()
    }
}

impl IntoElement for Separator {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let mut a11y_info = self.accessibility.clone();
        a11y_info.decorative = self.decorative;
        let a11y_focus = None;
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let colour = theme.colors.get(self.role);
        let hairline = theme
            .tokens
            .border_width(crate::tokens::BorderWidth::Hairline);
        let element = match self.orientation {
            Orientation::Horizontal => div().w_full().h(hairline).bg(colour),
            // h_full() against an auto-height flex row resolves to 0
            // (percentage of indefinite parent); stretch fills the
            // row's cross size instead, even under items_center.
            Orientation::Vertical => div().w(hairline).self_stretch().bg(colour),
        };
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
            a11y_focus,
        )
    }
}

impl SeparatorConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> SeparatorConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SeparatorConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for SeparatorConfig {
    fn merged(self, other: SeparatorConfig) -> SeparatorConfig {
        SeparatorConfig {
            orientation: other.orientation.or(self.orientation),
            decorative: other.decorative.or(self.decorative),
            role: other.role.or(self.role),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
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
