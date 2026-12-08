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

/// Reusable icon configuration (static data).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct IconConfig {
    /// Size in logical px.
    pub size: Option<f32>,
    /// Colour reference.
    pub color: Option<StyleColor>,
    /// Opacity multiplier (0.0–1.0).
    pub opacity: Option<f32>,
    /// Stroke-width override (only honoured for stroke-based
    /// sources; see [`IconSource::supports_stroke`]).
    pub stroke_width: Option<f32>,
    /// Rotation in degrees.
    pub rotation_degrees: Option<f32>,
    /// Mirror horizontally.
    pub flip_horizontal: bool,
}

impl IconConfig {
    /// Empty config.
    pub const fn new() -> IconConfig {
        IconConfig {
            size: None,
            color: None,
            opacity: None,
            stroke_width: None,
            rotation_degrees: None,
            flip_horizontal: false,
        }
    }

    /// Size in logical px.
    #[must_use]
    pub const fn size(mut self, value: f32) -> IconConfig {
        self.size = Some(value);
        self
    }

    /// Colour reference.
    #[must_use]
    pub const fn color(mut self, color: StyleColor) -> IconConfig {
        self.color = Some(color);
        self
    }

    /// Opacity multiplier.
    #[must_use]
    pub const fn opacity(mut self, value: f32) -> IconConfig {
        self.opacity = Some(value);
        self
    }

    /// Stroke-width override (stroke-based sources only).
    #[must_use]
    pub const fn stroke_width(mut self, value: f32) -> IconConfig {
        self.stroke_width = Some(value);
        self
    }

    /// Rotation in degrees.
    #[must_use]
    pub const fn rotation(mut self, degrees: f32) -> IconConfig {
        self.rotation_degrees = Some(degrees);
        self
    }

    /// Mirror horizontally.
    #[must_use]
    pub const fn flip_horizontal(mut self) -> IconConfig {
        self.flip_horizontal = true;
        self
    }
}

/// Icon identity: a built-in kind or a user asset path.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconKind {
    /// Magnifying glass.
    Search,
    /// Floppy-disk save symbol.
    Save,
    /// Gear.
    Settings,
    /// Down chevron.
    ChevronDown,
    /// Up chevron.
    ChevronUp,
    /// Left chevron.
    ChevronLeft,
    /// Right chevron.
    ChevronRight,
    /// Check mark.
    Check,
    /// Close cross.
    X,
    /// Plus sign.
    Plus,
    /// Minus sign.
    Minus,
    /// House.
    Home,
    /// Person outline.
    User,
    /// Bell.
    Bell,
    /// Trash can.
    Trash,
    /// Pencil edit.
    Edit,
    /// Download arrow into tray.
    Download,
    /// Upload arrow out of tray.
    Upload,
    /// Right arrow.
    ArrowRight,
    /// Left arrow.
    ArrowLeft,
    /// Star.
    Star,
    /// Heart.
    Heart,
    /// Folder.
    Folder,
    /// Document.
    File,
    /// Picture frame.
    Image,
    /// Hamburger menu.
    Menu,
    /// Horizontal ellipsis.
    MoreHorizontal,
    /// Information circle.
    Info,
    /// Warning triangle.
    AlertTriangle,
    /// Clock.
    Clock,
    /// Globe.
    Globe,
    /// Padlock.
    Lock,
    /// Eye.
    Eye,
    /// Two-page copy symbol.
    Copy,
    /// External link.
    ExternalLink,
    /// Mail envelope.
    Mail,
    /// Calendar.
    Calendar,
    /// Filter funnel.
    Filter,
    /// User-supplied asset path (served by the app's asset source).
    Custom(&'static str),
}

impl IconKind {
    /// All built-in kinds (excludes `Custom`).
    pub const ALL: [IconKind; 38] = [
        IconKind::Search,
        IconKind::Save,
        IconKind::Settings,
        IconKind::ChevronDown,
        IconKind::ChevronUp,
        IconKind::ChevronLeft,
        IconKind::ChevronRight,
        IconKind::Check,
        IconKind::X,
        IconKind::Plus,
        IconKind::Minus,
        IconKind::Home,
        IconKind::User,
        IconKind::Bell,
        IconKind::Trash,
        IconKind::Edit,
        IconKind::Download,
        IconKind::Upload,
        IconKind::ArrowRight,
        IconKind::ArrowLeft,
        IconKind::Star,
        IconKind::Heart,
        IconKind::Folder,
        IconKind::File,
        IconKind::Image,
        IconKind::Menu,
        IconKind::MoreHorizontal,
        IconKind::Info,
        IconKind::AlertTriangle,
        IconKind::Clock,
        IconKind::Globe,
        IconKind::Lock,
        IconKind::Eye,
        IconKind::Copy,
        IconKind::ExternalLink,
        IconKind::Mail,
        IconKind::Calendar,
        IconKind::Filter,
    ];

