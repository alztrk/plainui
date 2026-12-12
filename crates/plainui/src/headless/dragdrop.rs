//! Drag & Drop Engine: typed drag sources and drop targets on
//! GPUI's native drag sessions + the Pointer Capture Engine.
//!
//! GPUI owns the session itself (`on_drag` ghost construction
//! after a movement threshold, `on_drag_move` routed inside and
//! outside the source, `on_drop`, `can_drop` gating, one active
//! drag per app). This module adds the PlainUI layer on top:
//! [`DragSession`] (reactive payload + hover-target signals the
//! owner view binds to), [`DragSource`] (child + payload +
//! ghost, pointer-capture ownership with expected/lost cleanup
//! through the shared capture engine), and [`DropTarget`]
//! (accept predicate, hover highlight from the session signal,
//! drop handler). Payloads are plain typed values (`T: Clone +
//! 'static`) carried as `Arc<dyn Any>` by GPUI and downcast by
//! type — no stringly-typed drag data.
//!
//! Keyboard note: GPUI drag sessions are pointer-driven; there
//! is no keyboard drag equivalent in the pinned GPUI. Equivalent actions
//! remain available through commands/semantic actions in
//! recipes (documented limitation, not faked).

use crate::reactive::Signal;
use gpui::{
    AnyElement, AnyView, App, AppContext, Context, ElementId, Entity, InteractiveElement,
    IntoElement, MouseButton, ParentElement, Pixels, Point, Render, StatefulInteractiveElement,
    Styled, Window, div,
};
use std::rc::Rc;

/// Shared drag session state (payload + hovered target).
///
/// Clone to share between sources, targets and the owner view.
/// Bind the owner view to `hover`/`payload` signals (or read
/// them at render after notifying from handlers) so highlights
/// repaint on change.
#[derive(Clone)]
pub struct DragSession<T>
where
    T: Clone + 'static,
{
    /// Currently dragged payload, when a drag is active.
    pub payload: Signal<Option<T>>,
    /// Currently hovered drop-target id, when any.
    pub hover: Signal<Option<String>>,
}

impl<T> std::fmt::Debug for DragSession<T>
where
    T: std::fmt::Debug + Clone + 'static,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DragSession")
            .field("payload", &self.payload.get())
            .field("hover", &self.hover.get())
            .finish()
    }
}

impl<T> Default for DragSession<T>
where
    T: Clone + 'static,
{
    fn default() -> DragSession<T> {
        DragSession::new()
    }
}

impl<T> DragSession<T>
where
    T: Clone + 'static,
{
    /// New idle session.
    #[must_use]
    pub fn new() -> DragSession<T> {
        DragSession {
            payload: Signal::new(None),
            hover: Signal::new(None),
        }
    }

    /// Clear payload + hover (call on drop/cancel completion).
    pub fn clear(&self, cx: &mut App) {
        self.payload.set(None, cx);
        self.hover.set(None, cx);
    }

    /// Whether a drag is currently active in this session.
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.payload.get().is_some()
    }
}

/// Cancel any GPUI drag session (Escape-style cancellation) and
/// clear `session`. Returns whether a session was active.
pub fn cancel_drag<T>(session: &DragSession<T>, window: &mut Window, cx: &mut App) -> bool
where
    T: Clone + 'static,
{
    let stopped = cx.stop_active_drag(window);
    session.clear(cx);
    stopped
}

/// Drag-start/end handler receiving the payload.
pub type DragPayloadHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App) + 'static>;

struct GhostView(AnyView);

impl Render for GhostView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.0.clone()
    }
}

/// Invisible default ghost (used when no ghost is configured).
struct EmptyGhost;

impl Render for EmptyGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Default text ghost for `ghost_text` (payload display text).
struct TextGhost(String);

impl Render for TextGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(gpui::px(8.0))
            .py(gpui::px(4.0))
            .rounded(gpui::px(6.0))
            .bg(gpui::Hsla {
                h: 0.0,
                s: 0.0,
                l: 0.25,
                a: 0.9,
            })
            .text_color(gpui::Hsla {
                h: 0.0,
                s: 0.0,
                l: 1.0,
                a: 1.0,
            })
            .child(self.0.clone())
    }
}

/// Drag ghost builder receiving the payload and cursor offset.
pub(crate) type DragGhostHandler<T> =
    Rc<dyn Fn(&T, Point<Pixels>, &mut Window, &mut App) -> AnyView + 'static>;

