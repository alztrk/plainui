//! builders (split from `style.rs`; see the parent module docs).

use crate::semantic::SemanticColor;
use crate::theme::Theme;
use crate::tokens::{ShadowLevel, Weight};
use gpui::{
    AbsoluteLength, CursorStyle, DefiniteLength, Display, Pixels, Rems, StyleRefinement, Styled,
    TextAlign, px,
};

use super::color::*;
use super::length::*;
use super::primitives::*;

impl Style {
    /// Empty style (no overrides).
    #[must_use]
    #[allow(clippy::too_many_lines)] // exhaustive all-None field initialization
    pub const fn new() -> Style {
        Style {
            background: None,
            foreground: None,
            border_color: None,
            border_width: None,
            border_top: None,
            border_right: None,
            border_bottom: None,
            border_left: None,
            radius: None,
            radius_tl: None,
            radius_tr: None,
            radius_br: None,
            radius_bl: None,
            padding: None,
            padding_x: None,
            padding_y: None,
            padding_top: None,
            padding_right: None,
            padding_bottom: None,
            padding_left: None,
            margin: None,
            margin_x: None,
            margin_y: None,
            margin_top: None,
            margin_right: None,
            margin_bottom: None,
            margin_left: None,
            gap: None,
            row_gap: None,
            column_gap: None,
            width: None,
            height: None,
            min_width: None,
            min_height: None,
            max_width: None,
            max_height: None,
            aspect_ratio: None,
            font_family: None,
            font_size: None,
            font_weight: None,
            font_style: None,
            line_height: None,
            text_align: None,
            underline: None,
            strikethrough: None,
            opacity: None,
            overflow_x: None,
            overflow_y: None,
            cursor: None,
            shadow: None,
            visible: None,
            visibility: None,
            position: None,
            inset_top: None,
            inset_right: None,
            inset_bottom: None,
            inset_left: None,
            margin_inline_start: None,
            margin_inline_end: None,
            padding_inline_start: None,
            padding_inline_end: None,
            white_space: None,
            line_clamp: None,
            text_overflow: None,
            text_transform: None,
            text_indent: None,
            user_select: None,
            pointer_events: None,
            z_index: None,
            direction: None,
            margin_block_start: None,
            margin_block_end: None,
            padding_block_start: None,
            padding_block_end: None,
            border_inline_start: None,
            border_inline_end: None,
            border_block_start: None,
            border_block_end: None,
            radius_ss: None,
            radius_se: None,
            radius_es: None,
            radius_ee: None,
            inset_inline_start: None,
            inset_inline_end: None,
            inset_block_start: None,
            inset_block_end: None,
            margin_left_auto: None,
            margin_right_auto: None,
            margin_top_auto: None,
            margin_bottom_auto: None,
            align_self: None,
            justify_self: None,
            letter_spacing: None,
            word_spacing: None,
            font_fallbacks: None,
            text_shadow: None,
            overline: None,
            underline_style: None,
            strikethrough_style: None,
            word_break: None,
            unset_mask: 0,
            scroll_margin_top: None,
            scroll_margin_right: None,
            scroll_margin_bottom: None,
            scroll_margin_left: None,
            scroll_margin_inline_start: None,
            scroll_margin_inline_end: None,
            scroll_margin_block_start: None,
            scroll_margin_block_end: None,
        }
    }

