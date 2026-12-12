//! StatusBar: bottom application bar with left/right (and
//! optional centre) sections separated by a flexible spacer.
//!
//! Height and padding come from theme tokens
//! ([`crate::tokens::ControlSize`] via `control_height`), so the
//! bar follows the active density like every other control.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use crate::tokens::ControlSize;
use gpui::{AnyElement, ElementId, IntoElement, ParentElement, Styled, div};

/// Reusable status bar configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StatusBarConfig {
    /// Control size driving height/padding.
    pub size: Option<ControlSize>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl StatusBarConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> StatusBarConfig {
        StatusBarConfig {
            size: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set size.
    #[must_use]
    pub const fn size(mut self, value: ControlSize) -> StatusBarConfig {
        self.size = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> StatusBarConfig {
        self.custom_variant = Some(value);
        self
    }
}

/// Bottom status bar: left section, flexible spacer, optional
/// centre section, right section.
pub struct StatusBar {
    id: ElementId,
    theme: Option<Theme>,
    size: ControlSize,
    left: Vec<AnyElement>,
    center: Vec<AnyElement>,
    right: Vec<AnyElement>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for StatusBar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StatusBar")
            .field("size", &self.size)
            .field("left", &self.left.len())
            .field("right", &self.right.len())
            .finish_non_exhaustive()
    }
}

impl StatusBar {
    /// New status bar (default height from [`ControlSize::Sm`]).
    /// The active global/scoped config is applied over the
    /// built-in defaults, so explicit `.config(..)`/builders
    /// still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> StatusBar {
        (StatusBar {
            id: id.into(),
            theme: None,
            size: ControlSize::Sm,
            left: Vec::new(),
            center: Vec::new(),
            right: Vec::new(),
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Status,
            ),
        })
        .config((*crate::config::current().status_bar).clone())
    }

    /// Apply a reusable [`StatusBarConfig`]: only set fields apply.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // builder consumes config by value by design
    pub fn config(mut self, config: StatusBarConfig) -> StatusBar {
        if let Some(v) = config.size {
            self.size = v;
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
    pub fn theme(mut self, theme: Theme) -> StatusBar {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> StatusBar {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> StatusBar {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> StatusBar {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> StatusBar {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> StatusBar {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Height/padding size token (default [`ControlSize::Sm`]).
    #[must_use]
    pub fn size(mut self, size: ControlSize) -> StatusBar {
        self.size = size;
        self
    }

    /// Append a left-section element.
    #[must_use]
    pub fn left(mut self, element: impl IntoElement) -> StatusBar {
        self.left.push(element.into_any_element());
        self
    }

    /// Append a centre-section element (rendered around the
    /// middle; the two flexible spacers flank it).
    #[must_use]
    pub fn center(mut self, element: impl IntoElement) -> StatusBar {
        self.center.push(element.into_any_element());
        self
    }

    /// Append a right-section element.
    #[must_use]
    pub fn right(mut self, element: impl IntoElement) -> StatusBar {
        self.right.push(element.into_any_element());
        self
    }
}

impl IntoElement for StatusBar {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let _ = self.id.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let height = tokens.control_height(self.size);
        let mut root = div()
            .flex()
            .flex_row()
            .items_center()
            .w_full()
            .h(height)
            .px(tokens.spacing(3.0))
            .gap(tokens.spacing(3.0))
            .bg(colors.get(SemanticColor::Muted))
            .border_t_1()
            .border_color(colors.get(SemanticColor::Border));
        for element in self.left {
            root = root.child(element);
        }
        root = root.child(div().flex_1());
        let mut centre = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(3.0));
        for element in self.center {
            centre = centre.child(element);
        }
        root = root.child(centre).child(div().flex_1());
        for element in self.right {
            root = root.child(element);
        }
        let a11y_info = self.accessibility.clone();
        let styled = self.styles.apply_all(root, &theme, false);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, None)
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for StatusBarConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}
