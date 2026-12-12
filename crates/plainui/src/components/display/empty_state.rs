//! EmptyState: centred icon, title, description and optional
//! action slot(s) for empty collections/views.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{AnyElement, ElementId, Hsla, IntoElement, ParentElement, Styled, div};

/// Reusable empty-state configuration (static data only; action
/// slots stay on the builder). Apply with `.config(..)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EmptyStateConfig {
    /// Icon tint role (defaults to muted foreground).
    pub icon_color: Option<SemanticColor>,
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

impl EmptyStateConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> EmptyStateConfig {
        EmptyStateConfig {
            icon_color: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set icon_color.
    #[must_use]
    pub const fn icon_color(mut self, value: SemanticColor) -> EmptyStateConfig {
        self.icon_color = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> EmptyStateConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> EmptyStateConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> EmptyStateConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> EmptyStateConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> EmptyStateConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> EmptyStateConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Centred placeholder for "nothing here yet" surfaces.
pub struct EmptyState {
    theme: Option<Theme>,
    title: Option<gpui::SharedString>,
    description: Option<gpui::SharedString>,
    icon: Option<AnyElement>,
    icon_color: Option<SemanticColor>,
    actions: Vec<AnyElement>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for EmptyState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EmptyState")
            .field("title", &self.title)
            .field("actions", &self.actions.len())
            .finish_non_exhaustive()
    }
}

impl EmptyState {
    /// New empty state (set at least a title).
    #[must_use]
    pub fn new() -> EmptyState {
        let state = EmptyState {
            theme: None,
            title: None,
            description: None,
            icon: None,
            icon_color: None,
            actions: Vec::new(),
            styles: StyleProps::default(),
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        };
        state.config((*crate::config::current().empty_state).clone())
    }

    /// New empty state with `title`.
    #[must_use]
    pub fn titled(title: impl Into<gpui::SharedString>) -> EmptyState {
        EmptyState::new().title(title)
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> EmptyState {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> EmptyState {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> EmptyState {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> EmptyState {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> EmptyState {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> EmptyState {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> EmptyState {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> EmptyState {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`EmptyStateConfig`]: only set fields are
    /// applied; later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: EmptyStateConfig) -> EmptyState {
        if let Some(v) = config.icon_color {
            self.icon_color = Some(v);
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
    pub fn theme(mut self, theme: Theme) -> EmptyState {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> EmptyState {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> EmptyState {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> EmptyState {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> EmptyState {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect state.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> EmptyState {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> EmptyState {
        self.identity = Some(key.into());
        self
    }

    /// Title text under the icon.
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> EmptyState {
        self.title = Some(title.into());
        self
    }

    /// Description text under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<gpui::SharedString>) -> EmptyState {
        self.description = Some(description.into());
        self
    }

    /// Centred icon slot (rendered in a muted circle).
    #[must_use]
    pub fn icon(mut self, icon: impl IntoElement) -> EmptyState {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Icon tint role (defaults to muted foreground).
    #[must_use]
    pub fn icon_color(mut self, color: SemanticColor) -> EmptyState {
        self.icon_color = Some(color);
        self
    }

    /// Append an action element (button etc.); actions render in a
    /// centred row under the description.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> EmptyState {
        self.actions.push(action.into_any_element());
        self
    }
}

impl Default for EmptyState {
    fn default() -> EmptyState {
        EmptyState::new()
    }
}

impl IntoElement for EmptyState {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name.clone_from(&self.title);
        }
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;

        let mut column = div()
            .flex()
            .flex_col()
            .items_center()
            .gap(tokens.spacing(3.0))
            .p(tokens.spacing(8.0));

        if let Some(icon) = self.icon {
            let tint: Hsla = theme
                .colors
                .get(self.icon_color.unwrap_or(SemanticColor::MutedForeground));
            column = column.child(
                div()
                    .size(tokens.spacing(16.0))
                    .rounded_token(tokens, Radius::Full)
                    .bg(theme.colors.get(SemanticColor::Muted))
                    .text_color(tint)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon),
            );
        }
        if let Some(title) = &self.title {
            column = column.child(
                div()
                    .typography_token(tokens, TextSize::Md, Weight::SemiBold, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::Foreground)
                    .child(title.clone()),
            );
        }
        if let Some(description) = &self.description {
            column = column.child(
                div()
                    .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal)
                    .text_theme(&theme, SemanticColor::MutedForeground)
                    .child(description.clone()),
            );
        }
        if !self.actions.is_empty() {
            let mut row = div()
                .flex()
                .flex_row()
                .items_center()
                .justify_center()
                .gap(tokens.spacing(2.0))
                .pt(tokens.spacing(2.0));
            for action in self.actions {
                row = row.child(action);
            }
            column = column.child(row);
        }

        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                self.styles
                    .apply_all(column, &theme, false)
                    .into_any_element(),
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

impl crate::accessibility::ComponentAccessibilityConfig for EmptyStateConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for EmptyStateConfig {
    fn merged(self, other: EmptyStateConfig) -> EmptyStateConfig {
        EmptyStateConfig {
            icon_color: other.icon_color.or(self.icon_color),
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
