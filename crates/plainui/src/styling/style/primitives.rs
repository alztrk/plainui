//! primitives (split from `style.rs`; see the parent module docs).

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
use super::props::*;
use super::*;

/// Overflow behaviour for one axis (maps to GPUI `Overflow`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleOverflow {
    /// Content may paint outside the bounds.
    #[default]
    Visible,
    /// Content is clipped.
    Hidden,
    /// Scrollable axis.
    Scroll,
}

impl StyleOverflow {
    pub(crate) fn to_gpui(self) -> Overflow {
        match self {
            StyleOverflow::Visible => Overflow::Visible,
            StyleOverflow::Hidden => Overflow::Hidden,
            StyleOverflow::Scroll => Overflow::Scroll,
        }
    }
}

/// Font style (GPUI has no setter beyond italic/normal).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleFontStyle {
    /// Upright.
    #[default]
    Normal,
    /// Italic/oblique.
    Italic,
}

/// One reusable bag of style overrides. Every field is optional:
/// unset means "inherit whatever was there" (component variant,
/// theme, or a previously merged style); set means "override".
/// All builders are `const fn` taking logical pixel `f32`s where
/// noted, so styles work in `const` items.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Style {
    /// Background colour.
    pub background: Option<StyleColor>,
    /// Foreground (text) colour.
    pub foreground: Option<StyleColor>,
    /// Border colour.
    pub border_color: Option<StyleColor>,
    /// Uniform border width (logical px).
    pub border_width: Option<Pixels>,
    /// Top border width.
    pub border_top: Option<Pixels>,
    /// Right border width.
    pub border_right: Option<Pixels>,
    /// Bottom border width.
    pub border_bottom: Option<Pixels>,
    /// Left border width.
    pub border_left: Option<Pixels>,
    /// Uniform corner radius (logical px).
    pub radius: Option<Pixels>,
    /// Top-left corner radius.
    pub radius_tl: Option<Pixels>,
    /// Top-right corner radius.
    pub radius_tr: Option<Pixels>,
    /// Bottom-right corner radius.
    pub radius_br: Option<Pixels>,
    /// Bottom-left corner radius.
    pub radius_bl: Option<Pixels>,
    /// Padding on all sides (logical px).
    pub padding: Option<Pixels>,
    /// Horizontal padding.
    pub padding_x: Option<Pixels>,
    /// Vertical padding.
    pub padding_y: Option<Pixels>,
    /// Top padding.
    pub padding_top: Option<Pixels>,
    /// Right padding.
    pub padding_right: Option<Pixels>,
    /// Bottom padding.
    pub padding_bottom: Option<Pixels>,
    /// Left padding.
    pub padding_left: Option<Pixels>,
    /// Margin on all sides (logical px).
    pub margin: Option<Pixels>,
    /// Horizontal margin.
    pub margin_x: Option<Pixels>,
    /// Vertical margin.
    pub margin_y: Option<Pixels>,
    /// Top margin.
    pub margin_top: Option<Pixels>,
    /// Right margin.
    pub margin_right: Option<Pixels>,
    /// Bottom margin.
    pub margin_bottom: Option<Pixels>,
    /// Left margin.
    pub margin_left: Option<Pixels>,
    /// Gap between items (both axes).
    pub gap: Option<Pixels>,
    /// Row gap.
    pub row_gap: Option<Pixels>,
    /// Column gap.
    pub column_gap: Option<Pixels>,
    /// Width.
    pub width: Option<StyleLength>,
    /// Height.
    pub height: Option<StyleLength>,
    /// Minimum width.
    pub min_width: Option<StyleLength>,
    /// Minimum height.
    pub min_height: Option<StyleLength>,
    /// Maximum width.
    pub max_width: Option<StyleLength>,
    /// Maximum height.
    pub max_height: Option<StyleLength>,
    /// Aspect ratio (width / height).
    pub aspect_ratio: Option<f32>,
    /// Font family name (static; theme fonts are the usual path).
    pub font_family: Option<&'static str>,
    /// Font size (logical px).
    pub font_size: Option<Pixels>,
    /// Font weight.
    pub font_weight: Option<Weight>,
    /// Font style.
    pub font_style: Option<StyleFontStyle>,
    /// Line height (logical px).
    pub line_height: Option<Pixels>,
    /// Text alignment.
    pub text_align: Option<TextAlign>,
    /// Underline decoration (`Some(false)` explicitly clears it).
    pub underline: Option<bool>,
    /// Strikethrough decoration.
    pub strikethrough: Option<bool>,
    /// Opacity multiplier (0.0–1.0, clamped at apply time).
    pub opacity: Option<f32>,
    /// Horizontal overflow behaviour.
    pub overflow_x: Option<StyleOverflow>,
    /// Vertical overflow behaviour.
    pub overflow_y: Option<StyleOverflow>,
    /// Mouse cursor.
    pub cursor: Option<CursorStyle>,
    /// Shadow token level (colour from the theme's shadow role).
    pub shadow: Option<ShadowLevel>,
    /// Visibility: `Some(false)` hides (display none); `Some(true)`
    /// leaves display untouched.
    pub visible: Option<bool>,
    /// CSS-like visibility (wins over `visible` when both set):
    /// `Hidden` keeps layout space but does not paint;
    /// `None` is display-none (no layout, paint, hit-test, or
    /// accessibility node).
    pub visibility: Option<StyleVisibility>,
    /// Layout position kind.
    pub position: Option<StylePosition>,
    /// Inset top offset (relative shift or absolute placement).
    pub inset_top: Option<StyleLength>,
    /// Inset right offset.
    pub inset_right: Option<StyleLength>,
    /// Inset bottom offset.
    pub inset_bottom: Option<StyleLength>,
    /// Inset left offset.
    pub inset_left: Option<StyleLength>,
    /// Logical inline-start margin (maps to left under LTR;
    /// physical `margin_left` wins when both are set).
    pub margin_inline_start: Option<Pixels>,
    /// Logical inline-end margin (maps to right under LTR).
    pub margin_inline_end: Option<Pixels>,
    /// Logical inline-start padding (maps to left under LTR).
    pub padding_inline_start: Option<Pixels>,
    /// Logical inline-end padding (maps to right under LTR).
    pub padding_inline_end: Option<Pixels>,
    /// Whitespace handling (GPUI supports Normal/Nowrap only).
    pub white_space: Option<StyleWhiteSpace>,
    /// Maximum displayed lines (with truncation).
    pub line_clamp: Option<usize>,
    /// Text truncation when overflowing.
    pub text_overflow: Option<StyleTextOverflow>,
    /// Text case transform (visual only; document content and
    /// accessibility names keep the original text).
    pub text_transform: Option<TextTransform>,
    /// First-line text indent (logical px; consumed by Label).
    pub text_indent: Option<Pixels>,
    /// Whether text selection interactions are enabled
    /// (consumed by TextInput/SelectableText; default enabled).
    pub user_select: Option<bool>,
    /// Pointer-events policy for components that support it
    /// (consumed by container wrappers; `None` = hit-test
    /// transparent for the subtree root). Disabled state is a
    /// different concept and is not affected by this.
    pub pointer_events: Option<StylePointerEvents>,
    /// Stacking level among siblings (`None` = auto/source
    /// order). Negative values paint below auto siblings.
    pub z_index: Option<i32>,
    /// Layout writing direction for logical-property resolution
    /// in this subtree. Consumed by PlainUI containers (which
    /// scope it over children); ignored when applying to a raw
    /// GPUI element.
    pub direction: Option<StyleDirection>,
    /// Logical block-start margin (top in horizontal writing).
    pub margin_block_start: Option<Pixels>,
    /// Logical block-end margin (bottom).
    pub margin_block_end: Option<Pixels>,
    /// Logical block-start padding (top).
    pub padding_block_start: Option<Pixels>,
    /// Logical block-end padding (bottom).
    pub padding_block_end: Option<Pixels>,
    /// Logical inline-start border width (physical wins).
    pub border_inline_start: Option<Pixels>,
    /// Logical inline-end border width.
    pub border_inline_end: Option<Pixels>,
    /// Logical block-start border width (top).
    pub border_block_start: Option<Pixels>,
    /// Logical block-end border width (bottom).
    pub border_block_end: Option<Pixels>,
    /// Logical start-start corner radius.
    pub radius_ss: Option<Pixels>,
    /// Logical start-end corner radius.
    pub radius_se: Option<Pixels>,
    /// Logical end-start corner radius.
    pub radius_es: Option<Pixels>,
    /// Logical end-end corner radius.
    pub radius_ee: Option<Pixels>,
    /// Logical inline-start inset.
    pub inset_inline_start: Option<StyleLength>,
    /// Logical inline-end inset.
    pub inset_inline_end: Option<StyleLength>,
    /// Logical block-start inset (top).
    pub inset_block_start: Option<StyleLength>,
    /// Logical block-end inset (bottom).
    pub inset_block_end: Option<StyleLength>,
    /// Auto left margin (absorbs free space in flex layout).
    pub margin_left_auto: Option<bool>,
    /// Auto right margin.
    pub margin_right_auto: Option<bool>,
    /// Auto top margin.
    pub margin_top_auto: Option<bool>,
    /// Auto bottom margin.
    pub margin_bottom_auto: Option<bool>,
    /// Cross-axis self alignment within a flex/grid parent.
    pub align_self: Option<StyleAlignSelf>,
    /// Inline-axis self alignment within a grid parent
    /// (`justify-self`).
    pub justify_self: Option<StyleAlignSelf>,
    /// Extra advance after each glyph cluster (logical px).
    pub letter_spacing: Option<Pixels>,
    /// Extra advance after each space (logical px).
    pub word_spacing: Option<Pixels>,
    /// Ordered fallback font families (static names).
    pub font_fallbacks: Option<&'static [&'static str]>,
    /// Offset text shadow.
    pub text_shadow: Option<StyleTextShadow>,
    /// Overline decoration.
    pub overline: Option<StyleUnderline>,
    /// Explicit underline style (wins over the `underline` bool).
    pub underline_style: Option<StyleUnderline>,
    /// Explicit strikethrough style (wins over the bool).
    pub strikethrough_style: Option<StyleStrikethrough>,
    /// Word-breaking behaviour.
    pub word_break: Option<StyleWordBreak>,
    /// Property groups explicitly unset by this style (see
    /// [`StyleUnset`]). Unset fields resolve to "no value at this
    /// precedence level" — lower-precedence values do not
    /// resurface, unlike an unspecified field.
    pub unset_mask: u32,
    /// Scroll-target margin top (consumed by scroll-into-view
    /// helpers; does not affect layout margins).
    pub scroll_margin_top: Option<StyleLength>,
    /// Scroll-target margin right.
    pub scroll_margin_right: Option<StyleLength>,
    /// Scroll-target margin bottom.
    pub scroll_margin_bottom: Option<StyleLength>,
    /// Scroll-target margin left.
    pub scroll_margin_left: Option<StyleLength>,
    /// Logical inline-start scroll margin.
    pub scroll_margin_inline_start: Option<StyleLength>,
    /// Logical inline-end scroll margin.
    pub scroll_margin_inline_end: Option<StyleLength>,
    /// Logical block-start scroll margin.
    pub scroll_margin_block_start: Option<StyleLength>,
    /// Logical block-end scroll margin.
    pub scroll_margin_block_end: Option<StyleLength>,
}

