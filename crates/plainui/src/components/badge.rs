//! Badge: small status pill.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{AnyElement, Div, Hsla, IntoElement, ParentElement, Styled, div};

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
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
}

impl BadgeConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> BadgeConfig {
        BadgeConfig {
            variant: None,
            size: None,
            dot: None,
            custom_variant: None,
            styles: StyleProps::new(),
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
            custom_variant_style: None,
        };
        let defaults = crate::config::current().badge;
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
        badge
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
    type Element = Div;

    fn into_element(self) -> Div {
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
        if let Some(border) = border {
            row = row.border_1().border_color(border);
        }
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
        styles.apply_all(row, theme, false)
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