    /// Merge `other` over `self`: fields set in `other` win, fields
    /// unset in `other` keep `self`'s values.
    #[must_use]
    #[allow(clippy::too_many_lines)] // per-field merge table over every Style field
    pub const fn merge(self, other: Style) -> Style {
        let mut merged = Style {
            background: match other.background {
                Some(v) => Some(v),
                None => self.background,
            },
            foreground: match other.foreground {
                Some(v) => Some(v),
                None => self.foreground,
            },
            border_color: match other.border_color {
                Some(v) => Some(v),
                None => self.border_color,
            },
            border_width: match other.border_width {
                Some(v) => Some(v),
                None => self.border_width,
            },
            border_top: match other.border_top {
                Some(v) => Some(v),
                None => self.border_top,
            },
            border_right: match other.border_right {
                Some(v) => Some(v),
                None => self.border_right,
            },
            border_bottom: match other.border_bottom {
                Some(v) => Some(v),
                None => self.border_bottom,
            },
            border_left: match other.border_left {
                Some(v) => Some(v),
                None => self.border_left,
            },
            radius: match other.radius {
                Some(v) => Some(v),
                None => self.radius,
            },
            radius_tl: match other.radius_tl {
                Some(v) => Some(v),
                None => self.radius_tl,
            },
            radius_tr: match other.radius_tr {
                Some(v) => Some(v),
                None => self.radius_tr,
            },
            radius_br: match other.radius_br {
                Some(v) => Some(v),
                None => self.radius_br,
            },
            radius_bl: match other.radius_bl {
                Some(v) => Some(v),
                None => self.radius_bl,
            },
            padding: match other.padding {
                Some(v) => Some(v),
                None => self.padding,
            },
            padding_x: match other.padding_x {
                Some(v) => Some(v),
                None => self.padding_x,
            },
            padding_y: match other.padding_y {
                Some(v) => Some(v),
                None => self.padding_y,
            },
            padding_top: match other.padding_top {
                Some(v) => Some(v),
                None => self.padding_top,
            },
            padding_right: match other.padding_right {
                Some(v) => Some(v),
                None => self.padding_right,
            },
            padding_bottom: match other.padding_bottom {
                Some(v) => Some(v),
                None => self.padding_bottom,
            },
            padding_left: match other.padding_left {
                Some(v) => Some(v),
                None => self.padding_left,
            },
            margin: match other.margin {
                Some(v) => Some(v),
                None => self.margin,
            },
            margin_x: match other.margin_x {
                Some(v) => Some(v),
                None => self.margin_x,
            },
            margin_y: match other.margin_y {
                Some(v) => Some(v),
                None => self.margin_y,
            },
            margin_top: match other.margin_top {
                Some(v) => Some(v),
                None => self.margin_top,
            },
            margin_right: match other.margin_right {
                Some(v) => Some(v),
                None => self.margin_right,
            },
            margin_bottom: match other.margin_bottom {
                Some(v) => Some(v),
                None => self.margin_bottom,
            },
            margin_left: match other.margin_left {
                Some(v) => Some(v),
                None => self.margin_left,
            },
            gap: match other.gap {
                Some(v) => Some(v),
                None => self.gap,
            },
            row_gap: match other.row_gap {
                Some(v) => Some(v),
                None => self.row_gap,
            },
            column_gap: match other.column_gap {
                Some(v) => Some(v),
                None => self.column_gap,
            },
            width: match other.width {
                Some(v) => Some(v),
                None => self.width,
            },
            height: match other.height {
                Some(v) => Some(v),
                None => self.height,
            },
            min_width: match other.min_width {
                Some(v) => Some(v),
                None => self.min_width,
            },
            min_height: match other.min_height {
                Some(v) => Some(v),
                None => self.min_height,
            },
            max_width: match other.max_width {
                Some(v) => Some(v),
                None => self.max_width,
            },
            max_height: match other.max_height {
                Some(v) => Some(v),
                None => self.max_height,
            },
            aspect_ratio: match other.aspect_ratio {
                Some(v) => Some(v),
                None => self.aspect_ratio,
            },
            font_family: match other.font_family {
                Some(v) => Some(v),
                None => self.font_family,
            },
            font_size: match other.font_size {
                Some(v) => Some(v),
                None => self.font_size,
            },
            font_weight: match other.font_weight {
                Some(v) => Some(v),
                None => self.font_weight,
            },
            font_style: match other.font_style {
                Some(v) => Some(v),
                None => self.font_style,
            },
            line_height: match other.line_height {
                Some(v) => Some(v),
                None => self.line_height,
            },
            text_align: match other.text_align {
                Some(v) => Some(v),
                None => self.text_align,
            },
            underline: match other.underline {
                Some(v) => Some(v),
                None => self.underline,
            },
            strikethrough: match other.strikethrough {
                Some(v) => Some(v),
                None => self.strikethrough,
            },
            opacity: match other.opacity {
                Some(v) => Some(v),
                None => self.opacity,
            },
            overflow_x: match other.overflow_x {
                Some(v) => Some(v),
                None => self.overflow_x,
            },
            overflow_y: match other.overflow_y {
                Some(v) => Some(v),
                None => self.overflow_y,
            },
            cursor: match other.cursor {
                Some(v) => Some(v),
                None => self.cursor,
            },
            shadow: match other.shadow {
                Some(v) => Some(v),
                None => self.shadow,
            },
            visible: match other.visible {
                Some(v) => Some(v),
                None => self.visible,
            },
            visibility: match other.visibility {
                Some(v) => Some(v),
                None => self.visibility,
            },
            position: match other.position {
                Some(v) => Some(v),
                None => self.position,
            },
            inset_top: match other.inset_top {
                Some(v) => Some(v),
                None => self.inset_top,
            },
            inset_right: match other.inset_right {
                Some(v) => Some(v),
                None => self.inset_right,
            },
            inset_bottom: match other.inset_bottom {
                Some(v) => Some(v),
                None => self.inset_bottom,
            },
            inset_left: match other.inset_left {
                Some(v) => Some(v),
                None => self.inset_left,
            },
            margin_inline_start: match other.margin_inline_start {
                Some(v) => Some(v),
                None => self.margin_inline_start,
            },
            margin_inline_end: match other.margin_inline_end {
                Some(v) => Some(v),
                None => self.margin_inline_end,
            },
            padding_inline_start: match other.padding_inline_start {
                Some(v) => Some(v),
                None => self.padding_inline_start,
            },
            padding_inline_end: match other.padding_inline_end {
                Some(v) => Some(v),
                None => self.padding_inline_end,
            },
            white_space: match other.white_space {
                Some(v) => Some(v),
                None => self.white_space,
            },
            line_clamp: match other.line_clamp {
                Some(v) => Some(v),
                None => self.line_clamp,
            },
            text_overflow: match other.text_overflow {
                Some(v) => Some(v),
                None => self.text_overflow,
            },
            text_transform: match other.text_transform {
                Some(v) => Some(v),
                None => self.text_transform,
            },
            text_indent: match other.text_indent {
                Some(v) => Some(v),
                None => self.text_indent,
            },
            user_select: match other.user_select {
                Some(v) => Some(v),
                None => self.user_select,
            },
            pointer_events: match other.pointer_events {
                Some(v) => Some(v),
                None => self.pointer_events,
            },
            z_index: match other.z_index {
                Some(v) => Some(v),
                None => self.z_index,
            },
            direction: match other.direction {
                Some(v) => Some(v),
                None => self.direction,
            },
            margin_block_start: match other.margin_block_start {
                Some(v) => Some(v),
                None => self.margin_block_start,
            },
            margin_block_end: match other.margin_block_end {
                Some(v) => Some(v),
                None => self.margin_block_end,
            },
            padding_block_start: match other.padding_block_start {
                Some(v) => Some(v),
                None => self.padding_block_start,
            },
            padding_block_end: match other.padding_block_end {
                Some(v) => Some(v),
                None => self.padding_block_end,
            },
            border_inline_start: match other.border_inline_start {
                Some(v) => Some(v),
                None => self.border_inline_start,
            },
            border_inline_end: match other.border_inline_end {
                Some(v) => Some(v),
                None => self.border_inline_end,
            },
            border_block_start: match other.border_block_start {
                Some(v) => Some(v),
                None => self.border_block_start,
            },
            border_block_end: match other.border_block_end {
                Some(v) => Some(v),
                None => self.border_block_end,
            },
            radius_ss: match other.radius_ss {
                Some(v) => Some(v),
                None => self.radius_ss,
            },
            radius_se: match other.radius_se {
                Some(v) => Some(v),
                None => self.radius_se,
            },
            radius_es: match other.radius_es {
                Some(v) => Some(v),
                None => self.radius_es,
            },
            radius_ee: match other.radius_ee {
                Some(v) => Some(v),
                None => self.radius_ee,
            },
            inset_inline_start: match other.inset_inline_start {
                Some(v) => Some(v),
                None => self.inset_inline_start,
            },
            inset_inline_end: match other.inset_inline_end {
                Some(v) => Some(v),
                None => self.inset_inline_end,
            },
            inset_block_start: match other.inset_block_start {
                Some(v) => Some(v),
                None => self.inset_block_start,
            },
            inset_block_end: match other.inset_block_end {
                Some(v) => Some(v),
                None => self.inset_block_end,
            },
            margin_left_auto: match other.margin_left_auto {
                Some(v) => Some(v),
                None => self.margin_left_auto,
            },
            margin_right_auto: match other.margin_right_auto {
                Some(v) => Some(v),
                None => self.margin_right_auto,
            },
            margin_top_auto: match other.margin_top_auto {
                Some(v) => Some(v),
                None => self.margin_top_auto,
            },
            margin_bottom_auto: match other.margin_bottom_auto {
                Some(v) => Some(v),
                None => self.margin_bottom_auto,
            },
            align_self: match other.align_self {
                Some(v) => Some(v),
                None => self.align_self,
            },
            justify_self: match other.justify_self {
                Some(v) => Some(v),
                None => self.justify_self,
            },
            letter_spacing: match other.letter_spacing {
                Some(v) => Some(v),
                None => self.letter_spacing,
            },
            word_spacing: match other.word_spacing {
                Some(v) => Some(v),
                None => self.word_spacing,
            },
            font_fallbacks: match other.font_fallbacks {
                Some(v) => Some(v),
                None => self.font_fallbacks,
            },
            text_shadow: match other.text_shadow {
                Some(v) => Some(v),
                None => self.text_shadow,
            },
            overline: match other.overline {
                Some(v) => Some(v),
                None => self.overline,
            },
            underline_style: match other.underline_style {
                Some(v) => Some(v),
                None => self.underline_style,
            },
            strikethrough_style: match other.strikethrough_style {
                Some(v) => Some(v),
                None => self.strikethrough_style,
            },
            word_break: match other.word_break {
                Some(v) => Some(v),
                None => self.word_break,
            },
            unset_mask: self.unset_mask | other.unset_mask,
            scroll_margin_top: match other.scroll_margin_top {
                Some(v) => Some(v),
                None => self.scroll_margin_top,
            },
            scroll_margin_right: match other.scroll_margin_right {
                Some(v) => Some(v),
                None => self.scroll_margin_right,
            },
            scroll_margin_bottom: match other.scroll_margin_bottom {
                Some(v) => Some(v),
                None => self.scroll_margin_bottom,
            },
            scroll_margin_left: match other.scroll_margin_left {
                Some(v) => Some(v),
                None => self.scroll_margin_left,
            },
            scroll_margin_inline_start: match other.scroll_margin_inline_start {
                Some(v) => Some(v),
                None => self.scroll_margin_inline_start,
            },
            scroll_margin_inline_end: match other.scroll_margin_inline_end {
                Some(v) => Some(v),
                None => self.scroll_margin_inline_end,
            },
            scroll_margin_block_start: match other.scroll_margin_block_start {
                Some(v) => Some(v),
                None => self.scroll_margin_block_start,
            },
            scroll_margin_block_end: match other.scroll_margin_block_end {
                Some(v) => Some(v),
                None => self.scroll_margin_block_end,
            },
        };
        // Explicit unsets in `other` clear lower-precedence values
        // (they do not resurface), and the merged mask retains
        // only groups that are still unset after the merge.
        merged = merged.apply_unset_mask(other.unset_mask);
        merged.prune_unset_mask()
    }

    /// Clear the fields selected by `mask` (see [`StyleUnset`]).
    #[must_use]
    pub const fn apply_unset_mask(mut self, mask: u32) -> Style {
        if mask & StyleUnset::Width.bit() != 0 {
            self.width = None;
        }
        if mask & StyleUnset::Height.bit() != 0 {
            self.height = None;
        }
        if mask & StyleUnset::MinSize.bit() != 0 {
            self.min_width = None;
            self.min_height = None;
        }
        if mask & StyleUnset::MaxSize.bit() != 0 {
            self.max_width = None;
            self.max_height = None;
        }
        if mask & StyleUnset::Padding.bit() != 0 {
            self.padding = None;
            self.padding_x = None;
            self.padding_y = None;
            self.padding_top = None;
            self.padding_right = None;
            self.padding_bottom = None;
            self.padding_left = None;
            self.padding_inline_start = None;
            self.padding_inline_end = None;
            self.padding_block_start = None;
            self.padding_block_end = None;
        }
        if mask & StyleUnset::Margin.bit() != 0 {
            self.margin = None;
            self.margin_x = None;
            self.margin_y = None;
            self.margin_top = None;
            self.margin_right = None;
            self.margin_bottom = None;
            self.margin_left = None;
            self.margin_inline_start = None;
            self.margin_inline_end = None;
            self.margin_block_start = None;
            self.margin_block_end = None;
            self.margin_left_auto = None;
            self.margin_right_auto = None;
            self.margin_top_auto = None;
            self.margin_bottom_auto = None;
        }
        if mask & StyleUnset::Background.bit() != 0 {
            self.background = None;
        }
        if mask & StyleUnset::Foreground.bit() != 0 {
            self.foreground = None;
        }
        if mask & StyleUnset::BorderColor.bit() != 0 {
            self.border_color = None;
        }
        if mask & StyleUnset::BorderWidth.bit() != 0 {
            self.border_width = None;
            self.border_top = None;
            self.border_right = None;
            self.border_bottom = None;
            self.border_left = None;
            self.border_inline_start = None;
            self.border_inline_end = None;
            self.border_block_start = None;
            self.border_block_end = None;
        }
        if mask & StyleUnset::Radius.bit() != 0 {
            self.radius = None;
            self.radius_tl = None;
            self.radius_tr = None;
            self.radius_br = None;
            self.radius_bl = None;
            self.radius_ss = None;
            self.radius_se = None;
            self.radius_es = None;
            self.radius_ee = None;
        }
        if mask & StyleUnset::FontSize.bit() != 0 {
            self.font_size = None;
        }
        if mask & StyleUnset::Spacing.bit() != 0 {
            self.letter_spacing = None;
            self.word_spacing = None;
        }
        if mask & StyleUnset::Gap.bit() != 0 {
            self.gap = None;
            self.row_gap = None;
            self.column_gap = None;
        }
        if mask & StyleUnset::Overflow.bit() != 0 {
            self.overflow_x = None;
            self.overflow_y = None;
        }
        if mask & StyleUnset::ZIndex.bit() != 0 {
            self.z_index = None;
        }
        if mask & StyleUnset::Opacity.bit() != 0 {
            self.opacity = None;
        }
        self
    }

