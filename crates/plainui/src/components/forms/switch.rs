//! Switch (controlled on/off toggle).

use crate::components::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::prelude::FluentBuilder;
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

/// Switch change handler receiving the new on/off value.
pub type SwitchHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Switch::uncontrolled`].
#[derive(Clone, Debug)]
/// Toggle switch.
///
/// Minimal (controlled):
///
/// ```rust
/// use plainui::prelude::*;
/// let notifications = Switch::new("notifications", true).label("Notifications");
/// ```
///
/// Uncontrolled (state lives in a shared handle):
///
/// ```rust
/// use plainui::prelude::*;
/// let handle = SwitchHandle::new(false);
/// let notifications = Switch::uncontrolled("notifications", handle.clone())
///     .label("Notifications");
/// assert!(!handle.get());
/// ```
pub struct SwitchHandle(pub std::rc::Rc<std::cell::Cell<bool>>);

impl SwitchHandle {
    /// New handle with initial value.
    #[must_use]
    pub fn new(checked: bool) -> SwitchHandle {
        SwitchHandle(std::rc::Rc::new(std::cell::Cell::new(checked)))
    }

    /// Current value.
    #[must_use]
    pub fn get(&self) -> bool {
        self.0.get()
    }

    /// Set value.
    pub fn set(&self, checked: bool) {
        self.0.set(checked);
    }
}

