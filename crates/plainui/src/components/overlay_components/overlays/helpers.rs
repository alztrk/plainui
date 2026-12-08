//! helpers (split from `overlays.rs`; see the parent module docs).

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::overlay_layer::{
    AnchoredLayer, BackdropSpec, DragSpec, EdgeSide, LayerContext, OpenChangeHandler,
    OverlayContentBuilder, TriggerMode,
};
use crate::effects::EffectConfig;
use crate::motion::{AnimationConfig, AnimationTrigger};
use crate::overlay::{DismissConfig, DismissReason, OverlayConfig, OverlayKind, OverlayPlacement};
use crate::semantic::SemanticColor;
use crate::slots::Slot;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, IntoElement, ParentElement, Styled, Window, div,
    px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use super::alert_dialog::*;
use super::dialog::*;
use super::drawer::*;
use super::hover_card::*;
use super::popover::*;
use super::*;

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

/// Reusable popover configuration (const-friendly static data).
#[derive(Clone, Copy, Debug, PartialEq)]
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
    pub effect: Option<EffectConfig>,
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
        }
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
    pub const fn effect(mut self, effect: EffectConfig) -> PopoverConfig {
        self.effect = Some(effect);
        self
    }
}

pub(super) fn surface(theme: &Theme, radius: Radius) -> Div {
    div()
        .flex()
        .flex_col()
        .rounded_token(&theme.tokens, radius)
        .border_1()
        .border_color(theme.colors.get(SemanticColor::Border))
        .bg(theme.colors.get(SemanticColor::SurfaceElevated))
        .text_color(theme.colors.get(SemanticColor::SurfaceElevatedForeground))
        .shadow_theme(theme, ShadowLevel::Lg)
}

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
