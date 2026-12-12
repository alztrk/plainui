//! dialog (split from `overlays.rs`; see the parent module docs).

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::overlay_layer::{
    AnchoredLayer, BackdropSpec, LayerContext, OpenChangeHandler, OverlayContentBuilder,
};
use crate::effects::EffectConfig;
use crate::motion::AnimationConfig;
use crate::overlay::{DismissConfig, DismissReason, OverlayConfig, OverlayKind};
use crate::semantic::SemanticColor;
use crate::slots::Slot;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    App, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement, Styled, Window,
    div, px,
};
use std::rc::Rc;
use std::time::Duration;

use super::helpers::*;

/// Shared uncontrolled open state for [`Dialog::uncontrolled`].
pub type DialogHandle = OverlayOpenHandle;

/// Reusable dialog configuration (const-friendly).
#[derive(Clone, Debug, PartialEq)]
pub struct DialogConfig {
    /// Modal (blocks background interaction + traps focus).
    pub modal: bool,
    /// Dismissal behaviour.
    pub dismiss: DismissConfig,
    /// Backdrop blur radius (logical px, fx path).
    pub backdrop_blur: Option<f32>,
    /// Backdrop tint alpha (0..=1).
    pub backdrop_alpha: f32,
    /// Focus trap behaviour.
    pub trap: crate::focus::FocusTrapConfig,
    /// Enter animation.
    pub motion: Option<AnimationConfig>,
    /// Exit animation (duration drives exit fade; `None` = motion's).
    pub exit_animation: Option<AnimationConfig>,
    /// Surface effect stack.
    pub effect: Option<Box<EffectConfig>>,
    /// Maximum width in logical px.
    pub max_width: Option<f32>,
    /// Maximum height in logical px.
    pub max_height: Option<f32>,
    /// Requested writing direction (`Auto` = no mirroring).
    pub direction: crate::text_engine::ParagraphDirection,
}

impl Default for DialogConfig {
    fn default() -> DialogConfig {
        DialogConfig::new()
    }
}

impl DialogConfig {
    /// Defaults: modal, escape + outside dismissal, trap on.
    #[must_use]
    pub const fn new() -> DialogConfig {
        DialogConfig {
            modal: true,
            dismiss: DismissConfig::new(),
            backdrop_blur: None,
            backdrop_alpha: 0.55,
            trap: crate::focus::FocusTrapConfig::new(),
            motion: None,
            exit_animation: None,
            effect: None,
            // Sane default cap (560px); the center frame still
            // clamps to the viewport, and small-content dialogs
            // are unaffected.
            max_width: Some(560.0),
            max_height: None,
            direction: crate::text_engine::ParagraphDirection::Auto,
        }
    }

    /// Requested writing direction.
    #[must_use]
    pub const fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> DialogConfig {
        self.direction = direction;
        self
    }

    /// Modal switch.
    #[must_use]
    pub const fn modal(mut self, value: bool) -> DialogConfig {
        self.modal = value;
        self
    }

    /// Dismissal behaviour.
    #[must_use]
    pub const fn dismiss(mut self, dismiss: DismissConfig) -> DialogConfig {
        self.dismiss = dismiss;
        self
    }

    /// Backdrop blur radius (logical px).
    #[must_use]
    pub const fn backdrop_blur(mut self, radius: f32) -> DialogConfig {
        self.backdrop_blur = Some(radius);
        self
    }

    /// Backdrop tint alpha (0..=1).
    #[must_use]
    pub const fn backdrop_alpha(mut self, alpha: f32) -> DialogConfig {
        self.backdrop_alpha = alpha;
        self
    }

    /// Focus trap behaviour.
    #[must_use]
    pub const fn trap(mut self, trap: crate::focus::FocusTrapConfig) -> DialogConfig {
        self.trap = trap;
        self
    }

    /// Enter animation.
    #[must_use]
    pub const fn motion(mut self, motion: AnimationConfig) -> DialogConfig {
        self.motion = Some(motion);
        self
    }