    /// Asset path for a built-in kind (`icons/<name>.svg`).
    #[must_use]
    pub const fn asset_path(self) -> &'static str {
        match self {
            IconKind::Search => "icons/search.svg",
            IconKind::Save => "icons/save.svg",
            IconKind::Settings => "icons/settings.svg",
            IconKind::ChevronDown => "icons/chevron-down.svg",
            IconKind::ChevronUp => "icons/chevron-up.svg",
            IconKind::ChevronLeft => "icons/chevron-left.svg",
            IconKind::ChevronRight => "icons/chevron-right.svg",
            IconKind::Check => "icons/check.svg",
            IconKind::X => "icons/x.svg",
            IconKind::Plus => "icons/plus.svg",
            IconKind::Minus => "icons/minus.svg",
            IconKind::Home => "icons/home.svg",
            IconKind::User => "icons/user.svg",
            IconKind::Bell => "icons/bell.svg",
            IconKind::Trash => "icons/trash.svg",
            IconKind::Edit => "icons/edit.svg",
            IconKind::Download => "icons/download.svg",
            IconKind::Upload => "icons/upload.svg",
            IconKind::ArrowRight => "icons/arrow-right.svg",
            IconKind::ArrowLeft => "icons/arrow-left.svg",
            IconKind::Star => "icons/star.svg",
            IconKind::Heart => "icons/heart.svg",
            IconKind::Folder => "icons/folder.svg",
            IconKind::File => "icons/file.svg",
            IconKind::Image => "icons/image.svg",
            IconKind::Menu => "icons/menu.svg",
            IconKind::MoreHorizontal => "icons/more-horizontal.svg",
            IconKind::Info => "icons/info.svg",
            IconKind::AlertTriangle => "icons/alert-triangle.svg",
            IconKind::Clock => "icons/clock.svg",
            IconKind::Globe => "icons/globe.svg",
            IconKind::Lock => "icons/lock.svg",
            IconKind::Eye => "icons/eye.svg",
            IconKind::Copy => "icons/copy.svg",
            IconKind::ExternalLink => "icons/external-link.svg",
            IconKind::Mail => "icons/mail.svg",
            IconKind::Calendar => "icons/calendar.svg",
            IconKind::Filter => "icons/filter.svg",
            IconKind::Custom(path) => path,
        }
    }
}

/// Built-in icon packs (each behind its own Cargo feature;
/// `Core` is always available).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IconPack {
    /// PlainUI original core set.
    Core,
    /// Lucide (ISC).
    Lucide,
    /// Tabler Icons (MIT).
    Tabler,
    /// Phosphor Icons (MIT).
    Phosphor,
    /// Microsoft Fluent UI System Icons (MIT).
    Fluent,
    /// Heroicons (MIT).
    Heroicons,
    /// Google Material Symbols (Apache-2.0).
    Material,
    /// Iconoir (MIT).
    Iconoir,
    /// Bootstrap Icons (MIT).
    Bootstrap,
    /// Radix Icons (MIT).
    Radix,
}

impl IconPack {
    /// All packs (including Core).
    pub const ALL: [IconPack; 10] = [
        IconPack::Core,
        IconPack::Lucide,
        IconPack::Tabler,
        IconPack::Phosphor,
        IconPack::Fluent,
        IconPack::Heroicons,
        IconPack::Material,
        IconPack::Iconoir,
        IconPack::Bootstrap,
        IconPack::Radix,
    ];

