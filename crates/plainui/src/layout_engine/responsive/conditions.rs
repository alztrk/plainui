//! conditions (split from `responsive.rs`; see the parent module docs).

use crate::style::StyleDirection;
use crate::text_engine::{
    ParagraphDirection, TextDirection, first_strong_direction, resolve_paragraph_direction,
};
use gpui::{Pixels, Size};

/// Orientation condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResponsiveOrientation {
    /// Height >= width.
    Portrait,
    /// Width > height.
    Landscape,
}

/// A composable viewport condition (all set fields must match).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResponsiveCondition {
    /// Minimum viewport width (logical px, inclusive).
    pub min_width: Option<f32>,
    /// Maximum viewport width (logical px, inclusive).
    pub max_width: Option<f32>,
    /// Minimum viewport height (logical px, inclusive).
    pub min_height: Option<f32>,
    /// Maximum viewport height (logical px, inclusive).
    pub max_height: Option<f32>,
    /// Orientation requirement.
    pub orientation: Option<ResponsiveOrientation>,
    /// Minimum scale factor.
    pub min_scale: Option<f32>,
    /// Maximum scale factor.
    pub max_scale: Option<f32>,
}

impl ResponsiveCondition {
    /// Empty condition (matches everything).
    #[must_use]
    pub const fn new() -> ResponsiveCondition {
        ResponsiveCondition {
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            orientation: None,
            min_scale: None,
            max_scale: None,
        }
    }

    /// Minimum width (logical px).
    #[must_use]
    pub const fn min_width(mut self, value: f32) -> ResponsiveCondition {
        self.min_width = Some(value);
        self
    }

    /// Maximum width (logical px).
    #[must_use]
    pub const fn max_width(mut self, value: f32) -> ResponsiveCondition {
        self.max_width = Some(value);
        self
    }

    /// Width range (inclusive both ends).
    #[must_use]
    pub const fn width_range(mut self, min: f32, max: f32) -> ResponsiveCondition {
        self.min_width = Some(min);
        self.max_width = Some(max);
        self
    }

    /// Minimum height (logical px).
    #[must_use]
    pub const fn min_height(mut self, value: f32) -> ResponsiveCondition {
        self.min_height = Some(value);
        self
    }

    /// Maximum height (logical px).
    #[must_use]
    pub const fn max_height(mut self, value: f32) -> ResponsiveCondition {
        self.max_height = Some(value);
        self
    }

    /// Height range (inclusive both ends).
    #[must_use]
    pub const fn height_range(mut self, min: f32, max: f32) -> ResponsiveCondition {
        self.min_height = Some(min);
        self.max_height = Some(max);
        self
    }

    /// Portrait orientation.
    #[must_use]
    pub const fn portrait(mut self) -> ResponsiveCondition {
        self.orientation = Some(ResponsiveOrientation::Portrait);
        self
    }

    /// Landscape orientation.
    #[must_use]
    pub const fn landscape(mut self) -> ResponsiveCondition {
        self.orientation = Some(ResponsiveOrientation::Landscape);
        self
    }

    /// Minimum scale factor.
    #[must_use]
    pub const fn min_scale(mut self, value: f32) -> ResponsiveCondition {
        self.min_scale = Some(value);
        self
    }

    /// Maximum scale factor.
    #[must_use]
    pub const fn max_scale(mut self, value: f32) -> ResponsiveCondition {
        self.max_scale = Some(value);
        self
    }

    /// Whether the condition matches the given viewport/scale.
    #[must_use]
    pub fn matches(self, viewport: Size<Pixels>, scale: f32) -> bool {
        let w = f32::from(viewport.width);
        let h = f32::from(viewport.height);
        if self.min_width.is_some_and(|min| w < min) {
            return false;
        }
        if self.max_width.is_some_and(|max| w > max) {
            return false;
        }
        if self.min_height.is_some_and(|min| h < min) {
            return false;
        }
        if self.max_height.is_some_and(|max| h > max) {
            return false;
        }
        if self.min_scale.is_some_and(|min| scale < min) {
            return false;
        }
        if self.max_scale.is_some_and(|max| scale > max) {
            return false;
        }
        match self.orientation {
            Some(ResponsiveOrientation::Portrait) => h >= w,
            Some(ResponsiveOrientation::Landscape) => w > h,
            None => true,
        }
    }

