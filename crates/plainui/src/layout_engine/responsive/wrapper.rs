//! wrapper (split from `responsive.rs`; see the parent module docs).

use crate::style::Style;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, Bounds, Element, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Refineable, Size,
    StatefulInteractiveElement, Style as GpuiStyle, Window,
};
use std::cell::RefCell;
use std::collections::HashMap;

use super::conditions::*;
use super::observed::*;
use super::registry::*;
use super::scope_peer::*;
use super::*;

/// Universal responsive wrapper: applies matched [`Style`]s to a
/// wrapper around any child element, evaluated at layout time from
/// the real window size and/or measured ancestor containers.
///
/// ```text
/// Responsive::new(card)
///     .viewport(ResponsiveCondition::new().min_width(768.0), Style::new().p(24.0))
///     .container("content", ContainerCondition::new().max_width(600.0), Style::new().p(8.0))
/// ```
pub struct Responsive {
    pub(super) child: AnyElement,
    pub(super) rules: Vec<ResponsiveRule>,
    pub(super) theme: Option<Theme>,
}

impl Responsive {
    /// Wrap `child`.
    #[must_use]
    pub fn new(child: impl IntoElement) -> Responsive {
        Responsive {
            child: child.into_any_element(),
            rules: Vec::new(),
            theme: None,
        }
    }

    /// Style to apply when the viewport matches `condition`.
    /// Rules apply in registration order (later wins per field).
    #[must_use]
    pub fn viewport(mut self, condition: ResponsiveCondition, style: Style) -> Responsive {
        self.rules.push(ResponsiveRule::Viewport(condition, style));
        self
    }

    /// Style to apply when the nearest ancestor container named
    /// `name` (see `Container::query_container`) matches.
    #[must_use]
    pub fn container(
        mut self,
        name: &'static str,
        condition: ContainerCondition,
        style: Style,
    ) -> Responsive {
        self.rules
            .push(ResponsiveRule::Container(name, condition, style));
        self
    }

    /// Named-breakpoint style (`min-width` at the breakpoint).
    #[must_use]
    pub fn breakpoint(self, name: &'static str, style: Style) -> Responsive {
        self.viewport(ResponsiveCondition::breakpoint(name), style)
    }

    /// Theme used to resolve semantic colours in rule styles.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Responsive {
        self.theme = Some(theme);
        self
    }
}

impl std::fmt::Debug for Responsive {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Responsive")
            .field("rules", &self.rules.len())
            .finish_non_exhaustive()
    }
}

impl IntoElement for Responsive {
    type Element = ResponsiveView;

    fn into_element(self) -> ResponsiveView {
        ResponsiveView {
            child: self.child,
            rules: self.rules,
            theme: self.theme,
        }
    }
}

/// Custom element backing [`Responsive`]: computes the merged style
/// in `request_layout` (viewport fresh, containers previous-frame)
/// and lays out its child inside a wrapper with that style.
pub struct ResponsiveView {
    pub(super) child: AnyElement,
    pub(super) rules: Vec<ResponsiveRule>,
    pub(super) theme: Option<Theme>,
}

/// Layout state for [`ResponsiveView`].
pub struct ResponsiveViewState {
    /// Layout id of the wrapped child.
    pub child_layout: LayoutId,
}

impl ResponsiveView {
    fn merged_style(&self, window: &Window, own_path: &[gpui::ElementId]) -> Style {
        let mut merged = Style::new();
        let viewport = window.viewport_size();
        let scale = window.scale_factor();
        for rule in &self.rules {
            let applies = match *rule {
                ResponsiveRule::Viewport(condition, _) => condition.matches(viewport, scale),
                ResponsiveRule::Container(name, condition, _) => {
                    lookup_container(name, own_path).is_some_and(|size| condition.matches(size))
                }
            };
            if applies {
                let style = match *rule {
                    ResponsiveRule::Viewport(_, style) | ResponsiveRule::Container(_, _, style) => {
                        style
                    }
                };
                merged = merged.merge(style);
            }
        }
        merged
    }
}

