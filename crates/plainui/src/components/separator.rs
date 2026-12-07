//! Separator: a horizontal or vertical divider line.

use crate::semantic::SemanticColor;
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
}

impl Separator {
    /// New horizontal separator.
    #[must_use]
    pub fn new() -> Separator {
        Separator {
            theme: None,
            orientation: Orientation::Horizontal,
            decorative: true,
            role: SemanticColor::Divider,
        }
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
        match self.orientation {
            Orientation::Horizontal => div().w_full().h(px(1.0)).bg(colour),
            Orientation::Vertical => div().h_full().w(px(1.0)).bg(colour),
        }
    }
}
