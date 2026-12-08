//! Layout primitives on GPUI's Flex/Grid (Taffy) layout: [`Flex`],
//! [`Grid`], [`Stack`]/[`HStack`]/[`VStack`], [`Center`], [`Spacer`],
//! [`Wrap`], [`Split`], [`Box`], and the theme/config-scoping
//! [`Container`].
//!
//! GPUI 0.2.2 exposes flex fully; grid shipped as counts only
//! upstream, so PlainUI's vendored GPUI carries a minimal patch
//! adding explicit track templates (`Style::grid_template_*`,
//! see `vendor/gpui/README-PLAINUI.md`) — [`Grid`] exposes
//! px/fr/percent/auto/min-content/max-content/minmax tracks,
//! repeats (count/auto-fit/auto-fill), implicit tracks, and
//! auto-flow on top of the existing count/placement APIs.
//!
//! Layout definitions are reusable const data ([`LayoutConfig`]),
//! the same definitions load from `plainui.toml` presets
//! (`[layouts.<name>]`), and every layout component accepts the
//! unified [`Style`] plus scoped theme/config overrides.
//!
//! Responsive behaviour is integrated: [`Flex`] accepts viewport
//! and container-query rules evaluated at layout time (see
//! [`crate::responsive`]).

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
    fn to_gpui(self) -> FlexDirection {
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
    fn to_gpui(self) -> AlignItems {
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
    fn to_gpui(self) -> JustifyContent {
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
    fn to_gpui(self) -> AlignContent {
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

fn child_scoped<R>(
    theme: &Option<Theme>,
    config: &Option<Rc<PlainUIConfig>>,
    f: impl FnOnce() -> R,
) -> R {
    child_scoped_dir(theme, config, None, f)
}

/// Like [`child_scoped`] plus an optional layout-direction scope
/// for logical-property resolution during conversion.
fn child_scoped_dir<R>(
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
fn stacking_layout_order(layout_ids: &[LayoutId], window: &mut Window) -> Option<Vec<usize>> {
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

/// A responsive layout rule for [`Flex`]: when the viewport
/// condition matches, merge the layout config.
#[derive(Clone, Copy)]
pub enum FlexRule {
    /// Viewport condition → layout overrides.
    Viewport(ResponsiveCondition, LayoutConfig),
    /// Named-container condition → layout overrides.
    Container(&'static str, ContainerCondition, LayoutConfig),
}

/// Flex container (row/column, wrap, grow/shrink/basis as an item,
/// gap/alignment), with optional viewport/container responsive
/// rules evaluated at layout time.
pub struct Flex {
    id_hint: Option<gpui::ElementId>,
    config: LayoutConfig,
    style: Style,
    theme: Option<Theme>,
    scoped_config: Option<Rc<PlainUIConfig>>,
    grow: Option<f32>,
    shrink: Option<f32>,
    basis_px: Option<f32>,
    basis_percent: Option<f32>,
    basis_length: Option<StyleLength>,
    direction: Option<StyleDirection>,
    align_self: Option<AlignSelf>,
    rules: Vec<FlexRule>,
    on_scroll: Option<ScrollHandler>,
    /// (order, element) pairs; stable-sorted by order at build.
    /// Note: ordering is the *layout* order implemented by sorting
    /// children before layout — focus/accessibility order follows
    /// the same sorted order (documented in `LAYOUT.md`).
    children: Vec<(i32, gpui::AnyElement)>,
}

impl Flex {
    /// New empty flex container (column by default).
    #[must_use]
    pub fn new() -> Flex {
        Flex {
            id_hint: None,
            config: LayoutConfig::default(),
            style: Style::new(),
            theme: None,
            scoped_config: None,
            grow: None,
            shrink: None,
            basis_px: None,
            basis_percent: None,
            basis_length: None,
            direction: None,
            align_self: None,
            rules: Vec::new(),
            on_scroll: None,
            children: Vec::new(),
        }
    }

    /// Horizontal row.
    #[must_use]
    pub fn row(mut self) -> Flex {
        self.config.direction = Some(LayoutDirection::Row);
        self
    }

    /// Vertical column.
    #[must_use]
    pub fn column(mut self) -> Flex {
        self.config.direction = Some(LayoutDirection::Column);
        self
    }

    /// Reverse row.
    #[must_use]
    pub fn row_reverse(mut self) -> Flex {
        self.config.direction = Some(LayoutDirection::RowReverse);
        self
    }

    /// Reverse column.
    #[must_use]
    pub fn column_reverse(mut self) -> Flex {
        self.config.direction = Some(LayoutDirection::ColumnReverse);
        self
    }

    /// Allow wrapping.
    #[must_use]
    pub fn wrap(mut self) -> Flex {
        self.config.wrap = Some(true);
        self
    }

    /// Disable wrapping.
    #[must_use]
    pub fn nowrap(mut self) -> Flex {
        self.config.wrap = Some(false);
        self
    }

    /// Gap between items (logical px).
    #[must_use]
    pub fn gap(mut self, value: f32) -> Flex {
        self.config.gap = Some(value);
        self
    }

    /// Row gap (logical px).
    #[must_use]
    pub fn row_gap(mut self, value: f32) -> Flex {
        self.config.row_gap = Some(value);
        self
    }

    /// Column gap (logical px).
    #[must_use]
    pub fn column_gap(mut self, value: f32) -> Flex {
        self.config.column_gap = Some(value);
        self
    }

    /// Center items on the cross axis.
    #[must_use]
    pub fn items_center(mut self) -> Flex {
        self.config.align_items = Some(LayoutAlignItems::Center);
        self
    }

    /// Align items to the cross-axis start.
    #[must_use]
    pub fn items_start(mut self) -> Flex {
        self.config.align_items = Some(LayoutAlignItems::Start);
        self
    }

    /// Align items to the cross-axis end.
    #[must_use]
    pub fn items_end(mut self) -> Flex {
        self.config.align_items = Some(LayoutAlignItems::End);
        self
    }

    /// Stretch items on the cross axis.
    #[must_use]
    pub fn items_stretch(mut self) -> Flex {
        self.config.align_items = Some(LayoutAlignItems::Stretch);
        self
    }

    /// Justify content to the main-axis start.
    #[must_use]
    pub fn justify_start(mut self) -> Flex {
        self.config.justify = Some(LayoutJustify::Start);
        self
    }

    /// Justify content centered.
    #[must_use]
    pub fn justify_center(mut self) -> Flex {
        self.config.justify = Some(LayoutJustify::Center);
        self
    }

    /// Justify content to the main-axis end.
    #[must_use]
    pub fn justify_end(mut self) -> Flex {
        self.config.justify = Some(LayoutJustify::End);
        self
    }

    /// Space items between with equal gaps at the edges removed.
    #[must_use]
    pub fn justify_between(mut self) -> Flex {
        self.config.justify = Some(LayoutJustify::Between);
        self
    }

    /// Space items with equal surrounding gaps.
    #[must_use]
    pub fn justify_around(mut self) -> Flex {
        self.config.justify = Some(LayoutJustify::Around);
        self
    }

    /// Space items evenly.
    #[must_use]
    pub fn justify_evenly(mut self) -> Flex {
        self.config.justify = Some(LayoutJustify::Evenly);
        self
    }

    /// Grow factor as a flex item.
    #[must_use]
    pub fn grow(mut self, factor: f32) -> Flex {
        self.grow = Some(factor.max(0.0));
        self
    }

    /// Shrink factor as a flex item.
    #[must_use]
    pub fn shrink(mut self, factor: f32) -> Flex {
        self.shrink = Some(factor.max(0.0));
        self
    }

    /// Flex basis in logical px.
    #[must_use]
    pub fn basis_px(mut self, value: f32) -> Flex {
        self.basis_px = Some(value.max(0.0));
        self
    }

    /// Flex basis as a fraction of the parent main size.
    #[must_use]
    pub fn basis_percent(mut self, fraction: f32) -> Flex {
        self.basis_percent = Some(fraction.max(0.0));
        self
    }

    /// Flex basis from any [`StyleLength`] (px/rem/percent/units).
    #[must_use]
    pub fn basis_length(mut self, value: StyleLength) -> Flex {
        self.basis_length = Some(value);
        self
    }

    /// Automatic flex basis (content-based).
    #[must_use]
    pub fn basis_auto(mut self) -> Flex {
        self.basis_length = Some(StyleLength::Auto);
        self
    }

    /// Apply a reusable layout config.
    #[must_use]
    pub fn config(mut self, config: LayoutConfig) -> Flex {
        self.config = self.config.merge(config);
        self
    }

    /// Apply a named layout preset from the active config, if any.
    #[must_use]
    pub fn preset(self, name: &str) -> Flex {
        match crate::config::current().layout_named(name) {
            Some(config) => self.config(config),
            None => self,
        }
    }

    /// Unified style overrides for the container element.
    #[must_use]
    pub fn style(mut self, style: Style) -> Flex {
        self.style = self.style.merge(style);
        self
    }

    /// Explicit theme for this subtree (children built afterwards
    /// resolve against it; see scoped themes).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Flex {
        self.theme = Some(theme);
        self
    }

    /// Layout writing direction for this subtree: scopes logical
    /// property resolution for children built afterwards and
    /// flips row direction under RTL.
    #[must_use]
    pub fn direction(mut self, direction: StyleDirection) -> Flex {
        self.direction = Some(direction);
        self.style = self.style.direction(direction);
        self
    }

    /// Align multi-line content to the cross-axis start.
    #[must_use]
    pub fn content_start(mut self) -> Flex {
        self.config.align_content = Some(LayoutAlignContent::Start);
        self
    }

    /// Align multi-line content centered on the cross axis.
    #[must_use]
    pub fn content_center(mut self) -> Flex {
        self.config.align_content = Some(LayoutAlignContent::Center);
        self
    }

    /// Align multi-line content to the cross-axis end.
    #[must_use]
    pub fn content_end(mut self) -> Flex {
        self.config.align_content = Some(LayoutAlignContent::End);
        self
    }

    /// Space multi-line content evenly apart.
    #[must_use]
    pub fn content_between(mut self) -> Flex {
        self.config.align_content = Some(LayoutAlignContent::Between);
        self
    }

    /// Stretch multi-line content.
    #[must_use]
    pub fn content_stretch(mut self) -> Flex {
        self.config.align_content = Some(LayoutAlignContent::Stretch);
        self
    }

    /// Align items to inline-start (cross axis in columns:
    /// left under LTR, right under RTL).
    #[must_use]
    pub fn items_inline_start(mut self) -> Flex {
        self.config.align_items = Some(if self.direction == Some(StyleDirection::Rtl) {
            LayoutAlignItems::End
        } else {
            LayoutAlignItems::Start
        });
        self
    }

    /// Align items to inline-end.
    #[must_use]
    pub fn items_inline_end(mut self) -> Flex {
        self.config.align_items = Some(if self.direction == Some(StyleDirection::Rtl) {
            LayoutAlignItems::Start
        } else {
            LayoutAlignItems::End
        });
        self
    }

    /// Scoped PlainUI configuration for children built afterwards.
    #[must_use]
    pub fn scoped_config(mut self, config: PlainUIConfig) -> Flex {
        self.scoped_config = Some(Rc::new(config));
        self
    }

    /// Layout overrides when the viewport matches `condition`
    /// (evaluated at layout time; later rules win per field).
    #[must_use]
    pub fn responsive(mut self, condition: ResponsiveCondition, config: LayoutConfig) -> Flex {
        self.rules.push(FlexRule::Viewport(condition, config));
        self
    }

    /// Layout overrides when the named ancestor container matches.
    #[must_use]
    pub fn container_query(
        mut self,
        name: &'static str,
        condition: ContainerCondition,
        config: LayoutConfig,
    ) -> Flex {
        self.rules
            .push(FlexRule::Container(name, condition, config));
        self
    }

    /// Element id (required for `on_scroll` wrapper identity when
    /// several scrollable flexes are siblings).
    #[must_use]
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Flex {
        self.id_hint = Some(id.into());
        self
    }

    /// Scroll-wheel handler (fires for wheel events over this container).
    #[must_use]
    pub fn on_scroll(
        mut self,
        handler: impl Fn(&gpui::ScrollWheelEvent, &mut Window, &mut App) + 'static,
    ) -> Flex {
        self.on_scroll = Some(std::rc::Rc::new(handler));
        self
    }

    /// Append a child (converted under this flex's scoped theme/config).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Flex {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(&theme, &config, direction, || child.into_any_element());
        self.children.push((0, converted));
        self
    }

    /// Append a child with an explicit layout order (lower first;
    /// stable for ties). GPUI/Taffy 0.9 has no `order` property, so
    /// ordering is realized by sorting children before layout —
    /// focus and accessibility order follow the same sequence.
    #[must_use]
    pub fn child_ordered(mut self, order: i32, child: impl IntoElement) -> Flex {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(&theme, &config, direction, || child.into_any_element());
        self.children.push((order, converted));
        self
    }

    /// Append a child at an explicit stacking level (higher paints
    /// and hit-tests above; stable for ties). Implemented by
    /// wrapping the child in a z-indexed div.
    #[must_use]
    pub fn child_z(mut self, z_index: i32, child: impl IntoElement) -> Flex {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(&theme, &config, direction, || {
            div().z_index(z_index).child(child).into_any_element()
        });
        self.children.push((0, converted));
        self
    }

    /// Append a viewport-fixed child (removed from flow).
    #[must_use]
    pub fn child_fixed(mut self, child: Fixed) -> Flex {
        self.children.push((0, child.into_any_element()));
        self
    }

    /// Append a scroll-sticky child (in flow; pins in its scroll
    /// container).
    #[must_use]
    pub fn child_sticky(mut self, child: Sticky) -> Flex {
        self.children.push((0, child.into_any_element()));
        self
    }

    /// Append many children (see [`Flex::child`]).
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = gpui::AnyElement>) -> Flex {
        self.children
            .extend(children.into_iter().map(|child| (0, child)));
        self
    }

    /// Wrap in reverse (lines stack backwards).
    #[must_use]
    pub fn wrap_reverse(mut self) -> Flex {
        self.config = self.config.wrap_reverse();
        self
    }

    /// Align items on the text baseline (cross axis).
    #[must_use]
    pub fn items_baseline(mut self) -> Flex {
        self.config.align_items = Some(LayoutAlignItems::Baseline);
        self
    }

    fn effective_config(&self, window: &Window, own_path: &[ElementId]) -> LayoutConfig {
        let mut effective = self.config;
        let viewport = window.viewport_size();
        let scale = window.scale_factor();
        for rule in &self.rules {
            let applies = match *rule {
                FlexRule::Viewport(condition, _) => condition.matches(viewport, scale),
                FlexRule::Container(name, condition, _) => {
                    crate::responsive::lookup_container_size(name, own_path)
                        .is_some_and(|size| condition.matches(size))
                }
            };
            if applies {
                let extra = match *rule {
                    FlexRule::Viewport(_, config) | FlexRule::Container(_, _, config) => config,
                };
                effective = effective.merge(extra);
            }
        }
        effective
    }

    fn refinement(&self, config: LayoutConfig, theme: &Theme) -> StyleRefinement {
        let mut refinement = self.style.to_refinement(theme);
        config.apply_to(&mut refinement);
        // RTL: mirror the row axis (justify start/end follow via
        // the reversed direction, matching CSS behaviour).
        if self.direction == Some(StyleDirection::Rtl) {
            refinement.flex_direction = Some(match config.effective_direction() {
                LayoutDirection::Row => FlexDirection::RowReverse,
                LayoutDirection::RowReverse => FlexDirection::Row,
                other => other.to_gpui(),
            });
        }
        if let Some(grow) = self.grow {
            refinement.flex_grow = Some(grow);
        }
        if let Some(shrink) = self.shrink {
            refinement.flex_shrink = Some(shrink);
        }
        if let Some(basis) = self.basis_length {
            refinement.flex_basis = Some(basis.to_gpui_length());
        } else if let Some(basis) = self.basis_px {
            refinement.flex_basis =
                Some(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(basis))).into());
        } else if let Some(fraction) = self.basis_percent {
            refinement.flex_basis = Some(DefiniteLength::Fraction(fraction).into());
        }
        if let Some(align_self) = self.align_self {
            refinement.align_self = Some(align_self);
        }
        refinement
    }
}

impl Default for Flex {
    fn default() -> Flex {
        Flex::new()
    }
}

impl std::fmt::Debug for Flex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Flex")
            .field("children", &self.children.len())
            .finish_non_exhaustive()
    }
}

