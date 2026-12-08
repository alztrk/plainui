//! Unified styling engine: one reusable, const-friendly, type-safe
//! [`Style`] bag shared by every PlainUI component.
//!
//! A `Style` is plain data — all fields `Copy`, every builder a
//! `const fn` — so styles are defined once as `const`s and reused
//! across components and projects:
//!
//! ```text
//! const PRIMARY_STYLE: Style = Style::new()
//!     .bg(Color::AZURE_600)
//!     .text_color(Color::WHITE)
//!     .rounded(8.0)
//!     .px(16.0)
//!     .py(8.0);
//! ```
//!
//! (Shown as text, not a doctest: examples are compiled as part of
//! the library build via the showcase and owner-run checks.)
//!
//! Composition is field-wise: [`Style::merge`] (or `+`) lets later
//! styles override only the fields they actually set; unset fields
//! inherit. Colour fields store *references* — semantic roles or
//! palette entries — resolved against the active theme at apply
//! time, so a shared const follows theme switches instead of baking
//! in stale colours.
//!
//! Application goes through GPUI's own `Styled`/`StyleRefinement`
//! machinery and components' interactive-state refinements
//! (hover/focus/active), so PlainUI styling composes with raw GPUI
//! styling instead of replacing it. Unsupported GPUI features are
//! never faked (e.g. letter-spacing has no setter in GPUI 0.2.2 and
//! is intentionally absent here).

use crate::colors::{ColorFamily, Shade};
use crate::semantic::SemanticColor;
use crate::theme::Theme;
use crate::tokens::{ShadowLevel, Weight};
use gpui::{
    AbsoluteLength, CursorStyle, DefiniteLength, Display, Hsla, Overflow, Pixels, Rems,
    StyleRefinement, Styled, TextAlign, px,
};

mod builders;
mod color;
mod length;
mod primitives;
mod props;
pub use color::{Color, StyleColor};
pub use length::StyleLength;
pub use primitives::{
    StackingLayer, Style, StyleAlignSelf, StyleDirection, StyleFontStyle, StyleLineKind,
    StyleOverflow, StylePointerEvents, StylePosition, StyleStrikethrough, StyleTextOverflow,
    StyleTextShadow, StyleUnderline, StyleUnset, StyleVisibility, StyleWhiteSpace, StyleWordBreak,
    TextTransform, TypographyConfig, current_direction, with_direction,
};
pub use props::{PlainStyleExt, StyleProps};
