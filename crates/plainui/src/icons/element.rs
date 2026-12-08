//! element (split from `mod.rs`; see the parent module docs).

use crate::style::StyleColor;
use crate::theme::resolve_theme;
use gpui::{AnyElement, AssetSource, IntoElement, Pixels, Styled, px};
use std::borrow::Cow;

use super::assets::*;
use super::core::*;
use super::lookup::*;
use super::packs::*;
use super::semantic::*;
use super::wrappers::*;
use super::*;

/// An icon element: a source plus reusable presentation config.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    pub(super) source: IconSource,
    pub(super) config: IconConfig,
}

impl Icon {
    /// Icon of the given core kind.
    #[must_use]
    pub const fn new(kind: IconKind) -> Icon {
        Icon {
            source: IconSource::Core(kind),
            config: IconConfig::new(),
        }
    }

    /// Icon from any unified source (pack/custom/embedded/semantic).
    #[must_use]
    pub const fn from_source(source: IconSource) -> Icon {
        Icon {
            source,
            config: IconConfig::new(),
        }
    }

    /// Semantic icon resolved through the active pack mapping
    /// (explicit typed icons are never remapped).
    #[must_use]
    pub const fn semantic(role: SemanticIcon) -> Icon {
        Icon::from_source(IconSource::Semantic(role))
    }

    /// Custom icon from an asset path served by the app's asset source.
    #[must_use]
    pub const fn custom(path: &'static str) -> Icon {
        Icon::from_source(IconSource::Custom(path))
    }

    /// Apply a reusable icon configuration.
    #[must_use]
    pub const fn config(mut self, config: IconConfig) -> Icon {
        self.config = config;
        self
    }

    /// Size in logical px.
    #[must_use]
    pub const fn size(mut self, value: f32) -> Icon {
        self.config.size = Some(value);
        self
    }

    /// Size in pixels.
    #[must_use]
    pub fn size_px(mut self, value: Pixels) -> Icon {
        self.config.size = Some(f32::from(value));
        self
    }

    /// Colour reference.
    #[must_use]
    pub const fn color(mut self, color: StyleColor) -> Icon {
        self.config.color = Some(color);
        self
    }

    /// Semantic colour by role.
    #[must_use]
    pub const fn semantic_color(mut self, role: crate::semantic::SemanticColor) -> Icon {
        self.config.color = Some(StyleColor::Semantic(role));
        self
    }

    /// Opacity multiplier.
    #[must_use]
    pub const fn opacity(mut self, value: f32) -> Icon {
        self.config.opacity = Some(value);
        self
    }

    /// Stroke-width override (stroke-based sources only; ignored
    /// where the artwork is fill-based).
    #[must_use]
    pub const fn stroke_width(mut self, value: f32) -> Icon {
        self.config.stroke_width = Some(value);
        self
    }

    /// Rotation in degrees.
    #[must_use]
    pub const fn rotation(mut self, degrees: f32) -> Icon {
        self.config.rotation_degrees = Some(degrees);
        self
    }

    /// Mirror horizontally.
    #[must_use]
    pub const fn flip_horizontal(mut self) -> Icon {
        self.config.flip_horizontal = true;
        self
    }

    /// The icon's source.
    #[must_use]
    pub const fn source(self) -> IconSource {
        self.source
    }

    /// The core kind, when this is a core icon.
    #[must_use]
    pub const fn kind(self) -> Option<IconKind> {
        match self.source {
            IconSource::Core(kind) => Some(kind),
            _ => None,
        }
    }
}

impl From<IconKind> for Icon {
    fn from(kind: IconKind) -> Icon {
        Icon::new(kind)
    }
}

impl From<PackIcon> for Icon {
    fn from(icon: PackIcon) -> Icon {
        Icon::from_source(IconSource::Pack(icon))
    }
}

impl From<PhosphorIcon> for Icon {
    fn from(icon: PhosphorIcon) -> Icon {
        Icon::from_source(IconSource::Pack(icon.0))
    }
}

impl From<HeroIcon> for Icon {
    fn from(icon: HeroIcon) -> Icon {
        Icon::from_source(IconSource::Pack(icon.0))
    }
}

impl From<MaterialIcon> for Icon {
    fn from(icon: MaterialIcon) -> Icon {
        Icon::from_source(IconSource::Pack(icon.0))
    }
}

impl From<FluentIcon> for Icon {
    fn from(icon: FluentIcon) -> Icon {
        Icon::from_source(IconSource::Pack(icon.0))
    }
}

impl From<IconSource> for Icon {
    fn from(source: IconSource) -> Icon {
        Icon::from_source(source)
    }
}

