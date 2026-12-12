//! helpers (split from `overlays.rs`; see the parent module docs).

use crate::components::overlay_layer::{LayerContext, OpenChangeHandler, TriggerMode};
use crate::effects::EffectConfig;
use crate::motion::{AnimationConfig, AnimationTrigger};
use crate::overlay::{DismissConfig, DismissReason, OverlayConfig, OverlayPlacement};
use crate::semantic::SemanticColor;
use crate::slots::Slot;
use crate::styling::TokenStyleExt;
use crate::theme::Theme;
use crate::tokens::{Radius, ShadowLevel};
use gpui::{AnyElement, Div, IntoElement, ParentElement, Styled, div};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Semantic-action handler for overlay roots: Dismiss/Expand/
/// Collapse/Invoke drive the component's own open-change handler
/// (the same callback the layer dismissal paths use).
pub(super) fn overlay_semantic_handler(
    on_open_change: Option<OpenChangeHandler>,
    open: Option<bool>,
) -> crate::semantic_actions::SemanticActionHandler {
    std::rc::Rc::new(move |action, _bounds, window, cx| {
        let Some(handler) = &on_open_change else {
            return Err(crate::semantic_actions::ActionError::Unsupported);
        };
        // Shared expandable behaviour owns the open-state
        // contract (controlled `open`, uncontrolled starts
        // closed); Expand/Collapse/Dismiss/Invoke map onto it.
        let mut behavior = crate::interaction::ExpandableBehavior::new();
        behavior.set_controlled(open);
        let next = behavior.handle_action(action)?;
        handler(next, DismissReason::Programmatic, window, cx);
        Ok(())
    })
}

/// Shared uncontrolled open state for overlay components
/// (`Dialog::uncontrolled`, `Popover::uncontrolled`, …; each
/// component re-exports this under its own `<Name>Handle` alias).
/// The handle is passed to the layer as its controlled value
/// and every layer-driven change (trigger toggle, Esc, outside
/// click, programmatic close) is written back into it through
/// the wrapped open-change handler, then forwarded to the
/// user's `on_open_change` handler when one is set.
#[derive(Clone, Debug, Default)]
pub struct OverlayOpenHandle(pub Rc<Cell<bool>>);

impl OverlayOpenHandle {
    /// New handle with the given initial open state.
    #[must_use]
    pub fn new(open: bool) -> OverlayOpenHandle {
        OverlayOpenHandle(Rc::new(Cell::new(open)))
    }

    /// Current open state.
    #[must_use]
    pub fn get(&self) -> bool {
        self.0.get()
    }

    /// Current open state (alias of [`Self::get`]).
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.0.get()
    }

    /// Set open state.
    pub fn set(&self, open: bool) {
        self.0.set(open);
    }

    /// Set open state (alias of [`Self::set`]).
    pub fn set_open(&self, open: bool) {
        self.0.set(open);
    }

    /// Open.
    pub fn open(&self) {
        self.0.set(true);
    }

    /// Close.
    pub fn close(&self) {
        self.0.set(false);
    }

    /// Toggle; returns the new state.
    #[must_use]
    pub fn toggle(&self) -> bool {
        let next = !self.0.get();
        self.0.set(next);
        next
    }
}

/// Effective `(controlled, on_open_change)` for the layer: with
/// a handle, the handle value wins over the `open` prop and the
/// handler writes back to the handle before forwarding to the
/// user's handler; without one this is the `::new` behaviour
/// unchanged.
pub(super) fn effective_controlled(
    handle: Option<&OverlayOpenHandle>,
    open: Option<bool>,
    handler: Option<&OpenChangeHandler>,
) -> (Option<bool>, Option<OpenChangeHandler>) {
    match handle {
        Some(handle) => {
            let handle = handle.clone();
            let user = handler.cloned();
            (
                Some(handle.get()),
                Some(Rc::new(move |next, reason, window, cx| {
                    handle.set(next);
                    if let Some(user) = &user {
                        user(next, reason, window, cx);
                    }
                })),
            )
        }
        None => (open, handler.cloned()),
    }
}

/// Effective open state when known at build time (handle wins,
/// then the `open` prop) — `None` for layer-owned uncontrolled
/// state, which is not knowable here.
pub(super) fn effective_open(
    handle: Option<&OverlayOpenHandle>,
    open: Option<bool>,
) -> Option<bool> {
    handle.map_or(open, |handle| Some(handle.get()))
}

/// Semantic-action handler for overlay roots: with a handle,
/// Expand/Collapse/Dismiss/Invoke drive the handle (and the
/// user's handler) even when no `on_open_change` is set;
/// without one this is [`overlay_semantic_handler`] unchanged.
pub(super) fn effective_semantic_handler(
    handle: Option<&OverlayOpenHandle>,
    on_open_change: Option<&OpenChangeHandler>,
    open: Option<bool>,
) -> crate::semantic_actions::SemanticActionHandler {
    match handle {
        Some(handle) => {
            let handle = handle.clone();
            let user = on_open_change.cloned();
            Rc::new(move |action, _bounds, window, cx| {
                let mut behavior = crate::interaction::ExpandableBehavior::controlled(handle.get());
                let next = behavior.handle_action(action)?;
                handle.set(next);
                if let Some(handler) = &user {
                    handler(next, DismissReason::Programmatic, window, cx);
                }
                Ok(())
            })
        }
        None => overlay_semantic_handler(on_open_change.cloned(), open),
    }
}

