//! lookup (split from `mod.rs`; see the parent module docs).

#[cfg(feature = "bootstrap")]
use super::bootstrap;
#[cfg(feature = "fluent")]
use super::fluent;
#[cfg(feature = "heroicons")]
use super::heroicons;
#[cfg(feature = "iconoir")]
use super::iconoir;
#[cfg(feature = "lucide")]
use super::lucide;
#[cfg(feature = "material")]
use super::material;
#[cfg(feature = "phosphor")]
use super::phosphor;
#[cfg(feature = "radix")]
use super::radix;
#[cfg(feature = "tabler")]
use super::tabler;
use super::core::*;
use super::semantic::*;

/// Resolve a pack icon to its SVG bytes (lazy slice of the
/// pack blob; `None` when the pack feature is off or the icon
/// does not exist in the pinned pack data).
#[must_use]
#[allow(unused_macros, unused_variables)]
pub fn pack_lookup(pack: IconPack, style: &str, name: &str) -> Option<&'static [u8]> {
    macro_rules! lookup {
        ($module:ident) => {{
            let index = $module::INDEX;
            let found = index.binary_search_by(|(key, _, _)| match key.split_once('/') {
                Some((entry_style, entry_name)) => {
                    entry_style.cmp(style).then_with(|| entry_name.cmp(name))
                }
                None => std::cmp::Ordering::Less,
            });
            found.ok().map(|position| {
                let (_, offset, length) = index[position];
                &$module::BLOB[offset as usize..(offset + length) as usize]
            })
        }};
    }
    match pack {
        IconPack::Core => None,
        #[cfg(feature = "lucide")]
        IconPack::Lucide => lookup!(lucide),
        #[cfg(not(feature = "lucide"))]
        IconPack::Lucide => None,
        #[cfg(feature = "tabler")]
        IconPack::Tabler => lookup!(tabler),
        #[cfg(not(feature = "tabler"))]
        IconPack::Tabler => None,
        #[cfg(feature = "phosphor")]
        IconPack::Phosphor => lookup!(phosphor),
        #[cfg(not(feature = "phosphor"))]
        IconPack::Phosphor => None,
        #[cfg(feature = "fluent")]
        IconPack::Fluent => lookup!(fluent),
        #[cfg(not(feature = "fluent"))]
        IconPack::Fluent => None,
        #[cfg(feature = "heroicons")]
        IconPack::Heroicons => lookup!(heroicons),
        #[cfg(not(feature = "heroicons"))]
        IconPack::Heroicons => None,
        #[cfg(feature = "material")]
        IconPack::Material => lookup!(material),
        #[cfg(not(feature = "material"))]
        IconPack::Material => None,
        #[cfg(feature = "iconoir")]
        IconPack::Iconoir => lookup!(iconoir),
        #[cfg(not(feature = "iconoir"))]
        IconPack::Iconoir => None,
        #[cfg(feature = "bootstrap")]
        IconPack::Bootstrap => lookup!(bootstrap),
        #[cfg(not(feature = "bootstrap"))]
        IconPack::Bootstrap => None,
        #[cfg(feature = "radix")]
        IconPack::Radix => lookup!(radix),
        #[cfg(not(feature = "radix"))]
        IconPack::Radix => None,
    }
}

