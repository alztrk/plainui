//! wrappers (split from `mod.rs`; see the parent module docs).

use crate::style::StyleColor;
use crate::theme::resolve_theme;
use gpui::{AnyElement, AssetSource, IntoElement, Pixels, Styled, px};
use std::borrow::Cow;

use super::assets::*;
use super::core::*;
use super::element::*;
use super::lookup::*;
use super::packs::*;
use super::semantic::*;
use super::*;

/// Phosphor icon with pack-specific style selectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PhosphorIcon(pub PackIcon);

impl PhosphorIcon {
    /// Thin weight.
    #[must_use]
    pub const fn thin(self) -> PackIcon {
        self.0.with_style("thin")
    }
    /// Light weight.
    #[must_use]
    pub const fn light(self) -> PackIcon {
        self.0.with_style("light")
    }
    /// Regular weight (default).
    #[must_use]
    pub const fn regular(self) -> PackIcon {
        self.0.with_style("regular")
    }
    /// Bold weight.
    #[must_use]
    pub const fn bold(self) -> PackIcon {
        self.0.with_style("bold")
    }
    /// Filled style.
    #[must_use]
    pub const fn fill(self) -> PackIcon {
        self.0.with_style("fill")
    }
    /// Duotone style.
    #[must_use]
    pub const fn duotone(self) -> PackIcon {
        self.0.with_style("duotone")
    }
}

impl From<PhosphorIcon> for PackIcon {
    fn from(icon: PhosphorIcon) -> PackIcon {
        icon.0
    }
}

impl From<PhosphorIcon> for IconSource {
    fn from(icon: PhosphorIcon) -> IconSource {
        IconSource::Pack(icon.0)
    }
}

impl From<PhosphorIcon> for IconConfig {
    fn from(_icon: PhosphorIcon) -> IconConfig {
        IconConfig::new()
    }
}

/// Heroicons icon with pack-specific style selectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HeroIcon(pub PackIcon);

impl HeroIcon {
    /// 24px outline style.
    #[must_use]
    pub const fn outline(self) -> PackIcon {
        self.0.with_style("outline")
    }
    /// 24px solid style.
    #[must_use]
    pub const fn solid(self) -> PackIcon {
        self.0.with_style("solid")
    }
    /// 20px solid style.
    #[must_use]
    pub const fn solid_20(self) -> PackIcon {
        self.0.with_style("solid-20")
    }
}

impl From<HeroIcon> for PackIcon {
    fn from(icon: HeroIcon) -> PackIcon {
        icon.0
    }
}

impl From<HeroIcon> for IconSource {
    fn from(icon: HeroIcon) -> IconSource {
        IconSource::Pack(icon.0)
    }
}

impl From<HeroIcon> for IconConfig {
    fn from(_icon: HeroIcon) -> IconConfig {
        IconConfig::new()
    }
}

/// Material Symbols icon with pack-specific style selectors.
/// Variable-font axes (weight/grade/fill/optical size) are NOT
/// static SVG styles and are not represented here.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MaterialIcon(pub PackIcon);

impl MaterialIcon {
    /// Outlined style.
    #[must_use]
    pub const fn outlined(self) -> PackIcon {
        self.0.with_style("outlined")
    }
    /// Rounded style.
    #[must_use]
    pub const fn rounded(self) -> PackIcon {
        self.0.with_style("rounded")
    }
    /// Sharp style.
    #[must_use]
    pub const fn sharp(self) -> PackIcon {
        self.0.with_style("sharp")
    }
}

impl From<MaterialIcon> for PackIcon {
    fn from(icon: MaterialIcon) -> PackIcon {
        icon.0
    }
}

impl From<MaterialIcon> for IconSource {
    fn from(icon: MaterialIcon) -> IconSource {
        IconSource::Pack(icon.0)
    }
}

impl From<MaterialIcon> for IconConfig {
    fn from(_icon: MaterialIcon) -> IconConfig {
        IconConfig::new()
    }
}

/// Fluent UI icon with pack-specific style selectors.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FluentIcon(pub PackIcon);

impl FluentIcon {
    /// Regular style.
    #[must_use]
    pub const fn regular(self) -> PackIcon {
        self.0.with_style("regular")
    }
    /// Filled style.
    #[must_use]
    pub const fn filled(self) -> PackIcon {
        self.0.with_style("filled")
    }
}

impl From<FluentIcon> for PackIcon {
    fn from(icon: FluentIcon) -> PackIcon {
        icon.0
    }
}

impl From<FluentIcon> for IconSource {
    fn from(icon: FluentIcon) -> IconSource {
        IconSource::Pack(icon.0)
    }
}

impl From<FluentIcon> for IconConfig {
    fn from(_icon: FluentIcon) -> IconConfig {
        IconConfig::new()
    }
}
