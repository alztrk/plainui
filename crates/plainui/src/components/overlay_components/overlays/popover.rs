//! popover (split from `overlays.rs`; see the parent module docs).

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::overlay_layer::{
    AnchoredLayer, LayerContext, OpenChangeHandler, OverlayContentBuilder,
};
use crate::overlay::{DismissReason, OverlayKind};
use crate::slots::Slot;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::Radius;
use gpui::{App, ElementId, FocusHandle, IntoElement, ParentElement, Styled, Window};
use std::rc::Rc;
use std::time::Duration;

use super::helpers::*;

/// Shared uncontrolled open state for [`Popover::uncontrolled`].
pub type PopoverHandle = OverlayOpenHandle;

/// Rich anchored popover: custom trigger, arbitrary content,
/// header/footer slots, adaptive placement, dismissal, motion,
/// effects, and focus/escape handling through the shared layer.
pub struct Popover {
    pub(super) trigger: Slot,
    pub(super) content: Slot,
    pub(super) header: Slot,
    pub(super) footer: Slot,
    pub(super) config: PopoverConfig,
    pub(super) handle: Option<PopoverHandle>,
    pub(super) open: Option<bool>,
    pub(super) on_open_change: Option<OpenChangeHandler>,
    pub(super) identity: Option<ElementId>,
    pub(super) trigger_focus: Option<FocusHandle>,
    pub(super) theme: Option<Theme>,
    pub(super) accessibility: AccessibilityInfo,
}

impl Popover {
    /// New popover (trigger/content set via builders).
    #[must_use]
    pub fn new() -> Popover {
        let mut popover = Popover {
            trigger: Slot::Empty,
            content: Slot::Empty,
            header: Slot::Empty,
            footer: Slot::Empty,
            config: PopoverConfig::new(),
            handle: None,
            open: None,
            on_open_change: None,
            identity: None,
            trigger_focus: None,
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        };
        popover.config = popover
            .config
            .merged((*crate::config::current().popover).clone());
        if let Some(preset) = crate::config::current().popover_preset_name()
            && let Some(config) = crate::config::current().popover_named(preset)
        {
            popover.config = popover.config.merged(config);
        }
        popover
    }

    /// Uncontrolled popover backed by a shared handle: the
    /// handle value wins over any `.open(..)` prop, layer-driven
    /// changes are written back to it, and `on_open_change`
    /// (when set) still fires.
    #[must_use]
    pub fn uncontrolled(handle: PopoverHandle) -> Popover {
        Popover {
            handle: Some(handle),
            ..Popover::new()
        }
    }

    /// Requested writing direction (mirrors anchored
    /// `Start`/`End` placements under RTL; `Auto` = unchanged).
    #[must_use]
    pub const fn direction(mut self, direction: crate::text_engine::ParagraphDirection) -> Popover {
        self.config.direction = direction;
        self
    }

    /// Trigger element.
    #[must_use]
    pub fn trigger(mut self, trigger: impl IntoElement) -> Popover {
        self.trigger = Slot::element(trigger);
        self
    }

    /// Trigger slot.
    #[must_use]
    pub fn trigger_slot(mut self, trigger: Slot) -> Popover {
        self.trigger = trigger;
        self
    }

    /// Body content element.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Popover {
        self.content = Slot::element(content);
        self
    }

    /// Body content slot (factory/view/context-factory supported).
    #[must_use]
    pub fn content_slot(mut self, content: Slot) -> Popover {
        self.content = content;
        self
    }

    /// Header slot content.
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Popover {
        self.header = Slot::element(header);
        self
    }

    /// Footer slot content.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Popover {
        self.footer = Slot::element(footer);
        self
    }

    /// Reusable configuration. Constructors auto-apply the
    /// global/scoped component config, then the named preset (when
    /// one is configured), first; an explicit `.config(..)` here
    /// overrides both.
    #[must_use]
    pub fn config(mut self, config: PopoverConfig) -> Popover {
        self.config = self.config.merged(config);
        self
    }

    /// Named preset from the active config (`[popovers.<name>]`).
    #[must_use]
    pub fn preset(self, name: &str) -> Popover {
        match crate::config::current().popover_named(name) {
            Some(config) => self.config(config),
            None => self,
        }
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> Popover {
        self.open = Some(open);
        self
    }

    /// Open-change notification (with typed dismissal reason).
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> Popover {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Explicit identity (stack/a11y key in dynamic trees).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Popover {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Popover {
        self.identity = Some(key.into());
        self
    }

    /// Focus handle of the trigger (focus-trigger mode + focus-visible).
    #[must_use]
    pub fn trigger_focus(mut self, handle: FocusHandle) -> Popover {
        self.trigger_focus = Some(handle);
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Popover {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> Popover {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Popover {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Popover {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Popover {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

impl Default for Popover {
    fn default() -> Popover {
        Popover::new()
    }
}

impl PopoverConfig {
    /// Merge `other` over `self` (set fields win).
    #[must_use]
    pub fn merged(self, other: PopoverConfig) -> PopoverConfig {
        PopoverConfig {
            overlay: other.overlay,
            dismiss: other.dismiss,
            trigger_mode: other.trigger_mode,
            motion: other.motion.or(self.motion),
            effect: other.effect.or(self.effect),
            direction: other.direction,
        }
    }
}

impl IntoElement for Popover {
    type Element = gpui::AnyElement;

    fn into_element(mut self) -> gpui::AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let trigger_el = self.trigger.resolve(&theme);
        let content = slot_cell(self.content);
        let header = slot_cell(self.header);
        let footer = slot_cell(self.footer);
        let motion_cfg = self.config.motion;
        let effect_cfg = self.config.effect.as_deref().copied();
        let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let mut col = surface(theme, Radius::Lg)
                .gap(theme.tokens.spacing(2.0))
                .p(theme.tokens.spacing(3.0));
            if let Some(header) = resolve_slot(&header, ctx) {
                col = col.child(header);
            }
            if let Some(body) = resolve_slot(&content, ctx) {
                col = col.child(body);
            }
            if let Some(footer) = resolve_slot(&footer, ctx) {
                col = col.child(footer);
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
            OverlayKind::Anchored,
            crate::components::overlay_layer::LayerMode::Anchored,
        )
        .controlled(controlled_open, open_change)
        .direction(self.config.direction)
        .trigger_mode(self.config.trigger_mode)
        .trigger_focus(self.trigger_focus.clone())
        .id_hint(self.identity.clone())
        .theme(self.theme.clone())
        .stack_name("popover")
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
