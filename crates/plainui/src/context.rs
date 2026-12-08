//! Typed context propagation: scoped values keyed by Rust type
//! identity (via [`ContextKey`]), resolved nearest-provider-first.
//!
//! Two equivalent forms share one stack:
//!
//! - Conversion-time scoping ([`with_context`]) — like scoped
//!   theme/config: children built inside the closure read the
//!   value while converting.
//! - Runtime elements ([`ContextProvider`] / [`ContextConsumer`])
//!   — the provider pushes its value while requesting child
//!   layouts each frame, so descendants read it in their own
//!   `request_layout`/`prepaint` via [`context`]. This survives
//!   deferred rendering, portals, motion/effects wrappers, and
//!   fixed positioning because resolution follows the element
//!   tree, not the build call-stack.
//!
//! No string keys and no global name registry: the only state is
//! a balanced push/pop stack during layout, discarded after the
//! frame. Unmounting a provider automatically removes its scope.

use gpui::{
    AnyElement, App, Bounds, Element as GpuiElement, ElementId, GlobalElementId,
    InspectorElementId, IntoElement, LayoutId, Pixels, Window,
};
use std::any::{Any, TypeId};
use std::cell::RefCell;
use std::rc::Rc;

/// A typed context key. Implement for a marker type whose
/// associated `Value` is the propagated payload.
pub trait ContextKey: 'static {
    /// Propagated value type (cloned out of scopes on lookup).
    type Value: 'static + Clone;
}

thread_local! {
    static CONTEXT_STACK: RefCell<Vec<(TypeId, Box<dyn Any>)>> =
        RefCell::new(Vec::new());
}

fn push_context<K: ContextKey>(value: K::Value) {
    CONTEXT_STACK.with(|stack| {
        stack.borrow_mut().push((TypeId::of::<K>(), Box::new(value)));
    });
}

fn pop_context<K: ContextKey>() {
    CONTEXT_STACK.with(|stack| {
        let mut stack = stack.borrow_mut();
        if let Some(position) = stack
            .iter()
            .rposition(|(ty, _)| *ty == TypeId::of::<K>())
        {
            stack.remove(position);
        }
    });
}

/// Run `f` with `value` as the current `K` context (nearest
/// provider wins; nested scopes shadow).
pub fn with_context<K: ContextKey, R>(value: K::Value, f: impl FnOnce() -> R) -> R {
    push_context::<K>(value);
    let result = f();
    pop_context::<K>();
    result
}

/// Current `K` context value (cloned), if any scope provides it.
#[must_use]
pub fn context<K: ContextKey>() -> Option<K::Value> {
    CONTEXT_STACK.with(|stack| {
        stack
            .borrow()
            .iter()
            .rev()
            .find(|(ty, _)| *ty == TypeId::of::<K>())
            .and_then(|(_, value)| value.downcast_ref::<K::Value>())
            .cloned()
    })
}

/// Runtime context provider element: pushes `value` while its
/// subtree requests layout each frame.
pub struct ContextProvider<K: ContextKey> {
    value: K::Value,
    child: Option<AnyElement>,
}

impl<K: ContextKey> ContextProvider<K> {
    /// New provider wrapping `child`.
    #[must_use]
    pub fn new(value: K::Value, child: impl IntoElement) -> ContextProvider<K> {
        ContextProvider {
            value,
            child: Some(child.into_any_element()),
        }
    }

    /// Replace the provided value (takes effect next frame).
    pub fn set_value(&mut self, value: K::Value) {
        self.value = value;
    }
}

impl<K: ContextKey> GpuiElement for ContextProvider<K> {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        push_context::<K>(self.value.clone());
        let layout_id = match &mut self.child {
            Some(child) => {
                let child_layout = child.request_layout(window, cx);
                window.request_layout(gpui::Style::default(), [child_layout], cx)
            }
            None => window.request_layout(gpui::Style::default(), [], cx),
        };
        pop_context::<K>();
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

impl<K: ContextKey> IntoElement for ContextProvider<K> {
    type Element = ContextProvider<K>;

    fn into_element(self) -> ContextProvider<K> {
        self
    }
}

/// Runtime context consumer: calls `render` with the nearest
/// provided value during layout (or renders nothing when no
/// provider exists).
pub struct ContextConsumer<K: ContextKey> {
    render: Rc<dyn Fn(&K::Value) -> AnyElement>,
    child: Option<AnyElement>,
}

impl<K: ContextKey> ContextConsumer<K> {
    /// New consumer from a render closure.
    #[must_use]
    pub fn new(render: impl Fn(&K::Value) -> AnyElement + 'static) -> ContextConsumer<K> {
        ContextConsumer {
            render: Rc::new(render),
            child: None,
        }
    }
}

impl<K: ContextKey> GpuiElement for ContextConsumer<K> {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        self.child = context::<K>().map(|value| (self.render)(&value));
        let layout_id = match &mut self.child {
            Some(child) => {
                let child_layout = child.request_layout(window, cx);
                window.request_layout(gpui::Style::default(), [child_layout], cx)
            }
            None => window.request_layout(gpui::Style::default(), [], cx),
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

impl<K: ContextKey> IntoElement for ContextConsumer<K> {
    type Element = ContextConsumer<K>;

    fn into_element(self) -> ContextConsumer<K> {
        self
    }
}