/// Distinct icon names available in a pack (metadata only; no
/// asset parsing). Empty when the pack feature is off.
#[must_use]
pub fn pack_icon_names(pack: IconPack) -> &'static [&'static str] {
    match pack {
        IconPack::Core => &[],
        #[cfg(feature = "lucide")]
        IconPack::Lucide => lucide::NAMES,
        #[cfg(not(feature = "lucide"))]
        IconPack::Lucide => &[],
        #[cfg(feature = "tabler")]
        IconPack::Tabler => tabler::NAMES,
        #[cfg(not(feature = "tabler"))]
        IconPack::Tabler => &[],
        #[cfg(feature = "phosphor")]
        IconPack::Phosphor => phosphor::NAMES,
        #[cfg(not(feature = "phosphor"))]
        IconPack::Phosphor => &[],
        #[cfg(feature = "fluent")]
        IconPack::Fluent => fluent::NAMES,
        #[cfg(not(feature = "fluent"))]
        IconPack::Fluent => &[],
        #[cfg(feature = "heroicons")]
        IconPack::Heroicons => heroicons::NAMES,
        #[cfg(not(feature = "heroicons"))]
        IconPack::Heroicons => &[],
        #[cfg(feature = "material")]
        IconPack::Material => material::NAMES,
        #[cfg(not(feature = "material"))]
        IconPack::Material => &[],
        #[cfg(feature = "iconoir")]
        IconPack::Iconoir => iconoir::NAMES,
        #[cfg(not(feature = "iconoir"))]
        IconPack::Iconoir => &[],
        #[cfg(feature = "bootstrap")]
        IconPack::Bootstrap => bootstrap::NAMES,
        #[cfg(not(feature = "bootstrap"))]
        IconPack::Bootstrap => &[],
        #[cfg(feature = "radix")]
        IconPack::Radix => radix::NAMES,
        #[cfg(not(feature = "radix"))]
        IconPack::Radix => &[],
    }
}

thread_local! {
    /// Embedded SVG texts registered by `Icon` builds (keyed by
    /// asset path). Bounded by the number of distinct embedded
    /// icons the app actually renders.
    pub(super) static EMBEDDED_SVGS: std::cell::RefCell<std::collections::HashMap<String, &'static str>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

pub(super) fn embedded_path(svg_text: &'static str) -> String {
    let path = format!("icons/embedded/{:x}.svg", svg_text.as_ptr() as usize);
    EMBEDDED_SVGS.with(|registry| {
        registry.borrow_mut().insert(path.clone(), svg_text);
    });
    path
}

/// Resolve a semantic role through the active config:
/// scoped/global override → active pack mapping → core fallback.
#[must_use]
pub fn semantic_icon_source(role: SemanticIcon) -> Option<IconSource> {
    let config = crate::config::current();
    if let Some((_, source)) = config
        .icon_semantic
        .iter()
        .find(|(entry_role, _)| *entry_role == role)
    {
        return Some(*source);
    }
    if let Some(pack) = config.icon_pack {
        if pack.enabled() {
            if let Some(icon) = pack_semantic_icon(pack, role) {
                return Some(IconSource::Pack(icon));
            }
        }
    }
    role.core_kind().map(IconSource::Core)
}

/// Parse a TOML/programmatic icon reference:
/// `core:<KindName>` or `<pack>:<icon-name>[:<style>]`.
pub fn parse_icon_reference(reference: &str) -> Result<IconSource, String> {
    let parts: Vec<&str> = reference.split(':').collect();
    match parts.as_slice() {
        ["core", kind_name] => {
            let kind = match *kind_name {
                "Search" => IconKind::Search,
                "Save" => IconKind::Save,
                "Settings" => IconKind::Settings,
                "ChevronDown" => IconKind::ChevronDown,
                "ChevronUp" => IconKind::ChevronUp,
                "ChevronLeft" => IconKind::ChevronLeft,
                "ChevronRight" => IconKind::ChevronRight,
                "Check" => IconKind::Check,
                "X" => IconKind::X,
                "Plus" => IconKind::Plus,
                "Minus" => IconKind::Minus,
                "Home" => IconKind::Home,
                "User" => IconKind::User,
                "Bell" => IconKind::Bell,
                "Trash" => IconKind::Trash,
                "Edit" => IconKind::Edit,
                "Download" => IconKind::Download,
                "Upload" => IconKind::Upload,
                "ArrowRight" => IconKind::ArrowRight,
                "ArrowLeft" => IconKind::ArrowLeft,
                "Star" => IconKind::Star,
                "Heart" => IconKind::Heart,
                "Folder" => IconKind::Folder,
                "File" => IconKind::File,
                "Image" => IconKind::Image,
                "Menu" => IconKind::Menu,
                "MoreHorizontal" => IconKind::MoreHorizontal,
                "Info" => IconKind::Info,
                "AlertTriangle" => IconKind::AlertTriangle,
                "Clock" => IconKind::Clock,
                "Globe" => IconKind::Globe,
                "Lock" => IconKind::Lock,
                "Eye" => IconKind::Eye,
                "Copy" => IconKind::Copy,
                "ExternalLink" => IconKind::ExternalLink,
                "Mail" => IconKind::Mail,
                "Calendar" => IconKind::Calendar,
                "Filter" => IconKind::Filter,
                other => {
                    return Err(format!(
                        "unknown core icon {other:?} (expected a PascalCase core kind name)"
                    ));
                }
            };
            Ok(IconSource::Core(kind))
        }
        [pack_name, icon_name, style_parts @ ..] => {
            if style_parts.len() > 1 {
                return Err(format!(
                    "malformed icon reference {reference:?} (expected <pack>:<icon>[:<style>])"
                ));
            }
            let style = style_parts.first().copied().unwrap_or("");
            let pack = IconPack::from_name(pack_name)
                .ok_or_else(|| format!("unknown icon pack {pack_name:?}"))?;
            if pack == IconPack::Core {
                return Err(format!(
                    "malformed icon reference {reference:?} (core references are core:<KindName>)"
                ));
            }
            if !pack.enabled() {
                return Err(format!(
                    "icon pack {} is not enabled (enable its Cargo feature)",
                    pack.name()
                ));
            }
            let style = if style.is_empty() {
                pack.default_style()
            } else {
                style
            };
            if pack_lookup(pack, style, icon_name).is_none() {
                return Err(format!(
                    "unknown icon {icon_name:?} in pack {} style {}",
                    pack.name(),
                    style
                ));
            }
            Ok(IconSource::Pack(PackIcon::new(
                pack,
                leak_icon_name(icon_name),
                leak_icon_name(style),
            )))
        }
        _ => Err(format!(
            "malformed icon reference {reference:?} (expected core:<KindName> or <pack>:<icon>[:<style>])"
        )),
    }
}

pub(super) fn leak_icon_name(text: &str) -> &'static str {
    // TOML parse-time strings are few and bounded by config size;
    // leaking keeps icon names static for the Copy config model.
    Box::leak(text.to_owned().into_boxed_str())
}

