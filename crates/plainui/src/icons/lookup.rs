//! lookup (split from `mod.rs`; see the parent module docs).

#[cfg(feature = "bootstrap")]
use super::bootstrap;
use super::core::*;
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
use super::semantic::*;
#[cfg(feature = "tabler")]
use super::tabler;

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

#[allow(unused_macros, unused_variables)]
fn pack_lookup_static(
    pack: IconPack,
    style: &str,
    name: &str,
) -> Option<(&'static str, &'static str)> {
    macro_rules! lookup_key {
        ($module:ident) => {{
            let index = $module::INDEX;
            let found = index.binary_search_by(|(key, _, _)| match key.split_once('/') {
                Some((entry_style, entry_name)) => {
                    entry_style.cmp(style).then_with(|| entry_name.cmp(name))
                }
                None => std::cmp::Ordering::Less,
            });
            found
                .ok()
                .and_then(|position| index[position].0.split_once('/'))
        }};
    }
    match pack {
        IconPack::Core => None,
        #[cfg(feature = "lucide")]
        IconPack::Lucide => lookup_key!(lucide),
        #[cfg(not(feature = "lucide"))]
        IconPack::Lucide => None,
        #[cfg(feature = "tabler")]
        IconPack::Tabler => lookup_key!(tabler),
        #[cfg(not(feature = "tabler"))]
        IconPack::Tabler => None,
        #[cfg(feature = "phosphor")]
        IconPack::Phosphor => lookup_key!(phosphor),
        #[cfg(not(feature = "phosphor"))]
        IconPack::Phosphor => None,
        #[cfg(feature = "fluent")]
        IconPack::Fluent => lookup_key!(fluent),
        #[cfg(not(feature = "fluent"))]
        IconPack::Fluent => None,
        #[cfg(feature = "heroicons")]
        IconPack::Heroicons => lookup_key!(heroicons),
        #[cfg(not(feature = "heroicons"))]
        IconPack::Heroicons => None,
        #[cfg(feature = "material")]
        IconPack::Material => lookup_key!(material),
        #[cfg(not(feature = "material"))]
        IconPack::Material => None,
        #[cfg(feature = "iconoir")]
        IconPack::Iconoir => lookup_key!(iconoir),
        #[cfg(not(feature = "iconoir"))]
        IconPack::Iconoir => None,
        #[cfg(feature = "bootstrap")]
        IconPack::Bootstrap => lookup_key!(bootstrap),
        #[cfg(not(feature = "bootstrap"))]
        IconPack::Bootstrap => None,
        #[cfg(feature = "radix")]
        IconPack::Radix => lookup_key!(radix),
        #[cfg(not(feature = "radix"))]
        IconPack::Radix => None,
    }
}

const MAX_EMBEDDED_SVGS: usize = 512;

pub(super) struct EmbeddedSvgEntry {
    pub(super) svg: &'static str,
    pub(super) last_used: u64,
}

thread_local! {
    static EMBEDDED_SVG_TICK: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// Embedded SVG texts registered by `Icon` builds (keyed by
    /// asset path, bounded LRU cache).
    pub(super) static EMBEDDED_SVGS: std::cell::RefCell<
        std::collections::HashMap<String, EmbeddedSvgEntry>,
    > = std::cell::RefCell::new(std::collections::HashMap::new());
}

fn next_embedded_svg_tick() -> u64 {
    EMBEDDED_SVG_TICK.with(|tick| {
        let next = tick.get().wrapping_add(1);
        tick.set(next);
        next
    })
}

pub(super) fn embedded_path(svg_text: &'static str) -> String {
    let path = format!("icons/embedded/{:x}.svg", svg_text.as_ptr() as usize);
    let tick = next_embedded_svg_tick();
    EMBEDDED_SVGS.with(|registry| {
        let mut registry = registry.borrow_mut();
        if let Some(entry) = registry.get_mut(&path) {
            entry.svg = svg_text;
            entry.last_used = tick;
            return;
        }
        if registry.len() >= MAX_EMBEDDED_SVGS
            && let Some(oldest_key) = registry
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(k, _)| k.clone())
        {
            registry.remove(&oldest_key);
        }
        registry.insert(
            path.clone(),
            EmbeddedSvgEntry {
                svg: svg_text,
                last_used: tick,
            },
        );
    });
    path
}

