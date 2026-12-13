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
use std::sync::atomic::Ordering;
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
    runtime: Rc<RefCell<OverlayRuntime>>,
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
    pub(super) priority_override: Option<usize>,
    pub(super) shadow_margin: Option<f32>,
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
            runtime: Rc::default(),
            shared: Rc::default(),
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
            priority_override: None,
            shadow_margin: None,
        }
    }

    /// Deferred-paint priority override (above the kind map;
    /// e.g. the command palette ranks above dialogs).
    pub(crate) fn priority_override(mut self, priority: usize) -> AnchoredLayer {
        self.priority_override = Some(priority);
        self
    }

    /// Paint-mask margin (logical px) reserved around the
    /// content frame so surface shadows are not clipped at the
    /// frame edge. Defaults derive from the kind's shadow level.
    pub(crate) fn shadow_margin_px(mut self, margin: f32) -> AnchoredLayer {
        self.shadow_margin = Some(margin);
        self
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
            runtime: self.runtime.clone(),
            window_id: window.window_handle().window_id(),
            controlled: self.controlled_open,
            on_open_change: self.on_open_change.clone(),
            valid: gid.is_some(),
        }
    }

    fn priority(&self) -> usize {
        if let Some(priority) = self.priority_override {
            return priority;
        }
        match self.kind {
            // Tooltips must paint above the surface hosting
            // their trigger (dialog/menu/popover), so they are
            // topmost.
            OverlayKind::Tooltip => 9,
            OverlayKind::Anchored | OverlayKind::HoverCard => 3,
            OverlayKind::Menu => 4,
            OverlayKind::Drawer => 5,
            OverlayKind::ModalDialog | OverlayKind::AlertDialog => 6,
            OverlayKind::Notification => 7,
        }
    }

    /// Shadow reservation around the frame (blur + offset +
    /// spread of the kind's shadow level, rounded up): menus/
    /// popovers Lg, dialogs/drawers Xl, toasts TwoXl.
    fn shadow_margin(&self) -> f32 {
        if let Some(margin) = self.shadow_margin {
            return margin;
        }
        match self.kind {
            OverlayKind::Tooltip => 20.0,
            OverlayKind::Anchored | OverlayKind::HoverCard | OverlayKind::Menu => 40.0,
            OverlayKind::Drawer | OverlayKind::ModalDialog | OverlayKind::AlertDialog => 64.0,
            OverlayKind::Notification => 104.0,
        }
    }
}

pub struct LayerLayoutState {
    pub trigger_layout: LayoutId,
    pub content_layout: bool,
}

impl Element for AnchoredLayer {
    type RequestLayoutState = LayerLayoutState;
    type PrepaintState = gpui::Hitbox;

    fn id(&self) -> Option<ElementId> {
        self.id_hint.clone()
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    #[allow(clippy::too_many_lines)] // measure + placement in one pass
    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, LayerLayoutState) {
        crate::lifecycle::touch_frame(window);
        let trigger_layout = self.trigger.request_layout(window, cx);
        // GPUI element state is only available during draw. Event handlers
        // keep the same runtime without re-entering the layout API.
        if let Some(gid) = id {
            self.runtime = window.with_element_state(
                gid,
                |previous: Option<Rc<RefCell<OverlayRuntime>>>, _| {
                    let runtime = previous.unwrap_or_else(|| self.runtime.clone());
                    (runtime.clone(), runtime)
                },
            );
        }
        let (
            rt_open,
            menu_index,
            submenu_index,
            closing_opacity,
            drag_offset_now,
            resize_now,
            scroll_handle_now,
        ) = {
            let state = self.runtime.borrow();
            self.shared = state.shared.clone();
            if self.kind == OverlayKind::Menu {
                self.menu_focus = state.menu_focus.clone();
            }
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
                    1.0 - (since.elapsed().as_secs_f32() / exit.as_secs_f32()).clamp(0.0, 1.0)
                }
                _ => 1.0,
            };
            (
                open,
                state.menu_index,
                state.submenu_index,
                opacity,
                state.drag_offset,
                state.resize_size,
                state.scroll_handle.clone(),
            )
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
            if self.menu_focus.is_none() {
                self.menu_focus = Some(cx.focus_handle());
            }
            let actions = self.actions_for(id, window);
            let ctx = LayerContext {
                trigger_width: match self.trigger_mode {
                    TriggerMode::Click | TriggerMode::Focus | TriggerMode::Programmatic => {
                        self.shared.borrow().anchor_bounds.map(|b| b.size.width)
                    }
                    _ => None,
                },
                theme: crate::theme::resolve_theme(self.theme.clone()),
                actions,
                open: effective_open,
                menu_index,
                submenu_index,
                opacity: closing_opacity,
                focus_handle: self.menu_focus.clone(),
                drag_offset: drag_offset_now,
                resize_size: resize_now,
                viewport: window.viewport_size(),
                scroll_handle: scroll_handle_now,
            };
            let toast_gap = ctx.theme.tokens.spacing(2.0);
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
                opacity: closing_opacity,
                shadow_margin: px(self.shadow_margin()),
                toast_gap,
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