    /// Exit animation.
    #[must_use]
    pub const fn exit_animation(mut self, motion: AnimationConfig) -> DialogConfig {
        self.exit_animation = Some(motion);
        self
    }

    /// Surface effect stack.
    #[must_use]
    pub fn effect(mut self, effect: EffectConfig) -> DialogConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Maximum width (logical px).
    #[must_use]
    pub const fn max_width(mut self, value: f32) -> DialogConfig {
        self.max_width = Some(value);
        self
    }

    /// Maximum height (logical px).
    #[must_use]
    pub const fn max_height(mut self, value: f32) -> DialogConfig {
        self.max_height = Some(value);
        self
    }

    /// Merge `other` over `self`.
    #[must_use]
    pub fn merged(self, other: DialogConfig) -> DialogConfig {
        DialogConfig {
            modal: other.modal,
            dismiss: other.dismiss,
            backdrop_blur: other.backdrop_blur.or(self.backdrop_blur),
            backdrop_alpha: other.backdrop_alpha,
            trap: other.trap,
            motion: other.motion.or(self.motion),
            exit_animation: other.exit_animation.or(self.exit_animation),
            effect: other.effect.or(self.effect),
            max_width: other.max_width.or(self.max_width),
            max_height: other.max_height.or(self.max_height),
            direction: other.direction,
        }
    }
}

/// Modal/non-modal dialog: title/description/header/body/footer/
/// actions slots, backdrop (tint + optional blur), focus trap with
/// restoration, escape/outside dismissal, enter/exit transitions.
pub struct Dialog {
    pub(super) title: Option<gpui::SharedString>,
    pub(super) description: Option<gpui::SharedString>,
    pub(super) header: Slot,
    pub(super) body: Slot,
    pub(super) footer: Slot,
    pub(super) actions: Slot,
    pub(super) close_button: bool,
    pub(super) trigger: Slot,
    pub(super) config: DialogConfig,
    pub(super) handle: Option<DialogHandle>,
    pub(super) open: Option<bool>,
    pub(super) on_open_change: Option<OpenChangeHandler>,
    pub(super) identity: Option<ElementId>,
    pub(super) trigger_focus: Option<FocusHandle>,
    pub(super) focus_handles: Vec<FocusHandle>,
    pub(super) theme: Option<Theme>,
    pub(super) accessibility: AccessibilityInfo,
    pub(crate) kind: OverlayKind,
}

