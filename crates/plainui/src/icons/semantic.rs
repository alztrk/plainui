//! semantic (split from `mod.rs`; see the parent module docs).

use crate::style::StyleColor;
use crate::theme::resolve_theme;
use gpui::{AnyElement, AssetSource, IntoElement, Pixels, Styled, px};
use std::borrow::Cow;

use super::assets::*;
use super::core::*;
use super::element::*;
use super::lookup::*;
use super::packs::*;
use super::wrappers::*;
use super::*;

/// Whether `(pack, style)` artwork is stroke-based (stroke-width
/// overrides apply) vs fill-based.
#[must_use]
pub fn supports_stroke(pack: IconPack, style: &str) -> bool {
    match pack {
        IconPack::Core | IconPack::Lucide | IconPack::Tabler => pack_stroke_by_name(pack, style),
        IconPack::Phosphor => !matches!(style, "fill" | "duotone"),
        IconPack::Heroicons => matches!(style, "outline"),
        IconPack::Iconoir => matches!(style, "regular"),
        IconPack::Fluent | IconPack::Material | IconPack::Bootstrap | IconPack::Radix => false,
    }
}

pub(super) fn pack_stroke_by_name(pack: IconPack, style: &str) -> bool {
    match pack {
        // Tabler `filled` is fill-based; outline is stroke-based.
        IconPack::Tabler => !matches!(style, "filled"),
        _ => true,
    }
}

/// Semantic icon roles resolved through the active pack mapping
/// (see `Icon::semantic`). Explicit typed icons always win.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SemanticIcon {
    /// Search.
    Search,
    /// Close/dismiss (X).
    Close,
    /// Confirm/check.
    Check,
    /// Chevron down.
    ChevronDown,
    /// Chevron up.
    ChevronUp,
    /// Chevron left.
    ChevronLeft,
    /// Chevron right.
    ChevronRight,
    /// Arrow left.
    ArrowLeft,
    /// Arrow right.
    ArrowRight,
    /// Add (plus).
    Add,
    /// Remove (minus).
    Remove,
    /// Settings (gear).
    Settings,
    /// Menu (hamburger).
    Menu,
    /// Warning.
    Warning,
    /// Error.
    Error,
    /// Information.
    Info,
    /// Success.
    Success,
    /// Loading in progress.
    Loading,
    /// Expand affordance.
    Expand,
    /// Collapse affordance.
    Collapse,
    /// More (horizontal ellipsis).
    MoreHorizontal,
    /// More (vertical ellipsis).
    MoreVertical,
    /// Calendar.
    Calendar,
    /// Show (eye).
    Eye,
    /// Hide (eye-off).
    EyeOff,
    /// Copy.
    Copy,
    /// Edit (pencil).
    Edit,
    /// Delete (trash).
    Delete,
}

impl SemanticIcon {
    /// All semantic roles.
    pub const ALL: [SemanticIcon; 28] = [
        SemanticIcon::Search,
        SemanticIcon::Close,
        SemanticIcon::Check,
        SemanticIcon::ChevronDown,
        SemanticIcon::ChevronUp,
        SemanticIcon::ChevronLeft,
        SemanticIcon::ChevronRight,
        SemanticIcon::ArrowLeft,
        SemanticIcon::ArrowRight,
        SemanticIcon::Add,
        SemanticIcon::Remove,
        SemanticIcon::Settings,
        SemanticIcon::Menu,
        SemanticIcon::Warning,
        SemanticIcon::Error,
        SemanticIcon::Info,
        SemanticIcon::Success,
        SemanticIcon::Loading,
        SemanticIcon::Expand,
        SemanticIcon::Collapse,
        SemanticIcon::MoreHorizontal,
        SemanticIcon::MoreVertical,
        SemanticIcon::Calendar,
        SemanticIcon::Eye,
        SemanticIcon::EyeOff,
        SemanticIcon::Copy,
        SemanticIcon::Edit,
        SemanticIcon::Delete,
    ];

