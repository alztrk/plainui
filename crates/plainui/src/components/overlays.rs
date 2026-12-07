//! Advanced overlay components on the shared anchored layer:
//! Popover, Dialog, AlertDialog, Drawer/Sheet, and HoverCard.
//! All of them reuse the one layer machinery in
//! [`super::overlay_layer`] (stack, dismissal, focus trap,
//! deferred painting) — no per-component overlay engines.

use super::overlay_layer::{
    AnchoredLayer, BackdropSpec, DragSpec, EdgeSide, LayerContext, OpenChangeHandler,
    OverlayContentBuilder, TriggerMode,
};
use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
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

/// Semantic-action handler for overlay roots: Dismiss/Expand/
/// Collapse/Invoke drive the component's own open-change handler
/// (the same callback the layer dismissal paths use).
fn overlay_semantic_handler(
    on_open_change: Option<OpenChangeHandler>,
    open: Option<bool>,
) -> crate::semantic_actions::SemanticActionHandler {
    std::rc::Rc::new(move |action, _bounds, window, cx| {
        use crate::semantic_actions::{ActionError, SemanticAction};
        let Some(handler) = &on_open_change else {
            return Err(ActionError::Unsupported);
        };
        let target = match action {
            SemanticAction::Expand => Some(true),
            SemanticAction::Collapse | SemanticAction::Dismiss => Some(false),
            SemanticAction::Invoke => Some(!open.unwrap_or(false)),
            _ => None,
        };
        match target {
            Some(open) => {
                handler(open, DismissReason::Programmatic, window, cx);
                Ok(())
            }
            None => Err(ActionError::Unsupported),
        }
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

fn surface(theme: &Theme, radius: Radius) -> Div {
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

fn wrap_content(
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

fn slot_cell(slot: Slot) -> RefCell<Slot> {
    RefCell::new(slot)
}

fn resolve_slot(cell: &RefCell<Slot>, ctx: &LayerContext) -> Option<AnyElement> {
    let mut slot = cell.borrow_mut();
    if slot.is_empty() {
        None
    } else {
        Some(slot.resolve_ctx(ctx))
    }
}

/// Rich anchored popover: custom trigger, arbitrary content,
/// header/footer slots, adaptive placement, dismissal, motion,
/// effects, and focus/escape handling through the shared layer.
pub struct Popover {
    trigger: Slot,
    content: Slot,
    header: Slot,
    footer: Slot,
    config: PopoverConfig,
    open: Option<bool>,
    on_open_change: Option<OpenChangeHandler>,
    identity: Option<ElementId>,
    trigger_focus: Option<FocusHandle>,
    theme: Option<Theme>,
    accessibility: AccessibilityInfo,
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
            open: None,
            on_open_change: None,
            identity: None,
            trigger_focus: None,
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        };
        popover.config = popover.config.merged(crate::config::current().popover);
        if let Some(preset) = crate::config::current().popover_preset_name() {
            if let Some(config) = crate::config::current().popover_named(preset) {
                popover.config = popover.config.merged(config);
            }
        }
        popover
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

    /// Reusable configuration.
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
        let effect_cfg = self.config.effect;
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
            .and_then(|config| config.total_duration())
            .unwrap_or(Duration::from_millis(120));
        let mut overlay_cfg = self.config.overlay;
        let mut dismiss_cfg = self.config.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut overlay_cfg, &mut dismiss_cfg);
        let layer = AnchoredLayer::new(
            trigger_el,
            builder,
            overlay_cfg,
            dismiss_cfg,
            OverlayKind::Anchored,
            super::overlay_layer::LayerMode::Anchored,
        )
        .controlled(self.open, self.on_open_change.clone())
        .trigger_mode(self.config.trigger_mode)
        .trigger_focus(self.trigger_focus.clone())
        .id_hint(self.identity.clone())
        .theme(self.theme.clone())
        .stack_name("popover")
        .exit_duration(exit);
        crate::accessibility::wrap_accessible_with_actions(
            layer.into_any_element(),
            self.accessibility.clone(),
            self.trigger_focus.clone(),
            overlay_semantic_handler(self.on_open_change.clone(), self.open),
        )
    }
}

/// Reusable dialog configuration (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq)]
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
    pub effect: Option<EffectConfig>,
    /// Maximum width in logical px.
    pub max_width: Option<f32>,
    /// Maximum height in logical px.
    pub max_height: Option<f32>,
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
            max_width: None,
            max_height: None,
        }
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
    pub const fn effect(mut self, effect: EffectConfig) -> DialogConfig {
        self.effect = Some(effect);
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
        }
    }
}

