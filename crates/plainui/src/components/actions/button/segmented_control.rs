//! SegmentedControl: a standalone single-select pill group —
//! the segmented presentation of `Tabs` without tab panels.
//!
//! Controlled: pass the selected index to
//! [`SegmentedControl::new`] and keep it in sync from
//! `on_change`. Uncontrolled: back it with a shared
//! [`SegmentedControlHandle`]; activation writes through the
//! handle and still fires `on_change` when set.
//!
//! Options are added like tabs ([`SegmentedControl::option`],
//! id + label); selection is by index, and every input path
//! (click, semantic select, keyboard) runs through the shared
//! [`crate::interaction::SelectionBehavior`] (required single
//! selection, wrapping navigation), exactly as `Tabs` does.
//! With `.focus_handle(..)` the container takes focus and
//! Left/Right/Home/End (plus single-character typeahead) move
//! the selection.

use crate::accessibility::{AccessibilityInfo, SemanticRole};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::cell::Cell;
use std::rc::Rc;

/// Segment change handler receiving the new selected index.
pub type SegmentedChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`SegmentedControl::uncontrolled`].
#[derive(Clone, Debug)]
pub struct SegmentedControlHandle(pub Rc<Cell<usize>>);

impl SegmentedControlHandle {
    /// New handle with initial selected index (clamped when rendered).
    #[must_use]
    pub fn new(selected: usize) -> SegmentedControlHandle {
        SegmentedControlHandle(Rc::new(Cell::new(selected)))
    }

    /// Current selected index.
    #[must_use]
    pub fn get(&self) -> usize {
        self.0.get()
    }

    /// Set selected index.
    pub fn set(&self, selected: usize) {
        self.0.set(selected);
    }
}

/// Reusable SegmentedControl configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SegmentedControlConfig {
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

