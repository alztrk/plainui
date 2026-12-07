//! Avatar: circular initials or custom content.

use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{AnyElement, Div, Hsla, IntoElement, ParentElement, Styled, div};

/// Avatar diameter step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AvatarSize {
    /// Extra-small (24px at default tokens, via icon xs).
    Xs,
    /// Small.
    Sm,
    /// Default.
    Md,
    /// Large.
    Lg,
    /// Extra-large.
    Xl,
}

impl AvatarSize {
    const fn control(self) -> crate::tokens::ControlSize {
        match self {
            AvatarSize::Xs => crate::tokens::ControlSize::Xs,
            AvatarSize::Sm => crate::tokens::ControlSize::Sm,
            AvatarSize::Md => crate::tokens::ControlSize::Md,
            AvatarSize::Lg => crate::tokens::ControlSize::Lg,
            AvatarSize::Xl => crate::tokens::ControlSize::Xl,
        }
    }

    const fn font(self) -> TextSize {
        match self {
            AvatarSize::Xs | AvatarSize::Sm => TextSize::Xs,
            AvatarSize::Md => TextSize::Sm,
            AvatarSize::Lg => TextSize::Base,
            AvatarSize::Xl => TextSize::Md,
        }
    }
}

/// Reusable avatar configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
/// Circular avatar showing initials (or custom content).
pub struct AvatarConfig {
    /// Size.
    pub size: Option<AvatarSize>,
    /// Base + conditional styles.
    pub styles: StyleProps,
}

impl AvatarConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> AvatarConfig {
        AvatarConfig {
            size: None,
            styles: StyleProps::new(),
        }
    }

    /// Set size.
    #[must_use]
    pub const fn size(mut self, value: AvatarSize) -> AvatarConfig {
        self.size = Some(value);
        self
    }
}
/// Circular avatar.
pub struct Avatar {
    theme: Option<Theme>,
    size: AvatarSize,
    initials: gpui::SharedString,
    content: Option<AnyElement>,
    background: Option<Hsla>,
    styles: StyleProps,
}

impl std::fmt::Debug for Avatar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Avatar")
            .field("initials", &self.initials)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl Avatar {
    /// New avatar from initials (e.g. `"Ada Lovelace"` → first letters
    /// of the first two words, uppercased; callers may pass pre-formed
    /// initials like `"AL"`).
    #[must_use]
    pub fn new(initials: impl Into<gpui::SharedString>) -> Avatar {
        Avatar {
            styles: StyleProps::default(),
            theme: None,
            size: AvatarSize::Md,
            initials: initials.into(),
            content: None,
            background: None,
        }
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Avatar {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Avatar {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Avatar {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Avatar {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Avatar {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Avatar {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Avatar {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Avatar {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`AvatarConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: AvatarConfig) -> Avatar {
        if let Some(v) = config.size {
            self.size = v;
        }
        self.styles = self.styles.merge(config.styles);
        self
    }
    /// Theme (also selects the deterministic palette shade by polarity).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Avatar {
        self.theme = Some(theme);
        self
    }

    /// Diameter step.
    #[must_use]
    pub fn size(mut self, size: AvatarSize) -> Avatar {
        self.size = size;
        self
    }

    /// Custom content (image element, glyph, …) replacing initials.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Avatar {
        self.content = Some(content.into_any_element());
        self
    }

    /// Explicit background (defaults deterministically from initials).
    #[must_use]
    pub fn background(mut self, background: Hsla) -> Avatar {
        self.background = Some(background);
        self
    }

    fn derived_initials(&self) -> String {
        let text = self.initials.trim();
        if text.chars().count() <= 2 {
            return text.to_uppercase();
        }
        let mut out = String::new();
        for word in text.split_whitespace().take(2) {
            if let Some(first) = word.chars().next() {
                out.push(first.to_ascii_uppercase());
            }
        }
        out
    }

    fn derived_background(&self) -> Hsla {
        let families = crate::colors::palette::ALL;
        let chromatic = &families[3..];
        let sum: usize = self.initials.bytes().map(usize::from).sum();
        let family = chromatic[sum % chromatic.len()];
        let theme = resolve_theme(self.theme.clone());
        let shade = match theme.mode {
            crate::theme::ThemeMode::Light => crate::colors::Shade::S600,
            crate::theme::ThemeMode::Dark => crate::colors::Shade::S400,
        };
        family.get(shade).into()
    }
}

impl IntoElement for Avatar {
    type Element = Div;

    fn into_element(self) -> Div {
        let theme = resolve_theme(self.theme.clone());
        let diameter = theme.tokens.control_height(self.size.control());
        let bg = self.background.unwrap_or_else(|| self.derived_background());
        let fg: Hsla = match theme.mode {
            crate::theme::ThemeMode::Light => gpui::white(),
            crate::theme::ThemeMode::Dark => crate::colors::palette::INK
                .get(crate::colors::Shade::S950)
                .into(),
        };
        let mut element = div()
            .size(diameter)
            .flex()
            .items_center()
            .justify_center()
            .rounded_token(&theme.tokens, Radius::Full)
            .bg(bg)
            .text_color(fg);
        if let Some(content) = self.content {
            element = element.child(content);
        } else {
            element = element.child(
                div()
                    .typography_token(
                        &theme.tokens,
                        self.size.font(),
                        Weight::SemiBold,
                        LineHeight::Snug,
                    )
                    .text_color(fg)
                    .child(self.derived_initials()),
            );
        }
        self.styles.apply_all(element, &theme, false)
    }
}

impl crate::config::ComponentConfigMerge for AvatarConfig {
    fn merged(self, other: AvatarConfig) -> AvatarConfig {
        AvatarConfig {
            size: other.size.or(self.size),
            styles: self.styles.merge(other.styles),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_are_derived() {
        assert_eq!(Avatar::new("Ada Lovelace").derived_initials(), "AL");
        assert_eq!(Avatar::new("zoe").derived_initials(), "Z");
        assert_eq!(Avatar::new("ab").derived_initials(), "AB");
        assert_eq!(Avatar::new("Mary Jane Watson").derived_initials(), "MJ");
    }
}
