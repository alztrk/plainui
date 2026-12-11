//! layer (split from `overlay_layer.rs`; see the parent module docs).

use crate::overlay::{DismissConfig, DismissReason, OverlayConfig, OverlayKind};
use crate::theme::Theme;
use gpui::{
    AnyElement, App, Bounds, Display, Element, ElementId, FocusHandle, GlobalElementId,
    HitboxBehavior, InspectorElementId, IntoElement, LayoutId, MouseButton, MouseDownEvent,
    MouseUpEvent, Pixels, Position, Style, Window, point, px, size,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::api::*;
use super::content::*;
use super::drag::*;
use super::runtime::*;
use super::*;

/// The anchored overlay layer element.
pub struct AnchoredLayer {
    pub(super) trigger: AnyElement,
    pub(super) builder: OverlayContentBuilder,
    pub(super) shared: Rc<RefCell<LayerShared>>,
    pub(super) config: OverlayConfig,
    pub(super) dismiss: DismissConfig,
    pub(super) kind: OverlayKind,
    pub(super) mode: LayerMode,
    pub(super) backdrop: Option<BackdropSpec>,
    pub(super) id_hint: Option<ElementId>,
    pub(super) controlled_open: Option<bool>,
    pub(super) on_open_change: Option<OpenChangeHandler>,
    pub(super) trigger_mode: TriggerMode,
    pub(super) trigger_focus: Option<FocusHandle>,
    pub(super) focus_handles: Vec<FocusHandle>,
    pub(super) trap: crate::focus::FocusTrapConfig,
    pub(super) modal: bool,
    pub(super) initial_open: bool,
    pub(super) auto_close: Option<Duration>,
    pub(super) pause_on_hover: bool,
    pub(super) exit_duration: Duration,
    pub(super) theme: Option<Theme>,
    pub(super) stack_name: String,
    pub(super) menu_focus: Option<FocusHandle>,
    pub(super) deferred: Option<AnyElement>,
    pub(super) drag: Option<DragSpec>,
    pub(super) direction: crate::text_engine::ParagraphDirection,
}

impl AnchoredLayer {
    /// Build a layer (used by overlay components in this crate).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        trigger: AnyElement,
        builder: OverlayContentBuilder,
        config: OverlayConfig,
        dismiss: DismissConfig,
        kind: OverlayKind,
        mode: LayerMode,
    ) -> AnchoredLayer {
        AnchoredLayer {
            trigger,
            builder,
            shared: Rc::new(RefCell::new(LayerShared::default())),
            config,
            dismiss,
            kind,
            mode,
            backdrop: None,
            id_hint: None,
            controlled_open: None,
            on_open_change: None,
            trigger_mode: TriggerMode::Click,
            trigger_focus: None,
            focus_handles: Vec::new(),
            trap: crate::focus::FocusTrapConfig::new(),
            modal: false,
            initial_open: false,
            auto_close: None,
            pause_on_hover: false,
            exit_duration: Duration::ZERO,
            theme: None,
            stack_name: String::new(),
            menu_focus: None,
            deferred: None,
            drag: None,
            direction: crate::text_engine::ParagraphDirection::Auto,
        }
    }

    /// Edge-panel drag-to-dismiss / resize spec (drawers only;
    /// ignored for other layer modes).
    pub(crate) fn drag(mut self, drag: Option<DragSpec>) -> AnchoredLayer {
        self.drag = drag;
        self
    }

    /// Requested writing direction (default `Auto`, resolving
    /// LTR — the layer has no sample text). Under a resolved
    /// RTL direction anchored Top/Bottom `Start`/`End`
    /// placements mirror horizontally (see
    /// [`mirror_placement`]) and toast-corner `Start`/`End`
    /// positions swap sides; physical `Edge` sides and
    /// Left/Right placements are unchanged.
    pub(crate) fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> AnchoredLayer {
        self.direction = direction;
        self
    }

    pub(crate) fn backdrop(mut self, backdrop: Option<BackdropSpec>) -> AnchoredLayer {
        self.backdrop = backdrop;
        self
    }

    pub(crate) fn id_hint(mut self, id: Option<ElementId>) -> AnchoredLayer {
        self.id_hint = id;
        self
    }

    pub(crate) fn controlled(
        mut self,
        open: Option<bool>,
        on_open_change: Option<OpenChangeHandler>,
    ) -> AnchoredLayer {
        self.controlled_open = open;
        self.on_open_change = on_open_change;
        self
    }

    pub(crate) fn trigger_mode(mut self, mode: TriggerMode) -> AnchoredLayer {
        self.trigger_mode = mode;
        self
    }

    pub(crate) fn trigger_focus(mut self, handle: Option<FocusHandle>) -> AnchoredLayer {
        self.trigger_focus = handle;
        self
    }

    pub(crate) fn focus_handles(mut self, handles: Vec<FocusHandle>) -> AnchoredLayer {
        self.focus_handles = handles;
        self
    }

    pub(crate) fn trap(mut self, trap: crate::focus::FocusTrapConfig) -> AnchoredLayer {
        self.trap = trap;
        self
    }

    pub(crate) fn modal(mut self, modal: bool) -> AnchoredLayer {
        self.modal = modal;
        self
    }

    pub(crate) fn initial_open(mut self, open: bool) -> AnchoredLayer {
        self.initial_open = open;
        self
    }

    pub(crate) fn auto_close(mut self, auto_close: Option<Duration>) -> AnchoredLayer {
        self.auto_close = auto_close;
        self
    }

    pub(crate) fn pause_on_hover(mut self, value: bool) -> AnchoredLayer {
        self.pause_on_hover = value;
        self
    }

    pub(crate) fn exit_duration(mut self, duration: Duration) -> AnchoredLayer {
        self.exit_duration = duration;
        self
    }

    pub(crate) fn theme(mut self, theme: Option<Theme>) -> AnchoredLayer {
        self.theme = theme;
        self
    }

    pub(crate) fn stack_name(mut self, name: impl Into<String>) -> AnchoredLayer {
        self.stack_name = name.into();
        self
    }

    fn actions_for(&self, gid: Option<&GlobalElementId>, window: &Window) -> LayerActions {
        LayerActions {
            gid: gid.cloned().unwrap_or_default(),
            window_id: window.window_handle().window_id(),
            controlled: self.controlled_open,
            on_open_change: self.on_open_change.clone(),
            valid: gid.is_some(),
        }
    }

    fn priority(&self) -> usize {
        match self.kind {
            OverlayKind::Tooltip => 2,
            OverlayKind::Anchored | OverlayKind::HoverCard => 3,
            OverlayKind::Menu => 4,
            OverlayKind::Drawer => 5,
            OverlayKind::ModalDialog | OverlayKind::AlertDialog => 6,
            OverlayKind::Notification => 7,
        }
    }
}

