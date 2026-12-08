//! Select: controlled dropdown over a typed option list.
//!
//! The open/closed state is controlled (`open` + `on_open_change`);
//! selection is controlled (`value` + `on_change`). The panel is a
//! GPUI deferred + anchored element below the trigger. Keyboard:
//! with a focus handle, ArrowUp/Down move the highlight, Enter
//! selects, Escape closes.

use crate::components::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, Hsla, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

/// Select change handler receiving the newly selected value.
pub type SelectHandler<V> = Rc<dyn Fn(V, &mut Window, &mut App) + 'static>;
/// Open-state handler receiving the new open value.
pub type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Highlight-change handler receiving the new highlight index.
pub type HighlightHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Reusable select configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
/// Controlled select dropdown.
pub struct SelectConfig {
    /// Placeholder text.
    pub placeholder: Option<&'static str>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Static tooltip definition.
    pub tooltip: Option<crate::components::tooltip::TooltipConfig>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<crate::effects::EffectConfig>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
    /// Popup placement/collision configuration.
    pub overlay: crate::overlay::OverlayConfig,
    /// Popup dismissal behaviour.
    pub dismiss: crate::overlay::DismissConfig,
}

impl SelectConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> SelectConfig {
        SelectConfig {
            placeholder: None,
            disabled: None,
            tooltip: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            overlay: crate::overlay::OverlayConfig::new()
                .preferred(crate::overlay::OverlayPlacement::BottomStart)
                .gap_px(4.0),
            dismiss: crate::overlay::DismissConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set placeholder.
    #[must_use]
    pub const fn placeholder(mut self, value: &'static str) -> SelectConfig {
        self.placeholder = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> SelectConfig {
        self.disabled = Some(value);
        self
    }

    /// Set tooltip.
    #[must_use]
    pub const fn tooltip(
        mut self,
        value: crate::components::tooltip::TooltipConfig,
    ) -> SelectConfig {
        self.tooltip = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> SelectConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> SelectConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> SelectConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub const fn effect(mut self, effect: crate::effects::EffectConfig) -> SelectConfig {
        self.effect = Some(effect);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> SelectConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> SelectConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(effect);
        }
        self
    }

    /// Popup placement/collision configuration.
    #[must_use]
    pub const fn overlay(mut self, overlay: crate::overlay::OverlayConfig) -> SelectConfig {
        self.overlay = overlay;
        self
    }

    /// Preferred popup placement.
    #[must_use]
    pub const fn placement(mut self, placement: crate::overlay::OverlayPlacement) -> SelectConfig {
        self.overlay = self.overlay.preferred(placement);
        self
    }

    /// Popup dismissal behaviour.
    #[must_use]
    pub const fn dismiss(mut self, dismiss: crate::overlay::DismissConfig) -> SelectConfig {
        self.dismiss = dismiss;
        self
    }
}
/// Controlled select dropdown.
pub struct Select<V> {
    id: ElementId,
    theme: Option<Theme>,
    value: Option<V>,
    placeholder: gpui::SharedString,
    options: Vec<(V, gpui::SharedString)>,
    open: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<SelectHandler<V>>,
    on_open_change: Option<OpenHandler>,
    highlighted: Option<usize>,
    on_highlight_change: Option<HighlightHandler>,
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
    accessibility: crate::accessibility::AccessibilityInfo,
    overlay: crate::overlay::OverlayConfig,
    dismiss: crate::overlay::DismissConfig,
    disabled_values: Vec<V>,
    peer_id: Option<String>,
    wrap_navigation: bool,
    typeahead_enabled: bool,
}

impl<V> std::fmt::Debug for Select<V>
where
    V: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Select")
            .field("value", &self.value)
            .field("options", &self.options.len())
            .field("open", &self.open)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl<V> Select<V> {
    /// New select. `value` is the current selection (or `None`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: Option<V>) -> Select<V> {
        let mut select = Select {
            id: id.into(),
            theme: None,
            value,
            placeholder: "Select…".into(),
            options: Vec::new(),
            open: false,
            disabled: false,
            focus_handle: None,
            on_change: None,
            on_open_change: None,
            highlighted: None,
            on_highlight_change: None,
            tooltip: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::ComboBox,
            ),
            leading_slot: None,
            trailing_slot: None,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            motion: None,
            effect: None,
            overlay: crate::overlay::OverlayConfig::new()
                .preferred(crate::overlay::OverlayPlacement::BottomStart)
                .gap_px(4.0),
            dismiss: crate::overlay::DismissConfig::new(),
            disabled_values: Vec::new(),
            peer_id: None,
            wrap_navigation: true,
            typeahead_enabled: true,
        };
        let defaults = crate::config::current().select;
        if let Some(placeholder) = defaults.placeholder {
            select.placeholder = placeholder.into();
        }
        if let Some(v) = defaults.disabled {
            select.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            select.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            select.effect = Some(effect);
        }
        if defaults.overlay != crate::overlay::OverlayConfig::default() {
            select.overlay = defaults.overlay;
        }
        if defaults.dismiss != crate::overlay::DismissConfig::new() {
            select.dismiss = defaults.dismiss;
        }
        if let Some(preset) = crate::config::current().select_preset_name() {
            if let Some(preset_config) = crate::config::current().select_named(preset) {
                select.overlay = preset_config.overlay;
                select.dismiss = preset_config.dismiss;
            }
        }
        select
    }

