//! primitives (split from `layout.rs`; see the parent module docs).

use crate::config::PlainUIConfig;
use crate::responsive::{ContainerCondition, ContainerMeasure, ResponsiveCondition};
use crate::style::{Style, StyleDirection, StyleLength};
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AlignContent, AlignItems, AlignSelf, App, Bounds, DefiniteLength, Display, Div, Element,
    ElementId, FlexDirection, FlexWrap, GlobalElementId, InspectorElementId, InteractiveElement,
    IntoElement, JustifyContent, LayoutId, ParentElement, Pixels, Refineable, Size,
    Style as GpuiStyle, StyleRefinement, Styled, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;

use super::container::*;
use super::flex::*;
use super::grid::*;
use super::intrinsic_inline::*;
use super::positioned::*;
use super::stack_box::*;
use super::*;

/// Flex direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum LayoutDirection {
    /// Horizontal, left to right.
    Row,
    /// Vertical, top to bottom (default).
    #[default]
    Column,
    /// Horizontal, right to left.
    RowReverse,
    /// Vertical, bottom to top.
    ColumnReverse,
}

impl LayoutDirection {
    pub(crate) fn to_gpui(self) -> FlexDirection {
        match self {
            LayoutDirection::Row => FlexDirection::Row,
            LayoutDirection::Column => FlexDirection::Column,
            LayoutDirection::RowReverse => FlexDirection::RowReverse,
            LayoutDirection::ColumnReverse => FlexDirection::ColumnReverse,
        }
    }
}

/// Cross-axis alignment of flex items.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayoutAlignItems {
    /// Start edge.
    Start,
    /// Center.
    Center,
    /// End edge.
    End,
    /// Stretch.
    Stretch,
    /// Baseline.
    Baseline,
}

impl LayoutAlignItems {
    pub(crate) fn to_gpui(self) -> AlignItems {
        match self {
            LayoutAlignItems::Start => AlignItems::Start,
            LayoutAlignItems::Center => AlignItems::Center,
            LayoutAlignItems::End => AlignItems::End,
            LayoutAlignItems::Stretch => AlignItems::Stretch,
            LayoutAlignItems::Baseline => AlignItems::Baseline,
        }
    }
}

/// Main-axis justification.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayoutJustify {
    /// Start edge.
    Start,
    /// Center.
    Center,
    /// End edge.
    End,
    /// Space between.
    Between,
    /// Space around.
    Around,
    /// Space evenly.
    Evenly,
}

impl LayoutJustify {
    pub(crate) fn to_gpui(self) -> JustifyContent {
        match self {
            LayoutJustify::Start => JustifyContent::Start,
            LayoutJustify::Center => JustifyContent::Center,
            LayoutJustify::End => JustifyContent::End,
            LayoutJustify::Between => JustifyContent::SpaceBetween,
            LayoutJustify::Around => JustifyContent::SpaceAround,
            LayoutJustify::Evenly => JustifyContent::SpaceEvenly,
        }
    }
}

/// Cross-axis line alignment (multi-line containers).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LayoutAlignContent {
    /// Start edge.
    Start,
    /// Center.
    Center,
    /// End edge.
    End,
    /// Space between lines.
    Between,
    /// Space around lines.
    Around,
    /// Space evenly between lines.
    Evenly,
    /// Stretch lines.
    Stretch,
}

impl LayoutAlignContent {
    pub(crate) fn to_gpui(self) -> AlignContent {
        match self {
            LayoutAlignContent::Start => AlignContent::Start,
            LayoutAlignContent::Center => AlignContent::Center,
            LayoutAlignContent::End => AlignContent::End,
            LayoutAlignContent::Between => AlignContent::SpaceBetween,
            LayoutAlignContent::Around => AlignContent::SpaceAround,
            LayoutAlignContent::Evenly => AlignContent::SpaceEvenly,
            LayoutAlignContent::Stretch => AlignContent::Stretch,
        }
    }
}