impl SegmentedControlConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> SegmentedControlConfig {
        SegmentedControlConfig {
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
    pub const fn disabled(mut self, value: bool) -> SegmentedControlConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> SegmentedControlConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> SegmentedControlConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> SegmentedControlConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> SegmentedControlConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> SegmentedControlConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> SegmentedControlConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Single-select pill group (standalone segmented control).
pub struct SegmentedControl {
    theme: Option<Theme>,
    entries: Vec<(ElementId, gpui::SharedString)>,
    selected: usize,
    handle: Option<SegmentedControlHandle>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<SegmentedChangeHandler>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    wrap_navigation: bool,
    typeahead_enabled: bool,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for SegmentedControl {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SegmentedControl")
            .field("segments", &self.entries.len())
            .field("selected", &self.selected)
            .field("uncontrolled", &self.handle.is_some())
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl SegmentedControl {
    /// New segmented control at `selected` index (clamped when
    /// rendered); add segments with `.option(..)`.
    #[must_use]
    pub fn new(selected: usize) -> SegmentedControl {
        let mut control = SegmentedControl {
            theme: None,
            entries: Vec::new(),
            selected,
            handle: None,
            disabled: false,
            focus_handle: None,
            on_change: None,
            styles: StyleProps::default(),
            wrap_navigation: true,
            typeahead_enabled: true,
            accessibility: AccessibilityInfo::for_role(SemanticRole::TabList),
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().segmented_control.clone();
        if let Some(v) = defaults.disabled {
            control.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            control.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            control.effect = Some(*effect);
        }
        control.config((*crate::config::current().segmented_control).clone())
    }

    /// Uncontrolled control backed by a shared
    /// [`SegmentedControlHandle`].
    #[must_use]
    pub fn uncontrolled(handle: SegmentedControlHandle) -> SegmentedControl {
        SegmentedControl {
            handle: Some(handle),
            ..SegmentedControl::new(0)
        }
    }

    /// Add a segment. `id` must be unique among interactive siblings.
    #[must_use]
    pub fn option(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<gpui::SharedString>,
    ) -> SegmentedControl {
        self.entries.push((id.into(), label.into()));
        self
    }

    /// Replace all segments (id + label pairs, in order).
    #[must_use]
    pub fn options(mut self, options: Vec<(ElementId, gpui::SharedString)>) -> SegmentedControl {
        self.entries = options;
        self
    }

    /// Behavioral variant: keyboard navigation wraps at the ends
    /// (default true, shared `SelectionBehavior`).
    #[must_use]
    pub fn wrap_navigation(mut self, wrap: bool) -> SegmentedControl {
        self.wrap_navigation = wrap;
        self
    }

    /// Behavioral variant: single-character typeahead in the
    /// keyboard handler (default true).
    #[must_use]
    pub fn typeahead(mut self, enabled: bool) -> SegmentedControl {
        self.typeahead_enabled = enabled;
        self
    }

    /// Disabled state (whole control).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> SegmentedControl {
        self.disabled = disabled;
        self
    }

    /// Focus handle on the container enabling
    /// Left/Right/Home/End keys and typeahead.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> SegmentedControl {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler receiving the new selected index.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> SegmentedControl {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Apply a reusable [`SegmentedControlConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → instance builders).
    #[must_use]
    pub fn config(mut self, config: SegmentedControlConfig) -> SegmentedControl {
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

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> SegmentedControl {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> SegmentedControl {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> SegmentedControl {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltips).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> SegmentedControl {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> SegmentedControl {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> SegmentedControl {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> SegmentedControl {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> SegmentedControl {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> SegmentedControl {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> SegmentedControl {
        self.styles.disabled = build(Style::new());
        self
    }
}

impl IntoElement for SegmentedControl {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // segment assembly + selection/keyboard wiring in one pass
    fn into_element(self) -> AnyElement {
        let mut a11y_info = self.accessibility.clone();
        a11y_info.selection_required = true;
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let count = self.entries.len();
        let selected = self
            .handle
            .as_ref()
            .map_or(self.selected, SegmentedControlHandle::get)
            .min(count.saturating_sub(1));
        // Shared selection behaviour (required, wrapping), as in Tabs.
        let mut selection = crate::interaction::SelectionBehavior::new(count)
            .required(true)
            .wrap(self.wrap_navigation);
        if count > 0 {
            selection.sync_selected(Some(selected));
        }
        if self.disabled {
            for index in 0..count {
                selection.set_disabled(index, true);
            }
        }

        let mut track = div()
            .flex()
            .flex_row()
            .gap(tokens.spacing(1.0))
            .p(tokens.spacing(1.0))
            .rounded_token(tokens, Radius::Md)
            .border_1()
            .border_color(gpui::transparent_black())
            .bg(colors.get(SemanticColor::Muted));
        for (index, (id, label)) in self.entries.iter().enumerate() {
            let is_selected = selection.is_selected(index);
            let (background, foreground): (Hsla, Hsla) = match (is_selected, self.disabled) {
                // Disabled selected segment keeps a primary-ish,
                // desaturated fill so the selection stays readable;
                // unselected segments take the disabled colors.
                (true, true) => (
                    Hsla {
                        a: 0.6,
                        ..colors.get(SemanticColor::Primary)
                    },
                    colors.get(SemanticColor::PrimaryForeground),
                ),
                (false, true) => (
                    colors.get(SemanticColor::Disabled),
                    colors.get(SemanticColor::DisabledForeground),
                ),
                (true, false) => (
                    colors.get(SemanticColor::Surface),
                    colors.get(SemanticColor::Foreground),
                ),
                (false, false) => (
                    colors.get(SemanticColor::Muted),
                    colors.get(SemanticColor::MutedForeground),
                ),
            };
            let mut segment = div()
                .id(id.clone())
                .flex()
                .items_center()
                .px(tokens.spacing(3.0))
                .py(tokens.spacing(2.0))
                .typography_token(tokens, TextSize::Base, Weight::Medium, LineHeight::Snug)
                .cursor(if self.disabled {
                    CursorStyle::OperationNotAllowed
                } else {
                    CursorStyle::PointingHand
                })
                .rounded_token(tokens, Radius::Sm)
                .bg(background)
                .text_color(foreground)
                .child(label.clone());
            if !self.disabled && !is_selected {
                let hover_bg = colors.hover_over(background);
                segment = segment.hover(move |style| style.bg(hover_bg));
            }
            if !self.disabled && (self.on_change.is_some() || self.handle.is_some()) {
                let handler = self.on_change.clone();
                let click_handle = self.handle.clone();
                let click_selection = selection.clone();
                segment = segment.on_click(move |_event: &ClickEvent, window, cx| {
                    let mut click_selection = click_selection.clone();
                    if matches!(
                        click_selection
                            .handle_select(index, crate::semantic_actions::SemanticAction::Select),
                        Ok(true)
                    ) {
                        if let Some(handle) = &click_handle {
                            handle.set(index);
                        }
                        if let Some(handler) = &handler {
                            handler(index, window, cx);
                        }
                    }
                });
            }
            let mut segment_info = AccessibilityInfo::for_role(SemanticRole::Tab);
            segment_info.name = Some(label.clone());
            segment_info.selected = Some(is_selected);
            segment_info.disabled = self.disabled;
            let segment_handler: crate::semantic_actions::SemanticActionHandler = {
                let handler = self.on_change.clone();
                let segment_handle = self.handle.clone();
                let segment_selection = selection.clone();
                Rc::new(move |action, _bounds, window, cx| {
                    use crate::semantic_actions::SemanticAction;
                    let action = match action {
                        SemanticAction::Invoke | SemanticAction::AddToSelection => {
                            SemanticAction::Select
                        }
                        other => other,
                    };
                    let mut segment_selection = segment_selection.clone();
                    let changed = segment_selection.handle_select(index, action)?;
                    if changed && let Some(handle) = &segment_handle {
                        handle.set(index);
                    }
                    match &handler {
                        Some(handler) => {
                            handler(index, window, cx);
                            Ok(())
                        }
                        None if segment_handle.is_some() => Ok(()),
                        None => Err(crate::semantic_actions::ActionError::Unsupported),
                    }
                })
            };
            track = track.child(crate::accessibility::wrap_accessible_with_actions(
                segment.into_any_element(),
                segment_info,
                None,
                segment_handler,
            ));
        }

        if !self.disabled
            && let Some(handle) = &self.focus_handle
        {
            track = track.track_focus(handle).tab_stop(true);
            let ring = colors.focus_ring;
            track = track.focus(move |style| style.border_color(ring).border_2());
            let handler = self.on_change.clone();
            let key_handle = self.handle.clone();
            let key_selection = selection.clone();
            let key_typeahead = self.typeahead_enabled;
            let key_labels: Vec<String> = self
                .entries
                .iter()
                .map(|(_id, label)| label.to_string())
                .collect();
            track = track.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if handler.is_none() && key_handle.is_none() {
                    return;
                }
                if count == 0 {
                    return;
                }
                let mut key_selection = key_selection.clone();
                let key = event.keystroke.key.as_str();
                let next = match key {
                    "right" => key_selection.move_next(),
                    "left" => key_selection.move_previous(),
                    "home" => key_selection.move_first(),
                    "end" => key_selection.move_last(),
                    _ if key_typeahead && key.chars().count() == 1 => {
                        let refs: Vec<&str> = key_labels.iter().map(String::as_str).collect();
                        key_selection.typeahead(&refs, key)
                    }
                    _ => None,
                };
                if let Some(next) = next {
                    if let Some(handle) = &key_handle {
                        handle.set(next);
                    }
                    if let Some(handler) = &handler {
                        handler(next, window, cx);
                    }
                }
            });
        }

        let styled = self.styles.apply_all(track, &theme, self.disabled);
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                styled.into_any_element(),
                None,
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
        )
    }
}

impl SegmentedControlConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> SegmentedControlConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SegmentedControlConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for SegmentedControlConfig {
    fn merged(self, other: SegmentedControlConfig) -> SegmentedControlConfig {
        SegmentedControlConfig {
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