    /// Hover/focus tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> Select<V> {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> Select<V> {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Select<V> {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Select<V> {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Select<V> {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Select<V> {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Select<V> {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Select<V> {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Select<V> {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Select<V> {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Select<V> {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Select<V> {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-leave handler (suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Select<V> {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Apply a reusable [`SelectConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: SelectConfig) -> Select<V> {
        if let Some(v) = config.placeholder {
            self.placeholder = v.into();
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.tooltip {
            self.tooltip = Some(crate::components::tooltip::TooltipSpec::from_static(v));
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
            self.effect = Some(effect);
        }
        self
    }
    /// Mark one option value as disabled (skipped by keyboard, not clickable).
    #[must_use]
    pub fn disabled_option(mut self, value: V) -> Select<V> {
        self.disabled_values.push(value);
        self
    }

    /// Mark several option values as disabled.
    #[must_use]
    pub fn disabled_options(mut self, values: impl IntoIterator<Item = V>) -> Select<V> {
        self.disabled_values.extend(values);
        self
    }

    /// Popup placement/collision configuration.
    #[must_use]
    pub fn overlay(mut self, overlay: crate::overlay::OverlayConfig) -> Select<V> {
        self.overlay = overlay;
        self
    }

    /// Preferred popup placement.
    #[must_use]
    pub fn placement(mut self, placement: crate::overlay::OverlayPlacement) -> Select<V> {
        self.overlay = self.overlay.preferred(placement);
        self
    }

    /// Popup dismissal behaviour.
    #[must_use]
    pub fn dismiss(mut self, dismiss: crate::overlay::DismissConfig) -> Select<V> {
        self.dismiss = dismiss;
        self
    }

