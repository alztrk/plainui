//! assets (split from `mod.rs`; see the parent module docs).

use crate::style::StyleColor;
use crate::theme::resolve_theme;
use gpui::{AnyElement, AssetSource, IntoElement, Pixels, Styled, px};
use std::borrow::Cow;

use super::core::*;
use super::element::*;
use super::lookup::*;
use super::packs::*;
use super::semantic::*;
use super::wrappers::*;
use super::*;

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
pub(super) fn resolve_icon_source(source: IconSource) -> Option<(String, bool)> {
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

pub(super) fn svg(body: &'static str) -> &'static str {
    body
}

pub(super) fn icon_svg(path: &str) -> Option<&'static str> {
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
    pub(super) primary: std::sync::Arc<dyn AssetSource>,
    pub(super) fallback: PlainUiAssets,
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
pub(super) fn rewrite_stroke_width(svg_text: &str, width: f32) -> String {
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