/// Typed drag source wrapping a child element.
///
/// ```rust
/// # use plainui::gpui::{ParentElement, div};
/// # use plainui::headless::dragdrop::{DragSession, DragSource};
/// # let session = DragSession::<String>::new();
/// # let chip = div().child("Apple");
/// DragSource::new("chip-apple", "Apple".to_string())
///     .session(session.clone())
///     .child(chip)
///     .ghost_text();
/// ```
pub struct DragSource<T>
where
    T: Clone + 'static,
{
    id: ElementId,
    value: T,
    child: Option<AnyElement>,
    session: Option<DragSession<T>>,
    ghost: Option<DragGhostHandler<T>>,
    on_drag_start: Option<DragPayloadHandler<T>>,
    disabled: bool,
}

impl<T> std::fmt::Debug for DragSource<T>
where
    T: std::fmt::Debug + Clone + 'static,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DragSource")
            .field("value", &self.value)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl<T> DragSource<T>
where
    T: Clone + 'static,
{
    /// New source carrying `value` (drag copies the payload;
    /// the source element itself is never moved).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: T) -> DragSource<T> {
        DragSource {
            id: id.into(),
            value,
            child: None,
            session: None,
            ghost: None,
            on_drag_start: None,
            disabled: false,
        }
    }

    /// Attach the session whose payload signal tracks this drag.
    #[must_use]
    pub fn session(mut self, session: DragSession<T>) -> DragSource<T> {
        self.session = Some(session);
        self
    }

    /// Content rendered in place (the draggable handle).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> DragSource<T> {
        self.child = Some(child.into_any_element());
        self
    }

    /// Ghost view entity shown at the cursor while dragging.
    #[must_use]
    pub fn ghost_view<V>(mut self, ghost: Entity<V>) -> DragSource<T>
    where
        V: Render + 'static,
    {
        self.ghost = Some(Rc::new(move |_value, _offset, _window, _cx| {
            AnyView::from(ghost.clone())
        }));
        self
    }

    /// Ghost built by a closure (e.g. from the payload).
    #[must_use]
    pub fn ghost_fn<V>(
        mut self,
        ghost_fn: impl Fn(&T, Point<Pixels>, &mut Window, &mut App) -> Entity<V> + 'static,
    ) -> DragSource<T>
    where
        V: Render + 'static,
    {
        self.ghost = Some(Rc::new(move |value, offset, window, cx| {
            AnyView::from(ghost_fn(value, offset, window, cx))
        }));
        self
    }

    /// Drag-start handler (fires when the session actually
    /// begins, after GPUI's movement threshold).
    #[must_use]
    pub fn on_drag_start(
        mut self,
        handler: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> DragSource<T> {
        self.on_drag_start = Some(Rc::new(handler));
        self
    }

    /// Disabled source (no drag session starts).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> DragSource<T> {
        self.disabled = disabled;
        self
    }
}

impl<T> DragSource<T>
where
    T: Clone + std::fmt::Display + 'static,
{
    /// Default ghost: the payload's display text in a small
    /// elevated chip (convenience; replace with `ghost_fn` for
    /// rich ghosts).
    #[must_use]
    pub fn ghost_text(mut self) -> DragSource<T> {
        self.ghost = Some(Rc::new(|value, _offset, _window, cx| {
            AnyView::from(cx.new(|_cx| TextGhost(value.to_string())))
        }));
        self
    }
}

impl<T> IntoElement for DragSource<T>
where
    T: Clone + 'static,
{
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let child = self.child.unwrap_or_else(|| div().into_any_element());
        if self.disabled {
            return div()
                .id(self.id.clone())
                .opacity(0.5)
                .child(child)
                .into_any_element();
        }
        let session = self.session.clone();
        let on_drag_start = self.on_drag_start.clone();
        let ghost = self.ghost.clone();
        let capture_owner = format!("dnd-source:{:?}", self.id);
        let drag_session = session.clone();
        let owner_down = capture_owner.clone();
        let element = div()
            .id(self.id.clone())
            .child(child)
            .on_mouse_down(MouseButton::Left, move |_event, window, _cx| {
                crate::pointer_capture::acquire(window, owner_down.clone(), |_w, _c| {});
            })
            .on_mouse_up(MouseButton::Left, move |_event, window, _cx| {
                crate::pointer_capture::release(window, &capture_owner);
            })
            .on_drag(self.value.clone(), move |value, offset, window, cx| {
                if let Some(session) = &drag_session {
                    session.payload.set(Some(value.clone()), cx);
                }
                if let Some(handler) = &on_drag_start {
                    handler(value, window, cx);
                }
                let view = match &ghost {
                    Some(ghost_fn) => ghost_fn(value, offset, window, cx),
                    None => AnyView::from(cx.new(|_cx| EmptyGhost)),
                };
                cx.new(|_cx| GhostView(view))
            });
        element.into_any_element()
    }
}

