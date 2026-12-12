//! Badge: small status pill.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{AnyElement, ElementId, Hsla, IntoElement, ParentElement, Styled, div};

/// Badge visual variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BadgeVariant {
    /// Primary solid.
    Solid,
    /// Muted secondary fill.
    Secondary,
    /// Translucent primary tint.
    Soft,
    /// Border only.
    Outline,
    /// Destructive fill.
    Destructive,
    /// Success fill.
    Success,
    /// Warning fill.
    Warning,
    /// Info fill.
    Info,
}

/// Badge size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BadgeSize {
    /// Small.
    Sm,
    /// Default.
    Md,
}

/// Reusable badge configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BadgeConfig {
    /// Visual variant.
    pub variant: Option<BadgeVariant>,
    /// Size.
    pub size: Option<BadgeSize>,
    /// Leading dot.
    pub dot: Option<bool>,
    /// Custom variant style payload (merged under `.style(..)`).
    pub custom_variant: Option<Style>,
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

impl BadgeConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> BadgeConfig {
        BadgeConfig {
            variant: None,
            size: None,
            dot: None,
            custom_variant: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set variant.
    #[must_use]
    pub const fn variant(mut self, value: BadgeVariant) -> BadgeConfig {
        self.variant = Some(value);
        self
    }

    /// Set size.
    #[must_use]
    pub const fn size(mut self, value: BadgeSize) -> BadgeConfig {
        self.size = Some(value);
        self
    }

    /// Set dot.
    #[must_use]
    pub const fn dot(mut self, value: bool) -> BadgeConfig {
        self.dot = Some(value);
        self
    }

    /// Set custom_variant.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> BadgeConfig {
        self.custom_variant = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> BadgeConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> BadgeConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> BadgeConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> BadgeConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> BadgeConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> BadgeConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}
/// Small pill-shaped status label.
pub struct Badge {
    theme: Option<Theme>,
    variant: BadgeVariant,
    size: BadgeSize,
    label: gpui::SharedString,
    dot: bool,
    icon: Option<AnyElement>,
    styles: StyleProps,
    custom_variant_style: Option<Style>,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Badge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Badge")
            .field("variant", &self.variant)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl Badge {
    /// New badge with text.
    #[must_use]
    pub fn new(label: impl Into<gpui::SharedString>) -> Badge {
        let mut badge = Badge {
            theme: None,
            variant: BadgeVariant::Solid,
            size: BadgeSize::Md,
            label: label.into(),
            dot: false,
            icon: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Status,
            ),
            custom_variant_style: None,
            identity: None,
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().badge.clone();
        if let Some(variant) = defaults.variant {
            badge.variant = variant;
        }
        if let Some(size) = defaults.size {
            badge.size = size;
        }
        if let Some(dot) = defaults.dot {
            badge.dot = dot;
        }
        if let Some(style) = defaults.custom_variant {
            badge.custom_variant_style = Some(style);
        }
        if let Some(motion) = defaults.motion {
            badge.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            badge.effect = Some(*effect);
        }
        badge.config((*crate::config::current().badge).clone())
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> Badge {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Badge {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Badge {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Badge {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Badge {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Badge {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Badge {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Badge {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`BadgeConfig`]: only set fields are applied;
    /// later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: BadgeConfig) -> Badge {
        if let Some(v) = config.variant {
            self.variant = v;
        }
        if let Some(v) = config.size {
            self.size = v;
        }
        if let Some(v) = config.dot {
            self.dot = v;
        }
        if let Some(v) = config.custom_variant {
            self.custom_variant_style = Some(v);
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

    /// Custom variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Badge {
        self.custom_variant_style = Some(style);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Badge {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Badge {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Badge {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Badge {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Badge {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect
    /// state (defaults to structural
    /// (positional) identity; set a key for dynamic lists).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Badge {
        self.identity = Some(id.into());
        self
    }
    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`; prefer keys in dynamic lists so
    /// identity survives reordering).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Badge {
        self.identity = Some(key.into());
        self
    }

    /// Visual variant.
    #[must_use]
    pub fn variant(mut self, variant: BadgeVariant) -> Badge {
        self.variant = variant;
        self
    }

    /// Size.
    #[must_use]
    pub fn size(mut self, size: BadgeSize) -> Badge {
        self.size = size;
        self
    }

    /// Show a status dot before the label.
    #[must_use]
    pub fn dot(mut self, dot: bool) -> Badge {
        self.dot = dot;
        self
    }

    /// Leading icon/content slot.
    #[must_use]
    pub fn icon(mut self, icon: impl IntoElement) -> Badge {
        self.icon = Some(icon.into_any_element());
        self
    }
}

impl IntoElement for Badge {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // badge/dot assembly + a11y wiring in one pass
    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name = Some(self.label.clone());
        }
        let a11y_focus = None;
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = &resolve_theme(self.theme.clone());
        let colors = &theme.colors;
        let (bg, fg, border): (Hsla, Hsla, Option<Hsla>) = match self.variant {
            BadgeVariant::Solid => (colors.primary, colors.primary_foreground, None),
            BadgeVariant::Secondary => (
                colors.get(SemanticColor::Muted),
                colors.get(SemanticColor::MutedForeground),
                None,
            ),
            BadgeVariant::Soft => (
                Hsla {
                    a: 0.16,
                    ..colors.primary
                },
                colors.primary,
                None,
            ),
            BadgeVariant::Outline => (
                Hsla {
                    h: 0.0,
                    s: 0.0,
                    l: 0.0,
                    a: 0.0,
                },
                colors.foreground,
                Some(colors.get(SemanticColor::Border)),
            ),
            BadgeVariant::Destructive => (colors.destructive, colors.destructive_foreground, None),
            BadgeVariant::Success => (colors.success, colors.success_foreground, None),
            BadgeVariant::Warning => (colors.warning, colors.warning_foreground, None),
            BadgeVariant::Info => (colors.info, colors.info_foreground, None),
        };
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(theme.tokens.spacing(1.0))
            .h(theme
                .tokens
                .spacing(if self.size == BadgeSize::Sm { 5.0 } else { 6.0 }))
            .px(theme.tokens.spacing(2.0))
            .rounded_token(&theme.tokens, Radius::Full)
            .bg(bg)
            .text_color(fg)
            .typography_token(
                &theme.tokens,
                if self.size == BadgeSize::Sm {
                    TextSize::Xs
                } else {
                    TextSize::Sm
                },
                Weight::SemiBold,
                LineHeight::Snug,
            );
        // Every variant reserves the same 1px border space
        // (transparent except Outline) so height never shifts
        // by variant.
        row = row
            .border_1()
            .border_color(border.unwrap_or_else(gpui::transparent_black));
        if self.dot {
            row = row.child(
                div()
                    .size(theme.tokens.spacing(1.5))
                    .rounded_token(&theme.tokens, Radius::Full)
                    .bg(fg),
            );
        }
        if let Some(icon) = self.icon {
            row = row.child(
                div()
                    .size(theme.tokens.icon_size(crate::tokens::IconSize::Xs))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon),
            );
        }
        let row = row.child(div().child(self.label));
        let styles = StyleProps {
            style: self
                .custom_variant_style
                .unwrap_or_default()
                .merge(self.styles.style),
            ..self.styles
        };
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                styles.apply_all(row, theme, false).into_any_element(),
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

impl crate::accessibility::ComponentAccessibilityConfig for BadgeConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for BadgeConfig {
    fn merged(self, other: BadgeConfig) -> BadgeConfig {
        BadgeConfig {
            variant: other.variant.or(self.variant),
            size: other.size.or(self.size),
            dot: other.dot.or(self.dot),
            custom_variant: other.custom_variant.or(self.custom_variant),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variants_resolve() {
        let theme = Theme::dark();
        let badge = Badge::new("New")
            .theme(theme.clone())
            .variant(BadgeVariant::Success);
        assert_eq!(badge.variant, BadgeVariant::Success);
        let _ = badge.into_element();
    }
}