/// A property group that [`Style::unset`] can explicitly clear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StyleUnset {
    /// `width`.
    Width,
    /// `height`.
    Height,
    /// `min_width` + `min_height`.
    MinSize,
    /// `max_width` + `max_height`.
    MaxSize,
    /// All padding fields.
    Padding,
    /// All margin fields (incl. auto margins).
    Margin,
    /// `background`.
    Background,
    /// `foreground`.
    Foreground,
    /// `border_color`.
    BorderColor,
    /// All border widths.
    BorderWidth,
    /// All corner radii.
    Radius,
    /// `font_size`.
    FontSize,
    /// `letter_spacing` + `word_spacing`.
    Spacing,
    /// `gap` + row/column gaps.
    Gap,
    /// `overflow_x/y`.
    Overflow,
    /// `z_index`.
    ZIndex,
    /// `opacity`.
    Opacity,
}

impl StyleUnset {
    pub(crate) const fn bit(self) -> u32 {
        match self {
            StyleUnset::Width => 1 << 0,
            StyleUnset::Height => 1 << 1,
            StyleUnset::MinSize => 1 << 2,
            StyleUnset::MaxSize => 1 << 3,
            StyleUnset::Padding => 1 << 4,
            StyleUnset::Margin => 1 << 5,
            StyleUnset::Background => 1 << 6,
            StyleUnset::Foreground => 1 << 7,
            StyleUnset::BorderColor => 1 << 8,
            StyleUnset::BorderWidth => 1 << 9,
            StyleUnset::Radius => 1 << 10,
            StyleUnset::FontSize => 1 << 11,
            StyleUnset::Spacing => 1 << 12,
            StyleUnset::Gap => 1 << 13,
            StyleUnset::Overflow => 1 << 14,
            StyleUnset::ZIndex => 1 << 15,
            StyleUnset::Opacity => 1 << 16,
        }
    }
}

