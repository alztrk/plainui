//! Label: form label text, optionally with a required-field marker and
//! optionally backed by a [`SelectableTextState`].

use super::selectable_text::SelectableTextState;
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};
use gpui::{Div, Entity, IntoElement, ParentElement, Styled, div};

/// Reusable label configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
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
}

impl LabelConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> LabelConfig {
        LabelConfig {
            size: None,
            weight: None,
            required: None,
            styles: StyleProps::new(),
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
    selectable: Option<Entity<SelectableTextState>>,
    styles: StyleProps,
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
        Label {
            styles: StyleProps::default(),
            text: text.into(),
            theme: None,
            size: TextSize::Sm,
            weight: crate::config::current()
                .font_weight_default
                .unwrap_or(Weight::Medium),
            line_height: LineHeight::Snug,
            required: false,
            selectable: None,
        }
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
    /// later builders override the config.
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
        self
    }
    /// Theme for colours/typography tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Label {
        self.theme = Some(theme);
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

    /// Render through a selectable-text entity instead of a plain div
    /// (the entity's text should match this label's text).
    #[must_use]
    pub fn selectable(mut self, state: Entity<SelectableTextState>) -> Label {
        self.selectable = Some(state);
        self
    }
}

impl IntoElement for Label {
    type Element = Div;

    fn into_element(self) -> Div {
        let theme = resolve_theme(self.theme.clone());
        let mut row = div()
            .flex()
            .flex_row()
            .items_baseline()
            .gap(theme.tokens.spacing(1.0));
        if let Some(state) = self.selectable {
            row = row.child(state);
        } else {
            row = row.child(
                div()
                    .typography_token(&theme.tokens, self.size, self.weight, self.line_height)
                    .text_theme(&theme, SemanticColor::Foreground)
                    .child(self.text.clone()),
            );
        }
        if self.required {
            row = row.child(
                div()
                    .typography_token(&theme.tokens, self.size, Weight::SemiBold, self.line_height)
                    .text_theme(&theme, SemanticColor::Destructive)
                    .child("*"),
            );
        }
        self.styles.apply_all(row, &theme, false)
    }
}

impl crate::config::ComponentConfigMerge for LabelConfig {
    fn merged(self, other: LabelConfig) -> LabelConfig {
        LabelConfig {
            size: other.size.or(self.size),
            weight: other.weight.or(self.weight),
            required: other.required.or(self.required),
            styles: self.styles.merge(other.styles),
        }
    }
}