    /// Drop unset bits whose group ended up set again.
    #[must_use]
    pub const fn prune_unset_mask(mut self) -> Style {
        if self.width.is_some() {
            self.unset_mask &= !StyleUnset::Width.bit();
        }
        if self.height.is_some() {
            self.unset_mask &= !StyleUnset::Height.bit();
        }
        if self.min_width.is_some() || self.min_height.is_some() {
            self.unset_mask &= !StyleUnset::MinSize.bit();
        }
        if self.max_width.is_some() || self.max_height.is_some() {
            self.unset_mask &= !StyleUnset::MaxSize.bit();
        }
        if self.padding.is_some()
            || self.padding_x.is_some()
            || self.padding_y.is_some()
            || self.padding_top.is_some()
            || self.padding_right.is_some()
            || self.padding_bottom.is_some()
            || self.padding_left.is_some()
            || self.padding_inline_start.is_some()
            || self.padding_inline_end.is_some()
            || self.padding_block_start.is_some()
            || self.padding_block_end.is_some()
        {
            self.unset_mask &= !StyleUnset::Padding.bit();
        }
        if self.margin.is_some()
            || self.margin_x.is_some()
            || self.margin_y.is_some()
            || self.margin_top.is_some()
            || self.margin_right.is_some()
            || self.margin_bottom.is_some()
            || self.margin_left.is_some()
            || self.margin_inline_start.is_some()
            || self.margin_inline_end.is_some()
            || self.margin_block_start.is_some()
            || self.margin_block_end.is_some()
            || self.margin_left_auto.is_some()
            || self.margin_right_auto.is_some()
            || self.margin_top_auto.is_some()
            || self.margin_bottom_auto.is_some()
        {
            self.unset_mask &= !StyleUnset::Margin.bit();
        }
        if self.background.is_some() {
            self.unset_mask &= !StyleUnset::Background.bit();
        }
        if self.foreground.is_some() {
            self.unset_mask &= !StyleUnset::Foreground.bit();
        }
        if self.border_color.is_some() {
            self.unset_mask &= !StyleUnset::BorderColor.bit();
        }
        if self.border_width.is_some()
            || self.border_top.is_some()
            || self.border_right.is_some()
            || self.border_bottom.is_some()
            || self.border_left.is_some()
            || self.border_inline_start.is_some()
            || self.border_inline_end.is_some()
            || self.border_block_start.is_some()
            || self.border_block_end.is_some()
        {
            self.unset_mask &= !StyleUnset::BorderWidth.bit();
        }
        if self.radius.is_some()
            || self.radius_tl.is_some()
            || self.radius_tr.is_some()
            || self.radius_br.is_some()
            || self.radius_bl.is_some()
            || self.radius_ss.is_some()
            || self.radius_se.is_some()
            || self.radius_es.is_some()
            || self.radius_ee.is_some()
        {
            self.unset_mask &= !StyleUnset::Radius.bit();
        }
        if self.font_size.is_some() {
            self.unset_mask &= !StyleUnset::FontSize.bit();
        }
        if self.letter_spacing.is_some() || self.word_spacing.is_some() {
            self.unset_mask &= !StyleUnset::Spacing.bit();
        }
        if self.gap.is_some() || self.row_gap.is_some() || self.column_gap.is_some() {
            self.unset_mask &= !StyleUnset::Gap.bit();
        }
        if self.overflow_x.is_some() || self.overflow_y.is_some() {
            self.unset_mask &= !StyleUnset::Overflow.bit();
        }
        if self.z_index.is_some() {
            self.unset_mask &= !StyleUnset::ZIndex.bit();
        }
        if self.opacity.is_some() {
            self.unset_mask &= !StyleUnset::Opacity.bit();
        }
        self
    }

    /// Explicitly unset a property group: lower-precedence values
    /// do not resurface (deterministic reset semantics).
    #[must_use]
    pub const fn unset(mut self, prop: StyleUnset) -> Style {
        self.unset_mask |= prop.bit();
        self.apply_unset_mask(prop.bit())
    }

    /// Scroll-target margin on all sides (logical px).
    #[must_use]
    pub const fn scroll_margin(mut self, value: f32) -> Style {
        let len = StyleLength::Px(px(value));
        self.scroll_margin_top = Some(len);
        self.scroll_margin_right = Some(len);
        self.scroll_margin_bottom = Some(len);
        self.scroll_margin_left = Some(len);
        self
    }

    /// Scroll-target margin top (logical px).
    #[must_use]
    pub const fn scroll_margin_top(mut self, value: f32) -> Style {
        self.scroll_margin_top = Some(StyleLength::Px(px(value)));
        self
    }

    /// Scroll-target margin right (logical px).
    #[must_use]
    pub const fn scroll_margin_right(mut self, value: f32) -> Style {
        self.scroll_margin_right = Some(StyleLength::Px(px(value)));
        self
    }

    /// Scroll-target margin bottom (logical px).
    #[must_use]
    pub const fn scroll_margin_bottom(mut self, value: f32) -> Style {
        self.scroll_margin_bottom = Some(StyleLength::Px(px(value)));
        self
    }

    /// Scroll-target margin left (logical px).
    #[must_use]
    pub const fn scroll_margin_left(mut self, value: f32) -> Style {
        self.scroll_margin_left = Some(StyleLength::Px(px(value)));
        self
    }

