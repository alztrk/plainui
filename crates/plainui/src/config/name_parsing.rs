//! name_parsing (split from `mod.rs`; see the parent module docs).

use crate::components::scrollbar::{
    OverscrollBehavior, ScrollSnapAlign, ScrollbarStyle, ScrollbarVisibility,
};
use crate::components::tooltip::TooltipConfig;
use crate::overlay::OverlayPlacement;
use crate::semantic::SemanticColor;
use crate::style::Style;
use crate::theme::{Theme, ThemeMode};
use crate::tokens::{BorderWidth, Radius};
use gpui::Hsla;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use super::init::*;
use super::merge::*;
use super::presets_core::*;
use super::presets_misc::*;
use super::presets_motion_effects::*;
use super::presets_overlay::*;
use super::scoped::*;
use super::types::*;
use super::*;

/// Parse a colour from `#RRGGBB` / `#RRGGBBAA` (or a semantic role
/// name when `role_names` is set by the schema mapping).
#[cfg(feature = "toml-config")]
pub(crate) fn parse_hex_color(raw: &str) -> Option<Hsla> {
    crate::colors::parse_hex(raw).map(Into::into)
}

/// Validate and map a placement name (`auto`, `top-start`, …).
#[cfg(feature = "toml-config")]
pub(crate) fn parse_placement_name(raw: &str) -> Option<Option<OverlayPlacement>> {
    let normalized = raw.trim().to_lowercase().replace('_', "-");
    if normalized == "auto" {
        return Some(None);
    }
    let placement = match normalized.as_str() {
        "top" => OverlayPlacement::Top,
        "top-start" => OverlayPlacement::TopStart,
        "top-end" => OverlayPlacement::TopEnd,
        "bottom" => OverlayPlacement::Bottom,
        "bottom-start" => OverlayPlacement::BottomStart,
        "bottom-end" => OverlayPlacement::BottomEnd,
        "left" => OverlayPlacement::Left,
        "left-start" => OverlayPlacement::LeftStart,
        "left-end" => OverlayPlacement::LeftEnd,
        "right" => OverlayPlacement::Right,
        "right-start" => OverlayPlacement::RightStart,
        "right-end" => OverlayPlacement::RightEnd,
        _ => return None,
    };
    Some(Some(placement))
}

/// Radius token by config name.
#[cfg(feature = "toml-config")]
pub(crate) fn radius_from_name(raw: &str) -> Option<Radius> {
    Some(match raw.trim().to_lowercase().as_str() {
        "none" => Radius::None,
        "xs" => Radius::Xs,
        "sm" => Radius::Sm,
        "md" => Radius::Md,
        "lg" => Radius::Lg,
        "xl" => Radius::Xl,
        "2xl" => Radius::TwoXl,
        "full" => Radius::Full,
        _ => return None,
    })
}

/// Border width token by config name.
#[cfg(feature = "toml-config")]
pub(crate) fn border_from_name(raw: &str) -> Option<BorderWidth> {
    Some(match raw.trim().to_lowercase().as_str() {
        "none" => BorderWidth::None,
        "hairline" => BorderWidth::Hairline,
        "thin" => BorderWidth::Thin,
        "medium" => BorderWidth::Medium,
        "thick" => BorderWidth::Thick,
        _ => return None,
    })
}

/// Shadow level by config name.
#[cfg(feature = "toml-config")]
pub(crate) fn shadow_from_name(raw: &str) -> Option<crate::tokens::ShadowLevel> {
    use crate::tokens::ShadowLevel;
    Some(match raw.trim().to_lowercase().as_str() {
        "none" => ShadowLevel::None,
        "xs" => ShadowLevel::Xs,
        "sm" => ShadowLevel::Sm,
        "md" => ShadowLevel::Md,
        "lg" => ShadowLevel::Lg,
        "xl" => ShadowLevel::Xl,
        "2xl" => ShadowLevel::TwoXl,
        _ => return None,
    })
}