pub(super) fn lookup_embedded_svg(base_path: &str) -> Option<&'static str> {
    let tick = next_embedded_svg_tick();
    EMBEDDED_SVGS.with(|registry| {
        let mut registry = registry.borrow_mut();
        registry.get_mut(base_path).map(|entry| {
            entry.last_used = tick;
            entry.svg
        })
    })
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
    if let Some(pack) = config.icon_pack
        && pack.enabled()
        && let Some(icon) = pack_semantic_icon(pack, role)
    {
        return Some(IconSource::Pack(icon));
    }
    role.core_kind().map(IconSource::Core)
}

/// Parse a TOML/programmatic icon reference:
/// `core:<KindName>` or `<pack>:<icon-name>[:<style>]`.
/// # Errors
///
/// Returns an error string describing the malformation: an unknown
/// core kind, a malformed reference, or an unknown icon pack.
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
            let Some((static_style, static_name)) = pack_lookup_static(pack, style, icon_name)
            else {
                return Err(format!(
                    "unknown icon {icon_name:?} in pack {} style {}",
                    pack.name(),
                    style
                ));
            };
            Ok(IconSource::Pack(PackIcon::new(
                pack,
                static_name,
                static_style,
            )))
        }
        _ => Err(format!(
            "malformed icon reference {reference:?} (expected core:<KindName> or <pack>:<icon>[:<style>])"
        )),
    }
}