    /// Named breakpoint condition: `min-width` at the named
    /// breakpoint from the active config (built-in defaults
    /// sm=640, md=768, lg=1024, xl=1280, 2xl=1536).
    #[must_use]
    pub fn breakpoint(name: &str) -> ResponsiveCondition {
        match crate::config::current().breakpoint_width(name) {
            Some(width) => ResponsiveCondition::new().min_width(width),
            None => ResponsiveCondition::new().min_width(f32::MAX),
        }
    }
}

/// A container-size condition (all set fields must match).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContainerCondition {
    /// Minimum container width (logical px, inclusive).
    pub min_width: Option<f32>,
    /// Maximum container width (logical px, inclusive).
    pub max_width: Option<f32>,
    /// Minimum container height (logical px, inclusive).
    pub min_height: Option<f32>,
    /// Maximum container height (logical px, inclusive).
    pub max_height: Option<f32>,
}

impl ContainerCondition {
    /// Empty condition (matches any measured container).
    #[must_use]
    pub const fn new() -> ContainerCondition {
        ContainerCondition {
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
        }
    }

    /// Minimum width (logical px).
    #[must_use]
    pub const fn min_width(mut self, value: f32) -> ContainerCondition {
        self.min_width = Some(value);
        self
    }

    /// Maximum width (logical px).
    #[must_use]
    pub const fn max_width(mut self, value: f32) -> ContainerCondition {
        self.max_width = Some(value);
        self
    }

    /// Width range (inclusive both ends).
    #[must_use]
    pub const fn width_range(mut self, min: f32, max: f32) -> ContainerCondition {
        self.min_width = Some(min);
        self.max_width = Some(max);
        self
    }

    /// Minimum height (logical px).
    #[must_use]
    pub const fn min_height(mut self, value: f32) -> ContainerCondition {
        self.min_height = Some(value);
        self
    }

    /// Maximum height (logical px).
    #[must_use]
    pub const fn max_height(mut self, value: f32) -> ContainerCondition {
        self.max_height = Some(value);
        self
    }

    /// Height range (inclusive both ends).
    #[must_use]
    pub const fn height_range(mut self, min: f32, max: f32) -> ContainerCondition {
        self.min_height = Some(min);
        self.max_height = Some(max);
        self
    }

    /// Whether the condition matches a measured container size.
    #[must_use]
    pub fn matches(self, size: Size<Pixels>) -> bool {
        let w = f32::from(size.width);
        let h = f32::from(size.height);
        if self.min_width.is_some_and(|min| w < min) {
            return false;
        }
        if self.max_width.is_some_and(|max| w > max) {
            return false;
        }
        if self.min_height.is_some_and(|min| h < min) {
            return false;
        }
        if self.max_height.is_some_and(|max| h > max) {
            return false;
        }
        true
    }
}

/// Resolved inline (layout) direction for components whose
/// visual/keyboard order follows writing direction (tab lists,
/// breadcrumbs, pagination, steppers, navigation menus).
///
/// This is deliberately **not** a second direction system: it is
/// a thin, resolved view over the text engine's
/// [`ParagraphDirection`] / [`TextDirection`] model (and mirrors
/// [`StyleDirection`] for logical-property resolution).
/// Components store the owner's requested
/// `ParagraphDirection` (default `Auto`) and resolve it through
/// this type at render time; all model indices/values stay in
/// logical order regardless of the resolved direction.
///
/// Named `TextLayoutDirection` (not `LayoutDirection`) to avoid
/// colliding with the layout engine's flex-direction type
/// `crate::layout::LayoutDirection` (`Row`/`Column`/…): that type
/// picks a box's main axis, this one only says whether inline
/// progression follows writing direction. The two are independent
/// axes of choice and both may appear in one component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextLayoutDirection {
    /// Left-to-right inline progression (default).
    #[default]
    Ltr,
    /// Right-to-left inline progression.
    Rtl,
}

impl TextLayoutDirection {
    /// Whether this direction lays inline content right-to-left.
    #[must_use]
    pub const fn is_rtl(self) -> bool {
        matches!(self, TextLayoutDirection::Rtl)
    }