/// Modal/non-modal dialog: title/description/header/body/footer/
/// actions slots, backdrop (tint + optional blur), focus trap with
/// restoration, escape/outside dismissal, enter/exit transitions.
pub struct Dialog {
    title: Option<gpui::SharedString>,
    description: Option<gpui::SharedString>,
    header: Slot,
    body: Slot,
    footer: Slot,
    actions: Slot,
    close_button: bool,
    trigger: Slot,
    config: DialogConfig,
    open: Option<bool>,
    on_open_change: Option<OpenChangeHandler>,
    identity: Option<ElementId>,
    trigger_focus: Option<FocusHandle>,
    focus_handles: Vec<FocusHandle>,
    theme: Option<Theme>,
    accessibility: AccessibilityInfo,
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
            open: None,
            on_open_change: None,
            identity: None,
            trigger_focus: None,
            focus_handles: Vec::new(),
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Dialog),
            kind: OverlayKind::ModalDialog,
        };
        dialog.config = dialog.config.merged(crate::config::current().dialog);
        if let Some(preset) = crate::config::current().dialog_preset_name() {
            if let Some(config) = crate::config::current().dialog_named(preset) {
                dialog.config = dialog.config.merged(config);
            }
        }
        dialog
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

    /// Reusable configuration.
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

fn backdrop_spec(config: &DialogConfig) -> Option<BackdropSpec> {
    if config.modal || config.backdrop_blur.is_some() {
        let mut tint = gpui::black();
        tint.a = config.backdrop_alpha.clamp(0.0, 1.0);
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
        let effect_cfg = self.config.effect;
        let max_w = self.config.max_width;
        let max_h = self.config.max_height;
        let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let mut col = surface(theme, Radius::Xl)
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
            .and_then(|config| config.total_duration())
            .unwrap_or(Duration::from_millis(150));
        let mut dismiss_cfg = self.config.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut OverlayConfig::new(), &mut dismiss_cfg);
        let layer = AnchoredLayer::new(
            trigger_el,
            builder,
            OverlayConfig::new(),
            dismiss_cfg,
            self.kind,
            super::overlay_layer::LayerMode::Center,
        )
        .backdrop(backdrop_spec(&self.config))
        .controlled(self.open, self.on_open_change.clone())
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
            self.accessibility.clone(),
            self.trigger_focus.clone(),
            overlay_semantic_handler(self.on_open_change.clone(), self.open),
        )
    }
}

/// Alert dialog: a Dialog preset with strict dismissal by default
/// and confirm/cancel actions. It never performs destructive work
/// itself — actions run only through user callbacks.
pub struct AlertDialog {
    dialog: Dialog,
    confirm_label: String,
    cancel_label: Option<String>,
    on_confirm: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    on_cancel: Option<Rc<dyn Fn(&mut Window, &mut App)>>,
    destructive: bool,
}

impl AlertDialog {
    /// New alert dialog (outside-click dismissal off by default).
    #[must_use]
    pub fn new() -> AlertDialog {
        let mut dialog = Dialog::new();
        dialog.config.dismiss = DismissConfig::strict().on_escape(true);
        dialog.kind = OverlayKind::AlertDialog;
        dialog.accessibility = AccessibilityInfo::for_role(SemanticRole::AlertDialog);
        dialog.close_button = false;
        AlertDialog {
            dialog,
            confirm_label: "OK".to_string(),
            cancel_label: None,
            on_confirm: None,
            on_cancel: None,
            destructive: false,
        }
    }

    /// Title text.
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> AlertDialog {
        self.dialog = self.dialog.title(title);
        self
    }

    /// Description text.
    #[must_use]
    pub fn description(mut self, description: impl Into<gpui::SharedString>) -> AlertDialog {
        self.dialog = self.dialog.description(description);
        self
    }