    /// Machine name (`lucide`, `tabler`, ...).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            IconPack::Core => "core",
            IconPack::Lucide => "lucide",
            IconPack::Tabler => "tabler",
            IconPack::Phosphor => "phosphor",
            IconPack::Fluent => "fluent",
            IconPack::Heroicons => "heroicons",
            IconPack::Material => "material",
            IconPack::Iconoir => "iconoir",
            IconPack::Bootstrap => "bootstrap",
            IconPack::Radix => "radix",
        }
    }

    /// Parse by machine name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<IconPack> {
        Some(match name.trim().to_lowercase().as_str() {
            "core" | "plainui" => IconPack::Core,
            "lucide" => IconPack::Lucide,
            "tabler" => IconPack::Tabler,
            "phosphor" => IconPack::Phosphor,
            "fluent" => IconPack::Fluent,
            "heroicons" => IconPack::Heroicons,
            "material" | "material-symbols" | "materialsymbols" => IconPack::Material,
            "iconoir" => IconPack::Iconoir,
            "bootstrap" => IconPack::Bootstrap,
            "radix" => IconPack::Radix,
            _ => return None,
        })
    }

    /// Default style for the pack (used when a semantic/TOML
    /// reference omits the style).
    #[must_use]
    pub const fn default_style(self) -> &'static str {
        match self {
            IconPack::Core
            | IconPack::Lucide
            | IconPack::Fluent
            | IconPack::Iconoir
            | IconPack::Bootstrap
            | IconPack::Radix => "regular",
            IconPack::Tabler => "outline",
            IconPack::Phosphor => "regular",
            IconPack::Heroicons => "outline",
            IconPack::Material => "outlined",
        }
    }

    /// Whether this pack's feature is compiled in (Core always).
    #[must_use]
    pub const fn enabled(self) -> bool {
        match self {
            IconPack::Core => true,
            #[cfg(feature = "lucide")]
            IconPack::Lucide => true,
            #[cfg(not(feature = "lucide"))]
            IconPack::Lucide => false,
            #[cfg(feature = "tabler")]
            IconPack::Tabler => true,
            #[cfg(not(feature = "tabler"))]
            IconPack::Tabler => false,
            #[cfg(feature = "phosphor")]
            IconPack::Phosphor => true,
            #[cfg(not(feature = "phosphor"))]
            IconPack::Phosphor => false,
            #[cfg(feature = "fluent")]
            IconPack::Fluent => true,
            #[cfg(not(feature = "fluent"))]
            IconPack::Fluent => false,
            #[cfg(feature = "heroicons")]
            IconPack::Heroicons => true,
            #[cfg(not(feature = "heroicons"))]
            IconPack::Heroicons => false,
            #[cfg(feature = "material")]
            IconPack::Material => true,
            #[cfg(not(feature = "material"))]
            IconPack::Material => false,
            #[cfg(feature = "iconoir")]
            IconPack::Iconoir => true,
            #[cfg(not(feature = "iconoir"))]
            IconPack::Iconoir => false,
            #[cfg(feature = "bootstrap")]
            IconPack::Bootstrap => true,
            #[cfg(not(feature = "bootstrap"))]
            IconPack::Bootstrap => false,
            #[cfg(feature = "radix")]
            IconPack::Radix => true,
            #[cfg(not(feature = "radix"))]
            IconPack::Radix => false,
        }
    }

    /// Upstream metadata for this pack (when compiled in).
    #[must_use]
    pub const fn meta(self) -> Option<IconPackMeta> {
        match self {
            #[cfg(feature = "lucide")]
            IconPack::Lucide => Some(lucide::META),
            #[cfg(feature = "tabler")]
            IconPack::Tabler => Some(tabler::META),
            #[cfg(feature = "phosphor")]
            IconPack::Phosphor => Some(phosphor::META),
            #[cfg(feature = "fluent")]
            IconPack::Fluent => Some(fluent::META),
            #[cfg(feature = "heroicons")]
            IconPack::Heroicons => Some(heroicons::META),
            #[cfg(feature = "material")]
            IconPack::Material => Some(material::META),
            #[cfg(feature = "iconoir")]
            IconPack::Iconoir => Some(iconoir::META),
            #[cfg(feature = "bootstrap")]
            IconPack::Bootstrap => Some(bootstrap::META),
            #[cfg(feature = "radix")]
            IconPack::Radix => Some(radix::META),
            _ => None,
        }
    }
}

/// Provenance metadata for an icon pack (generated per pack).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconPackMeta {
    /// Pack identity.
    pub pack: IconPack,
    /// Upstream repository URL.
    pub upstream: &'static str,
    /// License identifier (`MIT`, `ISC`, `Apache-2.0`).
    pub license_id: &'static str,
    /// Number of icons (all styles).
    pub icon_count: usize,
    /// Supported style names.
    pub styles: &'static [&'static str],
}