/// Custom element used when a [`Flex`] has responsive rules: layout
/// style is computed in `request_layout` from the live viewport /
/// container measurements.
pub(crate) struct FlexElement {
    flex: Flex,
}

impl Element for FlexElement {
    type RequestLayoutState = Vec<LayoutId>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Vec<LayoutId>) {
        let own_path: Vec<ElementId> = id.map_or_else(Vec::new, |gid| gid.to_vec());
        let config = self.flex.effective_config(window, &own_path);
        let theme = resolve_theme(self.flex.theme.clone());
        let child_layouts: Vec<LayoutId> = self
            .flex
            .children
            .iter_mut()
            .map(|child| child.1.request_layout(window, cx))
            .collect();
        let refinement = self.flex.refinement(config, &theme);
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        let layout_id = window.request_layout(style, child_layouts.iter().copied(), cx);
        (layout_id, child_layouts)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Vec<LayoutId>,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Structural order: focus/accessibility registration must
        // not follow z-index (paint/hit order are z-sorted).
        for child in &mut self.flex.children {
            child.1.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut Vec<LayoutId>,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        match stacking_layout_order(request_layout, window) {
            Some(order) => {
                for index in order {
                    self.flex.children[index].1.paint(window, cx);
                }
            }
            None => {
                for child in &mut self.flex.children {
                    child.1.paint(window, cx);
                }
            }
        }
    }
}

impl IntoElement for FlexElement {
    type Element = FlexElement;

    fn into_element(self) -> FlexElement {
        self
    }
}

impl IntoElement for Flex {
    type Element = gpui::AnyElement;

    fn into_element(mut self) -> gpui::AnyElement {
        self.children.sort_by_key(|(order, _)| *order);
        if !self.rules.is_empty() {
            let element = FlexElement { flex: self };
            if let Some(handler) = &element.flex.on_scroll {
                let handler = handler.clone();
                let scroll_id = element
                    .flex
                    .id_hint
                    .clone()
                    .unwrap_or_else(|| gpui::ElementId::Name("plainui-flex-scroll".into()));
                return <gpui::Div as gpui::InteractiveElement>::id(div(), scroll_id)
                    .on_scroll_wheel(move |event, window, cx| {
                        handler(event, window, cx);
                    })
                    .child(element)
                    .into_any_element();
            }
            return element.into_any_element();
        }
        let theme = resolve_theme(self.theme.clone());
        let config = self.config;
        let refinement = self.refinement(config, &theme);
        let mut element = div();
        element.style().refine(&refinement);
        // (scroll handler applied via stateful wrapper below)
        for (_order, child) in self.children {
            element = element.child(child);
        }
        match &self.on_scroll {
            Some(handler) => {
                let handler = handler.clone();
                let scroll_id = self
                    .id_hint
                    .clone()
                    .unwrap_or_else(|| gpui::ElementId::Name("plainui-flex-scroll".into()));
                <gpui::Div as gpui::InteractiveElement>::id(div(), scroll_id)
                    .on_scroll_wheel(move |event, window, cx| {
                        handler(event, window, cx);
                    })
                    .child(element)
                    .into_any_element()
            }
            None => element.into_any_element(),
        }
    }
}

/// Vertical stack (flex column with a default gap).
#[must_use]
#[allow(non_snake_case)]
pub fn Stack() -> Flex {
    Flex::new().column().gap(8.0)
}

/// Horizontal stack (flex row with a default gap).
#[must_use]
#[allow(non_snake_case)]
pub fn HStack() -> Flex {
    Flex::new().row().gap(8.0)
}

/// Vertical stack alias.
#[must_use]
#[allow(non_snake_case)]
pub fn VStack() -> Flex {
    Flex::new().column().gap(8.0)
}

/// Centers its single child on both axes (fills the parent).
pub struct Center {
    child: Option<gpui::AnyElement>,
    style: Style,
    theme: Option<Theme>,
}

impl Center {
    /// New centering container.
    #[must_use]
    pub fn new() -> Center {
        Center {
            child: None,
            style: Style::new(),
            theme: None,
        }
    }

    /// Centered child.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Center {
        self.child = Some(child.into_any_element());
        self
    }

    /// Unified style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> Center {
        self.style = self.style.merge(style);
        self
    }

    /// Explicit theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Center {
        self.theme = Some(theme);
        self
    }
}

impl Default for Center {
    fn default() -> Center {
        Center::new()
    }
}

impl IntoElement for Center {
    type Element = Div;

    fn into_element(self) -> Div {
        let theme = resolve_theme(self.theme.clone());
        let mut element = div().flex().items_center().justify_center().size_full();
        element = self.style.apply(element, &theme);
        match self.child {
            Some(child) => element.child(child),
            None => element,
        }
    }
}

/// Flexible empty space (greedy spacer along the parent's main axis).
pub struct Spacer {
    grow: f32,
}

impl Spacer {
    /// New spacer (grow factor 1).
    #[must_use]
    pub fn new() -> Spacer {
        Spacer { grow: 1.0 }
    }

    /// Grow factor.
    #[must_use]
    pub fn grow(mut self, factor: f32) -> Spacer {
        self.grow = factor.max(0.0);
        self
    }
}

impl Default for Spacer {
    fn default() -> Spacer {
        Spacer::new()
    }
}

impl IntoElement for Spacer {
    type Element = Div;

    fn into_element(self) -> Div {
        let mut element = div();
        element.style().flex_grow = Some(self.grow);
        element
    }
}

/// Wrapping flex row (items flow onto new lines as needed).
#[must_use]
#[allow(non_snake_case)]
pub fn Wrap() -> Flex {
    Flex::new().row().wrap()
}

/// Two-pane split layout along an axis. `ratio` is the first pane's
/// share of the main axis (0.0–1.0, clamped).
pub struct Split {
    horizontal: bool,
    ratio: f32,
    first: Option<gpui::AnyElement>,
    second: Option<gpui::AnyElement>,
    gap: Option<f32>,
}

impl Split {
    /// New horizontal split.
    #[must_use]
    pub fn horizontal() -> Split {
        Split {
            horizontal: true,
            ratio: 0.5,
            first: None,
            second: None,
            gap: None,
        }
    }

    /// New vertical split.
    #[must_use]
    pub fn vertical() -> Split {
        Split {
            horizontal: false,
            ratio: 0.5,
            first: None,
            second: None,
            gap: None,
        }
    }

    /// First pane share of the main axis.
    #[must_use]
    pub fn ratio(mut self, ratio: f32) -> Split {
        self.ratio = ratio.clamp(0.0, 1.0);
        self
    }

    /// Gap between panes (logical px).
    #[must_use]
    pub fn gap(mut self, value: f32) -> Split {
        self.gap = Some(value);
        self
    }

    /// First pane content.
    #[must_use]
    pub fn first(mut self, content: impl IntoElement) -> Split {
        self.first = Some(content.into_any_element());
        self
    }

    /// Second pane content.
    #[must_use]
    pub fn second(mut self, content: impl IntoElement) -> Split {
        self.second = Some(content.into_any_element());
        self
    }
}

impl IntoElement for Split {
    type Element = Div;

    fn into_element(self) -> Div {
        let mut root = div().flex().size_full();
        root = if self.horizontal {
            root.flex_row()
        } else {
            root.flex_col()
        };
        if let Some(gap) = self.gap {
            root = root.gap(px(gap));
        }
        let first_basis = if self.horizontal {
            DefiniteLength::Fraction(self.ratio)
        } else {
            DefiniteLength::Fraction(self.ratio)
        };
        let second_basis = DefiniteLength::Fraction(1.0 - self.ratio);
        let mut first = div().flex();
        first.style().flex_basis = Some(first_basis.into());
        if let Some(content) = self.first {
            first = first.child(content);
        }
        let mut second = div().flex();
        second.style().flex_basis = Some(second_basis.into());
        if let Some(content) = self.second {
            second = second.child(content);
        }
        root.child(first).child(second)
    }
}

/// Basic styled box: a div shell applying a unified [`Style`]
/// (padding/gap/background/…) around children.
pub struct Box {
    style: Style,
    theme: Option<Theme>,
    scoped_config: Option<Rc<PlainUIConfig>>,
    direction: Option<StyleDirection>,
    children: Vec<gpui::AnyElement>,
}

impl Box {
    /// New empty box.
    #[must_use]
    pub fn new() -> Box {
        Box {
            style: Style::new(),
            theme: None,
            scoped_config: None,
            direction: None,
            children: Vec::new(),
        }
    }

    /// Viewport-fixed positioning (see [`Fixed`]).
    #[must_use]
    pub fn fixed(mut self) -> Box {
        self.style = self.style.fixed();
        self
    }

    /// Scroll-sticky positioning (see [`Sticky`]).
    #[must_use]
    pub fn sticky(mut self) -> Box {
        self.style = self.style.sticky();
        self
    }

    /// Layout direction scoped over children built afterwards.
    #[must_use]
    pub fn direction(mut self, direction: StyleDirection) -> Box {
        self.direction = Some(direction);
        self.style = self.style.direction(direction);
        self
    }

    /// Unified style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> Box {
        self.style = self.style.merge(style);
        self
    }

    /// Explicit theme (also scopes children built afterwards).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Box {
        self.theme = Some(theme);
        self
    }

    /// Scoped config for children built afterwards.
    #[must_use]
    pub fn scoped_config(mut self, config: PlainUIConfig) -> Box {
        self.scoped_config = Some(Rc::new(config));
        self
    }

    /// Append a child (converted under this box's scope).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Box {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(&theme, &config, direction, || child.into_any_element());
        self.children.push(converted);
        self
    }

    /// Append many children.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = gpui::AnyElement>) -> Box {
        self.children.extend(children);
        self
    }
}

impl Default for Box {
    fn default() -> Box {
        Box::new()
    }
}

impl IntoElement for Box {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let mut element = div().flex().flex_col();
        element = self.style.apply(element, &theme);
        for child in self.children {
            element = element.child(child);
        }
        let mut el = element.into_any_element();
        let intrinsic = |mode: Option<StyleLength>| {
            matches!(
                mode,
                Some(
                    StyleLength::MinContent | StyleLength::MaxContent | StyleLength::FitContent(_)
                )
            )
        };
        if intrinsic(self.style.width) || intrinsic(self.style.height) {
            el = Intrinsic::wrap(
                el,
                if intrinsic(self.style.width) {
                    self.style.width
                } else {
                    None
                },
                if intrinsic(self.style.height) {
                    self.style.height
                } else {
                    None
                },
                self.theme.clone(),
            )
            .into_any_element();
        }
        match self.style.position {
            Some(crate::style::StylePosition::Fixed) => {
                el = Fixed::from_style(self.style, el).into_any_element();
            }
            Some(crate::style::StylePosition::Sticky) => {
                el = Sticky::from_style(self.style, el).into_any_element();
            }
            _ => {}
        }
        el
    }
}

/// Resolve a positioning inset to logical px. Percentages and
/// container units resolve against the given bases (viewport for
/// fixed, scrollport for sticky); viewport units against the
/// window; intrinsic/auto insets resolve to `None`.
fn resolve_position_inset(
    value: StyleLength,
    base_width: f32,
    base_height: f32,
    window: &Window,
) -> Option<f32> {
    let viewport = window.viewport_size();
    let vw = f32::from(viewport.width);
    let vh = f32::from(viewport.height);
    Some(match value {
        StyleLength::Px(p) => f32::from(p),
        StyleLength::Rems(r) => f32::from(r * window.rem_size()),
        StyleLength::Percent(f) => f * base_width,
        StyleLength::ViewportWidth(f) => f * vw,
        StyleLength::ViewportHeight(f) => f * vh,
        StyleLength::ViewportMin(f) => f * vw.min(vh),
        StyleLength::ViewportMax(f) => f * vw.max(vh),
        StyleLength::ContainerWidth(f) => f * base_width,
        StyleLength::ContainerHeight(f) => f * base_height,
        StyleLength::ContainerMin(f) => f * base_width.min(base_height),
        StyleLength::ContainerMax(f) => f * base_width.max(base_height),
        StyleLength::ContainerInline(f) => f * base_width,
        StyleLength::ContainerBlock(f) => f * base_height,
        StyleLength::Auto
        | StyleLength::MinContent
        | StyleLength::MaxContent
        | StyleLength::FitContent(_) => return None,
    })
}