#[allow(non_upper_case_globals)] // `Icon::Search`-style associated consts are the public API
impl Icon {
    /// Built-in search icon.
    pub const Search: Icon = Icon::new(IconKind::Search);
    /// Built-in save icon.
    pub const Save: Icon = Icon::new(IconKind::Save);
    /// Built-in settings icon.
    pub const Settings: Icon = Icon::new(IconKind::Settings);
    /// Built-in chevrondown icon.
    pub const ChevronDown: Icon = Icon::new(IconKind::ChevronDown);
    /// Built-in chevronup icon.
    pub const ChevronUp: Icon = Icon::new(IconKind::ChevronUp);
    /// Built-in chevronleft icon.
    pub const ChevronLeft: Icon = Icon::new(IconKind::ChevronLeft);
    /// Built-in chevronright icon.
    pub const ChevronRight: Icon = Icon::new(IconKind::ChevronRight);
    /// Built-in check icon.
    pub const Check: Icon = Icon::new(IconKind::Check);
    /// Built-in x icon.
    pub const X: Icon = Icon::new(IconKind::X);
    /// Built-in plus icon.
    pub const Plus: Icon = Icon::new(IconKind::Plus);
    /// Built-in minus icon.
    pub const Minus: Icon = Icon::new(IconKind::Minus);
    /// Built-in home icon.
    pub const Home: Icon = Icon::new(IconKind::Home);
    /// Built-in user icon.
    pub const User: Icon = Icon::new(IconKind::User);
    /// Built-in bell icon.
    pub const Bell: Icon = Icon::new(IconKind::Bell);
    /// Built-in trash icon.
    pub const Trash: Icon = Icon::new(IconKind::Trash);
    /// Built-in edit icon.
    pub const Edit: Icon = Icon::new(IconKind::Edit);
    /// Built-in download icon.
    pub const Download: Icon = Icon::new(IconKind::Download);
    /// Built-in upload icon.
    pub const Upload: Icon = Icon::new(IconKind::Upload);
    /// Built-in arrowright icon.
    pub const ArrowRight: Icon = Icon::new(IconKind::ArrowRight);
    /// Built-in arrowleft icon.
    pub const ArrowLeft: Icon = Icon::new(IconKind::ArrowLeft);
    /// Built-in star icon.
    pub const Star: Icon = Icon::new(IconKind::Star);
    /// Built-in heart icon.
    pub const Heart: Icon = Icon::new(IconKind::Heart);
    /// Built-in folder icon.
    pub const Folder: Icon = Icon::new(IconKind::Folder);
    /// Built-in file icon.
    pub const File: Icon = Icon::new(IconKind::File);
    /// Built-in image icon.
    pub const Image: Icon = Icon::new(IconKind::Image);
    /// Built-in menu icon.
    pub const Menu: Icon = Icon::new(IconKind::Menu);
    /// Built-in morehorizontal icon.
    pub const MoreHorizontal: Icon = Icon::new(IconKind::MoreHorizontal);
    /// Built-in info icon.
    pub const Info: Icon = Icon::new(IconKind::Info);
    /// Built-in alerttriangle icon.
    pub const AlertTriangle: Icon = Icon::new(IconKind::AlertTriangle);
    /// Built-in clock icon.
    pub const Clock: Icon = Icon::new(IconKind::Clock);
    /// Built-in globe icon.
    pub const Globe: Icon = Icon::new(IconKind::Globe);
    /// Built-in lock icon.
    pub const Lock: Icon = Icon::new(IconKind::Lock);
    /// Built-in eye icon.
    pub const Eye: Icon = Icon::new(IconKind::Eye);
    /// Built-in copy icon.
    pub const Copy: Icon = Icon::new(IconKind::Copy);
    /// Built-in externallink icon.
    pub const ExternalLink: Icon = Icon::new(IconKind::ExternalLink);
    /// Built-in mail icon.
    pub const Mail: Icon = Icon::new(IconKind::Mail);
    /// Built-in calendar icon.
    pub const Calendar: Icon = Icon::new(IconKind::Calendar);
    /// Built-in filter icon.
    pub const Filter: Icon = Icon::new(IconKind::Filter);
}

impl IntoElement for PackIcon {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        Icon::from_source(IconSource::Pack(self)).into_element()
    }
}

impl IntoElement for PhosphorIcon {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        Icon::from_source(IconSource::Pack(self.0)).into_element()
    }
}

impl IntoElement for HeroIcon {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        Icon::from_source(IconSource::Pack(self.0)).into_element()
    }
}

impl IntoElement for MaterialIcon {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        Icon::from_source(IconSource::Pack(self.0)).into_element()
    }
}

impl IntoElement for FluentIcon {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        Icon::from_source(IconSource::Pack(self.0)).into_element()
    }
}