    /// Machine name (TOML `[icons.semantic]` keys).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            SemanticIcon::Search => "search",
            SemanticIcon::Close => "close",
            SemanticIcon::Check => "check",
            SemanticIcon::ChevronDown => "chevron-down",
            SemanticIcon::ChevronUp => "chevron-up",
            SemanticIcon::ChevronLeft => "chevron-left",
            SemanticIcon::ChevronRight => "chevron-right",
            SemanticIcon::ArrowLeft => "arrow-left",
            SemanticIcon::ArrowRight => "arrow-right",
            SemanticIcon::Add => "add",
            SemanticIcon::Remove => "remove",
            SemanticIcon::Settings => "settings",
            SemanticIcon::Menu => "menu",
            SemanticIcon::Warning => "warning",
            SemanticIcon::Error => "error",
            SemanticIcon::Info => "info",
            SemanticIcon::Success => "success",
            SemanticIcon::Loading => "loading",
            SemanticIcon::Expand => "expand",
            SemanticIcon::Collapse => "collapse",
            SemanticIcon::MoreHorizontal => "more-horizontal",
            SemanticIcon::MoreVertical => "more-vertical",
            SemanticIcon::Calendar => "calendar",
            SemanticIcon::Eye => "eye",
            SemanticIcon::EyeOff => "eye-off",
            SemanticIcon::Copy => "copy",
            SemanticIcon::Edit => "edit",
            SemanticIcon::Delete => "delete",
        }
    }

    /// Parse by machine name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<SemanticIcon> {
        SemanticIcon::ALL
            .iter()
            .find(|role| role.name() == name.trim().to_lowercase().as_str())
            .copied()
    }

    /// Core-set fallback kind, when one exists.
    pub const fn core_kind(self) -> Option<IconKind> {
        Some(match self {
            SemanticIcon::Search => IconKind::Search,
            SemanticIcon::Close => IconKind::X,
            SemanticIcon::Check | SemanticIcon::Success => IconKind::Check,
            SemanticIcon::ChevronDown | SemanticIcon::Expand => IconKind::ChevronDown,
            SemanticIcon::ChevronUp | SemanticIcon::Collapse => IconKind::ChevronUp,
            SemanticIcon::ChevronLeft => IconKind::ChevronLeft,
            SemanticIcon::ChevronRight => IconKind::ChevronRight,
            SemanticIcon::ArrowLeft => IconKind::ArrowLeft,
            SemanticIcon::ArrowRight => IconKind::ArrowRight,
            SemanticIcon::Add => IconKind::Plus,
            SemanticIcon::Remove => IconKind::Minus,
            SemanticIcon::Settings => IconKind::Settings,
            SemanticIcon::Menu => IconKind::Menu,
            SemanticIcon::Warning | SemanticIcon::Error => IconKind::AlertTriangle,
            SemanticIcon::Info => IconKind::Info,
            SemanticIcon::Loading => IconKind::Clock,
            SemanticIcon::MoreHorizontal => IconKind::MoreHorizontal,
            SemanticIcon::MoreVertical => IconKind::Menu,
            SemanticIcon::Calendar => IconKind::Calendar,
            SemanticIcon::Eye | SemanticIcon::EyeOff => IconKind::Eye,
            SemanticIcon::Copy => IconKind::Copy,
            SemanticIcon::Edit => IconKind::Edit,
            SemanticIcon::Delete => IconKind::Trash,
        })
    }
}

/// Unified icon source: core kinds, pack icons, custom asset
/// paths, embedded SVG strings, and semantic roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconSource {
    /// Built-in core kind.
    Core(IconKind),
    /// Typed pack icon.
    Pack(PackIcon),
    /// User asset path served by the app's asset source.
    Custom(&'static str),
    /// Compile-time embedded SVG text (see `svg!`).
    Embedded(&'static str),
    /// Semantic role resolved through the active pack mapping.
    Semantic(SemanticIcon),
}

impl IconSource {
    /// Whether this source honours stroke-width overrides.
    #[must_use]
    pub fn supports_stroke(self) -> bool {
        match self {
            IconSource::Core(_) => true,
            IconSource::Pack(icon) => icon.supports_stroke(),
            IconSource::Custom(_) | IconSource::Embedded(_) => false,
            IconSource::Semantic(_) => true,
        }
    }
}

impl From<IconKind> for IconSource {
    fn from(kind: IconKind) -> IconSource {
        IconSource::Core(kind)
    }
}

impl From<PackIcon> for IconSource {
    fn from(icon: PackIcon) -> IconSource {
        IconSource::Pack(icon)
    }
}

impl From<PackIcon> for IconConfig {
    fn from(_icon: PackIcon) -> IconConfig {
        IconConfig::new()
    }
}