/// Reusable layout definition (const-friendly). Unset fields
/// inherit when merged (see [`LayoutConfig::merge`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LayoutConfig {
    /// Main-axis direction.
    pub direction: Option<LayoutDirection>,
    /// Cross-axis alignment.
    pub align_items: Option<LayoutAlignItems>,
    /// Main-axis justification.
    pub justify: Option<LayoutJustify>,
    /// Multi-line cross alignment.
    pub align_content: Option<LayoutAlignContent>,
    /// Wrap behaviour (`true` = wrap).
    pub wrap: Option<bool>,
    /// Reverse wrap direction (lines stack in reverse order).
    pub wrap_reverse: bool,
    /// Gap between items (logical px).
    pub gap: Option<f32>,
    /// Row gap (logical px).
    pub row_gap: Option<f32>,
    /// Column gap (logical px).
    pub column_gap: Option<f32>,
    /// Uniform padding (logical px).
    pub padding: Option<f32>,
}

impl LayoutConfig {
    /// Empty layout config (all inherited/default).
    pub const fn new() -> LayoutConfig {
        LayoutConfig {
            direction: None,
            align_items: None,
            justify: None,
            align_content: None,
            wrap: None,
            wrap_reverse: false,
            gap: None,
            row_gap: None,
            column_gap: None,
            padding: None,
        }
    }

    /// Horizontal row.
    #[must_use]
    pub const fn row(mut self) -> LayoutConfig {
        self.direction = Some(LayoutDirection::Row);
        self
    }

    /// Vertical column.
    #[must_use]
    pub const fn column(mut self) -> LayoutConfig {
        self.direction = Some(LayoutDirection::Column);
        self
    }

    /// Horizontal padding on all sides is not a layout field; see
    /// `padding` below. (Kept as a named constructor for presets.)
    #[must_use]
    pub const fn padding(mut self, value: f32) -> LayoutConfig {
        self.padding = Some(value);
        self
    }

    /// Merge `other` over `self` (set fields win).
    #[must_use]
    pub fn merge(self, other: LayoutConfig) -> LayoutConfig {
        LayoutConfig {
            direction: other.direction.or(self.direction),
            align_items: other.align_items.or(self.align_items),
            justify: other.justify.or(self.justify),
            align_content: other.align_content.or(self.align_content),
            wrap: other.wrap.or(self.wrap),
            wrap_reverse: other.wrap_reverse || self.wrap_reverse,
            gap: other.gap.or(self.gap),
            row_gap: other.row_gap.or(self.row_gap),
            column_gap: other.column_gap.or(self.column_gap),
            padding: other.padding.or(self.padding),
        }
    }

    /// Gap between items (logical px).
    #[must_use]
    pub const fn gap(mut self, value: f32) -> LayoutConfig {
        self.gap = Some(value);
        self
    }

    /// Allow wrapping.
    #[must_use]
    pub const fn wrap(mut self) -> LayoutConfig {
        self.wrap = Some(true);
        self
    }

    /// Wrap in reverse (lines stack backwards).
    #[must_use]
    pub const fn wrap_reverse(mut self) -> LayoutConfig {
        self.wrap = Some(true);
        self.wrap_reverse = true;
        self
    }

    /// Center items on the cross axis.
    #[must_use]
    pub const fn items_center(mut self) -> LayoutConfig {
        self.align_items = Some(LayoutAlignItems::Center);
        self
    }

    /// Justify content to the main-axis start.
    #[must_use]
    pub const fn justify_start(mut self) -> LayoutConfig {
        self.justify = Some(LayoutJustify::Start);
        self
    }

    /// Justify content centered on the main axis.
    #[must_use]
    pub const fn justify_center(mut self) -> LayoutConfig {
        self.justify = Some(LayoutJustify::Center);
        self
    }