/// A typed pack icon: `(pack, name, style)` — the currency of
/// `Icon::new(..)`, `Button::icon(..)`, and const configs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PackIcon {
    /// Owning pack.
    pub pack: IconPack,
    /// Icon name (upstream slug, e.g. `arrow-down`).
    pub name: &'static str,
    /// Style within the pack (e.g. `regular`, `bold`, `solid`).
    pub style: &'static str,
}

impl PackIcon {
    /// New pack icon reference.
    #[must_use]
    pub const fn new(pack: IconPack, name: &'static str, style: &'static str) -> PackIcon {
        PackIcon { pack, name, style }
    }

    /// Same icon in another style (pack-specific style sets are
    /// enforced by the wrapper types below; unknown styles simply
    /// miss the index and fall back at render resolution).
    #[must_use]
    pub const fn with_style(self, style: &'static str) -> PackIcon {
        PackIcon { style, ..self }
    }

    /// Size-configured icon config.
    #[must_use]
    pub const fn size(self, value: f32) -> IconConfig {
        IconConfig::new().size(value)
    }

    /// Colour-configured icon config.
    #[must_use]
    pub const fn color(self, color: StyleColor) -> IconConfig {
        IconConfig::new().color(color)
    }

    /// Whether this icon's artwork honours stroke-width overrides.
    #[must_use]
    pub fn supports_stroke(self) -> bool {
        supports_stroke(self.pack, self.style)
    }

    /// Asset path served by [`PlainUiAssets`].
    pub fn asset_path(&self) -> String {
        format!(
            "icons/pack/{}/{}/{}.svg",
            self.pack.name(),
            self.style,
            self.name
        )
    }
}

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

fn pack_stroke_by_name(pack: IconPack, style: &str) -> bool {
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

/// An icon element: a source plus reusable presentation config.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    source: IconSource,
    config: IconConfig,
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
    static EMBEDDED_SVGS: std::cell::RefCell<std::collections::HashMap<String, &'static str>> =
        std::cell::RefCell::new(std::collections::HashMap::new());
}

fn embedded_path(svg_text: &'static str) -> String {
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

fn leak_icon_name(text: &str) -> &'static str {
    // TOML parse-time strings are few and bounded by config size;
    // leaking keeps icon names static for the Copy config model.
    Box::leak(text.to_owned().into_boxed_str())
}

fn pack_semantic_icon(pack: IconPack, role: SemanticIcon) -> Option<PackIcon> {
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

impl IntoElement for Icon {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(None);
        let config = crate::config::current();
        let is_semantic = matches!(self.source, IconSource::Semantic(_));
        let size_value = self
            .config
            .size
            .or(if is_semantic {
                config.icon_default_size
            } else {
                None
            })
            .unwrap_or(16.0);
        let size = px(size_value);
        let color = self.config.color.map_or_else(
            || theme.colors.get(crate::semantic::SemanticColor::Foreground),
            |c| c.resolve(&theme),
        );
        let color = if let Some(opacity) = self.config.opacity {
            gpui::Hsla {
                a: color.a * opacity.clamp(0.0, 1.0),
                ..color
            }
        } else {
            color
        };
        let resolved = resolve_icon_source(self.source);
        let Some((path, supports_stroke)) = resolved else {
            // Missing/disabled icon renders as an empty sized box
            // (never a substitute glyph).
            return gpui::div().size(size).into_any_element();
        };
        let stroke = self
            .config
            .stroke_width
            .or(if is_semantic {
                config.icon_default_stroke
            } else {
                None
            })
            .filter(|_| supports_stroke);
        let path = match stroke {
            Some(value) => format!("{path}?stroke={value}"),
            None => path,
        };
        let mut svg = gpui::svg().path(path).size(size).text_color(color);
        let needs_transform = self.config.rotation_degrees.is_some() || self.config.flip_horizontal;
        if needs_transform {
            let mut transformation = gpui::Transformation::default();
            if let Some(degrees) = self.config.rotation_degrees {
                transformation = transformation.with_rotation(gpui::radians(degrees.to_radians()));
            }
            if self.config.flip_horizontal {
                transformation = transformation.with_scaling(gpui::size(-1.0f32, 1.0f32));
            }
            svg = svg.with_transformation(transformation);
        }
        svg.into_any_element()
    }
}