/// Decoration line kind for under/overlines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleLineKind {
    /// Single solid line.
    #[default]
    Solid,
    /// Double line.
    Double,
    /// Dotted line.
    Dotted,
    /// Dashed line.
    Dashed,
    /// Wavy line.
    Wavy,
}

impl StyleLineKind {
    pub(crate) fn to_gpui(self) -> gpui::DecorationLineStyle {
        match self {
            StyleLineKind::Solid => gpui::DecorationLineStyle::Solid,
            StyleLineKind::Double => gpui::DecorationLineStyle::Double,
            StyleLineKind::Dotted => gpui::DecorationLineStyle::Dotted,
            StyleLineKind::Dashed => gpui::DecorationLineStyle::Dashed,
            StyleLineKind::Wavy => gpui::DecorationLineStyle::Wavy,
        }
    }
}

/// Explicit underline/overline style (theme-resolved colour).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StyleUnderline {
    /// Thickness (logical px).
    pub thickness: f32,
    /// Colour (`None` = text colour).
    pub color: Option<StyleColor>,
    /// Line kind.
    pub kind: StyleLineKind,
}

impl StyleUnderline {
    /// Solid underline of `thickness` px in the text colour.
    #[must_use]
    pub const fn new(thickness: f32) -> StyleUnderline {
        StyleUnderline {
            thickness,
            color: None,
            kind: StyleLineKind::Solid,
        }
    }

