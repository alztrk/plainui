//! Skeleton: shimmering placeholder blocks while content loads.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{DurationToken, Radius};
use gpui::{Animation, AnimationExt, Div, Hsla, IntoElement, ParentElement, Styled, div};

/// Placeholder shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkeletonShape {
    /// Rounded rectangle block.
    Block,
    /// Circle.
    Circle,
    /// A stack of text lines (widths taper on the last line).
    Text,
}

/// Reusable skeleton configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
/// Shimmering skeleton placeholder.
pub struct SkeletonConfig {
    /// Shape.
    pub shape: Option<SkeletonShape>,
    /// Text line count.
    pub lines: Option<usize>,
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

impl SkeletonConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> SkeletonConfig {
        SkeletonConfig {
            shape: None,
            lines: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set shape.
    #[must_use]
    pub const fn shape(mut self, value: SkeletonShape) -> SkeletonConfig {
        self.shape = Some(value);
        self
    }

    /// Set lines.
    #[must_use]
    pub const fn lines(mut self, value: usize) -> SkeletonConfig {
        self.lines = Some(value);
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
/// Shimmering skeleton placeholder.
#[derive(Clone, Debug)]
pub struct Skeleton {
    duration: Option<std::time::Duration>,
    theme: Option<Theme>,
    shape: SkeletonShape,
    lines: usize,
    id: gpui::ElementId,
    width_steps: f32,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl Skeleton {
    /// New block skeleton.
    #[must_use]
    pub fn new(id: impl Into<gpui::ElementId>) -> Skeleton {
        let skeleton = Skeleton {
            duration: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            )
            .decorative(true),
            theme: None,
            shape: SkeletonShape::Block,
            lines: 3,
            id: id.into(),
            width_steps: 40.0,
            motion: None,
            effect: None,
        };
        skeleton.config((*crate::config::current().skeleton).clone())
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Skeleton {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Skeleton {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Skeleton {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Skeleton {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Skeleton {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Skeleton {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Skeleton {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Skeleton {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`SkeletonConfig`]: only set fields are applied;
    /// later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: SkeletonConfig) -> Skeleton {
        if let Some(v) = config.shape {
            self.shape = v;
        }
        if let Some(v) = config.lines {
            self.lines = v;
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
    pub fn theme(mut self, theme: Theme) -> Skeleton {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Skeleton {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Skeleton {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Skeleton {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Skeleton {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> Skeleton {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Shape.
    #[must_use]
    pub fn shape(mut self, shape: SkeletonShape) -> Skeleton {
        self.shape = shape;
        self
    }

    /// Pulse period. Use zero to render a static placeholder.
    #[must_use]
    pub fn duration(mut self, duration: std::time::Duration) -> Self {
        self.duration = Some(duration);
        self
    }

    /// Number of text lines for `SkeletonShape::Text`.
    #[must_use]
    pub fn lines(mut self, lines: usize) -> Skeleton {
        self.lines = lines.max(1);
        self
    }

    /// Block width in spacing steps.
    #[must_use]
    pub fn width_steps(mut self, steps: f32) -> Skeleton {
        self.width_steps = steps.max(1.0);
        self
    }
}

fn shimmer_block(
    theme: &Theme,
    duration: std::time::Duration,
    id: impl Into<gpui::ElementId>,
    radius: Radius,
    make: impl FnOnce(Div) -> Div,
) -> Div {
    if duration.is_zero() {
        return make(div());
    }
    let overlay = div()
        .size_full()
        .rounded_token(&theme.tokens, radius)
        .bg(Hsla {
            a: 0.14,
            ..theme.colors.get(SemanticColor::Foreground)
        })
        .with_animation(
            id.into(),
            Animation::new(duration).repeat(),
            |element, delta| {
                let wave = if delta < 0.5 {
                    delta * 2.0
                } else {
                    2.0 - delta * 2.0
                };
                element.opacity(0.15 + 0.85 * wave)
            },
        );
    make(
        div()
            .relative()
            .child(div().absolute().inset_0().child(overlay)),
    )
}

impl IntoElement for Skeleton {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        let comp_id = self.id.clone();
        let a11y_info = self.accessibility.clone();
        let a11y_focus = None;
        let comp_theme = self.theme.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let base: Hsla = theme.colors.get(SemanticColor::Muted);
        let row_h = tokens.spacing(4.0);
        let duration = if crate::config::current().motion.preference.effective()
            == crate::motion::MotionPreference::Full
        {
            self.duration
                .unwrap_or_else(|| tokens.duration(DurationToken::Slower))
        } else {
            std::time::Duration::ZERO
        };
        let element = match self.shape {
            SkeletonShape::Block => shimmer_block(
                &theme,
                duration,
                (self.id.clone(), "block"),
                Radius::Lg,
                |root| {
                    root.w(tokens.spacing(self.width_steps))
                        .h(tokens.spacing(16.0))
                        .rounded_token(tokens, Radius::Lg)
                        .bg(base)
                },
            ),
            SkeletonShape::Circle => {
                let d = tokens.control_height(crate::tokens::ControlSize::Lg);
                shimmer_block(
                    &theme,
                    duration,
                    (self.id.clone(), "circle"),
                    Radius::Full,
                    |root| root.size(d).rounded_token(tokens, Radius::Full).bg(base),
                )
            }
            SkeletonShape::Text => {
                let mut column = div()
                    .flex()
                    .flex_col()
                    .gap(tokens.spacing(2.0))
                    .w(tokens.spacing(self.width_steps));
                for index in 0..self.lines {
                    let width = if index + 1 == self.lines && self.lines > 1 {
                        tokens.spacing(self.width_steps * 0.6)
                    } else {
                        tokens.spacing(self.width_steps)
                    };
                    let line_id: gpui::ElementId =
                        (self.id.clone(), format!("line-{index}")).into();
                    column = column.child(shimmer_block(
                        &theme,
                        duration,
                        line_id,
                        Radius::Sm,
                        |root| {
                            root.w(width)
                                .h(row_h)
                                .rounded_token(tokens, Radius::Sm)
                                .bg(base)
                        },
                    ));
                }
                column
            }
        };
        let root = self.styles.apply_all(element, &theme, false);
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                root.into_any_element(),
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
        )
    }
}

impl SkeletonConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> SkeletonConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SkeletonConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for SkeletonConfig {
    fn merged(self, other: SkeletonConfig) -> SkeletonConfig {
        SkeletonConfig {
            shape: other.shape.or(self.shape),
            lines: other.lines.or(self.lines),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: other.motion_trigger,
            effect: other.effect.or(self.effect),
        }
    }
}