    /// Whether no field is set.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.background.is_none()
            && self.foreground.is_none()
            && self.border_color.is_none()
            && self.border_width.is_none()
            && self.border_top.is_none()
            && self.border_right.is_none()
            && self.border_bottom.is_none()
            && self.border_left.is_none()
            && self.radius.is_none()
            && self.radius_tl.is_none()
            && self.radius_tr.is_none()
            && self.radius_br.is_none()
            && self.radius_bl.is_none()
            && self.padding.is_none()
            && self.padding_x.is_none()
            && self.padding_y.is_none()
            && self.padding_top.is_none()
            && self.padding_right.is_none()
            && self.padding_bottom.is_none()
            && self.padding_left.is_none()
            && self.margin.is_none()
            && self.margin_x.is_none()
            && self.margin_y.is_none()
            && self.margin_top.is_none()
            && self.margin_right.is_none()
            && self.margin_bottom.is_none()
            && self.margin_left.is_none()
            && self.gap.is_none()
            && self.row_gap.is_none()
            && self.column_gap.is_none()
            && self.width.is_none()
            && self.height.is_none()
            && self.min_width.is_none()
            && self.min_height.is_none()
            && self.max_width.is_none()
            && self.max_height.is_none()
            && self.aspect_ratio.is_none()
            && self.font_family.is_none()
            && self.font_size.is_none()
            && self.font_weight.is_none()
            && self.font_style.is_none()
            && self.line_height.is_none()
            && self.text_align.is_none()
            && self.underline.is_none()
            && self.strikethrough.is_none()
            && self.opacity.is_none()
            && self.overflow_x.is_none()
            && self.overflow_y.is_none()
            && self.cursor.is_none()
            && self.shadow.is_none()
            && self.visible.is_none()
    }

    /// Background colour.
    #[must_use]
    pub const fn bg(mut self, color: StyleColor) -> Style {
        self.background = Some(color);
        self
    }

    /// Foreground (text) colour.
    #[must_use]
    pub const fn text_color(mut self, color: StyleColor) -> Style {
        self.foreground = Some(color);
        self
    }

    /// Foreground alias matching GPUI naming.
    #[must_use]
    pub const fn foreground(self, color: StyleColor) -> Style {
        self.text_color(color)
    }

    /// Focus-style ring: border width + colour (GPUI 0.2.2 has no
    /// separate ring property; this is the border-based equivalent).
    #[must_use]
    pub const fn ring(mut self, width: f32, color: StyleColor) -> Style {
        self.border_width = Some(px(width));
        self.border_color = Some(color);
        self
    }

    /// Border colour.
    #[must_use]
    pub const fn border_color(mut self, color: StyleColor) -> Style {
        self.border_color = Some(color);
        self
    }

    /// Background from a palette colour (const-friendly).
    #[must_use]
    pub const fn bg_palette(self, color: Color) -> Style {
        self.bg(StyleColor::Palette(color.family, color.shade))
    }

    /// Foreground from a palette colour (const-friendly).
    #[must_use]
    pub const fn text_palette(self, color: Color) -> Style {
        self.text_color(StyleColor::Palette(color.family, color.shade))
    }

    /// Border colour from a palette colour (const-friendly).
    #[must_use]
    pub const fn border_palette(self, color: Color) -> Style {
        self.border_color(StyleColor::Palette(color.family, color.shade))
    }

    /// Background from a semantic role (const-friendly).
    #[must_use]
    pub const fn bg_semantic(self, role: SemanticColor) -> Style {
        self.bg(StyleColor::Semantic(role))
    }

    /// Foreground from a semantic role (const-friendly).
    #[must_use]
    pub const fn text_semantic(self, role: SemanticColor) -> Style {
        self.text_color(StyleColor::Semantic(role))
    }

    /// Border colour from a semantic role (const-friendly).
    #[must_use]
    pub const fn border_semantic(self, role: SemanticColor) -> Style {
        self.border_color(StyleColor::Semantic(role))
    }

    /// Uniform border width (logical px).
    #[must_use]
    pub const fn border_width(mut self, value: f32) -> Style {
        self.border_width = Some(px(value));
        self
    }

    /// Uniform corner radius (logical px).
    #[must_use]
    pub const fn rounded(mut self, value: f32) -> Style {
        self.radius = Some(px(value));
        self
    }

    /// Top-left corner radius (logical px).
    #[must_use]
    pub const fn rounded_tl(mut self, value: f32) -> Style {
        self.radius_tl = Some(px(value));
        self
    }

    /// Top-right corner radius (logical px).
    #[must_use]
    pub const fn rounded_tr(mut self, value: f32) -> Style {
        self.radius_tr = Some(px(value));
        self
    }

    /// Bottom-right corner radius (logical px).
    #[must_use]
    pub const fn rounded_br(mut self, value: f32) -> Style {
        self.radius_br = Some(px(value));
        self
    }

    /// Bottom-left corner radius (logical px).
    #[must_use]
    pub const fn rounded_bl(mut self, value: f32) -> Style {
        self.radius_bl = Some(px(value));
        self
    }

    /// Padding on all sides (logical px).
    #[must_use]
    pub const fn p(mut self, value: f32) -> Style {
        self.padding = Some(px(value.max(0.0)));
        self
    }

    /// Horizontal padding (logical px).
    #[must_use]
    pub const fn px(mut self, value: f32) -> Style {
        self.padding_x = Some(px(value.max(0.0)));
        self
    }

    /// Vertical padding (logical px).
    #[must_use]
    pub const fn py(mut self, value: f32) -> Style {
        self.padding_y = Some(px(value.max(0.0)));
        self
    }

    /// Top padding (logical px).
    #[must_use]
    pub const fn pt(mut self, value: f32) -> Style {
        self.padding_top = Some(px(value.max(0.0)));
        self
    }

    /// Right padding (logical px).
    #[must_use]
    pub const fn pr(mut self, value: f32) -> Style {
        self.padding_right = Some(px(value.max(0.0)));
        self
    }

    /// Bottom padding (logical px).
    #[must_use]
    pub const fn pb(mut self, value: f32) -> Style {
        self.padding_bottom = Some(px(value.max(0.0)));
        self
    }

    /// Left padding (logical px).
    #[must_use]
    pub const fn pl(mut self, value: f32) -> Style {
        self.padding_left = Some(px(value.max(0.0)));
        self
    }

    /// Margin on all sides (logical px).
    #[must_use]
    pub const fn m(mut self, value: f32) -> Style {
        self.margin = Some(px(value));
        self
    }

    /// Horizontal margin (logical px).
    #[must_use]
    pub const fn mx(mut self, value: f32) -> Style {
        self.margin_x = Some(px(value));
        self
    }

    /// Vertical margin (logical px).
    #[must_use]
    pub const fn my(mut self, value: f32) -> Style {
        self.margin_y = Some(px(value));
        self
    }

    /// Top margin (logical px).
    #[must_use]
    pub const fn mt(mut self, value: f32) -> Style {
        self.margin_top = Some(px(value));
        self
    }

    /// Right margin (logical px).
    #[must_use]
    pub const fn mr(mut self, value: f32) -> Style {
        self.margin_right = Some(px(value));
        self
    }

    /// Bottom margin (logical px).
    #[must_use]
    pub const fn mb(mut self, value: f32) -> Style {
        self.margin_bottom = Some(px(value));
        self
    }

    /// Left margin (logical px).
    #[must_use]
    pub const fn ml(mut self, value: f32) -> Style {
        self.margin_left = Some(px(value));
        self
    }

    /// Gap between items on both axes (logical px).
    #[must_use]
    pub const fn gap(mut self, value: f32) -> Style {
        self.gap = Some(px(value));
        self
    }

    /// Row gap (logical px).
    #[must_use]
    pub const fn row_gap(mut self, value: f32) -> Style {
        self.row_gap = Some(px(value));
        self
    }

    /// Column gap (logical px).
    #[must_use]
    pub const fn column_gap(mut self, value: f32) -> Style {
        self.column_gap = Some(px(value));
        self
    }

    /// Width (logical px).
    #[must_use]
    pub const fn w(mut self, value: f32) -> Style {
        self.width = Some(StyleLength::Px(px(value)));
        self
    }

    /// Height (logical px).
    #[must_use]
    pub const fn h(mut self, value: f32) -> Style {
        self.height = Some(StyleLength::Px(px(value)));
        self
    }

    /// Width as a fraction of the parent (1.0 = full).
    #[must_use]
    pub const fn w_percent(mut self, fraction: f32) -> Style {
        self.width = Some(StyleLength::Percent(fraction));
        self
    }

    /// Height as a fraction of the parent (1.0 = full).
    #[must_use]
    pub const fn h_percent(mut self, fraction: f32) -> Style {
        self.height = Some(StyleLength::Percent(fraction));
        self
    }

    /// Full size (100% × 100%).
    #[must_use]
    pub const fn size_full(self) -> Style {
        self.w_percent(1.0).h_percent(1.0)
    }

    /// Width from any [`StyleLength`] (px/rem/percent/auto).
    #[must_use]
    pub const fn w_length(mut self, value: StyleLength) -> Style {
        self.width = Some(value);
        self
    }

    /// Height from any [`StyleLength`].
    #[must_use]
    pub const fn h_length(mut self, value: StyleLength) -> Style {
        self.height = Some(value);
        self
    }

    /// Width and height from [`StyleLength`]s.
    #[must_use]
    pub const fn size_length(self, width: StyleLength, height: StyleLength) -> Style {
        self.w_length(width).h_length(height)
    }

    /// Width in rems.
    #[must_use]
    pub const fn w_rem(mut self, value: f32) -> Style {
        self.width = Some(StyleLength::Rems(Rems(value)));
        self
    }

    /// Height in rems.
    #[must_use]
    pub const fn h_rem(mut self, value: f32) -> Style {
        self.height = Some(StyleLength::Rems(Rems(value)));
        self
    }

    /// Automatic width (clears an inherited definite width).
    #[must_use]
    pub const fn w_auto(mut self) -> Style {
        self.width = Some(StyleLength::Auto);
        self
    }

    /// Automatic height (clears an inherited definite height).
    #[must_use]
    pub const fn h_auto(mut self) -> Style {
        self.height = Some(StyleLength::Auto);
        self
    }

    /// Automatic size on both axes.
    #[must_use]
    pub const fn size_auto(self) -> Style {
        self.w_auto().h_auto()
    }

    /// Minimum width from any [`StyleLength`].
    #[must_use]
    pub const fn min_w_length(mut self, value: StyleLength) -> Style {
        self.min_width = Some(value);
        self
    }

    /// Minimum height from any [`StyleLength`].
    #[must_use]
    pub const fn min_h_length(mut self, value: StyleLength) -> Style {
        self.min_height = Some(value);
        self
    }

    /// Maximum width from any [`StyleLength`].
    #[must_use]
    pub const fn max_w_length(mut self, value: StyleLength) -> Style {
        self.max_width = Some(value);
        self
    }

    /// Maximum height from any [`StyleLength`].
    #[must_use]
    pub const fn max_h_length(mut self, value: StyleLength) -> Style {
        self.max_height = Some(value);
        self
    }

    /// Minimum width (logical px).
    #[must_use]
    pub const fn min_w(mut self, value: f32) -> Style {
        self.min_width = Some(StyleLength::Px(px(value)));
        self
    }

    /// Minimum height (logical px).
    #[must_use]
    pub const fn min_h(mut self, value: f32) -> Style {
        self.min_height = Some(StyleLength::Px(px(value)));
        self
    }

    /// Maximum width (logical px).
    #[must_use]
    pub const fn max_w(mut self, value: f32) -> Style {
        self.max_width = Some(StyleLength::Px(px(value)));
        self
    }

    /// Maximum height (logical px).
    #[must_use]
    pub const fn max_h(mut self, value: f32) -> Style {
        self.max_height = Some(StyleLength::Px(px(value)));
        self
    }

    /// Aspect ratio (width / height).
    #[must_use]
    pub const fn aspect_ratio(mut self, ratio: f32) -> Style {
        self.aspect_ratio = Some(ratio);
        self
    }

    /// Font family name.
    #[must_use]
    pub const fn font_family(mut self, family: &'static str) -> Style {
        self.font_family = Some(family);
        self
    }

    /// Font size (logical px).
    #[must_use]
    pub const fn font_size(mut self, value: f32) -> Style {
        self.font_size = Some(px(value));
        self
    }

    /// Font weight.
    #[must_use]
    pub const fn font_weight(mut self, weight: Weight) -> Style {
        self.font_weight = Some(weight);
        self
    }

    /// Font style.
    #[must_use]
    pub const fn font_style(mut self, style: StyleFontStyle) -> Style {
        self.font_style = Some(style);
        self
    }

    /// Line height (logical px).
    #[must_use]
    pub const fn line_height(mut self, value: f32) -> Style {
        self.line_height = Some(px(value));
        self
    }

    /// Text alignment.
    #[must_use]
    pub const fn text_align(mut self, align: TextAlign) -> Style {
        self.text_align = Some(align);
        self
    }

    /// Underline decoration on/off.
    #[must_use]
    pub const fn underline(mut self, enabled: bool) -> Style {
        self.underline = Some(enabled);
        self
    }

    /// Strikethrough decoration on/off.
    #[must_use]
    pub const fn strikethrough(mut self, enabled: bool) -> Style {
        self.strikethrough = Some(enabled);
        self
    }

    /// Opacity multiplier (clamped to 0.0–1.0 at apply time).
    #[must_use]
    pub const fn opacity(mut self, value: f32) -> Style {
        self.opacity = Some(value);
        self
    }

    /// Horizontal overflow behaviour.
    #[must_use]
    pub const fn overflow_x(mut self, overflow: StyleOverflow) -> Style {
        self.overflow_x = Some(overflow);
        self
    }

    /// Vertical overflow behaviour.
    #[must_use]
    pub const fn overflow_y(mut self, overflow: StyleOverflow) -> Style {
        self.overflow_y = Some(overflow);
        self
    }

    /// Mouse cursor.
    #[must_use]
    pub const fn cursor(mut self, cursor: CursorStyle) -> Style {
        self.cursor = Some(cursor);
        self
    }

    /// Shadow token level.
    #[must_use]
    pub const fn shadow(mut self, level: ShadowLevel) -> Style {
        self.shadow = Some(level);
        self
    }

    /// Visibility flag (`false` hides the element).
    #[must_use]
    pub const fn visible(mut self, visible: bool) -> Style {
        self.visible = Some(visible);
        self
    }

    /// CSS-like visibility (wins over `visible`).
    #[must_use]
    pub const fn visibility(mut self, visibility: StyleVisibility) -> Style {
        self.visibility = Some(visibility);
        self
    }

    /// Relative positioning (default): offsets shift the painted
    /// box without affecting siblings.
    #[must_use]
    pub const fn relative(mut self) -> Style {
        self.position = Some(StylePosition::Relative);
        self
    }

    /// Absolute positioning: removed from flow, placed by insets
    /// against the nearest positioned ancestor.
    #[must_use]
    pub const fn absolute(mut self) -> Style {
        self.position = Some(StylePosition::Absolute);
        self
    }

    /// Top inset (logical px; negative allowed).
    #[must_use]
    pub const fn top(mut self, value: f32) -> Style {
        self.inset_top = Some(StyleLength::Px(px(value)));
        self
    }

    /// Right inset (logical px; negative allowed).
    #[must_use]
    pub const fn right(mut self, value: f32) -> Style {
        self.inset_right = Some(StyleLength::Px(px(value)));
        self
    }

    /// Bottom inset (logical px; negative allowed).
    #[must_use]
    pub const fn bottom(mut self, value: f32) -> Style {
        self.inset_bottom = Some(StyleLength::Px(px(value)));
        self
    }

    /// Left inset (logical px; negative allowed).
    #[must_use]
    pub const fn left(mut self, value: f32) -> Style {
        self.inset_left = Some(StyleLength::Px(px(value)));
        self
    }

    /// All insets (logical px; negative allowed).
    #[must_use]
    pub const fn inset(self, value: f32) -> Style {
        self.top(value).right(value).bottom(value).left(value)
    }

    /// Horizontal insets (logical px).
    #[must_use]
    pub const fn inset_x(self, value: f32) -> Style {
        self.left(value).right(value)
    }

    /// Vertical insets (logical px).
    #[must_use]
    pub const fn inset_y(self, value: f32) -> Style {
        self.top(value).bottom(value)
    }

    /// Logical inline-start margin (left under LTR; physical
    /// `ml` wins when both are set).
    #[must_use]
    pub const fn ms(mut self, value: f32) -> Style {
        self.margin_inline_start = Some(px(value));
        self
    }

    /// Logical inline-end margin (right under LTR).
    #[must_use]
    pub const fn me(mut self, value: f32) -> Style {
        self.margin_inline_end = Some(px(value));
        self
    }

    /// Logical inline-start padding (left under LTR; negative
    /// values clamp to 0 — padding cannot be negative).
    #[must_use]
    pub const fn ps(mut self, value: f32) -> Style {
        self.padding_inline_start = Some(px(value.max(0.0)));
        self
    }

    /// Logical inline-end padding (right under LTR).
    #[must_use]
    pub const fn pe(mut self, value: f32) -> Style {
        self.padding_inline_end = Some(px(value.max(0.0)));
        self
    }

    /// Whitespace handling (Normal/Nowrap — GPUI's supported set).
    #[must_use]
    pub const fn white_space(mut self, white_space: StyleWhiteSpace) -> Style {
        self.white_space = Some(white_space);
        self
    }

    /// Maximum displayed lines before truncation.
    #[must_use]
    pub const fn line_clamp(mut self, lines: usize) -> Style {
        self.line_clamp = Some(if lines == 0 { 1 } else { lines });
        self
    }

    /// Text truncation mode.
    #[must_use]
    pub const fn text_overflow(mut self, overflow: StyleTextOverflow) -> Style {
        self.text_overflow = Some(overflow);
        self
    }

    /// Visual text transform (display text only).
    #[must_use]
    pub const fn text_transform(mut self, transform: TextTransform) -> Style {
        self.text_transform = Some(transform);
        self
    }

    /// First-line text indent (logical px; consumed by Label).
    #[must_use]
    pub const fn text_indent(mut self, value: f32) -> Style {
        self.text_indent = Some(px(value));
        self
    }

    /// Whether text selection interactions are enabled.
    #[must_use]
    pub const fn user_select(mut self, enabled: bool) -> Style {
        self.user_select = Some(enabled);
        self
    }

    /// Pointer-events policy (see `StylePointerEvents`).
    #[must_use]
    pub const fn pointer_events(mut self, events: StylePointerEvents) -> Style {
        self.pointer_events = Some(events);
        self
    }

    /// Fixed positioning (viewport-pinned via PlainUI's fixed
    /// elements; absolute fallback on raw GPUI elements).
    #[must_use]
    pub const fn fixed(mut self) -> Style {
        self.position = Some(StylePosition::Fixed);
        self
    }

    /// Sticky positioning (scroll-pinned via PlainUI's sticky
    /// elements; relative fallback on raw GPUI elements).
    #[must_use]
    pub const fn sticky(mut self) -> Style {
        self.position = Some(StylePosition::Sticky);
        self
    }

    /// Static positioning (in flow; insets ignored).
    #[must_use]
    pub const fn position_static(mut self) -> Style {
        self.position = Some(StylePosition::Static);
        self
    }

    /// Explicit stacking level (negative allowed).
    #[must_use]
    pub const fn z_index(mut self, value: i32) -> Style {
        self.z_index = Some(value);
        self
    }

    /// Automatic stacking (source order).
    #[must_use]
    pub const fn z_auto(mut self) -> Style {
        self.z_index = None;
        self
    }

    /// Named stacking layer (shared layer policy).
    #[must_use]
    pub const fn layer(mut self, layer: StackingLayer) -> Style {
        self.z_index = Some(layer.z());
        self
    }

    /// Layout direction for logical-property resolution in this
    /// subtree (consumed by PlainUI containers).
    #[must_use]
    pub const fn direction(mut self, direction: StyleDirection) -> Style {
        self.direction = Some(direction);
        self
    }

    /// Logical inline-start inset (left under LTR, right under RTL).
    #[must_use]
    pub const fn inset_inline_start(mut self, value: f32) -> Style {
        self.inset_inline_start = Some(StyleLength::Px(px(value)));
        self
    }

    /// Logical inline-end inset.
    #[must_use]
    pub const fn inset_inline_end(mut self, value: f32) -> Style {
        self.inset_inline_end = Some(StyleLength::Px(px(value)));
        self
    }

    /// Both logical inline insets.
    #[must_use]
    pub const fn inset_inline(self, value: f32) -> Style {
        self.inset_inline_start(value).inset_inline_end(value)
    }

    /// Logical block-start inset (top).
    #[must_use]
    pub const fn inset_block_start(mut self, value: f32) -> Style {
        self.inset_block_start = Some(StyleLength::Px(px(value)));
        self
    }

    /// Logical block-end inset (bottom).
    #[must_use]
    pub const fn inset_block_end(mut self, value: f32) -> Style {
        self.inset_block_end = Some(StyleLength::Px(px(value)));
        self
    }

    /// Both logical block insets.
    #[must_use]
    pub const fn inset_block(self, value: f32) -> Style {
        self.inset_block_start(value).inset_block_end(value)
    }

    /// Logical block-start margin (top).
    #[must_use]
    pub const fn mtb(mut self, value: f32) -> Style {
        self.margin_block_start = Some(px(value));
        self
    }

    /// Logical block-end margin (bottom).
    #[must_use]
    pub const fn mbb(mut self, value: f32) -> Style {
        self.margin_block_end = Some(px(value));
        self
    }

    /// Logical block margins (both ends).
    #[must_use]
    pub const fn margin_block(self, value: f32) -> Style {
        self.mtb(value).mbb(value)
    }

    /// Logical inline margins (both ends).
    #[must_use]
    pub const fn margin_inline(self, value: f32) -> Style {
        self.ms(value).me(value)
    }

    /// Logical block-start padding (top; negatives clamp to 0).
    #[must_use]
    pub const fn ptb(mut self, value: f32) -> Style {
        self.padding_block_start = Some(px(value.max(0.0)));
        self
    }

    /// Logical block-end padding (bottom).
    #[must_use]
    pub const fn pbk(mut self, value: f32) -> Style {
        self.padding_block_end = Some(px(value.max(0.0)));
        self
    }

    /// Logical block paddings (both ends).
    #[must_use]
    pub const fn padding_block(self, value: f32) -> Style {
        self.ptb(value).pbk(value)
    }

    /// Logical inline paddings (both ends).
    #[must_use]
    pub const fn padding_inline(self, value: f32) -> Style {
        self.ps(value).pe(value)
    }

    /// Logical inline-start border width.
    #[must_use]
    pub const fn border_inline_start(mut self, value: f32) -> Style {
        self.border_inline_start = Some(px(value.max(0.0)));
        self
    }

    /// Logical inline-end border width.
    #[must_use]
    pub const fn border_inline_end(mut self, value: f32) -> Style {
        self.border_inline_end = Some(px(value.max(0.0)));
        self
    }

    /// Logical block-start border width (top).
    #[must_use]
    pub const fn border_block_start(mut self, value: f32) -> Style {
        self.border_block_start = Some(px(value.max(0.0)));
        self
    }

    /// Logical block-end border width (bottom).
    #[must_use]
    pub const fn border_block_end(mut self, value: f32) -> Style {
        self.border_block_end = Some(px(value.max(0.0)));
        self
    }

    /// Start-start corner radius (top-left under LTR).
    #[must_use]
    pub const fn radius_ss(mut self, value: f32) -> Style {
        self.radius_ss = Some(px(value.max(0.0)));
        self
    }

    /// Start-end corner radius (top-right under LTR).
    #[must_use]
    pub const fn radius_se(mut self, value: f32) -> Style {
        self.radius_se = Some(px(value.max(0.0)));
        self
    }

    /// End-start corner radius (bottom-left under LTR).
    #[must_use]
    pub const fn radius_es(mut self, value: f32) -> Style {
        self.radius_es = Some(px(value.max(0.0)));
        self
    }

    /// End-end corner radius (bottom-right under LTR).
    #[must_use]
    pub const fn radius_ee(mut self, value: f32) -> Style {
        self.radius_ee = Some(px(value.max(0.0)));
        self
    }

    /// Automatic left margin (absorbs free space).
    #[must_use]
    pub const fn ml_auto(mut self) -> Style {
        self.margin_left_auto = Some(true);
        self
    }

    /// Automatic right margin.
    #[must_use]
    pub const fn mr_auto(mut self) -> Style {
        self.margin_right_auto = Some(true);
        self
    }

    /// Automatic horizontal margins (centering in rows).
    #[must_use]
    pub const fn mx_auto(self) -> Style {
        self.ml_auto().mr_auto()
    }

    /// Automatic top margin.
    #[must_use]
    pub const fn mt_auto(mut self) -> Style {
        self.margin_top_auto = Some(true);
        self
    }

    /// Automatic bottom margin.
    #[must_use]
    pub const fn mb_auto(mut self) -> Style {
        self.margin_bottom_auto = Some(true);
        self
    }

    /// Automatic vertical margins.
    #[must_use]
    pub const fn my_auto(self) -> Style {
        self.mt_auto().mb_auto()
    }

    /// Automatic margins on all sides.
    #[must_use]
    pub const fn margin_auto(self) -> Style {
        self.mx_auto().my_auto()
    }

    /// Width as a percentage of the viewport width (`50` = 50vw).
    #[must_use]
    pub const fn w_vw(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ViewportWidth(percent / 100.0));
        self
    }

    /// Height as a percentage of the viewport height.
    #[must_use]
    pub const fn h_vh(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ViewportHeight(percent / 100.0));
        self
    }

    /// Width as a percentage of the smaller viewport axis.
    #[must_use]
    pub const fn w_vmin(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ViewportMin(percent / 100.0));
        self
    }

    /// Height as a percentage of the smaller viewport axis.
    #[must_use]
    pub const fn h_vmin(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ViewportMin(percent / 100.0));
        self
    }

    /// Width as a percentage of the larger viewport axis.
    #[must_use]
    pub const fn w_vmax(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ViewportMax(percent / 100.0));
        self
    }

    /// Height as a percentage of the larger viewport axis.
    #[must_use]
    pub const fn h_vmax(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ViewportMax(percent / 100.0));
        self
    }

    /// Width as a percentage of the nearest container's width.
    #[must_use]
    pub const fn w_cqw(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ContainerWidth(percent / 100.0));
        self
    }

    /// Height as a percentage of the nearest container's height.
    #[must_use]
    pub const fn h_cqh(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ContainerHeight(percent / 100.0));
        self
    }

    /// Width as a percentage of the smaller container axis.
    #[must_use]
    pub const fn w_cqmin(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ContainerMin(percent / 100.0));
        self
    }

    /// Height as a percentage of the smaller container axis.
    #[must_use]
    pub const fn h_cqmin(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ContainerMin(percent / 100.0));
        self
    }

    /// Width as a percentage of the larger container axis.
    #[must_use]
    pub const fn w_cqmax(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ContainerMax(percent / 100.0));
        self
    }

    /// Height as a percentage of the larger container axis.
    #[must_use]
    pub const fn h_cqmax(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ContainerMax(percent / 100.0));
        self
    }

    /// Width as a percentage of the container's inline size.
    #[must_use]
    pub const fn w_cqi(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ContainerInline(percent / 100.0));
        self
    }

    /// Height as a percentage of the container's block size.
    #[must_use]
    pub const fn h_cqb(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ContainerBlock(percent / 100.0));
        self
    }

    /// Inline size as a percentage of the container inline size.
    #[must_use]
    pub const fn inline_cqi(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ContainerInline(percent / 100.0));
        self
    }

    /// Block size as a percentage of the container block size.
    #[must_use]
    pub const fn block_cqb(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ContainerBlock(percent / 100.0));
        self
    }

    /// Minimum-content intrinsic width.
    #[must_use]
    pub const fn w_min_content(mut self) -> Style {
        self.width = Some(StyleLength::MinContent);
        self
    }

    /// Minimum-content intrinsic height.
    #[must_use]
    pub const fn h_min_content(mut self) -> Style {
        self.height = Some(StyleLength::MinContent);
        self
    }

    /// Maximum-content intrinsic width.
    #[must_use]
    pub const fn w_max_content(mut self) -> Style {
        self.width = Some(StyleLength::MaxContent);
        self
    }

    /// Maximum-content intrinsic height.
    #[must_use]
    pub const fn h_max_content(mut self) -> Style {
        self.height = Some(StyleLength::MaxContent);
        self
    }

    /// Fit-content width clamped to `limit_px`.
    #[must_use]
    pub const fn w_fit_content(mut self, limit_px: f32) -> Style {
        self.width = Some(StyleLength::FitContent(DefiniteLength::Absolute(
            AbsoluteLength::Pixels(px(limit_px.max(0.0))),
        )));
        self
    }

    /// Fit-content height clamped to `limit_px`.
    #[must_use]
    pub const fn h_fit_content(mut self, limit_px: f32) -> Style {
        self.height = Some(StyleLength::FitContent(DefiniteLength::Absolute(
            AbsoluteLength::Pixels(px(limit_px.max(0.0))),
        )));
        self
    }

    /// Logical inline size (width in horizontal writing).
    #[must_use]
    pub const fn inline_size(mut self, value: StyleLength) -> Style {
        self.width = Some(value);
        self
    }

    /// Logical block size (height in horizontal writing).
    #[must_use]
    pub const fn block_size(mut self, value: StyleLength) -> Style {
        self.height = Some(value);
        self
    }

    /// Minimum logical inline size.
    #[must_use]
    pub const fn min_inline_size(mut self, value: StyleLength) -> Style {
        self.min_width = Some(value);
        self
    }

    /// Maximum logical inline size.
    #[must_use]
    pub const fn max_inline_size(mut self, value: StyleLength) -> Style {
        self.max_width = Some(value);
        self
    }

    /// Minimum logical block size.
    #[must_use]
    pub const fn min_block_size(mut self, value: StyleLength) -> Style {
        self.min_height = Some(value);
        self
    }

    /// Maximum logical block size.
    #[must_use]
    pub const fn max_block_size(mut self, value: StyleLength) -> Style {
        self.max_height = Some(value);
        self
    }

    /// Cross-axis self alignment.
    #[must_use]
    pub const fn align_self(mut self, value: StyleAlignSelf) -> Style {
        self.align_self = Some(value);
        self
    }

    /// Align self to cross-axis start.
    #[must_use]
    pub const fn align_self_start(mut self) -> Style {
        self.align_self = Some(StyleAlignSelf::Start);
        self
    }

    /// Align self to cross-axis end.
    #[must_use]
    pub const fn align_self_end(mut self) -> Style {
        self.align_self = Some(StyleAlignSelf::End);
        self
    }

    /// Align self centered on the cross axis.
    #[must_use]
    pub const fn align_self_center(mut self) -> Style {
        self.align_self = Some(StyleAlignSelf::Center);
        self
    }

    /// Align self stretched on the cross axis.
    #[must_use]
    pub const fn align_self_stretch(mut self) -> Style {
        self.align_self = Some(StyleAlignSelf::Stretch);
        self
    }

    /// Align self on the text baseline.
    #[must_use]
    pub const fn align_self_baseline(mut self) -> Style {
        self.align_self = Some(StyleAlignSelf::Baseline);
        self
    }

    /// Inline-axis self alignment within a grid parent.
    #[must_use]
    pub const fn justify_self(mut self, value: StyleAlignSelf) -> Style {
        self.justify_self = Some(value);
        self
    }

    /// Justify self to inline-start.
    #[must_use]
    pub const fn justify_self_start(mut self) -> Style {
        self.justify_self = Some(StyleAlignSelf::Start);
        self
    }

    /// Justify self to inline-end.
    #[must_use]
    pub const fn justify_self_end(mut self) -> Style {
        self.justify_self = Some(StyleAlignSelf::End);
        self
    }

    /// Justify self centered on the inline axis.
    #[must_use]
    pub const fn justify_self_center(mut self) -> Style {
        self.justify_self = Some(StyleAlignSelf::Center);
        self
    }

    /// Justify self stretched on the inline axis.
    #[must_use]
    pub const fn justify_self_stretch(mut self) -> Style {
        self.justify_self = Some(StyleAlignSelf::Stretch);
        self
    }

    /// Letter spacing (logical px; negative tightens).
    #[must_use]
    pub const fn letter_spacing(mut self, value: f32) -> Style {
        self.letter_spacing = Some(px(value));
        self
    }

    /// Word spacing (logical px; negative tightens).
    #[must_use]
    pub const fn word_spacing(mut self, value: f32) -> Style {
        self.word_spacing = Some(px(value));
        self
    }

    /// Ordered fallback font families (static names; system and
    /// emoji fallback still apply after these).
    #[must_use]
    pub const fn font_fallbacks(mut self, fallbacks: &'static [&'static str]) -> Style {
        self.font_fallbacks = Some(fallbacks);
        self
    }

    /// Offset text shadow.
    #[must_use]
    pub const fn text_shadow(mut self, shadow: StyleTextShadow) -> Style {
        self.text_shadow = Some(shadow);
        self
    }

    /// Overline decoration.
    #[must_use]
    pub const fn overline(mut self, style: StyleUnderline) -> Style {
        self.overline = Some(style);
        self
    }

    /// Explicit underline style (wins over `underline(bool)`).
    #[must_use]
    pub const fn underline_style(mut self, style: StyleUnderline) -> Style {
        self.underline_style = Some(style);
        self
    }

    /// Explicit strikethrough style (wins over the bool).
    #[must_use]
    pub const fn strikethrough_style(mut self, style: StyleStrikethrough) -> Style {
        self.strikethrough_style = Some(style);
        self
    }

    /// Word-breaking behaviour.
    #[must_use]
    pub const fn word_break(mut self, word_break: StyleWordBreak) -> Style {
        self.word_break = Some(word_break);
        self
    }

    /// Overflow on both axes.
    #[must_use]
    pub const fn overflow(self, overflow: StyleOverflow) -> Style {
        self.overflow_x(overflow).overflow_y(overflow)
    }

    /// Reset every field to unspecified (merge identity helpers:
    /// `Style::reset()` keeps nothing; use `merge` to unset a
    /// single property by merging an empty style — fields already
    /// set are kept, per merge semantics).
    #[must_use]
    pub const fn reset() -> Style {
        Style::new()
    }

    /// Apply this style onto a GPUI `Styled` element (or a
    /// `StyleRefinement`, which also implements `Styled`), resolving
    /// colours against `theme`. Only set fields are written.
    #[allow(clippy::too_many_lines)] // per-property application to the GPUI element in one pass
    pub fn apply<E: Styled>(mut self, mut element: E, theme: &Theme) -> E {
        // Explicit unsets clear their property groups even when
        // this style is applied without a merge.
        self = self.apply_unset_mask(self.unset_mask);
        if let Some(color) = self.background {
            element = element.bg(color.resolve(theme));
        }
        if let Some(color) = self.foreground {
            element = element.text_color(color.resolve(theme));
        }
        if let Some(color) = self.border_color {
            element = element.border_color(color.resolve(theme));
        }
        if let Some(family) = self.font_family {
            element = element.font_family(family.to_owned());
        }
        if let Some(size) = self.font_size {
            element = element.text_size(size);
        }
        if let Some(weight) = self.font_weight {
            element = element.font_weight(weight.to_gpui());
        }
        if self.font_style == Some(StyleFontStyle::Italic) {
            element = element.italic();
        }
        if let Some(height) = self.line_height {
            element = element.line_height(height);
        }
        if let Some(align) = self.text_align {
            element = element.text_align(align);
        }
        match self.underline {
            Some(true) => element = element.underline(),
            Some(false) => element = element.text_decoration_none(),
            None => {}
        }
        if self.strikethrough == Some(true) {
            element.text_style().strikethrough = Some(gpui::StrikethroughStyle {
                thickness: px(1.0),
                color: None,
            });
        }
        if let Some(opacity) = self.opacity {
            element.style().opacity = Some(opacity.clamp(0.0, 1.0));
        }
        if let Some(cursor) = self.cursor {
            element = element.cursor(cursor);
        }
        if let Some(level) = self.shadow {
            element = element.shadow(theme.tokens.shadow(level, theme.colors.shadow));
        }
        if self.visible == Some(false) {
            element.style().display = Some(Display::None);
        }
        match self.visibility {
            Some(StyleVisibility::Visible) => {
                element.style().visibility = Some(gpui::Visibility::Visible);
            }
            Some(StyleVisibility::Hidden) => {
                element.style().visibility = Some(gpui::Visibility::Hidden);
            }
            Some(StyleVisibility::None) => {
                element.style().display = Some(Display::None);
            }
            None => {}
        }
        match self.position {
            Some(StylePosition::Relative | StylePosition::Static) => {
                element = element.relative();
            }
            Some(StylePosition::Absolute) => element = element.absolute(),
            Some(StylePosition::Fixed) => element = element.fixed(),
            Some(StylePosition::Sticky) => element = element.sticky(),
            None => {}
        }
        if let Some(z_index) = self.z_index {
            element.style().z_index = Some(z_index);
        }
        if let Some(pointer_events) = self.pointer_events {
            element.style().pointer_events = Some(match pointer_events {
                StylePointerEvents::Auto => gpui::PointerEvents::Auto,
                StylePointerEvents::None => gpui::PointerEvents::None,
            });
        }
        if let Some(justify_self) = self.justify_self.and_then(StyleAlignSelf::to_gpui) {
            element.style().justify_self = Some(justify_self);
        }
        if self.white_space.is_some()
            || self.line_clamp.is_some()
            || self.text_overflow.is_some()
            || self.letter_spacing.is_some()
            || self.word_spacing.is_some()
            || self.font_fallbacks.is_some()
            || self.text_shadow.is_some()
            || self.overline.is_some()
            || self.underline_style.is_some()
            || self.strikethrough_style.is_some()
            || self.word_break.is_some()
        {
            let text_color = self.foreground.map_or_else(
                || theme.colors.get(SemanticColor::Foreground),
                |color| color.resolve(theme),
            );
            let text_style = element.text_style();
            if let Some(white_space) = self.white_space {
                text_style.white_space = Some(white_space.to_gpui());
            }
            if let Some(clamp) = self.line_clamp {
                text_style.line_clamp = Some(clamp);
            }
            if let Some(overflow) = self.text_overflow {
                text_style.text_overflow = Some(gpui::TextOverflow::Truncate(match overflow {
                    StyleTextOverflow::Clip => gpui::SharedString::default(),
                    StyleTextOverflow::Ellipsis => "…".into(),
                }));
            }
            if let Some(spacing) = self.letter_spacing {
                text_style.letter_spacing = Some(spacing);
            }
            if let Some(spacing) = self.word_spacing {
                text_style.word_spacing = Some(spacing);
            }
            if let Some(fallbacks) = self.font_fallbacks {
                text_style.font_fallbacks = Some(gpui::FontFallbacks::from_fonts(
                    fallbacks
                        .iter()
                        .map(std::string::ToString::to_string)
                        .collect(),
                ));
            }
            if let Some(shadow) = self.text_shadow {
                text_style.text_shadow = Some(shadow.to_gpui(theme, text_color));
            }
            if let Some(overline) = self.overline {
                text_style.overline = Some(overline.to_gpui(theme, text_color));
            }
            if let Some(underline) = self.underline_style {
                text_style.underline = Some(underline.to_gpui(theme, text_color));
            }
            if let Some(strikethrough) = self.strikethrough_style {
                text_style.strikethrough = Some(strikethrough.to_gpui(theme, text_color));
            }
            if let Some(word_break) = self.word_break {
                text_style.word_break = Some(word_break.to_gpui());
            }
        }

        let style = element.style();
        // Corner radii, border widths, padding, margins, gaps, sizes:
        // set refinement fields directly (side-specific wins over
        // axis wins over uniform).
        // Logical-to-physical mapping for this application
        // (physical properties win over logical ones per corner/side).
        let ltr = inline_start_is_left();
        let (top_left_logical, top_right_logical, bottom_left_logical, bottom_right_logical) =
            if ltr {
                (
                    self.radius_ss,
                    self.radius_se,
                    self.radius_es,
                    self.radius_ee,
                )
            } else {
                (
                    self.radius_se,
                    self.radius_ss,
                    self.radius_ee,
                    self.radius_es,
                )
            };
        if self.radius.is_some()
            || self.radius_tl.is_some()
            || self.radius_tr.is_some()
            || self.radius_br.is_some()
            || self.radius_bl.is_some()
            || self.radius_ss.is_some()
            || self.radius_se.is_some()
            || self.radius_es.is_some()
            || self.radius_ee.is_some()
        {
            let pick =
                |specific: Option<Pixels>| specific.or(self.radius).map(AbsoluteLength::Pixels);
            style.corner_radii.top_left = pick(self.radius_tl.or(top_left_logical));
            style.corner_radii.top_right = pick(self.radius_tr.or(top_right_logical));
            style.corner_radii.bottom_right = pick(self.radius_br.or(bottom_right_logical));
            style.corner_radii.bottom_left = pick(self.radius_bl.or(bottom_left_logical));
        }
        let (border_inline_start_phys, border_inline_end_phys) = if ltr {
            (self.border_inline_start, self.border_inline_end)
        } else {
            (self.border_inline_end, self.border_inline_start)
        };
        if self.border_width.is_some()
            || self.border_top.is_some()
            || self.border_right.is_some()
            || self.border_bottom.is_some()
            || self.border_left.is_some()
            || self.border_inline_start.is_some()
            || self.border_inline_end.is_some()
            || self.border_block_start.is_some()
            || self.border_block_end.is_some()
        {
            let pick = |specific: Option<Pixels>| {
                specific.or(self.border_width).map(AbsoluteLength::Pixels)
            };
            style.border_widths.top = pick(self.border_top.or(self.border_block_start));
            style.border_widths.right = pick(self.border_right.or(border_inline_end_phys));
            style.border_widths.bottom = pick(self.border_bottom.or(self.border_block_end));
            style.border_widths.left = pick(self.border_left.or(border_inline_start_phys));
        }
        let padding_pick = |specific: Option<Pixels>, axis: Option<Pixels>| {
            specific
                .or(axis)
                .or(self.padding)
                .map(|value| DefiniteLength::Absolute(AbsoluteLength::Pixels(value)))
        };
        let (padding_inline_start_phys, padding_inline_end_phys) = if ltr {
            (self.padding_inline_start, self.padding_inline_end)
        } else {
            (self.padding_inline_end, self.padding_inline_start)
        };
        if self.padding.is_some()
            || self.padding_x.is_some()
            || self.padding_y.is_some()
            || self.padding_top.is_some()
            || self.padding_right.is_some()
            || self.padding_bottom.is_some()
            || self.padding_left.is_some()
            || self.padding_inline_start.is_some()
            || self.padding_inline_end.is_some()
            || self.padding_block_start.is_some()
            || self.padding_block_end.is_some()
        {
            style.padding = gpui::EdgesRefinement {
                top: padding_pick(
                    self.padding_top.or(self.padding_block_start),
                    self.padding_y,
                ),
                right: padding_pick(
                    self.padding_right.or(padding_inline_end_phys),
                    self.padding_x,
                ),
                bottom: padding_pick(
                    self.padding_bottom.or(self.padding_block_end),
                    self.padding_y,
                ),
                left: padding_pick(
                    self.padding_left.or(padding_inline_start_phys),
                    self.padding_x,
                ),
            };
        }
        let margin_pick = |specific: Option<Pixels>, axis: Option<Pixels>| {
            specific
                .or(axis)
                .or(self.margin)
                .map(|value| DefiniteLength::Absolute(AbsoluteLength::Pixels(value)).into())
        };
        let (margin_inline_start_phys, margin_inline_end_phys) = if ltr {
            (self.margin_inline_start, self.margin_inline_end)
        } else {
            (self.margin_inline_end, self.margin_inline_start)
        };
        if self.margin.is_some()
            || self.margin_x.is_some()
            || self.margin_y.is_some()
            || self.margin_top.is_some()
            || self.margin_right.is_some()
            || self.margin_bottom.is_some()
            || self.margin_left.is_some()
            || self.margin_inline_start.is_some()
            || self.margin_inline_end.is_some()
            || self.margin_block_start.is_some()
            || self.margin_block_end.is_some()
            || self.margin_left_auto == Some(true)
            || self.margin_right_auto == Some(true)
            || self.margin_top_auto == Some(true)
            || self.margin_bottom_auto == Some(true)
        {
            style.margin = gpui::EdgesRefinement {
                top: margin_pick(self.margin_top.or(self.margin_block_start), self.margin_y),
                right: margin_pick(self.margin_right.or(margin_inline_end_phys), self.margin_x),
                bottom: margin_pick(self.margin_bottom.or(self.margin_block_end), self.margin_y),
                left: margin_pick(self.margin_left.or(margin_inline_start_phys), self.margin_x),
            };
            if self.margin_left_auto == Some(true) {
                style.margin.left = Some(gpui::Length::Auto);
            }
            if self.margin_right_auto == Some(true) {
                style.margin.right = Some(gpui::Length::Auto);
            }
            if self.margin_top_auto == Some(true) {
                style.margin.top = Some(gpui::Length::Auto);
            }
            if self.margin_bottom_auto == Some(true) {
                style.margin.bottom = Some(gpui::Length::Auto);
            }
        }
        if self.position != Some(StylePosition::Static)
            && (self.inset_top.is_some()
                || self.inset_right.is_some()
                || self.inset_bottom.is_some()
                || self.inset_left.is_some()
                || self.inset_inline_start.is_some()
                || self.inset_inline_end.is_some()
                || self.inset_block_start.is_some()
                || self.inset_block_end.is_some())
        {
            let (inset_inline_start_phys, inset_inline_end_phys) = if ltr {
                (self.inset_inline_start, self.inset_inline_end)
            } else {
                (self.inset_inline_end, self.inset_inline_start)
            };
            style.inset = gpui::EdgesRefinement {
                top: self
                    .inset_top
                    .or(self.inset_block_start)
                    .map(StyleLength::to_gpui_length),
                right: self
                    .inset_right
                    .or(inset_inline_end_phys)
                    .map(StyleLength::to_gpui_length),
                bottom: self
                    .inset_bottom
                    .or(self.inset_block_end)
                    .map(StyleLength::to_gpui_length),
                left: self
                    .inset_left
                    .or(inset_inline_start_phys)
                    .map(StyleLength::to_gpui_length),
            };
        }
        if self.gap.is_some() || self.row_gap.is_some() || self.column_gap.is_some() {
            style.gap = gpui::SizeRefinement {
                width: self
                    .column_gap
                    .or(self.gap)
                    .map(|value| DefiniteLength::Absolute(AbsoluteLength::Pixels(value))),
                height: self
                    .row_gap
                    .or(self.gap)
                    .map(|value| DefiniteLength::Absolute(AbsoluteLength::Pixels(value))),
            };
        }
        if let Some(width) = self.width {
            style.size.width = Some(width.to_gpui_length());
        }
        if let Some(height) = self.height {
            style.size.height = Some(height.to_gpui_length());
        }
        if let Some(min_width) = self.min_width {
            style.min_size.width = Some(min_width.to_gpui_length());
        }
        if let Some(min_height) = self.min_height {
            style.min_size.height = Some(min_height.to_gpui_length());
        }
        if let Some(max_width) = self.max_width {
            style.max_size.width = Some(max_width.to_gpui_length());
        }
        if let Some(max_height) = self.max_height {
            style.max_size.height = Some(max_height.to_gpui_length());
        }
        if let Some(ratio) = self.aspect_ratio {
            style.aspect_ratio = Some(ratio);
        }
        if let Some(align_self) = self.align_self.and_then(StyleAlignSelf::to_gpui) {
            style.align_self = Some(align_self);
        }
        if self.overflow_x.is_some() || self.overflow_y.is_some() {
            style.overflow = gpui::PointRefinement {
                x: self.overflow_x.map(StyleOverflow::to_gpui),
                y: self.overflow_y.map(StyleOverflow::to_gpui),
            };
        }
        element
    }

    /// Build a standalone `StyleRefinement` from this style.
    #[must_use]
    pub fn to_refinement(self, theme: &Theme) -> StyleRefinement {
        self.apply(StyleRefinement::default(), theme)
    }
}