/// Drop handler receiving the dropped payload.
pub type DropHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App) + 'static>;

/// Drop-target acceptance predicate over the payload.
pub(crate) type DropAcceptHandler<T> = Rc<dyn Fn(&T) -> bool + 'static>;

/// Typed drop target with session-driven hover highlighting.
pub struct DropTarget<T>
where
    T: Clone + 'static,
{
    id: ElementId,
    target_key: String,
    child: Option<AnyElement>,
    session: Option<DragSession<T>>,
    accept: Option<DropAcceptHandler<T>>,
    on_drop: Option<DropHandler<T>>,
    disabled: bool,
    theme: Option<crate::theme::Theme>,
}

impl<T> std::fmt::Debug for DropTarget<T>
where
    T: std::fmt::Debug + Clone + 'static,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DropTarget")
            .field("target_key", &self.target_key)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl<T> DropTarget<T>
where
    T: Clone + 'static,
{
    /// New target. `target_key` is the session hover identity
    /// (compare against `DragSession::hover`).
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        target_key: impl Into<String>,
        session: DragSession<T>,
    ) -> DropTarget<T> {
        DropTarget {
            id: id.into(),
            target_key: target_key.into(),
            child: None,
            session: Some(session),
            accept: None,
            on_drop: None,
            disabled: false,
            theme: None,
        }
    }

    /// Theme (hover highlight colour resolution).
    #[must_use]
    pub fn theme(mut self, theme: crate::theme::Theme) -> DropTarget<T> {
        self.theme = Some(theme);
        self
    }

    /// Content rendered inside the target.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> DropTarget<T> {
        self.child = Some(child.into_any_element());
        self
    }

    /// Acceptance predicate (in addition to payload type).
    /// Rejected payloads never hover-highlight as targets and
    /// `can_drop` reports false to GPUI.
    #[must_use]
    pub fn accept(mut self, accept: impl Fn(&T) -> bool + 'static) -> DropTarget<T> {
        self.accept = Some(Rc::new(accept));
        self
    }

    /// Drop handler (fires only for accepted payloads).
    #[must_use]
    pub fn on_drop(
        mut self,
        handler: impl Fn(&T, &mut Window, &mut App) + 'static,
    ) -> DropTarget<T> {
        self.on_drop = Some(Rc::new(handler));
        self
    }

    /// Disabled target (never accepts, never highlights).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> DropTarget<T> {
        self.disabled = disabled;
        self
    }
}

impl<T> IntoElement for DropTarget<T>
where
    T: Clone + 'static,
{
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let child = self.child.unwrap_or_else(|| div().into_any_element());
        let session = self.session.clone();
        let hovered = session
            .as_ref()
            .and_then(|session| session.hover.get())
            .is_some_and(|key| key == self.target_key);
        let mut element = div().id(self.id.clone()).relative().child(child);
        if hovered {
            let theme = crate::theme::resolve_theme(self.theme.clone());
            element = element.bg(theme.colors.get(crate::semantic::SemanticColor::Muted));
        }
        if self.disabled {
            return element.into_any_element();
        }
        let Some(session) = session else {
            return element.into_any_element();
        };
        let accept = self.accept.clone();
        let disabled = self.disabled;
        let target_key = self.target_key.clone();
        let accept_for_move = accept.clone();
        let accept_for_drop = accept.clone();
        let on_drop_handler = self.on_drop.clone();
        let hover_session = session.clone();
        let element = element
            .can_drop(move |dragged: &dyn std::any::Any, _window, _cx| {
                if disabled {
                    return false;
                }
                match dragged.downcast_ref::<T>() {
                    Some(payload) => match &accept {
                        Some(accept) => accept(payload),
                        None => true,
                    },
                    None => false,
                }
            })
            .on_drag_move::<T>(move |event, _window, cx| {
                let payload = event.drag(cx);
                let accepted = !disabled
                    && match &accept_for_move {
                        Some(accept) => accept(payload),
                        None => true,
                    };
                let next = if accepted {
                    Some(target_key.clone())
                } else {
                    None
                };
                if hover_session.hover.get() != next {
                    hover_session.hover.set(next, cx);
                }
            })
            .on_drop::<T>(move |payload, window, cx| {
                let accepted = !disabled
                    && match &accept_for_drop {
                        Some(accept) => accept(payload),
                        None => true,
                    };
                if accepted && let Some(handler) = &on_drop_handler {
                    handler(payload, window, cx);
                }
                session.clear(cx);
            });
        element.into_any_element()
    }
}