    /// Colour override.
    #[must_use]
    pub const fn color(mut self, color: StyleColor) -> StyleUnderline {
        self.color = Some(color);
        self
    }

    /// Thickness override (logical px).
    #[must_use]
    pub const fn thickness(mut self, value: f32) -> StyleUnderline {
        self.thickness = value.max(0.0);
        self
    }

    /// Line-kind override.
    #[must_use]
    pub const fn kind(mut self, kind: StyleLineKind) -> StyleUnderline {
        self.kind = kind;
        self
    }

    pub(crate) fn to_gpui(self, theme: &Theme, fallback: Hsla) -> gpui::UnderlineStyle {
        gpui::UnderlineStyle {
            thickness: px(self.thickness.max(0.0)),
            color: Some(
                self.color
                    .map(|color| color.resolve(theme))
                    .unwrap_or(fallback),
            ),
            wavy: self.kind == StyleLineKind::Wavy,
            line_style: self.kind.to_gpui(),
        }
    }
}

/// Explicit strikethrough style.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StyleStrikethrough {
    /// Thickness (logical px).
    pub thickness: f32,
    /// Colour (`None` = text colour).
    pub color: Option<StyleColor>,
}

impl StyleStrikethrough {
    /// Solid strikethrough of `thickness` px in the text colour.
    #[must_use]
    pub const fn new(thickness: f32) -> StyleStrikethrough {
        StyleStrikethrough {
            thickness,
            color: None,
        }
    }

