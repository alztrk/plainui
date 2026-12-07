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

/// Small pill-shaped status label.
pub struct Badge {
    theme: Option<Theme>,
    variant: BadgeVariant,
    size: BadgeSize,
    label: gpui::SharedString,
    dot: bool,
    icon: Option<AnyElement>,
    styles: StyleProps,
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
        Badge {
            theme: None,
            variant: BadgeVariant::Solid,
            size: BadgeSize::Md,
            label: label.into(),
            dot: false,
            icon: None,
            styles: StyleProps::default(),
        }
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
        self.styles.apply_all(row, theme, false)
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
