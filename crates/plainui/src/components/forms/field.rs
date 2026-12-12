//! Field and FieldGroup: label + control + description/error layout.
//!
//! A `Field`arranges a [`Label`], an arbitrary control element, an
//! optional description line, and an optional error line in a
//! consistent vertical rhythm (or horizontal label/control layout).
//! Business validation stays with the application: pass the resulting
//! message to [`Field::error`]; PlainUI only presents it and exposes
//! it through the accessibility description.

use gpui::{
    AnyElement, App, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Styled,
    Window, div,
};

use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};

/// Label + control + helper/error layout for one form field.
pub struct Field {
    theme: Option<Theme>,
    label: Option<String>,
    required: bool,
    control: Option<AnyElement>,
    description: Option<String>,
    error: Option<String>,
    disabled: bool,
    horizontal: bool,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl Default for Field {
    fn default() -> Self {
        Self::new("")
    }
}

impl Field {
    /// New field with `label` as its label text.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Field {
        let label = label.into();
        Field {
            theme: None,
            label: (!label.is_empty()).then_some(label),
            required: false,
            control: None,
            description: None,
            error: None,
            disabled: false,
            horizontal: false,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        }
    }

    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Field {
        self.theme = Some(theme);
        self
    }

    /// Mark the label as required (asterisk via `Label`).
    #[must_use]
    pub fn required(mut self, required: bool) -> Field {
        self.required = required;
        self
    }

    /// The control element (input, select, switch, ...).
    #[must_use]
    pub fn control(mut self, control: impl IntoElement) -> Field {
        self.control = Some(control.into_any_element());
        self
    }

    /// Helper/description text below the control.
    #[must_use]
    pub fn description(mut self, text: impl Into<String>) -> Field {
        self.description = Some(text.into());
        self
    }

    /// Error message below the control (destructive colour; also
    /// exposed as the accessibility description).
    #[must_use]
    pub fn error(mut self, error: impl Into<String>) -> Field {
        self.error = Some(error.into());
        self
    }

    /// Disabled presentation (mutes the label; the control itself
    /// keeps its own disabled handling).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Field {
        self.disabled = disabled;
        self
    }

    /// Horizontal layout: fixed-width label column, control beside it.
    #[must_use]
    pub fn horizontal(mut self, horizontal: bool) -> Field {
        self.horizontal = horizontal;
        self
    }

    /// Accessible name override (defaults to the label text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<String>) -> Field {
        self.accessibility.name = Some(label.into().into());
        self
    }
}

impl IntoElement for Field {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let label_el = self.label.as_ref().map(|text| {
            if self.disabled {
                div()
                    .typography_token(&tokens, TextSize::Md, Weight::Medium, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::DisabledForeground)
                    .child(text.clone())
                    .into_any_element()
            } else {
                crate::components::label::Label::new(text.clone())
                    .required(self.required)
                    .theme(theme.clone())
                    .into_any_element()
            }
        });
        let mut lower = div().flex().flex_col().gap(tokens.spacing(1.0));
        if let Some(control) = self.control.take() {
            lower = lower.child(control);
        }
        if let Some(desc) = &self.description {
            lower = lower.child(
                div()
                    .typography_token(&tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::MutedForeground)
                    .child(desc.clone()),
            );
        }
        if let Some(err) = &self.error {
            lower = lower.child(
                div()
                    .typography_token(&tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::Destructive)
                    .child(err.clone()),
            );
        }
        let body: Div = if self.horizontal {
            div()
                .flex()
                .flex_row()
                .items_start()
                .gap(tokens.spacing(4.0))
                .children(label_el.map(|el| div().w(px(140.0)).child(el).into_any_element()))
                .child(lower.flex_1())
        } else {
            div()
                .flex()
                .flex_col()
                .gap(tokens.spacing(1.5))
                .children(label_el)
                .child(lower)
        };
        let mut info = self.accessibility.clone();
        if info.name.is_none() {
            info.name = self.label.clone().map(Into::into);
        }
        if info.description.is_none() {
            info.description = self
                .error
                .clone()
                .or_else(|| self.description.clone())
                .map(Into::into);
        }
        crate::accessibility::wrap_accessible(body.into_any_element(), info, None)
    }
}

use gpui::px;

/// Group of related fields with an optional title/description and
/// shared spacing. Children are typically [`Field`]s.
pub struct FieldGroup {
    theme: Option<Theme>,
    title: Option<String>,
    description: Option<String>,
    children: Vec<AnyElement>,
    disabled: bool,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl Default for FieldGroup {
    fn default() -> Self {
        Self::new()
    }
}

impl FieldGroup {
    /// New empty group.
    #[must_use]
    pub fn new() -> FieldGroup {
        FieldGroup {
            theme: None,
            title: None,
            description: None,
            children: Vec::new(),
            disabled: false,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        }
    }

    /// Group title (semibold label above the fields).
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> FieldGroup {
        self.title = Some(title.into());
        self
    }

    /// Group description below the title.
    #[must_use]
    pub fn description(mut self, text: impl Into<String>) -> FieldGroup {
        self.description = Some(text.into());
        self
    }

    /// Add a child (typically a `Field`).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> FieldGroup {
        self.children.push(child.into_any_element());
        self
    }

    /// Group disabled state (accessibility + title muting; children
    /// keep their own disabled handling).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> FieldGroup {
        self.disabled = disabled;
        self
    }

    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> FieldGroup {
        self.theme = Some(theme);
        self
    }
}

impl IntoElement for FieldGroup {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let mut col = div().flex().flex_col().gap(tokens.spacing(4.0));
        if let Some(title) = &self.title {
            let mut head = div().flex().flex_col().gap(tokens.spacing(1.0));
            head = head.child(
                div()
                    .typography_token(&tokens, TextSize::Md, Weight::SemiBold, LineHeight::Snug)
                    .text_theme(
                        &theme,
                        if self.disabled {
                            SemanticColor::DisabledForeground
                        } else {
                            SemanticColor::Foreground
                        },
                    )
                    .child(title.clone()),
            );
            if let Some(desc) = &self.description {
                head = head.child(
                    div()
                        .typography_token(&tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                        .text_theme(&theme, SemanticColor::MutedForeground)
                        .child(desc.clone()),
                );
            }
            col = col.child(head);
        }
        let mut body = div().flex().flex_col().gap(tokens.spacing(4.0));
        for child in self.children {
            body = body.child(child);
        }
        col = col.child(body);
        let mut info = self.accessibility.clone();
        if info.name.is_none() {
            info.name = self.title.clone().map(Into::into);
        }
        crate::accessibility::wrap_accessible(col.into_any_element(), info, None)
    }
}