    /// Colour override.
    #[must_use]
    pub const fn color(mut self, color: StyleColor) -> StyleStrikethrough {
        self.color = Some(color);
        self
    }

    /// Thickness override (logical px).
    #[must_use]
    pub const fn thickness(mut self, value: f32) -> StyleStrikethrough {
        self.thickness = value.max(0.0);
        self
    }

    pub(crate) fn to_gpui(self, theme: &Theme, fallback: Hsla) -> gpui::StrikethroughStyle {
        gpui::StrikethroughStyle {
            thickness: px(self.thickness.max(0.0)),
            color: Some(
                self.color
                    .map(|color| color.resolve(theme))
                    .unwrap_or(fallback),
            ),
        }
    }
}

/// Offset text shadow (theme-resolved colour).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StyleTextShadow {
    /// Colour (`None` = text colour).
    pub color: Option<StyleColor>,
    /// Horizontal offset (logical px, may be negative).
    pub offset_x: f32,
    /// Vertical offset (logical px, may be negative).
    pub offset_y: f32,
    /// Blur radius (logical px; 0 = crisp offset shadow).
    pub blur_radius: f32,
}

impl StyleTextShadow {
    /// Shadow with explicit offsets and no blur.
    #[must_use]
    pub const fn new(offset_x: f32, offset_y: f32) -> StyleTextShadow {
        StyleTextShadow {
            color: None,
            offset_x,
            offset_y,
            blur_radius: 0.0,
        }
    }

    /// Colour override.
    #[must_use]
    pub const fn color(mut self, color: StyleColor) -> StyleTextShadow {
        self.color = Some(color);
        self
    }

    /// Horizontal offset override (logical px).
    #[must_use]
    pub const fn offset_x(mut self, value: f32) -> StyleTextShadow {
        self.offset_x = value;
        self
    }

    /// Vertical offset override (logical px).
    #[must_use]
    pub const fn offset_y(mut self, value: f32) -> StyleTextShadow {
        self.offset_y = value;
        self
    }

    /// Blur radius override (logical px).
    #[must_use]
    pub const fn blur(mut self, radius: f32) -> StyleTextShadow {
        self.blur_radius = radius.max(0.0);
        self
    }

    pub(crate) fn to_gpui(self, theme: &Theme, fallback: Hsla) -> gpui::TextShadowStyle {
        gpui::TextShadowStyle {
            color: Some(
                self.color
                    .map(|color| color.resolve(theme))
                    .unwrap_or(fallback),
            ),
            offset_x: px(self.offset_x),
            offset_y: px(self.offset_y),
            blur_radius: px(self.blur_radius.max(0.0)),
        }
    }
}

/// Word-breaking behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleWordBreak {
    /// Normal UAX #14 opportunities; overlong words break.
    #[default]
    Normal,
    /// Break anywhere when the line overflows.
    BreakAll,
    /// Never break inside words (long words overflow the line).
    KeepAll,
    /// Like Normal, but overlong words break.
    BreakWord,
}

impl StyleWordBreak {
    pub(crate) fn to_gpui(self) -> gpui::WordBreak {
        match self {
            StyleWordBreak::Normal => gpui::WordBreak::Normal,
            StyleWordBreak::BreakAll => gpui::WordBreak::BreakAll,
            StyleWordBreak::KeepAll => gpui::WordBreak::KeepAll,
            StyleWordBreak::BreakWord => gpui::WordBreak::BreakWord,
        }
    }
}

