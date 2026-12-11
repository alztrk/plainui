//! group (split from `button.rs`; see the parent module docs).
//!
//! Toolbar semantics: the group registers as a `Toolbar`
//! accessibility node (same `wrap_accessible` pattern as the
//! radio/tabs containers) and — when at least two buttons carry a
//! focus handle — arrow keys rove focus between them along the
//! group orientation (Left/Right horizontally, Up/Down vertically,
//! plus Home/End), reusing [`crate::focus::roving_index`] instead
//! of a group-local focus system. `AccessibilityInfo` has no
//! orientation field, so orientation is expressed through the
//! layout direction and the roving axis rather than published
//! a11y state.

use crate::components::tooltip::IntoTooltipSpec;
use crate::connected::{GroupOrientation, GroupPosition};
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use gpui::{
    AnyElement, App, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

use super::button::*;
use super::core_types::*;

/// Reusable button-group configuration (static data only; callbacks
/// and runtime state stay on the builder). Apply with
/// [`ButtonGroup::config`]: only set fields are applied, later
/// builders override the config. `styles`/`custom_variant` apply to
/// the group container (merged under the explicit `.style(..)`
/// builders; `custom_variant` merges under `styles`), `disabled`
/// disables every button in the group at render (and publishes the
/// container's disabled a11y state), and `motion`/`effect` wrap the
/// whole group. Individual buttons keep their own
/// `[components.button]` defaults from their construction.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ButtonGroupConfig {
    /// Disabled state for the whole group (forwarded to every
    /// button at render; buttons' own disabled flags are only ever
    /// forced on, never cleared by an enabled group).
    pub disabled: Option<bool>,
    /// Base + conditional styles (group container).
    pub styles: StyleProps,
    /// Motion applied to the whole group (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole group.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults (toolbar container).
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under `styles`).
    pub custom_variant: Option<crate::style::Style>,
}