fn resolve_position_inset_y(
    value: StyleLength,
    base_width: f32,
    base_height: f32,
    window: &Window,
) -> Option<f32> {
    // Percent insets on the block axis resolve against height.
    let viewport = window.viewport_size();
    let vw = f32::from(viewport.width);
    let vh = f32::from(viewport.height);
    Some(match value {
        StyleLength::Px(p) => f32::from(p),
        StyleLength::Rems(r) => f32::from(r * window.rem_size()),
        StyleLength::Percent(f) => f * base_height,
        StyleLength::ViewportWidth(f) => f * vw,
        StyleLength::ViewportHeight(f) => f * vh,
        StyleLength::ViewportMin(f) => f * vw.min(vh),
        StyleLength::ViewportMax(f) => f * vw.max(vh),
        StyleLength::ContainerWidth(f) => f * base_width,
        StyleLength::ContainerHeight(f) => f * base_height,
        StyleLength::ContainerMin(f) => f * base_width.min(base_height),
        StyleLength::ContainerMax(f) => f * base_width.max(base_height),
        StyleLength::ContainerInline(f) => f * base_width,
        StyleLength::ContainerBlock(f) => f * base_height,
        StyleLength::Auto
        | StyleLength::MinContent
        | StyleLength::MaxContent
        | StyleLength::FitContent(_) => return None,
    })
}

/// Nearest scroll viewport bounds for `own_path`: longest proper
/// path prefix among PlainUI `ScrollArea` publications and raw
/// GPUI scroll contexts recorded this frame.
pub(crate) fn nearest_scroll_bounds(
    window: &Window,
    own_path: &[ElementId],
) -> Option<Bounds<Pixels>> {
    nearest_scroll_state(window, own_path).map(|(bounds, _, _)| bounds)
}

/// Nearest scroll state (bounds, offset, max offset) for a path.
fn nearest_scroll_state(
    window: &Window,
    own_path: &[ElementId],
) -> Option<(Bounds<Pixels>, gpui::Point<Pixels>, Size<Pixels>)> {
    let mut best: Option<(usize, Bounds<Pixels>, gpui::Point<Pixels>, Size<Pixels>)> = None;
    if let Some(publish) = crate::components::scrollbar::lookup_scroll_for_path(window, own_path) {
        best = Some((
            publish.path.len(),
            publish.bounds,
            publish.offset,
            publish.max_offset,
        ));
    }
    for context in window.scroll_contexts() {
        if context.path.len() < own_path.len()
            && own_path[..context.path.len()] == context.path[..]
            && best
                .as_ref()
                .is_none_or(|(len, _, _, _)| context.path.len() > *len)
        {
            best = Some((
                context.path.len(),
                context.bounds,
                context.offset,
                context.max_offset,
            ));
        }
    }
    best.map(|(_, bounds, offset, max_offset)| (bounds, offset, max_offset))
}

fn position_insets_from_style(
    style: &Style,
) -> (
    Option<StyleLength>,
    Option<StyleLength>,
    Option<StyleLength>,
    Option<StyleLength>,
) {
    let ltr = crate::style::current_direction() == StyleDirection::Ltr;
    let inline_start = if ltr {
        style.inset_inline_start
    } else {
        style.inset_inline_end
    };
    let inline_end = if ltr {
        style.inset_inline_end
    } else {
        style.inset_inline_start
    };
    (
        style.inset_top.or(style.inset_block_start),
        style.inset_right.or(inline_end),
        style.inset_bottom.or(style.inset_block_end),
        style.inset_left.or(inline_start),
    )
}

/// Viewport-fixed positioning element: removed from flow, pinned
/// to the window viewport regardless of ancestor scrolling (the
/// prepaint shift cancels ancestor scroll offsets and clears
/// ancestor content masks, so hit-testing, paint, and semantics
/// all use the fixed bounds). Percentage insets resolve against
/// the viewport.
pub struct Fixed {
    child: Option<gpui::AnyElement>,
    style: Style,
    theme: Option<Theme>,
    top: Option<StyleLength>,
    right: Option<StyleLength>,
    bottom: Option<StyleLength>,
    left: Option<StyleLength>,
}

impl Fixed {
    /// New empty fixed element.
    #[must_use]
    pub fn new() -> Fixed {
        Fixed {
            child: None,
            style: Style::new(),
            theme: None,
            top: None,
            right: None,
            bottom: None,
            left: None,
        }
    }

    /// Wrap `child` as fixed content.
    #[must_use]
    pub fn wrapped(child: impl IntoElement) -> Fixed {
        Fixed::new().child(child)
    }

    pub(crate) fn from_style(style: Style, child: gpui::AnyElement) -> Fixed {
        let (top, right, bottom, left) = position_insets_from_style(&style);
        Fixed {
            child: Some(child),
            style,
            theme: None,
            top,
            right,
            bottom,
            left,
        }
    }

    /// Child content.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Fixed {
        let theme = self.theme.clone();
        self.child = Some(child_scoped(&theme, &None, || child.into_any_element()));
        self
    }

    /// Unified style for the fixed element's own box (its size,
    /// padding, background, …). Insets come from the inset
    /// builders or the style's inset fields.
    #[must_use]
    pub fn style(mut self, style: Style) -> Fixed {
        self.style = self.style.merge(style);
        let (top, right, bottom, left) = position_insets_from_style(&self.style);
        if self.top.is_none() {
            self.top = top;
        }
        if self.right.is_none() {
            self.right = right;
        }
        if self.bottom.is_none() {
            self.bottom = bottom;
        }
        if self.left.is_none() {
            self.left = left;
        }
        self
    }

    /// Explicit theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Fixed {
        self.theme = Some(theme);
        self
    }

    /// Top inset (logical px).
    #[must_use]
    pub fn top(mut self, value: f32) -> Fixed {
        self.top = Some(StyleLength::Px(px(value)));
        self
    }

    /// Right inset (logical px).
    #[must_use]
    pub fn right(mut self, value: f32) -> Fixed {
        self.right = Some(StyleLength::Px(px(value)));
        self
    }

    /// Bottom inset (logical px).
    #[must_use]
    pub fn bottom(mut self, value: f32) -> Fixed {
        self.bottom = Some(StyleLength::Px(px(value)));
        self
    }

    /// Left inset (logical px).
    #[must_use]
    pub fn left(mut self, value: f32) -> Fixed {
        self.left = Some(StyleLength::Px(px(value)));
        self
    }

    /// All insets (logical px).
    #[must_use]
    pub fn inset(self, value: f32) -> Fixed {
        self.top(value).right(value).bottom(value).left(value)
    }

    /// Stacking level among siblings.
    #[must_use]
    pub fn z_index(mut self, value: i32) -> Fixed {
        self.style = self.style.z_index(value);
        self
    }

    /// Logical inline-start inset (resolved at call time).
    #[must_use]
    pub fn inset_inline_start(mut self, value: f32) -> Fixed {
        if crate::style::current_direction() == StyleDirection::Ltr {
            self.left = Some(StyleLength::Px(px(value)));
        } else {
            self.right = Some(StyleLength::Px(px(value)));
        }
        self
    }

    /// Logical inline-end inset.
    #[must_use]
    pub fn inset_inline_end(mut self, value: f32) -> Fixed {
        if crate::style::current_direction() == StyleDirection::Ltr {
            self.right = Some(StyleLength::Px(px(value)));
        } else {
            self.left = Some(StyleLength::Px(px(value)));
        }
        self
    }
}

impl Default for Fixed {
    fn default() -> Fixed {
        Fixed::new()
    }
}

impl Element for Fixed {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let theme = resolve_theme(self.theme.clone());
        let child_layout = self
            .child
            .as_mut()
            .map(|child| child.request_layout(window, cx));
        let mut refinement = self.style.to_refinement(&theme);
        refinement.display = Some(Display::Flex);
        refinement.position = Some(gpui::Position::Absolute);
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        let layout_id = match child_layout {
            Some(child_layout) => window.request_layout(style, [child_layout], cx),
            None => window.request_layout(style, [], cx),
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(child) = &mut self.child else {
            return;
        };
        let viewport = window.viewport_size();
        let vw = f32::from(viewport.width);
        let vh = f32::from(viewport.height);
        let mut desired = bounds.origin;
        if let Some(left) = self
            .left
            .and_then(|v| resolve_position_inset(v, vw, vh, window))
        {
            desired.x = px(left);
        } else if let Some(right) = self
            .right
            .and_then(|v| resolve_position_inset(v, vw, vh, window))
        {
            desired.x = px(vw - f32::from(bounds.size.width) - right);
        }
        if let Some(top) = self
            .top
            .and_then(|v| resolve_position_inset_y(v, vw, vh, window))
        {
            desired.y = px(top);
        } else if let Some(bottom) = self
            .bottom
            .and_then(|v| resolve_position_inset_y(v, vw, vh, window))
        {
            desired.y = px(vh - f32::from(bounds.size.height) - bottom);
        }
        let shift = desired - bounds.origin;
        if shift.x == px(0.0) && shift.y == px(0.0) {
            child.prepaint(window, cx);
        } else {
            window.with_cleared_content_mask(|window| {
                window.with_element_offset(shift, |window| {
                    child.prepaint(window, cx);
                });
            });
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            window.with_cleared_content_mask(|window| {
                child.paint(window, cx);
            });
        }
    }
}

impl IntoElement for Fixed {
    type Element = Fixed;

    fn into_element(self) -> Fixed {
        self
    }
}

/// Scroll-sticky positioning element: in flow normally; when
/// scrolling would move it past its inset inside the nearest
/// ancestor `ScrollArea`, it pins to the inset, releasing at its
/// parent's bounds. Outside a scroll container it behaves as
/// relative content. Elements larger than the scrollport pin
/// their start edge (the far edge is unreachable by scrolling,
/// as in CSS).
pub struct Sticky {
    child: Option<gpui::AnyElement>,
    style: Style,
    theme: Option<Theme>,
    top: Option<StyleLength>,
    right: Option<StyleLength>,
    bottom: Option<StyleLength>,
    left: Option<StyleLength>,
}

impl Sticky {
    /// New empty sticky element.
    #[must_use]
    pub fn new() -> Sticky {
        Sticky {
            child: None,
            style: Style::new(),
            theme: None,
            top: None,
            right: None,
            bottom: None,
            left: None,
        }
    }

    /// Wrap `child` as sticky content.
    #[must_use]
    pub fn wrapped(child: impl IntoElement) -> Sticky {
        Sticky::new().child(child)
    }

    pub(crate) fn from_style(style: Style, child: gpui::AnyElement) -> Sticky {
        let (top, right, bottom, left) = position_insets_from_style(&style);
        Sticky {
            child: Some(child),
            style,
            theme: None,
            top,
            right,
            bottom,
            left,
        }
    }

    /// Child content.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Sticky {
        let theme = self.theme.clone();
        self.child = Some(child_scoped(&theme, &None, || child.into_any_element()));
        self
    }

    /// Unified style for the sticky element's own box.
    #[must_use]
    pub fn style(mut self, style: Style) -> Sticky {
        self.style = self.style.merge(style);
        let (top, right, bottom, left) = position_insets_from_style(&self.style);
        if self.top.is_none() {
            self.top = top;
        }
        if self.right.is_none() {
            self.right = right;
        }
        if self.bottom.is_none() {
            self.bottom = bottom;
        }
        if self.left.is_none() {
            self.left = left;
        }
        self
    }

    /// Explicit theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Sticky {
        self.theme = Some(theme);
        self
    }

    /// Top inset (logical px) at which the element pins.
    #[must_use]
    pub fn top(mut self, value: f32) -> Sticky {
        self.top = Some(StyleLength::Px(px(value)));
        self
    }

    /// Right inset (logical px).
    #[must_use]
    pub fn right(mut self, value: f32) -> Sticky {
        self.right = Some(StyleLength::Px(px(value)));
        self
    }

    /// Bottom inset (logical px).
    #[must_use]
    pub fn bottom(mut self, value: f32) -> Sticky {
        self.bottom = Some(StyleLength::Px(px(value)));
        self
    }

    /// Left inset (logical px).
    #[must_use]
    pub fn left(mut self, value: f32) -> Sticky {
        self.left = Some(StyleLength::Px(px(value)));
        self
    }

    /// Stacking level among siblings.
    #[must_use]
    pub fn z_index(mut self, value: i32) -> Sticky {
        self.style = self.style.z_index(value);
        self
    }

    /// Logical inline-start inset (resolved at call time).
    #[must_use]
    pub fn inset_inline_start(mut self, value: f32) -> Sticky {
        if crate::style::current_direction() == StyleDirection::Ltr {
            self.left = Some(StyleLength::Px(px(value)));
        } else {
            self.right = Some(StyleLength::Px(px(value)));
        }
        self
    }

    /// Logical inline-end inset.
    #[must_use]
    pub fn inset_inline_end(mut self, value: f32) -> Sticky {
        if crate::style::current_direction() == StyleDirection::Ltr {
            self.right = Some(StyleLength::Px(px(value)));
        } else {
            self.left = Some(StyleLength::Px(px(value)));
        }
        self
    }

    /// Logical block-start inset (= top).
    #[must_use]
    pub fn inset_block_start(mut self, value: f32) -> Sticky {
        self.top = Some(StyleLength::Px(px(value)));
        self
    }

    /// Logical block-end inset (= bottom).
    #[must_use]
    pub fn inset_block_end(mut self, value: f32) -> Sticky {
        self.bottom = Some(StyleLength::Px(px(value)));
        self
    }
}

impl Default for Sticky {
    fn default() -> Sticky {
        Sticky::new()
    }
}

