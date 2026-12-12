//! InputGroup: a horizontal composition container for a text
//! field with prefix/suffix addon slots (icons, units,
//! buttons).
//!
//! The input itself is passed as the content child
//! ([`InputGroup::child`]); [`InputGroup::prefix`] /
//! [`InputGroup::suffix`] render addon elements before/after it
//! inside one bordered surface. Build it around an input
//! entity:
//!
//! ```rust
//! use plainui::prelude::*;
//! let group = InputGroup::new().child("…input entity…");
//! ```
//!
//! Note: a child `TextInputState` renders its own bordered
//! surface, so wrapping one directly double-borders. Style the
//! inner field borderless (or compose the group around
//! borderless content) when a single surface is wanted; the
//! group owns the outer border, padding, and surface colours.

use crate::accessibility::{AccessibilityInfo, SemanticRole};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, Radius};
use gpui::{AnyElement, IntoElement, ParentElement, Styled, div};

/// Reusable InputGroup configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InputGroupConfig {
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

impl InputGroupConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> InputGroupConfig {
        InputGroupConfig {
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
    pub const fn disabled(mut self, value: bool) -> InputGroupConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> InputGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> InputGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> InputGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> InputGroupConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> InputGroupConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> InputGroupConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Horizontal input composition container with prefix/suffix slots.
pub struct InputGroup {
    theme: Option<Theme>,
    content: Option<AnyElement>,
    prefix: Option<AnyElement>,
    suffix: Option<AnyElement>,
    size: ControlSize,
    disabled: bool,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for InputGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("InputGroup")
            .field("size", &self.size)
            .field("disabled", &self.disabled)
            .field("has_content", &self.content.is_some())
            .finish_non_exhaustive()
    }
}

impl InputGroup {
    /// New empty group; add the input with `.child(..)`.
    #[must_use]
    pub fn new() -> InputGroup {
        let mut group = InputGroup {
            theme: None,
            content: None,
            prefix: None,
            suffix: None,
            size: ControlSize::Md,
            disabled: false,
            styles: StyleProps::default(),
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().input_group.clone();
        if let Some(v) = defaults.disabled {
            group.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            group.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            group.effect = Some(*effect);
        }
        group.config((*crate::config::current().input_group).clone())
    }

    /// Group wrapping `input` as its content child.
    #[must_use]
    pub fn with_input(input: impl IntoElement) -> InputGroup {
        InputGroup::new().child(input)
    }

    /// Content slot: the input element itself.
    #[must_use]
    pub fn child(mut self, element: impl IntoElement) -> InputGroup {
        self.content = Some(element.into_any_element());
        self
    }

    /// Prefix addon slot (rendered before the content).
    #[must_use]
    pub fn prefix(mut self, element: impl IntoElement) -> InputGroup {
        self.prefix = Some(element.into_any_element());
        self
    }

    /// Suffix addon slot (rendered after the content).
    #[must_use]
    pub fn suffix(mut self, element: impl IntoElement) -> InputGroup {
        self.suffix = Some(element.into_any_element());
        self
    }

    /// Leading slot (alias of [`Self::prefix`]).
    #[must_use]
    pub fn leading(self, element: impl IntoElement) -> InputGroup {
        self.prefix(element)
    }

    /// Trailing slot (alias of [`Self::suffix`]).
    #[must_use]
    pub fn trailing(self, element: impl IntoElement) -> InputGroup {
        self.suffix(element)
    }

    /// Control size step (drives horizontal/vertical padding;
    /// default `Md`).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> InputGroup {
        self.size = size;
        self
    }

    /// Disabled state: surface/border switch to disabled tokens
    /// (addons are caller elements and are not re-styled).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> InputGroup {
        self.disabled = disabled;
        self
    }

    /// Apply a reusable [`InputGroupConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: InputGroupConfig) -> InputGroup {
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
    pub fn custom_variant(mut self, style: crate::style::Style) -> InputGroup {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> InputGroup {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> InputGroup {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> InputGroup {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> InputGroup {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> InputGroup {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> InputGroup {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> InputGroup {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> InputGroup {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> InputGroup {
        self.styles.disabled = build(Style::new());
        self
    }
}

impl Default for InputGroup {
    fn default() -> InputGroup {
        InputGroup::new()
    }
}

impl IntoElement for InputGroup {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let mut a11y_info = self.accessibility.clone();
        a11y_info.disabled = self.disabled;
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let (pad_x, pad_y) = match self.size {
            ControlSize::Xs => (tokens.spacing(2.0), tokens.spacing(0.5)),
            ControlSize::Sm => (tokens.spacing(2.0), tokens.spacing(1.0)),
            ControlSize::Md => (tokens.spacing(3.0), tokens.spacing(1.5)),
            ControlSize::Lg => (tokens.spacing(4.0), tokens.spacing(2.0)),
            ControlSize::Xl => (tokens.spacing(4.0), tokens.spacing(2.5)),
        };
        let (border_color, background) = if self.disabled {
            (
                colors.get(SemanticColor::Border),
                colors.get(SemanticColor::Disabled),
            )
        } else {
            (colors.input_border, colors.get(SemanticColor::Input))
        };
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .px(pad_x)
            .py(pad_y)
            .rounded_token(tokens, Radius::Md)
            .border_1()
            .border_color(border_color)
            .bg(background);
        if let Some(prefix) = self.prefix.take() {
            row = row.child(div().flex().items_center().child(prefix));
        }
        if let Some(content) = self.content.take() {
            row = row.child(div().flex_1().child(content));
        }
        if let Some(suffix) = self.suffix.take() {
            row = row.child(div().flex().items_center().child(suffix));
        }
        let styled = self.styles.apply_all(row, &theme, self.disabled);
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                styled.into_any_element(),
                None,
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            None,
        )
    }
}

impl InputGroupConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> InputGroupConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for InputGroupConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for InputGroupConfig {
    fn merged(self, other: InputGroupConfig) -> InputGroupConfig {
        InputGroupConfig {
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
