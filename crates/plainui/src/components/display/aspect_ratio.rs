//! AspectRatio: a container that sizes its child to a fixed
//! width/height ratio.
//!
//! Implemented via GPUI's `aspect_ratio` style field (verified in
//! the vendored GPUI 0.2.2: `style.rs` `aspect_ratio: Option<f32>`,
//! propagated to Taffy in `taffy.rs`), applied through PlainUI's
//! `Style::aspect_ratio` builder — no padding-top trick needed.
//! The child is laid out absolute-fill inside a full-width box, so
//! the ratio is honoured whenever the parent gives a definite width.

use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{AnyElement, ElementId, IntoElement, ParentElement, Styled, div};

/// Reusable aspect-ratio configuration (static data only). Apply
/// with `.config(..)`: only set fields are applied, later builders
/// override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AspectRatioConfig {
    /// Width ÷ height ratio.
    pub ratio: Option<f32>,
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

impl AspectRatioConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> AspectRatioConfig {
        AspectRatioConfig {
            ratio: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set ratio.
    #[must_use]
    pub const fn ratio(mut self, value: f32) -> AspectRatioConfig {
        self.ratio = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> AspectRatioConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> AspectRatioConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> AspectRatioConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> AspectRatioConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> AspectRatioConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> AspectRatioConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Full-width box whose height follows the child's width ÷ ratio.
pub struct AspectRatio {
    theme: Option<Theme>,
    ratio: f32,
    child: Option<AnyElement>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for AspectRatio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AspectRatio")
            .field("ratio", &self.ratio)
            .finish_non_exhaustive()
    }
}

impl AspectRatio {
    /// New box with width ÷ height = `ratio` (non-positive or
    /// non-finite values fall back to 1.0).
    #[must_use]
    pub fn new(ratio: f32) -> AspectRatio {
        let aspect = AspectRatio {
            theme: None,
            ratio: sanitize_ratio(ratio),
            child: None,
            styles: StyleProps::default(),
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        };
        let mut defaults = (*crate::config::current().aspect_ratio).clone();
        defaults.ratio = None;
        aspect.config(defaults)
    }

    /// New box from a `width`/`height` pair (height 0 → ratio 1.0).
    #[must_use]
    pub fn from_size(width: f32, height: f32) -> AspectRatio {
        let ratio = if height > 0.0 && height.is_finite() {
            width / height
        } else {
            1.0
        };
        AspectRatio::new(ratio)
    }

    /// Square box (1:1).
    #[must_use]
    pub fn square() -> AspectRatio {
        AspectRatio::new(1.0)
    }

    /// 16:9 video-style box.
    #[must_use]
    pub fn video() -> AspectRatio {
        AspectRatio::new(16.0 / 9.0)
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> AspectRatio {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> AspectRatio {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> AspectRatio {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> AspectRatio {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> AspectRatio {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> AspectRatio {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> AspectRatio {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> AspectRatio {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`AspectRatioConfig`]: only set fields are
    /// applied; later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: AspectRatioConfig) -> AspectRatio {
        if let Some(v) = config.ratio {
            self.ratio = sanitize_ratio(v);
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
    pub fn theme(mut self, theme: Theme) -> AspectRatio {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> AspectRatio {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> AspectRatio {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> AspectRatio {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> AspectRatio {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect state.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> AspectRatio {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> AspectRatio {
        self.identity = Some(key.into());
        self
    }

    /// Width ÷ height ratio (non-positive/non-finite → 1.0).
    #[must_use]
    pub fn ratio(mut self, ratio: f32) -> AspectRatio {
        self.ratio = sanitize_ratio(ratio);
        self
    }

    /// The child laid out to fill the ratio box.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> AspectRatio {
        self.child = Some(child.into_any_element());
        self
    }
}

impl IntoElement for AspectRatio {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let a11y_info = self.accessibility.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());

        let mut element = div().relative().w_full();
        if let Some(child) = self.child {
            element = element.child(div().absolute().inset_0().child(child));
        }
        // GPUI 0.2.2 has no Styled::aspect_ratio helper; PlainUI's
        // Style builder writes the gpui style field (see module docs).
        let styles = StyleProps {
            style: Style::new()
                .aspect_ratio(self.ratio)
                .merge(self.styles.style),
            ..self.styles
        };
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                styles.apply_all(element, &theme, false).into_any_element(),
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

fn sanitize_ratio(ratio: f32) -> f32 {
    if ratio.is_finite() && ratio > 0.0 {
        ratio
    } else {
        1.0
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for AspectRatioConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for AspectRatioConfig {
    fn merged(self, other: AspectRatioConfig) -> AspectRatioConfig {
        AspectRatioConfig {
            ratio: other.ratio.or(self.ratio),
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