impl Element for Sticky {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let theme = resolve_theme(self.theme.clone());
        let child_layout = self
            .child
            .as_mut()
            .map(|child| child.request_layout(window, cx));
        let mut refinement = self.style.to_refinement(&theme);
        refinement.display = Some(Display::Flex);
        refinement.position = Some(gpui::Position::Relative);
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        let layout_id = match child_layout {
            Some(child_layout) => window.request_layout(style, [child_layout], cx),
            None => window.request_layout(style, [], cx),
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(child) = &mut self.child else {
            return;
        };
        let mut shift = gpui::Point::default();
        let own_path: Vec<ElementId> = id.map_or_else(Vec::new, |gid| gid.to_vec());
        if let Some(scroll_bounds) = nearest_scroll_bounds(window, &own_path) {
            let parent = window.parent_layout_bounds();
            let base_w = f32::from(scroll_bounds.size.width);
            let base_h = f32::from(scroll_bounds.size.height);
            // Vertical pinning.
            if let Some(top) = self
                .top
                .and_then(|v| resolve_position_inset_y(v, base_w, base_h, window))
            {
                let limit = f32::from(scroll_bounds.origin.y) + top;
                let natural = f32::from(bounds.origin.y);
                if natural < limit {
                    let mut desired = limit;
                    if let Some(parent) = parent {
                        desired =
                            desired.min(f32::from(parent.bottom()) - f32::from(bounds.size.height));
                    }
                    desired = desired.max(natural);
                    shift.y = px(desired - natural);
                }
            } else if let Some(bottom) = self
                .bottom
                .and_then(|v| resolve_position_inset_y(v, base_w, base_h, window))
            {
                let limit = f32::from(scroll_bounds.bottom()) - bottom;
                let natural = f32::from(bounds.bottom());
                if natural > limit {
                    let mut desired = limit;
                    if let Some(parent) = parent {
                        desired =
                            desired.max(f32::from(parent.origin.y) + f32::from(bounds.size.height));
                    }
                    desired = desired.min(natural);
                    shift.y = px(desired - natural);
                }
            }
            // Horizontal pinning.
            if let Some(left) = self
                .left
                .and_then(|v| resolve_position_inset(v, base_w, base_h, window))
            {
                let limit = f32::from(scroll_bounds.origin.x) + left;
                let natural = f32::from(bounds.origin.x);
                if natural < limit {
                    let mut desired = limit;
                    if let Some(parent) = parent {
                        desired = desired
                            .min(f32::from(parent.bottom_right().x) - f32::from(bounds.size.width));
                    }
                    desired = desired.max(natural);
                    shift.x = px(desired - natural);
                }
            } else if let Some(right) = self
                .right
                .and_then(|v| resolve_position_inset(v, base_w, base_h, window))
            {
                let limit = f32::from(scroll_bounds.bottom_right().x) - right;
                let natural = f32::from(bounds.bottom_right().x);
                if natural > limit {
                    let mut desired = limit;
                    if let Some(parent) = parent {
                        desired =
                            desired.max(f32::from(parent.origin.x) + f32::from(bounds.size.width));
                    }
                    desired = desired.min(natural);
                    shift.x = px(desired - natural);
                }
            }
        }
        if shift.x == px(0.0) && shift.y == px(0.0) {
            child.prepaint(window, cx);
        } else {
            window.with_element_offset(shift, |window| {
                child.prepaint(window, cx);
            });
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

impl IntoElement for Sticky {
    type Element = Sticky;

    fn into_element(self) -> Sticky {
        self
    }
}

/// Scroll axis for [`ScrollLinked`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ScrollLinkedAxis {
    /// Vertical scrolling (default).
    #[default]
    Vertical,
    /// Horizontal scrolling.
    Horizontal,
}

/// Scroll-linked motion element: maps the nearest ancestor
/// scroll container's offset through a [`ScrollMotion`] range
/// into opacity and/or a relative translation of the child.
/// Evaluation happens at layout time against the shared scroll
/// registry — no animation loop, no frames while scrolling is
/// idle, and the child's layout slot is preserved (translation
/// is a relative inset shift). Reduced motion: when the motion
/// engine reports reduced motion, progress jumps to the final
/// (range-end) state instead of tracking scroll.
pub struct ScrollLinked {
    child: Option<gpui::AnyElement>,
    style: Style,
    theme: Option<Theme>,
    motion: crate::motion::ScrollMotion,
    axis: ScrollLinkedAxis,
    opacity: Option<(f32, f32)>,
    translate_y: Option<(f32, f32)>,
    translate_x: Option<(f32, f32)>,
}

impl ScrollLinked {
    /// New empty scroll-linked element (range 0..300, vertical).
    #[must_use]
    pub fn new() -> ScrollLinked {
        ScrollLinked {
            child: None,
            style: Style::new(),
            theme: None,
            motion: crate::motion::ScrollMotion::default(),
            axis: ScrollLinkedAxis::Vertical,
            opacity: None,
            translate_y: None,
            translate_x: None,
        }
    }

    /// Wrap `child`.
    #[must_use]
    pub fn wrapped(child: impl IntoElement) -> ScrollLinked {
        ScrollLinked::new().child(child)
    }

    /// Child content.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> ScrollLinked {
        let theme = self.theme.clone();
        self.child = Some(child_scoped(&theme, &None, || child.into_any_element()));
        self
    }

    /// Base style for the wrapper box.
    #[must_use]
    pub fn style(mut self, style: Style) -> ScrollLinked {
        self.style = self.style.merge(style);
        self
    }

    /// Explicit theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ScrollLinked {
        self.theme = Some(theme);
        self
    }

    /// Scroll-motion mapping (range + easing).
    #[must_use]
    pub fn motion(mut self, motion: crate::motion::ScrollMotion) -> ScrollLinked {
        self.motion = motion;
        self
    }

    /// Scroll amount range mapped to progress 0..1.
    #[must_use]
    pub fn range(mut self, start: f32, end: f32) -> ScrollLinked {
        self.motion.range_start = start;
        self.motion.range_end = end;
        self
    }

    /// Axis to track.
    #[must_use]
    pub fn axis(mut self, axis: ScrollLinkedAxis) -> ScrollLinked {
        self.axis = axis;
        self
    }

    /// Opacity mapped from progress (from → to).
    #[must_use]
    pub fn opacity(mut self, from: f32, to: f32) -> ScrollLinked {
        self.opacity = Some((from, to));
        self
    }

    /// Vertical translation in px mapped from progress.
    #[must_use]
    pub fn translate_y(mut self, from: f32, to: f32) -> ScrollLinked {
        self.translate_y = Some((from, to));
        self
    }

    /// Horizontal translation in px mapped from progress.
    #[must_use]
    pub fn translate_x(mut self, from: f32, to: f32) -> ScrollLinked {
        self.translate_x = Some((from, to));
        self
    }
}

impl Default for ScrollLinked {
    fn default() -> ScrollLinked {
        ScrollLinked::new()
    }
}

impl Element for ScrollLinked {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let theme = resolve_theme(self.theme.clone());
        let own_path: Vec<ElementId> = id.map_or_else(Vec::new, |gid| gid.to_vec());
        let amount = nearest_scroll_state(window, &own_path)
            .map(|(_, offset, _)| match self.axis {
                ScrollLinkedAxis::Vertical => -f32::from(offset.y),
                ScrollLinkedAxis::Horizontal => -f32::from(offset.x),
            })
            .unwrap_or(0.0)
            .max(0.0);
        let reduced = crate::config::current().motion.preference.effective()
            != crate::motion::MotionPreference::Full;
        let progress = if reduced {
            1.0
        } else {
            self.motion.progress(amount)
        };
        let mut style = self.style;
        if let Some((from, to)) = self.opacity {
            style.opacity = Some(from + (to - from) * progress);
        }
        let mut refinement = style.to_refinement(&theme);
        refinement.display = Some(Display::Flex);
        refinement.position = Some(gpui::Position::Relative);
        if let Some((from, to)) = self.translate_y {
            let value = from + (to - from) * progress;
            refinement.inset.top =
                Some(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(value))).into());
        }
        if let Some((from, to)) = self.translate_x {
            let value = from + (to - from) * progress;
            refinement.inset.left =
                Some(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(px(value))).into());
        }
        let mut gpui_style = GpuiStyle::default();
        gpui_style.refine(&refinement);
        let layout_id = match &mut self.child {
            Some(child) => {
                let child_layout = child.request_layout(window, cx);
                window.request_layout(gpui_style, [child_layout], cx)
            }
            None => window.request_layout(gpui_style, [], cx),
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

impl IntoElement for ScrollLinked {
    type Element = ScrollLinked;

    fn into_element(self) -> ScrollLinked {
        self
    }
}

/// Intrinsic-sizing wrapper: measures its child under
/// min-content / max-content / fit-content available space (via
/// GPUI's root measurement, so text shaping is reused exactly
/// once) and sizes itself to the result. Percent-sized children
/// inside an intrinsic wrapper resolve against the measured
/// available space (indefinite for min/max-content).
pub struct Intrinsic {
    child: Option<gpui::AnyElement>,
    width_mode: Option<StyleLength>,
    height_mode: Option<StyleLength>,
    style: Style,
    theme: Option<Theme>,
}

impl Intrinsic {
    /// Wrap `child` with max-content intrinsic sizing on both axes.
    #[must_use]
    pub fn new(child: impl IntoElement) -> Intrinsic {
        Intrinsic {
            child: Some(child.into_any_element()),
            width_mode: Some(StyleLength::MaxContent),
            height_mode: Some(StyleLength::MaxContent),
            style: Style::new(),
            theme: None,
        }
    }

    pub(crate) fn wrap(
        child: gpui::AnyElement,
        width_mode: Option<StyleLength>,
        height_mode: Option<StyleLength>,
        theme: Option<Theme>,
    ) -> Intrinsic {
        Intrinsic {
            child: Some(child),
            width_mode,
            height_mode,
            style: Style::new(),
            theme,
        }
    }

    /// Width intrinsic mode.
    #[must_use]
    pub fn width(mut self, mode: StyleLength) -> Intrinsic {
        self.width_mode = Some(mode);
        self
    }

    /// Height intrinsic mode.
    #[must_use]
    pub fn height(mut self, mode: StyleLength) -> Intrinsic {
        self.height_mode = Some(mode);
        self
    }

    /// Minimum-content width.
    #[must_use]
    pub fn w_min_content(mut self) -> Intrinsic {
        self.width_mode = Some(StyleLength::MinContent);
        self
    }

    /// Maximum-content width.
    #[must_use]
    pub fn w_max_content(mut self) -> Intrinsic {
        self.width_mode = Some(StyleLength::MaxContent);
        self
    }

    /// Minimum-content height.
    #[must_use]
    pub fn h_min_content(mut self) -> Intrinsic {
        self.height_mode = Some(StyleLength::MinContent);
        self
    }

    /// Maximum-content height.
    #[must_use]
    pub fn h_max_content(mut self) -> Intrinsic {
        self.height_mode = Some(StyleLength::MaxContent);
        self
    }

    /// Unified style for the wrapper box.
    #[must_use]
    pub fn style(mut self, style: Style) -> Intrinsic {
        self.style = self.style.merge(style);
        self
    }

    /// Explicit theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Intrinsic {
        self.theme = Some(theme);
        self
    }
}

fn intrinsic_available(mode: Option<StyleLength>, rem_size: Pixels) -> gpui::AvailableSpace {
    match mode {
        Some(StyleLength::MinContent) => gpui::AvailableSpace::MinContent,
        Some(StyleLength::FitContent(limit)) => match limit {
            DefiniteLength::Absolute(abs) => {
                gpui::AvailableSpace::Definite(abs.to_pixels(rem_size).into())
            }
            _ => gpui::AvailableSpace::MaxContent,
        },
        _ => gpui::AvailableSpace::MaxContent,
    }
}

impl Element for Intrinsic {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let theme = resolve_theme(self.theme.clone());
        let mut refinement = self.style.to_refinement(&theme);
        refinement.display = Some(Display::Flex);
        if let Some(child) = &mut self.child {
            let rem_size = window.rem_size();
            let available = Size {
                width: intrinsic_available(self.width_mode, rem_size),
                height: intrinsic_available(self.height_mode, rem_size),
            };
            let measured = child.layout_as_root(available, window, cx);
            refinement.size.width =
                Some(DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(measured.width)).into());
            refinement.size.height = Some(
                DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(measured.height)).into(),
            );
        }
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            let shift = bounds.origin - window.element_offset();
            if shift.x == px(0.0) && shift.y == px(0.0) {
                child.prepaint(window, cx);
            } else {
                window.with_element_offset(shift, |window| {
                    child.prepaint(window, cx);
                });
            }
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

impl IntoElement for Intrinsic {
    type Element = Intrinsic;

    fn into_element(self) -> Intrinsic {
        self
    }
}

/// One inline item (text token source or opaque element).
enum InlineItem {
    Text(String, Style),
    Element(gpui::AnyElement),
}

/// One measured inline piece.
#[derive(Clone)]
pub enum InlinePieceKind {
    /// Shaped text piece.
    Text(gpui::ShapedLine),
    /// Opaque element piece (index into the element items).
    Element(usize),
}

/// Measured inline piece metrics.
#[derive(Clone)]
pub struct InlinePiece {
    kind: InlinePieceKind,
    width: Pixels,
    ascent: Pixels,
    descent: Pixels,
}

/// Computed inline layout retained between measure and paint.
#[derive(Clone, Default)]
pub struct ComputedInline {
    pieces: Vec<InlinePiece>,
    placements: Vec<(usize, gpui::Point<Pixels>)>,
    width: Pixels,
    height: Pixels,
}

/// True inline content layout: mixed styled text runs and inline
/// elements (icons, badges, links) flow on shared lines with
/// baseline alignment and wrapping — not a flex row.
///
/// Text is tokenized into words/spaces (kerning within words is
/// preserved by GPUI shaping; spaces between tokens are measured
/// as their own pieces), each piece is shaped/measured once per
/// line computation (repeated tokens hit a bounded
/// 256-entry shaped-line cache keyed by token + run style, so
/// common separators/words are not re-shaped every frame), and
/// lines break greedily at the available
/// width (min-content = one word per line). Element pieces are
/// measured as roots once per available-space signature and
/// prepainted at their inline position, so their hit-testing,
/// semantics, and interactivity work normally.
pub struct Inline {
    items: Rc<std::cell::RefCell<Vec<InlineItem>>>,
    computed: Rc<std::cell::RefCell<Option<ComputedInline>>>,
    element_sizes: Rc<std::cell::RefCell<std::collections::HashMap<(usize, u64), Size<Pixels>>>>,
    shaped_cache:
        Rc<std::cell::RefCell<std::collections::HashMap<u64, (String, gpui::ShapedLine)>>>,
    theme: Option<Theme>,
    padding_top: f32,
    padding_right: f32,
    padding_bottom: f32,
    padding_left: f32,
}