pub(super) fn pack_semantic_icon(pack: IconPack, role: SemanticIcon) -> Option<PackIcon> {
    let (name, style): (&'static str, &'static str) = match (pack, role) {
        (IconPack::Lucide, SemanticIcon::Search) => ("search", "regular"),
        (IconPack::Lucide, SemanticIcon::Close) => ("x", "regular"),
        (IconPack::Lucide, SemanticIcon::Check | SemanticIcon::Success) => ("check", "regular"),
        (IconPack::Lucide, SemanticIcon::ChevronDown) => ("chevron-down", "regular"),
        (IconPack::Lucide, SemanticIcon::ChevronUp) => ("chevron-up", "regular"),
        (IconPack::Lucide, SemanticIcon::ChevronLeft) => ("chevron-left", "regular"),
        (IconPack::Lucide, SemanticIcon::ChevronRight) => ("chevron-right", "regular"),
        (IconPack::Lucide, SemanticIcon::ArrowLeft) => ("arrow-left", "regular"),
        (IconPack::Lucide, SemanticIcon::ArrowRight) => ("arrow-right", "regular"),
        (IconPack::Lucide, SemanticIcon::Add) => ("plus", "regular"),
        (IconPack::Lucide, SemanticIcon::Remove) => ("minus", "regular"),
        (IconPack::Lucide, SemanticIcon::Settings) => ("settings", "regular"),
        (IconPack::Lucide, SemanticIcon::Menu) => ("menu", "regular"),
        (IconPack::Lucide, SemanticIcon::Warning) => ("triangle", "regular"),
        (IconPack::Lucide, SemanticIcon::Error) => ("octagon-exclamation-point", "regular"),
        (IconPack::Lucide, SemanticIcon::Info) => ("info", "regular"),
        (IconPack::Lucide, SemanticIcon::Loading) => ("loader-circle", "regular"),
        (IconPack::Lucide, SemanticIcon::Expand) => ("chevrons-up-down", "regular"),
        (IconPack::Lucide, SemanticIcon::Collapse) => ("chevrons-down-up", "regular"),
        (IconPack::Lucide, SemanticIcon::MoreHorizontal) => ("ellipsis", "regular"),
        (IconPack::Lucide, SemanticIcon::MoreVertical) => ("ellipsis-vertical", "regular"),
        (IconPack::Lucide, SemanticIcon::Calendar) => ("calendar", "regular"),
        (IconPack::Lucide, SemanticIcon::Eye) => ("eye", "regular"),
        (IconPack::Lucide, SemanticIcon::EyeOff) => ("eye-off", "regular"),
        (IconPack::Lucide, SemanticIcon::Copy) => ("copy", "regular"),
        (IconPack::Lucide, SemanticIcon::Edit) => ("pencil", "regular"),
        (IconPack::Lucide, SemanticIcon::Delete) => ("trash", "regular"),
        (IconPack::Tabler, SemanticIcon::Search) => ("search", "outline"),
        (IconPack::Tabler, SemanticIcon::Close) => ("x", "outline"),
        (IconPack::Tabler, SemanticIcon::Check | SemanticIcon::Success) => ("check", "outline"),
        (IconPack::Tabler, SemanticIcon::ChevronDown) => ("chevron-down", "outline"),
        (IconPack::Tabler, SemanticIcon::ChevronUp) => ("chevron-up", "outline"),
        (IconPack::Tabler, SemanticIcon::ChevronLeft) => ("chevron-left", "outline"),
        (IconPack::Tabler, SemanticIcon::ChevronRight) => ("chevron-right", "outline"),
        (IconPack::Tabler, SemanticIcon::ArrowLeft) => ("arrow-left", "outline"),
        (IconPack::Tabler, SemanticIcon::ArrowRight) => ("arrow-right", "outline"),
        (IconPack::Tabler, SemanticIcon::Add) => ("plus", "outline"),
        (IconPack::Tabler, SemanticIcon::Remove) => ("minus", "outline"),
        (IconPack::Tabler, SemanticIcon::Settings) => ("settings", "outline"),
        (IconPack::Tabler, SemanticIcon::Menu) => ("menu-2", "outline"),
        (IconPack::Tabler, SemanticIcon::Warning) => ("alert-triangle", "outline"),
        (IconPack::Tabler, SemanticIcon::Error) => ("alert-circle", "outline"),
        (IconPack::Tabler, SemanticIcon::Info) => ("info-circle", "outline"),
        (IconPack::Tabler, SemanticIcon::Loading) => ("loader", "outline"),
        (IconPack::Tabler, SemanticIcon::Expand) => ("chevrons-down", "outline"),
        (IconPack::Tabler, SemanticIcon::Collapse) => ("chevrons-up", "outline"),
        (IconPack::Tabler, SemanticIcon::MoreHorizontal) => ("dots", "outline"),
        (IconPack::Tabler, SemanticIcon::MoreVertical) => ("dots-vertical", "outline"),
        (IconPack::Tabler, SemanticIcon::Calendar) => ("calendar", "outline"),
        (IconPack::Tabler, SemanticIcon::Eye) => ("eye", "outline"),
        (IconPack::Tabler, SemanticIcon::EyeOff) => ("eye-off", "outline"),
        (IconPack::Tabler, SemanticIcon::Copy) => ("copy", "outline"),
        (IconPack::Tabler, SemanticIcon::Edit) => ("edit", "outline"),
        (IconPack::Tabler, SemanticIcon::Delete) => ("trash", "outline"),
        (IconPack::Phosphor, SemanticIcon::Search) => ("magnifying-glass", "regular"),
        (IconPack::Phosphor, SemanticIcon::Close) => ("x", "regular"),
        (IconPack::Phosphor, SemanticIcon::Check | SemanticIcon::Success) => ("check", "regular"),
        (IconPack::Phosphor, SemanticIcon::ChevronDown) => ("caret-down", "regular"),
        (IconPack::Phosphor, SemanticIcon::ChevronUp) => ("caret-up", "regular"),
        (IconPack::Phosphor, SemanticIcon::ChevronLeft) => ("caret-left", "regular"),
        (IconPack::Phosphor, SemanticIcon::ChevronRight) => ("caret-right", "regular"),
        (IconPack::Phosphor, SemanticIcon::ArrowLeft) => ("arrow-left", "regular"),
        (IconPack::Phosphor, SemanticIcon::ArrowRight) => ("arrow-right", "regular"),
        (IconPack::Phosphor, SemanticIcon::Add) => ("plus", "regular"),
        (IconPack::Phosphor, SemanticIcon::Remove) => ("minus", "regular"),
        (IconPack::Phosphor, SemanticIcon::Settings) => ("gear", "regular"),
        (IconPack::Phosphor, SemanticIcon::Menu) => ("list", "regular"),
        (IconPack::Phosphor, SemanticIcon::Warning) => ("warning", "regular"),
        (IconPack::Phosphor, SemanticIcon::Error) => ("warning-circle", "regular"),
        (IconPack::Phosphor, SemanticIcon::Info) => ("info", "regular"),
        (IconPack::Phosphor, SemanticIcon::Loading) => ("spinner", "regular"),
        (IconPack::Phosphor, SemanticIcon::Expand) => ("caret-up-down", "regular"),
        (IconPack::Phosphor, SemanticIcon::Collapse) => ("caret-up-down", "regular"),
        (IconPack::Phosphor, SemanticIcon::MoreHorizontal) => ("dots-three", "regular"),
        (IconPack::Phosphor, SemanticIcon::MoreVertical) => ("dots-three-vertical", "regular"),
        (IconPack::Phosphor, SemanticIcon::Calendar) => ("calendar", "regular"),
        (IconPack::Phosphor, SemanticIcon::Eye) => ("eye", "regular"),
        (IconPack::Phosphor, SemanticIcon::EyeOff) => ("eye-slash", "regular"),
        (IconPack::Phosphor, SemanticIcon::Copy) => ("copy", "regular"),
        (IconPack::Phosphor, SemanticIcon::Edit) => ("pencil-simple", "regular"),
        (IconPack::Phosphor, SemanticIcon::Delete) => ("trash", "regular"),
        (IconPack::Fluent, SemanticIcon::Search) => ("search", "regular"),
        (IconPack::Fluent, SemanticIcon::Close) => ("dismiss", "regular"),
        (IconPack::Fluent, SemanticIcon::Check | SemanticIcon::Success) => ("check", "regular"),
        (IconPack::Fluent, SemanticIcon::ChevronDown) => ("chevron-down", "regular"),
        (IconPack::Fluent, SemanticIcon::ChevronUp) => ("chevron-up", "regular"),
        (IconPack::Fluent, SemanticIcon::ChevronLeft) => ("chevron-left", "regular"),
        (IconPack::Fluent, SemanticIcon::ChevronRight) => ("chevron-right", "regular"),
        (IconPack::Fluent, SemanticIcon::ArrowLeft) => ("arrow-left", "regular"),
        (IconPack::Fluent, SemanticIcon::ArrowRight) => ("arrow-right", "regular"),
        (IconPack::Fluent, SemanticIcon::Add) => ("add", "regular"),
        (IconPack::Fluent, SemanticIcon::Remove) => ("subtract", "regular"),
        (IconPack::Fluent, SemanticIcon::Settings) => ("settings", "regular"),
        (IconPack::Fluent, SemanticIcon::Menu) => ("line_horizontal_3", "regular"),
        (IconPack::Fluent, SemanticIcon::Warning) => ("warning", "regular"),
        (IconPack::Fluent, SemanticIcon::Error) => ("error_circle", "regular"),
        (IconPack::Fluent, SemanticIcon::Info) => ("info", "regular"),
        (IconPack::Fluent, SemanticIcon::Loading) => ("arrow_sync", "regular"),
        (IconPack::Fluent, SemanticIcon::Expand) => ("chevron_down_up", "regular"),
        (IconPack::Fluent, SemanticIcon::Collapse) => ("chevron_down_up", "regular"),
        (IconPack::Fluent, SemanticIcon::MoreHorizontal) => ("more_horizontal", "regular"),
        (IconPack::Fluent, SemanticIcon::MoreVertical) => ("more_vertical", "regular"),
        (IconPack::Fluent, SemanticIcon::Calendar) => ("calendar", "regular"),
        (IconPack::Fluent, SemanticIcon::Eye) => ("eye", "regular"),
        (IconPack::Fluent, SemanticIcon::EyeOff) => ("eye-off", "regular"),
        (IconPack::Fluent, SemanticIcon::Copy) => ("copy", "regular"),
        (IconPack::Fluent, SemanticIcon::Edit) => ("edit", "regular"),
        (IconPack::Fluent, SemanticIcon::Delete) => ("delete", "regular"),
        (IconPack::Heroicons, SemanticIcon::Search) => ("magnifying-glass", "outline"),
        (IconPack::Heroicons, SemanticIcon::Close) => ("x-mark", "outline"),
        (IconPack::Heroicons, SemanticIcon::Check | SemanticIcon::Success) => ("check", "outline"),
        (IconPack::Heroicons, SemanticIcon::ChevronDown) => ("chevron-down", "outline"),
        (IconPack::Heroicons, SemanticIcon::ChevronUp) => ("chevron-up", "outline"),
        (IconPack::Heroicons, SemanticIcon::ChevronLeft) => ("chevron-left", "outline"),
        (IconPack::Heroicons, SemanticIcon::ChevronRight) => ("chevron-right", "outline"),
        (IconPack::Heroicons, SemanticIcon::ArrowLeft) => ("arrow-left", "outline"),
        (IconPack::Heroicons, SemanticIcon::ArrowRight) => ("arrow-right", "outline"),
        (IconPack::Heroicons, SemanticIcon::Add) => ("plus", "outline"),
        (IconPack::Heroicons, SemanticIcon::Remove) => ("minus", "outline"),
        (IconPack::Heroicons, SemanticIcon::Settings) => ("cog-6-tooth", "outline"),
        (IconPack::Heroicons, SemanticIcon::Menu) => ("bars-3", "outline"),
        (IconPack::Heroicons, SemanticIcon::Warning) => ("exclamation-triangle", "outline"),
        (IconPack::Heroicons, SemanticIcon::Error) => ("exclamation-circle", "outline"),
        (IconPack::Heroicons, SemanticIcon::Info) => ("information-circle", "outline"),
        (IconPack::Heroicons, SemanticIcon::Loading) => ("arrow-path", "outline"),
        (IconPack::Heroicons, SemanticIcon::Expand) => ("chevron-up-down", "outline"),
        (IconPack::Heroicons, SemanticIcon::Collapse) => ("chevron-up-down", "outline"),
        (IconPack::Heroicons, SemanticIcon::MoreHorizontal) => ("ellipsis-horizontal", "outline"),
        (IconPack::Heroicons, SemanticIcon::MoreVertical) => ("ellipsis-vertical", "outline"),
        (IconPack::Heroicons, SemanticIcon::Calendar) => ("calendar", "outline"),
        (IconPack::Heroicons, SemanticIcon::Eye) => ("eye", "outline"),
        (IconPack::Heroicons, SemanticIcon::EyeOff) => ("eye-slash", "outline"),
        (IconPack::Heroicons, SemanticIcon::Copy) => ("document-duplicate", "outline"),
        (IconPack::Heroicons, SemanticIcon::Edit) => ("pencil-square", "outline"),
        (IconPack::Heroicons, SemanticIcon::Delete) => ("trash", "outline"),
        (IconPack::Material, SemanticIcon::Search) => ("search", "outlined"),
        (IconPack::Material, SemanticIcon::Close) => ("close", "outlined"),
        (IconPack::Material, SemanticIcon::Check | SemanticIcon::Success) => ("check", "outlined"),
        (IconPack::Material, SemanticIcon::ChevronDown) => ("expand_more", "outlined"),
        (IconPack::Material, SemanticIcon::ChevronUp) => ("expand_less", "outlined"),
        (IconPack::Material, SemanticIcon::ChevronLeft) => ("chevron_left", "outlined"),
        (IconPack::Material, SemanticIcon::ChevronRight) => ("chevron_right", "outlined"),
        (IconPack::Material, SemanticIcon::ArrowLeft) => ("arrow_back", "outlined"),
        (IconPack::Material, SemanticIcon::ArrowRight) => ("arrow_forward", "outlined"),
        (IconPack::Material, SemanticIcon::Add) => ("add", "outlined"),
        (IconPack::Material, SemanticIcon::Remove) => ("remove", "outlined"),
        (IconPack::Material, SemanticIcon::Settings) => ("settings", "outlined"),
        (IconPack::Material, SemanticIcon::Menu) => ("menu", "outlined"),
        (IconPack::Material, SemanticIcon::Warning) => ("warning", "outlined"),
        (IconPack::Material, SemanticIcon::Error) => ("error", "outlined"),
        (IconPack::Material, SemanticIcon::Info) => ("info", "outlined"),
        (IconPack::Material, SemanticIcon::Loading) => ("progress_activity", "outlined"),
        (IconPack::Material, SemanticIcon::Expand) => ("expand_more", "outlined"),
        (IconPack::Material, SemanticIcon::Collapse) => ("expand_less", "outlined"),
        (IconPack::Material, SemanticIcon::MoreHorizontal) => ("more_horiz", "outlined"),
        (IconPack::Material, SemanticIcon::MoreVertical) => ("more_vert", "outlined"),
        (IconPack::Material, SemanticIcon::Calendar) => ("calendar_month", "outlined"),
        (IconPack::Material, SemanticIcon::Eye) => ("visibility", "outlined"),
        (IconPack::Material, SemanticIcon::EyeOff) => ("visibility_off", "outlined"),
        (IconPack::Material, SemanticIcon::Copy) => ("content_copy", "outlined"),
        (IconPack::Material, SemanticIcon::Edit) => ("edit", "outlined"),
        (IconPack::Material, SemanticIcon::Delete) => ("delete", "outlined"),
        (IconPack::Iconoir, SemanticIcon::Search) => ("search", "regular"),
        (IconPack::Iconoir, SemanticIcon::Close) => ("xmark", "regular"),
        (IconPack::Iconoir, SemanticIcon::Check | SemanticIcon::Success) => ("check", "regular"),
        (IconPack::Iconoir, SemanticIcon::ChevronDown) => ("nav-arrow-down", "regular"),
        (IconPack::Iconoir, SemanticIcon::ChevronUp) => ("nav-arrow-up", "regular"),
        (IconPack::Iconoir, SemanticIcon::ChevronLeft) => ("nav-arrow-left", "regular"),
        (IconPack::Iconoir, SemanticIcon::ChevronRight) => ("nav-arrow-right", "regular"),
        (IconPack::Iconoir, SemanticIcon::ArrowLeft) => ("arrow-left", "regular"),
        (IconPack::Iconoir, SemanticIcon::ArrowRight) => ("arrow-right", "regular"),
        (IconPack::Iconoir, SemanticIcon::Add) => ("plus", "regular"),
        (IconPack::Iconoir, SemanticIcon::Remove) => ("minus", "regular"),
        (IconPack::Iconoir, SemanticIcon::Settings) => ("settings", "regular"),
        (IconPack::Iconoir, SemanticIcon::Menu) => ("menu", "regular"),
        (IconPack::Iconoir, SemanticIcon::Warning) => ("warning-triangle", "regular"),
        (IconPack::Iconoir, SemanticIcon::Error) => ("warning-circle", "regular"),
        (IconPack::Iconoir, SemanticIcon::Info) => ("info-circle", "regular"),
        (IconPack::Iconoir, SemanticIcon::Loading) => ("refresh", "regular"),
        (IconPack::Iconoir, SemanticIcon::Expand) => ("expand", "regular"),
        (IconPack::Iconoir, SemanticIcon::Collapse) => ("expand", "regular"),
        (IconPack::Iconoir, SemanticIcon::MoreHorizontal) => ("more-horiz", "regular"),
        (IconPack::Iconoir, SemanticIcon::MoreVertical) => ("more-vert", "regular"),
        (IconPack::Iconoir, SemanticIcon::Calendar) => ("calendar", "regular"),
        (IconPack::Iconoir, SemanticIcon::Eye) => ("eye", "regular"),
        (IconPack::Iconoir, SemanticIcon::EyeOff) => ("eye-off", "regular"),
        (IconPack::Iconoir, SemanticIcon::Copy) => ("copy", "regular"),
        (IconPack::Iconoir, SemanticIcon::Edit) => ("edit-pencil", "regular"),
        (IconPack::Iconoir, SemanticIcon::Delete) => ("trash", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Search) => ("search", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Close) => ("x", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Check | SemanticIcon::Success) => ("check", "regular"),
        (IconPack::Bootstrap, SemanticIcon::ChevronDown) => ("chevron-down", "regular"),
        (IconPack::Bootstrap, SemanticIcon::ChevronUp) => ("chevron-up", "regular"),
        (IconPack::Bootstrap, SemanticIcon::ChevronLeft) => ("chevron-left", "regular"),
        (IconPack::Bootstrap, SemanticIcon::ChevronRight) => ("chevron-right", "regular"),
        (IconPack::Bootstrap, SemanticIcon::ArrowLeft) => ("arrow-left", "regular"),
        (IconPack::Bootstrap, SemanticIcon::ArrowRight) => ("arrow-right", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Add) => ("plus", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Remove) => ("dash", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Settings) => ("gear", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Menu) => ("list", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Warning) => ("exclamation-triangle", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Error) => ("exclamation-circle", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Info) => ("info-circle", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Loading) => ("arrow-clockwise", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Expand) => ("chevron-expand", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Collapse) => ("chevron-expand", "regular"),
        (IconPack::Bootstrap, SemanticIcon::MoreHorizontal) => ("three-dots", "regular"),
        (IconPack::Bootstrap, SemanticIcon::MoreVertical) => ("three-dots-vertical", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Calendar) => ("calendar", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Eye) => ("eye", "regular"),
        (IconPack::Bootstrap, SemanticIcon::EyeOff) => ("eye-slash", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Copy) => ("copy", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Edit) => ("pencil-square", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Delete) => ("trash", "regular"),
        (IconPack::Radix, SemanticIcon::Search) => ("magnifying-glass", "regular"),
        (IconPack::Radix, SemanticIcon::Close) => ("cross-2", "regular"),
        (IconPack::Radix, SemanticIcon::Check | SemanticIcon::Success) => ("check", "regular"),
        (IconPack::Radix, SemanticIcon::ChevronDown) => ("chevron-down", "regular"),
        (IconPack::Radix, SemanticIcon::ChevronUp) => ("chevron-up", "regular"),
        (IconPack::Radix, SemanticIcon::ChevronLeft) => ("chevron-left", "regular"),
        (IconPack::Radix, SemanticIcon::ChevronRight) => ("chevron-right", "regular"),
        (IconPack::Radix, SemanticIcon::ArrowLeft) => ("arrow-left", "regular"),
        (IconPack::Radix, SemanticIcon::ArrowRight) => ("arrow-right", "regular"),
        (IconPack::Radix, SemanticIcon::Add) => ("plus", "regular"),
        (IconPack::Radix, SemanticIcon::Remove) => ("minus", "regular"),
        (IconPack::Radix, SemanticIcon::Settings) => ("gear", "regular"),
        (IconPack::Radix, SemanticIcon::Menu) => ("hamburger-menu", "regular"),
        (IconPack::Radix, SemanticIcon::Warning) => ("exclamation-triangle", "regular"),
        (IconPack::Radix, SemanticIcon::Error) => ("exclamation-triangle", "regular"),
        (IconPack::Radix, SemanticIcon::Info) => ("info-circled", "regular"),
        (IconPack::Radix, SemanticIcon::Loading) => ("update", "regular"),
        (IconPack::Radix, SemanticIcon::Expand) => ("chevrons-up-down", "regular"),
        (IconPack::Radix, SemanticIcon::Collapse) => ("chevrons-up-down", "regular"),
        (IconPack::Radix, SemanticIcon::MoreHorizontal) => ("dots-horizontal", "regular"),
        (IconPack::Radix, SemanticIcon::MoreVertical) => ("dots-vertical", "regular"),
        (IconPack::Radix, SemanticIcon::Calendar) => ("calendar", "regular"),
        (IconPack::Radix, SemanticIcon::Eye) => ("eye-open", "regular"),
        (IconPack::Radix, SemanticIcon::EyeOff) => ("eye-closed", "regular"),
        (IconPack::Radix, SemanticIcon::Copy) => ("copy", "regular"),
        (IconPack::Radix, SemanticIcon::Edit) => ("pencil-2", "regular"),
        (IconPack::Radix, SemanticIcon::Delete) => ("trash", "regular"),
        (IconPack::Core, _) => return None,
    };
    let icon = PackIcon::new(pack, name, style);
    pack_lookup(pack, style, name).map(|_| icon)
}
