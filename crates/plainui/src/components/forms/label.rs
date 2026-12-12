//! Label: form label text, optionally with a required-field marker and
//! optionally backed by a [`SelectableTextState`].

use super::selectable_text::SelectableTextState;
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};
use gpui::{
    AnyElement, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Styled, div,
};

/// Reusable label configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
/// Text label for form fields.
pub struct LabelConfig {
    /// Text size.
    pub size: Option<TextSize>,
    /// Font weight.
    pub weight: Option<Weight>,
    /// Required marker.
    pub required: Option<bool>,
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

impl LabelConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> LabelConfig {
        LabelConfig {
            size: None,
            weight: None,
            required: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set size.
    #[must_use]
    pub const fn size(mut self, value: TextSize) -> LabelConfig {
        self.size = Some(value);
        self
    }

    /// Set weight.
    #[must_use]
    pub const fn weight(mut self, value: Weight) -> LabelConfig {
        self.weight = Some(value);
        self
    }

    /// Set required.
    #[must_use]
    pub const fn required(mut self, value: bool) -> LabelConfig {
        self.required = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> LabelConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> LabelConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> LabelConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> LabelConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> LabelConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> LabelConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}
/// Text label.
#[derive(Clone)]
pub struct Label {
    text: gpui::SharedString,
    theme: Option<Theme>,
    size: TextSize,
    weight: Weight,
    line_height: LineHeight,
    required: bool,
    for_focus_handle: Option<FocusHandle>,
    selectable: Option<Entity<SelectableTextState>>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Label {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Label")
            .field("text", &self.text)
            .field("required", &self.required)
            .finish_non_exhaustive()
    }
}

impl Label {
    /// New label with the given text.
    #[must_use]
    pub fn new(text: impl Into<gpui::SharedString>) -> Label {
        let mut label = Label {
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Label,
            ),
            text: text.into(),
            theme: None,
            size: TextSize::Sm,
            weight: crate::config::current()
                .font_weight_default
                .unwrap_or(Weight::Medium),
            line_height: LineHeight::Snug,
            required: false,
            for_focus_handle: None,
            selectable: None,
            identity: None,
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().label.clone();
        if let Some(size) = defaults.size {
            label.size = size;
        }
        if let Some(weight) = defaults.weight {
            label.weight = weight;
        }
        if let Some(required) = defaults.required {
            label.required = required;
        }
        if let Some(motion) = defaults.motion {
            label.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            label.effect = Some(*effect);
        }
        label.config((*crate::config::current().label).clone())
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Label {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Label {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Label {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Label {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Label {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Label {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Label {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Label {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`LabelConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: LabelConfig) -> Label {
        if let Some(v) = config.size {
            self.size = v;
        }
        if let Some(v) = config.weight {
            self.weight = v;
        }
        if let Some(v) = config.required {
            self.required = v;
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
    /// Theme for colours/typography tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Label {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Label {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Label {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Label {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Label {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> Label {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Explicit element identity for config-level motion/effect
    /// state (defaults to structural (positional) identity; set this when several instances of
    /// this component carry motion/effect).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Label {
        self.identity = Some(id.into());
        self
    }
    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`; prefer keys in dynamic lists so
    /// identity survives reordering).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Label {
        self.identity = Some(key.into());
        self
    }

    /// Font size step.
    #[must_use]
    pub fn size(mut self, size: TextSize) -> Label {
        self.size = size;
        self
    }

    /// Font weight.
    #[must_use]
    pub fn weight(mut self, weight: Weight) -> Label {
        self.weight = weight;
        self
    }

    /// Line-height step.
    #[must_use]
    pub fn line_height(mut self, line_height: LineHeight) -> Label {
        self.line_height = line_height;
        self
    }

    /// Show a destructive `*` required-field marker.
    #[must_use]
    pub fn required(mut self, required: bool) -> Label {
        self.required = required;
        self
    }

    /// Associate this label with a control by its focus handle:
    /// clicking the label focuses the control (and the label shows
    /// a pointing-hand cursor). The builder name follows the crate's
    /// `for_*` association pattern (`AccessibilityInfo::for_role`,
    /// `GroupPosition::for_index`, …) rather than the `focus_handle`
    /// builder used for a component's *own* handle — this handle
    /// belongs to the associated control, not to the label.
    ///
    /// Accessibility: the label keeps the `Label` role and its
    /// accessible name is set from the visible text (unless
    /// `.accessible_label(..)` overrides it). `AccessibilityInfo`
    /// has no label→control association field (`labelled_by` is the
    /// inverse direction — a control naming its label), so no
    /// association field is set here; controls that need the
    /// explicit relationship should set `.labelled_by(..)` on their
    /// own accessibility config.
    #[must_use]
    pub fn for_focus(mut self, handle: FocusHandle) -> Label {
        self.for_focus_handle = Some(handle);
        if self.accessibility.name.is_none() {
            self.accessibility.name = Some(self.text.clone());
        }
        self
    }

    /// Render through a selectable-text entity instead of a plain div
    /// (the entity's text should match this label's text).
    #[must_use]
    pub fn selectable(mut self, state: Entity<SelectableTextState>) -> Label {
        self.selectable = Some(state);
        self
    }
}

impl IntoElement for Label {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name = Some(self.text.clone());
        }
        let a11y_focus = None;
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let mut row = div()
            .flex()
            .flex_row()
            .items_baseline()
            .gap(theme.tokens.spacing(1.0));
        if let Some(state) = self.selectable {
            row = row.child(state);
        } else {
            // `text_transform` affects display text only (the
            // accessibility name above keeps the original).
            // `text_indent` becomes leading padding on the label
            // block (GPUI has no first-line indent; labels are
            // normally single-line).
            let display_text = self
                .styles
                .style
                .text_transform
                .unwrap_or_default()
                .apply(&self.text);
            let mut text_div = div()
                .typography_token(&theme.tokens, self.size, self.weight, self.line_height)
                .text_theme(&theme, SemanticColor::Foreground);
            if let Some(indent) = self.styles.style.text_indent {
                text_div = text_div.pl(indent);
            }
            row = row.child(text_div.child(display_text));
        }
        if self.required {
            row = row.child(
                div()
                    .typography_token(&theme.tokens, self.size, Weight::SemiBold, self.line_height)
                    .text_theme(&theme, SemanticColor::Destructive)
                    .child("*"),
            );
        }
        if let Some(handle) = &self.for_focus_handle {
            let handle = handle.clone();
            row = row.cursor(gpui::CursorStyle::PointingHand).on_mouse_up(
                gpui::MouseButton::Left,
                move |_event, window, cx| {
                    handle.focus(window, cx);
                    crate::focus::track(window, &handle);
                },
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
            a11y_focus,
        )
    }
}

impl LabelConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> LabelConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for LabelConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for LabelConfig {
    fn merged(self, other: LabelConfig) -> LabelConfig {
        LabelConfig {
            size: other.size.or(self.size),
            weight: other.weight.or(self.weight),
            required: other.required.or(self.required),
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