/// Reusable typography configuration (immutable, const-friendly):
/// applies a coherent set of text properties onto any [`Style`].
/// Consumed by every text-rendering component through the shared
/// style engine — not Label-only.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TypographyConfig {
    /// Font family name.
    pub font_family: Option<&'static str>,
    /// Ordered fallback families.
    pub font_fallbacks: Option<&'static [&'static str]>,
    /// Font size (logical px).
    pub font_size: Option<Pixels>,
    /// Letter spacing (logical px).
    pub letter_spacing: Option<Pixels>,
    /// Word spacing (logical px).
    pub word_spacing: Option<Pixels>,
    /// Whitespace handling.
    pub white_space: Option<StyleWhiteSpace>,
    /// Word-breaking behaviour.
    pub word_break: Option<StyleWordBreak>,
    /// Maximum displayed lines.
    pub line_clamp: Option<usize>,
    /// Text overflow mode.
    pub text_overflow: Option<StyleTextOverflow>,
}

impl TypographyConfig {
    /// Empty config (no overrides).
    pub const fn new() -> TypographyConfig {
        TypographyConfig {
            font_family: None,
            font_fallbacks: None,
            font_size: None,
            letter_spacing: None,
            word_spacing: None,
            white_space: None,
            word_break: None,
            line_clamp: None,
            text_overflow: None,
        }
    }

    /// Font family name.
    #[must_use]
    pub const fn font_family(mut self, family: &'static str) -> TypographyConfig {
        self.font_family = Some(family);
        self
    }

    /// Ordered fallback families.
    #[must_use]
    pub const fn font_fallbacks(mut self, fallbacks: &'static [&'static str]) -> TypographyConfig {
        self.font_fallbacks = Some(fallbacks);
        self
    }

    /// Font size (logical px).
    #[must_use]
    pub const fn font_size(mut self, value: f32) -> TypographyConfig {
        self.font_size = Some(px(value));
        self
    }

    /// Letter spacing (logical px; negative tightens).
    #[must_use]
    pub const fn letter_spacing(mut self, value: f32) -> TypographyConfig {
        self.letter_spacing = Some(px(value));
        self
    }

    /// Word spacing (logical px; negative tightens).
    #[must_use]
    pub const fn word_spacing(mut self, value: f32) -> TypographyConfig {
        self.word_spacing = Some(px(value));
        self
    }

    /// Whitespace handling.
    #[must_use]
    pub const fn white_space(mut self, white_space: StyleWhiteSpace) -> TypographyConfig {
        self.white_space = Some(white_space);
        self
    }

    /// Word-breaking behaviour.
    #[must_use]
    pub const fn word_break(mut self, word_break: StyleWordBreak) -> TypographyConfig {
        self.word_break = Some(word_break);
        self
    }

    /// Maximum displayed lines.
    #[must_use]
    pub const fn line_clamp(mut self, lines: usize) -> TypographyConfig {
        self.line_clamp = Some(if lines == 0 { 1 } else { lines });
        self
    }

    /// Text overflow mode.
    #[must_use]
    pub const fn text_overflow(mut self, overflow: StyleTextOverflow) -> TypographyConfig {
        self.text_overflow = Some(overflow);
        self
    }

    /// Apply onto a base style (set fields win per-field).
    #[must_use]
    pub fn apply_to(self, mut style: Style) -> Style {
        if let Some(family) = self.font_family {
            style = style.font_family(family);
        }
        if let Some(fallbacks) = self.font_fallbacks {
            style.font_fallbacks = Some(fallbacks);
        }
        if let Some(size) = self.font_size {
            style.font_size = Some(size);
        }
        if let Some(spacing) = self.letter_spacing {
            style.letter_spacing = Some(spacing);
        }
        if let Some(spacing) = self.word_spacing {
            style.word_spacing = Some(spacing);
        }
        if let Some(white_space) = self.white_space {
            style = style.white_space(white_space);
        }
        if let Some(word_break) = self.word_break {
            style.word_break = Some(word_break);
        }
        if let Some(clamp) = self.line_clamp {
            style = style.line_clamp(clamp);
        }
        if let Some(overflow) = self.text_overflow {
            style = style.text_overflow(overflow);
        }
        style
    }
}

