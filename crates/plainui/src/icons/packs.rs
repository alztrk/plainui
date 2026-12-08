//! packs (split from `mod.rs`; see the parent module docs).

use crate::style::StyleColor;
use crate::theme::resolve_theme;
use gpui::{AnyElement, AssetSource, IntoElement, Pixels, Styled, px};
use std::borrow::Cow;

use super::assets::*;
use super::core::*;
use super::element::*;
use super::lookup::*;
use super::semantic::*;
use super::wrappers::*;
use super::*;

/// Built-in icon packs (generated indexes + assets; each behind
/// its Cargo feature — see `ICONS.md`).
#[cfg(feature = "lucide")]
pub mod lucide {
    #![allow(non_upper_case_globals, missing_docs)]
    include!("../icon_packs/lucide.rs");
}

/// Tabler Icons pack (MIT).
#[cfg(feature = "tabler")]
pub mod tabler {
    #![allow(non_upper_case_globals, missing_docs)]
    include!("../icon_packs/tabler.rs");
}

/// Phosphor Icons pack (MIT).
#[cfg(feature = "phosphor")]
pub mod phosphor {
    #![allow(non_upper_case_globals, missing_docs)]
    include!("../icon_packs/phosphor.rs");
}

/// Microsoft Fluent UI System Icons pack (MIT).
#[cfg(feature = "fluent")]
pub mod fluent {
    #![allow(non_upper_case_globals, missing_docs)]
    include!("../icon_packs/fluent.rs");
}

/// Heroicons pack (MIT).
#[cfg(feature = "heroicons")]
pub mod heroicons {
    #![allow(non_upper_case_globals, missing_docs)]
    include!("../icon_packs/heroicons.rs");
}

/// Google Material Symbols pack (Apache-2.0).
#[cfg(feature = "material")]
pub mod material {
    #![allow(non_upper_case_globals, missing_docs)]
    include!("../icon_packs/material.rs");
}

/// Iconoir pack (MIT).
#[cfg(feature = "iconoir")]
pub mod iconoir {
    #![allow(non_upper_case_globals, missing_docs)]
    include!("../icon_packs/iconoir.rs");
}

/// Bootstrap Icons pack (MIT).
#[cfg(feature = "bootstrap")]
pub mod bootstrap {
    #![allow(non_upper_case_globals, missing_docs)]
    include!("../icon_packs/bootstrap.rs");
}

/// Radix Icons pack (MIT).
#[cfg(feature = "radix")]
pub mod radix {
    #![allow(non_upper_case_globals, missing_docs)]
    include!("../icon_packs/radix.rs");
}