/// Reusable popover configuration (const-friendly static data).
#[derive(Clone, Debug, PartialEq)]
pub struct PopoverConfig {
    /// Placement/collision configuration.
    pub overlay: OverlayConfig,
    /// Dismissal behaviour.
    pub dismiss: DismissConfig,
    /// How the popover opens.
    pub trigger_mode: TriggerMode,
    /// Enter animation for the content surface.
    pub motion: Option<AnimationConfig>,
    /// Content surface effect stack.
    pub effect: Option<Box<EffectConfig>>,
    /// Requested writing direction (`Auto` = no mirroring).
    pub direction: crate::text_engine::ParagraphDirection,
}

impl Default for PopoverConfig {
    fn default() -> PopoverConfig {
        PopoverConfig::new()
    }
}

impl PopoverConfig {
    /// Defaults: auto placement, click trigger, escape/outside dismissal.
    #[must_use]
    pub const fn new() -> PopoverConfig {
        PopoverConfig {
            overlay: OverlayConfig::new(),
            dismiss: DismissConfig::new(),
            trigger_mode: TriggerMode::Click,
            motion: None,
            effect: None,
            direction: crate::text_engine::ParagraphDirection::Auto,
        }
    }

    /// Requested writing direction.
    #[must_use]
    pub const fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> PopoverConfig {
        self.direction = direction;
        self
    }

    /// Preferred placement.
    #[must_use]
    pub const fn placement(mut self, placement: OverlayPlacement) -> PopoverConfig {
        self.overlay = self.overlay.preferred(placement);
        self
    }

    /// Gap in logical px.
    #[must_use]
    pub const fn gap_px(mut self, gap: f32) -> PopoverConfig {
        self.overlay = self.overlay.gap_px(gap);
        self
    }

    /// Dismiss on Escape.
    #[must_use]
    pub const fn dismiss_on_escape(mut self, value: bool) -> PopoverConfig {
        self.dismiss.on_escape = value;
        self
    }

    /// Dismiss on outside click.
    #[must_use]
    pub const fn dismiss_on_outside_click(mut self, value: bool) -> PopoverConfig {
        self.dismiss.on_outside_click = value;
        self
    }

    /// Trigger mode.
    #[must_use]
    pub const fn trigger_mode(mut self, mode: TriggerMode) -> PopoverConfig {
        self.trigger_mode = mode;
        self
    }

    /// Enter animation.
    #[must_use]
    pub const fn motion(mut self, motion: AnimationConfig) -> PopoverConfig {
        self.motion = Some(motion);
        self
    }

    /// Content effect stack.
    #[must_use]
    pub fn effect(mut self, effect: EffectConfig) -> PopoverConfig {
        self.effect = Some(Box::new(effect));
        self
    }
}

/// Shared floating-surface chrome. Shadow level follows the
/// token hierarchy: menus/popovers `Lg`, dialogs/drawers/
/// sheets/palette `Xl` (toasts pass `TwoXl` at their own
/// surface).
pub(super) fn surface(theme: &Theme, radius: Radius) -> Div {
    surface_with_shadow(theme, radius, ShadowLevel::Lg)
}

pub(super) fn surface_with_shadow(theme: &Theme, radius: Radius, level: ShadowLevel) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded_token(&theme.tokens, radius)
        .border_1()
        .border_color(theme.colors.get(SemanticColor::Border))
        .bg(theme.colors.get(SemanticColor::SurfaceElevated))
        .text_color(theme.colors.get(SemanticColor::SurfaceElevatedForeground))
        .shadow_theme(theme, level)
}

#[allow(clippy::large_types_passed_by_value)] // effect is forwarded by value to wrap_config_motion_effect
pub(super) fn wrap_content(
    element: AnyElement,
    theme: &Theme,
    motion: Option<AnimationConfig>,
    effect: Option<EffectConfig>,
    opacity: f32,
) -> AnyElement {
    let mut element = element;
    if opacity < 0.999 {
        element = div().opacity(opacity).child(element).into_any_element();
    }
    crate::motion::wrap_config_motion_effect(
        element,
        None,
        motion.map(|config| (config, AnimationTrigger::Mount)),
        effect,
        Some(theme.clone()),
    )
}

pub(super) fn slot_cell(slot: Slot) -> RefCell<Slot> {
    RefCell::new(slot)
}

pub(super) fn resolve_slot(cell: &RefCell<Slot>, ctx: &LayerContext) -> Option<AnyElement> {
    let mut slot = cell.borrow_mut();
    if slot.is_empty() {
        None
    } else {
        Some(slot.resolve_ctx(ctx))
    }
}