pub struct LayerLayoutState {
    pub trigger_layout: LayoutId,
    pub content_layout: bool,
}

impl Element for AnchoredLayer {
    type RequestLayoutState = LayerLayoutState;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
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
    ) -> (LayoutId, LayerLayoutState) {
        crate::lifecycle::touch_frame(window);
        let trigger_layout = self.trigger.request_layout(window, cx);
        let (rt_open, menu_index, submenu_index, closing_opacity, drag_offset_now, resize_now) =
            match id {
                Some(gid) => window.with_element_state::<
                    OverlayRuntime,
                    (bool, usize, Option<usize>, f32, f32, Option<f32>),
                >(gid, |state, _window| {
                    let state = state.unwrap_or_default();
                    // Uninitialized state adopts `initial_open` in
                    // prepaint; mirror that here so initially-open
                    // layers (toasts, submenus) lay out their content
                    // on the very first frame instead of depending on
                    // a follow-up frame that may never be scheduled.
                    let open = if state.initialized {
                        state.open
                    } else {
                        self.initial_open
                    };
                    let opacity = match (state.closing_since, self.exit_duration) {
                        (Some(since), exit) if !exit.is_zero() => {
                            1.0 - (since.elapsed().as_secs_f32() / exit.as_secs_f32())
                                .clamp(0.0, 1.0)
                        }
                        _ => 1.0,
                    };
                    (
                        (
                            open,
                            state.menu_index,
                            state.submenu_index,
                            opacity,
                            state.drag_offset,
                            state.resize_size,
                        ),
                        state,
                    )
                }),
                None => (self.initial_open, 0, None, 1.0, 0.0, None),
            };
        let effective_open = self.controlled_open.unwrap_or(rt_open);
        let shared = self.shared.borrow();
        let hover_active = self.trigger_mode == TriggerMode::Hover
            && (shared
                .anchor_bounds
                .is_some_and(|bounds| bounds.contains(&window.mouse_position()))
                || shared
                    .content_bounds
                    .is_some_and(|bounds| bounds.contains(&window.mouse_position()))
                || self
                    .trigger_focus
                    .as_ref()
                    .is_some_and(|handle| handle.is_focused(window)));
        let prev_visible = shared.visible;
        drop(shared);
        let focus_active = self.trigger_mode == TriggerMode::Focus
            && self
                .trigger_focus
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window));
        let may_show = effective_open || prev_visible || hover_active || focus_active;
        let content_layout = if may_show {
            if matches!(self.kind, OverlayKind::Menu) && self.menu_focus.is_none() {
                self.menu_focus = Some(cx.focus_handle());
            }
            let actions = self.actions_for(id, window);
            let ctx = LayerContext {
                theme: crate::theme::resolve_theme(self.theme.clone()),
                actions,
                open: effective_open,
                menu_index,
                submenu_index,
                opacity: closing_opacity,
                focus_handle: self.menu_focus.clone(),
                drag_offset: drag_offset_now,
                resize_size: resize_now,
            };
            let content = (self.builder)(&ctx);
            let mut deferred = gpui::deferred(OverlayContent {
                content,
                shared: self.shared.clone(),
                config: self.config,
                mode: self.mode,
                backdrop: self.backdrop,
                modal: self.modal,
                drag_offset: drag_offset_now,
                resize_size: resize_now,
                direction: self.direction,
            })
            .with_priority(self.priority())
            .into_any_element();
            let layout = deferred.request_layout(window, cx);
            self.deferred = Some(deferred);
            Some(layout)
        } else {
            self.deferred = None;
            None
        };
        let style = Style {
            position: Position::Relative,
            display: Display::Flex,
            ..Style::default()
        };
        let mut child_layouts = vec![trigger_layout];
        if let Some(content_layout) = content_layout {
            child_layouts.push(content_layout);
        }
        let layout_id = window.request_layout(style, child_layouts, cx);
        (
            layout_id,
            LayerLayoutState {
                trigger_layout,
                content_layout: content_layout.is_some(),
            },
        )
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut LayerLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) {
        crate::lifecycle::touch_frame(window);
        let trigger_bounds = window.layout_bounds(request_layout.trigger_layout);
        let current = window.current_transform();
        let forward = crate::rendering::Transform2D {
            a: current.rotation_scale[0][0],
            c: current.rotation_scale[0][1],
            b: current.rotation_scale[1][0],
            d: current.rotation_scale[1][1],
            e: current.translation[0],
            f: current.translation[1],
        };
        let screen_anchor = if forward.is_identity() {
            trigger_bounds
        } else {
            crate::effects::transformed_bounds(trigger_bounds, forward)
        };
        let config = self.config;
        let dismiss = self.dismiss;
        let controlled = self.controlled_open;
        let modal = self.modal;
        let kind = self.kind;
        let trigger_mode = self.trigger_mode;
        let auto_close = self.auto_close;
        let pause_on_hover = self.pause_on_hover;
        let exit_duration = self.exit_duration;
        let trap = self.trap;
        let initial_open = self.initial_open;
        let focus_handles = self.focus_handles.clone();
        let stack_name = self.stack_name.clone();
        let menu_focus = self.menu_focus.clone();
        let trigger_focus = self.trigger_focus.clone();
        let window_id = window.window_handle().window_id();
        let mouse = window.mouse_position();
        let viewport = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
        let shared_anchor = self.shared.borrow().anchor_bounds;
        let shared_content = self.shared.borrow().content_bounds;
        let outcome = match id {
            Some(gid) => {
                let gid_owned = gid.clone();
                window.with_element_state::<OverlayRuntime, AdvanceOutcome>(
                    &gid_owned,
                    |state, window| {
                        let mut state = state.unwrap_or_default();
                        if !state.initialized {
                            state.initialized = true;
                            state.open = initial_open;
                            state.was_open = initial_open;
                        }
                        if trigger_mode == TriggerMode::ContextMenu {
                            if let Some(point) = state.anchor_point {
                                // anchor rect overridden below
                                let _ = point;
                            }
                        }
                        let trigger_hovered = state
                            .hitbox
                            .as_ref()
                            .is_some_and(|hitbox| hitbox.is_hovered(window))
                            || screen_anchor.contains(&mouse);
                        let content_hovered =
                            shared_content.is_some_and(|bounds| bounds.contains(&mouse));
                        let mut needs_frame = false;
                        // Safe triangle: while the pointer travels
                        // from the last trigger/content position
                        // toward the content, crossing the gap
                        // between them must not start the hide timer.
                        let in_safe_triangle = match (state.hover_anchor, shared_content) {
                            (Some(_apex), Some(_content)) if content_hovered => false,
                            (Some(apex), Some(content)) => {
                                let corners = [
                                    point(content.origin.x, content.origin.y),
                                    point(content.right(), content.origin.y),
                                    point(content.origin.x, content.bottom()),
                                    point(content.right(), content.bottom()),
                                ];
                                // The two content corners nearest the
                                // apex form the base of the safe region.
                                let mut sorted = corners;
                                sorted.sort_by(|a, b| {
                                    let da = (f32::from(a.x - apex.x)).powi(2)
                                        + (f32::from(a.y - apex.y)).powi(2);
                                    let db = (f32::from(b.x - apex.x)).powi(2)
                                        + (f32::from(b.y - apex.y)).powi(2);
                                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                                });
                                point_in_triangle(mouse, apex, sorted[0], sorted[1])
                            }
                            _ => false,
                        };
                        if trigger_hovered || content_hovered {
                            state.hover_anchor = Some(mouse);
                        }
                        state.last_mouse = Some(mouse);
                        state.last_advance = Some(Instant::now());
                        let mut requested = controlled.unwrap_or(state.open);
                        if trigger_mode == TriggerMode::Hover {
                            let focused = trigger_focus
                                .as_ref()
                                .is_some_and(|handle| handle.is_focused(window));
                            let active =
                                trigger_hovered || content_hovered || focused || in_safe_triangle;
                            if active {
                                // Show delay (hover intent): the
                                // pointer must dwell before opening.
                                // Cancellation is implicit: leaving
                                // clears `pending_show_since` below.
                                if config.hover_delay.is_zero() {
                                    state.pending_show_since = None;
                                    requested = true;
                                } else {
                                    match state.pending_show_since {
                                        None => {
                                            state.pending_show_since = Some(Instant::now());
                                            requested = state.was_open;
                                            needs_frame = true;
                                        }
                                        Some(since) if since.elapsed() >= config.hover_delay => {
                                            state.pending_show_since = None;
                                            requested = true;
                                        }
                                        Some(_) => {
                                            requested = state.was_open;
                                            needs_frame = true;
                                        }
                                    }
                                }
                            } else {
                                state.pending_show_since = None;
                                requested = false;
                            }
                        } else if trigger_mode == TriggerMode::Focus {
                            requested = trigger_focus
                                .as_ref()
                                .is_some_and(|handle| handle.is_focused(window));
                        }
                        // Submenu hover-intent timers (menus).
                        if let Some((index, deadline)) = state.pending_submenu {
                            if Instant::now() >= deadline {
                                state.submenu_index = Some(index);
                                state.pending_submenu = None;
                                state.submenu_close_at = None;
                            } else {
                                needs_frame = true;
                            }
                        }
                        if let Some(deadline) = state.submenu_close_at {
                            if Instant::now() >= deadline {
                                state.submenu_index = None;
                                state.submenu_close_at = None;
                                state.pending_submenu = None;
                            } else {
                                needs_frame = true;
                            }
                        }
                        // Scroll behaviour: close on anchor movement.
                        let mut notify: Option<(bool, DismissReason)> = None;
                        if let Some(prev) = shared_anchor {
                            let moved = (prev.origin.x - screen_anchor.origin.x).abs() > px(0.5)
                                || (prev.origin.y - screen_anchor.origin.y).abs() > px(0.5);
                            if moved
                                && requested
                                && dismiss.on_scroll == crate::overlay::ScrollBehavior::Close
                            {
                                requested = false;
                                if controlled.is_none() {
                                    state.open = false;
                                }
                                notify = Some((false, DismissReason::Scroll));
                            }
                        }
                        // Auto-close timeout (with hover pause).
                        if requested {
                            if pause_on_hover && trigger_hovered {
                                if let Some(deadline) = state.auto_deadline.take() {
                                    state.paused_remaining =
                                        Some(deadline.saturating_duration_since(Instant::now()));
                                }
                            } else if let Some(deadline) = state.auto_deadline {
                                if Instant::now() >= deadline {
                                    requested = false;
                                    state.auto_deadline = None;
                                    state.paused_remaining = None;
                                    if controlled.is_none() {
                                        state.open = false;
                                    }
                                    notify = Some((false, DismissReason::Timeout));
                                }
                            }
                            if pause_on_hover
                                && !trigger_hovered
                                && state.auto_deadline.is_none()
                                && let Some(remaining) = state.paused_remaining.take()
                            {
                                state.auto_deadline = Some(Instant::now() + remaining);
                            }
                        }
                        // Hover hide delay grace.
                        if trigger_mode == TriggerMode::Hover && !requested && state.was_open {
                            match state.pending_hide_since {
                                None => {
                                    state.pending_hide_since = Some(Instant::now());
                                    requested = true;
                                    needs_frame = true;
                                }
                                Some(since) => {
                                    if since.elapsed() >= config.hide_delay {
                                        state.pending_hide_since = None;
                                        // fall through: requested stays false
                                    } else {
                                        requested = true;
                                        needs_frame = true;
                                    }
                                }
                            }
                        } else if requested {
                            state.pending_hide_since = None;
                        }
                        // Exit transition still animating: keep
                        // frames coming until it settles.
                        if state.closing_since.is_some() {
                            needs_frame = true;
                        }
                        let just_opened = requested && !state.was_open;
                        let just_closed = !requested && state.was_open;
                        if just_opened {
                            state.opened_at = Some(Instant::now());
                            state.closing_since = None;
                            if let Some(duration) = auto_close {
                                state.auto_deadline = Some(Instant::now() + duration);
                            }
                            crate::overlay::stack_push(window_id, gid_owned.to_vec(), kind);
                            if modal || trap.enabled {
                                crate::focus::push_scope(
                                    window,
                                    stack_name.clone(),
                                    focus_handles.clone(),
                                );
                                state.scope_pushed = true;
                                if !focus_handles.is_empty() {
                                    crate::focus::focus_index(window, trap.initial_index);
                                }
                            }
                            if matches!(kind, OverlayKind::Menu) {
                                if let Some(handle) = &menu_focus {
                                    handle.focus(window);
                                }
                            }
                        }
                        if requested {
                            // Reopening during the exit transition
                            // cancels it (just_opened does not fire
                            // while `was_open` is still set).
                            state.closing_since = None;
                        }
                        if just_closed {
                            // Only stamp the exit start on the first
                            // closed frame: `was_open` stays set for
                            // the whole exit, so re-stamping every
                            // frame would keep `closing` (and thus
                            // `visible`) true forever.
                            if state.closing_since.is_none() {
                                state.closing_since = Some(Instant::now());
                            }
                            if controlled.is_none() {
                                state.open = false;
                            }
                        }
                        let closing = state
                            .closing_since
                            .is_some_and(|since| since.elapsed() < exit_duration);
                        let visible = requested || closing;
                        let opacity = match (state.closing_since, exit_duration) {
                            (Some(since), exit) if !exit.is_zero() => {
                                1.0 - (since.elapsed().as_secs_f32() / exit.as_secs_f32())
                                    .clamp(0.0, 1.0)
                            }
                            _ => 1.0,
                        };
                        if !visible && state.closing_since.is_some() {
                            state.closing_since = None;
                            state.was_open = false;
                            state.auto_deadline = None;
                            state.paused_remaining = None;
                            crate::overlay::stack_pop(window_id, &gid_owned[..]);
                            if state.scope_pushed {
                                state.scope_pushed = false;
                                let previous = crate::focus::pop_scope(window);
                                if trap.restore_on_close
                                    && crate::config::current().focus.restore_on_close
                                    && let Some(handle) = previous
                                {
                                    handle.focus(window);
                                }
                            }
                        }
                        if visible {
                            crate::overlay::stack_touch(window_id, &gid_owned[..]);
                            state.was_open = true;
                        }
                        let anchor_bounds = match state.anchor_point {
                            Some(p) if trigger_mode == TriggerMode::ContextMenu => {
                                Bounds::new(p, size(px(1.0), px(1.0)))
                            }
                            _ => screen_anchor,
                        };
                        (
                            AdvanceOutcome {
                                visible,
                                opacity,
                                notify,
                                anchor_bounds: Some(anchor_bounds),
                                drag_offset: state.drag_offset,
                                resize_size: state.resize_size,
                                needs_frame,
                            },
                            state,
                        )
                    },
                )
            }
            None => AdvanceOutcome {
                visible: controlled.unwrap_or(initial_open),
                opacity: 1.0,
                notify: None,
                anchor_bounds: Some(screen_anchor),
                drag_offset: 0.0,
                resize_size: None,
                needs_frame: false,
            },
        };
        let _ = outcome.opacity;
        if let Some((open, reason)) = outcome.notify {
            if let Some(handler) = &self.on_open_change {
                handler(open, reason, window, cx);
            }
        }
        {
            let mut shared = self.shared.borrow_mut();
            let anchor_visible = outcome.anchor_bounds.is_some_and(|anchor| {
                anchor.right() > viewport.origin.x
                    && anchor.left() < viewport.right()
                    && anchor.bottom() > viewport.origin.y
                    && anchor.top() < viewport.bottom()
            });
            shared.anchor_bounds = outcome.anchor_bounds;
            shared.visible = outcome.visible
                && (dismiss.on_scroll != crate::overlay::ScrollBehavior::HideWhenAnchorLeaves
                    || anchor_visible);
            shared.drag_offset = outcome.drag_offset;
            shared.resize_size = outcome.resize_size;
            shared.generation = crate::lifecycle::current_generation();
        }
        if outcome.needs_frame {
            crate::motion::request_frame_coalesced(window);
        }
        if self.deferred.is_some() && request_layout.content_layout {
            if let Some(deferred) = self.deferred.as_mut() {
                deferred.prepaint(window, cx);
            }
        }
        self.trigger.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut LayerLayoutState,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.trigger.paint(window, cx);
        let Some(gid) = id else { return };
        // Trigger hitbox for next-frame hover/toggle detection.
        // Use the trigger's own bounds, not the layer's: the layer
        // box stretches to the parent's full width, which would
        // make toggle/outside-click checks fire across the row.
        let trigger_bounds = window.layout_bounds(request_layout.trigger_layout);
        let hitbox = window.insert_hitbox(trigger_bounds, HitboxBehavior::Normal);
        {
            let gid_owned = gid.clone();
            let hitbox_clone = hitbox.clone();
            window.with_element_state::<OverlayRuntime, ()>(&gid_owned, |state, _window| {
                let mut state = state.unwrap_or_default();
                state.hitbox = Some(hitbox_clone);
                ((), state)
            });
        }
        let actions = self.actions_for(Some(gid), window);
        let shared = self.shared.clone();
        let dismiss = self.dismiss;
        let trigger_mode = self.trigger_mode;
        let modal = self.modal;
        let trap = self.trap;
        let window_id = window.window_handle().window_id();
        let path: Vec<ElementId> = gid.to_vec();
        // Outside-click dismissal (capture, before target handlers).
        {
            let actions = actions.clone();
            let shared = shared.clone();
            let path = path.clone();
            let hitbox = hitbox.clone();
            window.on_mouse_event(move |_event: &MouseDownEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Capture {
                    return;
                }
                if trigger_mode == TriggerMode::ContextMenu {
                    return;
                }
                let visible = shared.borrow().visible;
                if !visible || !dismiss.on_outside_click {
                    return;
                }
                if !crate::overlay::stack_is_top(window_id, &path) {
                    return;
                }
                let pos = window.mouse_position();
                let in_content = shared
                    .borrow()
                    .content_bounds
                    .is_some_and(|bounds| bounds.contains(&pos));
                if !in_content && !hitbox.is_hovered(window) {
                    actions.close(window, cx, DismissReason::OutsideClick);
                    if !dismiss.propagate_outside_click {
                        cx.stop_propagation();
                    }
                }
            });
        }
        // Trigger toggle (click) / context-menu open (right-down).
        {
            let actions = actions.clone();
            let hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                // Window mouse listeners run in BOTH capture and
                // bubble loops; acting in both phases would toggle
                // twice (open then immediately closed) per click.
                if phase != gpui::DispatchPhase::Bubble {
                    return;
                }
                if trigger_mode == TriggerMode::Click
                    && event.button == MouseButton::Left
                    && hitbox.is_hovered(window)
                {
                    actions.toggle(window, cx, DismissReason::TriggerToggle);
                }
            });
        }
        if trigger_mode == TriggerMode::ContextMenu {
            let actions = actions.clone();
            let hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, _phase, window, cx| {
                if event.button == MouseButton::Right && hitbox.is_hovered(window) {
                    actions.set_anchor_point(window, cx, window.mouse_position());
                    cx.stop_propagation();
                }
            });
        }
        // Context-menu keyboard open (Shift+F10 / Menu key while
        // the trigger holds focus).
        if trigger_mode == TriggerMode::ContextMenu {
            let actions = actions.clone();
            let hitbox = hitbox.clone();
            let trigger_focus = self.trigger_focus.clone();
            window.on_key_event(move |event: &gpui::KeyDownEvent, _phase, window, cx| {
                let is_menu_key = (event.keystroke.key == "f10" && event.keystroke.modifiers.shift)
                    || event.keystroke.key == "menu";
                if !is_menu_key {
                    return;
                }
                let focused = trigger_focus
                    .as_ref()
                    .is_some_and(|handle| handle.is_focused(window));
                if !focused {
                    return;
                }
                let origin = hitbox.bounds.origin;
                actions.set_anchor_point(window, cx, point(origin.x + px(8.0), origin.y + px(8.0)));
                cx.stop_propagation();
            });
        }
        // Edge-panel drag-to-dismiss / resize. Pointer capture is
        // owned through the shared Pointer Capture Engine: moves
        // outside the window, capture loss and Escape all clean up
        // drag state instead of leaving it stuck.
        let capture_owner = format!("overlay-drag:{path:?}");
        if let Some(spec) = self.drag {
            let shared_drag = shared.clone();
            let gid_down = gid.clone();
            let owner_down = capture_owner.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _cx| {
                if phase != gpui::DispatchPhase::Bubble {
                    return;
                }
                if event.button != MouseButton::Left {
                    return;
                }
                let pos = window.mouse_position();
                let Some(content) = shared_drag.borrow().content_bounds else {
                    return;
                };
                if !content.contains(&pos) {
                    return;
                }
                let resizing = spec.resizable && near_inner_edge(spec.edge, content, pos);
                let lost_gid = gid_down.clone();
                let lost_owner = owner_down.clone();
                let acquired = crate::pointer_capture::acquire(
                    window,
                    owner_down.clone(),
                    move |window, _cx| {
                        let _ = &lost_owner;
                        window.with_element_state::<OverlayRuntime, ()>(
                            &lost_gid,
                            |state, _window| {
                                let mut state = state.unwrap_or_default();
                                state.drag_active = false;
                                state.resizing = false;
                                state.drag_offset = 0.0;
                                state.drag_start = None;
                                state.drag_last = None;
                                state.resize_start = None;
                                ((), state)
                            },
                        );
                        crate::motion::request_frame_coalesced(window);
                    },
                );
                if !acquired {
                    return;
                }
                let now = Instant::now();
                window.with_element_state::<OverlayRuntime, ()>(&gid_down, |state, _window| {
                    let mut state = state.unwrap_or_default();
                    if resizing {
                        state.resizing = true;
                        state.resize_start = Some(pos);
                        state.resize_base = state
                            .resize_size
                            .unwrap_or_else(|| edge_thickness(spec.edge, content));
                        state.drag_active = false;
                    } else {
                        state.drag_active = true;
                        state.drag_start = Some(pos);
                        state.drag_last = Some((pos, now));
                        state.drag_velocity = 0.0;
                        state.drag_offset = 0.0;
                    }
                    ((), state)
                });
                crate::motion::request_frame_coalesced(window);
            });
            let shared_move = shared.clone();
            let gid_move = gid.clone();
            window.on_mouse_event(move |_event: &gpui::MouseMoveEvent, phase, window, _cx| {
                if phase != gpui::DispatchPhase::Bubble {
                    return;
                }
                let pos = window.mouse_position();
                let viewport = window.viewport_size();
                let max_thickness = match spec.edge {
                    EdgeSide::Left | EdgeSide::Right => f32::from(viewport.width),
                    EdgeSide::Top | EdgeSide::Bottom => f32::from(viewport.height),
                };
                let mut active = false;
                window.with_element_state::<OverlayRuntime, ()>(&gid_move, |state, _window| {
                    let mut state = state.unwrap_or_default();
                    if state.resizing {
                        active = true;
                        if let Some(start) = state.resize_start {
                            let min = spec.min_size.unwrap_or(80.0);
                            let max = spec.max_size.unwrap_or(max_thickness).min(max_thickness);
                            state.resize_size = Some(
                                (state.resize_base + resize_delta(spec.edge, start, pos))
                                    .clamp(min, max.max(min)),
                            );
                        }
                    } else if state.drag_active {
                        active = true;
                        if let Some(start) = state.drag_start {
                            let outward = drag_outward(spec.edge, start, pos);
                            let now = Instant::now();
                            if let Some((last_pos, last_at)) = state.drag_last {
                                let elapsed_ms = now.duration_since(last_at).as_secs_f32() * 1000.0;
                                if elapsed_ms > 0.0 {
                                    let last_outward = drag_outward(spec.edge, start, last_pos);
                                    let velocity = (outward - last_outward) / elapsed_ms;
                                    state.drag_velocity =
                                        state.drag_velocity * 0.6 + velocity * 0.4;
                                }
                            }
                            state.drag_last = Some((pos, now));
                            state.drag_offset = outward;
                        }
                    }
                    ((), state)
                });
                let _ = &shared_move;
                if active {
                    crate::motion::request_frame_coalesced(window);
                }
            });
            let actions_up = actions.clone();
            let gid_up = gid.clone();
            let owner_up = capture_owner.clone();
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Bubble {
                    return;
                }
                if event.button != MouseButton::Left {
                    return;
                }
                crate::pointer_capture::release(window, &owner_up);
                let mut dismiss = false;
                let mut was_active = false;
                window.with_element_state::<OverlayRuntime, ()>(&gid_up, |state, _window| {
                    let mut state = state.unwrap_or_default();
                    if state.resizing {
                        was_active = true;
                        state.resizing = false;
                        state.resize_start = None;
                        // Snap to the nearest snap point within reach.
                        if let Some(current) = state.resize_size {
                            if let Some((_, nearest)) = spec
                                .snap_points
                                .iter()
                                .map(|&point| ((point - current).abs(), point))
                                .min_by(|a, b| {
                                    a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal)
                                })
                                .filter(|(distance, _)| *distance <= 16.0)
                            {
                                state.resize_size = Some(nearest);
                            }
                        }
                    } else if state.drag_active {
                        was_active = true;
                        state.drag_active = false;
                        state.drag_start = None;
                        state.drag_last = None;
                        dismiss = state.drag_offset >= spec.threshold_px
                            || (state.drag_velocity >= spec.velocity_px_per_ms
                                && state.drag_offset >= 16.0);
                        if !dismiss {
                            state.drag_offset = 0.0;
                        }
                        state.drag_velocity = 0.0;
                    }
                    ((), state)
                });
                if dismiss {
                    actions_up.close(window, cx, DismissReason::Swipe);
                } else if was_active {
                    crate::motion::request_frame_coalesced(window);
                }
            });
        }
        // Escape + focus-trap tab cycling (capture).
        {
            let actions = actions.clone();
            let shared = shared.clone();
            let path = path.clone();
            let drag_gid = gid.clone();
            let drag_owner = capture_owner.clone();
            window.on_key_event(move |event: &gpui::KeyDownEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Capture {
                    return;
                }
                let visible = shared.borrow().visible;
                if !visible || !crate::overlay::stack_is_top(window_id, &path) {
                    return;
                }
                // Escape during an active edge-panel drag/resize
                // cancels the drag (releasing capture) instead of
                // dismissing the panel.
                if event.keystroke.key == "escape"
                    && crate::pointer_capture::is_owner(window, &drag_owner)
                {
                    window.with_element_state::<OverlayRuntime, ()>(&drag_gid, |state, _window| {
                        let mut state = state.unwrap_or_default();
                        state.drag_active = false;
                        state.resizing = false;
                        state.drag_offset = 0.0;
                        state.drag_start = None;
                        state.drag_last = None;
                        state.resize_start = None;
                        ((), state)
                    });
                    crate::pointer_capture::release(window, &drag_owner);
                    crate::motion::request_frame_coalesced(window);
                    cx.stop_propagation();
                    return;
                }
                if event.keystroke.key == "escape" && dismiss.on_escape {
                    actions.close(window, cx, DismissReason::Escape);
                    cx.stop_propagation();
                    return;
                }
                if modal && trap.enabled && event.keystroke.key == "tab" {
                    crate::focus::cycle(window, !event.keystroke.modifiers.shift);
                    cx.stop_propagation();
                }
            });
        }
    }
}

impl IntoElement for AnchoredLayer {
    type Element = AnchoredLayer;

    fn into_element(self) -> AnchoredLayer {
        self
    }
}
