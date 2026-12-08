//! element (split from `mod.rs`; see the parent module docs).

use crate::style::Style;
use gpui::{
    AnyElement, App, Bounds, Display, Element, ElementId, FocusHandle, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Pixels, Position, SharedString, Style as GpuiStyle,
    Window, WindowId, point, px,
};
use std::cell::RefCell;
use std::collections::HashMap;

use super::config::*;
use super::queries::*;
use super::role::*;
use super::tree::*;
use super::uia::*;
use super::*;

/// Transparent wrapper element: registers its accessibility node
/// during prepaint (with transformed bounds), paints the child,
/// then paints a focus-visible indicator when the tracked handle
/// is focused via keyboard modality.
pub struct AccessibleElement {
    pub(super) child: AnyElement,
    pub(super) info: AccessibilityInfo,
    pub(super) focus_handle: Option<FocusHandle>,
    /// Optional per-paint refresh of live state fields (checked,
    /// value, selected, ...) from entity-backed component state.
    pub(super) dynamic: Option<std::rc::Rc<dyn Fn(&mut AccessibilityInfo, &mut Window, &mut App)>>,
    /// Optional semantic-action handler (mouse/keyboard/UIA/
    /// programmatic shared activation contract).
    pub(super) semantic_action: Option<crate::semantic_actions::SemanticActionHandler>,
}

impl AccessibleElement {
    /// Wrap `child` with resolved accessibility info.
    #[must_use]
    pub fn new(
        child: AnyElement,
        info: AccessibilityInfo,
        focus_handle: Option<FocusHandle>,
    ) -> AccessibleElement {
        AccessibleElement {
            child,
            info,
            focus_handle,
            dynamic: None,
            semantic_action: None,
        }
    }

    /// Attach a semantic-action handler (shared activation
    /// contract; see `crate::semantic_actions`).
    #[must_use]
    pub fn semantic_action(
        mut self,
        handler: impl Fn(
            crate::semantic_actions::SemanticAction,
            Bounds<Pixels>,
            &mut Window,
            &mut App,
        ) -> Result<(), crate::semantic_actions::ActionError>
        + 'static,
    ) -> AccessibleElement {
        self.semantic_action = Some(std::rc::Rc::new(handler));
        self
    }

    /// Wrap with a per-paint dynamic-state refresher (runs in
    /// prepaint with the live window/app, e.g. entity state).
    #[must_use]
    pub fn with_dynamic(
        child: AnyElement,
        info: AccessibilityInfo,
        focus_handle: Option<FocusHandle>,
        dynamic: impl Fn(&mut AccessibilityInfo, &mut Window, &mut App) + 'static,
    ) -> AccessibleElement {
        AccessibleElement {
            child,
            info,
            focus_handle,
            dynamic: Some(std::rc::Rc::new(dynamic)),
            semantic_action: None,
        }
    }
}