impl Inline {
    /// New empty inline container.
    #[must_use]
    pub fn new() -> Inline {
        Inline {
            items: Rc::new(std::cell::RefCell::new(Vec::new())),
            computed: Rc::new(std::cell::RefCell::new(None)),
            element_sizes: Rc::new(std::cell::RefCell::new(std::collections::HashMap::new())),
            shaped_cache: Rc::new(std::cell::RefCell::new(std::collections::HashMap::new())),
            theme: None,
            padding_top: 0.0,
            padding_right: 0.0,
            padding_bottom: 0.0,
            padding_left: 0.0,
        }
    }

    /// Plain text with the ambient text style.
    #[must_use]
    pub fn text(self, text: impl Into<String>) -> Inline {
        self.items
            .borrow_mut()
            .push(InlineItem::Text(text.into(), Style::new()));
        self
    }

    /// Styled text run (font, size, colour, spacing from `style`).
    #[must_use]
    pub fn styled_text(self, text: impl Into<String>, style: Style) -> Inline {
        self.items
            .borrow_mut()
            .push(InlineItem::Text(text.into(), style));
        self
    }

    /// Inline element (icon, badge, link, custom element).
    #[must_use]
    pub fn element(self, element: impl IntoElement) -> Inline {
        self.items
            .borrow_mut()
            .push(InlineItem::Element(element.into_any_element()));
        self
    }

    /// Explicit theme for resolving run colours.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Inline {
        self.theme = Some(theme);
        self
    }

    /// Uniform padding (logical px) around the inline content.
    #[must_use]
    pub fn padding(mut self, value: f32) -> Inline {
        self.padding_top = value.max(0.0);
        self.padding_right = value.max(0.0);
        self.padding_bottom = value.max(0.0);
        self.padding_left = value.max(0.0);
        self
    }
}

impl Default for Inline {
    fn default() -> Inline {
        Inline::new()
    }
}

fn inline_tokenize(state: &mut Vec<(bool, String)>, text: &str) {
    let mut current = String::new();
    let mut current_is_space: Option<bool> = None;
    for ch in text.chars() {
        if ch == '\n' {
            if !current.is_empty() {
                state.push((
                    current_is_space.unwrap_or(false),
                    std::mem::take(&mut current),
                ));
            }
            current_is_space = None;
            state.push((false, "\n".to_string()));
            continue;
        }
        let is_space = ch == ' ' || ch == '\t';
        match current_is_space {
            None => {
                current_is_space = Some(is_space);
                current.push(ch);
            }
            Some(was_space) if was_space == is_space => current.push(ch),
            Some(was_space) => {
                state.push((was_space, std::mem::take(&mut current)));
                current_is_space = Some(is_space);
                current.push(ch);
            }
        }
    }
    if !current.is_empty() {
        state.push((current_is_space.unwrap_or(false), current));
    }
}

/// Cache key for one shaped inline token: token text plus
/// the full run style (font family/weight/style, size bits,
/// colour, letter/word spacing).
fn inline_shape_key(
    token: &str,
    font: &gpui::Font,
    font_size: Pixels,
    color: gpui::Hsla,
    letter_spacing: Pixels,
    word_spacing: Pixels,
) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    token.hash(&mut hasher);
    font.family.hash(&mut hasher);
    // Font fallbacks + OpenType features participate in
    // shaping (script fallback, ligatures/features), so they
    // must participate in the key: the same family with a
    // different fallback chain shapes differently.
    format!("{:?}", font.features).hash(&mut hasher);
    format!("{:?}", font.fallbacks).hash(&mut hasher);
    format!(
        "{:?}|{:?}|{:.4}|{:?}|{}|{}|{}",
        font.weight,
        font.style,
        f32::from(font_size),
        color,
        f32::from(letter_spacing).to_bits(),
        f32::from(word_spacing).to_bits(),
        token.len()
    )
    .hash(&mut hasher);
    hasher.finish()
}

fn inline_avail_key(available: Size<gpui::AvailableSpace>) -> u64 {
    fn axis_key(space: gpui::AvailableSpace) -> u64 {
        match space {
            gpui::AvailableSpace::Definite(px) => (f32::from(px).to_bits() as u64) << 2,
            gpui::AvailableSpace::MinContent => 1,
            gpui::AvailableSpace::MaxContent => 2,
        }
    }
    (axis_key(available.width) << 32) | axis_key(available.height)
}

impl Element for Inline {
    type RequestLayoutState = ();
    type PrepaintState = Rc<std::cell::RefCell<Option<ComputedInline>>>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, ()) {
        let items = Rc::clone(&self.items);
        let computed = Rc::clone(&self.computed);
        let element_sizes = Rc::clone(&self.element_sizes);
        let shaped_cache = Rc::clone(&self.shaped_cache);
        let theme = resolve_theme(self.theme.clone());
        let (pad_top, pad_right, pad_bottom, pad_left) = (
            self.padding_top,
            self.padding_right,
            self.padding_bottom,
            self.padding_left,
        );
        let layout_id = window.request_measured_layout(
            GpuiStyle::default(),
            move |known_dimensions, available, window, cx| {
                let to_axis = |space: gpui::AvailableSpace| match space {
                    gpui::AvailableSpace::Definite(px) => f32::from(px),
                    gpui::AvailableSpace::MinContent => f32::INFINITY,
                    gpui::AvailableSpace::MaxContent => f32::INFINITY,
                };
                let avail_width = known_dimensions
                    .width
                    .map(f32::from)
                    .unwrap_or_else(|| to_axis(available.width));
                let min_content_width = matches!(available.width, gpui::AvailableSpace::MinContent);
                let mut items = items.borrow_mut();
                let mut pieces: Vec<InlinePiece> = Vec::new();
                let avail_key = inline_avail_key(available);
                let mut elem_counter = 0usize;
                for item in items.iter_mut() {
                    match item {
                        InlineItem::Text(text, style) => {
                            let font_size = style.font_size.unwrap_or_else(|| {
                                window.text_style().font_size.to_pixels(window.rem_size())
                            });
                            let mut base_font = window.text_style().font();
                            if let Some(family) = style.font_family {
                                base_font.family = family.into();
                            }
                            if let Some(weight) = style.font_weight {
                                base_font.weight = weight.to_gpui();
                            }
                            if style.font_style == Some(crate::style::StyleFontStyle::Italic) {
                                base_font.style = gpui::FontStyle::Italic;
                            }
                            let color = style
                                .foreground
                                .map(|c| c.resolve(&theme))
                                .unwrap_or_else(|| window.text_style().color);
                            let mut tokens: Vec<(bool, String)> = Vec::new();
                            inline_tokenize(&mut tokens, text);
                            for (_is_space, token) in tokens {
                                if token == "\n" {
                                    pieces.push(InlinePiece {
                                        kind: InlinePieceKind::Text(gpui::ShapedLine::default()),
                                        width: px(0.0),
                                        ascent: px(0.0),
                                        descent: px(0.0),
                                    });
                                    continue;
                                }
                                // Bounded shaped-line cache: token
                                // shaping is the hot path (every
                                // word/space piece), and separators
                                // repeat constantly. Key covers the
                                // token text + full run style; the
                                // stored token string guards hash
                                // collisions. Cleared wholesale at
                                // the cap (bounded memory).
                                let cache_key = inline_shape_key(
                                    &token,
                                    &base_font,
                                    font_size,
                                    color,
                                    style.letter_spacing.unwrap_or_default(),
                                    style.word_spacing.unwrap_or_default(),
                                );
                                let shaped = {
                                    let mut cache = shaped_cache.borrow_mut();
                                    match cache.get(&cache_key) {
                                        Some((cached_token, cached_line))
                                            if *cached_token == token =>
                                        {
                                            cached_line.clone()
                                        }
                                        _ => {
                                            let run = gpui::TextRun {
                                                len: token.len(),
                                                font: base_font.clone(),
                                                color,
                                                background_color: None,
                                                underline: None,
                                                strikethrough: None,
                                                letter_spacing: style
                                                    .letter_spacing
                                                    .unwrap_or_default(),
                                                word_spacing: style
                                                    .word_spacing
                                                    .unwrap_or_default(),
                                                overline: None,
                                                text_shadow: None,
                                            };
                                            let shaped_line = window.text_system().shape_line(
                                                token.clone().into(),
                                                font_size,
                                                &[run],
                                                None,
                                            );
                                            if cache.len() >= 256 {
                                                cache.clear();
                                            }
                                            cache.insert(
                                                cache_key,
                                                (token.clone(), shaped_line.clone()),
                                            );
                                            shaped_line
                                        }
                                    }
                                };
                                let (w, asc, desc) = (shaped.width, shaped.ascent, shaped.descent);
                                pieces.push(InlinePiece {
                                    kind: InlinePieceKind::Text(shaped),
                                    width: w,
                                    ascent: asc,
                                    descent: desc,
                                });
                            }
                        }
                        InlineItem::Element(element) => {
                            let idx = elem_counter;
                            elem_counter += 1;
                            let key = (idx, avail_key);
                            let size = {
                                let mut sizes = element_sizes.borrow_mut();
                                match sizes.get(&key) {
                                    Some(size) => *size,
                                    None => {
                                        let measured = element.layout_as_root(
                                            Size {
                                                width: gpui::AvailableSpace::MaxContent,
                                                height: gpui::AvailableSpace::MaxContent,
                                            },
                                            window,
                                            cx,
                                        );
                                        if sizes.len() < 64 {
                                            sizes.insert(key, measured);
                                        }
                                        measured
                                    }
                                }
                            };
                            pieces.push(InlinePiece {
                                kind: InlinePieceKind::Element(idx),
                                width: size.width,
                                ascent: size.height,
                                descent: px(0.0),
                            });
                        }
                    }
                }
                drop(items);
                let computed_inline =
                    layout_inline_pieces(pieces, avail_width, min_content_width, pad_left, pad_top);
                let size = Size {
                    width: px(f32::from(computed_inline.width) + pad_left + pad_right),
                    height: px(f32::from(computed_inline.height) + pad_top + pad_bottom),
                };
                *computed.borrow_mut() = Some(computed_inline);
                size
            },
        );
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Rc<std::cell::RefCell<Option<ComputedInline>>> {
        let computed = Rc::clone(&self.computed);
        if let Some(computed) = computed.borrow().as_ref() {
            let content_origin = gpui::point(
                bounds.origin.x + px(self.padding_left),
                bounds.origin.y + px(self.padding_top),
            );
            let mut items = self.items.borrow_mut();
            for (piece_ix, rel) in &computed.placements {
                let piece = &computed.pieces[*piece_ix];
                if let InlinePieceKind::Element(elem_ix) = piece.kind {
                    let mut elem_counter = 0usize;
                    for item in items.iter_mut() {
                        if let InlineItem::Element(element) = item {
                            if elem_counter == elem_ix {
                                let desired = content_origin + *rel;
                                let shift = desired - window.element_offset();
                                if shift.x == px(0.0) && shift.y == px(0.0) {
                                    element.prepaint(window, cx);
                                } else {
                                    window.with_element_offset(shift, |window| {
                                        element.prepaint(window, cx);
                                    });
                                }
                                break;
                            }
                            elem_counter += 1;
                        }
                    }
                }
            }
        }
        computed
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        prepaint: &mut Rc<std::cell::RefCell<Option<ComputedInline>>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(computed) = prepaint.borrow().clone() else {
            return;
        };
        let content_origin = gpui::point(
            bounds.origin.x + px(self.padding_left),
            bounds.origin.y + px(self.padding_top),
        );
        let mut items = self.items.borrow_mut();
        for (piece_ix, rel) in &computed.placements {
            let piece = &computed.pieces[*piece_ix];
            match &piece.kind {
                InlinePieceKind::Text(shaped) => {
                    let _ = shaped.paint(
                        content_origin + *rel,
                        piece.ascent + piece.descent,
                        window,
                        cx,
                    );
                }
                InlinePieceKind::Element(elem_ix) => {
                    let mut elem_counter = 0usize;
                    for item in items.iter_mut() {
                        if let InlineItem::Element(element) = item {
                            if elem_counter == *elem_ix {
                                element.paint(window, cx);
                                break;
                            }
                            elem_counter += 1;
                        }
                    }
                }
            }
        }
    }
}

impl IntoElement for Inline {
    type Element = Inline;

    fn into_element(self) -> Inline {
        self
    }
}

fn layout_inline_pieces(
    pieces: Vec<InlinePiece>,
    avail_width: f32,
    min_content: bool,
    pad_left: f32,
    pad_top: f32,
) -> ComputedInline {
    let _ = (pad_left, pad_top);
    let mut placements: Vec<(usize, gpui::Point<Pixels>)> = Vec::new();
    let mut lines: Vec<Vec<usize>> = Vec::new();
    let mut current_line: Vec<usize> = Vec::new();
    let mut current_width = 0f32;
    let is_break = |piece: &InlinePiece| {
        piece.width == px(0.0) && piece.ascent == px(0.0) && piece.descent == px(0.0)
    };
    let flush = |line: &mut Vec<usize>, lines: &mut Vec<Vec<usize>>| {
        if !line.is_empty() {
            lines.push(std::mem::take(line));
        }
    };
    for (ix, piece) in pieces.iter().enumerate() {
        if is_break(piece) {
            flush(&mut current_line, &mut lines);
            current_width = 0.0;
            continue;
        }
        let w = f32::from(piece.width);
        let overflow = current_width > 0.0 && current_width + w > avail_width;
        if overflow || (min_content && !current_line.is_empty()) {
            flush(&mut current_line, &mut lines);
            current_width = 0.0;
        }
        current_line.push(ix);
        current_width += w;
    }
    flush(&mut current_line, &mut lines);

    let mut total_height = 0f32;
    let mut max_width = 0f32;
    for line in &lines {
        // Trim trailing zero-width/space pieces at line starts are
        // kept simple: leading spaces are placed (documented).
        let line_ascent = line
            .iter()
            .map(|ix| f32::from(pieces[*ix].ascent))
            .fold(0f32, f32::max);
        let line_descent = line
            .iter()
            .map(|ix| f32::from(pieces[*ix].descent))
            .fold(0f32, f32::max);
        let line_top = total_height;
        let mut x = 0f32;
        for ix in line {
            let piece = &pieces[*ix];
            let y = line_top + (line_ascent - f32::from(piece.ascent));
            placements.push((*ix, gpui::point(px(x), px(y))));
            x += f32::from(piece.width);
        }
        max_width = max_width.max(x);
        total_height += line_ascent + line_descent;
    }
    ComputedInline {
        pieces,
        placements,
        width: px(max_width),
        height: px(total_height),
    }
}