/// CSS-like visibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleVisibility {
    /// Painted normally (default).
    #[default]
    Visible,
    /// Layout space kept; not painted, not hit-tested, hidden
    /// from accessibility. Opacity-0 is *not* the same thing.
    Hidden,
    /// Display-none: no layout, paint, hit-testing, or
    /// accessibility node.
    None,
}

/// Layout position kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StylePosition {
    /// Offset relative to normal layout position (default).
    #[default]
    Relative,
    /// Removed from flow; placed against the nearest positioned
    /// ancestor (or the root).
    Absolute,
    /// Removed from flow; pinned to the window viewport.
    /// True viewport pinning is performed by PlainUI's fixed
    /// positioning elements; on a raw GPUI element this lays out
    /// as absolute.
    Fixed,
    /// In flow normally; pinned within its scroll container when
    /// the inset threshold is reached. True pinning is performed
    /// by PlainUI's sticky elements; on a raw GPUI element this
    /// lays out as relative.
    Sticky,
    /// Normal flow; insets are ignored.
    Static,
}

/// Whitespace handling (see `.dev/docs/CSS_COVERAGE.md` for the exact
/// per-mode semantics, including which modes collapse).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleWhiteSpace {
    /// Collapsed whitespace, soft wrapping.
    #[default]
    Normal,
    /// No wrapping; whitespace preserved.
    NoWrap,
    /// Whitespace preserved, no wrapping (newlines break).
    Pre,
    /// Whitespace preserved, soft wrapping allowed.
    PreWrap,
    /// Horizontal whitespace collapsed, newlines preserved.
    PreLine,
    /// Like PreWrap, breaks also allowed inside space runs.
    BreakSpaces,
}

impl StyleWhiteSpace {
    pub(crate) fn to_gpui(self) -> gpui::WhiteSpace {
        match self {
            StyleWhiteSpace::Normal => gpui::WhiteSpace::Normal,
            StyleWhiteSpace::NoWrap => gpui::WhiteSpace::Nowrap,
            StyleWhiteSpace::Pre => gpui::WhiteSpace::Pre,
            StyleWhiteSpace::PreWrap => gpui::WhiteSpace::PreWrap,
            StyleWhiteSpace::PreLine => gpui::WhiteSpace::PreLine,
            StyleWhiteSpace::BreakSpaces => gpui::WhiteSpace::BreakSpaces,
        }
    }
}

/// Text truncation mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleTextOverflow {
    /// Hard clip at the line end.
    Clip,
    /// Ellipsis truncation.
    #[default]
    Ellipsis,
}

/// Visual text case transform (document content unchanged).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TextTransform {
    /// No transform.
    #[default]
    None,
    /// Uppercase (Unicode-aware).
    Uppercase,
    /// Lowercase (Unicode-aware).
    Lowercase,
    /// Capitalize first letter of each word.
    Capitalize,
}

impl TextTransform {
    /// Apply the transform to display text.
    #[must_use]
    pub fn apply(self, text: &str) -> String {
        match self {
            TextTransform::None => text.to_string(),
            TextTransform::Uppercase => text.to_uppercase(),
            TextTransform::Lowercase => text.to_lowercase(),
            TextTransform::Capitalize => {
                let mut out = String::with_capacity(text.len());
                let mut word_start = true;
                for ch in text.chars() {
                    if ch.is_whitespace() {
                        word_start = true;
                        out.push(ch);
                    } else if word_start {
                        out.extend(ch.to_uppercase());
                        word_start = false;
                    } else {
                        out.push(ch);
                    }
                }
                out
            }
        }
    }
}

/// Pointer-events policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StylePointerEvents {
    /// Hit testing normal (default).
    #[default]
    Auto,
    /// The element (and, for container wrappers, its subtree
    /// root) does not participate in hit testing. Keyboard and
    /// accessibility interaction are unaffected.
    None,
}

/// Cross-axis self alignment (flex/grid item).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleAlignSelf {
    /// Inherit the parent's alignment (default).
    #[default]
    Auto,
    /// Cross-axis start.
    Start,
    /// Cross-axis end.
    End,
    /// Centered.
    Center,
    /// Stretched to fill.
    Stretch,
    /// Text baseline.
    Baseline,
}

