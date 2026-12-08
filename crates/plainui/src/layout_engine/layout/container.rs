//! container (split from `layout.rs`; see the parent module docs).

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

use super::flex::*;
use super::grid::*;
use super::intrinsic_inline::*;
use super::positioned::*;
use super::primitives::*;
use super::stack_box::*;
use super::*;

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
    pub(super) theme: Option<Theme>,
    pub(super) scoped_config: Option<Rc<PlainUIConfig>>,
    pub(super) style: Style,
    pub(super) direction: Option<StyleDirection>,
    pub(super) query_name: Option<String>,
    pub(super) known_size: Option<Size<Pixels>>,
    pub(super) on_scroll: Option<ScrollHandler>,
    pub(super) id_hint: Option<ElementId>,
    pub(super) child: Option<gpui::AnyElement>,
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
