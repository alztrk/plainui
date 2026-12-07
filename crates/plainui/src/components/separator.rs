//! Separator: a horizontal or vertical divider line.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{Div, IntoElement, Styled, div, px};

/// Separator orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum Orientation {
    /// Horizontal line (default).
    #[default]
    Horizontal,
    /// Vertical line.
    Vertical,
}

/// A thin divider between content sections.
#[derive(Clone, Debug)]
pub struct Separator {
    theme: Option<Theme>,
    orientation: Orientation,
    /// Whether the separator is purely decorative (stored for the
    /// future accessibility layer; GPUI 0.2.2 has no element role API).
    decorative: bool,
    role: SemanticColor,
    styles: StyleProps,
}

impl Separator {
    /// New horizontal separator.
    #[must_use]
    pub fn new() -> Separator {
        Separator {
            styles: StyleProps::default(),
            theme: None,
            orientation: Orientation::Horizontal,
            decorative: true,
            role: SemanticColor::Divider,
        }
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

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Separator {
        self.theme = Some(theme);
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
    type Element = Div;

    fn into_element(self) -> Div {
        let theme = resolve_theme(self.theme.clone());
        let colour = theme.colors.get(self.role);
        let element = match self.orientation {
            Orientation::Horizontal => div().w_full().h(px(1.0)).bg(colour),
            Orientation::Vertical => div().h_full().w(px(1.0)).bg(colour),
        };
        self.styles.apply_all(element, &theme, false)
    }
}