impl crate::accessibility::ComponentAccessibilityConfig for ButtonGroupConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl ButtonGroupConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> ButtonGroupConfig {
        ButtonGroupConfig {
            disabled: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set disabled (whole group).
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> ButtonGroupConfig {
        self.disabled = Some(value);
        self
    }

    /// Base style (merged into the base slot of the container styles).
    #[must_use]
    pub const fn style(mut self, style: Style) -> ButtonGroupConfig {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Full conditional style set (group container).
    #[must_use]
    pub const fn styles(mut self, styles: StyleProps) -> ButtonGroupConfig {
        self.styles = styles;
        self
    }

    /// Custom visual variant style (merged under `styles`).
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> ButtonGroupConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Motion with explicit trigger (whole group).
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> ButtonGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> ButtonGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> ButtonGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect (whole group).
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> ButtonGroupConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> ButtonGroupConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> ButtonGroupConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

impl crate::config::ComponentConfigMerge for ButtonGroupConfig {
    fn merged(self, other: ButtonGroupConfig) -> ButtonGroupConfig {
        ButtonGroupConfig {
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

/// Joined group of buttons (shared borders, squared inner corners).
#[derive(Debug)]
pub struct ButtonGroup {
    pub(super) buttons: Vec<Button>,
    /// Vertical stacking instead of horizontal.
    pub(super) vertical: bool,
    /// Roving arrow-key navigation between focusable buttons.
    pub(super) roving_navigation: bool,
    /// Whole-group disabled state (forwarded to every button at render).
    pub(super) disabled: bool,
    /// Container styles (applied to the group row element).
    pub(super) styles: StyleProps,
    /// Config-level motion applied to the whole group.
    pub(super) motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    /// Config-level surface effect applied to the whole group.
    pub(super) effect: Option<crate::effects::EffectConfig>,
    /// Container semantics (Toolbar role by default).
    pub(super) accessibility: crate::accessibility::AccessibilityInfo,
}

impl ButtonGroup {
    /// Group of already-configured buttons.
    #[must_use]
    pub fn new(buttons: Vec<Button>) -> ButtonGroup {
        // Constructor auto-apply: the active global/scoped
        // `[components.button_group]` config is applied on top of the
        // built-in defaults (precedence: built-in → global →
        // explicit `.config(..)` → builders). The `buttons`
        // constructor argument is protected: the config never
        // replaces the button list (its `disabled` only forces
        // buttons disabled at render, never re-enables them).
        ButtonGroup {
            buttons,
            vertical: false,
            roving_navigation: true,
            disabled: false,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Toolbar,
            ),
        }
        .config((*crate::config::current().button_group).clone())
    }

    /// Apply a reusable [`ButtonGroupConfig`]: only set fields are
    /// applied; later builders override the config. Styles apply to
    /// the group container, `disabled` is forwarded to every button
    /// at render, and motion/effect wrap the whole group. Roving
    /// navigation is unaffected (disabled buttons are skipped by
    /// the existing filter).
    #[must_use]
    pub fn config(mut self, config: ButtonGroupConfig) -> ButtonGroup {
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

    /// Disabled state (whole group; forwarded to every button).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> ButtonGroup {
        self.disabled = disabled;
        self
    }

    /// Reusable style overrides for the group container (merged
    /// over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> ButtonGroup {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Stack vertically.
    #[must_use]
    pub fn vertical(mut self, vertical: bool) -> ButtonGroup {
        self.vertical = vertical;
        self
    }

    /// Roving arrow-key navigation (default on): Left/Right move
    /// focus in a horizontal group, Up/Down in a vertical one,
    /// Home/End jump to the ends. Only buttons with a
    /// [`FocusHandle`] participate (disabled/loading buttons are
    /// skipped); with fewer than two such buttons this is a no-op.
    #[must_use]
    pub fn roving_navigation(mut self, enabled: bool) -> ButtonGroup {
        self.roving_navigation = enabled;
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> ButtonGroup {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name for the toolbar container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> ButtonGroup {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description for the toolbar container.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> ButtonGroup {
        self.accessibility.description = Some(description.into());
        self
    }
}

impl IntoElement for ButtonGroup {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let group_disabled = self.disabled;
        let mut buttons = self.buttons;
        // Whole-group disabled (config/builder): force every button
        // disabled before the roving handles are collected (the
        // roving filter already skips disabled buttons). An enabled
        // group never re-enables individually disabled buttons.
        if group_disabled {
            for button in buttons.iter_mut() {
                button.disabled = true;
            }
        }
        // Container styles/effect resolve against the first button's
        // theme when set (the group itself carries no theme).
        let comp_theme = buttons.first().and_then(|button| button.theme.clone());
        // Roving focus: compose each focusable button's existing
        // key-down handler (the handler core_render attaches only
        // when a focus handle is set) with orientation-aware
        // roving over the group's handles — the same handles the
        // buttons already track focus with, moved through the
        // shared `crate::focus` helpers.
        if self.roving_navigation {
            let handles: Vec<FocusHandle> = buttons
                .iter()
                .filter(|button| !button.disabled && !button.loading)
                .filter_map(|button| button.focus_handle.clone())
                .collect();
            if handles.len() >= 2 {
                let vertical = self.vertical;
                for button in buttons.iter_mut() {
                    if button.disabled || button.loading || button.focus_handle.is_none() {
                        continue;
                    }
                    let handles = handles.clone();
                    let previous: Option<super::KeyDownHandler> = button.on_key_down.take();
                    button.on_key_down = Some(Rc::new(move |event, window, cx| {
                        if let Some(previous) = &previous {
                            previous(event, window, cx);
                        }
                        let key = event.keystroke.key.as_str();
                        let canonical = match (key, vertical) {
                            ("right", false) | ("down", true) => Some("right"),
                            ("left", false) | ("up", true) => Some("left"),
                            ("home" | "end", _) => Some(key),
                            _ => None,
                        };
                        let Some(canonical) = canonical else {
                            return;
                        };
                        let Some(current) =
                            handles.iter().position(|handle| handle.is_focused(window))
                        else {
                            return;
                        };
                        if let Some(next) =
                            crate::focus::roving_index(current, handles.len(), canonical)
                        {
                            handles[next].focus(window);
                            crate::focus::track(window, &handles[next]);
                            cx.stop_propagation();
                        }
                    }));
                }
            }
        }
        let count = buttons.len();
        let mut element = div().flex();
        element = if self.vertical {
            element.flex_col()
        } else {
            element.flex_row()
        };
        let orientation = if self.vertical {
            GroupOrientation::Vertical
        } else {
            GroupOrientation::Horizontal
        };
        for (index, button) in buttons.into_iter().enumerate() {
            let position = GroupPosition::for_index(index, count);
            let join = match position {
                GroupPosition::Single => Join::None,
                GroupPosition::First => Join::First,
                GroupPosition::Middle => Join::Middle,
                GroupPosition::Last => Join::Last,
            };
            element = element.child(button.joined_oriented(join, orientation));
        }
        let theme = crate::theme::resolve_theme(comp_theme.clone());
        let styled = self.styles.apply_all(element, &theme, group_disabled);
        let mut accessibility = self.accessibility;
        if group_disabled {
            accessibility.disabled = true;
        }
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                styled.into_any_element(),
                None,
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            accessibility,
            None,
        )
    }
}

/// Toggle change handler: receives the *new* selected value.
pub type ToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`ToggleButton::uncontrolled`].
#[derive(Clone, Debug)]
pub struct ToggleHandle(pub std::rc::Rc<std::cell::Cell<bool>>);

impl ToggleHandle {
    /// New handle with initial value.
    #[must_use]
    pub fn new(selected: bool) -> ToggleHandle {
        ToggleHandle(std::rc::Rc::new(std::cell::Cell::new(selected)))
    }

    /// Current value.
    #[must_use]
    pub fn get(&self) -> bool {
        self.0.get()
    }

    /// Set value.
    pub fn set(&self, selected: bool) {
        self.0.set(selected);
    }
}
