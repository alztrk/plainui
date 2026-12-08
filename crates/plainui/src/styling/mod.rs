//! Styling bridge: PlainUI tokens/themes applied to GPUI elements.
//!
//! This module deliberately does **not** reimplement GPUI styling. GPUI's
//! [`Styled`] API (fluent builders, [`StyleRefinement`], state
//! refinements for hover/active/focus) remains the mechanism; PlainUI
//! only translates its tokens and semantic colours into GPUI values.
//! Every helper here is a thin, allocating-nothing conversion, and the
//! underlying GPUI API stays one call away — users who prefer raw GPUI
//! styling lose nothing by ignoring this module (the crate re-exports
//! `gpui` as [`crate::gpui`] for exactly that).
//!
//! Compatibility with later phases is structural:
//! - Responsive/container-query systems will resolve *which* token
//!   applies; the token→GPUI conversions here stay unchanged.
//! - Conditional/state modifiers will build `StyleRefinement`s (the
//!   same type GPUI's `hover`/`active`/`focus` refinements consume, and
//!   the same type these helpers write into via `Styled::style()`).
//! - The animation engine will consume motion tokens
//!   ([`crate::tokens::Easing`], [`Tokens::duration`]) without needing
//!   the styling bridge to change.
//!
//! ```rust
//! use gpui::{div, prelude::*};
//! use plainui::styling::TokenStyleExt;
//! use plainui::theme::Theme;
//! use plainui::semantic::SemanticColor;
//! use plainui::tokens::Radius;
//!
//! let theme = Theme::light();
//! let card = div()
//!     .bg_theme(&theme, SemanticColor::Surface)
//!     .text_theme(&theme, SemanticColor::SurfaceForeground)
//!     .rounded_token(&theme.tokens, Radius::Lg)
//!     .p(theme.tokens.spacing(4.0));
//! ```

/// Unified reusable styling: const-friendly `Style` bags
/// shared by every component (see submodule docs).
pub mod style;
use crate::semantic::SemanticColor;
use crate::theme::Theme;
use crate::tokens::{BorderWidth, LineHeight, Radius, TextSize, Tokens, Weight};
use gpui::{AbsoluteLength, Styled};

/// Token/semantic styling helpers for every GPUI [`Styled`] element.
///
/// All methods consume and return `Self`, GPUI-builder style, and only
/// *set* the corresponding GPUI style fields — nothing is rendered,
/// measured, or allocated beyond the values GPUI itself stores.
pub trait TokenStyleExt: Styled {
    /// Background colour from a semantic role.
    #[must_use]
    fn bg_theme(self, theme: &Theme, role: SemanticColor) -> Self
    where
        Self: Sized,
    {
        self.bg(theme.colors.get(role))
    }

    /// Text colour from a semantic role.
    #[must_use]
    fn text_theme(self, theme: &Theme, role: SemanticColor) -> Self
    where
        Self: Sized,
    {
        self.text_color(theme.colors.get(role))
    }

    /// Border colour from a semantic role.
    #[must_use]
    fn border_theme(self, theme: &Theme, role: SemanticColor) -> Self
    where
        Self: Sized,
    {
        self.border_color(theme.colors.get(role))
    }

    /// Uniform corner radius from tokens.
    #[must_use]
    fn rounded_token(mut self, tokens: &Tokens, radius: Radius) -> Self
    where
        Self: Sized,
    {
        let value = AbsoluteLength::Pixels(tokens.radius(radius));
        let style = self.style();
        style.corner_radii.top_left = Some(value);
        style.corner_radii.top_right = Some(value);
        style.corner_radii.bottom_right = Some(value);
        style.corner_radii.bottom_left = Some(value);
        self
    }

    /// Uniform border width from tokens.
    #[must_use]
    fn border_width_token(mut self, tokens: &Tokens, width: BorderWidth) -> Self
    where
        Self: Sized,
    {
        let value = AbsoluteLength::Pixels(tokens.border_width(width));
        let style = self.style();
        style.border_widths.top = Some(value);
        style.border_widths.right = Some(value);
        style.border_widths.bottom = Some(value);
        style.border_widths.left = Some(value);
        self
    }

    /// Box shadow from tokens, coloured by the theme's shadow role.
    #[must_use]
    fn shadow_theme(self, theme: &Theme, level: crate::tokens::ShadowLevel) -> Self
    where
        Self: Sized,
    {
        self.shadow(theme.tokens.shadow(level, theme.colors.shadow))
    }

    /// Typography bundle: font family (when the theme sets one), size,
    /// weight, and absolute line height.
    #[must_use]
    fn typography_token(
        self,
        tokens: &Tokens,
        size: TextSize,
        weight: Weight,
        line_height: LineHeight,
    ) -> Self
    where
        Self: Sized,
    {
        let element = self
            .text_size(tokens.font_size(size))
            .font_weight(weight.to_gpui())
            .line_height(tokens.line_height(line_height, size));
        match &tokens.typography.font_family {
            Some(family) => element.font_family(family.clone()),
            None => element,
        }
    }
}

impl<T: Styled> TokenStyleExt for T {}

/// Resolve a semantic role against a theme (free-function form for
/// call sites that build GPUI values directly, e.g. custom elements).
#[must_use]
pub fn semantic(theme: &Theme, role: SemanticColor) -> gpui::Hsla {
    theme.colors.get(role)
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use gpui::{div, px};

    #[test]
    fn helpers_write_into_gpui_style() {
        let theme = Theme::light();
        let mut element = div()
            .bg_theme(&theme, SemanticColor::Primary)
            .text_theme(&theme, SemanticColor::PrimaryForeground)
            .border_theme(&theme, SemanticColor::Border)
            .rounded_token(&theme.tokens, Radius::Md)
            .border_width_token(&theme.tokens, BorderWidth::Thin)
            .typography_token(
                &theme.tokens,
                TextSize::Base,
                Weight::SemiBold,
                LineHeight::Normal,
            );
        let style = element.style();
        assert_eq!(style.background, Some(theme.colors.primary.into()));
        assert_eq!(style.border_color, Some(theme.colors.border));
        assert_eq!(
            style.corner_radii.top_left,
            Some(AbsoluteLength::Pixels(px(6.0)))
        );
        assert_eq!(
            style.border_widths.top,
            Some(AbsoluteLength::Pixels(px(1.0)))
        );
        let text = style.text.as_ref().expect("text style set");
        assert_eq!(text.font_size, Some(AbsoluteLength::Pixels(px(14.0))));
        assert_eq!(text.font_weight, Some(Weight::SemiBold.to_gpui()));
    }

    #[test]
    fn shadow_helper_applies_theme_shadow() {
        let theme = Theme::dark();
        let mut element = div().shadow_theme(&theme, crate::tokens::ShadowLevel::Lg);
        let shadows = element.style().box_shadow.as_ref().expect("shadow set");
        assert_eq!(shadows.len(), 1);
        assert_eq!(shadows[0].color, theme.colors.shadow);
        assert_eq!(shadows[0].blur_radius, px(24.0));
    }

    #[test]
    fn semantic_free_function_matches_get() {
        let theme = Theme::light();
        assert_eq!(
            semantic(&theme, SemanticColor::Link),
            theme.colors.get(SemanticColor::Link)
        );
    }
}
