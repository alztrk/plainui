//! core (split from `mod.rs`; see the parent module docs).

use crate::style::StyleColor;
use gpui::{AssetSource, IntoElement, Styled};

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
use super::semantic::*;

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
