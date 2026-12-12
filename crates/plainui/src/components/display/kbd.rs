//! Kbd: a keyboard key cap (single key or a `+`-joined combo).

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{AnyElement, ElementId, IntoElement, ParentElement, Styled, div};

/// Reusable kbd configuration (static data only). Apply with
/// `.config(..)`: only set fields are applied, later builders
/// override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct KbdConfig {
    /// Separator shown between combo keys.
    pub separator: Option<gpui::SharedString>,
    /// Monospace font family (defaults to `"Consolas"`, matching the
    /// rich-text code convention; GPUI falls back to the platform
    /// default mono face).
    pub font_family: Option<gpui::SharedString>,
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
}

impl KbdConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> KbdConfig {
        KbdConfig {
            separator: None,
            font_family: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set separator.
    #[must_use]
    pub fn separator(mut self, value: impl Into<gpui::SharedString>) -> KbdConfig {
        self.separator = Some(value.into());
        self
    }

    /// Set font_family.
    #[must_use]
    pub fn font_family(mut self, value: impl Into<gpui::SharedString>) -> KbdConfig {
        self.font_family = Some(value.into());
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> KbdConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> KbdConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> KbdConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> KbdConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> KbdConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> KbdConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// One or more key caps; build combos with [`Kbd::combo`].
pub struct Kbd {
    theme: Option<Theme>,
    keys: Vec<gpui::SharedString>,
    separator: gpui::SharedString,
    font_family: gpui::SharedString,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Kbd {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Kbd")
            .field("keys", &self.keys)
            .finish_non_exhaustive()
    }
}

impl Kbd {
    /// New single-key cap.
    #[must_use]
    pub fn new(key: impl Into<gpui::SharedString>) -> Kbd {
        let kbd = Kbd {
            theme: None,
            keys: vec![key.into()],
            separator: "+".into(),
            font_family: "Consolas".into(),
            styles: StyleProps::default(),
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::StaticText,
            ),
        };
        kbd.config((*crate::config::current().kbd).clone())
    }

    /// Key-combination cap: one cap per part joined by the separator
    /// (default `"+"`), e.g. `Kbd::combo(&["Ctrl", "Shift", "P"])`.
    #[must_use]
    pub fn combo(parts: &[&str]) -> Kbd {
        let mut kbd = Kbd::new("");
        kbd.keys = parts
            .iter()
            .map(|part| gpui::SharedString::from((*part).to_owned()))
            .collect();
        kbd
    }

    /// Parse a combo string on `separator` into caps: splits on
    /// `separator` (default `'+'`), trims each part, drops empties.
    /// An empty/blank input yields a single empty cap.
    #[must_use]
    pub fn combo_str(input: &str, separator: char) -> Kbd {
        let parts: Vec<&str> = input
            .split(separator)
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .collect();
        if parts.is_empty() {
            Kbd::new("")
        } else {
            let mut kbd = Kbd::combo(&parts);
            kbd.separator = gpui::SharedString::from(separator.to_string());
            kbd
        }
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Kbd {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Kbd {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Kbd {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Kbd {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Kbd {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Kbd {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Kbd {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Kbd {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`KbdConfig`]: only set fields are applied;
    /// later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: KbdConfig) -> Kbd {
        if let Some(v) = config.separator {
            self.separator = v;
        }
        if let Some(v) = config.font_family {
            self.font_family = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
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
    pub fn theme(mut self, theme: Theme) -> Kbd {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Kbd {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Kbd {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Kbd {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Kbd {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect state.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Kbd {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Kbd {
        self.identity = Some(key.into());
        self
    }

    /// Separator between combo caps (default `"+"`).
    #[must_use]
    pub fn separator(mut self, separator: impl Into<gpui::SharedString>) -> Kbd {
        self.separator = separator.into();
        self
    }

    /// Monospace font family (default `"Consolas"`).
    #[must_use]
    pub fn font_family(mut self, family: impl Into<gpui::SharedString>) -> Kbd {
        self.font_family = family.into();
        self
    }
}

impl IntoElement for Kbd {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            let mut joined = String::new();
            for (index, key) in self.keys.iter().enumerate() {
                if index > 0 {
                    joined.push_str(&self.separator);
                }
                joined.push_str(key);
            }
            if !joined.is_empty() {
                a11y_info.name = Some(joined.into());
            }
        }
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;

        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(1.0));
        for (index, key) in self.keys.iter().enumerate() {
            if index > 0 {
                row = row.child(
                    div()
                        .typography_token(tokens, TextSize::Xs, Weight::Normal, LineHeight::Snug)
                        .text_color(theme.colors.get(SemanticColor::MutedForeground))
                        .child(self.separator.clone()),
                );
            }
            row = row.child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .min_w(tokens.spacing(6.0))
                    .h(tokens.spacing(6.0))
                    .px(tokens.spacing(1.5))
                    .rounded_token(tokens, Radius::Sm)
                    .border_1()
                    .border_color(theme.colors.get(SemanticColor::Border))
                    .bg(theme.colors.get(SemanticColor::Muted))
                    .text_color(theme.colors.get(SemanticColor::Foreground))
                    .typography_token(tokens, TextSize::Xs, Weight::Medium, LineHeight::Snug)
                    .font_family(self.font_family.clone())
                    .child(key.clone()),
            );
        }

        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                self.styles.apply_all(row, &theme, false).into_any_element(),
                comp_id.as_ref(),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            None,
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for KbdConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for KbdConfig {
    fn merged(self, other: KbdConfig) -> KbdConfig {
        KbdConfig {
            separator: other.separator.or(self.separator),
            font_family: other.font_family.or(self.font_family),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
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
