//! hover_card (split from `overlays.rs`; see the parent module docs).

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::overlay_layer::{
    AnchoredLayer, LayerContext, OpenChangeHandler, OverlayContentBuilder, TriggerMode,
};
use crate::effects::EffectConfig;
use crate::motion::AnimationConfig;
use crate::overlay::{DismissConfig, DismissReason, OverlayConfig, OverlayKind, OverlayPlacement};
use crate::slots::Slot;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::Radius;
use gpui::{App, ElementId, FocusHandle, IntoElement, ParentElement, Styled, Window};
use std::rc::Rc;
use std::time::Duration;

use super::helpers::*;

/// Shared uncontrolled open state for [`HoverCard::uncontrolled`].
pub type HoverCardHandle = OverlayOpenHandle;

/// Reusable hover-card configuration (const-friendly; Rich,
/// interactive content with hover/focus intent delays).
#[derive(Clone, Debug, PartialEq)]
pub struct HoverCardConfig {
    /// Placement/collision + show/hide delays.
    pub overlay: OverlayConfig,
    /// Dismissal behaviour.
    pub dismiss: DismissConfig,
    /// Enter animation.
    pub motion: Option<AnimationConfig>,
    /// Surface effect stack.
    pub effect: Option<Box<EffectConfig>>,
    /// Requested writing direction (`Auto` = no mirroring).
    pub direction: crate::text_engine::ParagraphDirection,
}

impl Default for HoverCardConfig {
    fn default() -> HoverCardConfig {
        HoverCardConfig::new()
    }
}

impl HoverCardConfig {
    /// Defaults: auto placement, 400ms show / 150ms hide delays.
    #[must_use]
    pub const fn new() -> HoverCardConfig {
        HoverCardConfig {
            overlay: OverlayConfig::new()
                .hover_delay(Duration::from_millis(400))
                .hide_delay(Duration::from_millis(150)),
            dismiss: DismissConfig::new().on_outside_click(false),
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
    ) -> HoverCardConfig {
        self.direction = direction;
        self
    }

    /// Preferred placement.
    #[must_use]
    pub const fn placement(mut self, placement: OverlayPlacement) -> HoverCardConfig {
        self.overlay = self.overlay.preferred(placement);
        self
    }

    /// Show delay.
    #[must_use]
    pub const fn show_delay(mut self, delay: Duration) -> HoverCardConfig {
        self.overlay = self.overlay.hover_delay(delay);
        self
    }

    /// Hide delay (pointer travel grace to the card).
    #[must_use]
    pub const fn hide_delay(mut self, delay: Duration) -> HoverCardConfig {
        self.overlay = self.overlay.hide_delay(delay);
        self
    }

    /// Enter animation.
    #[must_use]
    pub const fn motion(mut self, motion: AnimationConfig) -> HoverCardConfig {
        self.motion = Some(motion);
        self
    }

    /// Surface effect stack.
    #[must_use]
    pub fn effect(mut self, effect: EffectConfig) -> HoverCardConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Merge `other` over `self`.
    #[must_use]
    pub fn merged(self, other: HoverCardConfig) -> HoverCardConfig {
        HoverCardConfig {
            overlay: other.overlay,
            dismiss: other.dismiss,
            motion: other.motion.or(self.motion),
            effect: other.effect.or(self.effect),
            direction: other.direction,
        }
    }
}

/// Interactive hover card: rich content with show/hide delays and
/// safe pointer travel from trigger (focus also reveals it).
pub struct HoverCard {
    pub(super) trigger: Slot,
    pub(super) content: Slot,
    pub(super) config: HoverCardConfig,
    pub(super) handle: Option<HoverCardHandle>,
    pub(super) open: Option<bool>,
    pub(super) on_open_change: Option<OpenChangeHandler>,
    pub(super) identity: Option<ElementId>,
    pub(super) trigger_focus: Option<FocusHandle>,
    pub(super) theme: Option<Theme>,
    pub(super) accessibility: AccessibilityInfo,
}

impl HoverCard {
    /// New hover card.
    #[must_use]
    pub fn new() -> HoverCard {
        let mut card = HoverCard {
            trigger: Slot::Empty,
            content: Slot::Empty,
            config: HoverCardConfig::new(),
            handle: None,
            open: None,
            on_open_change: None,
            identity: None,
            trigger_focus: None,
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        };
        card.config = card
            .config
            .merged((*crate::config::current().hover_card).clone());
        if let Some(preset) = crate::config::current().hover_card_preset_name()
            && let Some(config) = crate::config::current().hover_card_named(preset)
        {
            card.config = card.config.merged(config);
        }
        card
    }

