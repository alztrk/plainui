//! TitleBar: in-app title bar content — leading slot, title and
//! optional subtitle, flexible spacer, trailing slot.
//!
//! In-app content only: OS window decorations, min/max/close
//! buttons, and window options are shell territory
//! (`crate::app::shell`) and are deliberately not attempted here.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, LineHeight, TextSize, Weight};
use gpui::{AnyElement, ElementId, IntoElement, ParentElement, Styled, div};

/// Reusable title bar configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TitleBarConfig {
    /// Compact height variant.
    pub dense: Option<bool>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl TitleBarConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> TitleBarConfig {
        TitleBarConfig {
            dense: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set dense (compact) height.
    #[must_use]
    pub const fn dense(mut self, value: bool) -> TitleBarConfig {
        self.dense = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> TitleBarConfig {
        self.custom_variant = Some(value);
        self
    }
}

/// In-app title bar content (not OS window chrome).
pub struct TitleBar {
    id: ElementId,
    theme: Option<Theme>,
    title: Option<gpui::SharedString>,
    subtitle: Option<gpui::SharedString>,
    leading_slot: Option<AnyElement>,
    trailing_slot: Option<AnyElement>,
    dense: bool,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for TitleBar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TitleBar")
            .field("title", &self.title)
            .field("dense", &self.dense)
            .finish_non_exhaustive()
    }
}

impl TitleBar {
    /// New title bar (empty; set `.title(..)` for the heading).
    /// The active global/scoped config is applied over the
    /// built-in defaults, so explicit `.config(..)`/builders
    /// still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> TitleBar {
        (TitleBar {
            id: id.into(),
            theme: None,
            title: None,
            subtitle: None,
            leading_slot: None,
            trailing_slot: None,
            dense: false,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        })
        .config((*crate::config::current().title_bar).clone())
    }

    /// Apply a reusable [`TitleBarConfig`]: only set fields apply.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // builder consumes config by value by design
    pub fn config(mut self, config: TitleBarConfig) -> TitleBar {
        if let Some(v) = config.dense {
            self.dense = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> TitleBar {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> TitleBar {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> TitleBar {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> TitleBar {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> TitleBar {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> TitleBar {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Title text (rendered as a heading-styled label).
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> TitleBar {
        self.title = Some(title.into());
        self
    }

    /// Subtitle text under/beside the title (muted, smaller).
    #[must_use]
    pub fn subtitle(mut self, subtitle: impl Into<gpui::SharedString>) -> TitleBar {
        self.subtitle = Some(subtitle.into());
        self
    }

    /// Leading slot (icon/avatar before the title).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> TitleBar {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Trailing slot (actions after the flexible spacer).
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> TitleBar {
        self.trailing_slot = Some(element.into_any_element());
        self
    }

    /// Compact height (token `ControlSize::Md` instead of `Lg`).
    #[must_use]
    pub fn dense(mut self, dense: bool) -> TitleBar {
        self.dense = dense;
        self
    }
}

impl IntoElement for TitleBar {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let _ = self.id.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let height = tokens.control_height(if self.dense {
            ControlSize::Md
        } else {
            ControlSize::Lg
        });
        let mut root = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .h(height)
            .px(tokens.spacing(3.0))
            .gap(tokens.spacing(3.0))
            .bg(colors.get(SemanticColor::Surface))
            .border_b_1()
            .border_color(colors.get(SemanticColor::Border));
        if let Some(leading) = self.leading_slot.take() {
            root = root.child(div().flex().items_center().child(leading));
        }
        let mut titles = div().flex().flex_col().justify_center();
        if let Some(title) = &self.title {
            if self.subtitle.is_some() {
                titles = titles.gap(tokens.spacing(0.5));
            }
            titles = titles.child(
                div()
                    .typography_token(tokens, TextSize::Base, Weight::SemiBold, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::Foreground)
                    .child(title.clone()),
            );
        }
        if let Some(subtitle) = &self.subtitle {
            titles = titles.child(
                div()
                    .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::MutedForeground)
                    .child(subtitle.clone()),
            );
        }
        root = root.child(titles).child(div().flex_1());
        if let Some(trailing) = self.trailing_slot.take() {
            root = root.child(div().flex().items_center().child(trailing));
        }
        let a11y_info = self.accessibility.clone();
        let styled = self.styles.apply_all(root, &theme, false);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, None)
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for TitleBarConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}
