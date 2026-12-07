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
}

impl IconConfig {
    /// Empty config.
    pub const fn new() -> IconConfig {
        IconConfig {
            size: None,
            color: None,
            opacity: None,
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

/// An icon element: a kind plus reusable presentation config.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Icon {
    kind: IconKind,
    config: IconConfig,
}

impl Icon {
    /// Icon of the given kind.
    #[must_use]
    pub const fn new(kind: IconKind) -> Icon {
        Icon {
            kind,
            config: IconConfig::new(),
        }
    }

    /// Custom icon from an asset path served by the app's asset source.
    #[must_use]
    pub const fn custom(path: &'static str) -> Icon {
        Icon::new(IconKind::Custom(path))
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

    /// The icon's kind.
    #[must_use]
    pub const fn kind(self) -> IconKind {
        self.kind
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

impl IntoElement for Icon {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(None);
        let size = px(self.config.size.unwrap_or(16.0));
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
        gpui::svg()
            .path(self.kind.asset_path())
            .size(size)
            .text_color(color)
            .into_any_element()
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

impl AssetSource for PlainUiAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(icon_svg(path).map(|svg| Cow::Borrowed(svg.as_bytes())))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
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
