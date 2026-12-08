//! props (split from `style.rs`; see the parent module docs).

use crate::colors::{ColorFamily, Shade};
use crate::semantic::SemanticColor;
use crate::theme::Theme;
use crate::tokens::{ShadowLevel, Weight};
use gpui::{
    AbsoluteLength, CursorStyle, DefiniteLength, Display, Hsla, Overflow, Pixels, Rems,
    StyleRefinement, Styled, TextAlign, px,
};

use super::builders::*;
use super::color::*;
use super::length::*;
use super::primitives::*;
use super::*;

impl std::ops::Add for Style {
    type Output = Style;

    fn add(self, rhs: Style) -> Style {
        self.merge(rhs)
    }
}

/// Base + conditional style set carried by interactive components.
///
/// Precedence (deterministic, lowest to highest): component variant
/// (built-in) → `style` (with `disabled` merged in when disabled) →
/// focus style → hover style → active style. This mirrors GPUI's own
/// refinement order (base → focus → hover → active), so simultaneous
/// states resolve exactly like native GPUI elements.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StyleProps {
    /// Base overrides.
    pub style: Style,
    /// Hover overrides.
    pub hover: Style,
    /// Focus overrides.
    pub focus: Style,
    /// Active/pressed overrides.
    pub active: Style,
    /// Disabled overrides (merged over `style` when disabled).
    pub disabled: Style,
}

impl StyleProps {
    /// Empty props.
    pub const fn new() -> StyleProps {
        StyleProps {
            style: Style::new(),
            hover: Style::new(),
            focus: Style::new(),
            active: Style::new(),
            disabled: Style::new(),
        }
    }

    /// Merge `other` over `self` field-wise per sub-state (later wins).
    #[must_use]
    pub fn merge(self, other: StyleProps) -> StyleProps {
        StyleProps {
            style: self.style.merge(other.style),
            hover: self.hover.merge(other.hover),
            focus: self.focus.merge(other.focus),
            active: self.active.merge(other.active),
            disabled: self.disabled.merge(other.disabled),
        }
    }

    /// Effective base style for the given disabled state.
    #[must_use]
    pub fn effective(self, disabled: bool) -> Style {
        if disabled {
            self.style.merge(self.disabled)
        } else {
            self.style
        }
    }

    /// Apply base (+ disabled merge) and conditional focus/hover
    /// refinements to an interactive element. When `disabled`, the
    /// conditional hover/focus styles are *not* applied — a disabled
    /// control must never look interactive.
    pub fn apply_all<E>(self, element: E, theme: &Theme, disabled: bool) -> E
    where
        E: Styled + gpui::InteractiveElement,
    {
        let element = self.effective(disabled).apply(element, theme);
        if disabled {
            return element;
        }
        let element = if self.focus.is_empty() {
            element
        } else {
            let focus = self.focus;
            let theme = theme.clone();
            element.focus(move |style| focus.apply(style, &theme))
        };
        if self.hover.is_empty() {
            element
        } else {
            let hover = self.hover;
            let theme = theme.clone();
            element.hover(move |style| hover.apply(style, &theme))
        }
    }

    /// Apply the active/pressed refinement (stateful elements only —
    /// GPUI 0.2.2 exposes `active` on `StatefulInteractiveElement`).
    /// Skipped while disabled.
    pub fn apply_active<E>(self, element: E, theme: &Theme, disabled: bool) -> E
    where
        E: Styled + gpui::StatefulInteractiveElement,
    {
        if disabled || self.active.is_empty() {
            element
        } else {
            let active = self.active;
            let theme = theme.clone();
            element.active(move |style| active.apply(style, &theme))
        }
    }
}

/// Extension trait giving every GPUI `Styled` element a
/// `plain_style` entry point:
///
/// ```text
/// div().plain_style(&PRIMARY_STYLE, &theme)
/// ```
pub trait PlainStyleExt: Styled + Sized {
    /// Apply a reusable [`Style`] resolved against `theme`.
    fn plain_style(self, style: &Style, theme: &Theme) -> Self {
        style.apply_to(self, theme)
    }
}

impl<T: Styled> PlainStyleExt for T {}

/// Apply helper used by [`PlainStyleExt`] (separate name avoids
/// clashing with GPUI's own `Styled::style` accessor).
impl Style {
    /// Apply by reference (see [`Style::apply`]).
    pub fn apply_to<E: Styled>(self, element: E, theme: &Theme) -> E {
        self.apply(element, theme)
    }
}
