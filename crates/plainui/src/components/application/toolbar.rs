//! Toolbar: a surface bar (horizontal or vertical) holding any
//! elements, organised into groups with separators.
//!
//! Distinct from `ButtonGroup` (which joins buttons into one
//! connected control): a `Toolbar` is a plain container surface —
//! buttons, inputs, labels, or any other elements, grouped for
//! visual spacing, with a density variant controlling padding/gap.
//!
//! Keyboard note: roving arrow-key navigation is *not* built in.
//! Children keep their own focus handles and GPUI tab order; a
//! roving-tabindex helper does not exist in the crate yet, and a
//! per-toolbar focus manager would duplicate the shared focus
//! system. This is documented rather than faked.

use crate::components::display::separator::Orientation;
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{AnyElement, ElementId, IntoElement, ParentElement, Styled, div, px};

/// Toolbar density (padding/gap scale).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToolbarDensity {
    /// Roomy padding (default).
    #[default]
    Comfortable,
    /// Tight padding/gap for secondary bars.
    Compact,
}

/// A visual group of toolbar children (tighter inner gap, no
/// separator line of its own).
#[derive(Default)]
pub struct ToolbarGroup {
    children: Vec<AnyElement>,
}

impl ToolbarGroup {
    /// New empty group.
    #[must_use]
    pub fn new() -> ToolbarGroup {
        ToolbarGroup::default()
    }

    /// Append a child element.
    #[must_use]
    pub fn child(mut self, element: impl IntoElement) -> ToolbarGroup {
        self.children.push(element.into_any_element());
        self
    }
}

enum ToolbarEntry {
    Element(AnyElement),
    Group(Vec<AnyElement>),
    Separator,
    Spacer,
}

/// Reusable toolbar configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolbarConfig {
    /// Bar orientation.
    pub orientation: Option<Orientation>,
    /// Density.
    pub density: Option<ToolbarDensity>,
    /// Wrap children onto additional lines.
    pub wrap: Option<bool>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl ToolbarConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> ToolbarConfig {
        ToolbarConfig {
            orientation: None,
            density: None,
            wrap: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set orientation.
    #[must_use]
    pub const fn orientation(mut self, value: Orientation) -> ToolbarConfig {
        self.orientation = Some(value);
        self
    }

    /// Set density.
    #[must_use]
    pub const fn density(mut self, value: ToolbarDensity) -> ToolbarConfig {
        self.density = Some(value);
        self
    }

    /// Set wrap.
    #[must_use]
    pub const fn wrap(mut self, value: bool) -> ToolbarConfig {
        self.wrap = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> ToolbarConfig {
        self.custom_variant = Some(value);
        self
    }
}

/// Horizontal/vertical toolbar surface bar.
pub struct Toolbar {
    id: ElementId,
    theme: Option<Theme>,
    orientation: Orientation,
    density: ToolbarDensity,
    wrap: bool,
    entries: Vec<ToolbarEntry>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Toolbar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Toolbar")
            .field("orientation", &self.orientation)
            .field("density", &self.density)
            .field("entries", &self.entries.len())
            .finish_non_exhaustive()
    }
}

impl Toolbar {
    /// New horizontal toolbar. The active global/scoped config is
    /// applied over the built-in defaults, so explicit
    /// `.config(..)`/builders still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Toolbar {
        (Toolbar {
            id: id.into(),
            theme: None,
            orientation: Orientation::Horizontal,
            density: ToolbarDensity::Comfortable,
            wrap: false,
            entries: Vec::new(),
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Toolbar,
            ),
        })
        .config((*crate::config::current().toolbar).clone())
    }

    /// Apply a reusable [`ToolbarConfig`]: only set fields apply.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // builder consumes config by value by design
    pub fn config(mut self, config: ToolbarConfig) -> Toolbar {
        if let Some(v) = config.orientation {
            self.orientation = v;
        }
        if let Some(v) = config.density {
            self.density = v;
        }
        if let Some(v) = config.wrap {
            self.wrap = v;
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
    pub fn theme(mut self, theme: Theme) -> Toolbar {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> Toolbar {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Toolbar {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Toolbar {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Toolbar {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Toolbar {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Bar orientation (horizontal default, or vertical).
    #[must_use]
    pub fn orientation(mut self, orientation: Orientation) -> Toolbar {
        self.orientation = orientation;
        self
    }

    /// Density variant.
    #[must_use]
    pub fn density(mut self, density: ToolbarDensity) -> Toolbar {
        self.density = density;
        self
    }

    /// Wrap children onto additional lines (horizontal bars).
    #[must_use]
    pub fn wrap(mut self, wrap: bool) -> Toolbar {
        self.wrap = wrap;
        self
    }

    /// Append a single element.
    #[must_use]
    pub fn child(mut self, element: impl IntoElement) -> Toolbar {
        self.entries
            .push(ToolbarEntry::Element(element.into_any_element()));
        self
    }

    /// Append a [`ToolbarGroup`].
    #[must_use]
    pub fn group(mut self, group: ToolbarGroup) -> Toolbar {
        self.entries.push(ToolbarEntry::Group(group.children));
        self
    }

    /// Append a separator matching the bar orientation.
    #[must_use]
    pub fn separator(mut self) -> Toolbar {
        self.entries.push(ToolbarEntry::Separator);
        self
    }

    /// Append a flexible spacer (pushes later entries to the far end).
    #[must_use]
    pub fn spacer(mut self) -> Toolbar {
        self.entries.push(ToolbarEntry::Spacer);
        self
    }
}

impl IntoElement for Toolbar {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let _ = self.id.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let vertical = self.orientation == Orientation::Vertical;
        let (pad, gap, inner_gap) = match self.density {
            ToolbarDensity::Comfortable => (2.0f32, 2.0f32, 1.0f32),
            ToolbarDensity::Compact => (1.0f32, 1.0f32, 0.5f32),
        };
        let mut root = div()
            .flex()
            .items_center()
            .gap(tokens.spacing(gap))
            .p(tokens.spacing(pad))
            .bg(colors.get(SemanticColor::Surface))
            .border_color(colors.get(SemanticColor::Border));
        root = if vertical {
            root.flex_col().border_r_1()
        } else {
            root.flex_row().border_b_1()
        };
        if self.wrap && !vertical {
            root = root.flex_wrap();
        }
        let divider = colors.get(SemanticColor::Divider);
        for entry in self.entries {
            root = match entry {
                ToolbarEntry::Element(element) => root.child(element),
                ToolbarEntry::Group(children) => {
                    let mut group_div = div().flex().items_center().gap(tokens.spacing(inner_gap));
                    group_div = if vertical {
                        group_div.flex_col()
                    } else {
                        group_div.flex_row()
                    };
                    for child in children {
                        group_div = group_div.child(child);
                    }
                    root.child(group_div)
                }
                ToolbarEntry::Separator => {
                    if vertical {
                        root.child(div().w_full().h(px(1.0)).bg(divider))
                    } else {
                        root.child(div().h_full().w(px(1.0)).bg(divider))
                    }
                }
                ToolbarEntry::Spacer => root.child(div().flex_1()),
            };
        }
        let a11y_info = self.accessibility.clone();
        let styled = self.styles.apply_all(root, &theme, false);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, None)
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for ToolbarConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}