/// Reusable switch configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SwitchConfig {
    /// Initial checked state.
    pub checked: Option<bool>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl SwitchConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> SwitchConfig {
        SwitchConfig {
            checked: None,
            disabled: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set checked.
    #[must_use]
    pub const fn checked(mut self, value: bool) -> SwitchConfig {
        self.checked = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> SwitchConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> SwitchConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> SwitchConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> SwitchConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> SwitchConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> SwitchConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> SwitchConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}
/// Toggle switch.
pub struct Switch {
    id: ElementId,
    theme: Option<Theme>,
    checked: bool,
    label: Option<gpui::SharedString>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<SwitchHandler>,
    handle: Option<SwitchHandle>,
    tooltip: Option<TooltipSpec>,
    styles: StyleProps,
    leading_slot: Option<AnyElement>,
    trailing_slot: Option<AnyElement>,
    on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    peer_id: Option<String>,
    label_position: crate::components::checkbox::LabelPosition,
    read_only: bool,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Switch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Switch")
            .field("checked", &self.checked)
            .field("label", &self.label)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Switch {
    /// New switch (controlled `checked` value).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Switch {
        let mut switch = Switch {
            id: id.into(),
            theme: None,
            checked,
            label: None,
            disabled: false,
            focus_handle: None,
            on_change: None,
            handle: None,
            tooltip: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Switch,
            ),
            leading_slot: None,
            trailing_slot: None,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            motion: None,
            effect: None,
            peer_id: None,
            label_position: crate::components::checkbox::LabelPosition::Trailing,
            read_only: false,
        };
        let defaults = crate::config::current().switch.clone();
        if let Some(v) = defaults.disabled {
            switch.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            switch.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            switch.effect = Some(*effect);
        }
        // The constructor's `checked` argument wins over the global
        // config (cleared here); styles/accessibility/custom_variant
        // from the global config are applied via `.config(..)`.
        let mut global = (*crate::config::current().switch).clone();
        global.checked = None;
        switch.config(global)
    }

    /// Uncontrolled switch backed by a shared [`SwitchHandle`].
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: SwitchHandle) -> Switch {
        Switch {
            handle: Some(handle),
            ..Switch::new(id, false)
        }
    }

    /// Hover tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> Switch {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }

    /// Reusable style overrides (merged over the component variant; see
    /// `plainui::style::Style`). May be called repeatedly; later calls win.
    #[must_use]
    pub fn style(mut self, style: Style) -> Switch {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Switch {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Switch {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Switch {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Switch {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Switch {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Switch {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`]
    /// (merged over the base style while disabled).
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Switch {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Switch {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Switch {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (pointer entered the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Switch {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-leave handler (pointer left the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Switch {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Automatic peer-state publishing id (checked/hover/focus/
    /// disabled published from the shared toggle behaviour).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> Switch {
        self.peer_id = Some(id.into());
        self
    }

    /// Apply a reusable [`SwitchConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config with `checked` cleared (the
    /// constructor argument wins); precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders.
    #[must_use]
    pub fn config(mut self, config: SwitchConfig) -> Switch {
        if let Some(v) = config.checked {
            self.checked = v;
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }
    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Switch {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Switch {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Switch {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Switch {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Switch {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> Switch {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Leading slot element (icon/decoration before the control glyph).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> Switch {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Trailing slot element (after the label).
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> Switch {
        self.trailing_slot = Some(element.into_any_element());
        self
    }

    /// Structural variant: label before/after the switch track.
    #[must_use]
    pub fn label_position(
        mut self,
        position: crate::components::checkbox::LabelPosition,
    ) -> Switch {
        self.label_position = position;
        self
    }

    /// Behavioral variant: read-only (activation reports no
    /// change).
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> Switch {
        self.read_only = read_only;
        self
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`): disabled /
    /// read-only / checked seed this switch (later builders
    /// override).
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> Switch {
        if let Some(preset) = crate::config::current().behavior_preset_named(name) {
            if let Some(disabled) = preset.disabled {
                self.disabled = disabled;
            }
            if let Some(read_only) = preset.read_only {
                self.read_only = read_only;
            }
            if let Some(checked) = preset.checked {
                self.checked = checked.is_checked();
            }
        }
        self
    }

    /// Adjacent label.
    #[must_use]
    pub fn label(mut self, label: impl Into<gpui::SharedString>) -> Switch {
        self.label = Some(label.into());
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Switch {
        self.disabled = disabled;
        self
    }

    /// Focus handle for keyboard activation.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Switch {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler receiving the new value.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Switch {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Switch {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // track + thumb assembly in one pass
    fn into_element(mut self) -> AnyElement {
        let comp_id = self.id.clone();
        let mut a11y_info = self.accessibility.clone();
        let a11y_focus = self.focus_handle.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let track_h = tokens.control_height(crate::tokens::ControlSize::Sm);
        let track_w = track_h * 1.75;
        // Single inset term drives the vertical centering, the
        // track padding, and the checked travel, so left/right
        // (and top/bottom) insets stay symmetric at any density:
        // knob = track_h - 2*inset, travel = track_w - knob - 2*inset.
        let inset = tokens.spacing(1.0);
        let knob_size = track_h - inset * 2.0;
        let checked = self.handle.as_ref().map_or(self.checked, SwitchHandle::get);
        a11y_info.checked = Some(checked);
        a11y_info.disabled = self.disabled;
        let (track_bg, knob_bg) = if self.disabled {
            (
                colors.get(SemanticColor::Disabled),
                colors.get(SemanticColor::Surface),
            )
        } else if checked {
            (colors.primary, colors.primary_foreground)
        } else {
            (colors.input_border, colors.get(SemanticColor::Surface))
        };
        let on_change = self.on_change.clone();
        let handle = self.handle.clone();
        // Shared toggle behaviour is the authoritative transition
        // (synced from props/handle each build).
        let behavior = {
            let tri = if checked {
                crate::interaction::TriState::Checked
            } else {
                crate::interaction::TriState::Unchecked
            };
            crate::interaction::ToggleBehavior::new(crate::interaction::ToggleBehaviorConfig {
                checked: if self.handle.is_none() {
                    Some(tri)
                } else {
                    None
                },
                default_checked: Some(tri),
                disabled: self.disabled,
                read_only: self.read_only,
                allow_indeterminate: false,
            })
        };
        let peer_id = self.peer_id.clone();
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = on_change.clone();
            let semantic_handle = handle.clone();
            let disabled = self.disabled;
            let peer_id = peer_id.clone();
            std::rc::Rc::new(move |action, _bounds, window, cx| {
                if disabled {
                    return Err(crate::semantic_actions::ActionError::Disabled);
                }
                match action {
                    crate::semantic_actions::SemanticAction::Invoke
                    | crate::semantic_actions::SemanticAction::Toggle => {
                        let Some(handler) = &handler else {
                            return Err(crate::semantic_actions::ActionError::Unsupported);
                        };
                        let mut behavior = behavior;
                        let next = behavior.handle_action(action)?;
                        if let Some(handle) = &semantic_handle {
                            handle.set(next.is_checked());
                        }
                        if let Some(peer) = &peer_id {
                            crate::responsive::update_peer_state(window, peer, |peer| {
                                peer.checked = next.is_checked();
                                peer.disabled = disabled;
                            });
                        }
                        handler(next.is_checked(), window, cx);
                        Ok(())
                    }
                    _ => Err(crate::semantic_actions::ActionError::Unsupported),
                }
            })
        };

        let leading_el = self
            .leading_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());
        let label_before_el: Option<gpui::AnyElement> = if self.label_position
            == crate::components::checkbox::LabelPosition::Leading
            && let Some(label) = &self.label
        {
            Some(
                div()
                    .typography_token(
                        tokens,
                        TextSize::Base,
                        Weight::Normal,
                        crate::tokens::LineHeight::Snug,
                    )
                    .text_theme(
                        &theme,
                        if self.disabled {
                            SemanticColor::DisabledForeground
                        } else {
                            SemanticColor::Foreground
                        },
                    )
                    .child(label.clone())
                    .into_any_element(),
            )
        } else {
            None
        };
        let track_hover_bg: gpui::Hsla = if self.disabled {
            track_bg
        } else {
            colors.hover_over(track_bg)
        };
        let mut element = div()
            .id(self.id.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded_token(tokens, Radius::Sm)
            .cursor(if self.disabled {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::PointingHand
            })
            .children(leading_el)
            .children(label_before_el)
            .child(
                div()
                    .w(track_w)
                    .h(track_h)
                    .flex()
                    .items_center()
                    .px(inset)
                    .rounded_token(tokens, Radius::Full)
                    .bg(track_bg)
                    .hover(move |style| style.bg(track_hover_bg))
                    .child(
                        div()
                            .size(knob_size)
                            .rounded_token(tokens, Radius::Full)
                            .bg(knob_bg)
                            .when(checked, |this| this.ml(track_w - knob_size - inset * 2.0)),
                    ),
            );
        if self.label_position == crate::components::checkbox::LabelPosition::Trailing
            && let Some(label) = &self.label
        {
            element = element.child(
                div()
                    .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                    .text_theme(
                        &theme,
                        if self.disabled {
                            SemanticColor::DisabledForeground
                        } else {
                            SemanticColor::Foreground
                        },
                    )
                    .child(label.clone()),
            );
        }
        if let Some(trailing) = self.trailing_slot.take() {
            element = element.child(div().flex().items_center().child(trailing));
        }
        if !self.disabled {
            if let Some(handle) = &self.focus_handle {
                element = element.track_focus(handle).tab_stop(true);
                let ring = colors.focus_ring;
                element = element.focus(move |style| style.border_color(ring));
            }
            if let Some(handler) = on_change {
                let click_peer = peer_id.clone();
                let click_disabled = self.disabled;
                element = element.on_click(move |_event: &ClickEvent, window, cx| {
                    let mut behavior = behavior;
                    if let Some(next) = behavior.toggle() {
                        if let Some(handle) = &handle {
                            handle.set(next.is_checked());
                        }
                        if let Some(peer) = &click_peer {
                            crate::responsive::update_peer_state(window, peer, |peer| {
                                peer.checked = next.is_checked();
                                peer.disabled = click_disabled;
                            });
                        }
                        handler(next.is_checked(), window, cx);
                    }
                });
            }
        }
        let element = self.styles.apply_all(element, &theme, self.disabled);
        let mut element = self.styles.apply_active(element, &theme, self.disabled);
        if (self.on_mouse_enter.is_some()
            || self.on_mouse_leave.is_some()
            || self.peer_id.is_some())
            && !self.disabled
        {
            let enter_handler = self.on_mouse_enter.clone();
            let leave_handler = self.on_mouse_leave.clone();
            let hover_peer = self.peer_id.clone();
            element = element.on_hover(move |hovered, window, cx| {
                if let Some(peer) = &hover_peer {
                    crate::responsive::update_peer_state(window, peer, |peer| {
                        peer.hovered = *hovered;
                    });
                }
                if *hovered {
                    if let Some(handler) = &enter_handler {
                        handler(window, cx);
                    }
                } else if let Some(handler) = &leave_handler {
                    handler(window, cx);
                }
            });
        }
        if let Some(handle) = &self.focus_handle
            && (self.on_focus.is_some() || self.on_blur.is_some() || self.peer_id.is_some())
        {
            let focus_peer = self.peer_id.clone();
            let on_focus = match (&self.on_focus, &focus_peer) {
                (Some(handler), Some(peer)) => {
                    let handler = handler.clone();
                    let peer = peer.clone();
                    Some(std::rc::Rc::new(move |window: &mut Window, cx: &mut App| {
                        crate::responsive::update_peer_state(window, &peer, |peer| {
                            peer.focused = true;
                            peer.focus_visible = true;
                        });
                        handler(window, cx);
                    })
                        as crate::components::focus_watcher::FocusHandler)
                }
                (Some(handler), None) => Some(handler.clone()),
                (None, Some(peer)) => {
                    let peer = peer.clone();
                    Some(std::rc::Rc::new(move |window: &mut Window, _cx: &mut App| {
                        crate::responsive::update_peer_state(window, &peer, |peer| {
                            peer.focused = true;
                            peer.focus_visible = true;
                        });
                    })
                        as crate::components::focus_watcher::FocusHandler)
                }
                (None, None) => None,
            };
            let focus_peer_blur = self.peer_id.clone();
            let on_blur = match (&self.on_blur, &focus_peer_blur) {
                (Some(handler), Some(peer)) => {
                    let handler = handler.clone();
                    let peer = peer.clone();
                    Some(std::rc::Rc::new(move |window: &mut Window, cx: &mut App| {
                        crate::responsive::update_peer_state(window, &peer, |peer| {
                            peer.focused = false;
                            peer.focus_visible = false;
                        });
                        handler(window, cx);
                    })
                        as crate::components::focus_watcher::FocusHandler)
                }
                (Some(handler), None) => Some(handler.clone()),
                (None, Some(peer)) => {
                    let peer = peer.clone();
                    Some(std::rc::Rc::new(move |window: &mut Window, _cx: &mut App| {
                        crate::responsive::update_peer_state(window, &peer, |peer| {
                            peer.focused = false;
                            peer.focus_visible = false;
                        });
                    })
                        as crate::components::focus_watcher::FocusHandler)
                }
                (None, None) => None,
            };
            element = crate::components::focus_watcher::wrap_focus(
                element.into_any_element(),
                (self.id.clone(), "focus").into(),
                handle.clone(),
                on_focus,
                on_blur,
            );
        }
        let wrapped = match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger(
                (self.id.clone(), "tooltip").into(),
                self.theme.clone(),
                self.focus_handle.clone(),
                spec,
                element.into_any_element(),
            )
            .into_any_element(),
            None => element.into_any_element(),
        };
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                wrapped,
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}

impl SwitchConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> SwitchConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SwitchConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for SwitchConfig {
    fn merged(self, other: SwitchConfig) -> SwitchConfig {
        SwitchConfig {
            checked: other.checked.or(self.checked),
            disabled: other.disabled.or(self.disabled),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{ParentElement, TestAppContext, point, px};
    use std::cell::Cell;
    use std::rc::Rc;

    #[test]
    fn handle_shares_uncontrolled_state() {
        let handle = SwitchHandle::new(false);
        let clone = handle.clone();
        assert!(!clone.get());
        handle.set(true);
        assert!(clone.get());
    }

    struct Root {
        seen: Rc<Cell<Option<bool>>>,
    }

    impl gpui::Render for Root {
        fn render(
            &mut self,
            _window: &mut Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let seen = self.seen.clone();
            div()
                .size_full()
                .child(Switch::new("sw", false).on_change(move |value, _w, _cx| {
                    seen.set(Some(value));
                }))
        }
    }

    #[gpui::test]
    fn click_toggles_switch(cx: &mut TestAppContext) {
        let seen = Rc::new(Cell::new(None));
        let (_root, cx) = cx.add_window_view(|_window, _cx| Root { seen: seen.clone() });
        cx.simulate_click(point(px(20.0), px(14.0)), gpui::Modifiers::default());
        assert_eq!(seen.get(), Some(true));
    }
}
