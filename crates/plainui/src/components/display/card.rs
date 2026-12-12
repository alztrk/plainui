//! Card: a composited surface container with optional header/footer.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleColor, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{AnyElement, ElementId, Hsla, IntoElement, ParentElement, Styled, div};

/// Reusable card configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CardConfig {
    /// Elevated shadow.
    pub elevated: Option<bool>,
    /// Inner padding spacing steps.
    pub padding_steps: Option<f32>,
    /// Background colour reference.
    pub background: Option<StyleColor>,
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

impl CardConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> CardConfig {
        CardConfig {
            elevated: None,
            padding_steps: None,
            background: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set elevated.
    #[must_use]
    pub const fn elevated(mut self, value: bool) -> CardConfig {
        self.elevated = Some(value);
        self
    }

    /// Set padding_steps.
    #[must_use]
    pub const fn padding_steps(mut self, value: f32) -> CardConfig {
        self.padding_steps = Some(value);
        self
    }

    /// Set background.
    #[must_use]
    pub const fn background(mut self, value: StyleColor) -> CardConfig {
        self.background = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> CardConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> CardConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> CardConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> CardConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> CardConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> CardConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}
/// Surface card container.
pub struct Card {
    theme: Option<Theme>,
    title: Option<gpui::SharedString>,
    description: Option<gpui::SharedString>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    children: Vec<AnyElement>,
    elevated: bool,
    padding_steps: f32,
    background: Option<Hsla>,
    styles: StyleProps,
    background_style: Option<StyleColor>,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Card")
            .field("title", &self.title)
            .field("elevated", &self.elevated)
            .field("children", &self.children.len())
            .finish_non_exhaustive()
    }
}

impl Card {
    /// New empty card.
    #[must_use]
    pub fn new() -> Card {
        let mut card = Card {
            theme: None,
            title: None,
            description: None,
            header: None,
            footer: None,
            children: Vec::new(),
            elevated: false,
            padding_steps: 4.0,
            background: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
            background_style: None,
            identity: None,
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().card.clone();
        if let Some(elevated) = defaults.elevated {
            card.elevated = elevated;
        }
        if let Some(steps) = defaults.padding_steps {
            card.padding_steps = steps.max(0.0);
        }
        if let Some(background) = defaults.background {
            card.background_style = Some(background);
        }
        if let Some(motion) = defaults.motion {
            card.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            card.effect = Some(*effect);
        }
        card.config((*crate::config::current().card).clone())
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> Card {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Card {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Card {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Card {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Card {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Card {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Card {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Card {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`CardConfig`]: only set fields are applied;
    /// later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: CardConfig) -> Card {
        if let Some(v) = config.elevated {
            self.elevated = v;
        }
        if let Some(v) = config.padding_steps {
            self.padding_steps = v.max(0.0);
        }
        if let Some(v) = config.background {
            self.background_style = Some(v);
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
    pub fn theme(mut self, theme: Theme) -> Card {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Card {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Card {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Card {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Card {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect
    /// state (defaults to structural
    /// (positional) identity; set a key for dynamic lists).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Card {
        self.identity = Some(id.into());
        self
    }
    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`; prefer keys in dynamic lists so
    /// identity survives reordering).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Card {
        self.identity = Some(key.into());
        self
    }

    /// Title text in the header area.
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> Card {
        self.title = Some(title.into());
        self
    }

    /// Description text under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<gpui::SharedString>) -> Card {
        self.description = Some(description.into());
        self
    }

    /// Custom header content (overrides title/description rendering
    /// when set; title/description are ignored then).
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Card {
        self.header = Some(header.into_any_element());
        self
    }

    /// Footer content pinned at the card bottom.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Card {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Append a body child.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Card {
        self.children.push(child.into_any_element());
        self
    }

    /// Elevate with a medium shadow (defaults to flat bordered surface).
    #[must_use]
    pub fn elevated(mut self, elevated: bool) -> Card {
        self.elevated = elevated;
        self
    }

    /// Inner padding in spacing steps (default 4).
    #[must_use]
    pub fn padding_steps(mut self, steps: f32) -> Card {
        self.padding_steps = steps.max(0.0);
        self
    }

    /// Background override.
    #[must_use]
    pub fn background(mut self, background: Hsla) -> Card {
        self.background = Some(background);
        self
    }
}

impl Default for Card {
    fn default() -> Card {
        Card::new()
    }
}

impl IntoElement for Card {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let a11y_info = self.accessibility.clone();
        let a11y_focus = None;
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let bg = self
            .background_style
            .map_or_else(|| self.background, |c| Some(c.resolve(&theme)))
            .unwrap_or_else(|| theme.colors.get(SemanticColor::Surface));
        let mut card = div()
            .flex()
            .flex_col()
            .gap(tokens.spacing(3.0))
            .p(tokens.spacing(self.padding_steps))
            .rounded_token(tokens, Radius::Lg)
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .bg(bg);
        if self.elevated {
            card = card.shadow_theme(&theme, ShadowLevel::Md);
        }
        match self.header {
            Some(header) => {
                card = card.child(header);
            }
            None => {
                if self.title.is_some() || self.description.is_some() {
                    let mut header = div().flex().flex_col().gap(tokens.spacing(1.0));
                    if let Some(title) = &self.title {
                        header = header.child(
                            div()
                                .typography_token(
                                    tokens,
                                    TextSize::Md,
                                    Weight::SemiBold,
                                    LineHeight::Snug,
                                )
                                .text_theme(&theme, SemanticColor::SurfaceForeground)
                                .child(title.clone()),
                        );
                    }
                    if let Some(description) = &self.description {
                        header = header.child(
                            div()
                                .typography_token(
                                    tokens,
                                    TextSize::Sm,
                                    Weight::Normal,
                                    LineHeight::Normal,
                                )
                                .text_theme(&theme, SemanticColor::MutedForeground)
                                .child(description.clone()),
                        );
                    }
                    card = card.child(header);
                }
            }
        }
        for child in self.children {
            card = card.child(child);
        }
        if let Some(footer) = self.footer {
            card = card.child(footer);
        }
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                self.styles
                    .apply_all(card, &theme, false)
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

impl crate::accessibility::ComponentAccessibilityConfig for CardConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for CardConfig {
    fn merged(self, other: CardConfig) -> CardConfig {
        CardConfig {
            elevated: other.elevated.or(self.elevated),
            padding_steps: other.padding_steps.or(self.padding_steps),
            background: other.background.or(self.background),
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
