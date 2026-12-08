//! length (split from `style.rs`; see the parent module docs).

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
use super::primitives::*;
use super::props::*;
use super::*;

/// A length usable in a [`Style`]: logical px, a fraction of the
/// parent (`Percent(1.0)` is full), or auto (unset at apply time).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StyleLength {
    /// Logical pixels.
    Px(Pixels),
    /// Root-relative rems (GPUI resolves against the root font size).
    Rems(Rems),
    /// Fraction of the parent size (0.0–1.0+).
    Percent(f32),
    /// Automatic/contextual sizing. Explicit `Auto` clears an
    /// inherited definite size at apply time; leave the field
    /// unset (`None`) to inherit instead.
    Auto,
    /// Fraction of the window viewport width (1.0 = 100vw).
    ViewportWidth(f32),
    /// Fraction of the window viewport height.
    ViewportHeight(f32),
    /// Fraction of the smaller viewport axis.
    ViewportMin(f32),
    /// Fraction of the larger viewport axis.
    ViewportMax(f32),
    /// Fraction of the nearest container's width (viewport width
    /// fallback when no container context is active).
    ContainerWidth(f32),
    /// Fraction of the nearest container's height.
    ContainerHeight(f32),
    /// Fraction of the smaller container axis.
    ContainerMin(f32),
    /// Fraction of the larger container axis.
    ContainerMax(f32),
    /// Fraction of the container's inline size (width in
    /// horizontal writing modes).
    ContainerInline(f32),
    /// Fraction of the container's block size (height).
    ContainerBlock(f32),
    /// Minimum-content intrinsic sizing. Resolved by the layout
    /// engine's intrinsic post-pass (the subtree is re-measured
    /// under min-content available space), on raw GPUI elements
    /// and PlainUI wrappers alike.
    MinContent,
    /// Maximum-content intrinsic sizing (see `MinContent`).
    MaxContent,
    /// Fit-content with a definite limit: content size clamped
    /// to at most the limit.
    FitContent(DefiniteLength),
}

impl StyleLength {
    /// Resolve to GPUI definite length (`Auto` resolves to `None`).
    #[must_use]
    pub const fn resolve(self) -> Option<DefiniteLength> {
        match self {
            StyleLength::Px(value) => Some(DefiniteLength::Absolute(AbsoluteLength::Pixels(value))),
            StyleLength::Rems(value) => Some(DefiniteLength::Absolute(AbsoluteLength::Rems(value))),
            StyleLength::Percent(fraction) => Some(DefiniteLength::Fraction(fraction)),
            StyleLength::ViewportWidth(f) => Some(DefiniteLength::ViewportWidth(f)),
            StyleLength::ViewportHeight(f) => Some(DefiniteLength::ViewportHeight(f)),
            StyleLength::ViewportMin(f) => Some(DefiniteLength::ViewportMin(f)),
            StyleLength::ViewportMax(f) => Some(DefiniteLength::ViewportMax(f)),
            StyleLength::ContainerWidth(f) => Some(DefiniteLength::ContainerWidth(f)),
            StyleLength::ContainerHeight(f) => Some(DefiniteLength::ContainerHeight(f)),
            StyleLength::ContainerMin(f) => Some(DefiniteLength::ContainerMin(f)),
            StyleLength::ContainerMax(f) => Some(DefiniteLength::ContainerMax(f)),
            StyleLength::ContainerInline(f) => Some(DefiniteLength::ContainerInline(f)),
            StyleLength::ContainerBlock(f) => Some(DefiniteLength::ContainerBlock(f)),
            StyleLength::Auto
            | StyleLength::MinContent
            | StyleLength::MaxContent
            | StyleLength::FitContent(_) => None,
        }
    }

    /// Resolve to a GPUI `Length`, preserving explicit `Auto`.
    #[must_use]
    pub const fn to_gpui_length(self) -> gpui::Length {
        match self {
            StyleLength::Auto => gpui::Length::Auto,
            // Intrinsic keywords are real GPUI lengths now: the
            // vendored layout engine re-measures intrinsic-sized
            // subtrees after compute (see `taffy.rs` post-pass).
            StyleLength::MinContent => gpui::Length::MinContent,
            StyleLength::MaxContent => gpui::Length::MaxContent,
            StyleLength::FitContent(limit) => gpui::Length::FitContent(limit),
            _ => match self.resolve() {
                Some(definite) => gpui::Length::Definite(definite),
                None => gpui::Length::Auto,
            },
        }
    }

    /// Parse `"auto"`, `"<n>%"`, `"<n>rem"`, `"<n>px"`, or a bare
    /// pixel number. Returns `None` for invalid input.
    #[must_use]
    pub fn parse(value: &str) -> Option<StyleLength> {
        let value = value.trim();
        if value.eq_ignore_ascii_case("auto") {
            return Some(StyleLength::Auto);
        }
        if value.eq_ignore_ascii_case("min-content") {
            return Some(StyleLength::MinContent);
        }
        if value.eq_ignore_ascii_case("max-content") {
            return Some(StyleLength::MaxContent);
        }
        if let Some(inner) = value
            .strip_prefix("fit-content(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            return StyleLength::parse(inner.trim())
                .and_then(|limit| limit.resolve())
                .map(StyleLength::FitContent);
        }
        if value.eq_ignore_ascii_case("fit-content") {
            return Some(StyleLength::FitContent(DefiniteLength::Fraction(1.0)));
        }
        let unit_variants: [(&str, fn(f32) -> StyleLength); 10] = [
            ("cqmin", StyleLength::ContainerMin),
            ("cqmax", StyleLength::ContainerMax),
            ("cqi", StyleLength::ContainerInline),
            ("cqb", StyleLength::ContainerBlock),
            ("cqw", StyleLength::ContainerWidth),
            ("cqh", StyleLength::ContainerHeight),
            ("vmin", StyleLength::ViewportMin),
            ("vmax", StyleLength::ViewportMax),
            ("vw", StyleLength::ViewportWidth),
            ("vh", StyleLength::ViewportHeight),
        ];
        for (suffix, make) in unit_variants {
            if let Some(number) = value.strip_suffix(suffix) {
                return number
                    .trim()
                    .parse::<f32>()
                    .ok()
                    .filter(|value| value.is_finite() && *value >= 0.0)
                    .map(|value| make(value / 100.0));
            }
        }
        if let Some(percent) = value.strip_suffix('%') {
            return percent
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|value| value.is_finite() && *value >= 0.0)
                .map(|value| StyleLength::Percent(value / 100.0));
        }
        if let Some(rem) = value.strip_suffix("rem") {
            return rem
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|value| value.is_finite() && *value >= 0.0)
                .map(|value| StyleLength::Rems(Rems(value)));
        }
        let digits = value.strip_suffix("px").unwrap_or(value).trim();
        digits
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|value| StyleLength::Px(px(value)))
    }
}

impl From<Pixels> for StyleLength {
    fn from(value: Pixels) -> StyleLength {
        StyleLength::Px(value)
    }
}

impl From<f32> for StyleLength {
    /// Logical pixels from a raw value.
    fn from(value: f32) -> StyleLength {
        StyleLength::Px(px(value))
    }
}