impl Element for AccessibleElement {
    type RequestLayoutState = gpui::LayoutId;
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
    ) -> (LayoutId, gpui::LayoutId) {
        let child_layout = self.child.request_layout(window, cx);
        let style = GpuiStyle {
            position: Position::Relative,
            display: Display::Flex,
            flex_direction: gpui::FlexDirection::Column,
            ..GpuiStyle::default()
        };
        let layout_id = window.request_layout(style, [child_layout], cx);
        (layout_id, child_layout)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut gpui::LayoutId,
        window: &mut Window,
        cx: &mut App,
    ) {
        crate::lifecycle::touch_frame(window);
        if let Some(global_id) = id {
            let current = window.current_transform();
            let forward = crate::rendering::Transform2D {
                a: current.rotation_scale[0][0],
                c: current.rotation_scale[0][1],
                b: current.rotation_scale[1][0],
                d: current.rotation_scale[1][1],
                e: current.translation[0],
                f: current.translation[1],
            };
            let screen_bounds = if forward.is_identity() {
                bounds
            } else {
                crate::effects::transformed_bounds(bounds, forward)
            };
            let mut info = self.info.clone();
            if let Some(dynamic) = &self.dynamic {
                dynamic(&mut info, window, cx);
            }
            let focused = self
                .focus_handle
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window));
            if let Some(handler) = &self.semantic_action {
                crate::semantic_actions::register(
                    window,
                    global_id,
                    screen_bounds,
                    self.focus_handle.clone(),
                    handler,
                );
            }
            register_node(
                window,
                global_id,
                &info,
                screen_bounds,
                focused,
                self.focus_handle.is_some(),
            );
            if let Some(handle) = &self.focus_handle {
                if handle.is_focused(window) {
                    crate::focus::track(window, handle);
                }
            }
        }
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut gpui::LayoutId,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
        let Some(style) = &self.info.focus_visible_style else {
            return;
        };
        let Some(handle) = &self.focus_handle else {
            return;
        };
        if !handle.is_focused(window) || !window.shows_focus_visible() {
            return;
        }
        let theme = crate::theme::resolve_theme(None);
        let width = style.border_width.unwrap_or(px(2.0));
        let color = style
            .border_color
            .map_or(theme.colors.focus_ring, |c| c.resolve(&theme));
        let radius = style.radius.unwrap_or(px(0.0));
        let inflated = Bounds::new(
            point(bounds.origin.x - width, bounds.origin.y - width),
            gpui::size(
                bounds.size.width + width * 2.0,
                bounds.size.height + width * 2.0,
            ),
        );
        let mut quad = gpui::fill(inflated, gpui::transparent_black());
        quad.corner_radii = gpui::Corners {
            top_left: radius,
            top_right: radius,
            bottom_right: radius,
            bottom_left: radius,
        }
        .into();
        quad.border_widths = gpui::Edges::all(width);
        quad.border_color = color;
        window.paint_quad(quad);
    }
}

impl IntoElement for AccessibleElement {
    type Element = AccessibleElement;

    fn into_element(self) -> AccessibleElement {
        self
    }
}

/// Wrap `element` with accessibility registration when the info
/// should produce a node or carries a focus-visible style;
/// hidden/decorative info passes the element through untouched
/// (zero-cost for purely decorative content).
#[must_use]
pub fn wrap_accessible(
    element: AnyElement,
    info: AccessibilityInfo,
    focus_handle: Option<FocusHandle>,
) -> AnyElement {
    if info.should_register() || info.focus_visible_style.is_some() {
        AccessibleElement::new(element, info, focus_handle).into_any_element()
    } else {
        element
    }
}

/// Wrap with a semantic-action handler: mouse, keyboard,
/// accessibility (UIA patterns) and programmatic dispatch all run
/// this one handler (see `crate::semantic_actions`). Custom
/// components use this to expose activation without going through
/// pointer coordinates.
#[must_use]
pub fn wrap_accessible_with_actions(
    element: AnyElement,
    info: AccessibilityInfo,
    focus_handle: Option<FocusHandle>,
    handler: crate::semantic_actions::SemanticActionHandler,
) -> AnyElement {
    if info.should_register() || info.focus_visible_style.is_some() {
        AccessibleElement::new(element, info, focus_handle)
            .semantic_action(move |action, bounds, window, cx| handler(action, bounds, window, cx))
            .into_any_element()
    } else {
        element
    }
}

/// Like [`wrap_accessible`] but refreshes live state fields from
/// entity-backed state on every paint (text inputs, handles read
/// through the app context, ...).
#[must_use]
pub fn wrap_accessible_dynamic(
    element: AnyElement,
    info: AccessibilityInfo,
    focus_handle: Option<FocusHandle>,
    dynamic: impl Fn(&mut AccessibilityInfo, &mut Window, &mut App) + 'static,
) -> AnyElement {
    if info.should_register() || info.focus_visible_style.is_some() {
        AccessibleElement::with_dynamic(element, info, focus_handle, dynamic).into_any_element()
    } else {
        element
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn role_names_round_trip() {
        for role in SemanticRole::ALL {
            assert_eq!(SemanticRole::from_name(role.name()), Some(role));
        }
    }
}
