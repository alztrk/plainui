//! Focus transition watcher: GPUI 0.2.2 has no element-level
//! `on_focus`/`on_blur` callbacks (only entity-level focus listeners
//! on `Context`), so focus/blur handlers for element components are
//! implemented by observing `FocusHandle::is_focused` transitions in
//! `prepaint` and deferring the user handler to the end of the
//! effect cycle (`Window::defer`), where callbacks are safe to run.
//!
//! State (previous focused flag) lives in GPUI element state keyed
//! by this element's `GlobalElementId`, so it persists exactly as
//! long as the element is rendered.

use gpui::{
    AnyElement, App, Bounds, Div, Element, ElementId, FocusHandle, GlobalElementId,
    InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement, Stateful, Style,
    Window, div,
};
use std::rc::Rc;

/// Focus/blur handler invoked with window/app context.
pub type FocusHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

#[derive(Default)]
struct FocusWatcherState {
    focused: bool,
}

/// Wraps a child element and fires focus/blur handlers on transitions.
pub struct FocusWatcher {
    child: AnyElement,
    handle: FocusHandle,
    on_focus: Option<FocusHandler>,
    on_blur: Option<FocusHandler>,
    id_hint: Option<ElementId>,
}

/// Layout state for [`FocusWatcher`].
pub struct FocusWatcherLayout {
    /// Layout id of the watched child.
    pub child_layout: LayoutId,
}

impl FocusWatcher {
    /// Wrap `child`, watching `handle` for focus transitions.
    #[must_use]
    pub fn new(
        child: AnyElement,
        handle: FocusHandle,
        id_hint: Option<ElementId>,
        on_focus: Option<FocusHandler>,
        on_blur: Option<FocusHandler>,
    ) -> FocusWatcher {
        FocusWatcher {
            child,
            handle,
            on_focus,
            on_blur,
            id_hint,
        }
    }
}

impl Element for FocusWatcher {
    type RequestLayoutState = FocusWatcherLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id_hint.clone()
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
    ) -> (LayoutId, FocusWatcherLayout) {
        let child_layout = self.child.request_layout(window, cx);
        let style = Style {
            position: gpui::Position::Relative,
            display: gpui::Display::Flex,
            ..Style::default()
        };
        let layout_id = window.request_layout(style, [child_layout], cx);
        (layout_id, FocusWatcherLayout { child_layout })
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<gpui::Pixels>,
        _request_layout: &mut FocusWatcherLayout,
        window: &mut Window,
        cx: &mut App,
    ) {
        let focused_now = self.handle.is_focused(window);
        if let Some(global_id) = id {
            let on_focus = self.on_focus.clone();
            let on_blur = self.on_blur.clone();
            let previous = window.with_element_state::<FocusWatcherState, bool>(
                global_id,
                |state, _window| {
                    let mut state = state.unwrap_or_default();
                    let previous = state.focused;
                    state.focused = focused_now;
                    (previous, state)
                },
            );
            if focused_now && !previous {
                if let Some(handler) = on_focus {
                    window.defer(cx, move |window, cx| handler(window, cx));
                }
            } else if !focused_now && previous {
                if let Some(handler) = on_blur {
                    window.defer(cx, move |window, cx| handler(window, cx));
                }
            }
        }
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<gpui::Pixels>,
        _request_layout: &mut FocusWatcherLayout,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

impl IntoElement for FocusWatcher {
    type Element = FocusWatcher;

    fn into_element(self) -> FocusWatcher {
        self
    }
}

#[derive(Default)]
struct HoverWatcherState {
    hovered: bool,
}

/// Wraps a child and fires mouse enter/leave handlers on bounds
/// transitions (for plain `Div` roots without `on_hover`).
pub struct HoverWatcher {
    child: AnyElement,
    on_enter: Option<FocusHandler>,
    on_leave: Option<FocusHandler>,
    id_hint: Option<ElementId>,
}

/// Layout state for [`HoverWatcher`].
pub struct HoverWatcherLayout {
    /// Layout id of the watched child.
    pub child_layout: LayoutId,
}

impl HoverWatcher {
    /// Wrap `child`, watching pointer enter/leave.
    #[must_use]
    pub fn new(
        child: AnyElement,
        id_hint: Option<ElementId>,
        on_enter: Option<FocusHandler>,
        on_leave: Option<FocusHandler>,
    ) -> HoverWatcher {
        HoverWatcher {
            child,
            on_enter,
            on_leave,
            id_hint,
        }
    }
}

impl Element for HoverWatcher {
    type RequestLayoutState = HoverWatcherLayout;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id_hint.clone()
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
    ) -> (LayoutId, HoverWatcherLayout) {
        let child_layout = self.child.request_layout(window, cx);
        let style = Style {
            position: gpui::Position::Relative,
            display: gpui::Display::Flex,
            ..Style::default()
        };
        let layout_id = window.request_layout(style, [child_layout], cx);
        (layout_id, HoverWatcherLayout { child_layout })
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<gpui::Pixels>,
        request_layout: &mut HoverWatcherLayout,
        window: &mut Window,
        cx: &mut App,
    ) {
        let child_bounds = window.layout_bounds(request_layout.child_layout);
        let hovered_now = child_bounds.contains(&window.mouse_position());
        if let Some(global_id) = id {
            let on_enter = self.on_enter.clone();
            let on_leave = self.on_leave.clone();
            let previous = window.with_element_state::<HoverWatcherState, bool>(
                global_id,
                |state, _window| {
                    let mut state = state.unwrap_or_default();
                    let previous = state.hovered;
                    state.hovered = hovered_now;
                    (previous, state)
                },
            );
            if hovered_now && !previous {
                if let Some(handler) = on_enter {
                    window.defer(cx, move |window, cx| handler(window, cx));
                }
            } else if !hovered_now && previous {
                if let Some(handler) = on_leave {
                    window.defer(cx, move |window, cx| handler(window, cx));
                }
            }
        }
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<gpui::Pixels>,
        _request_layout: &mut HoverWatcherLayout,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

impl IntoElement for HoverWatcher {
    type Element = HoverWatcher;

    fn into_element(self) -> HoverWatcher {
        self
    }
}

/// Wrap `child` with a hover watcher in a plain div root.
pub(crate) fn wrap_hover_div(
    child: AnyElement,
    id_hint: Option<ElementId>,
    on_enter: Option<FocusHandler>,
    on_leave: Option<FocusHandler>,
) -> Div {
    div().child(HoverWatcher::new(child, id_hint, on_enter, on_leave))
}

/// Wrap `child` with a focus watcher in a stateful root div.
pub(crate) fn wrap_focus(
    child: AnyElement,
    id: ElementId,
    handle: FocusHandle,
    on_focus: Option<FocusHandler>,
    on_blur: Option<FocusHandler>,
) -> Stateful<Div> {
    <Div as InteractiveElement>::id(div(), id.clone()).child(FocusWatcher::new(
        child,
        handle,
        Some(id),
        on_focus,
        on_blur,
    ))
}

/// Wrap `child` with a focus watcher in a plain div root.
pub(crate) fn wrap_focus_div(
    child: AnyElement,
    id_hint: Option<ElementId>,
    handle: FocusHandle,
    on_focus: Option<FocusHandler>,
    on_blur: Option<FocusHandler>,
) -> Div {
    div().child(FocusWatcher::new(child, handle, id_hint, on_focus, on_blur))
}
