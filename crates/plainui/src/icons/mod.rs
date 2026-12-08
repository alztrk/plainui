//! Icon engine: a small original stroke-icon set rendered through
//! GPUI's SVG/asset pipeline.
//!
//! Icons are named kinds ([`Icon`]'s associated consts like
//! `Icon::Search`) backed by hand-authored original SVG path data
//! served by [`PlainUiAssets`] (an `AssetSource`). Wire it at app
//! startup:
//!
//! ```text
//! let app = gpui::Application::new().with_assets(plainui::icons::PlainUiAssets::new());
//! ```
//!
//! Users can also serve their own SVGs from their own asset source
//! and reference them with [`Icon::custom`]. No icon fonts, no
//! rasterization, no parsing at render time beyond GPUI's own SVG
//! pipeline (GPUI caches rasterized SVGs internally).

use crate::style::StyleColor;
use crate::theme::resolve_theme;
use gpui::{AnyElement, AssetSource, IntoElement, Pixels, Styled, px};
use std::borrow::Cow;

mod assets;
mod core;
mod element;
mod lookup;
mod packs;
mod semantic;
mod wrappers;
pub use assets::{CombinedAssets, PlainUiAssets};
pub use core::{IconConfig, IconKind, IconPack, IconPackMeta, PackIcon};
pub use element::Icon;
pub use lookup::{pack_icon_names, pack_lookup, parse_icon_reference, semantic_icon_source};
#[cfg(feature = "bootstrap")]
pub use packs::bootstrap;
#[cfg(feature = "fluent")]
pub use packs::fluent;
#[cfg(feature = "heroicons")]
pub use packs::heroicons;
#[cfg(feature = "iconoir")]
pub use packs::iconoir;
#[cfg(feature = "lucide")]
pub use packs::lucide;
#[cfg(feature = "material")]
pub use packs::material;
#[cfg(feature = "phosphor")]
pub use packs::phosphor;
#[cfg(feature = "radix")]
pub use packs::radix;
#[cfg(feature = "tabler")]
pub use packs::tabler;
pub use semantic::{IconSource, SemanticIcon, supports_stroke};
pub use wrappers::{FluentIcon, HeroIcon, MaterialIcon, PhosphorIcon};