/// One grid track size (maps to the vendored GPUI's
/// `GridTrackSizingFunction`).
#[derive(Clone, Debug, PartialEq)]
pub enum GridTrackSize {
    /// Fixed length (logical px).
    Px(f32),
    /// Percentage of the container axis (fraction, 1.0 = 100%).
    Percent(f32),
    /// Flexible fraction of free space.
    Fr(f32),
    /// Automatic (content-based).
    Auto,
    /// Minimum content size.
    MinContent,
    /// Maximum content size.
    MaxContent,
    /// Fit-content clamped to a length (logical px).
    FitContent(f32),
    /// minmax(min, max).
    MinMax(
        std::boxed::Box<GridTrackSize>,
        std::boxed::Box<GridTrackSize>,
    ),
}

/// Split a CSS-like track list on top-level commas/whitespace
/// (parenthesised fragments such as `minmax(120px, 1fr)` stay intact).
fn split_css_list(input: &str) -> Vec<String> {
    let mut parts: Vec<String> = Vec::new();
    let mut current = String::new();
    let mut depth: i32 = 0;
    for ch in input.chars() {
        match ch {
            '(' => {
                depth += 1;
                current.push(ch);
            }
            ')' => {
                depth -= 1;
                current.push(ch);
            }
            ',' | ' ' | '\t' | '\n' if depth <= 0 => {
                if !current.trim().is_empty() {
                    parts.push(current.trim().to_string());
                }
                current.clear();
            }
            _ => current.push(ch),
        }
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }
    parts
}

impl GridTrackSize {
    /// Fixed px track.
    #[must_use]
    pub const fn px(value: f32) -> GridTrackSize {
        GridTrackSize::Px(value)
    }

    /// Fractional (fr) track.
    #[must_use]
    pub const fn fr(value: f32) -> GridTrackSize {
        GridTrackSize::Fr(value)
    }

    /// Percentage track (fraction of container).
    #[must_use]
    pub const fn percent(value: f32) -> GridTrackSize {
        GridTrackSize::Percent(value)
    }

    /// Parse a CSS-like track size (`120px`, `1fr`, `25%`, `auto`,
    /// `min-content`, `max-content`, `fit-content(80px)`,
    /// `minmax(120px, 1fr)`). Percentages become fractions
    /// (100% = 1.0).
    pub fn from_css(raw: &str) -> Result<GridTrackSize, String> {
        let text = raw.trim();
        let lower = text.to_lowercase();
        if lower.is_empty() {
            return Err("empty track size".to_string());
        }
        match lower.as_str() {
            "auto" => return Ok(GridTrackSize::Auto),
            "min-content" => return Ok(GridTrackSize::MinContent),
            "max-content" => return Ok(GridTrackSize::MaxContent),
            _ => {}
        }
        let bad = |what: &str| -> String {
            format!(
                "unknown track size {raw:?} ({what}; expected e.g. 120px, 1fr, 25%, auto, minmax(120px, 1fr))"
            )
        };
        if let Some(inner) = lower
            .strip_prefix("fit-content(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let value: f32 = inner
                .trim()
                .strip_suffix("px")
                .unwrap_or(inner.trim())
                .parse()
                .map_err(|_| bad("invalid fit-content length"))?;
            if !value.is_finite() || value < 0.0 {
                return Err(bad("fit-content length must be finite and >= 0"));
            }
            return Ok(GridTrackSize::FitContent(value));
        }
        if let Some(inner) = lower
            .strip_prefix("minmax(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let parts = split_css_list(inner);
            if parts.len() != 2 {
                return Err(bad("minmax expects exactly two arguments"));
            }
            return Ok(GridTrackSize::MinMax(
                std::boxed::Box::new(GridTrackSize::from_css(&parts[0])?),
                std::boxed::Box::new(GridTrackSize::from_css(&parts[1])?),
            ));
        }
        if let Some(v) = lower.strip_suffix("px") {
            let value: f32 = v.trim().parse().map_err(|_| bad("invalid px length"))?;
            if !value.is_finite() || value < 0.0 {
                return Err(bad("px length must be finite and >= 0"));
            }
            return Ok(GridTrackSize::Px(value));
        }
        if let Some(v) = lower.strip_suffix('%') {
            let value: f32 = v.trim().parse().map_err(|_| bad("invalid percentage"))?;
            if !value.is_finite() || value < 0.0 {
                return Err(bad("percentage must be finite and >= 0"));
            }
            return Ok(GridTrackSize::Percent(value / 100.0));
        }
        if let Some(v) = lower.strip_suffix("fr") {
            let value: f32 = v.trim().parse().map_err(|_| bad("invalid fr value"))?;
            if !value.is_finite() || value < 0.0 {
                return Err(bad("fr value must be finite and >= 0"));
            }
            return Ok(GridTrackSize::Fr(value));
        }
        Err(bad("no recognised unit"))
    }

    fn to_gpui(&self) -> gpui::GridTrackSizingFunction {
        match self {
            GridTrackSize::Px(v) => gpui::GridTrackSizingFunction::Length(px(*v)),
            GridTrackSize::Percent(f) => gpui::GridTrackSizingFunction::Percent(*f),
            GridTrackSize::Fr(f) => gpui::GridTrackSizingFunction::Fr(*f),
            GridTrackSize::Auto => gpui::GridTrackSizingFunction::Auto,
            GridTrackSize::MinContent => gpui::GridTrackSizingFunction::MinContent,
            GridTrackSize::MaxContent => gpui::GridTrackSizingFunction::MaxContent,
            GridTrackSize::FitContent(v) => gpui::GridTrackSizingFunction::FitContent(px(*v)),
            GridTrackSize::MinMax(min, max) => gpui::GridTrackSizingFunction::MinMax(
                std::boxed::Box::new(min.to_gpui()),
                std::boxed::Box::new(max.to_gpui()),
            ),
        }
    }
}

/// Repetition behaviour for [`Grid`] track templates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GridRepeat {
    /// Repeat exactly N times.
    Count(u16),
    /// Create as many tracks as fit (empty tracks kept).
    AutoFill,
    /// Create as many tracks as fit (empty tracks collapse).
    AutoFit,
}

/// One component of a grid track template.
#[derive(Clone, Debug, PartialEq)]
pub enum GridTemplatePart {
    /// A single track.
    Single(GridTrackSize),
    /// A repeated fragment.
    Repeat(GridRepeat, Vec<GridTrackSize>),
}

impl GridTemplatePart {
    /// Parse one CSS-like template component: a single track
    /// (`1fr`, `minmax(120px, 1fr)`) or a repeat
    /// (`repeat(3, 1fr)`, `repeat(auto-fit, minmax(180px, 1fr))`).
    pub fn from_css(raw: &str) -> Result<GridTemplatePart, String> {
        let text = raw.trim();
        let lower = text.to_lowercase();
        if let Some(inner) = lower
            .strip_prefix("repeat(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            let parts = split_css_list(inner);
            if parts.len() < 2 {
                return Err(format!(
                    "invalid repeat {raw:?} (expected repeat(<count|auto-fit|auto-fill>, <tracks...>))"
                ));
            }
            let repeat = match parts[0].trim() {
                "auto-fit" => GridRepeat::AutoFit,
                "auto-fill" => GridRepeat::AutoFill,
                count => {
                    let n: u16 = count
                        .parse()
                        .map_err(|_| format!("invalid repeat count {count:?} in {raw:?}"))?;
                    GridRepeat::Count(n.max(1))
                }
            };
            let mut tracks = Vec::new();
            for part in &parts[1..] {
                tracks.push(GridTrackSize::from_css(part)?);
            }
            if tracks.is_empty() {
                return Err(format!("repeat {raw:?} has no tracks"));
            }
            return Ok(GridTemplatePart::Repeat(repeat, tracks));
        }
        Ok(GridTemplatePart::Single(GridTrackSize::from_css(text)?))
    }

    fn to_gpui(&self) -> gpui::GridTemplateComponent {
        match self {
            GridTemplatePart::Single(track) => gpui::GridTemplateComponent::Single(track.to_gpui()),
            GridTemplatePart::Repeat(count, tracks) => {
                let gpui_count = match count {
                    GridRepeat::Count(n) => gpui::GridRepeatCount::Count(*n),
                    GridRepeat::AutoFill => gpui::GridRepeatCount::AutoFill,
                    GridRepeat::AutoFit => gpui::GridRepeatCount::AutoFit,
                };
                gpui::GridTemplateComponent::Repeat(
                    gpui_count,
                    tracks.iter().map(GridTrackSize::to_gpui).collect(),
                )
            }
        }
    }
}

/// Auto-placement flow for grid items.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GridFlow {
    /// Fill rows first (default).
    #[default]
    Row,
    /// Fill columns first.
    Column,
    /// Row flow, backfilling holes.
    RowDense,
    /// Column flow, backfilling holes.
    ColumnDense,
}

impl GridFlow {
    /// Parse a flow name (`row`, `column`, `row-dense`,
    /// `column-dense`; underscores accepted).
    #[must_use]
    pub fn from_name(name: &str) -> Option<GridFlow> {
        Some(
            match name.trim().to_lowercase().replace('_', "-").as_str() {
                "row" => GridFlow::Row,
                "column" => GridFlow::Column,
                "row-dense" => GridFlow::RowDense,
                "column-dense" => GridFlow::ColumnDense,
                _ => return None,
            },
        )
    }

    fn to_gpui(self) -> gpui::GridAutoFlow {
        match self {
            GridFlow::Row => gpui::GridAutoFlow::Row,
            GridFlow::Column => gpui::GridAutoFlow::Column,
            GridFlow::RowDense => gpui::GridAutoFlow::RowDense,
            GridFlow::ColumnDense => gpui::GridAutoFlow::ColumnDense,
        }
    }
}

/// Resolved placement for one named grid area (1-based lines).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GridAreaPlacement {
    /// First row line (1-based).
    pub row: u16,
    /// First column line (1-based).
    pub column: u16,
    /// Number of rows spanned.
    pub row_span: u16,
    /// Number of columns spanned.
    pub column_span: u16,
}

fn is_valid_grid_area_name(name: &str) -> bool {
    let mut chars = name.chars();
    match chars.next() {
        Some(first) if first == '_' || first.is_alphabetic() => {}
        _ => return false,
    }
    chars.all(|ch| ch == '_' || ch == '-' || ch.is_alphanumeric())
}

/// Validate named grid areas: at least one row, uniform non-zero
/// column counts, valid names (`.` is an empty cell), and every
/// name occupying a complete rectangle.
pub fn validate_grid_areas(rows: &[Vec<String>]) -> Result<(), String> {
    if rows.is_empty() {
        return Err("grid areas must contain at least one row".to_string());
    }
    let columns = rows[0].len();
    if columns == 0 {
        return Err("grid area rows must not be empty".to_string());
    }
    for (row_index, row) in rows.iter().enumerate() {
        if row.len() != columns {
            return Err(format!(
                "grid area row {} has {} cells; expected {columns}",
                row_index + 1,
                row.len()
            ));
        }
        for cell in row {
            if cell != "." && !is_valid_grid_area_name(cell) {
                return Err(format!("invalid grid area name {cell:?}"));
            }
        }
    }
    let mut names: Vec<&str> = Vec::new();
    for row in rows {
        for cell in row {
            if cell != "." && !names.contains(&cell.as_str()) {
                names.push(cell.as_str());
            }
        }
    }
    for name in names {
        grid_area_bounds(rows, name)
            .ok_or_else(|| format!("grid area {name:?} must form a complete rectangle"))?;
    }
    Ok(())
}

/// Resolve a named area to 1-based grid lines.
#[must_use]
pub fn grid_area_bounds(rows: &[Vec<String>], name: &str) -> Option<GridAreaPlacement> {
    if name == "." || !is_valid_grid_area_name(name) {
        return None;
    }
    let mut min_row = usize::MAX;
    let mut max_row = 0usize;
    let mut min_column = usize::MAX;
    let mut max_column = 0usize;
    let mut count = 0usize;
    for (row_index, row) in rows.iter().enumerate() {
        for (column_index, cell) in row.iter().enumerate() {
            if cell == name {
                min_row = min_row.min(row_index);
                max_row = max_row.max(row_index);
                min_column = min_column.min(column_index);
                max_column = max_column.max(column_index);
                count += 1;
            }
        }
    }
    if count == 0 {
        return None;
    }
    let row_span = max_row - min_row + 1;
    let column_span = max_column - min_column + 1;
    if count != row_span * column_span {
        return None;
    }
    Some(GridAreaPlacement {
        row: u16::try_from(min_row + 1).ok()?,
        column: u16::try_from(min_column + 1).ok()?,
        row_span: u16::try_from(row_span).ok()?,
        column_span: u16::try_from(column_span).ok()?,
    })
}

/// Reusable grid definition (counts, track templates, implicit
/// tracks, auto-flow, gaps). Unset/empty fields inherit when
/// merged (see [`GridConfig::merge`]); templates also load from
/// `plainui.toml` presets (`[grids.<name>]`, CSS-like track
/// strings parsed by [`GridTemplatePart::from_css`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridConfig {
    /// Equal-width track count.
    pub cols: Option<u16>,
    /// Equal-height track count.
    pub rows: Option<u16>,
    /// Explicit column template (wins over `cols` when non-empty).
    pub column_template: Vec<GridTemplatePart>,
    /// Explicit row template (wins over `rows` when non-empty).
    pub row_template: Vec<GridTemplatePart>,
    /// Track sizing for implicitly created columns.
    pub auto_columns: Vec<GridTrackSize>,
    /// Track sizing for implicitly created rows.
    pub auto_rows: Vec<GridTrackSize>,
    /// Auto-placement flow.
    pub auto_flow: Option<GridFlow>,
    /// Inline-axis alignment of grid items (`justify-items`).
    pub justify_items: Option<LayoutAlignItems>,
    /// Named template areas (`. ` marks an empty cell). PlainUI
    /// translates each valid rectangular name into explicit GPUI
    /// grid lines; `child_in_area` resolves against the effective
    /// (possibly responsive) config at layout time.
    pub areas: Vec<Vec<String>>,
    /// Gap between tracks (logical px).
    pub gap: Option<f32>,
    /// Row gap (logical px).
    pub row_gap: Option<f32>,
    /// Column gap (logical px).
    pub column_gap: Option<f32>,
}