    /// Body content.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> AlertDialog {
        self.dialog = self.dialog.content(content);
        self
    }

    /// Confirm button label + handler (runs handler, then closes).
    #[must_use]
    pub fn confirm(
        mut self,
        label: impl Into<String>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> AlertDialog {
        self.confirm_label = label.into();
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    /// Cancel button label + handler (runs handler, then closes).
    #[must_use]
    pub fn cancel(
        mut self,
        label: impl Into<String>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> AlertDialog {
        self.cancel_label = Some(label.into());
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    /// Destructive confirm styling (does not execute anything itself).
    #[must_use]
    pub fn destructive(mut self, value: bool) -> AlertDialog {
        self.destructive = value;
        self
    }

    /// Reusable configuration.
    #[must_use]
    pub fn config(mut self, config: DialogConfig) -> AlertDialog {
        self.dialog = self.dialog.config(config);
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> AlertDialog {
        self.dialog = self.dialog.open(open);
        self
    }

    /// Open-change notification.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> AlertDialog {
        self.dialog = self.dialog.on_open_change(handler);
        self
    }

    /// Focus handles inside the dialog (trap order; first is initial).
    #[must_use]
    pub fn focus_handles(mut self, handles: Vec<FocusHandle>) -> AlertDialog {
        self.dialog = self.dialog.focus_handles(handles);
        self
    }

    /// Explicit identity.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> AlertDialog {
        self.dialog = self.dialog.id(id);
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> AlertDialog {
        self.dialog = self.dialog.key(key);
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> AlertDialog {
        self.dialog = self.dialog.theme(theme);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> AlertDialog {
        self.dialog = self.dialog.accessibility(config);
        self
    }
}

impl Default for AlertDialog {
    fn default() -> AlertDialog {
        AlertDialog::new()
    }
}

impl IntoElement for AlertDialog {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        let AlertDialog {
            mut dialog,
            confirm_label,
            cancel_label,
            on_confirm,
            on_cancel,
            destructive,
        } = self;
        let actions = Slot::context_factory(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let mut row = div()
                .flex()
                .flex_row()
                .justify_end()
                .gap(theme.tokens.spacing(2.0));
            if let Some(label) = &cancel_label {
                let actions = ctx.actions.clone();
                let label = label.clone();
                let cancel_handler = on_cancel.clone();
                row = row.child(
                    crate::components::button::Button::new(gpui::SharedString::from(label))
                        .variant(crate::components::button::ButtonVariant::Secondary)
                        .on_click(move |_event, window, cx| {
                            if let Some(handler) = &cancel_handler {
                                handler(window, cx);
                            }
                            actions.close(window, cx, DismissReason::ActionSelected);
                        })
                        .into_any_element(),
                );
            }
            let actions = ctx.actions.clone();
            let confirm_handler = on_confirm.clone();
            row = row.child(
                crate::components::button::Button::new(gpui::SharedString::from(
                    confirm_label.clone(),
                ))
                .variant(if destructive {
                    crate::components::button::ButtonVariant::Destructive
                } else {
                    crate::components::button::ButtonVariant::Solid
                })
                .on_click(move |_event, window, cx| {
                    if let Some(handler) = &confirm_handler {
                        handler(window, cx);
                    }
                    actions.close(window, cx, DismissReason::ActionSelected);
                })
                .into_any_element(),
            );
            row.into_any_element()
        });
        dialog.actions = actions;
        dialog.into_element()
    }
}

/// Reusable drawer configuration (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerConfig {
    /// Docked edge.
    pub side: EdgeSide,
    /// Panel width for left/right drawers (logical px).
    pub width: Option<f32>,
    /// Panel height for top/bottom drawers (logical px).
    pub height: Option<f32>,
    /// Modal (blocks background + traps focus when modal).
    pub modal: bool,
    /// Dismissal behaviour.
    pub dismiss: DismissConfig,
    /// Backdrop blur radius.
    pub backdrop_blur: Option<f32>,
    /// Backdrop tint alpha (0..=1).
    pub backdrop_alpha: f32,
    /// Enter animation.
    pub motion: Option<AnimationConfig>,
    /// Panel effect stack.
    pub effect: Option<EffectConfig>,
    /// Drag-to-dismiss / resize behaviour (`None` = no gesture
    /// handling). The spec's edge is overridden by `side` when the
    /// layer is built, so presets stay side-agnostic.
    pub drag: Option<DragSpec>,
}

impl Default for DrawerConfig {
    fn default() -> DrawerConfig {
        DrawerConfig::new()
    }
}

impl DrawerConfig {
    /// Defaults: right edge, modal, 320px width.
    #[must_use]
    pub const fn new() -> DrawerConfig {
        DrawerConfig {
            side: EdgeSide::Right,
            width: Some(320.0),
            height: None,
            modal: true,
            dismiss: DismissConfig::new(),
            backdrop_blur: None,
            backdrop_alpha: 0.55,
            motion: None,
            effect: None,
            drag: None,
        }
    }

    /// Docked edge.
    #[must_use]
    pub const fn side(mut self, side: EdgeSide) -> DrawerConfig {
        self.side = side;
        self
    }

    /// Panel width (logical px; left/right drawers).
    #[must_use]
    pub const fn width(mut self, value: f32) -> DrawerConfig {
        self.width = Some(value);
        self
    }

    /// Panel height (logical px; top/bottom sheets).
    #[must_use]
    pub const fn height(mut self, value: f32) -> DrawerConfig {
        self.height = Some(value);
        self
    }

    /// Modal switch.
    #[must_use]
    pub const fn modal(mut self, value: bool) -> DrawerConfig {
        self.modal = value;
        self
    }

    /// Dismissal behaviour.
    #[must_use]
    pub const fn dismiss(mut self, dismiss: DismissConfig) -> DrawerConfig {
        self.dismiss = dismiss;
        self
    }

    /// Backdrop blur radius.
    #[must_use]
    pub const fn backdrop_blur(mut self, radius: f32) -> DrawerConfig {
        self.backdrop_blur = Some(radius);
        self
    }

    /// Backdrop tint alpha.
    #[must_use]
    pub const fn backdrop_alpha(mut self, alpha: f32) -> DrawerConfig {
        self.backdrop_alpha = alpha;
        self
    }

    /// Enter animation.
    #[must_use]
    pub const fn motion(mut self, motion: AnimationConfig) -> DrawerConfig {
        self.motion = Some(motion);
        self
    }

    /// Panel effect stack.
    #[must_use]
    pub const fn effect(mut self, effect: EffectConfig) -> DrawerConfig {
        self.effect = Some(effect);
        self
    }

    /// Full drag-to-dismiss / resize spec (edge taken from `side`).
    #[must_use]
    pub const fn drag(mut self, drag: DragSpec) -> DrawerConfig {
        self.drag = Some(drag);
        self
    }

    /// Enable drag-to-dismiss with default thresholds for `side`.
    #[must_use]
    pub const fn drag_dismiss(mut self, value: bool) -> DrawerConfig {
        self.drag = if value {
            Some(DragSpec::new(self.side))
        } else {
            None
        };
        self
    }

    /// Enable edge-drag resizing (creates a drag spec if needed).
    #[must_use]
    pub const fn resizable(mut self, value: bool) -> DrawerConfig {
        let spec = match self.drag {
            Some(spec) => spec,
            None => DragSpec::new(self.side),
        };
        self.drag = Some(DragSpec {
            resizable: value,
            ..spec
        });
        self
    }

    /// Drag dismiss distance threshold (logical px).
    #[must_use]
    pub const fn drag_threshold_px(mut self, value: f32) -> DrawerConfig {
        let spec = match self.drag {
            Some(spec) => spec,
            None => DragSpec::new(self.side),
        };
        self.drag = Some(DragSpec {
            threshold_px: value,
            ..spec
        });
        self
    }

    /// Merge `other` over `self`.
    #[must_use]
    pub fn merged(self, other: DrawerConfig) -> DrawerConfig {
        DrawerConfig {
            side: other.side,
            width: other.width.or(self.width),
            height: other.height.or(self.height),
            modal: other.modal,
            dismiss: other.dismiss,
            backdrop_blur: other.backdrop_blur.or(self.backdrop_blur),
            backdrop_alpha: other.backdrop_alpha,
            motion: other.motion.or(self.motion),
            effect: other.effect.or(self.effect),
            drag: other.drag.or(self.drag),
        }
    }
}

/// Edge-docked drawer/sheet panel on the shared layer machinery.
pub struct Drawer {
    header: Slot,
    body: Slot,
    footer: Slot,
    close_button: bool,
    config: DrawerConfig,
    open: Option<bool>,
    on_open_change: Option<OpenChangeHandler>,
    identity: Option<ElementId>,
    trigger_focus: Option<FocusHandle>,
    focus_handles: Vec<FocusHandle>,
    theme: Option<Theme>,
    accessibility: AccessibilityInfo,
}

impl Drawer {
    /// New drawer (right edge by default).
    #[must_use]
    pub fn new() -> Drawer {
        let mut drawer = Drawer {
            header: Slot::Empty,
            body: Slot::Empty,
            footer: Slot::Empty,
            close_button: true,
            config: DrawerConfig::new(),
            open: None,
            on_open_change: None,
            identity: None,
            trigger_focus: None,
            focus_handles: Vec::new(),
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Dialog),
        };
        drawer.config = drawer.config.merged(crate::config::current().drawer);
        if let Some(preset) = crate::config::current().drawer_preset_name() {
            if let Some(config) = crate::config::current().drawer_named(preset) {
                drawer.config = drawer.config.merged(config);
            }
        }
        drawer
    }

    /// Header slot content.
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Drawer {
        self.header = Slot::element(header);
        self
    }

    /// Body content.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Drawer {
        self.body = Slot::element(content);
        self
    }

    /// Body slot.
    #[must_use]
    pub fn content_slot(mut self, content: Slot) -> Drawer {
        self.body = content;
        self
    }

    /// Footer slot content.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Drawer {
        self.footer = Slot::element(footer);
        self
    }

    /// Show the built-in close button in the header area.
    #[must_use]
    pub fn close_button(mut self, value: bool) -> Drawer {
        self.close_button = value;
        self
    }

    /// Enable drag-to-dismiss (swipe toward the docked edge).
    #[must_use]
    pub fn drag_dismiss(mut self, value: bool) -> Drawer {
        self.config = self.config.drag_dismiss(value);
        self
    }

    /// Enable edge-drag resizing of the panel thickness.
    #[must_use]
    pub fn resizable(mut self, value: bool) -> Drawer {
        self.config = self.config.resizable(value);
        self
    }

    /// Full drag/resize spec (edge taken from the drawer side).
    #[must_use]
    pub fn drag_spec(mut self, spec: DragSpec) -> Drawer {
        self.config = self.config.drag(spec);
        self
    }

    /// Reusable configuration.
    #[must_use]
    pub fn config(mut self, config: DrawerConfig) -> Drawer {
        self.config = self.config.merged(config);
        self
    }

    /// Named preset from the active config (`[drawers.<name>]`).
    #[must_use]
    pub fn preset(self, name: &str) -> Drawer {
        match crate::config::current().drawer_named(name) {
            Some(config) => self.config(config),
            None => self,
        }
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> Drawer {
        self.open = Some(open);
        self
    }

    /// Open-change notification.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> Drawer {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Explicit identity.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Drawer {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Drawer {
        self.identity = Some(key.into());
        self
    }

    /// Focus handles inside the panel (trap order when modal).
    #[must_use]
    pub fn focus_handles(mut self, handles: Vec<FocusHandle>) -> Drawer {
        self.focus_handles = handles;
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Drawer {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> Drawer {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Drawer {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Drawer {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Drawer {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

impl Default for Drawer {
    fn default() -> Drawer {
        Drawer::new()
    }
}

impl IntoElement for Drawer {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        let header = slot_cell(self.header);
        let body = slot_cell(self.body);
        let footer = slot_cell(self.footer);
        let close_button = self.close_button;
        let side = self.config.side;
        let width = self.config.width;
        let height = self.config.height;
        let motion_cfg = self.config.motion;
        let effect_cfg = self.config.effect;
        let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let mut col = surface(theme, Radius::None)
                .gap(theme.tokens.spacing(3.0))
                .p(theme.tokens.spacing(4.0));
            match side {
                EdgeSide::Left | EdgeSide::Right => {
                    col = col.w(px(ctx
                        .resize_size
                        .unwrap_or_else(|| width.unwrap_or(320.0))));
                }
                EdgeSide::Top | EdgeSide::Bottom => {
                    col = col.h(px(ctx
                        .resize_size
                        .unwrap_or_else(|| height.unwrap_or(240.0))));
                }
            }
            let mut header_row = div()
                .flex()
                .flex_row()
                .items_start()
                .justify_between()
                .gap(theme.tokens.spacing(3.0));
            if let Some(header) = resolve_slot(&header, ctx) {
                header_row = header_row.child(header);
            }
            if close_button {
                let actions = ctx.actions.clone();
                header_row = header_row.child(
                    crate::components::button::Button::new("✕")
                        .variant(crate::components::button::ButtonVariant::Ghost)
                        .size(crate::components::button::ButtonSize::Sm)
                        .on_click(move |_event, window, cx| {
                            actions.close(window, cx, DismissReason::Programmatic);
                        })
                        .into_any_element(),
                );
            }
            col = col.child(header_row);
            if let Some(body) = resolve_slot(&body, ctx) {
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
        let dialog_cfg = DialogConfig {
            backdrop_blur: self.config.backdrop_blur,
            backdrop_alpha: self.config.backdrop_alpha,
            ..DialogConfig::new()
        };
        let exit = motion_cfg
            .and_then(|config| config.total_duration())
            .unwrap_or(Duration::from_millis(150));
        let mut dismiss_cfg = self.config.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut OverlayConfig::new(), &mut dismiss_cfg);
        let layer = AnchoredLayer::new(
            div().into_any_element(),
            builder,
            OverlayConfig::new(),
            dismiss_cfg,
            OverlayKind::Drawer,
            super::overlay_layer::LayerMode::Edge(side),
        )
        .backdrop(backdrop_spec(&dialog_cfg))
        .controlled(self.open, self.on_open_change.clone())
        .trigger_focus(self.trigger_focus.clone())
        .focus_handles(self.focus_handles.clone())
        .trap(crate::focus::FocusTrapConfig::new().enabled(self.config.modal))
        .modal(self.config.modal)
        .id_hint(self.identity.clone())
        .theme(self.theme.clone())
        .stack_name("drawer")
        .drag(self.config.drag.map(|spec| DragSpec { edge: side, ..spec }))
        .exit_duration(exit);
        crate::accessibility::wrap_accessible_with_actions(
            layer.into_any_element(),
            self.accessibility.clone(),
            self.trigger_focus.clone(),
            overlay_semantic_handler(self.on_open_change.clone(), self.open),
        )
    }
}

/// Bottom/top sheet: same edge-panel component with a top/bottom
/// default side applied by callers via `.config(..side(..))`.
pub type Sheet = Drawer;

/// Sheet configuration alias (same fields as [`DrawerConfig`]).
pub type SheetConfig = DrawerConfig;

/// Reusable hover-card configuration (const-friendly; Rich,
/// interactive content with hover/focus intent delays).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoverCardConfig {
    /// Placement/collision + show/hide delays.
    pub overlay: OverlayConfig,
    /// Dismissal behaviour.
    pub dismiss: DismissConfig,
    /// Enter animation.
    pub motion: Option<AnimationConfig>,
    /// Surface effect stack.
    pub effect: Option<EffectConfig>,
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
        }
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
    pub const fn effect(mut self, effect: EffectConfig) -> HoverCardConfig {
        self.effect = Some(effect);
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
        }
    }
}

/// Interactive hover card: rich content with show/hide delays and
/// safe pointer travel from trigger (focus also reveals it).
pub struct HoverCard {
    trigger: Slot,
    content: Slot,
    config: HoverCardConfig,
    open: Option<bool>,
    on_open_change: Option<OpenChangeHandler>,
    identity: Option<ElementId>,
    trigger_focus: Option<FocusHandle>,
    theme: Option<Theme>,
    accessibility: AccessibilityInfo,
}

impl HoverCard {
    /// New hover card.
    #[must_use]
    pub fn new() -> HoverCard {
        let mut card = HoverCard {
            trigger: Slot::Empty,
            content: Slot::Empty,
            config: HoverCardConfig::new(),
            open: None,
            on_open_change: None,
            identity: None,
            trigger_focus: None,
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        };
        card.config = card.config.merged(crate::config::current().hover_card);
        if let Some(preset) = crate::config::current().hover_card_preset_name() {
            if let Some(config) = crate::config::current().hover_card_named(preset) {
                card.config = card.config.merged(config);
            }
        }
        card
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

    /// Reusable configuration.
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
        let effect_cfg = self.config.effect;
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
            .and_then(|config| config.total_duration())
            .unwrap_or(Duration::from_millis(120));
        let mut overlay_cfg = self.config.overlay;
        let mut dismiss_cfg = self.config.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut overlay_cfg, &mut dismiss_cfg);
        let layer = AnchoredLayer::new(
            trigger_el,
            builder,
            overlay_cfg,
            dismiss_cfg,
            OverlayKind::HoverCard,
            super::overlay_layer::LayerMode::Anchored,
        )
        .controlled(self.open, self.on_open_change.clone())
        .trigger_mode(TriggerMode::Hover)
        .trigger_focus(self.trigger_focus.clone())
        .id_hint(self.identity.clone())
        .theme(self.theme.clone())
        .stack_name("hover-card")
        .exit_duration(exit);
        crate::accessibility::wrap_accessible_with_actions(
            layer.into_any_element(),
            self.accessibility.clone(),
            self.trigger_focus.clone(),
            overlay_semantic_handler(self.on_open_change.clone(), self.open),
        )
    }
}