    /// From a resolved text-engine direction.
    #[must_use]
    pub const fn from_text_direction(direction: TextDirection) -> TextLayoutDirection {
        match direction {
            TextDirection::Ltr => TextLayoutDirection::Ltr,
            TextDirection::Rtl => TextLayoutDirection::Rtl,
        }
    }

    /// The equivalent resolved text-engine direction.
    #[must_use]
    pub const fn to_text_direction(self) -> TextDirection {
        match self {
            TextLayoutDirection::Ltr => TextDirection::Ltr,
            TextLayoutDirection::Rtl => TextDirection::Rtl,
        }
    }

    /// From a logical-property style direction.
    #[must_use]
    pub const fn from_style_direction(direction: StyleDirection) -> TextLayoutDirection {
        match direction {
            StyleDirection::Ltr => TextLayoutDirection::Ltr,
            StyleDirection::Rtl => TextLayoutDirection::Rtl,
        }
    }

    /// The equivalent logical-property style direction.
    #[must_use]
    pub const fn to_style_direction(self) -> StyleDirection {
        match self {
            TextLayoutDirection::Ltr => StyleDirection::Ltr,
            TextLayoutDirection::Rtl => StyleDirection::Rtl,
        }
    }

    /// Explicit-mode view of a requested mode, ignoring any
    /// sample text: `Auto` resolves to LTR (the UAX #9 P3
    /// default, used when no sample text is available).
    #[must_use]
    pub const fn from_paragraph_direction(mode: ParagraphDirection) -> TextLayoutDirection {
        match mode {
            ParagraphDirection::Rtl => TextLayoutDirection::Rtl,
            ParagraphDirection::Auto | ParagraphDirection::Ltr => TextLayoutDirection::Ltr,
        }
    }

    /// Resolve `mode` against one optional sample text via
    /// [`resolve_paragraph_direction`]: explicit modes win;
    /// `Auto` uses the sample's first strong character, and
    /// `None`/strong-less samples resolve to LTR.
    #[must_use]
    pub fn resolve(mode: ParagraphDirection, sample: Option<&str>) -> TextLayoutDirection {
        match sample {
            Some(text) => {
                TextLayoutDirection::from_text_direction(resolve_paragraph_direction(text, mode))
            }
            None => TextLayoutDirection::from_paragraph_direction(mode),
        }
    }

    /// Resolve `mode` against several sample texts (in logical
    /// order): explicit modes win; under `Auto` the first
    /// sample with a strong character decides (via
    /// [`first_strong_direction`]), defaulting to LTR when none
    /// of the samples has one.
    #[must_use]
    pub fn resolve_for_texts(mode: ParagraphDirection, samples: &[&str]) -> TextLayoutDirection {
        match mode {
            ParagraphDirection::Auto => samples
                .iter()
                .find_map(|text| first_strong_direction(text))
                .map_or(
                    TextLayoutDirection::Ltr,
                    TextLayoutDirection::from_text_direction,
                ),
            explicit => TextLayoutDirection::from_paragraph_direction(explicit),
        }
    }

    /// Whether the visual *Right* arrow/key means "logical
    /// next" under this direction (true under LTR, false under
    /// RTL, where Right means logical previous). Logical
    /// next/previous indices are never changed by direction —
    /// only which physical key maps to them.
    #[must_use]
    pub const fn right_is_next(self) -> bool {
        !self.is_rtl()
    }
}

/// Resolve a requested [`ParagraphDirection`] plus an optional
/// sample text to a concrete [`TextLayoutDirection`]. Free-function
/// form of [`TextLayoutDirection::resolve`] for component builders.
#[must_use]
pub fn resolve_layout_direction(
    mode: ParagraphDirection,
    sample: Option<&str>,
) -> TextLayoutDirection {
    TextLayoutDirection::resolve(mode, sample)
}

/// Resolve a requested [`ParagraphDirection`] against several
/// sample texts (logical order) to a concrete
/// [`TextLayoutDirection`]. Free-function form of
/// [`TextLayoutDirection::resolve_for_texts`].
#[must_use]
pub fn resolve_layout_direction_for_texts(
    mode: ParagraphDirection,
    samples: &[&str],
) -> TextLayoutDirection {
    TextLayoutDirection::resolve_for_texts(mode, samples)
}