impl Element for ResponsiveView {
    type RequestLayoutState = ResponsiveViewState;
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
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
    ) -> (LayoutId, ResponsiveViewState) {
        let own_path: Vec<gpui::ElementId> = id.map_or_else(Vec::new, |gid| gid.to_vec());
        let child_layout = self.child.request_layout(window, cx);
        let mut style = self.merged_style(window, &own_path);
        if style.is_empty() {
            style = Style::new();
        }
        let theme = resolve_theme(self.theme.clone());
        let refinement = style.to_refinement(&theme);
        let mut layout_style = GpuiStyle::default();
        layout_style.refine(&refinement);
        let layout_id = window.request_layout(layout_style, [child_layout], cx);
        (layout_id, ResponsiveViewState { child_layout })
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut ResponsiveViewState,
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
        _request_layout: &mut ResponsiveViewState,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

impl IntoElement for ResponsiveView {
    type Element = ResponsiveView;

    fn into_element(self) -> ResponsiveView {
        self
    }
}

/// Measuring wrapper published by `Container::query_container`:
/// records its bounds (bucketed) under its name during prepaint.
pub struct ContainerMeasure {
    pub(super) child: std::rc::Rc<std::cell::RefCell<AnyElement>>,
    pub(super) name: String,
    pub(super) id_hint: Option<gpui::ElementId>,
    /// Definite size known at build time (from a fixed-size
    /// container style), used for first-frame unit resolution
    /// before any measurement is published.
    pub(super) known_size: Option<Size<Pixels>>,
}

impl ContainerMeasure {
    /// Wrap `child` as a named query container.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        id_hint: Option<gpui::ElementId>,
        child: AnyElement,
    ) -> ContainerMeasure {
        ContainerMeasure {
            child: std::rc::Rc::new(std::cell::RefCell::new(child)),
            name: name.into(),
            id_hint,
            known_size: None,
        }
    }

    /// Definite container size for first-frame unit resolution.
    #[must_use]
    pub fn known_size(mut self, size: Size<Pixels>) -> ContainerMeasure {
        self.known_size = Some(size);
        self
    }
}

impl Element for ContainerMeasure {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
        self.id_hint.clone()
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, ()) {
        // Measured layout: the measure closure sees the
        // parent-imposed definite size (`known_dimensions` —
        // flex stretch/grow, grid tracks, min/max clamps from
        // the parent) *before* the child is laid out, so
        // parent-constrained auto-sized containers resolve
        // container-relative units exactly on frame one.
        // Dimensions the parent leaves indefinite fall back to
        // the previous frame's measurement / explicit
        // `known_size`, then to the viewport (the documented
        // circular-dependency fallback; never a fake exact
        // size). The child is measured as a root (the same
        // pattern `Inline` uses) and prepainted normally.
        let previous_size = id
            .and_then(|global_id| {
                let own_path: Vec<gpui::ElementId> = global_id.to_vec();
                lookup_exact_container_size(&self.name, &own_path)
            })
            .or(self.known_size);
        let child = std::rc::Rc::clone(&self.child);
        let style = GpuiStyle {
            position: gpui::Position::Relative,
            display: gpui::Display::Flex,
            ..GpuiStyle::default()
        };
        let layout_id = window.request_measured_layout(
            style,
            move |known_dimensions, available, window, cx| {
                let width = known_dimensions
                    .width
                    .or(previous_size.map(|size| size.width));
                let height = known_dimensions
                    .height
                    .or(previous_size.map(|size| size.height));
                let pushed = match (width, height) {
                    (Some(w), Some(h)) => {
                        window.push_container_context(gpui::size(w, h));
                        true
                    }
                    _ => false,
                };
                let measure_width = known_dimensions
                    .width
                    .map(gpui::AvailableSpace::Definite)
                    .unwrap_or(available.width);
                let measure_height = known_dimensions
                    .height
                    .map(gpui::AvailableSpace::Definite)
                    .unwrap_or(available.height);
                let size = child.borrow_mut().layout_as_root(
                    gpui::Size {
                        width: measure_width,
                        height: measure_height,
                    },
                    window,
                    cx,
                );
                if pushed {
                    window.pop_container_context();
                }
                size
            },
        );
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
        crate::lifecycle::touch_frame(window);
        if let Some(global_id) = id {
            let size = bounds.size;
            let name = self.name.clone();
            let path: Vec<gpui::ElementId> = global_id.iter().cloned().collect();
            if publish_container(&name, &path, size) {
                // Queries re-evaluate at layout time, so one extra
                // frame applies the new measurement (deadband +
                // freeze above guarantee this converges).
                // request_animation_frame, not refresh(): refresh()
                // is a no-op while drawing in GPUI 0.2.2.
                crate::motion::request_frame_coalesced(window);
            }
        }
        self.child.borrow_mut().prepaint(window, cx);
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
        self.child.borrow_mut().paint(window, cx);
    }
}

impl IntoElement for ContainerMeasure {
    type Element = ContainerMeasure;

    fn into_element(self) -> ContainerMeasure {
        self
    }
}
