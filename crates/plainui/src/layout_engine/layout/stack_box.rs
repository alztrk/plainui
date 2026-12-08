//! stack_box (split from `layout.rs`; see the parent module docs).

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
use super::primitives::*;
use super::*;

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
    pub(super) child: Option<gpui::AnyElement>,
    pub(super) style: Style,
    pub(super) theme: Option<Theme>,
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
    pub(super) grow: f32,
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
    pub(super) horizontal: bool,
    pub(super) ratio: f32,
    pub(super) first: Option<gpui::AnyElement>,
    pub(super) second: Option<gpui::AnyElement>,
    pub(super) gap: Option<f32>,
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
    pub(super) style: Style,
    pub(super) theme: Option<Theme>,
    pub(super) scoped_config: Option<Rc<PlainUIConfig>>,
    pub(super) direction: Option<StyleDirection>,
    pub(super) children: Vec<gpui::AnyElement>,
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