    /// Space items evenly apart on the main axis.
    #[must_use]
    pub const fn justify_between(mut self) -> LayoutConfig {
        self.justify = Some(LayoutJustify::Between);
        self
    }

    /// Effective direction (default column).
    #[must_use]
    pub const fn effective_direction(self) -> LayoutDirection {
        match self.direction {
            Some(direction) => direction,
            None => LayoutDirection::Column,
        }
    }

    /// Apply this layout config to a refinement (display flex +
    /// direction/wrap/align/justify/gap/padding).
    pub fn apply_to(self, refinement: &mut StyleRefinement) {
        refinement.display = Some(Display::Flex);
        refinement.flex_direction = Some(self.effective_direction().to_gpui());
        refinement.flex_wrap = Some(match (self.wrap, self.wrap_reverse) {
            (Some(true), true) => FlexWrap::WrapReverse,
            (Some(true), false) => FlexWrap::Wrap,
            _ => FlexWrap::NoWrap,
        });
        if let Some(align) = self.align_items {
            refinement.align_items = Some(align.to_gpui());
        }
        if let Some(justify) = self.justify {
            refinement.justify_content = Some(justify.to_gpui());
        }
        if let Some(content) = self.align_content {
            refinement.align_content = Some(content.to_gpui());
        }
        if self.gap.is_some() || self.row_gap.is_some() || self.column_gap.is_some() {
            let gap = self.gap;
            refinement.gap = gpui::SizeRefinement {
                width: self
                    .column_gap
                    .or(gap)
                    .map(|v| DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(v)))),
                height: self
                    .row_gap
                    .or(gap)
                    .map(|v| DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(v)))),
            };
        }
        if let Some(padding) = self.padding {
            let value = DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(padding)));
            refinement.padding = gpui::EdgesRefinement {
                top: Some(value),
                right: Some(value),
                bottom: Some(value),
                left: Some(value),
            };
        }
    }
}

/// Scroll-wheel handler.
pub type ScrollHandler =
    std::rc::Rc<dyn Fn(&gpui::ScrollWheelEvent, &mut Window, &mut App) + 'static>;

pub(super) fn child_scoped<R>(
    theme: &Option<Theme>,
    config: &Option<Rc<PlainUIConfig>>,
    f: impl FnOnce() -> R,
) -> R {
    child_scoped_dir(theme, config, None, f)
}

/// Like [`child_scoped`] plus an optional layout-direction scope
/// for logical-property resolution during conversion.
pub(super) fn child_scoped_dir<R>(
    theme: &Option<Theme>,
    config: &Option<Rc<PlainUIConfig>>,
    direction: Option<StyleDirection>,
    f: impl FnOnce() -> R,
) -> R {
    match direction {
        Some(direction) => {
            crate::style::with_direction(direction, || child_scoped(theme, config, f))
        }
        None => match (theme, config) {
            (Some(theme), Some(config)) => crate::theme::with_scoped_theme(theme, || {
                crate::config::with_scoped_config(config, f)
            }),
            (Some(theme), None) => crate::theme::with_scoped_theme(theme, f),
            (None, Some(config)) => crate::config::with_scoped_config(config, f),
            (None, None) => f(),
        },
    }
}

/// PlainUI stacking order over layout ids: stable ascending by
/// recorded z-index, or `None` when every child is auto.
pub(super) fn stacking_layout_order(
    layout_ids: &[LayoutId],
    window: &mut Window,
) -> Option<Vec<usize>> {
    let mut any_nonzero = false;
    let mut levels = Vec::with_capacity(layout_ids.len());
    for layout_id in layout_ids {
        let level = window.z_index_for_layout(*layout_id);
        any_nonzero |= level != 0;
        levels.push(level);
    }
    if !any_nonzero {
        return None;
    }
    let mut order: Vec<usize> = (0..levels.len()).collect();
    order.sort_by_key(|&index| levels[index]);
    Some(order)
}
