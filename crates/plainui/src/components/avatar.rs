//! Avatar: circular initials or custom content.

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

/// Circular avatar showing initials (or custom content).
pub struct Avatar {
    theme: Option<Theme>,
    size: AvatarSize,
    initials: gpui::SharedString,
    content: Option<AnyElement>,
    background: Option<Hsla>,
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
            theme: None,
            size: AvatarSize::Md,
            initials: initials.into(),
            content: None,
            background: None,
        }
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
        element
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