#[allow(clippy::too_many_lines)] // static (pack, role) -> icon dispatch table
pub(super) fn pack_semantic_icon(pack: IconPack, role: SemanticIcon) -> Option<PackIcon> {
    let (name, style): (&'static str, &'static str) = match (pack, role) {
        (
            IconPack::Lucide | IconPack::Fluent | IconPack::Iconoir | IconPack::Bootstrap,
            SemanticIcon::Search,
        ) => ("search", "regular"),
        (IconPack::Lucide | IconPack::Phosphor | IconPack::Bootstrap, SemanticIcon::Close) => {
            ("x", "regular")
        }
        (
            IconPack::Lucide
            | IconPack::Phosphor
            | IconPack::Fluent
            | IconPack::Iconoir
            | IconPack::Bootstrap
            | IconPack::Radix,
            SemanticIcon::Check | SemanticIcon::Success,
        ) => ("check", "regular"),
        (
            IconPack::Lucide | IconPack::Fluent | IconPack::Bootstrap | IconPack::Radix,
            SemanticIcon::ChevronDown,
        ) => ("chevron-down", "regular"),
        (
            IconPack::Lucide | IconPack::Fluent | IconPack::Bootstrap | IconPack::Radix,
            SemanticIcon::ChevronUp,
        ) => ("chevron-up", "regular"),
        (
            IconPack::Lucide | IconPack::Fluent | IconPack::Bootstrap | IconPack::Radix,
            SemanticIcon::ChevronLeft,
        ) => ("chevron-left", "regular"),
        (
            IconPack::Lucide | IconPack::Fluent | IconPack::Bootstrap | IconPack::Radix,
            SemanticIcon::ChevronRight,
        ) => ("chevron-right", "regular"),
        (
            IconPack::Lucide
            | IconPack::Phosphor
            | IconPack::Fluent
            | IconPack::Iconoir
            | IconPack::Bootstrap
            | IconPack::Radix,
            SemanticIcon::ArrowLeft,
        ) => ("arrow-left", "regular"),
        (
            IconPack::Lucide
            | IconPack::Phosphor
            | IconPack::Fluent
            | IconPack::Iconoir
            | IconPack::Bootstrap
            | IconPack::Radix,
            SemanticIcon::ArrowRight,
        ) => ("arrow-right", "regular"),
        (
            IconPack::Lucide
            | IconPack::Phosphor
            | IconPack::Iconoir
            | IconPack::Bootstrap
            | IconPack::Radix,
            SemanticIcon::Add,
        ) => ("plus", "regular"),
        (
            IconPack::Lucide | IconPack::Phosphor | IconPack::Iconoir | IconPack::Radix,
            SemanticIcon::Remove,
        ) => ("minus", "regular"),
        (IconPack::Lucide | IconPack::Fluent | IconPack::Iconoir, SemanticIcon::Settings) => {
            ("settings", "regular")
        }
        (IconPack::Lucide | IconPack::Iconoir, SemanticIcon::Menu) => ("menu", "regular"),
        (IconPack::Lucide, SemanticIcon::Warning) => ("triangle", "regular"),
        (IconPack::Lucide, SemanticIcon::Error) => ("octagon-exclamation-point", "regular"),
        (IconPack::Lucide | IconPack::Phosphor | IconPack::Fluent, SemanticIcon::Info) => {
            ("info", "regular")
        }
        (IconPack::Lucide, SemanticIcon::Loading) => ("loader-circle", "regular"),
        (IconPack::Lucide | IconPack::Radix, SemanticIcon::Expand)
        | (IconPack::Radix, SemanticIcon::Collapse) => ("chevrons-up-down", "regular"),
        (IconPack::Lucide, SemanticIcon::Collapse) => ("chevrons-down-up", "regular"),
        (IconPack::Lucide, SemanticIcon::MoreHorizontal) => ("ellipsis", "regular"),
        (IconPack::Lucide, SemanticIcon::MoreVertical) => ("ellipsis-vertical", "regular"),
        (
            IconPack::Lucide
            | IconPack::Phosphor
            | IconPack::Fluent
            | IconPack::Iconoir
            | IconPack::Bootstrap
            | IconPack::Radix,
            SemanticIcon::Calendar,
        ) => ("calendar", "regular"),
        (
            IconPack::Lucide
            | IconPack::Phosphor
            | IconPack::Fluent
            | IconPack::Iconoir
            | IconPack::Bootstrap,
            SemanticIcon::Eye,
        ) => ("eye", "regular"),
        (IconPack::Lucide | IconPack::Fluent | IconPack::Iconoir, SemanticIcon::EyeOff) => {
            ("eye-off", "regular")
        }
        (
            IconPack::Lucide
            | IconPack::Phosphor
            | IconPack::Fluent
            | IconPack::Iconoir
            | IconPack::Bootstrap
            | IconPack::Radix,
            SemanticIcon::Copy,
        ) => ("copy", "regular"),
        (IconPack::Lucide, SemanticIcon::Edit) => ("pencil", "regular"),
        (
            IconPack::Lucide
            | IconPack::Phosphor
            | IconPack::Iconoir
            | IconPack::Bootstrap
            | IconPack::Radix,
            SemanticIcon::Delete,
        ) => ("trash", "regular"),
        (IconPack::Tabler, SemanticIcon::Search) => ("search", "outline"),
        (IconPack::Tabler, SemanticIcon::Close) => ("x", "outline"),
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::Check | SemanticIcon::Success) => {
            ("check", "outline")
        }
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::ChevronDown) => {
            ("chevron-down", "outline")
        }
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::ChevronUp) => {
            ("chevron-up", "outline")
        }
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::ChevronLeft) => {
            ("chevron-left", "outline")
        }
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::ChevronRight) => {
            ("chevron-right", "outline")
        }
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::ArrowLeft) => {
            ("arrow-left", "outline")
        }
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::ArrowRight) => {
            ("arrow-right", "outline")
        }
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::Add) => ("plus", "outline"),
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::Remove) => ("minus", "outline"),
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
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::Calendar) => ("calendar", "outline"),
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::Eye) => ("eye", "outline"),
        (IconPack::Tabler, SemanticIcon::EyeOff) => ("eye-off", "outline"),
        (IconPack::Tabler, SemanticIcon::Copy) => ("copy", "outline"),
        (IconPack::Tabler, SemanticIcon::Edit) => ("edit", "outline"),
        (IconPack::Tabler | IconPack::Heroicons, SemanticIcon::Delete) => ("trash", "outline"),
        (IconPack::Phosphor | IconPack::Radix, SemanticIcon::Search) => {
            ("magnifying-glass", "regular")
        }
        (IconPack::Phosphor, SemanticIcon::ChevronDown) => ("caret-down", "regular"),
        (IconPack::Phosphor, SemanticIcon::ChevronUp) => ("caret-up", "regular"),
        (IconPack::Phosphor, SemanticIcon::ChevronLeft) => ("caret-left", "regular"),
        (IconPack::Phosphor, SemanticIcon::ChevronRight) => ("caret-right", "regular"),
        (IconPack::Phosphor | IconPack::Bootstrap | IconPack::Radix, SemanticIcon::Settings) => {
            ("gear", "regular")
        }
        (IconPack::Phosphor | IconPack::Bootstrap, SemanticIcon::Menu) => ("list", "regular"),
        (IconPack::Phosphor | IconPack::Fluent, SemanticIcon::Warning) => ("warning", "regular"),
        (IconPack::Phosphor | IconPack::Iconoir, SemanticIcon::Error) => {
            ("warning-circle", "regular")
        }
        (IconPack::Phosphor, SemanticIcon::Loading) => ("spinner", "regular"),
        (IconPack::Phosphor, SemanticIcon::Expand | SemanticIcon::Collapse) => {
            ("caret-up-down", "regular")
        }
        (IconPack::Phosphor, SemanticIcon::MoreHorizontal) => ("dots-three", "regular"),
        (IconPack::Phosphor, SemanticIcon::MoreVertical) => ("dots-three-vertical", "regular"),
        (IconPack::Phosphor | IconPack::Bootstrap, SemanticIcon::EyeOff) => {
            ("eye-slash", "regular")
        }
        (IconPack::Phosphor, SemanticIcon::Edit) => ("pencil-simple", "regular"),
        (IconPack::Fluent, SemanticIcon::Close) => ("dismiss", "regular"),
        (IconPack::Fluent, SemanticIcon::Add) => ("add", "regular"),
        (IconPack::Fluent, SemanticIcon::Remove) => ("subtract", "regular"),
        (IconPack::Fluent, SemanticIcon::Menu) => ("line_horizontal_3", "regular"),
        (IconPack::Fluent, SemanticIcon::Error) => ("error_circle", "regular"),
        (IconPack::Fluent, SemanticIcon::Loading) => ("arrow_sync", "regular"),
        (IconPack::Fluent, SemanticIcon::Expand | SemanticIcon::Collapse) => {
            ("chevron_down_up", "regular")
        }
        (IconPack::Fluent, SemanticIcon::MoreHorizontal) => ("more_horizontal", "regular"),
        (IconPack::Fluent, SemanticIcon::MoreVertical) => ("more_vertical", "regular"),
        (IconPack::Fluent, SemanticIcon::Edit) => ("edit", "regular"),
        (IconPack::Fluent, SemanticIcon::Delete) => ("delete", "regular"),
        (IconPack::Heroicons, SemanticIcon::Search) => ("magnifying-glass", "outline"),
        (IconPack::Heroicons, SemanticIcon::Close) => ("x-mark", "outline"),
        (IconPack::Heroicons, SemanticIcon::Settings) => ("cog-6-tooth", "outline"),
        (IconPack::Heroicons, SemanticIcon::Menu) => ("bars-3", "outline"),
        (IconPack::Heroicons, SemanticIcon::Warning) => ("exclamation-triangle", "outline"),
        (IconPack::Heroicons, SemanticIcon::Error) => ("exclamation-circle", "outline"),
        (IconPack::Heroicons, SemanticIcon::Info) => ("information-circle", "outline"),
        (IconPack::Heroicons, SemanticIcon::Loading) => ("arrow-path", "outline"),
        (IconPack::Heroicons, SemanticIcon::Expand | SemanticIcon::Collapse) => {
            ("chevron-up-down", "outline")
        }
        (IconPack::Heroicons, SemanticIcon::MoreHorizontal) => ("ellipsis-horizontal", "outline"),
        (IconPack::Heroicons, SemanticIcon::MoreVertical) => ("ellipsis-vertical", "outline"),
        (IconPack::Heroicons, SemanticIcon::EyeOff) => ("eye-slash", "outline"),
        (IconPack::Heroicons, SemanticIcon::Copy) => ("document-duplicate", "outline"),
        (IconPack::Heroicons, SemanticIcon::Edit) => ("pencil-square", "outline"),
        (IconPack::Material, SemanticIcon::Search) => ("search", "outlined"),
        (IconPack::Material, SemanticIcon::Close) => ("close", "outlined"),
        (IconPack::Material, SemanticIcon::Check | SemanticIcon::Success) => ("check", "outlined"),
        (IconPack::Material, SemanticIcon::ChevronDown | SemanticIcon::Expand) => {
            ("expand_more", "outlined")
        }
        (IconPack::Material, SemanticIcon::ChevronUp | SemanticIcon::Collapse) => {
            ("expand_less", "outlined")
        }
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
        (IconPack::Material, SemanticIcon::MoreHorizontal) => ("more_horiz", "outlined"),
        (IconPack::Material, SemanticIcon::MoreVertical) => ("more_vert", "outlined"),
        (IconPack::Material, SemanticIcon::Calendar) => ("calendar_month", "outlined"),
        (IconPack::Material, SemanticIcon::Eye) => ("visibility", "outlined"),
        (IconPack::Material, SemanticIcon::EyeOff) => ("visibility_off", "outlined"),
        (IconPack::Material, SemanticIcon::Copy) => ("content_copy", "outlined"),
        (IconPack::Material, SemanticIcon::Edit) => ("edit", "outlined"),
        (IconPack::Material, SemanticIcon::Delete) => ("delete", "outlined"),
        (IconPack::Iconoir, SemanticIcon::Close) => ("xmark", "regular"),
        (IconPack::Iconoir, SemanticIcon::ChevronDown) => ("nav-arrow-down", "regular"),
        (IconPack::Iconoir, SemanticIcon::ChevronUp) => ("nav-arrow-up", "regular"),
        (IconPack::Iconoir, SemanticIcon::ChevronLeft) => ("nav-arrow-left", "regular"),
        (IconPack::Iconoir, SemanticIcon::ChevronRight) => ("nav-arrow-right", "regular"),
        (IconPack::Iconoir, SemanticIcon::Warning) => ("warning-triangle", "regular"),
        (IconPack::Iconoir | IconPack::Bootstrap, SemanticIcon::Info) => ("info-circle", "regular"),
        (IconPack::Iconoir, SemanticIcon::Loading) => ("refresh", "regular"),
        (IconPack::Iconoir, SemanticIcon::Expand | SemanticIcon::Collapse) => ("expand", "regular"),
        (IconPack::Iconoir, SemanticIcon::MoreHorizontal) => ("more-horiz", "regular"),
        (IconPack::Iconoir, SemanticIcon::MoreVertical) => ("more-vert", "regular"),
        (IconPack::Iconoir, SemanticIcon::Edit) => ("edit-pencil", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Remove) => ("dash", "regular"),
        (IconPack::Bootstrap | IconPack::Radix, SemanticIcon::Warning)
        | (IconPack::Radix, SemanticIcon::Error) => ("exclamation-triangle", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Error) => ("exclamation-circle", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Loading) => ("arrow-clockwise", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Expand | SemanticIcon::Collapse) => {
            ("chevron-expand", "regular")
        }
        (IconPack::Bootstrap, SemanticIcon::MoreHorizontal) => ("three-dots", "regular"),
        (IconPack::Bootstrap, SemanticIcon::MoreVertical) => ("three-dots-vertical", "regular"),
        (IconPack::Bootstrap, SemanticIcon::Edit) => ("pencil-square", "regular"),
        (IconPack::Radix, SemanticIcon::Close) => ("cross-2", "regular"),
        (IconPack::Radix, SemanticIcon::Menu) => ("hamburger-menu", "regular"),
        (IconPack::Radix, SemanticIcon::Info) => ("info-circled", "regular"),
        (IconPack::Radix, SemanticIcon::Loading) => ("update", "regular"),
        (IconPack::Radix, SemanticIcon::MoreHorizontal) => ("dots-horizontal", "regular"),
        (IconPack::Radix, SemanticIcon::MoreVertical) => ("dots-vertical", "regular"),
        (IconPack::Radix, SemanticIcon::Eye) => ("eye-open", "regular"),
        (IconPack::Radix, SemanticIcon::EyeOff) => ("eye-closed", "regular"),
        (IconPack::Radix, SemanticIcon::Edit) => ("pencil-2", "regular"),
        (IconPack::Core, _) => return None,
    };
    let icon = PackIcon::new(pack, name, style);
    pack_lookup(pack, style, name).map(|_| icon)
}