    /// Named preset from the active config (`[selects.<name>]`).
    #[must_use]
    pub fn preset(self, name: &str) -> Select<V> {
        match crate::config::current().select_named(name) {
            Some(config) => {
                let mut select = self;
                select.overlay = config.overlay;
                select.dismiss = config.dismiss;
                select
            }
            None => self,
        }
    }
    /// Leading slot element (icon/decoration before the selected label).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> Select<V> {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Trailing slot element (after the label, before the chevron).
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> Select<V> {
        self.trailing_slot = Some(element.into_any_element());
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Select<V> {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Select<V> {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Select<V> {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Select<V> {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Select<V> {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> Select<V> {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Placeholder shown with no selection.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<gpui::SharedString>) -> Select<V> {
        self.placeholder = placeholder.into();
        self
    }

    /// Add an option.
    #[must_use]
    pub fn option(mut self, value: V, label: impl Into<gpui::SharedString>) -> Select<V> {
        self.options.push((value, label.into()));
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> Select<V> {
        self.open = open;
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Select<V> {
        self.disabled = disabled;
        self
    }

    /// Behavioral variant: keyboard navigation wraps at the
    /// ends (default true, shared `SelectionBehavior`).
    #[must_use]
    pub fn wrap_navigation(mut self, wrap: bool) -> Select<V> {
        self.wrap_navigation = wrap;
        self
    }

    /// Behavioral variant: single-character typeahead
    /// (default true).
    #[must_use]
    pub fn typeahead(mut self, enabled: bool) -> Select<V> {
        self.typeahead_enabled = enabled;
        self
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`): wrap/disabled
    /// seed this select (later builders override).
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> Select<V> {
        if let Some(preset) = crate::config::current().behavior_preset_named(name) {
            if let Some(wrap) = preset.wrap {
                self.wrap_navigation = wrap;
            }
            if let Some(disabled) = preset.disabled {
                self.disabled = disabled;
            }
        }
        self
    }

    /// Automatic peer-state publishing id (open/selected/
    /// disabled published from trigger, keyboard, and option
    /// activation paths).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> Select<V> {
        self.peer_id = Some(id.into());
        self
    }

    /// Focus handle enabling keyboard open/navigation/selection.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Select<V> {
        self.focus_handle = Some(handle);
        self
    }

    /// Selection handler.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(V, &mut Window, &mut App) + 'static) -> Select<V> {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Controlled keyboard highlight index (`None` = selected option).
    #[must_use]
    pub fn highlighted(mut self, highlighted: Option<usize>) -> Select<V> {
        self.highlighted = highlighted;
        self
    }

    /// Highlight-change handler (keyboard navigation).
    #[must_use]
    pub fn on_highlight_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Select<V> {
        self.on_highlight_change = Some(Rc::new(handler));
        self
    }

    /// Open-state handler (controlled `open`).
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Select<V> {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}

impl<V> IntoElement for Select<V>
where
    V: PartialEq + Clone + 'static,
{
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // trigger + panel assembly in one pass
    fn into_element(mut self) -> AnyElement {
        let comp_id = self.id.clone();
        let mut a11y_info = self.accessibility.clone();
        a11y_info.expanded = Some(self.open);
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let leading_el = self
            .leading_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());
        let trailing_el = self
            .trailing_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let selected_label = self
            .options
            .iter()
            .find(|value| Some(&value.0) == self.value.as_ref())
            .map_or_else(|| self.placeholder.clone(), |(_value, label)| label.clone());
        if self.value.is_some() {
            a11y_info.value_text = Some(selected_label.clone().into());
        }
        let sel_idx = self
            .options
            .iter()
            .position(|(value, _label)| Some(value) == self.value.as_ref())
            .unwrap_or(0);
        let mut hi_idx = self.highlighted.unwrap_or(sel_idx);
        if !self.options.is_empty()
            && self
                .disabled_values
                .contains(&self.options[hi_idx.min(self.options.len() - 1)].0)
            && let Some(first_enabled) = self
                .options
                .iter()
                .position(|(value, _label)| !self.disabled_values.contains(value))
        {
            hi_idx = first_enabled;
        }

        // Shared selection behaviour: controlled value +
        // disabled options synced in; keyboard roving,
        // typeahead, option clicks and semantic selects all
        // decide through it (no parallel index state).
        let selected_position = self
            .options
            .iter()
            .position(|(value, _label)| Some(value) == self.value.as_ref());
        let mut selection = crate::interaction::SelectionBehavior::new(self.options.len())
            .wrap(self.wrap_navigation);
        for (index, (value, _label)) in self.options.iter().enumerate() {
            if self.disabled_values.contains(value) {
                selection.set_disabled(index, true);
            }
        }
        selection.sync_selected(selected_position);
        if !self.options.is_empty() {
            selection.set_active(hi_idx);
        }

        let background: Hsla = if self.disabled {
            colors.get(SemanticColor::Disabled)
        } else {
            colors.get(SemanticColor::Input)
        };
        let foreground: Hsla = if self.disabled {
            colors.get(SemanticColor::DisabledForeground)
        } else if self.value.is_none() {
            colors.get(SemanticColor::MutedForeground)
        } else {
            colors.get(SemanticColor::InputForeground)
        };
        let open = self.open;
        let on_open_change = self.on_open_change.clone();

        let mut trigger = div()
            .id(self.id.clone())
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .h(tokens.control_height(crate::tokens::ControlSize::Md))
            .px(tokens.spacing(3.0))
            .rounded_token(tokens, Radius::Md)
            .border_1()
            .border_color(colors.input_border)
            .bg(background)
            .text_color(foreground)
            .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
            .cursor(if self.disabled {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::PointingHand
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing(2.0))
                    .children(leading_el.into_iter())
                    .child(div().child(selected_label)),
            )
            .children(trailing_el.into_iter())
            .child(
                div()
                    .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                    .child(if open {
                        crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronUp)
                            .size(16.0)
                            .into_any_element()
                    } else {
                        crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronDown)
                            .size(16.0)
                            .into_any_element()
                    }),
            );

        if !self.disabled {
            if let Some(handle) = &self.focus_handle {
                trigger = trigger.track_focus(handle).tab_stop(true);
                let ring = colors.focus_ring;
                trigger = trigger.focus(move |style| style.border_color(ring));
                // Keyboard navigation on the focused trigger.
                let options_snapshot: Vec<V> = self
                    .options
                    .iter()
                    .map(|(value, _)| value.clone())
                    .collect();
                let labels_snapshot: Vec<String> = self
                    .options
                    .iter()
                    .map(|(_value, label)| label.to_lowercase())
                    .collect();
                let disabled_snapshot: Vec<V> = self.disabled_values.clone();
                let highlight_key = hi_idx;
                let key_disabled = self.disabled;
                let key_typeahead = self.typeahead_enabled;
                let key_peer = self.peer_id.clone();
                let selection_key = selection.clone();
                let on_highlight_key = self.on_highlight_change.clone();
                let on_change_key = self.on_change.clone();
                let on_open_key = self.on_open_change.clone();
                trigger = trigger.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let count = options_snapshot.len();
                    if count == 0 {
                        return;
                    }
                    let enabled: Vec<usize> = (0..count)
                        .filter(|&i| !disabled_snapshot.contains(&options_snapshot[i]))
                        .collect();
                    if enabled.is_empty() {
                        return;
                    }
                    let current = if enabled.contains(&highlight_key) {
                        highlight_key
                    } else {
                        enabled[0]
                    };
                    let mut selection = selection_key.clone();
                    selection.set_active(current);
                    let label_refs: Vec<&str> =
                        labels_snapshot.iter().map(String::as_str).collect();
                    let trigger_behavior =
                        crate::interaction::OverlayTriggerBehavior::controlled(open)
                            .disabled(key_disabled);
                    let highlight = |next: usize, window: &mut Window, cx: &mut App| {
                        if let Some(handler) = &on_highlight_key {
                            handler(next, window, cx);
                        }
                        if let Some(handler) = &on_open_key {
                            handler(true, window, cx);
                        }
                        if let Some(peer) = &key_peer {
                            crate::responsive::update_peer_state(window, peer, |peer| {
                                peer.open = true;
                                peer.disabled = key_disabled;
                            });
                        }
                    };
                    match event.keystroke.key.as_str() {
                        "down" => {
                            if let Some(next) = selection.move_next() {
                                highlight(next, window, cx);
                            }
                        }
                        "up" => {
                            if let Some(next) = selection.move_previous() {
                                highlight(next, window, cx);
                            }
                        }
                        "home" => {
                            if let Some(next) = selection.move_first() {
                                highlight(next, window, cx);
                            }
                        }
                        "end" => {
                            if let Some(next) = selection.move_last() {
                                highlight(next, window, cx);
                            }
                        }
                        "enter" if open => {
                            let _ = selection.select(current);
                            if let Some(peer) = &key_peer {
                                crate::responsive::update_peer_state(window, peer, |peer| {
                                    peer.selected = true;
                                    peer.open = false;
                                });
                            }
                            if let Some(handler) = &on_change_key {
                                handler(options_snapshot[current].clone(), window, cx);
                            }
                            if let Some(handler) = &on_open_key {
                                let mut behavior = trigger_behavior;
                                if let Some(next) = behavior.close() {
                                    handler(next, window, cx);
                                }
                            }
                        }
                        "space" => {
                            if open {
                                let _ = selection.select(current);
                                if let Some(peer) = &key_peer {
                                    crate::responsive::update_peer_state(window, peer, |peer| {
                                        peer.selected = true;
                                        peer.open = false;
                                    });
                                }
                                if let Some(handler) = &on_change_key {
                                    handler(options_snapshot[current].clone(), window, cx);
                                }
                                if let Some(handler) = &on_open_key {
                                    let mut behavior = trigger_behavior;
                                    if let Some(next) = behavior.close() {
                                        handler(next, window, cx);
                                    }
                                }
                            } else if let Some(handler) = &on_open_key {
                                let mut behavior = trigger_behavior;
                                if let Some(next) = behavior.open() {
                                    handler(next, window, cx);
                                }
                            }
                        }
                        "escape" => {
                            if let Some(handler) = &on_open_key {
                                let mut behavior = trigger_behavior;
                                if let Some(next) = behavior.close() {
                                    handler(next, window, cx);
                                }
                            }
                        }
                        key if key_typeahead && key.chars().count() == 1 => {
                            if let Some(idx) = selection.typeahead(&label_refs, &key.to_string()) {
                                highlight(idx, window, cx);
                            }
                        }
                        _ => {}
                    }
                });
            }
        }

        let trigger = self.styles.apply_all(trigger, &theme, self.disabled);
        let options_cell = std::cell::RefCell::new(std::mem::take(&mut self.options));
        let disabled_values = self.disabled_values.clone();
        let value_now = self.value.clone();
        let highlight_now = hi_idx;
        let select_id = self.id.clone();
        let on_change_row = self.on_change.clone();
        let selection_rows = selection.clone();
        let row_peer = self.peer_id.clone();
        let builder: crate::components::overlay_layer::OverlayContentBuilder = std::rc::Rc::new(
            move |ctx: &crate::components::overlay_layer::LayerContext| {
                let theme = &ctx.theme;
                let tokens = &theme.tokens;
                let colors = &theme.colors;
                let options = options_cell.borrow();
                let mut panel = div()
                    .id((select_id.clone(), "panel"))
                    .flex()
                    .flex_col()
                    .min_w(tokens.control_height(crate::tokens::ControlSize::Md) * 4.0)
                    .max_h(tokens.spacing(64.0))
                    .overflow_y_scroll()
                    .rounded_token(tokens, Radius::Md)
                    .border_1()
                    .border_color(colors.get(SemanticColor::Border))
                    .bg(colors.get(SemanticColor::SurfaceElevated))
                    .shadow_theme(theme, crate::tokens::ShadowLevel::Lg)
                    .p(tokens.spacing(1.0));
                for (index, (value, label)) in options.iter().enumerate() {
                    let is_selected = Some(value) == value_now.as_ref();
                    let is_disabled = disabled_values.contains(value);
                    let is_highlighted = index == highlight_now && !is_disabled;
                    let mut row = div()
                        .id((select_id.clone(), index.to_string()))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(tokens.spacing(2.0))
                        .px(tokens.spacing(2.0))
                        .py(tokens.spacing(1.5))
                        .rounded_token(tokens, Radius::Sm)
                        .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                        .text_theme(
                            theme,
                            if is_disabled {
                                SemanticColor::MutedForeground
                            } else if is_selected {
                                SemanticColor::Primary
                            } else {
                                SemanticColor::SurfaceElevatedForeground
                            },
                        )
                        .cursor(if is_disabled {
                            CursorStyle::OperationNotAllowed
                        } else {
                            CursorStyle::PointingHand
                        })
                        .child(div().child(label.clone()))
                        .child(div().child(if is_selected { "✓" } else { "" }));
                    if is_highlighted {
                        row = row.bg(colors.get(SemanticColor::Muted));
                    }
                    if !is_disabled {
                        let row_peer = row_peer.clone();
                        if let Some(handler) = &on_change_row {
                            let option_value = value.clone();
                            let handler = handler.clone();
                            let actions = ctx.actions.clone();
                            let row_selection = selection_rows.clone();
                            row = row.on_click(move |_event, window, cx| {
                                let mut row_selection = row_selection.clone();
                                if row_selection
                                    .handle_select(
                                        index,
                                        crate::semantic_actions::SemanticAction::Select,
                                    )
                                    .is_ok()
                                {
                                    handler(option_value.clone(), window, cx);
                                }
                                if let Some(peer) = &row_peer {
                                    crate::responsive::update_peer_state(window, peer, |peer| {
                                        peer.selected = true;
                                        peer.open = false;
                                        peer.disabled = false;
                                    });
                                }
                                actions.close(
                                    window,
                                    cx,
                                    crate::overlay::DismissReason::ActionSelected,
                                );
                            });
                        }
                        row = row.hover(|style| style.bg(colors.get(SemanticColor::Muted)));
                    }
                    let mut option_info = crate::accessibility::AccessibilityInfo::for_role(
                        crate::accessibility::SemanticRole::Option,
                    );
                    option_info.name = Some(label.clone().into());
                    option_info.selected = Some(is_selected);
                    option_info.disabled = is_disabled;
                    let option_handler: crate::semantic_actions::SemanticActionHandler = {
                        let row_peer = row_peer.clone();
                        let handler = on_change_row.clone();
                        let semantic_value = value.clone();
                        let actions = ctx.actions.clone();
                        let option_selection = selection_rows.clone();
                        std::rc::Rc::new(move |action, _bounds, window, cx| {
                            use crate::semantic_actions::SemanticAction;
                            let action = match action {
                                SemanticAction::Invoke => SemanticAction::Select,
                                other => other,
                            };
                            let mut option_selection = option_selection.clone();
                            option_selection.handle_select(index, action)?;
                            if let Some(peer) = &row_peer {
                                crate::responsive::update_peer_state(window, peer, |peer| {
                                    peer.selected = true;
                                    peer.open = false;
                                });
                            }
                            let Some(handler) = &handler else {
                                return Err(crate::semantic_actions::ActionError::Unsupported);
                            };
                            handler(semantic_value.clone(), window, cx);
                            actions.close(
                                window,
                                cx,
                                crate::overlay::DismissReason::ActionSelected,
                            );
                            Ok(())
                        })
                    };
                    panel = panel.child(crate::accessibility::wrap_accessible_with_actions(
                        row.into_any_element(),
                        option_info,
                        None,
                        option_handler,
                    ));
                }
                let mut element = panel.into_any_element();
                if ctx.opacity < 0.999 {
                    element = div().opacity(ctx.opacity).child(element).into_any_element();
                }
                element
            },
        );
        let mut overlay_cfg = self.overlay;
        let mut dismiss_cfg = self.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut overlay_cfg, &mut dismiss_cfg);
        let on_open_layer: crate::components::overlay_layer::OpenChangeHandler =
            std::rc::Rc::new(move |open_now, _reason, window, cx| {
                if let Some(handler) = &on_open_change {
                    handler(open_now, window, cx);
                }
            });
        let exit_duration = motion_cfg
            .and_then(|(config, _trigger)| config.total_duration())
            .unwrap_or(std::time::Duration::from_millis(100));
        let layer = crate::components::overlay_layer::AnchoredLayer::new(
            trigger.into_any_element(),
            builder,
            overlay_cfg,
            dismiss_cfg,
            crate::overlay::OverlayKind::Menu,
            crate::components::overlay_layer::LayerMode::Anchored,
        )
        .controlled(Some(open), Some(on_open_layer))
        .trigger_mode(crate::components::overlay_layer::TriggerMode::Click)
        .trigger_focus(self.focus_handle.clone())
        .id_hint(Some(self.id.clone()))
        .theme(self.theme.clone())
        .stack_name("select")
        .exit_duration(exit_duration);
        let mut root = layer.into_any_element();
        if (self.on_mouse_enter.is_some() || self.on_mouse_leave.is_some()) && !self.disabled {
            root = crate::components::focus_watcher::wrap_hover_div(
                root.into_any_element(),
                Some((self.id.clone(), "hover").into()),
                self.on_mouse_enter.clone(),
                self.on_mouse_leave.clone(),
            )
            .into_any_element();
        }
        if let Some(handle) = &self.focus_handle {
            if self.on_focus.is_some() || self.on_blur.is_some() {
                root = crate::components::focus_watcher::wrap_focus_div(
                    root.into_any_element(),
                    Some((self.id.clone(), "focus").into()),
                    handle.clone(),
                    self.on_focus.clone(),
                    self.on_blur.clone(),
                )
                .into_any_element();
            }
        }
        let wrapped = match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger_div(
                (self.id.clone(), "tooltip").into(),
                self.theme.clone(),
                self.focus_handle.clone(),
                spec,
                root.into_any_element(),
            )
            .into_any_element(),
            None => root.into_any_element(),
        };
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = self.on_open_change.clone();
            let trigger_behavior =
                crate::interaction::OverlayTriggerBehavior::controlled(self.open)
                    .disabled(self.disabled);
            let trigger_peer = self.peer_id.clone();
            std::rc::Rc::new(move |action, _bounds, window, cx| {
                let Some(handler) = &handler else {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                };
                let mut behavior = trigger_behavior;
                let next = behavior.handle_action(action)?;
                if let Some(peer) = &trigger_peer {
                    crate::responsive::update_peer_state(window, peer, |peer| {
                        peer.open = next;
                    });
                }
                handler(next, window, cx);
                Ok(())
            })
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

impl SelectConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> SelectConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SelectConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for SelectConfig {
    fn merged(self, other: SelectConfig) -> SelectConfig {
        SelectConfig {
            placeholder: other.placeholder.or(self.placeholder),
            disabled: other.disabled.or(self.disabled),
            tooltip: other.tooltip.or(self.tooltip),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            overlay: other.overlay,
            dismiss: other.dismiss,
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
    use gpui::{ParentElement, TestAppContext};
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Root {
        state: Rc<RefCell<(Option<&'static str>, bool)>>,
    }

    impl gpui::Render for Root {
        fn render(
            &mut self,
            _window: &mut Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let (value, open) = *self.state.borrow();
            let state = self.state.clone();
            let state_open = self.state.clone();
            let weak_change = cx.entity().downgrade();
            let weak_open = cx.entity().downgrade();
            div().size_full().child(
                Select::new("fruit", value)
                    .option("apple", "Apple")
                    .option("pear", "Pear")
                    .open(open)
                    .on_change(move |value, _window, cx| {
                        state.borrow_mut().0 = Some(value);
                        let _ = weak_change.update(cx, |_root, cx| cx.notify());
                    })
                    .on_open_change(move |open, _window, cx| {
                        state_open.borrow_mut().1 = open;
                        let _ = weak_open.update(cx, |_root, cx| cx.notify());
                    }),
            )
        }
    }

    #[gpui::test]
    fn trigger_opens_and_option_selects(cx: &mut TestAppContext) {
        let state = Rc::new(RefCell::new((None, false)));
        let (_root, cx) = cx.add_window_view(|_window, _cx| Root {
            state: state.clone(),
        });
        // Open the dropdown via its trigger.
        cx.simulate_click(
            gpui::point(gpui::px(30.0), gpui::px(18.0)),
            gpui::Modifiers::default(),
        );
        assert!(state.borrow().1, "trigger should request open");
        // Force open state through the controlled value, then click the
        // second option row (below the trigger).
        state.borrow_mut().1 = true;
        cx.run_until_parked();
        cx.simulate_click(
            gpui::point(gpui::px(30.0), gpui::px(90.0)),
            gpui::Modifiers::default(),
        );
        assert_eq!(state.borrow().0, Some("pear"));
        assert!(!state.borrow().1, "selection should close the panel");
    }
}