impl GridConfig {
    /// Empty grid config (all inherited/default).
    #[must_use]
    pub fn new() -> GridConfig {
        GridConfig::default()
    }

    /// Equal-width track count.
    #[must_use]
    pub const fn cols(mut self, cols: u16) -> GridConfig {
        self.cols = Some(if cols == 0 { 1 } else { cols });
        self
    }

    /// Equal-height track count.
    #[must_use]
    pub const fn rows(mut self, rows: u16) -> GridConfig {
        self.rows = Some(if rows == 0 { 1 } else { rows });
        self
    }

    /// Explicit column tracks.
    #[must_use]
    pub fn column_tracks(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> GridConfig {
        self.column_template = tracks.into_iter().map(GridTemplatePart::Single).collect();
        self
    }

    /// Explicit row tracks.
    #[must_use]
    pub fn row_tracks(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> GridConfig {
        self.row_template = tracks.into_iter().map(GridTemplatePart::Single).collect();
        self
    }

    /// Full column template parts (includes repeats).
    #[must_use]
    pub fn column_template(
        mut self,
        parts: impl IntoIterator<Item = GridTemplatePart>,
    ) -> GridConfig {
        self.column_template = parts.into_iter().collect();
        self
    }

    /// Full row template parts (includes repeats).
    #[must_use]
    pub fn row_template(mut self, parts: impl IntoIterator<Item = GridTemplatePart>) -> GridConfig {
        self.row_template = parts.into_iter().collect();
        self
    }

    /// Named template areas from token rows (`.` = empty cell).
    /// Use [`GridConfig::areas_valid`] to validate the definition.
    #[must_use]
    pub fn areas(mut self, rows: impl IntoIterator<Item = Vec<String>>) -> GridConfig {
        self.areas = rows.into_iter().collect();
        self
    }

    /// Named template areas from whitespace-separated row strings,
    /// e.g. `["header header", "nav main"]`.
    #[must_use]
    pub fn areas_from_rows(mut self, rows: &[&str]) -> GridConfig {
        self.areas = rows
            .iter()
            .map(|row| row.split_whitespace().map(ToString::to_string).collect())
            .collect();
        self
    }

    /// Whether the configured areas are a valid rectangle map.
    #[must_use]
    pub fn areas_valid(&self) -> bool {
        self.areas.is_empty() || validate_grid_areas(&self.areas).is_ok()
    }

    /// Resolved 1-based placement for `name`, if present and valid.
    #[must_use]
    pub fn area_bounds(&self, name: &str) -> Option<GridAreaPlacement> {
        grid_area_bounds(&self.areas, name)
    }

    /// `repeat(auto-fit, minmax(<min_px>, 1fr))` columns.
    #[must_use]
    pub fn columns_auto_fit(mut self, min_px: f32) -> GridConfig {
        self.column_template = vec![GridTemplatePart::Repeat(
            GridRepeat::AutoFit,
            vec![GridTrackSize::MinMax(
                std::boxed::Box::new(GridTrackSize::Px(min_px)),
                std::boxed::Box::new(GridTrackSize::Fr(1.0)),
            )],
        )];
        self
    }

    /// `repeat(auto-fill, minmax(<min_px>, 1fr))` columns.
    #[must_use]
    pub fn columns_auto_fill(mut self, min_px: f32) -> GridConfig {
        self.column_template = vec![GridTemplatePart::Repeat(
            GridRepeat::AutoFill,
            vec![GridTrackSize::MinMax(
                std::boxed::Box::new(GridTrackSize::Px(min_px)),
                std::boxed::Box::new(GridTrackSize::Fr(1.0)),
            )],
        )];
        self
    }

    /// Track sizing for implicitly created columns.
    #[must_use]
    pub fn auto_columns(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> GridConfig {
        self.auto_columns = tracks.into_iter().collect();
        self
    }

    /// Track sizing for implicitly created rows.
    #[must_use]
    pub fn auto_rows(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> GridConfig {
        self.auto_rows = tracks.into_iter().collect();
        self
    }

    /// Auto-placement flow.
    #[must_use]
    pub const fn auto_flow(mut self, flow: GridFlow) -> GridConfig {
        self.auto_flow = Some(flow);
        self
    }

    /// Inline-axis alignment of grid items.
    #[must_use]
    pub const fn justify_items(mut self, align: LayoutAlignItems) -> GridConfig {
        self.justify_items = Some(align);
        self
    }

    /// Gap between tracks (logical px).
    #[must_use]
    pub const fn gap(mut self, value: f32) -> GridConfig {
        self.gap = Some(value);
        self
    }

    /// Row gap (logical px).
    #[must_use]
    pub const fn row_gap(mut self, value: f32) -> GridConfig {
        self.row_gap = Some(value);
        self
    }

    /// Column gap (logical px).
    #[must_use]
    pub const fn column_gap(mut self, value: f32) -> GridConfig {
        self.column_gap = Some(value);
        self
    }

    /// Merge `other` over `self` (set/non-empty fields win).
    #[must_use]
    pub fn merge(self, other: GridConfig) -> GridConfig {
        GridConfig {
            cols: other.cols.or(self.cols),
            rows: other.rows.or(self.rows),
            column_template: if other.column_template.is_empty() {
                self.column_template
            } else {
                other.column_template
            },
            row_template: if other.row_template.is_empty() {
                self.row_template
            } else {
                other.row_template
            },
            auto_columns: if other.auto_columns.is_empty() {
                self.auto_columns
            } else {
                other.auto_columns
            },
            auto_rows: if other.auto_rows.is_empty() {
                self.auto_rows
            } else {
                other.auto_rows
            },
            auto_flow: other.auto_flow.or(self.auto_flow),
            justify_items: other.justify_items.or(self.justify_items),
            areas: if other.areas.is_empty() {
                self.areas
            } else {
                other.areas
            },
            gap: other.gap.or(self.gap),
            row_gap: other.row_gap.or(self.row_gap),
            column_gap: other.column_gap.or(self.column_gap),
        }
    }

    /// Write this config's grid fields onto a GPUI style
    /// refinement (display must already be `Grid` or is set by
    /// the caller).
    pub fn apply_to_style(&self, style: &mut StyleRefinement) {
        if let Some(cols) = self.cols {
            style.grid_cols = Some(cols);
        }
        if let Some(rows) = self.rows {
            style.grid_rows = Some(rows);
        }
        if self.areas_valid() && !self.areas.is_empty() {
            if self.rows.is_none() && self.row_template.is_empty() {
                if let Ok(rows) = u16::try_from(self.areas.len()) {
                    style.grid_rows = Some(rows.max(1));
                }
            }
            if self.cols.is_none() && self.column_template.is_empty() {
                if let Ok(columns) = u16::try_from(self.areas.first().map_or(0, Vec::len)) {
                    style.grid_cols = Some(columns.max(1));
                }
            }
        }
        if !self.column_template.is_empty() {
            style.grid_template_columns = Some(
                self.column_template
                    .iter()
                    .map(GridTemplatePart::to_gpui)
                    .collect(),
            );
        }
        if !self.row_template.is_empty() {
            style.grid_template_rows = Some(
                self.row_template
                    .iter()
                    .map(GridTemplatePart::to_gpui)
                    .collect(),
            );
        }
        if !self.auto_columns.is_empty() {
            style.grid_auto_columns = Some(
                self.auto_columns
                    .iter()
                    .map(GridTrackSize::to_gpui)
                    .collect(),
            );
        }
        if !self.auto_rows.is_empty() {
            style.grid_auto_rows =
                Some(self.auto_rows.iter().map(GridTrackSize::to_gpui).collect());
        }
        if let Some(flow) = self.auto_flow {
            style.grid_auto_flow = Some(flow.to_gpui());
        }
        if let Some(justify) = self.justify_items {
            style.justify_items = Some(justify.to_gpui());
        }
        if self.gap.is_some() || self.row_gap.is_some() || self.column_gap.is_some() {
            let gap = self.gap;
            style.gap = gpui::SizeRefinement {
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
    }
}

/// A responsive layout rule for [`Grid`]: when the condition
/// matches, merge the grid config over the base config.
#[derive(Clone)]
pub enum GridRule {
    /// Viewport condition → grid overrides.
    Viewport(ResponsiveCondition, GridConfig),
    /// Named-container condition → grid overrides.
    Container(&'static str, ContainerCondition, GridConfig),
}

/// Grid container: counts, explicit track templates (px/fr/
/// percent/auto/min-content/max-content/minmax, repeats incl.
/// auto-fit/auto-fill), implicit tracks, auto-flow, gaps, and
/// explicit child placement over GPUI's Taffy grid. Responsive
/// viewport/container rules are evaluated at layout time (see
/// [`Grid::responsive`]/[`Grid::container_query`]).
pub struct Grid {
    config: GridConfig,
    rules: Vec<GridRule>,
    style: Style,
    theme: Option<Theme>,
    scoped_config: Option<Rc<PlainUIConfig>>,
    direction: Option<StyleDirection>,
    /// Effective areas shared with `GridAreaChild` wrappers so
    /// responsive area overrides resolve at layout time.
    areas: Rc<RefCell<Vec<Vec<String>>>>,
    children: Vec<gpui::AnyElement>,
}

impl Grid {
    /// New empty grid.
    #[must_use]
    pub fn new() -> Grid {
        Grid {
            config: GridConfig::new(),
            rules: Vec::new(),
            style: Style::new(),
            theme: None,
            scoped_config: None,
            direction: None,
            areas: Rc::new(RefCell::new(Vec::new())),
            children: Vec::new(),
        }
    }

    /// Number of columns (equal-width tracks).
    #[must_use]
    pub fn cols(mut self, cols: u16) -> Grid {
        self.config.cols = Some(cols.max(1));
        self
    }

    /// Number of rows (equal-height tracks).
    #[must_use]
    pub fn rows(mut self, rows: u16) -> Grid {
        self.config.rows = Some(rows.max(1));
        self
    }

    /// Explicit column track template (wins over `cols` count when
    /// non-empty). Tracks are sized by Taffy grid semantics.
    #[must_use]
    pub fn column_tracks(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> Grid {
        self.config = self.config.column_tracks(tracks);
        self
    }

    /// Explicit row track template (wins over `rows` count when
    /// non-empty).
    #[must_use]
    pub fn row_tracks(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> Grid {
        self.config = self.config.row_tracks(tracks);
        self
    }

    /// Full column template parts (includes repeats).
    #[must_use]
    pub fn column_template(mut self, parts: impl IntoIterator<Item = GridTemplatePart>) -> Grid {
        self.config = self.config.column_template(parts);
        self
    }

    /// Full row template parts (includes repeats).
    #[must_use]
    pub fn row_template(mut self, parts: impl IntoIterator<Item = GridTemplatePart>) -> Grid {
        self.config = self.config.row_template(parts);
        self
    }

    /// `repeat(auto-fit, minmax(<min_px>, 1fr))` columns: as many
    /// equal tracks as fit, empty tracks collapse.
    #[must_use]
    pub fn columns_auto_fit(mut self, min_px: f32) -> Grid {
        self.config = self.config.columns_auto_fit(min_px);
        self
    }

    /// `repeat(auto-fill, minmax(<min_px>, 1fr))` columns: as many
    /// equal tracks as fit, empty tracks kept.
    #[must_use]
    pub fn columns_auto_fill(mut self, min_px: f32) -> Grid {
        self.config = self.config.columns_auto_fill(min_px);
        self
    }

    /// Track sizing for implicitly created columns.
    #[must_use]
    pub fn auto_columns(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> Grid {
        self.config = self.config.auto_columns(tracks);
        self
    }

    /// Track sizing for implicitly created rows.
    #[must_use]
    pub fn auto_rows(mut self, tracks: impl IntoIterator<Item = GridTrackSize>) -> Grid {
        self.config = self.config.auto_rows(tracks);
        self
    }

    /// Auto-placement flow.
    #[must_use]
    pub fn auto_flow(mut self, flow: GridFlow) -> Grid {
        self.config.auto_flow = Some(flow);
        self
    }

    /// Inline-axis alignment of grid items (`justify-items`).
    #[must_use]
    pub fn justify_items(mut self, align: LayoutAlignItems) -> Grid {
        self.config.justify_items = Some(align);
        self
    }

    /// Gap between tracks (logical px).
    #[must_use]
    pub fn gap(mut self, value: f32) -> Grid {
        self.config.gap = Some(value);
        self
    }

    /// Row gap (logical px).
    #[must_use]
    pub fn row_gap(mut self, value: f32) -> Grid {
        self.config.row_gap = Some(value);
        self
    }

    /// Column gap (logical px).
    #[must_use]
    pub fn column_gap(mut self, value: f32) -> Grid {
        self.config.column_gap = Some(value);
        self
    }

    /// Apply a reusable grid config (merged over the base tracks).
    #[must_use]
    pub fn config(mut self, config: GridConfig) -> Grid {
        self.config = self.config.merge(config);
        *self.areas.borrow_mut() = self.config.areas.clone();
        self
    }

    /// Named template areas from whitespace-separated rows.
    #[must_use]
    pub fn areas(mut self, rows: &[&str]) -> Grid {
        self.config = self.config.areas_from_rows(rows);
        *self.areas.borrow_mut() = self.config.areas.clone();
        self
    }

    /// Named template areas from token rows.
    #[must_use]
    pub fn areas_from_tokens(mut self, rows: impl IntoIterator<Item = Vec<String>>) -> Grid {
        self.config = self.config.areas(rows);
        *self.areas.borrow_mut() = self.config.areas.clone();
        self
    }

    /// Apply a named grid preset from the active config
    /// (`[grids.<name>]`), if any.
    #[must_use]
    pub fn preset(self, name: &str) -> Grid {
        match crate::config::current().grid_named(name) {
            Some(config) => self.config(config),
            None => self,
        }
    }

    /// Grid overrides when the viewport matches `condition`
    /// (evaluated at layout time; later rules win per field).
    #[must_use]
    pub fn responsive(mut self, condition: ResponsiveCondition, config: GridConfig) -> Grid {
        self.rules.push(GridRule::Viewport(condition, config));
        self
    }

    /// Grid overrides when the named ancestor container matches.
    #[must_use]
    pub fn container_query(
        mut self,
        name: &'static str,
        condition: ContainerCondition,
        config: GridConfig,
    ) -> Grid {
        self.rules
            .push(GridRule::Container(name, condition, config));
        self
    }

    fn effective_config(&self, window: &Window, own_path: &[ElementId]) -> GridConfig {
        let mut effective = self.config.clone();
        let viewport = window.viewport_size();
        let scale = window.scale_factor();
        for rule in &self.rules {
            let applies = match *rule {
                GridRule::Viewport(condition, _) => condition.matches(viewport, scale),
                GridRule::Container(name, condition, _) => {
                    crate::responsive::lookup_container_size(name, own_path)
                        .is_some_and(|size| condition.matches(size))
                }
            };
            if applies {
                let extra = match rule {
                    GridRule::Viewport(_, config) | GridRule::Container(_, _, config) => config,
                };
                effective = effective.merge(extra.clone());
            }
        }
        effective
    }

    /// Unified style overrides for the grid element.
    #[must_use]
    pub fn style(mut self, style: Style) -> Grid {
        self.style = self.style.merge(style);
        self
    }

    /// Explicit theme (also scopes children built afterwards).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Grid {
        self.theme = Some(theme);
        self
    }

    /// Scoped config for children built afterwards.
    #[must_use]
    pub fn scoped_config(mut self, config: PlainUIConfig) -> Grid {
        self.scoped_config = Some(Rc::new(config));
        self
    }

    /// Layout direction scoped over children built afterwards
    /// (logical spacing resolution; grid placement lines stay
    /// physical).
    #[must_use]
    pub fn direction(mut self, direction: StyleDirection) -> Grid {
        self.direction = Some(direction);
        self.style = self.style.direction(direction);
        self
    }

    /// Append a child at an explicit grid placement (1-based
    /// row/column lines) with optional spans. GPUI 0.2.2 maps
    /// placements to Taffy grid lines directly.
    #[must_use]
    pub fn child_at(
        mut self,
        child: impl IntoElement,
        row: u16,
        column: u16,
        row_span: u16,
        column_span: u16,
    ) -> Grid {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(&theme, &config, direction, || child.into_any_element());
        let mut wrapper = div();
        wrapper.style().grid_location = Some(gpui::GridLocation {
            row: gpui::GridPlacement::Line(row.max(1) as i16)
                ..gpui::GridPlacement::Span(row_span.max(1)),
            column: gpui::GridPlacement::Line(column.max(1) as i16)
                ..gpui::GridPlacement::Span(column_span.max(1)),
        });
        self.children
            .push(wrapper.child(converted).into_any_element());
        self
    }

    /// Append a child inside the named template area. The area is
    /// resolved against the effective config at layout time, so
    /// the call may precede `.areas(..)` and responsive area
    /// overrides apply. An unresolved or invalid name auto-places.
    #[must_use]
    pub fn child_in_area(mut self, child: impl IntoElement, name: impl Into<String>) -> Grid {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(&theme, &config, direction, || child.into_any_element());
        self.children.push(
            GridAreaChild {
                name: name.into(),
                child: converted,
                areas: Rc::clone(&self.areas),
            }
            .into_any_element(),
        );
        self
    }

    /// Append a child at the next automatic grid position.
    #[must_use]
    pub fn child_auto(mut self, child: impl IntoElement) -> Grid {
        self = self.child(child);
        self
    }

    /// Append a child (converted under this grid's scope).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Grid {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(&theme, &config, direction, || child.into_any_element());
        self.children.push(converted);
        self
    }

    /// Append an auto-placed child at an explicit stacking level.
    #[must_use]
    pub fn child_z(mut self, z_index: i32, child: impl IntoElement) -> Grid {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        let converted = child_scoped_dir(&theme, &config, direction, || {
            div().z_index(z_index).child(child).into_any_element()
        });
        self.children.push(converted);
        self
    }

    /// Append a viewport-fixed child (removed from grid flow).
    #[must_use]
    pub fn child_fixed(mut self, child: Fixed) -> Grid {
        self.children.push(child.into_any_element());
        self
    }

    /// Append a scroll-sticky child.
    #[must_use]
    pub fn child_sticky(mut self, child: Sticky) -> Grid {
        self.children.push(child.into_any_element());
        self
    }

    /// Append many children.
    #[must_use]
    pub fn children(mut self, children: impl IntoIterator<Item = gpui::AnyElement>) -> Grid {
        self.children.extend(children);
        self
    }
}

impl Default for Grid {
    fn default() -> Grid {
        Grid::new()
    }
}

impl IntoElement for Grid {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        if !self.rules.is_empty() {
            return GridElement { grid: self }.into_any_element();
        }
        let theme = resolve_theme(self.theme.clone());
        let mut element = div().grid();
        element = self.style.apply(element, &theme);
        if self.direction == Some(StyleDirection::Rtl) {
            element.style().grid_rtl = Some(true);
        }
        self.config.apply_to_style(element.style());
        for child in self.children {
            element = element.child(child);
        }
        element.into_any_element()
    }
}

/// Grid item wrapper resolving its named area at layout time.
struct GridAreaChild {
    name: String,
    child: gpui::AnyElement,
    areas: Rc<RefCell<Vec<Vec<String>>>>,
}

impl Element for GridAreaChild {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let child_layout = self.child.request_layout(window, cx);
        let mut style = GpuiStyle::default();
        style.display = Display::Flex;
        if let Some(bounds) = grid_area_bounds(&self.areas.borrow(), &self.name) {
            style.grid_location = Some(gpui::GridLocation {
                row: gpui::GridPlacement::Line(i16::try_from(bounds.row).unwrap_or(i16::MAX))
                    ..gpui::GridPlacement::Span(bounds.row_span.max(1)),
                column: gpui::GridPlacement::Line(i16::try_from(bounds.column).unwrap_or(i16::MAX))
                    ..gpui::GridPlacement::Span(bounds.column_span.max(1)),
            });
        }
        (window.request_layout(style, [child_layout], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

impl IntoElement for GridAreaChild {
    type Element = GridAreaChild;

    fn into_element(self) -> GridAreaChild {
        self
    }
}

/// Custom element used when a [`Grid`] has responsive rules:
/// track templates are computed in `request_layout` from the
/// live viewport / container measurements.
pub(crate) struct GridElement {
    grid: Grid,
}

impl crate::gpui::Element for GridElement {
    type RequestLayoutState = Vec<LayoutId>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Vec<LayoutId>) {
        let own_path: Vec<ElementId> = id.map_or_else(Vec::new, |gid| gid.to_vec());
        let config = self.grid.effective_config(window, &own_path);
        *self.grid.areas.borrow_mut() = config.areas.clone();
        let theme = resolve_theme(self.grid.theme.clone());
        let child_layouts: Vec<LayoutId> = self
            .grid
            .children
            .iter_mut()
            .map(|child| child.request_layout(window, cx))
            .collect();
        let mut refinement = self.grid.style.to_refinement(&theme);
        refinement.display = Some(Display::Grid);
        if self.grid.direction == Some(StyleDirection::Rtl) {
            refinement.grid_rtl = Some(true);
        }
        config.apply_to_style(&mut refinement);
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        let layout_id = window.request_layout(style, child_layouts.iter().copied(), cx);
        (layout_id, child_layouts)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Vec<LayoutId>,
        window: &mut Window,
        cx: &mut App,
    ) {
        // Structural order (focus/accessibility independent of z).
        for child in &mut self.grid.children {
            child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut Vec<LayoutId>,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        match stacking_layout_order(request_layout, window) {
            Some(order) => {
                for index in order {
                    self.grid.children[index].paint(window, cx);
                }
            }
            None => {
                for child in &mut self.grid.children {
                    child.paint(window, cx);
                }
            }
        }
    }
}

impl IntoElement for GridElement {
    type Element = GridElement;

    fn into_element(self) -> GridElement {
        self
    }
}

/// Scoped container: layout shell whose theme/config overrides
/// apply to children built afterwards (conversion-time scoping —
/// the normal inline builder pattern).
///
/// ```text
/// Container::new()
///     .theme(CUSTOM_THEME)
///     .child(Button::new("Save"))
/// ```
///
/// With [`query_container`](Container::query_container) it also
/// publishes its measured size for descendant container queries.
pub struct Container {
    theme: Option<Theme>,
    scoped_config: Option<Rc<PlainUIConfig>>,
    style: Style,
    direction: Option<StyleDirection>,
    query_name: Option<String>,
    known_size: Option<Size<Pixels>>,
    on_scroll: Option<ScrollHandler>,
    id_hint: Option<ElementId>,
    child: Option<gpui::AnyElement>,
}

impl Container {
    /// New empty container.
    #[must_use]
    pub fn new() -> Container {
        Container {
            theme: None,
            scoped_config: None,
            style: Style::new(),
            direction: None,
            query_name: None,
            known_size: None,
            on_scroll: None,
            id_hint: None,
            child: None,
        }
    }

    /// Element id (also the query-container identity when set).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Container {
        self.id_hint = Some(id.into());
        self
    }

    /// Scoped theme for children built afterwards.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Container {
        self.theme = Some(theme);
        self
    }

    /// Scoped PlainUI configuration for children built afterwards.
    #[must_use]
    pub fn config(mut self, config: PlainUIConfig) -> Container {
        self.scoped_config = Some(Rc::new(config));
        self
    }

    /// Unified style overrides for the container element.
    #[must_use]
    pub fn style(mut self, style: Style) -> Container {
        self.style = self.style.merge(style);
        self
    }

    /// Publish this container's measured size under `name` for
    /// descendant container queries. Sibling query containers
    /// should also set distinct [`Container::id`]s.
    #[must_use]
    pub fn query_container(mut self, name: impl Into<String>) -> Container {
        self.query_name = Some(name.into());
        self
    }

    /// Definite size known at build time for first-frame
    /// container-unit resolution (descendant `cqw/cqh/...`
    /// units resolve exactly on frame one instead of falling
    /// back to the viewport until the first measurement).
    /// Use for auto-sized containers whose size the owner
    /// controls (e.g. a sidebar with a fixed computed size).
    /// Overrides any size derived from `.style(..)`.
    #[must_use]
    pub fn known_size(mut self, width_px: f32, height_px: f32) -> Container {
        self.known_size = Some(gpui::size(
            gpui::px(width_px.max(0.0)),
            gpui::px(height_px.max(0.0)),
        ));
        self
    }

    /// Scroll-wheel handler (fires for wheel events over this container).
    #[must_use]
    pub fn on_scroll(
        mut self,
        handler: impl Fn(&gpui::ScrollWheelEvent, &mut Window, &mut App) + 'static,
    ) -> Container {
        self.on_scroll = Some(std::rc::Rc::new(handler));
        self
    }

    /// Layout direction scoped over the child built afterwards.
    #[must_use]
    pub fn direction(mut self, direction: StyleDirection) -> Container {
        self.direction = Some(direction);
        self.style = self.style.direction(direction);
        self
    }

    /// Child content (converted under this container's scope).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Container {
        let theme = self.theme.clone();
        let config = self.scoped_config.clone();
        let direction = self.direction;
        self.child = Some(child_scoped_dir(&theme, &config, direction, || {
            child.into_any_element()
        }));
        self
    }
}

impl Default for Container {
    fn default() -> Container {
        Container::new()
    }
}

impl IntoElement for Container {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let mut element = div().flex().flex_col();
        element = self.style.apply(element, &theme);
        let inner: gpui::AnyElement = match self.child {
            Some(child) => element.child(child).into_any_element(),
            None => element.into_any_element(),
        };
        let inner: gpui::AnyElement = match &self.on_scroll {
            Some(handler) => {
                let handler = handler.clone();
                let scroll_id = self
                    .id_hint
                    .clone()
                    .unwrap_or_else(|| gpui::ElementId::Name("plainui-container-scroll".into()));
                <gpui::Div as gpui::InteractiveElement>::id(div(), scroll_id)
                    .on_scroll_wheel(move |event, window, cx| {
                        handler(event, window, cx);
                    })
                    .child(inner)
                    .into_any_element()
            }
            None => inner,
        };
        match self.query_name {
            Some(name) => {
                let hint = self
                    .id_hint
                    .clone()
                    .or_else(|| Some(ElementId::Name(name.clone().into())));
                // First-frame container-unit resolution: an
                // explicit `.known_size(..)` wins; otherwise a
                // definite style size (px width+height, or
                // min==max px clamps on an axis) is known at
                // build time -- no viewport-fallback frame.
                let known = self.known_size.or_else(|| {
                    fn definite(
                        value: Option<crate::style::StyleLength>,
                        min: Option<crate::style::StyleLength>,
                        max: Option<crate::style::StyleLength>,
                    ) -> Option<f32> {
                        use crate::style::StyleLength;
                        if let Some(StyleLength::Px(px)) = value {
                            return Some(f32::from(px));
                        }
                        if let (Some(StyleLength::Px(lo)), Some(StyleLength::Px(hi))) = (min, max) {
                            if lo == hi {
                                return Some(f32::from(lo));
                            }
                        }
                        None
                    }
                    let width =
                        definite(self.style.width, self.style.min_width, self.style.max_width);
                    let height = definite(
                        self.style.height,
                        self.style.min_height,
                        self.style.max_height,
                    );
                    match (width, height) {
                        (Some(w), Some(h)) => Some(gpui::size(gpui::px(w), gpui::px(h))),
                        _ => None,
                    }
                });
                let measure = ContainerMeasure::new(name, hint, inner);
                let measure = match known {
                    Some(size) => measure.known_size(size),
                    None => measure,
                };
                measure.into_any_element()
            }
            None => inner,
        }
    }
}