impl Dialog {
    /// New dialog (open via `.open(..)`/controlled state or a trigger).
    #[must_use]
    pub fn new() -> Dialog {
        let mut dialog = Dialog {
            title: None,
            description: None,
            header: Slot::Empty,
            body: Slot::Empty,
            footer: Slot::Empty,
            actions: Slot::Empty,
            close_button: true,
            trigger: Slot::Empty,
            config: DialogConfig::new(),
            handle: None,
            open: None,
            on_open_change: None,
            identity: None,
            trigger_focus: None,
            focus_handles: Vec::new(),
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Dialog),
            kind: OverlayKind::ModalDialog,
        };
        dialog.config = dialog
            .config
            .merged((*crate::config::current().dialog).clone());
        if let Some(preset) = crate::config::current().dialog_preset_name()
            && let Some(config) = crate::config::current().dialog_named(preset)
        {
            dialog.config = dialog.config.merged(config);
        }
        dialog
    }

    /// Uncontrolled dialog backed by a shared handle: the
    /// handle value wins over any `.open(..)` prop, layer-driven
    /// changes are written back to it, and `on_open_change`
    /// (when set) still fires.
    #[must_use]
    pub fn uncontrolled(handle: DialogHandle) -> Dialog {
        Dialog {
            handle: Some(handle),
            ..Dialog::new()
        }
    }

    /// Requested writing direction (`Auto` = unchanged; the
    /// centred layer mirrors nothing for physical placements,
    /// but the direction is forwarded to the shared layer).
    #[must_use]
    pub const fn direction(mut self, direction: crate::text_engine::ParagraphDirection) -> Dialog {
        self.config.direction = direction;
        self
    }

    /// Optional trigger element (click toggles when uncontrolled).
    #[must_use]
    pub fn trigger(mut self, trigger: impl IntoElement) -> Dialog {
        self.trigger = Slot::element(trigger);
        self
    }

    /// Title text.
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> Dialog {
        self.title = Some(title.into());
        self
    }

    /// Description text under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<gpui::SharedString>) -> Dialog {
        self.description = Some(description.into());
        self
    }

    /// Header slot (replaces title/description when set).
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Dialog {
        self.header = Slot::element(header);
        self
    }

    /// Body content.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Dialog {
        self.body = Slot::element(content);
        self
    }

    /// Body slot (factory/context-factory supported).
    #[must_use]
    pub fn content_slot(mut self, content: Slot) -> Dialog {
        self.body = content;
        self
    }

    /// Footer slot (above actions).
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Dialog {
        self.footer = Slot::element(footer);
        self
    }

    /// Actions slot (end-aligned row, e.g. buttons).
    #[must_use]
    pub fn actions(mut self, actions: impl IntoElement) -> Dialog {
        self.actions = Slot::element(actions);
        self
    }

    /// Actions slot (factory/context-factory supported).
    #[must_use]
    pub fn actions_slot(mut self, actions: Slot) -> Dialog {
        self.actions = actions;
        self
    }

    /// Show the built-in close button.
    #[must_use]
    pub fn close_button(mut self, value: bool) -> Dialog {
        self.close_button = value;
        self
    }

    /// Reusable configuration. Constructors auto-apply the
    /// global/scoped component config, then the named preset (when
    /// one is configured), first; an explicit `.config(..)` here
    /// overrides both.
    #[must_use]
    pub fn config(mut self, config: DialogConfig) -> Dialog {
        self.config = self.config.merged(config);
        self
    }

    /// Named preset from the active config (`[dialogs.<name>]`).
    #[must_use]
    pub fn preset(self, name: &str) -> Dialog {
        match crate::config::current().dialog_named(name) {
            Some(config) => self.config(config),
            None => self,
        }
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> Dialog {
        self.open = Some(open);
        self
    }

    /// Open-change notification.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> Dialog {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Explicit identity.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Dialog {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Dialog {
        self.identity = Some(key.into());
        self
    }

    /// Trigger focus handle (focus restoration target context).
    #[must_use]
    pub fn trigger_focus(mut self, handle: FocusHandle) -> Dialog {
        self.trigger_focus = Some(handle);
        self
    }

    /// Focus handles inside the dialog (focus trap order).
    #[must_use]
    pub fn focus_handles(mut self, handles: Vec<FocusHandle>) -> Dialog {
        self.focus_handles = handles;
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Dialog {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> Dialog {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (defaults to the title text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Dialog {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Dialog {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Dialog {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

impl Default for Dialog {
    fn default() -> Dialog {
        Dialog::new()
    }
}

/// Backdrop for a modal config. The tint is theme-driven:
/// the `Overlay` semantic role at its own alpha is the
/// default (the historic `0.55` default alpha selects it);
/// an explicitly different `backdrop_alpha` overrides the
/// strength on the role colour.
pub(super) fn backdrop_spec(theme: &Theme, config: &DialogConfig) -> Option<BackdropSpec> {
    if config.modal || config.backdrop_blur.is_some() {
        const DEFAULT_ALPHA: f32 = 0.55;
        let mut tint = theme.colors.get(SemanticColor::Overlay);
        if (config.backdrop_alpha - DEFAULT_ALPHA).abs() > f32::EPSILON {
            tint.a = config.backdrop_alpha.clamp(0.0, 1.0);
        }
        Some(BackdropSpec {
            blur_radius: config.backdrop_blur,
            tint,
        })
    } else {
        None
    }
}

impl IntoElement for Dialog {
    type Element = gpui::AnyElement;

    #[allow(clippy::too_many_lines)] // trigger + dialog panel assembly in one pass
    fn into_element(mut self) -> gpui::AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let trigger_el = if self.trigger.is_empty() {
            div().into_any_element()
        } else {
            self.trigger.resolve(&theme)
        };
        let header = slot_cell(self.header);
        let body = slot_cell(self.body);
        let footer = slot_cell(self.footer);
        let actions = slot_cell(self.actions);
        let title = self.title.clone();
        let description = self.description.clone();
        let close_button = self.close_button;
        let motion_cfg = self.config.motion;
        let effect_cfg = self.config.effect.as_deref().copied();
        let max_w = self.config.max_width;
        let max_h = self.config.max_height;
        let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let mut col = surface_with_shadow(theme, Radius::Xl, crate::tokens::ShadowLevel::Xl)
                .gap(theme.tokens.spacing(4.0))
                .p(theme.tokens.spacing(6.0));
            if let Some(w) = max_w {
                col = col.max_w(px(w));
            }
            if let Some(h) = max_h {
                col = col.max_h(px(h));
            }
            // Header: custom slot wins over title/description.
            let mut header_row = div()
                .flex()
                .flex_row()
                .items_start()
                .justify_between()
                .gap(theme.tokens.spacing(4.0));
            if let Some(custom) = resolve_slot(&header, ctx) {
                header_row = header_row.child(custom);
            } else if title.is_some() || description.is_some() {
                let mut text_col = div().flex().flex_col().gap(theme.tokens.spacing(1.0));
                if let Some(title) = &title {
                    text_col = text_col.child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Lg,
                                Weight::SemiBold,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::SurfaceElevatedForeground)
                            .child(title.clone()),
                    );
                }
                if let Some(description) = &description {
                    text_col = text_col.child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Base,
                                Weight::Normal,
                                LineHeight::Normal,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(description.clone()),
                    );
                }
                header_row = header_row.child(text_col);
            }
            if close_button {
                let actions = ctx.actions.clone();
                let close_btn = crate::components::button::Button::new("✕")
                    .variant(crate::components::button::ButtonVariant::Ghost)
                    .size(crate::components::button::ButtonSize::Sm)
                    .on_click(move |_event, window, cx| {
                        actions.close(window, cx, DismissReason::Programmatic);
                    })
                    .into_any_element();
                header_row = header_row.child(close_btn);
            }
            col = col.child(header_row);
            if let Some(body) = resolve_slot(&body, ctx) {
                col = col.child(body);
            }
            if let Some(footer) = resolve_slot(&footer, ctx) {
                col = col.child(footer);
            }
            if let Some(actions_el) = resolve_slot(&actions, ctx) {
                col = col.child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_end()
                        .gap(theme.tokens.spacing(2.0))
                        .child(actions_el),
                );
            }
            // Track the layer container focus so key dispatch
            // (Escape/tab) reaches this layer while open.
            if let Some(handle) = &ctx.focus_handle {
                let ring = theme.colors.get(SemanticColor::FocusRing);
                col = col
                    .track_focus(handle)
                    .tab_stop(true)
                    .focus_visible(move |style| style.border_color(ring));
            }
            wrap_content(
                col.into_any_element(),
                theme,
                motion_cfg,
                effect_cfg,
                ctx.opacity,
            )
        });
        let exit = self
            .config
            .exit_animation
            .or(self.config.motion)
            .and_then(crate::motion::AnimationConfig::total_duration)
            .unwrap_or(Duration::from_millis(150));
        let mut dismiss_cfg = self.config.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut OverlayConfig::new(), &mut dismiss_cfg);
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
            OverlayConfig::new(),
            dismiss_cfg,
            self.kind,
            crate::components::overlay_layer::LayerMode::Center,
        )
        .backdrop(backdrop_spec(&theme, &self.config))
        .controlled(controlled_open, open_change)
        .direction(self.config.direction)
        .trigger_focus(self.trigger_focus.clone())
        .focus_handles(self.focus_handles.clone())
        .trap(self.config.trap)
        .modal(self.config.modal)
        .id_hint(self.identity.clone())
        .theme(self.theme.clone())
        .stack_name("dialog")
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
