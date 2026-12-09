//! SplitPanel: a typed, styled wrapper over the layout engine's
//! [`Split`](crate::layout_engine::layout::Split) two-pane
//! primitive.
//!
//! Decision (non-duplicative): `Split` already implements the
//! ratio-based two-pane layout (flex-basis fractions + gap) in
//! `layout_engine`; re-implementing it here would fork layout
//! behaviour. `SplitPanel` therefore owns only component concerns
//! — identity, theme, `StyleProps`, accessibility — and delegates
//! pane sizing to `Split`. For a *draggable* divider use
//! [`ResizablePanel`](super::resizable_panel::ResizablePanel),
//! which builds its own panes instead.

use crate::components::display::separator::Orientation;
use crate::layout_engine::layout::Split;
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

/// Reusable split panel configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SplitPanelConfig {
    /// Pane orientation.
    pub orientation: Option<Orientation>,
    /// First pane share of the main axis (0.0–1.0).
    pub ratio: Option<f32>,
    /// Gap between panes (logical px).
    pub gap: Option<f32>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl SplitPanelConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> SplitPanelConfig {
        SplitPanelConfig {
            orientation: None,
            ratio: None,
            gap: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set orientation.
    #[must_use]
    pub const fn orientation(mut self, value: Orientation) -> SplitPanelConfig {
        self.orientation = Some(value);
        self
    }

    /// Set first-pane ratio.
    #[must_use]
    pub const fn ratio(mut self, value: f32) -> SplitPanelConfig {
        self.ratio = Some(value);
        self
    }

    /// Set pane gap (logical px).
    #[must_use]
    pub const fn gap(mut self, value: f32) -> SplitPanelConfig {
        self.gap = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> SplitPanelConfig {
        self.custom_variant = Some(value);
        self
    }
}

/// Two-pane split (wrapper over layout-engine `Split`).
pub struct SplitPanel {
    id: ElementId,
    theme: Option<Theme>,
    orientation: Orientation,
    ratio: f32,
    gap: Option<f32>,
    first: Option<AnyElement>,
    second: Option<AnyElement>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for SplitPanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplitPanel")
            .field("orientation", &self.orientation)
            .field("ratio", &self.ratio)
            .finish_non_exhaustive()
    }
}

impl SplitPanel {
    /// New horizontal split panel (ratio 0.5).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> SplitPanel {
        SplitPanel {
            id: id.into(),
            theme: None,
            orientation: Orientation::Horizontal,
            ratio: 0.5,
            gap: None,
            first: None,
            second: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        }
    }

    /// Apply a reusable [`SplitPanelConfig`]: only set fields apply.
    #[must_use]
    pub fn config(mut self, config: SplitPanelConfig) -> SplitPanel {
        if let Some(v) = config.orientation {
            self.orientation = v;
        }
        if let Some(v) = config.ratio {
            self.ratio = v.clamp(0.0, 1.0);
        }
        if let Some(v) = config.gap {
            self.gap = Some(v.max(0.0));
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
    pub fn theme(mut self, theme: Theme) -> SplitPanel {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> SplitPanel {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> SplitPanel {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> SplitPanel {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> SplitPanel {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> SplitPanel {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Pane orientation: horizontal (side by side, default) or vertical.
    #[must_use]
    pub fn orientation(mut self, orientation: Orientation) -> SplitPanel {
        self.orientation = orientation;
        self
    }

    /// First pane share of the main axis (0.0–1.0, clamped).
    #[must_use]
    pub fn ratio(mut self, ratio: f32) -> SplitPanel {
        self.ratio = ratio.clamp(0.0, 1.0);
        self
    }

    /// Gap between panes in logical px.
    #[must_use]
    pub fn gap(mut self, gap: f32) -> SplitPanel {
        self.gap = Some(gap.max(0.0));
        self
    }

    /// First pane content.
    #[must_use]
    pub fn first(mut self, content: impl IntoElement) -> SplitPanel {
        self.first = Some(content.into_any_element());
        self
    }

    /// Second pane content.
    #[must_use]
    pub fn second(mut self, content: impl IntoElement) -> SplitPanel {
        self.second = Some(content.into_any_element());
        self
    }
}

impl IntoElement for SplitPanel {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let mut split = match self.orientation {
            Orientation::Horizontal => Split::horizontal(),
            Orientation::Vertical => Split::vertical(),
        }
        .ratio(self.ratio);
        if let Some(gap) = self.gap {
            split = split.gap(gap);
        }
        if let Some(first) = self.first.take() {
            split = split.first(first);
        }
        if let Some(second) = self.second.take() {
            split = split.second(second);
        }
        let root = div().id(self.id.clone()).flex().size_full().child(split);
        let a11y_info = self.accessibility.clone();
        let styled = self.styles.apply_all(root, &theme, false);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, None)
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SplitPanelConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}