/// Resolve a source to `(asset_path, supports_stroke)`; `None`
/// when the pack/feature/icon is unavailable.
fn resolve_icon_source(source: IconSource) -> Option<(String, bool)> {
    match source {
        IconSource::Core(kind) => Some((kind.asset_path().to_owned(), true)),
        IconSource::Pack(icon) => {
            if !icon.pack.enabled() {
                return None;
            }
            pack_lookup(icon.pack, icon.style, icon.name)?;
            Some((icon.asset_path(), icon.supports_stroke()))
        }
        IconSource::Custom(path) => Some((path.to_owned(), false)),
        IconSource::Embedded(svg_text) => Some((embedded_path(svg_text), false)),
        IconSource::Semantic(role) => {
            let resolved = semantic_icon_source(role)?;
            resolve_icon_source(resolved)
        }
    }
}

/// Asset source serving the built-in icon set. Register with the GPUI
/// application builder:
///
/// ```text
/// let app = gpui::Application::new().with_assets(PlainUiAssets::new());
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct PlainUiAssets;

impl PlainUiAssets {
    /// New built-in icon asset source.
    #[must_use]
    pub const fn new() -> PlainUiAssets {
        PlainUiAssets
    }
}

fn svg(body: &'static str) -> &'static str {
    body
}

fn icon_svg(path: &str) -> Option<&'static str> {
    Some(match path {
        "icons/search.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><circle cx='11' cy='11' r='7'/><path d='M21 21l-4.3-4.3'/></svg>",
        ),
        "icons/save.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M5 3h11l3 3v15H5z'/><path d='M8 3v5h7V3'/><path d='M8 21v-7h8v7'/></svg>",
        ),
        "icons/settings.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><circle cx='12' cy='12' r='3.5'/><path d='M12 2v3M12 19v3M2 12h3M19 12h3M4.9 4.9L7 7M17 17l2.1 2.1M19.1 4.9L17 7M7 17l-2.1 2.1'/></svg>",
        ),
        "icons/chevron-down.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M6 9l6 6 6-6'/></svg>",
        ),
        "icons/chevron-up.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M18 15l-6-6-6 6'/></svg>",
        ),
        "icons/chevron-left.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M15 18l-6-6 6-6'/></svg>",
        ),
        "icons/chevron-right.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M9 18l6-6-6-6'/></svg>",
        ),
        "icons/check.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M20 6L9 17l-5-5'/></svg>",
        ),
        "icons/x.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><path d='M18 6L6 18M6 6l12 12'/></svg>",
        ),
        "icons/plus.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><path d='M12 5v14M5 12h14'/></svg>",
        ),
        "icons/minus.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><path d='M5 12h14'/></svg>",
        ),
        "icons/home.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M3 11l9-8 9 8'/><path d='M5 9.5V21h14V9.5'/></svg>",
        ),
        "icons/user.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><circle cx='12' cy='8' r='4'/><path d='M4 21c0-4 3.6-6 8-6s8 2 8 6'/></svg>",
        ),
        "icons/bell.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M6 16v-5a6 6 0 1 1 12 0v5l1.5 3h-15z'/><path d='M10 21a2 2 0 0 0 4 0'/></svg>",
        ),
        "icons/trash.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M4 7h16M10 7V4h4v3M6 7l1 13h10l1-13M10 11v6M14 11v6'/></svg>",
        ),
        "icons/edit.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M12 20h9'/><path d='M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z'/></svg>",
        ),
        "icons/download.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M12 3v12M6 11l6 6 6-6M4 21h16'/></svg>",
        ),
        "icons/upload.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M12 15V3M6 9l6-6 6 6M4 21h16'/></svg>",
        ),
        "icons/arrow-right.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M4 12h16M14 6l6 6-6 6'/></svg>",
        ),
        "icons/arrow-left.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M20 12H4M10 6l-6 6 6 6'/></svg>",
        ),
        "icons/star.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='currentColor'><polygon points='12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26'/></svg>",
        ),
        "icons/heart.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linejoin='round'><path d='M12 21s-7.5-4.7-10-9.3C.4 8 2.4 4.5 6 4.5c2 0 3.4 1.1 6 3.6 2.6-2.5 4-3.6 6-3.6 3.6 0 5.6 3.5 4 7.2C19.5 16.3 12 21 12 21z'/></svg>",
        ),
        "icons/folder.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linejoin='round'><path d='M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z'/></svg>",
        ),
        "icons/file.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linejoin='round'><path d='M6 2h8l5 5v15H6z'/><path d='M14 2v5h5'/></svg>",
        ),
        "icons/image.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linejoin='round'><rect x='3' y='3' width='18' height='18' rx='2'/><circle cx='8.5' cy='8.5' r='1.5'/><path d='M21 15l-5-5L5 21'/></svg>",
        ),
        "icons/menu.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><path d='M4 7h16M4 12h16M4 17h16'/></svg>",
        ),
        "icons/more-horizontal.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='currentColor'><circle cx='5' cy='12' r='1.8'/><circle cx='12' cy='12' r='1.8'/><circle cx='19' cy='12' r='1.8'/></svg>",
        ),
        "icons/info.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><circle cx='12' cy='12' r='9'/><path d='M12 16v-5'/><path d='M12 8h.01'/></svg>",
        ),
        "icons/alert-triangle.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M12 3L2 21h20z'/><path d='M12 10v5M12 18h.01'/></svg>",
        ),
        "icons/clock.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><circle cx='12' cy='12' r='9'/><path d='M12 7v5l3 2'/></svg>",
        ),
        "icons/globe.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><circle cx='12' cy='12' r='9'/><path d='M3 12h18M12 3a14.5 14.5 0 0 1 0 18M12 3a14.5 14.5 0 0 0 0 18'/></svg>",
        ),
        "icons/lock.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><rect x='5' y='11' width='14' height='9' rx='2'/><path d='M8 11V7a4 4 0 0 1 8 0v4'/></svg>",
        ),
        "icons/eye.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><path d='M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7-10-7-10-7z'/><circle cx='12' cy='12' r='3'/></svg>",
        ),
        "icons/copy.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2'><rect x='9' y='9' width='11' height='11' rx='2'/><path d='M5 15V5a2 2 0 0 1 2-2h8'/></svg>",
        ),
        "icons/external-link.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'><path d='M14 4h6v6M20 4L11 13M9 5H5a1 1 0 0 0-1 1v13a1 1 0 0 0 1 1h13a1 1 0 0 0 1-1v-4'/></svg>",
        ),
        "icons/mail.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linejoin='round'><rect x='3' y='5' width='18' height='14' rx='2'/><path d='M3 7l9 6 9-6'/></svg>",
        ),
        "icons/calendar.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linecap='round'><rect x='3' y='5' width='18' height='16' rx='2'/><path d='M8 3v4M16 3v4M3 10h18'/></svg>",
        ),
        "icons/filter.svg" => svg(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='currentColor' stroke-width='2' stroke-linejoin='round'><path d='M4 5h16l-6 7v6l-4 2v-8z'/></svg>",
        ),
        _ => return None,
    })
}

