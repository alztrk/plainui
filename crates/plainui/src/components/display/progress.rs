//! Progress bar: determinate fill, or an indeterminate pulsing fill.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    Animation, AnimationExt, AnyElement, Hsla, IntoElement, ParentElement, Styled, div, relative,
};

/// Reusable progress bar configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
/// Linear progress bar (`0.0..=1.0` fraction, or indeterminate pulse).
pub struct ProgressBarConfig {
    /// Indeterminate animation.
    pub indeterminate: Option<bool>,
    /// Show label.
    pub show_label: Option<bool>,
    /// Track height in spacing steps.
    pub height_steps: Option<f32>,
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

impl ProgressBarConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> ProgressBarConfig {
        ProgressBarConfig {
            indeterminate: None,
            show_label: None,
            height_steps: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set indeterminate.
    #[must_use]
    pub const fn indeterminate(mut self, value: bool) -> ProgressBarConfig {
        self.indeterminate = Some(value);
        self
    }

    /// Set show_label.
    #[must_use]
    pub const fn show_label(mut self, value: bool) -> ProgressBarConfig {
        self.show_label = Some(value);
        self
    }

    /// Set height_steps.
    #[must_use]
    pub const fn height_steps(mut self, value: f32) -> ProgressBarConfig {
        self.height_steps = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> Self {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> Self {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> Self {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> Self {
        self.effect = Some(Box::new(effect));
        self
    }
}
/// Linear progress bar.
#[derive(Clone, Debug)]
pub struct ProgressBar {
    theme: Option<Theme>,
    fraction: f32,
    indeterminate: bool,
    show_label: bool,
    height_steps: f32,
    id: gpui::ElementId,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl ProgressBar {
    /// Determinate progress at `percent` (`0..=100`, clamped).
    #[must_use]
    pub fn percent(id: impl Into<gpui::ElementId>, percent: f32) -> ProgressBar {
        let bar = ProgressBar {
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::ProgressBar,
            ),
            theme: None,
            fraction: (percent / 100.0).clamp(0.0, 1.0),
            indeterminate: false,
            show_label: false,
            height_steps: 2.0,
            id: id.into(),
            motion: None,
            effect: None,
        };
        let mut defaults = (*crate::config::current().progress).clone();
        defaults.indeterminate = None;
        bar.config(defaults)
    }

    /// Indeterminate progress (pulsing fill; schedules frames only
    /// while rendered).
    #[must_use]
    pub fn indeterminate(id: impl Into<gpui::ElementId>) -> ProgressBar {
        let bar = ProgressBar {
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::ProgressBar,
            ),
            theme: None,
            fraction: 0.4,
            indeterminate: true,
            show_label: false,
            height_steps: 2.0,
            id: id.into(),
            motion: None,
            effect: None,
        };
        let mut defaults = (*crate::config::current().progress).clone();
        defaults.indeterminate = None;
        bar.config(defaults)
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> ProgressBar {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> ProgressBar {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> ProgressBar {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> ProgressBar {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> ProgressBar {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> ProgressBar {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> ProgressBar {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> ProgressBar {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`ProgressBarConfig`]: only set fields are applied;
    /// later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: ProgressBarConfig) -> ProgressBar {
        if let Some(v) = config.indeterminate {
            self.indeterminate = v;
        }
        if let Some(v) = config.show_label {
            self.show_label = v;
        }
        if let Some(v) = config.height_steps {
            self.height_steps = v.max(0.0);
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
    pub fn theme(mut self, theme: Theme) -> ProgressBar {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> ProgressBar {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> ProgressBar {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> ProgressBar {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> ProgressBar {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> ProgressBar {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Show the percentage label beside the bar.
    #[must_use]
    pub fn show_label(mut self, show_label: bool) -> ProgressBar {
        self.show_label = show_label;
        self
    }

    /// Bar height in spacing steps (default 2 → 8px).
    #[must_use]
    pub fn height_steps(mut self, steps: f32) -> ProgressBar {
        self.height_steps = steps.max(0.5);
        self
    }
}

impl ProgressBar {
    /// Read-only shared range behaviour over `0.0..=1.0`:
    /// normalizes the fraction and rejects value writes.
    fn behavior(&self) -> crate::interaction::RangeBehavior {
        crate::interaction::RangeBehavior::controlled(0.0, 1.0, self.fraction).read_only(true)
    }
}

impl IntoElement for ProgressBar {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let behavior = self.behavior();
        let fraction = behavior.normalized();
        let comp_id = self.id.clone();
        let mut a11y_info = self.accessibility.clone();
        if !self.indeterminate {
            a11y_info.value_min = Some(0.0);
            a11y_info.value_max = Some(1.0);
            a11y_info.value_now = Some(f64::from(fraction));
            a11y_info.value_text = Some(format!("{:.0}%", fraction * 100.0).into());
        }
        let a11y_focus = None;
        let comp_theme = self.theme.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let track_h = tokens.spacing(self.height_steps);
        let fill_bg: Hsla = theme.colors.primary;
        let fill = div()
            .h_full()
            .rounded_token(tokens, Radius::Full)
            .bg(fill_bg);
        let fill: gpui::AnyElement = if self.indeterminate {
            fill.w(relative(0.4))
                .with_animation(
                    (self.id.clone(), "pulse"),
                    Animation::new(tokens.duration(crate::tokens::DurationToken::Slower)).repeat(),
                    |element, delta| {
                        let wave = if delta < 0.5 {
                            delta * 2.0
                        } else {
                            2.0 - delta * 2.0
                        };
                        element.opacity(0.35 + 0.65 * wave)
                    },
                )
                .into_any_element()
        } else {
            fill.w(relative(fraction)).into_any_element()
        };
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(3.0));
        row = row.child(
            div()
                .flex_1()
                .h(track_h)
                .rounded_token(tokens, Radius::Full)
                .bg(theme.colors.get(SemanticColor::Muted))
                .child(fill),
        );
        if self.show_label && !self.indeterminate {
            let percent = (fraction * 100.0).round();
            row = row.child(
                div()
                    .typography_token(tokens, TextSize::Sm, Weight::Medium, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::MutedForeground)
                    .child(format!("{percent:.0}%")),
            );
        }
        let root = self.styles.apply_all(row, &theme, false);
        let indeterminate = self.indeterminate;
        let progress_handler: crate::semantic_actions::SemanticActionHandler =
            std::rc::Rc::new(move |action, _bounds, _window, _cx| {
                if indeterminate {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                }
                // Read-only range behaviour: SetValue is rejected
                // with ReadOnly, everything else Unsupported.
                let mut behavior = behavior;
                behavior.handle_action(action).map(|_| ())
            });
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                root.into_any_element(),
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
            progress_handler,
        )
    }
}

impl ProgressBarConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> ProgressBarConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for ProgressBarConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for ProgressBarConfig {
    fn merged(self, other: ProgressBarConfig) -> ProgressBarConfig {
        ProgressBarConfig {
            indeterminate: other.indeterminate.or(self.indeterminate),
            show_label: other.show_label.or(self.show_label),
            height_steps: other.height_steps.or(self.height_steps),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: other.motion_trigger,
            effect: other.effect.or(self.effect),
        }
    }
}
