//! flex (split from `layout.rs`; see the parent module docs).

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
use super::grid::*;
use super::intrinsic_inline::*;
use super::positioned::*;
use super::primitives::*;
use super::stack_box::*;
use super::*;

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
    pub(super) id_hint: Option<gpui::ElementId>,
    pub(super) config: LayoutConfig,
    pub(super) style: Style,
    pub(super) theme: Option<Theme>,
    pub(super) scoped_config: Option<Rc<PlainUIConfig>>,
    pub(super) grow: Option<f32>,
    pub(super) shrink: Option<f32>,
    pub(super) basis_px: Option<f32>,
    pub(super) basis_percent: Option<f32>,
    pub(super) basis_length: Option<StyleLength>,
    pub(super) direction: Option<StyleDirection>,
    pub(super) align_self: Option<AlignSelf>,
    pub(super) rules: Vec<FlexRule>,
    pub(super) on_scroll: Option<ScrollHandler>,
    /// (order, element) pairs; stable-sorted by order at build.
    /// Note: ordering is the *layout* order implemented by sorting
    /// children before layout — focus/accessibility order follows
    /// the same sorted order (documented in `LAYOUT.md`).
    pub(super) children: Vec<(i32, gpui::AnyElement)>,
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
    pub(super) flex: Flex,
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