/// Asset source chaining a user source with the built-in icon set:
/// paths the user source cannot serve fall back to PlainUI icons,
/// so applications keep their own assets untouched while gaining
/// `Icon::Search` etc.
///
/// ```text
/// Application::new().with_assets(CombinedAssets::new(my_assets))
/// ```
pub struct CombinedAssets {
    primary: std::sync::Arc<dyn AssetSource>,
    fallback: PlainUiAssets,
}

impl CombinedAssets {
    /// Wrap an existing asset source, falling back to built-in icons.
    #[must_use]
    pub fn new(primary: std::sync::Arc<dyn AssetSource>) -> CombinedAssets {
        CombinedAssets {
            primary,
            fallback: PlainUiAssets::new(),
        }
    }
}

impl AssetSource for CombinedAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        match self.primary.load(path) {
            Ok(Some(bytes)) => Ok(Some(bytes)),
            _ => self.fallback.load(path),
        }
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        let mut paths = self.primary.list(path).unwrap_or_default();
        if let Ok(builtin) = self.fallback.list(path) {
            for p in builtin {
                if !paths.contains(&p) {
                    paths.push(p);
                }
            }
        }
        Ok(paths)
    }
}

/// Rewrite the first `stroke-width='…'`/`stroke-width="…"`
/// attribute value in an SVG text (stroke overrides; the GPUI
/// raster cache keys on the full path incl. the query, so this
/// runs once per distinct override).
fn rewrite_stroke_width(svg_text: &str, width: f32) -> String {
    let Some(start) = svg_text.find("stroke-width") else {
        return svg_text.to_owned();
    };
    let rest = &svg_text[start + "stroke-width".len()..];
    let Some(eq) = rest.find('=') else {
        return svg_text.to_owned();
    };
    let after_eq = &rest[eq + 1..];
    let trimmed = after_eq.trim_start();
    let quote = trimmed.chars().next().filter(|c| *c == '"' || *c == '\'');
    let Some(quote) = quote else {
        return svg_text.to_owned();
    };
    let value_start_in_rest = rest.len() - trimmed.len() + 1;
    let Some(end_offset) = trimmed[1..].find(quote) else {
        return svg_text.to_owned();
    };
    let value_end_in_rest = value_start_in_rest + 1 + end_offset;
    format!(
        "{}{}{}'{}'{}",
        &svg_text[..start + "stroke-width".len()],
        &rest[..value_start_in_rest],
        width,
        &rest[value_end_in_rest + 1..],
        ""
    )
}