    #[allow(clippy::too_many_lines)] // positioning + subtree prepaint in one pass
    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut LayerLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> gpui::Hitbox {
        crate::lifecycle::touch_frame(window);
        crate::overlay::ensure_window_close_cleanup(window, cx);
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
                let mut state = self.runtime.borrow_mut();
                if !state.initialized {
                    state.initialized = true;
                    state.open = initial_open;
                    state.was_open = false;
                }
                state.menu_focus.clone_from(&menu_focus);
                let trigger_hovered = state
                    .hitbox
                    .as_ref()
                    .is_some_and(|hitbox| hitbox.is_hovered(window))
                    || screen_anchor.contains(&mouse);
                let content_hovered = shared_content.is_some_and(|bounds| bounds.contains(&mouse));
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
                    let active = trigger_hovered || content_hovered || focused || in_safe_triangle;
                    if active {
                        // Show delay (hover intent): the
                        // pointer must dwell before opening.
                        // Cancellation is implicit: leaving
                        // clears `pending_show_since` below.
                        if state.was_open || config.hover_delay.is_zero() {
                            state.pending_show_since = None;
                            requested = true;
                        } else {
                            match state.pending_show_since {
                                None => {
                                    state.pending_show_since = Some(Instant::now());
                                    requested = state.was_open;
                                }
                                Some(since) if since.elapsed() >= config.hover_delay => {
                                    state.pending_show_since = None;
                                    requested = true;
                                }
                                Some(_) => {
                                    requested = state.was_open;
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
                if let Some((index, deadline)) = state.pending_submenu
                    && Instant::now() >= deadline
                {
                    state.submenu_index = Some(index);
                    state.pending_submenu = None;
                    state.submenu_close_at = None;
                    needs_frame = true;
                }
                if let Some(deadline) = state.submenu_close_at
                    && Instant::now() >= deadline
                {
                    state.submenu_index = None;
                    state.submenu_close_at = None;
                    state.pending_submenu = None;
                    needs_frame = true;
                }
                // Scroll behaviour: close on anchor movement.
                let mut notify: Option<(bool, DismissReason)> = None;
                if let Some(prev) = shared_anchor
                    && trigger_mode != TriggerMode::ContextMenu
                {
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
                    } else if let Some(deadline) = state.auto_deadline
                        && Instant::now() >= deadline
                    {
                        requested = false;
                        state.auto_deadline = None;
                        state.paused_remaining = None;
                        if controlled.is_none() {
                            state.open = false;
                        }
                        notify = Some((false, DismissReason::Timeout));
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
                    if config.hide_delay.is_zero() {
                        state.pending_hide_since = None;
                    } else {
                        match state.pending_hide_since {
                            None => {
                                state.pending_hide_since = Some(Instant::now());
                                requested = true;
                            }
                            Some(since) => {
                                if since.elapsed() >= config.hide_delay {
                                    state.pending_hide_since = None;
                                    // fall through: requested stays false
                                } else {
                                    requested = true;
                                }
                            }
                        }
                    }
                } else if requested {
                    state.pending_hide_since = None;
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
                        if let Some(handle) = &trigger_focus
                            && handle.is_focused(window)
                        {
                            crate::focus::track(window, handle);
                        }
                        crate::focus::push_scope(window, stack_name.clone(), focus_handles.clone());
                        state.scope_pushed = true;
                        if !focus_handles.is_empty() {
                            crate::focus::focus_index(window, cx, trap.initial_index);
                        }
                    }
                    // Only menu surfaces whose builder tracks
                    // `menu_focus` on the panel (DropdownMenu /
                    // ContextMenu, stack_name "menu") should steal
                    // focus. Select-family layers keep focus on their
                    // trigger, whose key handler owns navigation;
                    // focusing the dangling menu handle deadened
                    // Enter/Escape/arrows after open.
                    if matches!(kind, OverlayKind::Menu) && stack_name == "menu" {
                        if let Some(handle) = &menu_focus {
                            handle.focus(window, cx);
                        }
                    } else if (modal || trap.enabled) && focus_handles.is_empty() {
                        // Modal surfaces without explicit focus
                        // handles (Dialog/Drawer/Sheet) focus their
                        // container handle so key dispatch reaches
                        // this layer (Escape/tab handling lives on
                        // the window capture path through it).
                        if let Some(handle) = &menu_focus {
                            handle.focus(window, cx);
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
                        state.submenu_index = None;
                        state.pending_submenu = None;
                        state.submenu_close_at = None;
                        if !exit_duration.is_zero() {
                            needs_frame = true;
                        }
                    }
                    if controlled.is_none() {
                        state.open = false;
                    }
                }
                let closing = !exit_duration.is_zero()
                    && state
                        .closing_since
                        .is_some_and(|since| since.elapsed() < exit_duration);
                if closing {
                    needs_frame = true;
                }
                let visible = requested || closing;
                let opacity = match (state.closing_since, exit_duration) {
                    (Some(since), exit) if !exit.is_zero() => {
                        1.0 - (since.elapsed().as_secs_f32() / exit.as_secs_f32()).clamp(0.0, 1.0)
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
                        let previous =
                            crate::focus::pop_scope(window).or_else(|| trigger_focus.clone());
                        if trap.restore_on_close
                            && crate::config::current().focus.restore_on_close
                            && let Some(handle) = previous
                        {
                            handle.focus(window, cx);
                        }
                    }
                }
                if visible {
                    crate::overlay::stack_touch(window_id, &gid_owned[..]);
                    state.was_open = true;
                }
                // Schedule a single one-shot background timer for the
                // earliest pending deadline (auto-close, hover show/hide
                // delay, or submenu hover intent) instead of polling
                // every frame at vsync rate.
                let next_deadline = [
                    state.auto_deadline,
                    state
                        .pending_show_since
                        .map(|since| since + config.hover_delay),
                    state
                        .pending_hide_since
                        .map(|since| since + config.hide_delay),
                    state.pending_submenu.map(|(_, deadline)| deadline),
                    state.submenu_close_at,
                ]
                .into_iter()
                .flatten()
                .min();
                let timer_fired = state.wakeup_fired.load(Ordering::Relaxed);
                if next_deadline != state.wakeup_deadline || timer_fired {
                    state.wakeup_deadline = next_deadline;
                    if let Some(deadline) = next_deadline {
                        let remaining = deadline.saturating_duration_since(Instant::now());
                        if remaining.is_zero() {
                            state.wakeup_task = None;
                            state.wakeup_deadline = None;
                            state.wakeup_fired.store(false, Ordering::Relaxed);
                            needs_frame = true;
                        } else {
                            let fired = state.wakeup_fired.clone();
                            fired.store(false, Ordering::Relaxed);
                            state.wakeup_task = Some(cx.spawn(async move |acx| {
                                acx.background_executor().timer(remaining).await;
                                fired.store(true, Ordering::Relaxed);
                                let () = acx.refresh();
                            }));
                        }
                    } else {
                        state.wakeup_task = None;
                        state.wakeup_fired.store(false, Ordering::Relaxed);
                    }
                }
                let anchor_bounds = match state.anchor_point {
                    Some(p) if trigger_mode == TriggerMode::ContextMenu => {
                        Bounds::new(p, size(px(1.0), px(1.0)))
                    }
                    _ => screen_anchor,
                };
                AdvanceOutcome {
                    visible,
                    opacity,
                    notify,
                    anchor_bounds: Some(anchor_bounds),
                    drag_offset: state.drag_offset,
                    resize_size: state.resize_size,
                    needs_frame,
                }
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
        if let Some((open, reason)) = outcome.notify
            && let Some(handler) = &self.on_open_change
        {
            handler(open, reason, window, cx);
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
            if !shared.visible {
                shared.content_bounds = None;
            }
            shared.drag_offset = outcome.drag_offset;
            shared.resize_size = outcome.resize_size;
            shared.generation = crate::lifecycle::current_generation();
        }
        if outcome.needs_frame
            || (outcome.visible && !request_layout.content_layout)
            || (outcome.visible
                && shared_anchor.map(|b| b.size.width) != Some(screen_anchor.size.width)
                && matches!(
                    trigger_mode,
                    TriggerMode::Click | TriggerMode::Focus | TriggerMode::Programmatic
                ))
        {
            crate::motion::request_frame_coalesced(window);
        }
        if self.deferred.is_some()
            && request_layout.content_layout
            && let Some(deferred) = self.deferred.as_mut()
        {
            deferred.prepaint(window, cx);
        }
        self.trigger.prepaint(window, cx);
        let hitbox = window.insert_hitbox(trigger_bounds, HitboxBehavior::Normal);
        self.runtime.borrow_mut().hitbox = Some(hitbox.clone());
        hitbox
    }

    #[allow(clippy::too_many_lines)] // subtree paint + hitbox in one pass
    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut LayerLayoutState,
        hitbox: &mut gpui::Hitbox,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(gid) = id else {
            self.trigger.paint(window, cx);
            return;
        };
        let actions = self.actions_for(Some(gid), window);
        let shared = self.shared.clone();
        let dismiss = self.dismiss;
        let trigger_mode = self.trigger_mode;
        let modal = self.modal;
        let trap = self.trap;
        let window_id = window.window_handle().window_id();
        let path: Vec<ElementId> = gid.to_vec();
        let capture_owner = format!("overlay-drag:{path:?}");
        // Register keyboard listeners BEFORE `self.trigger.paint` so they
        // attach to `AnchoredLayer`'s own dispatch node (the common ancestor
        // of both the trigger subtree and the deferred overlay subtree).
        // `self.trigger.paint` advances GPUI's `dispatch_tree.active_node()`
        // to the trigger's last leaf child, which is neither an ancestor of
        // the trigger focus handle nor of deferred overlay content.
        if trigger_mode == TriggerMode::Click && self.kind == OverlayKind::Anchored {
            let actions = actions.clone();
            let trigger_focus = self.trigger_focus.clone();
            window.on_key_event(move |event: &gpui::KeyDownEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Bubble {
                    return;
                }
                let modifiers = event.keystroke.modifiers;
                if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
                    return;
                }
                let is_activate = event.keystroke.key == "enter" || event.keystroke.key == "space";
                if !is_activate {
                    return;
                }
                let focused = trigger_focus
                    .as_ref()
                    .is_some_and(|handle| handle.is_focused(window));
                if !focused {
                    return;
                }
                actions.toggle(window, cx, DismissReason::TriggerToggle);
                cx.stop_propagation();
            });
        }
        // Context-menu keyboard open (Shift+F10 / Menu key while
        // the trigger holds focus).
        if trigger_mode == TriggerMode::ContextMenu {
            let actions = actions.clone();
            let hitbox = hitbox.clone();
            let trigger_focus = self.trigger_focus.clone();
            let anchor_offset = crate::theme::resolve_theme(self.theme.clone())
                .tokens
                .spacing(2.0);
            window.on_key_event(move |event: &gpui::KeyDownEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Bubble {
                    return;
                }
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
                actions.set_anchor_point(
                    window,
                    cx,
                    point(origin.x + anchor_offset, origin.y + anchor_offset),
                );
                cx.stop_propagation();
            });
        }
        // Escape + focus-trap tab cycling (capture).
        {
            let actions = actions.clone();
            let shared = shared.clone();
            let path = path.clone();
            let drag_runtime = self.runtime.clone();
            let drag_owner = capture_owner.clone();
            let has_focus_handles = !self.focus_handles.is_empty();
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
                    {
                        let mut state = drag_runtime.borrow_mut();
                        state.drag_active = false;
                        state.resizing = false;
                        state.drag_offset = 0.0;
                        state.drag_start = None;
                        state.drag_last = None;
                        state.resize_start = None;
                    }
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
                if (modal || (trap.enabled && has_focus_handles))
                    && event.keystroke.key == "tab"
                    && (crate::focus::cycle(window, cx, !event.keystroke.modifiers.shift) || modal)
                {
                    cx.stop_propagation();
                }
            });
        }
        self.trigger.paint(window, cx);
        if trigger_mode == TriggerMode::Hover {
            let shared = shared.clone();
            let mut last = window.mouse_position();
            window.on_mouse_event(move |event: &gpui::MouseMoveEvent, phase, window, _| {
                if phase != gpui::DispatchPhase::Capture {
                    return;
                }
                let shared = shared.borrow();
                let inside = |p| {
                    shared.anchor_bounds.is_some_and(|b| b.contains(&p))
                        || shared.content_bounds.is_some_and(|b| b.contains(&p))
                };
                if inside(last) != inside(event.position)
                    || (shared.visible && !inside(event.position))
                {
                    window.refresh();
                }
                last = event.position;
            });
        }
        // Outside-click dismissal (capture, before target handlers).
        {
            let actions = actions.clone();
            let shared = shared.clone();
            let path = path.clone();
            let hitbox = hitbox.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase != gpui::DispatchPhase::Capture {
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
                let on_trigger = hitbox.is_hovered(window)
                    && (trigger_mode != TriggerMode::ContextMenu
                        || event.button == MouseButton::Right);
                if !in_content && !on_trigger {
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
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase == gpui::DispatchPhase::Bubble
                    && event.button == MouseButton::Right
                    && hitbox.is_hovered(window)
                {
                    actions.set_anchor_point(window, cx, window.mouse_position());
                    cx.stop_propagation();
                }
            });
        }
        // Edge-panel drag-to-dismiss / resize. Pointer capture is
        // owned through the shared Pointer Capture Engine: moves
        // outside the window, capture loss and Escape all clean up
        // drag state instead of leaving it stuck.
        if let Some(spec) = self.drag {
            let shared_drag = shared.clone();
            let runtime_down = self.runtime.clone();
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
                let lost_runtime = runtime_down.clone();
                let lost_owner = owner_down.clone();
                let acquired = crate::pointer_capture::acquire(
                    window,
                    owner_down.clone(),
                    move |window, _cx| {
                        let _ = &lost_owner;
                        let mut state = lost_runtime.borrow_mut();
                        state.drag_active = false;
                        state.resizing = false;
                        state.drag_offset = 0.0;
                        state.drag_start = None;
                        state.drag_last = None;
                        state.resize_start = None;
                        crate::motion::request_frame_coalesced(window);
                    },
                );
                if !acquired {
                    return;
                }
                let now = Instant::now();
                {
                    let mut state = runtime_down.borrow_mut();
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
                }
                crate::motion::request_frame_coalesced(window);
            });
            let shared_move = shared.clone();
            let runtime_move = self.runtime.clone();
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
                {
                    let mut state = runtime_move.borrow_mut();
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
                }
                let _ = &shared_move;
                if active {
                    crate::motion::request_frame_coalesced(window);
                }
            });
            let actions_up = actions.clone();
            let runtime_up = self.runtime.clone();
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
                {
                    let mut state = runtime_up.borrow_mut();
                    if state.resizing {
                        was_active = true;
                        state.resizing = false;
                        state.resize_start = None;
                        // Snap to the nearest snap point within reach.
                        if let Some(current) = state.resize_size
                            && let Some((_, nearest)) = spec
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
                }
                if dismiss {
                    actions_up.close(window, cx, DismissReason::Swipe);
                } else if was_active {
                    crate::motion::request_frame_coalesced(window);
                }
            });
        }
    }
}
