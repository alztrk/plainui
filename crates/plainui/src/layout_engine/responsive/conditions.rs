//! conditions (split from `responsive.rs`; see the parent module docs).

use crate::style::Style;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, Bounds, Element, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Refineable, Size,
    StatefulInteractiveElement, Style as GpuiStyle, Window,
};
use std::cell::RefCell;
use std::collections::HashMap;

use super::observed::*;
use super::registry::*;
use super::scope_peer::*;
use super::wrapper::*;
use super::*;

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