    /// Uncontrolled hover card backed by a shared handle: the
    /// handle value wins over any `.open(..)` prop, layer-driven
    /// changes are written back to it, and `on_open_change`
    /// (when set) still fires.
    #[must_use]
    pub fn uncontrolled(handle: HoverCardHandle) -> HoverCard {
        HoverCard {
            handle: Some(handle),
            ..HoverCard::new()
        }
    }

    /// Requested writing direction (mirrors anchored
    /// `Start`/`End` placements under RTL; `Auto` = unchanged).
    #[must_use]
    pub const fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> HoverCard {
        self.config.direction = direction;
        self
    }

    /// Trigger element.
    #[must_use]
    pub fn trigger(mut self, trigger: impl IntoElement) -> HoverCard {
        self.trigger = Slot::element(trigger);
        self
    }

    /// Rich content element.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> HoverCard {
        self.content = Slot::element(content);
        self
    }

    /// Rich content slot.
    #[must_use]
    pub fn content_slot(mut self, content: Slot) -> HoverCard {
        self.content = content;
        self
    }

    /// Reusable configuration. Constructors auto-apply the
    /// global/scoped component config, then the named preset (when
    /// one is configured), first; an explicit `.config(..)` here
    /// overrides both.
    #[must_use]
    pub fn config(mut self, config: HoverCardConfig) -> HoverCard {
        self.config = self.config.merged(config);
        self
    }

    /// Named preset from the active config (`[hover_cards.<name>]`).
    #[must_use]
    pub fn preset(self, name: &str) -> HoverCard {
        match crate::config::current().hover_card_named(name) {
            Some(config) => self.config(config),
            None => self,
        }
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> HoverCard {
        self.open = Some(open);
        self
    }

    /// Open-change notification.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> HoverCard {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Explicit identity.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> HoverCard {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> HoverCard {
        self.identity = Some(key.into());
        self
    }

    /// Trigger focus handle (keyboard reveal).
    #[must_use]
    pub fn trigger_focus(mut self, handle: FocusHandle) -> HoverCard {
        self.trigger_focus = Some(handle);
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> HoverCard {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> HoverCard {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> HoverCard {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> HoverCard {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> HoverCard {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

impl Default for HoverCard {
    fn default() -> HoverCard {
        HoverCard::new()
    }
}

impl IntoElement for HoverCard {
    type Element = gpui::AnyElement;

    fn into_element(mut self) -> gpui::AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let trigger_el = self.trigger.resolve(&theme);
        let content = slot_cell(self.content);
        let motion_cfg = self.config.motion;
        let effect_cfg = self.config.effect.as_deref().copied();
        let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let mut col = surface(theme, Radius::Lg)
                .gap(theme.tokens.spacing(2.0))
                .p(theme.tokens.spacing(3.0));
            if let Some(body) = resolve_slot(&content, ctx) {
                col = col.child(body);
            }
            wrap_content(
                col.into_any_element(),
                theme,
                motion_cfg,
                effect_cfg,
                ctx.opacity,
            )
        });
        let exit = motion_cfg
            .and_then(crate::motion::AnimationConfig::total_duration)
            .unwrap_or(Duration::from_millis(120));
        let mut overlay_cfg = self.config.overlay;
        let mut dismiss_cfg = self.config.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut overlay_cfg, &mut dismiss_cfg);
        let (controlled_open, open_change) = effective_controlled(
            self.handle.as_ref(),
            self.open,
            self.on_open_change.as_ref(),
        );
        let mut accessibility = self.accessibility.clone();
        accessibility.expanded =
            effective_open(self.handle.as_ref(), self.open).or(accessibility.expanded);
        let layer = AnchoredLayer::new(
            trigger_el,
            builder,
            overlay_cfg,
            dismiss_cfg,
            OverlayKind::HoverCard,
            crate::components::overlay_layer::LayerMode::Anchored,
        )
        .controlled(controlled_open, open_change)
        .direction(self.config.direction)
        .trigger_mode(TriggerMode::Hover)
        .trigger_focus(self.trigger_focus.clone())
        .id_hint(self.identity.clone())
        .theme(self.theme.clone())
        .stack_name("hover-card")
        .exit_duration(exit);
        crate::accessibility::wrap_accessible_with_actions(
            layer.into_any_element(),
            accessibility,
            self.trigger_focus.clone(),
            effective_semantic_handler(
                self.handle.as_ref(),
                self.on_open_change.as_ref(),
                self.open,
            ),
        )
    }
}
