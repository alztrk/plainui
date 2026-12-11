//! wrapper (split from `responsive.rs`; see the parent module docs).

use crate::style::Style;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, Bounds, Element, GlobalElementId, InspectorElementId, IntoElement, LayoutId,
    ParentElement, Pixels, Refineable, Size, Style as GpuiStyle, Window,
};

use super::conditions::*;
use super::registry::*;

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

/// Wrap `child` in one [`Responsive`] viewport rule per
/// `(condition, style)` pair, in registration order. Shared by
/// component `.responsive(condition, style)` builders so they do
/// not each re-implement rule wrapping; with no rules the child
/// is returned unchanged. `theme`, when set, is forwarded to
/// every wrapper for semantic-colour resolution in rule styles.
#[must_use]
pub fn wrap_responsive_rules(
    child: AnyElement,
    theme: Option<Theme>,
    rules: Vec<(ResponsiveCondition, Style)>,
) -> AnyElement {
    let mut element = child;
    for (condition, style) in rules {
        let wrapped = Responsive::new(element).viewport(condition, style);
        element = match &theme {
            Some(theme) => wrapped.theme(theme.clone()).into_any_element(),
            None => wrapped.into_any_element(),
        };
    }
    element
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
        cx: &mut App,
    ) -> (LayoutId, ()) {
        // The child is laid out normally inside our own layout
        // node; container-relative units resolve from the
        // previous frame's published size (or an explicit
        // `known_size` from a definite style), and prepaint
        // publishes the actual bounds and schedules a follow-up
        // frame when they change, so sizes converge in one
        // extra frame. (Measuring the child as a root inside a
        // Taffy measure closure is not possible on GPUI 0.2.2:
        // the layout engine is taken during compute, so any
        // nested layout call unwraps `None` and aborts.)
        let previous_size = id
            .and_then(|global_id| {
                let own_path: Vec<gpui::ElementId> = global_id.to_vec();
                lookup_exact_container_size(&self.name, &own_path)
            })
            .or(self.known_size);
        let pushed = match previous_size {
            Some(size) => {
                window.push_container_context(size);
                true
            }
            None => false,
        };
        let child_layout = self.child.borrow_mut().request_layout(window, cx);
        if pushed {
            window.pop_container_context();
        }
        let style = GpuiStyle {
            position: gpui::Position::Relative,
            display: gpui::Display::Flex,
            ..GpuiStyle::default()
        };
        let layout_id = window.request_layout(style, [child_layout], cx);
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