impl AssetSource for PlainUiAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        // Optional `?stroke=<f32>` override suffix.
        let (base_path, stroke) = match path.split_once("?stroke=") {
            Some((base, raw)) => (
                base,
                raw.parse::<f32>()
                    .ok()
                    .filter(|value| value.is_finite() && *value > 0.0),
            ),
            None => (path, None),
        };
        let bytes: Cow<'static, [u8]> = if let Some(rest) = base_path.strip_prefix("icons/pack/") {
            // icons/pack/<pack>/<style>/<name>.svg
            let Some((pack_name, style, name)) = rest
                .split('/')
                .collect::<Vec<_>>()
                .split_at_checked(2)
                .map(|(head, tail)| (head[0], head[1], tail.join("/")))
                .and_then(|(pack_name, style, name)| {
                    name.strip_suffix(".svg")
                        .map(|name| (pack_name, style, name.to_owned()))
                })
            else {
                return Ok(None);
            };
            let Some(pack) = IconPack::from_name(pack_name) else {
                return Ok(None);
            };
            match pack_lookup(pack, style, &name) {
                Some(slice) => Cow::Borrowed(slice),
                None => return Ok(None),
            }
        } else if base_path.starts_with("icons/embedded/") {
            let text = EMBEDDED_SVGS.with(|registry| registry.borrow().get(base_path).copied());
            match text {
                Some(text) => Cow::Borrowed(text.as_bytes()),
                None => return Ok(None),
            }
        } else {
            match icon_svg(base_path) {
                Some(svg) => Cow::Borrowed(svg.as_bytes()),
                None => return Ok(None),
            }
        };
        Ok(Some(match stroke {
            Some(width) => {
                let text = String::from_utf8_lossy(&bytes);
                Cow::Owned(rewrite_stroke_width(&text, width).into_bytes())
            }
            None => bytes,
        }))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        if path.starts_with("icons/pack/") {
            let pack_name = &path["icons/pack/".len()..];
            let Some(pack) = IconPack::from_name(pack_name) else {
                return Ok(Vec::new());
            };
            return Ok(pack_icon_names(pack)
                .iter()
                .flat_map(|name| {
                    pack.meta().map_or_else(Vec::new, |meta| {
                        meta.styles
                            .iter()
                            .map(|style| {
                                gpui::SharedString::from(format!(
                                    "icons/pack/{}/{}/{}.svg",
                                    pack.name(),
                                    style,
                                    name
                                ))
                            })
                            .collect()
                    })
                })
                .collect());
        }
        if path.is_empty() || path == "icons" {
            Ok(IconKind::ALL
                .iter()
                .map(|kind| gpui::SharedString::from(kind.asset_path()))
                .collect())
        } else {
            Ok(Vec::new())
        }
    }
}

/// Embed an SVG file at compile time as an [`IconSource`]:
/// `const LOGO: IconSource = svg!("assets/logo.svg");`
/// The path is caller-relative (standard `include_str!`
/// semantics); missing files are compile errors. No runtime
/// file I/O and no proc-macro dependency. SVG *syntax* is not
/// validated at compile time — invalid markup surfaces at
/// render/parse time through GPUI's SVG pipeline.
#[macro_export]
macro_rules! svg {
    ($path:literal) => {
        $crate::icons::IconSource::Embedded(include_str!($path))
    };
}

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
