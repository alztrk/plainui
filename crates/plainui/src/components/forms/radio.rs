//! Radio button and radio group (controlled selection).

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, Hsla, InteractiveElement,
    IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

/// Change handler receiving the newly selected value.
pub type ValueChangeHandler<V> = Rc<dyn Fn(V, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`RadioGroup::uncontrolled`].
#[derive(Debug)]
pub struct RadioGroupHandle<V>(pub Rc<std::cell::RefCell<V>>);

impl<V: Clone> RadioGroupHandle<V> {
    /// New handle holding `value`.
    #[must_use]
    pub fn new(value: V) -> RadioGroupHandle<V> {
        RadioGroupHandle(Rc::new(std::cell::RefCell::new(value)))
    }

    /// Current selected value.
    #[must_use]
    pub fn get(&self) -> V {
        self.0.borrow().clone()
    }

    /// Set the selected value.
    pub fn set(&self, value: V) {
        *self.0.borrow_mut() = value;
    }
}

impl<V: Clone> Clone for RadioGroupHandle<V> {
    fn clone(&self) -> Self {
        RadioGroupHandle(self.0.clone())
    }
}

/// Reusable radio configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RadioConfig {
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

impl RadioConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> RadioConfig {
        RadioConfig {
            disabled: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> RadioConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> RadioConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> RadioConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> RadioConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> RadioConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> RadioConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> RadioConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}
/// A single radio option: outer ring + inner dot when selected.
pub struct RadioButton<V> {
    id: ElementId,
    theme: Option<Theme>,
    value: V,
    selected: bool,
    label: Option<gpui::SharedString>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_select: Option<ValueChangeHandler<V>>,
    styles: StyleProps,
    leading_slot: Option<AnyElement>,
    trailing_slot: Option<AnyElement>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    peer_id: Option<String>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl<V> std::fmt::Debug for RadioButton<V>
where
    V: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RadioButton")
            .field("value", &self.value)
            .field("selected", &self.selected)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl<V> RadioButton<V> {
    /// New radio button with the given value identity.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: V, selected: bool) -> RadioButton<V> {
        let mut radio = RadioButton {
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::RadioButton,
            ),
            leading_slot: None,
            trailing_slot: None,
            id: id.into(),
            theme: None,
            value,
            selected,
            label: None,
            disabled: false,
            focus_handle: None,
            on_select: None,
            motion: None,
            effect: None,
            peer_id: None,
        };
        let defaults = crate::config::current().radio.clone();
        if let Some(v) = defaults.disabled {
            radio.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            radio.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            radio.effect = Some(*effect);
        }
        radio.config((*crate::config::current().radio).clone())
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> RadioButton<V> {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> RadioButton<V> {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> RadioButton<V> {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> RadioButton<V> {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> RadioButton<V> {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> RadioButton<V> {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> RadioButton<V> {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> RadioButton<V> {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`RadioConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: RadioConfig) -> RadioButton<V> {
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
    pub fn theme(mut self, theme: Theme) -> RadioButton<V> {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> RadioButton<V> {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> RadioButton<V> {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> RadioButton<V> {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> RadioButton<V> {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> RadioButton<V> {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Leading slot content (before the ring).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> RadioButton<V> {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Trailing slot content (after the label).
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> RadioButton<V> {
        self.trailing_slot = Some(element.into_any_element());
        self
    }

    /// Adjacent label.
    #[must_use]
    pub fn label(mut self, label: impl Into<gpui::SharedString>) -> RadioButton<V> {
        self.label = Some(label.into());
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> RadioButton<V> {
        self.disabled = disabled;
        self
    }

    /// Focus handle (keyboard activation via GPUI keyboard clicks).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> RadioButton<V> {
        self.focus_handle = Some(handle);
        self
    }

    /// Automatic peer-state publishing id (checked/selected
    /// published on activation; disabled published with it).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> RadioButton<V> {
        self.peer_id = Some(id.into());
        self
    }

    /// Selection handler receiving this option's value.
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(V, &mut Window, &mut App) + 'static,
    ) -> RadioButton<V>
    where
        V: Clone,
    {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl<V> IntoElement for RadioButton<V>
where
    V: Clone + 'static,
{
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // disc + label assembly in one pass
    fn into_element(mut self) -> AnyElement {
        let comp_id = self.id.clone();
        let mut a11y_info = self.accessibility.clone();
        a11y_info.selected = Some(self.selected);
        a11y_info.checked = Some(self.selected);
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let leading_el = self
            .leading_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let outer: Hsla = if self.disabled {
            colors.get(SemanticColor::Border)
        } else if self.selected {
            colors.primary
        } else {
            colors.input_border
        };
        let dot_bg: Hsla = if self.disabled {
            colors.get(SemanticColor::DisabledForeground)
        } else {
            colors.primary
        };
        let ring_px = tokens.icon_size(crate::tokens::IconSize::Lg);
        let dot_px = ring_px * 0.5;
        let value = self.value.clone();
        let on_select = self.on_select.clone();
        // Single-item shared selection behaviour (required):
        // every activation path (click + semantic) selects
        // through it; disabled blocks before the handler.
        let mut selection = crate::interaction::SelectionBehavior::new(1).required(true);
        selection.sync_selected(Some(0));
        if self.disabled {
            selection.set_disabled(0, true);
        }
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = on_select.clone();
            let semantic_value = value.clone();
            let selection = selection.clone();
            let semantic_peer = self.peer_id.clone();
            std::rc::Rc::new(move |action, _bounds, window, cx| {
                use crate::semantic_actions::SemanticAction;
                let action = match action {
                    SemanticAction::AddToSelection => SemanticAction::Select,
                    other => other,
                };
                let mut selection = selection.clone();
                selection.handle_select(0, action)?;
                if let Some(peer) = &semantic_peer {
                    crate::responsive::update_peer_state(window, peer, |peer| {
                        peer.checked = true;
                        peer.selected = true;
                    });
                }
                let Some(handler) = &handler else {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                };
                handler(semantic_value.clone(), window, cx);
                Ok(())
            })
        };

        let ring_hover_bg: Hsla = if self.disabled {
            colors.get(SemanticColor::Input)
        } else {
            colors.hover_over(colors.get(SemanticColor::Input))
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
            .child(
                div()
                    .size(ring_px)
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_token(tokens, Radius::Full)
                    .border_2()
                    .border_color(outer)
                    .bg(colors.get(SemanticColor::Input))
                    .hover(move |style| style.bg(ring_hover_bg))
                    .child(div().size(dot_px).rounded_token(tokens, Radius::Full).bg(
                        if self.selected {
                            dot_bg
                        } else {
                            Hsla { a: 0.0, ..dot_bg }
                        },
                    )),
            );
        if let Some(label) = &self.label {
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
            if let Some(handler) = on_select {
                let value = value.clone();
                let selection = selection.clone();
                let click_peer = self.peer_id.clone();
                element = element.on_click(move |_event: &ClickEvent, window, cx| {
                    let mut selection = selection.clone();
                    let _ = selection.select(0);
                    if let Some(peer) = &click_peer {
                        crate::responsive::update_peer_state(window, peer, |peer| {
                            peer.checked = true;
                            peer.selected = true;
                        });
                    }
                    handler(value.clone(), window, cx);
                });
            }
        }
        let element = self.styles.apply_all(element, &theme, self.disabled);
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                self.styles
                    .apply_active(element, &theme, self.disabled)
                    .into_any_element(),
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

/// A vertical group of radio options sharing one controlled value.
pub struct RadioGroup<V> {
    theme: Option<Theme>,
    selected: V,
    handle: Option<RadioGroupHandle<V>>,
    options: Vec<(ElementId, V, gpui::SharedString)>,
    disabled: bool,
    on_change: Option<ValueChangeHandler<V>>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    peer_id: Option<String>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl<V> RadioGroup<V> {
    /// New group with the currently selected value.
    #[must_use]
    pub fn new(selected: V) -> RadioGroup<V> {
        let mut group = RadioGroup {
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::RadioGroup,
            ),
            theme: None,
            selected,
            handle: None,
            options: Vec::new(),
            disabled: false,
            on_change: None,
            identity: None,
            motion: None,
            effect: None,
            peer_id: None,
        };
        let defaults = crate::config::current().radio.clone();
        if let Some(v) = defaults.disabled {
            group.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            group.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            group.effect = Some(*effect);
        }
        group.config((*crate::config::current().radio).clone())
    }

    /// Uncontrolled group backed by a shared [`RadioGroupHandle`]:
    /// clicks/keyboard selection write through the handle (and
    /// still fire `on_change` when set); rendering reads the
    /// handle's current value.
    #[must_use]
    pub fn uncontrolled(handle: RadioGroupHandle<V>) -> RadioGroup<V>
    where
        V: Clone,
    {
        let selected = handle.get();
        RadioGroup {
            handle: Some(handle),
            ..RadioGroup::new(selected)
        }
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> RadioGroup<V> {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> RadioGroup<V> {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> RadioGroup<V> {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> RadioGroup<V> {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> RadioGroup<V> {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> RadioGroup<V> {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> RadioGroup<V> {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> RadioGroup<V> {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`RadioConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: RadioConfig) -> RadioGroup<V> {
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
    pub fn theme(mut self, theme: Theme) -> RadioGroup<V> {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> RadioGroup<V> {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> RadioGroup<V> {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> RadioGroup<V> {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> RadioGroup<V> {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> RadioGroup<V> {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Explicit element identity for config-level motion/effect
    /// state (defaults to structural (positional) identity; set this when several instances of
    /// this component carry motion/effect).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> RadioGroup<V> {
        self.identity = Some(id.into());
        self
    }
    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`; prefer keys in dynamic lists so
    /// identity survives reordering).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> RadioGroup<V> {
        self.identity = Some(key.into());
        self
    }

    /// Add an option. `id` must be unique among interactive siblings.
    #[must_use]
    pub fn option(
        mut self,
        id: impl Into<ElementId>,
        value: V,
        label: impl Into<gpui::SharedString>,
    ) -> RadioGroup<V> {
        self.options.push((id.into(), value, label.into()));
        self
    }

    /// Automatic peer-state publishing id, forwarded to every
    /// option and published on group selection changes.
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> RadioGroup<V> {
        self.peer_id = Some(id.into());
        self
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`): disabled seeds
    /// the whole group (later builders override).
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> RadioGroup<V> {
        if let Some(preset) = crate::config::current().behavior_preset_named(name)
            && let Some(disabled) = preset.disabled
        {
            self.disabled = disabled;
        }
        self
    }

    /// Disable the whole group.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> RadioGroup<V> {
        self.disabled = disabled;
        self
    }

    /// Change handler receiving the newly selected value.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(V, &mut Window, &mut App) + 'static,
    ) -> RadioGroup<V> {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl<V> IntoElement for RadioGroup<V>
where
    V: PartialEq + Clone + 'static,
{
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let mut a11y_info = self.accessibility.clone();
        a11y_info.selection_required = true;
        let a11y_focus: Option<gpui::FocusHandle> = None;
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        // Shared selection behaviour over the group options:
        // the controlled value (or the uncontrolled handle's
        // current value) is synced in; clicks and semantic
        // selects go through required single-select.
        let effective_selected = match &self.handle {
            Some(handle) => handle.get(),
            None => self.selected.clone(),
        };
        let selected_index = self
            .options
            .iter()
            .position(|(_id, value, _label)| value == &effective_selected);
        let mut selection =
            crate::interaction::SelectionBehavior::new(self.options.len()).required(true);
        selection.sync_selected(selected_index);
        if self.disabled {
            for index in 0..self.options.len() {
                selection.set_disabled(index, true);
            }
        }
        let mut column = div().flex().flex_col().gap(theme.tokens.spacing(2.0));
        for (index, (id, value, label)) in self.options.into_iter().enumerate() {
            let selected = selection.is_selected(index);
            let mut radio = RadioButton::new(id, value.clone(), selected)
                .theme(resolve_theme(self.theme.clone()))
                .label(label)
                .disabled(self.disabled);
            if let Some(peer_id) = &self.peer_id {
                radio = radio.peer_id(peer_id.clone());
            }
            if let Some(handler) = &self.on_change {
                let handler = handler.clone();
                let handle = self.handle.clone();
                let option_selection = selection.clone();
                radio = radio.on_select(move |value, window, cx| {
                    let mut option_selection = option_selection.clone();
                    if matches!(
                        option_selection
                            .handle_select(index, crate::semantic_actions::SemanticAction::Select),
                        Ok(true)
                    ) {
                        if let Some(handle) = &handle {
                            handle.set(value.clone());
                        }
                        handler(value, window, cx);
                    }
                });
            } else if let Some(handle) = &self.handle {
                let handle = handle.clone();
                let option_selection = selection.clone();
                radio = radio.on_select(move |value, _window, _cx| {
                    let mut option_selection = option_selection.clone();
                    if matches!(
                        option_selection
                            .handle_select(index, crate::semantic_actions::SemanticAction::Select),
                        Ok(true)
                    ) {
                        handle.set(value);
                    }
                });
            }
            column = column.child(radio);
        }
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                self.styles
                    .apply_all(column, &theme, self.disabled)
                    .into_any_element(),
                comp_id.as_ref(),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
        )
    }
}

impl RadioConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> RadioConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for RadioConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for RadioConfig {
    fn merged(self, other: RadioConfig) -> RadioConfig {
        RadioConfig {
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
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Root {
        chosen: Rc<RefCell<Option<&'static str>>>,
    }

    impl gpui::Render for Root {
        fn render(
            &mut self,
            _window: &mut Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let chosen = self.chosen.clone();
            div().size_full().child(
                RadioGroup::new("a")
                    .option("ra", "a", "Alpha")
                    .option("rb", "b", "Beta")
                    .on_change(move |value, _window, _cx| {
                        *chosen.borrow_mut() = Some(match value {
                            "a" => "a",
                            _ => "b",
                        });
                    }),
            )
        }
    }

    #[gpui::test]
    fn selecting_second_option_reports_value(cx: &mut TestAppContext) {
        let chosen = Rc::new(RefCell::new(None));
        let (_root, cx) = cx.add_window_view(|_window, _cx| Root {
            chosen: chosen.clone(),
        });
        // Second option is below the first (24px ring + 8px gap).
        cx.simulate_click(point(px(12.0), px(44.0)), gpui::Modifiers::default());
        assert_eq!(*chosen.borrow(), Some("b"));
    }
}