impl StyleAlignSelf {
    pub(crate) fn to_gpui(self) -> Option<gpui::AlignItems> {
        match self {
            StyleAlignSelf::Auto => None,
            StyleAlignSelf::Start => Some(gpui::AlignItems::Start),
            StyleAlignSelf::End => Some(gpui::AlignItems::End),
            StyleAlignSelf::Center => Some(gpui::AlignItems::Center),
            StyleAlignSelf::Stretch => Some(gpui::AlignItems::Stretch),
            StyleAlignSelf::Baseline => Some(gpui::AlignItems::Baseline),
        }
    }
}

/// Layout writing direction for logical-property resolution.
/// Horizontal writing mode is assumed: block axis = vertical
/// (top/bottom), inline axis flips with direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleDirection {
    /// Left-to-right inline progression (default).
    #[default]
    Ltr,
    /// Right-to-left inline progression.
    Rtl,
}

thread_local! {
    static DIRECTION_STACK: std::cell::RefCell<Vec<StyleDirection>> =
        std::cell::RefCell::new(Vec::new());
}

/// Run `f` with `direction` as the current logical direction
/// (used by PlainUI containers while converting children).
pub fn with_direction<R>(direction: StyleDirection, f: impl FnOnce() -> R) -> R {
    DIRECTION_STACK.with(|stack| stack.borrow_mut().push(direction));
    let result = f();
    DIRECTION_STACK.with(|stack| {
        stack.borrow_mut().pop();
    });
    result
}

/// The currently scoped layout direction (LTR outside scopes).
#[must_use]
pub fn current_direction() -> StyleDirection {
    DIRECTION_STACK.with(|stack| {
        stack
            .borrow()
            .last()
            .copied()
            .unwrap_or(StyleDirection::Ltr)
    })
}

pub(super) fn inline_start_is_left() -> bool {
    current_direction() == StyleDirection::Ltr
}

/// Named stacking levels for `Style::layer` (shared policy —
/// components must not invent private z constants).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StackingLayer {
    /// Normal content flow in source order.
    #[default]
    Content,
    /// Slightly raised content (cards, sticky headers).
    Raised,
    /// Floating chrome (docks, floating actions).
    Floating,
    /// Popovers and anchored panels.
    Popover,
    /// Dropdown menus.
    Dropdown,
    /// Tooltips (above popovers, below modal surfaces).
    Tooltip,
    /// Modal backdrop.
    ModalBackdrop,
    /// Modal content.
    Modal,
    /// Toasts / notifications.
    Toast,
    /// Above everything managed (top-level alerts).
    Top,
}

impl StackingLayer {
    /// The z-index value for this layer.
    #[must_use]
    pub const fn z(self) -> i32 {
        match self {
            StackingLayer::Content => 0,
            StackingLayer::Raised => 10,
            StackingLayer::Floating => 100,
            StackingLayer::Popover => 200,
            StackingLayer::Dropdown => 210,
            StackingLayer::Tooltip => 300,
            StackingLayer::ModalBackdrop => 400,
            StackingLayer::Modal => 410,
            StackingLayer::Toast => 500,
            StackingLayer::Top => 1000,
        }
    }

    /// Parse a TOML layer name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<StackingLayer> {
        Some(
            match name.trim().to_lowercase().replace('-', "_").as_str() {
                "content" | "auto" => StackingLayer::Content,
                "raised" => StackingLayer::Raised,
                "floating" => StackingLayer::Floating,
                "popover" => StackingLayer::Popover,
                "dropdown" => StackingLayer::Dropdown,
                "tooltip" => StackingLayer::Tooltip,
                "modal_backdrop" | "backdrop" => StackingLayer::ModalBackdrop,
                "modal" => StackingLayer::Modal,
                "toast" => StackingLayer::Toast,
                "top" => StackingLayer::Top,
                _ => return None,
            },
        )
    }
}
