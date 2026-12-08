//! Unified styling engine: one reusable, const-friendly, type-safe
//! [`Style`] bag shared by every PlainUI component.
//!
//! A `Style` is plain data — all fields `Copy`, every builder a
//! `const fn` — so styles are defined once as `const`s and reused
//! across components and projects:
//!
//! ```text
//! const PRIMARY_STYLE: Style = Style::new()
//!     .bg(Color::AZURE_600)
//!     .text_color(Color::WHITE)
//!     .rounded(8.0)
//!     .px(16.0)
//!     .py(8.0);
//! ```
//!
//! (Shown as text, not a doctest: examples are compiled as part of
//! the library build via the showcase and owner-run checks.)
//!
//! Composition is field-wise: [`Style::merge`] (or `+`) lets later
//! styles override only the fields they actually set; unset fields
//! inherit. Colour fields store *references* — semantic roles or
//! palette entries — resolved against the active theme at apply
//! time, so a shared const follows theme switches instead of baking
//! in stale colours.
//!
//! Application goes through GPUI's own `Styled`/`StyleRefinement`
//! machinery and components' interactive-state refinements
//! (hover/focus/active), so PlainUI styling composes with raw GPUI
//! styling instead of replacing it. Unsupported GPUI features are
//! never faked (e.g. letter-spacing has no setter in GPUI 0.2.2 and
//! is intentionally absent here).

use crate::colors::{ColorFamily, Shade};
use crate::semantic::SemanticColor;
use crate::theme::Theme;
use crate::tokens::{ShadowLevel, Weight};
use gpui::{
    AbsoluteLength, CursorStyle, DefiniteLength, Display, Hsla, Overflow, Pixels, Rems,
    StyleRefinement, Styled, TextAlign, px,
};

/// A palette colour reference: one of the original PlainUI OKLCH
/// families at one perceptual shade step. Resolve against the raw
/// palette (theme-independent) with [`Color::resolve`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    /// Palette family.
    pub family: ColorFamily,
    /// Perceptual shade step (50–950).
    pub shade: Shade,
}

impl Color {
    /// New palette reference.
    pub const fn new(family: ColorFamily, shade: Shade) -> Color {
        Color { family, shade }
    }

    /// Resolve to a concrete colour from the raw palette.
    #[must_use]
    pub fn resolve(self) -> Hsla {
        self.family.get(self.shade).into()
    }
}

impl Color {
    /// Palette colour mist 50.
    pub const MIST_50: Color = Color::new(crate::colors::palette::MIST, crate::colors::Shade::S50);
    /// Palette colour mist 100.
    pub const MIST_100: Color =
        Color::new(crate::colors::palette::MIST, crate::colors::Shade::S100);
    /// Palette colour mist 200.
    pub const MIST_200: Color =
        Color::new(crate::colors::palette::MIST, crate::colors::Shade::S200);
    /// Palette colour mist 300.
    pub const MIST_300: Color =
        Color::new(crate::colors::palette::MIST, crate::colors::Shade::S300);
    /// Palette colour mist 400.
    pub const MIST_400: Color =
        Color::new(crate::colors::palette::MIST, crate::colors::Shade::S400);
    /// Palette colour mist 500.
    pub const MIST_500: Color =
        Color::new(crate::colors::palette::MIST, crate::colors::Shade::S500);
    /// Palette colour mist 600.
    pub const MIST_600: Color =
        Color::new(crate::colors::palette::MIST, crate::colors::Shade::S600);
    /// Palette colour mist 700.
    pub const MIST_700: Color =
        Color::new(crate::colors::palette::MIST, crate::colors::Shade::S700);
    /// Palette colour mist 800.
    pub const MIST_800: Color =
        Color::new(crate::colors::palette::MIST, crate::colors::Shade::S800);
    /// Palette colour mist 900.
    pub const MIST_900: Color =
        Color::new(crate::colors::palette::MIST, crate::colors::Shade::S900);
    /// Palette colour mist 950.
    pub const MIST_950: Color =
        Color::new(crate::colors::palette::MIST, crate::colors::Shade::S950);
    /// Palette colour ink 50.
    pub const INK_50: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S50);
    /// Palette colour ink 100.
    pub const INK_100: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S100);
    /// Palette colour ink 200.
    pub const INK_200: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S200);
    /// Palette colour ink 300.
    pub const INK_300: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S300);
    /// Palette colour ink 400.
    pub const INK_400: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S400);
    /// Palette colour ink 500.
    pub const INK_500: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S500);
    /// Palette colour ink 600.
    pub const INK_600: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S600);
    /// Palette colour ink 700.
    pub const INK_700: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S700);
    /// Palette colour ink 800.
    pub const INK_800: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S800);
    /// Palette colour ink 900.
    pub const INK_900: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S900);
    /// Palette colour ink 950.
    pub const INK_950: Color = Color::new(crate::colors::palette::INK, crate::colors::Shade::S950);
    /// Palette colour stone 50.
    pub const STONE_50: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S50);
    /// Palette colour stone 100.
    pub const STONE_100: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S100);
    /// Palette colour stone 200.
    pub const STONE_200: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S200);
    /// Palette colour stone 300.
    pub const STONE_300: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S300);
    /// Palette colour stone 400.
    pub const STONE_400: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S400);
    /// Palette colour stone 500.
    pub const STONE_500: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S500);
    /// Palette colour stone 600.
    pub const STONE_600: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S600);
    /// Palette colour stone 700.
    pub const STONE_700: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S700);
    /// Palette colour stone 800.
    pub const STONE_800: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S800);
    /// Palette colour stone 900.
    pub const STONE_900: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S900);
    /// Palette colour stone 950.
    pub const STONE_950: Color =
        Color::new(crate::colors::palette::STONE, crate::colors::Shade::S950);
    /// Palette colour scarlet 50.
    pub const SCARLET_50: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S50);
    /// Palette colour scarlet 100.
    pub const SCARLET_100: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S100);
    /// Palette colour scarlet 200.
    pub const SCARLET_200: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S200);
    /// Palette colour scarlet 300.
    pub const SCARLET_300: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S300);
    /// Palette colour scarlet 400.
    pub const SCARLET_400: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S400);
    /// Palette colour scarlet 500.
    pub const SCARLET_500: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S500);
    /// Palette colour scarlet 600.
    pub const SCARLET_600: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S600);
    /// Palette colour scarlet 700.
    pub const SCARLET_700: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S700);
    /// Palette colour scarlet 800.
    pub const SCARLET_800: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S800);
    /// Palette colour scarlet 900.
    pub const SCARLET_900: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S900);
    /// Palette colour scarlet 950.
    pub const SCARLET_950: Color =
        Color::new(crate::colors::palette::SCARLET, crate::colors::Shade::S950);
    /// Palette colour ember 50.
    pub const EMBER_50: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S50);
    /// Palette colour ember 100.
    pub const EMBER_100: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S100);
    /// Palette colour ember 200.
    pub const EMBER_200: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S200);
    /// Palette colour ember 300.
    pub const EMBER_300: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S300);
    /// Palette colour ember 400.
    pub const EMBER_400: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S400);
    /// Palette colour ember 500.
    pub const EMBER_500: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S500);
    /// Palette colour ember 600.
    pub const EMBER_600: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S600);
    /// Palette colour ember 700.
    pub const EMBER_700: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S700);
    /// Palette colour ember 800.
    pub const EMBER_800: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S800);
    /// Palette colour ember 900.
    pub const EMBER_900: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S900);
    /// Palette colour ember 950.
    pub const EMBER_950: Color =
        Color::new(crate::colors::palette::EMBER, crate::colors::Shade::S950);
    /// Palette colour amber 50.
    pub const AMBER_50: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S50);
    /// Palette colour amber 100.
    pub const AMBER_100: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S100);
    /// Palette colour amber 200.
    pub const AMBER_200: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S200);
    /// Palette colour amber 300.
    pub const AMBER_300: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S300);
    /// Palette colour amber 400.
    pub const AMBER_400: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S400);
    /// Palette colour amber 500.
    pub const AMBER_500: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S500);
    /// Palette colour amber 600.
    pub const AMBER_600: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S600);
    /// Palette colour amber 700.
    pub const AMBER_700: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S700);
    /// Palette colour amber 800.
    pub const AMBER_800: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S800);
    /// Palette colour amber 900.
    pub const AMBER_900: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S900);
    /// Palette colour amber 950.
    pub const AMBER_950: Color =
        Color::new(crate::colors::palette::AMBER, crate::colors::Shade::S950);
    /// Palette colour solar 50.
    pub const SOLAR_50: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S50);
    /// Palette colour solar 100.
    pub const SOLAR_100: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S100);
    /// Palette colour solar 200.
    pub const SOLAR_200: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S200);
    /// Palette colour solar 300.
    pub const SOLAR_300: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S300);
    /// Palette colour solar 400.
    pub const SOLAR_400: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S400);
    /// Palette colour solar 500.
    pub const SOLAR_500: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S500);
    /// Palette colour solar 600.
    pub const SOLAR_600: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S600);
    /// Palette colour solar 700.
    pub const SOLAR_700: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S700);
    /// Palette colour solar 800.
    pub const SOLAR_800: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S800);
    /// Palette colour solar 900.
    pub const SOLAR_900: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S900);
    /// Palette colour solar 950.
    pub const SOLAR_950: Color =
        Color::new(crate::colors::palette::SOLAR, crate::colors::Shade::S950);
    /// Palette colour meadow 50.
    pub const MEADOW_50: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S50);
    /// Palette colour meadow 100.
    pub const MEADOW_100: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S100);
    /// Palette colour meadow 200.
    pub const MEADOW_200: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S200);
    /// Palette colour meadow 300.
    pub const MEADOW_300: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S300);
    /// Palette colour meadow 400.
    pub const MEADOW_400: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S400);
    /// Palette colour meadow 500.
    pub const MEADOW_500: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S500);
    /// Palette colour meadow 600.
    pub const MEADOW_600: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S600);
    /// Palette colour meadow 700.
    pub const MEADOW_700: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S700);
    /// Palette colour meadow 800.
    pub const MEADOW_800: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S800);
    /// Palette colour meadow 900.
    pub const MEADOW_900: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S900);
    /// Palette colour meadow 950.
    pub const MEADOW_950: Color =
        Color::new(crate::colors::palette::MEADOW, crate::colors::Shade::S950);
    /// Palette colour jade 50.
    pub const JADE_50: Color = Color::new(crate::colors::palette::JADE, crate::colors::Shade::S50);
    /// Palette colour jade 100.
    pub const JADE_100: Color =
        Color::new(crate::colors::palette::JADE, crate::colors::Shade::S100);
    /// Palette colour jade 200.
    pub const JADE_200: Color =
        Color::new(crate::colors::palette::JADE, crate::colors::Shade::S200);
    /// Palette colour jade 300.
    pub const JADE_300: Color =
        Color::new(crate::colors::palette::JADE, crate::colors::Shade::S300);
    /// Palette colour jade 400.
    pub const JADE_400: Color =
        Color::new(crate::colors::palette::JADE, crate::colors::Shade::S400);
    /// Palette colour jade 500.
    pub const JADE_500: Color =
        Color::new(crate::colors::palette::JADE, crate::colors::Shade::S500);
    /// Palette colour jade 600.
    pub const JADE_600: Color =
        Color::new(crate::colors::palette::JADE, crate::colors::Shade::S600);
    /// Palette colour jade 700.
    pub const JADE_700: Color =
        Color::new(crate::colors::palette::JADE, crate::colors::Shade::S700);
    /// Palette colour jade 800.
    pub const JADE_800: Color =
        Color::new(crate::colors::palette::JADE, crate::colors::Shade::S800);
    /// Palette colour jade 900.
    pub const JADE_900: Color =
        Color::new(crate::colors::palette::JADE, crate::colors::Shade::S900);
    /// Palette colour jade 950.
    pub const JADE_950: Color =
        Color::new(crate::colors::palette::JADE, crate::colors::Shade::S950);
    /// Palette colour lagoon 50.
    pub const LAGOON_50: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S50);
    /// Palette colour lagoon 100.
    pub const LAGOON_100: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S100);
    /// Palette colour lagoon 200.
    pub const LAGOON_200: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S200);
    /// Palette colour lagoon 300.
    pub const LAGOON_300: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S300);
    /// Palette colour lagoon 400.
    pub const LAGOON_400: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S400);
    /// Palette colour lagoon 500.
    pub const LAGOON_500: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S500);
    /// Palette colour lagoon 600.
    pub const LAGOON_600: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S600);
    /// Palette colour lagoon 700.
    pub const LAGOON_700: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S700);
    /// Palette colour lagoon 800.
    pub const LAGOON_800: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S800);
    /// Palette colour lagoon 900.
    pub const LAGOON_900: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S900);
    /// Palette colour lagoon 950.
    pub const LAGOON_950: Color =
        Color::new(crate::colors::palette::LAGOON, crate::colors::Shade::S950);
    /// Palette colour azure 50.
    pub const AZURE_50: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S50);
    /// Palette colour azure 100.
    pub const AZURE_100: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S100);
    /// Palette colour azure 200.
    pub const AZURE_200: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S200);
    /// Palette colour azure 300.
    pub const AZURE_300: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S300);
    /// Palette colour azure 400.
    pub const AZURE_400: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S400);
    /// Palette colour azure 500.
    pub const AZURE_500: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S500);
    /// Palette colour azure 600.
    pub const AZURE_600: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S600);
    /// Palette colour azure 700.
    pub const AZURE_700: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S700);
    /// Palette colour azure 800.
    pub const AZURE_800: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S800);
    /// Palette colour azure 900.
    pub const AZURE_900: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S900);
    /// Palette colour azure 950.
    pub const AZURE_950: Color =
        Color::new(crate::colors::palette::AZURE, crate::colors::Shade::S950);
    /// Palette colour violet 50.
    pub const VIOLET_50: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S50);
    /// Palette colour violet 100.
    pub const VIOLET_100: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S100);
    /// Palette colour violet 200.
    pub const VIOLET_200: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S200);
    /// Palette colour violet 300.
    pub const VIOLET_300: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S300);
    /// Palette colour violet 400.
    pub const VIOLET_400: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S400);
    /// Palette colour violet 500.
    pub const VIOLET_500: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S500);
    /// Palette colour violet 600.
    pub const VIOLET_600: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S600);
    /// Palette colour violet 700.
    pub const VIOLET_700: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S700);
    /// Palette colour violet 800.
    pub const VIOLET_800: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S800);
    /// Palette colour violet 900.
    pub const VIOLET_900: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S900);
    /// Palette colour violet 950.
    pub const VIOLET_950: Color =
        Color::new(crate::colors::palette::VIOLET, crate::colors::Shade::S950);
    /// Palette colour plum 50.
    pub const PLUM_50: Color = Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S50);
    /// Palette colour plum 100.
    pub const PLUM_100: Color =
        Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S100);
    /// Palette colour plum 200.
    pub const PLUM_200: Color =
        Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S200);
    /// Palette colour plum 300.
    pub const PLUM_300: Color =
        Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S300);
    /// Palette colour plum 400.
    pub const PLUM_400: Color =
        Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S400);
    /// Palette colour plum 500.
    pub const PLUM_500: Color =
        Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S500);
    /// Palette colour plum 600.
    pub const PLUM_600: Color =
        Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S600);
    /// Palette colour plum 700.
    pub const PLUM_700: Color =
        Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S700);
    /// Palette colour plum 800.
    pub const PLUM_800: Color =
        Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S800);
    /// Palette colour plum 900.
    pub const PLUM_900: Color =
        Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S900);
    /// Palette colour plum 950.
    pub const PLUM_950: Color =
        Color::new(crate::colors::palette::PLUM, crate::colors::Shade::S950);
    /// Palette colour berry 50.
    pub const BERRY_50: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S50);
    /// Palette colour berry 100.
    pub const BERRY_100: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S100);
    /// Palette colour berry 200.
    pub const BERRY_200: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S200);
    /// Palette colour berry 300.
    pub const BERRY_300: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S300);
    /// Palette colour berry 400.
    pub const BERRY_400: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S400);
    /// Palette colour berry 500.
    pub const BERRY_500: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S500);
    /// Palette colour berry 600.
    pub const BERRY_600: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S600);
    /// Palette colour berry 700.
    pub const BERRY_700: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S700);
    /// Palette colour berry 800.
    pub const BERRY_800: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S800);
    /// Palette colour berry 900.
    pub const BERRY_900: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S900);
    /// Palette colour berry 950.
    pub const BERRY_950: Color =
        Color::new(crate::colors::palette::BERRY, crate::colors::Shade::S950);
    /// Palette colour bloom 50.
    pub const BLOOM_50: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S50);
    /// Palette colour bloom 100.
    pub const BLOOM_100: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S100);
    /// Palette colour bloom 200.
    pub const BLOOM_200: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S200);
    /// Palette colour bloom 300.
    pub const BLOOM_300: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S300);
    /// Palette colour bloom 400.
    pub const BLOOM_400: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S400);
    /// Palette colour bloom 500.
    pub const BLOOM_500: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S500);
    /// Palette colour bloom 600.
    pub const BLOOM_600: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S600);
    /// Palette colour bloom 700.
    pub const BLOOM_700: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S700);
    /// Palette colour bloom 800.
    pub const BLOOM_800: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S800);
    /// Palette colour bloom 900.
    pub const BLOOM_900: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S900);
    /// Palette colour bloom 950.
    pub const BLOOM_950: Color =
        Color::new(crate::colors::palette::BLOOM, crate::colors::Shade::S950);
}

/// A colour reference usable in a [`Style`]: semantic role (theme-
/// resolved), palette entry, or a concrete custom colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StyleColor {
    /// Semantic role, resolved against the active theme at apply time.
    Semantic(SemanticColor),
    /// Raw palette entry.
    Palette(ColorFamily, Shade),
    /// Concrete custom colour.
    Custom(Hsla),
}

impl StyleColor {
    /// Resolve against `theme`.
    #[must_use]
    pub fn resolve(self, theme: &Theme) -> Hsla {
        match self {
            StyleColor::Semantic(role) => theme.colors.get(role),
            StyleColor::Palette(family, shade) => family.get(shade).into(),
            StyleColor::Custom(color) => color,
        }
    }
}

impl From<SemanticColor> for StyleColor {
    fn from(role: SemanticColor) -> StyleColor {
        StyleColor::Semantic(role)
    }
}

impl From<Color> for StyleColor {
    fn from(color: Color) -> StyleColor {
        StyleColor::Palette(color.family, color.shade)
    }
}

impl From<Hsla> for StyleColor {
    fn from(color: Hsla) -> StyleColor {
        StyleColor::Custom(color)
    }
}

/// A length usable in a [`Style`]: logical px, a fraction of the
/// parent (`Percent(1.0)` is full), or auto (unset at apply time).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StyleLength {
    /// Logical pixels.
    Px(Pixels),
    /// Root-relative rems (GPUI resolves against the root font size).
    Rems(Rems),
    /// Fraction of the parent size (0.0–1.0+).
    Percent(f32),
    /// Automatic/contextual sizing. Explicit `Auto` clears an
    /// inherited definite size at apply time; leave the field
    /// unset (`None`) to inherit instead.
    Auto,
    /// Fraction of the window viewport width (1.0 = 100vw).
    ViewportWidth(f32),
    /// Fraction of the window viewport height.
    ViewportHeight(f32),
    /// Fraction of the smaller viewport axis.
    ViewportMin(f32),
    /// Fraction of the larger viewport axis.
    ViewportMax(f32),
    /// Fraction of the nearest container's width (viewport width
    /// fallback when no container context is active).
    ContainerWidth(f32),
    /// Fraction of the nearest container's height.
    ContainerHeight(f32),
    /// Fraction of the smaller container axis.
    ContainerMin(f32),
    /// Fraction of the larger container axis.
    ContainerMax(f32),
    /// Fraction of the container's inline size (width in
    /// horizontal writing modes).
    ContainerInline(f32),
    /// Fraction of the container's block size (height).
    ContainerBlock(f32),
    /// Minimum-content intrinsic sizing. Resolved by the layout
    /// engine's intrinsic post-pass (the subtree is re-measured
    /// under min-content available space), on raw GPUI elements
    /// and PlainUI wrappers alike.
    MinContent,
    /// Maximum-content intrinsic sizing (see `MinContent`).
    MaxContent,
    /// Fit-content with a definite limit: content size clamped
    /// to at most the limit.
    FitContent(DefiniteLength),
}

impl StyleLength {
    /// Resolve to GPUI definite length (`Auto` resolves to `None`).
    #[must_use]
    pub const fn resolve(self) -> Option<DefiniteLength> {
        match self {
            StyleLength::Px(value) => Some(DefiniteLength::Absolute(AbsoluteLength::Pixels(value))),
            StyleLength::Rems(value) => Some(DefiniteLength::Absolute(AbsoluteLength::Rems(value))),
            StyleLength::Percent(fraction) => Some(DefiniteLength::Fraction(fraction)),
            StyleLength::ViewportWidth(f) => Some(DefiniteLength::ViewportWidth(f)),
            StyleLength::ViewportHeight(f) => Some(DefiniteLength::ViewportHeight(f)),
            StyleLength::ViewportMin(f) => Some(DefiniteLength::ViewportMin(f)),
            StyleLength::ViewportMax(f) => Some(DefiniteLength::ViewportMax(f)),
            StyleLength::ContainerWidth(f) => Some(DefiniteLength::ContainerWidth(f)),
            StyleLength::ContainerHeight(f) => Some(DefiniteLength::ContainerHeight(f)),
            StyleLength::ContainerMin(f) => Some(DefiniteLength::ContainerMin(f)),
            StyleLength::ContainerMax(f) => Some(DefiniteLength::ContainerMax(f)),
            StyleLength::ContainerInline(f) => Some(DefiniteLength::ContainerInline(f)),
            StyleLength::ContainerBlock(f) => Some(DefiniteLength::ContainerBlock(f)),
            StyleLength::Auto
            | StyleLength::MinContent
            | StyleLength::MaxContent
            | StyleLength::FitContent(_) => None,
        }
    }

    /// Resolve to a GPUI `Length`, preserving explicit `Auto`.
    #[must_use]
    pub const fn to_gpui_length(self) -> gpui::Length {
        match self {
            StyleLength::Auto => gpui::Length::Auto,
            // Intrinsic keywords are real GPUI lengths now: the
            // vendored layout engine re-measures intrinsic-sized
            // subtrees after compute (see `taffy.rs` post-pass).
            StyleLength::MinContent => gpui::Length::MinContent,
            StyleLength::MaxContent => gpui::Length::MaxContent,
            StyleLength::FitContent(limit) => gpui::Length::FitContent(limit),
            _ => match self.resolve() {
                Some(definite) => gpui::Length::Definite(definite),
                None => gpui::Length::Auto,
            },
        }
    }

    /// Parse `"auto"`, `"<n>%"`, `"<n>rem"`, `"<n>px"`, or a bare
    /// pixel number. Returns `None` for invalid input.
    #[must_use]
    pub fn parse(value: &str) -> Option<StyleLength> {
        let value = value.trim();
        if value.eq_ignore_ascii_case("auto") {
            return Some(StyleLength::Auto);
        }
        if value.eq_ignore_ascii_case("min-content") {
            return Some(StyleLength::MinContent);
        }
        if value.eq_ignore_ascii_case("max-content") {
            return Some(StyleLength::MaxContent);
        }
        if let Some(inner) = value
            .strip_prefix("fit-content(")
            .and_then(|rest| rest.strip_suffix(')'))
        {
            return StyleLength::parse(inner.trim())
                .and_then(|limit| limit.resolve())
                .map(StyleLength::FitContent);
        }
        if value.eq_ignore_ascii_case("fit-content") {
            return Some(StyleLength::FitContent(DefiniteLength::Fraction(1.0)));
        }
        let unit_variants: [(&str, fn(f32) -> StyleLength); 10] = [
            ("cqmin", StyleLength::ContainerMin),
            ("cqmax", StyleLength::ContainerMax),
            ("cqi", StyleLength::ContainerInline),
            ("cqb", StyleLength::ContainerBlock),
            ("cqw", StyleLength::ContainerWidth),
            ("cqh", StyleLength::ContainerHeight),
            ("vmin", StyleLength::ViewportMin),
            ("vmax", StyleLength::ViewportMax),
            ("vw", StyleLength::ViewportWidth),
            ("vh", StyleLength::ViewportHeight),
        ];
        for (suffix, make) in unit_variants {
            if let Some(number) = value.strip_suffix(suffix) {
                return number
                    .trim()
                    .parse::<f32>()
                    .ok()
                    .filter(|value| value.is_finite() && *value >= 0.0)
                    .map(|value| make(value / 100.0));
            }
        }
        if let Some(percent) = value.strip_suffix('%') {
            return percent
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|value| value.is_finite() && *value >= 0.0)
                .map(|value| StyleLength::Percent(value / 100.0));
        }
        if let Some(rem) = value.strip_suffix("rem") {
            return rem
                .trim()
                .parse::<f32>()
                .ok()
                .filter(|value| value.is_finite() && *value >= 0.0)
                .map(|value| StyleLength::Rems(Rems(value)));
        }
        let digits = value.strip_suffix("px").unwrap_or(value).trim();
        digits
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite() && *value >= 0.0)
            .map(|value| StyleLength::Px(px(value)))
    }
}

impl From<Pixels> for StyleLength {
    fn from(value: Pixels) -> StyleLength {
        StyleLength::Px(value)
    }
}

impl From<f32> for StyleLength {
    /// Logical pixels from a raw value.
    fn from(value: f32) -> StyleLength {
        StyleLength::Px(px(value))
    }
}

/// Overflow behaviour for one axis (maps to GPUI `Overflow`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleOverflow {
    /// Content may paint outside the bounds.
    #[default]
    Visible,
    /// Content is clipped.
    Hidden,
    /// Scrollable axis.
    Scroll,
}

impl StyleOverflow {
    fn to_gpui(self) -> Overflow {
        match self {
            StyleOverflow::Visible => Overflow::Visible,
            StyleOverflow::Hidden => Overflow::Hidden,
            StyleOverflow::Scroll => Overflow::Scroll,
        }
    }
}

/// Font style (GPUI has no setter beyond italic/normal).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleFontStyle {
    /// Upright.
    #[default]
    Normal,
    /// Italic/oblique.
    Italic,
}

/// One reusable bag of style overrides. Every field is optional:
/// unset means "inherit whatever was there" (component variant,
/// theme, or a previously merged style); set means "override".
/// All builders are `const fn` taking logical pixel `f32`s where
/// noted, so styles work in `const` items.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Style {
    /// Background colour.
    pub background: Option<StyleColor>,
    /// Foreground (text) colour.
    pub foreground: Option<StyleColor>,
    /// Border colour.
    pub border_color: Option<StyleColor>,
    /// Uniform border width (logical px).
    pub border_width: Option<Pixels>,
    /// Top border width.
    pub border_top: Option<Pixels>,
    /// Right border width.
    pub border_right: Option<Pixels>,
    /// Bottom border width.
    pub border_bottom: Option<Pixels>,
    /// Left border width.
    pub border_left: Option<Pixels>,
    /// Uniform corner radius (logical px).
    pub radius: Option<Pixels>,
    /// Top-left corner radius.
    pub radius_tl: Option<Pixels>,
    /// Top-right corner radius.
    pub radius_tr: Option<Pixels>,
    /// Bottom-right corner radius.
    pub radius_br: Option<Pixels>,
    /// Bottom-left corner radius.
    pub radius_bl: Option<Pixels>,
    /// Padding on all sides (logical px).
    pub padding: Option<Pixels>,
    /// Horizontal padding.
    pub padding_x: Option<Pixels>,
    /// Vertical padding.
    pub padding_y: Option<Pixels>,
    /// Top padding.
    pub padding_top: Option<Pixels>,
    /// Right padding.
    pub padding_right: Option<Pixels>,
    /// Bottom padding.
    pub padding_bottom: Option<Pixels>,
    /// Left padding.
    pub padding_left: Option<Pixels>,
    /// Margin on all sides (logical px).
    pub margin: Option<Pixels>,
    /// Horizontal margin.
    pub margin_x: Option<Pixels>,
    /// Vertical margin.
    pub margin_y: Option<Pixels>,
    /// Top margin.
    pub margin_top: Option<Pixels>,
    /// Right margin.
    pub margin_right: Option<Pixels>,
    /// Bottom margin.
    pub margin_bottom: Option<Pixels>,
    /// Left margin.
    pub margin_left: Option<Pixels>,
    /// Gap between items (both axes).
    pub gap: Option<Pixels>,
    /// Row gap.
    pub row_gap: Option<Pixels>,
    /// Column gap.
    pub column_gap: Option<Pixels>,
    /// Width.
    pub width: Option<StyleLength>,
    /// Height.
    pub height: Option<StyleLength>,
    /// Minimum width.
    pub min_width: Option<StyleLength>,
    /// Minimum height.
    pub min_height: Option<StyleLength>,
    /// Maximum width.
    pub max_width: Option<StyleLength>,
    /// Maximum height.
    pub max_height: Option<StyleLength>,
    /// Aspect ratio (width / height).
    pub aspect_ratio: Option<f32>,
    /// Font family name (static; theme fonts are the usual path).
    pub font_family: Option<&'static str>,
    /// Font size (logical px).
    pub font_size: Option<Pixels>,
    /// Font weight.
    pub font_weight: Option<Weight>,
    /// Font style.
    pub font_style: Option<StyleFontStyle>,
    /// Line height (logical px).
    pub line_height: Option<Pixels>,
    /// Text alignment.
    pub text_align: Option<TextAlign>,
    /// Underline decoration (`Some(false)` explicitly clears it).
    pub underline: Option<bool>,
    /// Strikethrough decoration.
    pub strikethrough: Option<bool>,
    /// Opacity multiplier (0.0–1.0, clamped at apply time).
    pub opacity: Option<f32>,
    /// Horizontal overflow behaviour.
    pub overflow_x: Option<StyleOverflow>,
    /// Vertical overflow behaviour.
    pub overflow_y: Option<StyleOverflow>,
    /// Mouse cursor.
    pub cursor: Option<CursorStyle>,
    /// Shadow token level (colour from the theme's shadow role).
    pub shadow: Option<ShadowLevel>,
    /// Visibility: `Some(false)` hides (display none); `Some(true)`
    /// leaves display untouched.
    pub visible: Option<bool>,
    /// CSS-like visibility (wins over `visible` when both set):
    /// `Hidden` keeps layout space but does not paint;
    /// `None` is display-none (no layout, paint, hit-test, or
    /// accessibility node).
    pub visibility: Option<StyleVisibility>,
    /// Layout position kind.
    pub position: Option<StylePosition>,
    /// Inset top offset (relative shift or absolute placement).
    pub inset_top: Option<StyleLength>,
    /// Inset right offset.
    pub inset_right: Option<StyleLength>,
    /// Inset bottom offset.
    pub inset_bottom: Option<StyleLength>,
    /// Inset left offset.
    pub inset_left: Option<StyleLength>,
    /// Logical inline-start margin (maps to left under LTR;
    /// physical `margin_left` wins when both are set).
    pub margin_inline_start: Option<Pixels>,
    /// Logical inline-end margin (maps to right under LTR).
    pub margin_inline_end: Option<Pixels>,
    /// Logical inline-start padding (maps to left under LTR).
    pub padding_inline_start: Option<Pixels>,
    /// Logical inline-end padding (maps to right under LTR).
    pub padding_inline_end: Option<Pixels>,
    /// Whitespace handling (GPUI supports Normal/Nowrap only).
    pub white_space: Option<StyleWhiteSpace>,
    /// Maximum displayed lines (with truncation).
    pub line_clamp: Option<usize>,
    /// Text truncation when overflowing.
    pub text_overflow: Option<StyleTextOverflow>,
    /// Text case transform (visual only; document content and
    /// accessibility names keep the original text).
    pub text_transform: Option<TextTransform>,
    /// First-line text indent (logical px; consumed by Label).
    pub text_indent: Option<Pixels>,
    /// Whether text selection interactions are enabled
    /// (consumed by TextInput/SelectableText; default enabled).
    pub user_select: Option<bool>,
    /// Pointer-events policy for components that support it
    /// (consumed by container wrappers; `None` = hit-test
    /// transparent for the subtree root). Disabled state is a
    /// different concept and is not affected by this.
    pub pointer_events: Option<StylePointerEvents>,
    /// Stacking level among siblings (`None` = auto/source
    /// order). Negative values paint below auto siblings.
    pub z_index: Option<i32>,
    /// Layout writing direction for logical-property resolution
    /// in this subtree. Consumed by PlainUI containers (which
    /// scope it over children); ignored when applying to a raw
    /// GPUI element.
    pub direction: Option<StyleDirection>,
    /// Logical block-start margin (top in horizontal writing).
    pub margin_block_start: Option<Pixels>,
    /// Logical block-end margin (bottom).
    pub margin_block_end: Option<Pixels>,
    /// Logical block-start padding (top).
    pub padding_block_start: Option<Pixels>,
    /// Logical block-end padding (bottom).
    pub padding_block_end: Option<Pixels>,
    /// Logical inline-start border width (physical wins).
    pub border_inline_start: Option<Pixels>,
    /// Logical inline-end border width.
    pub border_inline_end: Option<Pixels>,
    /// Logical block-start border width (top).
    pub border_block_start: Option<Pixels>,
    /// Logical block-end border width (bottom).
    pub border_block_end: Option<Pixels>,
    /// Logical start-start corner radius.
    pub radius_ss: Option<Pixels>,
    /// Logical start-end corner radius.
    pub radius_se: Option<Pixels>,
    /// Logical end-start corner radius.
    pub radius_es: Option<Pixels>,
    /// Logical end-end corner radius.
    pub radius_ee: Option<Pixels>,
    /// Logical inline-start inset.
    pub inset_inline_start: Option<StyleLength>,
    /// Logical inline-end inset.
    pub inset_inline_end: Option<StyleLength>,
    /// Logical block-start inset (top).
    pub inset_block_start: Option<StyleLength>,
    /// Logical block-end inset (bottom).
    pub inset_block_end: Option<StyleLength>,
    /// Auto left margin (absorbs free space in flex layout).
    pub margin_left_auto: Option<bool>,
    /// Auto right margin.
    pub margin_right_auto: Option<bool>,
    /// Auto top margin.
    pub margin_top_auto: Option<bool>,
    /// Auto bottom margin.
    pub margin_bottom_auto: Option<bool>,
    /// Cross-axis self alignment within a flex/grid parent.
    pub align_self: Option<StyleAlignSelf>,
    /// Inline-axis self alignment within a grid parent
    /// (`justify-self`).
    pub justify_self: Option<StyleAlignSelf>,
    /// Extra advance after each glyph cluster (logical px).
    pub letter_spacing: Option<Pixels>,
    /// Extra advance after each space (logical px).
    pub word_spacing: Option<Pixels>,
    /// Ordered fallback font families (static names).
    pub font_fallbacks: Option<&'static [&'static str]>,
    /// Offset text shadow.
    pub text_shadow: Option<StyleTextShadow>,
    /// Overline decoration.
    pub overline: Option<StyleUnderline>,
    /// Explicit underline style (wins over the `underline` bool).
    pub underline_style: Option<StyleUnderline>,
    /// Explicit strikethrough style (wins over the bool).
    pub strikethrough_style: Option<StyleStrikethrough>,
    /// Word-breaking behaviour.
    pub word_break: Option<StyleWordBreak>,
    /// Property groups explicitly unset by this style (see
    /// [`StyleUnset`]). Unset fields resolve to "no value at this
    /// precedence level" — lower-precedence values do not
    /// resurface, unlike an unspecified field.
    pub unset_mask: u32,
    /// Scroll-target margin top (consumed by scroll-into-view
    /// helpers; does not affect layout margins).
    pub scroll_margin_top: Option<StyleLength>,
    /// Scroll-target margin right.
    pub scroll_margin_right: Option<StyleLength>,
    /// Scroll-target margin bottom.
    pub scroll_margin_bottom: Option<StyleLength>,
    /// Scroll-target margin left.
    pub scroll_margin_left: Option<StyleLength>,
    /// Logical inline-start scroll margin.
    pub scroll_margin_inline_start: Option<StyleLength>,
    /// Logical inline-end scroll margin.
    pub scroll_margin_inline_end: Option<StyleLength>,
    /// Logical block-start scroll margin.
    pub scroll_margin_block_start: Option<StyleLength>,
    /// Logical block-end scroll margin.
    pub scroll_margin_block_end: Option<StyleLength>,
}

/// A property group that [`Style::unset`] can explicitly clear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StyleUnset {
    /// `width`.
    Width,
    /// `height`.
    Height,
    /// `min_width` + `min_height`.
    MinSize,
    /// `max_width` + `max_height`.
    MaxSize,
    /// All padding fields.
    Padding,
    /// All margin fields (incl. auto margins).
    Margin,
    /// `background`.
    Background,
    /// `foreground`.
    Foreground,
    /// `border_color`.
    BorderColor,
    /// All border widths.
    BorderWidth,
    /// All corner radii.
    Radius,
    /// `font_size`.
    FontSize,
    /// `letter_spacing` + `word_spacing`.
    Spacing,
    /// `gap` + row/column gaps.
    Gap,
    /// `overflow_x/y`.
    Overflow,
    /// `z_index`.
    ZIndex,
    /// `opacity`.
    Opacity,
}

impl StyleUnset {
    const fn bit(self) -> u32 {
        match self {
            StyleUnset::Width => 1 << 0,
            StyleUnset::Height => 1 << 1,
            StyleUnset::MinSize => 1 << 2,
            StyleUnset::MaxSize => 1 << 3,
            StyleUnset::Padding => 1 << 4,
            StyleUnset::Margin => 1 << 5,
            StyleUnset::Background => 1 << 6,
            StyleUnset::Foreground => 1 << 7,
            StyleUnset::BorderColor => 1 << 8,
            StyleUnset::BorderWidth => 1 << 9,
            StyleUnset::Radius => 1 << 10,
            StyleUnset::FontSize => 1 << 11,
            StyleUnset::Spacing => 1 << 12,
            StyleUnset::Gap => 1 << 13,
            StyleUnset::Overflow => 1 << 14,
            StyleUnset::ZIndex => 1 << 15,
            StyleUnset::Opacity => 1 << 16,
        }
    }
}

/// Decoration line kind for under/overlines.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleLineKind {
    /// Single solid line.
    #[default]
    Solid,
    /// Double line.
    Double,
    /// Dotted line.
    Dotted,
    /// Dashed line.
    Dashed,
    /// Wavy line.
    Wavy,
}

impl StyleLineKind {
    fn to_gpui(self) -> gpui::DecorationLineStyle {
        match self {
            StyleLineKind::Solid => gpui::DecorationLineStyle::Solid,
            StyleLineKind::Double => gpui::DecorationLineStyle::Double,
            StyleLineKind::Dotted => gpui::DecorationLineStyle::Dotted,
            StyleLineKind::Dashed => gpui::DecorationLineStyle::Dashed,
            StyleLineKind::Wavy => gpui::DecorationLineStyle::Wavy,
        }
    }
}

/// Explicit underline/overline style (theme-resolved colour).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StyleUnderline {
    /// Thickness (logical px).
    pub thickness: f32,
    /// Colour (`None` = text colour).
    pub color: Option<StyleColor>,
    /// Line kind.
    pub kind: StyleLineKind,
}

impl StyleUnderline {
    /// Solid underline of `thickness` px in the text colour.
    #[must_use]
    pub const fn new(thickness: f32) -> StyleUnderline {
        StyleUnderline {
            thickness,
            color: None,
            kind: StyleLineKind::Solid,
        }
    }

    /// Colour override.
    #[must_use]
    pub const fn color(mut self, color: StyleColor) -> StyleUnderline {
        self.color = Some(color);
        self
    }

    /// Thickness override (logical px).
    #[must_use]
    pub const fn thickness(mut self, value: f32) -> StyleUnderline {
        self.thickness = value.max(0.0);
        self
    }

    /// Line-kind override.
    #[must_use]
    pub const fn kind(mut self, kind: StyleLineKind) -> StyleUnderline {
        self.kind = kind;
        self
    }

    fn to_gpui(self, theme: &Theme, fallback: Hsla) -> gpui::UnderlineStyle {
        gpui::UnderlineStyle {
            thickness: px(self.thickness.max(0.0)),
            color: Some(
                self.color
                    .map(|color| color.resolve(theme))
                    .unwrap_or(fallback),
            ),
            wavy: self.kind == StyleLineKind::Wavy,
            line_style: self.kind.to_gpui(),
        }
    }
}

/// Explicit strikethrough style.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StyleStrikethrough {
    /// Thickness (logical px).
    pub thickness: f32,
    /// Colour (`None` = text colour).
    pub color: Option<StyleColor>,
}

impl StyleStrikethrough {
    /// Solid strikethrough of `thickness` px in the text colour.
    #[must_use]
    pub const fn new(thickness: f32) -> StyleStrikethrough {
        StyleStrikethrough {
            thickness,
            color: None,
        }
    }

    /// Colour override.
    #[must_use]
    pub const fn color(mut self, color: StyleColor) -> StyleStrikethrough {
        self.color = Some(color);
        self
    }

    /// Thickness override (logical px).
    #[must_use]
    pub const fn thickness(mut self, value: f32) -> StyleStrikethrough {
        self.thickness = value.max(0.0);
        self
    }

    fn to_gpui(self, theme: &Theme, fallback: Hsla) -> gpui::StrikethroughStyle {
        gpui::StrikethroughStyle {
            thickness: px(self.thickness.max(0.0)),
            color: Some(
                self.color
                    .map(|color| color.resolve(theme))
                    .unwrap_or(fallback),
            ),
        }
    }
}

/// Offset text shadow (theme-resolved colour).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StyleTextShadow {
    /// Colour (`None` = text colour).
    pub color: Option<StyleColor>,
    /// Horizontal offset (logical px, may be negative).
    pub offset_x: f32,
    /// Vertical offset (logical px, may be negative).
    pub offset_y: f32,
    /// Blur radius (logical px; 0 = crisp offset shadow).
    pub blur_radius: f32,
}

impl StyleTextShadow {
    /// Shadow with explicit offsets and no blur.
    #[must_use]
    pub const fn new(offset_x: f32, offset_y: f32) -> StyleTextShadow {
        StyleTextShadow {
            color: None,
            offset_x,
            offset_y,
            blur_radius: 0.0,
        }
    }

    /// Colour override.
    #[must_use]
    pub const fn color(mut self, color: StyleColor) -> StyleTextShadow {
        self.color = Some(color);
        self
    }

    /// Horizontal offset override (logical px).
    #[must_use]
    pub const fn offset_x(mut self, value: f32) -> StyleTextShadow {
        self.offset_x = value;
        self
    }

    /// Vertical offset override (logical px).
    #[must_use]
    pub const fn offset_y(mut self, value: f32) -> StyleTextShadow {
        self.offset_y = value;
        self
    }

    /// Blur radius override (logical px).
    #[must_use]
    pub const fn blur(mut self, radius: f32) -> StyleTextShadow {
        self.blur_radius = radius.max(0.0);
        self
    }

    fn to_gpui(self, theme: &Theme, fallback: Hsla) -> gpui::TextShadowStyle {
        gpui::TextShadowStyle {
            color: Some(
                self.color
                    .map(|color| color.resolve(theme))
                    .unwrap_or(fallback),
            ),
            offset_x: px(self.offset_x),
            offset_y: px(self.offset_y),
            blur_radius: px(self.blur_radius.max(0.0)),
        }
    }
}

/// Word-breaking behaviour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleWordBreak {
    /// Normal UAX #14 opportunities; overlong words break.
    #[default]
    Normal,
    /// Break anywhere when the line overflows.
    BreakAll,
    /// Never break inside words (long words overflow the line).
    KeepAll,
    /// Like Normal, but overlong words break.
    BreakWord,
}

impl StyleWordBreak {
    fn to_gpui(self) -> gpui::WordBreak {
        match self {
            StyleWordBreak::Normal => gpui::WordBreak::Normal,
            StyleWordBreak::BreakAll => gpui::WordBreak::BreakAll,
            StyleWordBreak::KeepAll => gpui::WordBreak::KeepAll,
            StyleWordBreak::BreakWord => gpui::WordBreak::BreakWord,
        }
    }
}

/// Reusable typography configuration (immutable, const-friendly):
/// applies a coherent set of text properties onto any [`Style`].
/// Consumed by every text-rendering component through the shared
/// style engine — not Label-only.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TypographyConfig {
    /// Font family name.
    pub font_family: Option<&'static str>,
    /// Ordered fallback families.
    pub font_fallbacks: Option<&'static [&'static str]>,
    /// Font size (logical px).
    pub font_size: Option<Pixels>,
    /// Letter spacing (logical px).
    pub letter_spacing: Option<Pixels>,
    /// Word spacing (logical px).
    pub word_spacing: Option<Pixels>,
    /// Whitespace handling.
    pub white_space: Option<StyleWhiteSpace>,
    /// Word-breaking behaviour.
    pub word_break: Option<StyleWordBreak>,
    /// Maximum displayed lines.
    pub line_clamp: Option<usize>,
    /// Text overflow mode.
    pub text_overflow: Option<StyleTextOverflow>,
}

impl TypographyConfig {
    /// Empty config (no overrides).
    pub const fn new() -> TypographyConfig {
        TypographyConfig {
            font_family: None,
            font_fallbacks: None,
            font_size: None,
            letter_spacing: None,
            word_spacing: None,
            white_space: None,
            word_break: None,
            line_clamp: None,
            text_overflow: None,
        }
    }

    /// Font family name.
    #[must_use]
    pub const fn font_family(mut self, family: &'static str) -> TypographyConfig {
        self.font_family = Some(family);
        self
    }

    /// Ordered fallback families.
    #[must_use]
    pub const fn font_fallbacks(mut self, fallbacks: &'static [&'static str]) -> TypographyConfig {
        self.font_fallbacks = Some(fallbacks);
        self
    }

    /// Font size (logical px).
    #[must_use]
    pub const fn font_size(mut self, value: f32) -> TypographyConfig {
        self.font_size = Some(px(value));
        self
    }

    /// Letter spacing (logical px; negative tightens).
    #[must_use]
    pub const fn letter_spacing(mut self, value: f32) -> TypographyConfig {
        self.letter_spacing = Some(px(value));
        self
    }

    /// Word spacing (logical px; negative tightens).
    #[must_use]
    pub const fn word_spacing(mut self, value: f32) -> TypographyConfig {
        self.word_spacing = Some(px(value));
        self
    }

    /// Whitespace handling.
    #[must_use]
    pub const fn white_space(mut self, white_space: StyleWhiteSpace) -> TypographyConfig {
        self.white_space = Some(white_space);
        self
    }

    /// Word-breaking behaviour.
    #[must_use]
    pub const fn word_break(mut self, word_break: StyleWordBreak) -> TypographyConfig {
        self.word_break = Some(word_break);
        self
    }

    /// Maximum displayed lines.
    #[must_use]
    pub const fn line_clamp(mut self, lines: usize) -> TypographyConfig {
        self.line_clamp = Some(if lines == 0 { 1 } else { lines });
        self
    }

    /// Text overflow mode.
    #[must_use]
    pub const fn text_overflow(mut self, overflow: StyleTextOverflow) -> TypographyConfig {
        self.text_overflow = Some(overflow);
        self
    }

    /// Apply onto a base style (set fields win per-field).
    #[must_use]
    pub fn apply_to(self, mut style: Style) -> Style {
        if let Some(family) = self.font_family {
            style = style.font_family(family);
        }
        if let Some(fallbacks) = self.font_fallbacks {
            style.font_fallbacks = Some(fallbacks);
        }
        if let Some(size) = self.font_size {
            style.font_size = Some(size);
        }
        if let Some(spacing) = self.letter_spacing {
            style.letter_spacing = Some(spacing);
        }
        if let Some(spacing) = self.word_spacing {
            style.word_spacing = Some(spacing);
        }
        if let Some(white_space) = self.white_space {
            style = style.white_space(white_space);
        }
        if let Some(word_break) = self.word_break {
            style.word_break = Some(word_break);
        }
        if let Some(clamp) = self.line_clamp {
            style = style.line_clamp(clamp);
        }
        if let Some(overflow) = self.text_overflow {
            style = style.text_overflow(overflow);
        }
        style
    }
}

/// CSS-like visibility.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleVisibility {
    /// Painted normally (default).
    #[default]
    Visible,
    /// Layout space kept; not painted, not hit-tested, hidden
    /// from accessibility. Opacity-0 is *not* the same thing.
    Hidden,
    /// Display-none: no layout, paint, hit-testing, or
    /// accessibility node.
    None,
}

/// Layout position kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StylePosition {
    /// Offset relative to normal layout position (default).
    #[default]
    Relative,
    /// Removed from flow; placed against the nearest positioned
    /// ancestor (or the root).
    Absolute,
    /// Removed from flow; pinned to the window viewport.
    /// True viewport pinning is performed by PlainUI's fixed
    /// positioning elements; on a raw GPUI element this lays out
    /// as absolute.
    Fixed,
    /// In flow normally; pinned within its scroll container when
    /// the inset threshold is reached. True pinning is performed
    /// by PlainUI's sticky elements; on a raw GPUI element this
    /// lays out as relative.
    Sticky,
    /// Normal flow; insets are ignored.
    Static,
}

/// Whitespace handling (see `.dev/docs/CSS_COVERAGE.md` for the exact
/// per-mode semantics, including which modes collapse).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleWhiteSpace {
    /// Collapsed whitespace, soft wrapping.
    #[default]
    Normal,
    /// No wrapping; whitespace preserved.
    NoWrap,
    /// Whitespace preserved, no wrapping (newlines break).
    Pre,
    /// Whitespace preserved, soft wrapping allowed.
    PreWrap,
    /// Horizontal whitespace collapsed, newlines preserved.
    PreLine,
    /// Like PreWrap, breaks also allowed inside space runs.
    BreakSpaces,
}

impl StyleWhiteSpace {
    fn to_gpui(self) -> gpui::WhiteSpace {
        match self {
            StyleWhiteSpace::Normal => gpui::WhiteSpace::Normal,
            StyleWhiteSpace::NoWrap => gpui::WhiteSpace::Nowrap,
            StyleWhiteSpace::Pre => gpui::WhiteSpace::Pre,
            StyleWhiteSpace::PreWrap => gpui::WhiteSpace::PreWrap,
            StyleWhiteSpace::PreLine => gpui::WhiteSpace::PreLine,
            StyleWhiteSpace::BreakSpaces => gpui::WhiteSpace::BreakSpaces,
        }
    }
}

/// Text truncation mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleTextOverflow {
    /// Hard clip at the line end.
    Clip,
    /// Ellipsis truncation.
    #[default]
    Ellipsis,
}

/// Visual text case transform (document content unchanged).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TextTransform {
    /// No transform.
    #[default]
    None,
    /// Uppercase (Unicode-aware).
    Uppercase,
    /// Lowercase (Unicode-aware).
    Lowercase,
    /// Capitalize first letter of each word.
    Capitalize,
}

impl TextTransform {
    /// Apply the transform to display text.
    #[must_use]
    pub fn apply(self, text: &str) -> String {
        match self {
            TextTransform::None => text.to_string(),
            TextTransform::Uppercase => text.to_uppercase(),
            TextTransform::Lowercase => text.to_lowercase(),
            TextTransform::Capitalize => {
                let mut out = String::with_capacity(text.len());
                let mut word_start = true;
                for ch in text.chars() {
                    if ch.is_whitespace() {
                        word_start = true;
                        out.push(ch);
                    } else if word_start {
                        out.extend(ch.to_uppercase());
                        word_start = false;
                    } else {
                        out.push(ch);
                    }
                }
                out
            }
        }
    }
}

/// Pointer-events policy.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StylePointerEvents {
    /// Hit testing normal (default).
    #[default]
    Auto,
    /// The element (and, for container wrappers, its subtree
    /// root) does not participate in hit testing. Keyboard and
    /// accessibility interaction are unaffected.
    None,
}

/// Cross-axis self alignment (flex/grid item).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleAlignSelf {
    /// Inherit the parent's alignment (default).
    #[default]
    Auto,
    /// Cross-axis start.
    Start,
    /// Cross-axis end.
    End,
    /// Centered.
    Center,
    /// Stretched to fill.
    Stretch,
    /// Text baseline.
    Baseline,
}

impl StyleAlignSelf {
    fn to_gpui(self) -> Option<gpui::AlignItems> {
        match self {
            StyleAlignSelf::Auto => None,
            StyleAlignSelf::Start => Some(gpui::AlignItems::Start),
            StyleAlignSelf::End => Some(gpui::AlignItems::End),
            StyleAlignSelf::Center => Some(gpui::AlignItems::Center),
            StyleAlignSelf::Stretch => Some(gpui::AlignItems::Stretch),
            StyleAlignSelf::Baseline => Some(gpui::AlignItems::Baseline),
        }
    }
}

/// Layout writing direction for logical-property resolution.
/// Horizontal writing mode is assumed: block axis = vertical
/// (top/bottom), inline axis flips with direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StyleDirection {
    /// Left-to-right inline progression (default).
    #[default]
    Ltr,
    /// Right-to-left inline progression.
    Rtl,
}

thread_local! {
    static DIRECTION_STACK: std::cell::RefCell<Vec<StyleDirection>> =
        std::cell::RefCell::new(Vec::new());
}

/// Run `f` with `direction` as the current logical direction
/// (used by PlainUI containers while converting children).
pub fn with_direction<R>(direction: StyleDirection, f: impl FnOnce() -> R) -> R {
    DIRECTION_STACK.with(|stack| stack.borrow_mut().push(direction));
    let result = f();
    DIRECTION_STACK.with(|stack| {
        stack.borrow_mut().pop();
    });
    result
}

/// The currently scoped layout direction (LTR outside scopes).
#[must_use]
pub fn current_direction() -> StyleDirection {
    DIRECTION_STACK.with(|stack| {
        stack
            .borrow()
            .last()
            .copied()
            .unwrap_or(StyleDirection::Ltr)
    })
}

fn inline_start_is_left() -> bool {
    current_direction() == StyleDirection::Ltr
}

/// Named stacking levels for `Style::layer` (shared policy —
/// components must not invent private z constants).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum StackingLayer {
    /// Normal content flow in source order.
    #[default]
    Content,
    /// Slightly raised content (cards, sticky headers).
    Raised,
    /// Floating chrome (docks, floating actions).
    Floating,
    /// Popovers and anchored panels.
    Popover,
    /// Dropdown menus.
    Dropdown,
    /// Tooltips (above popovers, below modal surfaces).
    Tooltip,
    /// Modal backdrop.
    ModalBackdrop,
    /// Modal content.
    Modal,
    /// Toasts / notifications.
    Toast,
    /// Above everything managed (top-level alerts).
    Top,
}

impl StackingLayer {
    /// The z-index value for this layer.
    #[must_use]
    pub const fn z(self) -> i32 {
        match self {
            StackingLayer::Content => 0,
            StackingLayer::Raised => 10,
            StackingLayer::Floating => 100,
            StackingLayer::Popover => 200,
            StackingLayer::Dropdown => 210,
            StackingLayer::Tooltip => 300,
            StackingLayer::ModalBackdrop => 400,
            StackingLayer::Modal => 410,
            StackingLayer::Toast => 500,
            StackingLayer::Top => 1000,
        }
    }

    /// Parse a TOML layer name.
    #[must_use]
    pub fn from_name(name: &str) -> Option<StackingLayer> {
        Some(
            match name.trim().to_lowercase().replace('-', "_").as_str() {
                "content" | "auto" => StackingLayer::Content,
                "raised" => StackingLayer::Raised,
                "floating" => StackingLayer::Floating,
                "popover" => StackingLayer::Popover,
                "dropdown" => StackingLayer::Dropdown,
                "tooltip" => StackingLayer::Tooltip,
                "modal_backdrop" | "backdrop" => StackingLayer::ModalBackdrop,
                "modal" => StackingLayer::Modal,
                "toast" => StackingLayer::Toast,
                "top" => StackingLayer::Top,
                _ => return None,
            },
        )
    }
}

impl Style {
    /// Empty style (no overrides).
    pub const fn new() -> Style {
        Style {
            background: None,
            foreground: None,
            border_color: None,
            border_width: None,
            border_top: None,
            border_right: None,
            border_bottom: None,
            border_left: None,
            radius: None,
            radius_tl: None,
            radius_tr: None,
            radius_br: None,
            radius_bl: None,
            padding: None,
            padding_x: None,
            padding_y: None,
            padding_top: None,
            padding_right: None,
            padding_bottom: None,
            padding_left: None,
            margin: None,
            margin_x: None,
            margin_y: None,
            margin_top: None,
            margin_right: None,
            margin_bottom: None,
            margin_left: None,
            gap: None,
            row_gap: None,
            column_gap: None,
            width: None,
            height: None,
            min_width: None,
            min_height: None,
            max_width: None,
            max_height: None,
            aspect_ratio: None,
            font_family: None,
            font_size: None,
            font_weight: None,
            font_style: None,
            line_height: None,
            text_align: None,
            underline: None,
            strikethrough: None,
            opacity: None,
            overflow_x: None,
            overflow_y: None,
            cursor: None,
            shadow: None,
            visible: None,
            visibility: None,
            position: None,
            inset_top: None,
            inset_right: None,
            inset_bottom: None,
            inset_left: None,
            margin_inline_start: None,
            margin_inline_end: None,
            padding_inline_start: None,
            padding_inline_end: None,
            white_space: None,
            line_clamp: None,
            text_overflow: None,
            text_transform: None,
            text_indent: None,
            user_select: None,
            pointer_events: None,
            z_index: None,
            direction: None,
            margin_block_start: None,
            margin_block_end: None,
            padding_block_start: None,
            padding_block_end: None,
            border_inline_start: None,
            border_inline_end: None,
            border_block_start: None,
            border_block_end: None,
            radius_ss: None,
            radius_se: None,
            radius_es: None,
            radius_ee: None,
            inset_inline_start: None,
            inset_inline_end: None,
            inset_block_start: None,
            inset_block_end: None,
            margin_left_auto: None,
            margin_right_auto: None,
            margin_top_auto: None,
            margin_bottom_auto: None,
            align_self: None,
            justify_self: None,
            letter_spacing: None,
            word_spacing: None,
            font_fallbacks: None,
            text_shadow: None,
            overline: None,
            underline_style: None,
            strikethrough_style: None,
            word_break: None,
            unset_mask: 0,
            scroll_margin_top: None,
            scroll_margin_right: None,
            scroll_margin_bottom: None,
            scroll_margin_left: None,
            scroll_margin_inline_start: None,
            scroll_margin_inline_end: None,
            scroll_margin_block_start: None,
            scroll_margin_block_end: None,
        }
    }

    /// Merge `other` over `self`: fields set in `other` win, fields
    /// unset in `other` keep `self`'s values.
    #[must_use]
    pub const fn merge(self, other: Style) -> Style {
        let mut merged = Style {
            background: match other.background {
                Some(v) => Some(v),
                None => self.background,
            },
            foreground: match other.foreground {
                Some(v) => Some(v),
                None => self.foreground,
            },
            border_color: match other.border_color {
                Some(v) => Some(v),
                None => self.border_color,
            },
            border_width: match other.border_width {
                Some(v) => Some(v),
                None => self.border_width,
            },
            border_top: match other.border_top {
                Some(v) => Some(v),
                None => self.border_top,
            },
            border_right: match other.border_right {
                Some(v) => Some(v),
                None => self.border_right,
            },
            border_bottom: match other.border_bottom {
                Some(v) => Some(v),
                None => self.border_bottom,
            },
            border_left: match other.border_left {
                Some(v) => Some(v),
                None => self.border_left,
            },
            radius: match other.radius {
                Some(v) => Some(v),
                None => self.radius,
            },
            radius_tl: match other.radius_tl {
                Some(v) => Some(v),
                None => self.radius_tl,
            },
            radius_tr: match other.radius_tr {
                Some(v) => Some(v),
                None => self.radius_tr,
            },
            radius_br: match other.radius_br {
                Some(v) => Some(v),
                None => self.radius_br,
            },
            radius_bl: match other.radius_bl {
                Some(v) => Some(v),
                None => self.radius_bl,
            },
            padding: match other.padding {
                Some(v) => Some(v),
                None => self.padding,
            },
            padding_x: match other.padding_x {
                Some(v) => Some(v),
                None => self.padding_x,
            },
            padding_y: match other.padding_y {
                Some(v) => Some(v),
                None => self.padding_y,
            },
            padding_top: match other.padding_top {
                Some(v) => Some(v),
                None => self.padding_top,
            },
            padding_right: match other.padding_right {
                Some(v) => Some(v),
                None => self.padding_right,
            },
            padding_bottom: match other.padding_bottom {
                Some(v) => Some(v),
                None => self.padding_bottom,
            },
            padding_left: match other.padding_left {
                Some(v) => Some(v),
                None => self.padding_left,
            },
            margin: match other.margin {
                Some(v) => Some(v),
                None => self.margin,
            },
            margin_x: match other.margin_x {
                Some(v) => Some(v),
                None => self.margin_x,
            },
            margin_y: match other.margin_y {
                Some(v) => Some(v),
                None => self.margin_y,
            },
            margin_top: match other.margin_top {
                Some(v) => Some(v),
                None => self.margin_top,
            },
            margin_right: match other.margin_right {
                Some(v) => Some(v),
                None => self.margin_right,
            },
            margin_bottom: match other.margin_bottom {
                Some(v) => Some(v),
                None => self.margin_bottom,
            },
            margin_left: match other.margin_left {
                Some(v) => Some(v),
                None => self.margin_left,
            },
            gap: match other.gap {
                Some(v) => Some(v),
                None => self.gap,
            },
            row_gap: match other.row_gap {
                Some(v) => Some(v),
                None => self.row_gap,
            },
            column_gap: match other.column_gap {
                Some(v) => Some(v),
                None => self.column_gap,
            },
            width: match other.width {
                Some(v) => Some(v),
                None => self.width,
            },
            height: match other.height {
                Some(v) => Some(v),
                None => self.height,
            },
            min_width: match other.min_width {
                Some(v) => Some(v),
                None => self.min_width,
            },
            min_height: match other.min_height {
                Some(v) => Some(v),
                None => self.min_height,
            },
            max_width: match other.max_width {
                Some(v) => Some(v),
                None => self.max_width,
            },
            max_height: match other.max_height {
                Some(v) => Some(v),
                None => self.max_height,
            },
            aspect_ratio: match other.aspect_ratio {
                Some(v) => Some(v),
                None => self.aspect_ratio,
            },
            font_family: match other.font_family {
                Some(v) => Some(v),
                None => self.font_family,
            },
            font_size: match other.font_size {
                Some(v) => Some(v),
                None => self.font_size,
            },
            font_weight: match other.font_weight {
                Some(v) => Some(v),
                None => self.font_weight,
            },
            font_style: match other.font_style {
                Some(v) => Some(v),
                None => self.font_style,
            },
            line_height: match other.line_height {
                Some(v) => Some(v),
                None => self.line_height,
            },
            text_align: match other.text_align {
                Some(v) => Some(v),
                None => self.text_align,
            },
            underline: match other.underline {
                Some(v) => Some(v),
                None => self.underline,
            },
            strikethrough: match other.strikethrough {
                Some(v) => Some(v),
                None => self.strikethrough,
            },
            opacity: match other.opacity {
                Some(v) => Some(v),
                None => self.opacity,
            },
            overflow_x: match other.overflow_x {
                Some(v) => Some(v),
                None => self.overflow_x,
            },
            overflow_y: match other.overflow_y {
                Some(v) => Some(v),
                None => self.overflow_y,
            },
            cursor: match other.cursor {
                Some(v) => Some(v),
                None => self.cursor,
            },
            shadow: match other.shadow {
                Some(v) => Some(v),
                None => self.shadow,
            },
            visible: match other.visible {
                Some(v) => Some(v),
                None => self.visible,
            },
            visibility: match other.visibility {
                Some(v) => Some(v),
                None => self.visibility,
            },
            position: match other.position {
                Some(v) => Some(v),
                None => self.position,
            },
            inset_top: match other.inset_top {
                Some(v) => Some(v),
                None => self.inset_top,
            },
            inset_right: match other.inset_right {
                Some(v) => Some(v),
                None => self.inset_right,
            },
            inset_bottom: match other.inset_bottom {
                Some(v) => Some(v),
                None => self.inset_bottom,
            },
            inset_left: match other.inset_left {
                Some(v) => Some(v),
                None => self.inset_left,
            },
            margin_inline_start: match other.margin_inline_start {
                Some(v) => Some(v),
                None => self.margin_inline_start,
            },
            margin_inline_end: match other.margin_inline_end {
                Some(v) => Some(v),
                None => self.margin_inline_end,
            },
            padding_inline_start: match other.padding_inline_start {
                Some(v) => Some(v),
                None => self.padding_inline_start,
            },
            padding_inline_end: match other.padding_inline_end {
                Some(v) => Some(v),
                None => self.padding_inline_end,
            },
            white_space: match other.white_space {
                Some(v) => Some(v),
                None => self.white_space,
            },
            line_clamp: match other.line_clamp {
                Some(v) => Some(v),
                None => self.line_clamp,
            },
            text_overflow: match other.text_overflow {
                Some(v) => Some(v),
                None => self.text_overflow,
            },
            text_transform: match other.text_transform {
                Some(v) => Some(v),
                None => self.text_transform,
            },
            text_indent: match other.text_indent {
                Some(v) => Some(v),
                None => self.text_indent,
            },
            user_select: match other.user_select {
                Some(v) => Some(v),
                None => self.user_select,
            },
            pointer_events: match other.pointer_events {
                Some(v) => Some(v),
                None => self.pointer_events,
            },
            z_index: match other.z_index {
                Some(v) => Some(v),
                None => self.z_index,
            },
            direction: match other.direction {
                Some(v) => Some(v),
                None => self.direction,
            },
            margin_block_start: match other.margin_block_start {
                Some(v) => Some(v),
                None => self.margin_block_start,
            },
            margin_block_end: match other.margin_block_end {
                Some(v) => Some(v),
                None => self.margin_block_end,
            },
            padding_block_start: match other.padding_block_start {
                Some(v) => Some(v),
                None => self.padding_block_start,
            },
            padding_block_end: match other.padding_block_end {
                Some(v) => Some(v),
                None => self.padding_block_end,
            },
            border_inline_start: match other.border_inline_start {
                Some(v) => Some(v),
                None => self.border_inline_start,
            },
            border_inline_end: match other.border_inline_end {
                Some(v) => Some(v),
                None => self.border_inline_end,
            },
            border_block_start: match other.border_block_start {
                Some(v) => Some(v),
                None => self.border_block_start,
            },
            border_block_end: match other.border_block_end {
                Some(v) => Some(v),
                None => self.border_block_end,
            },
            radius_ss: match other.radius_ss {
                Some(v) => Some(v),
                None => self.radius_ss,
            },
            radius_se: match other.radius_se {
                Some(v) => Some(v),
                None => self.radius_se,
            },
            radius_es: match other.radius_es {
                Some(v) => Some(v),
                None => self.radius_es,
            },
            radius_ee: match other.radius_ee {
                Some(v) => Some(v),
                None => self.radius_ee,
            },
            inset_inline_start: match other.inset_inline_start {
                Some(v) => Some(v),
                None => self.inset_inline_start,
            },
            inset_inline_end: match other.inset_inline_end {
                Some(v) => Some(v),
                None => self.inset_inline_end,
            },
            inset_block_start: match other.inset_block_start {
                Some(v) => Some(v),
                None => self.inset_block_start,
            },
            inset_block_end: match other.inset_block_end {
                Some(v) => Some(v),
                None => self.inset_block_end,
            },
            margin_left_auto: match other.margin_left_auto {
                Some(v) => Some(v),
                None => self.margin_left_auto,
            },
            margin_right_auto: match other.margin_right_auto {
                Some(v) => Some(v),
                None => self.margin_right_auto,
            },
            margin_top_auto: match other.margin_top_auto {
                Some(v) => Some(v),
                None => self.margin_top_auto,
            },
            margin_bottom_auto: match other.margin_bottom_auto {
                Some(v) => Some(v),
                None => self.margin_bottom_auto,
            },
            align_self: match other.align_self {
                Some(v) => Some(v),
                None => self.align_self,
            },
            justify_self: match other.justify_self {
                Some(v) => Some(v),
                None => self.justify_self,
            },
            letter_spacing: match other.letter_spacing {
                Some(v) => Some(v),
                None => self.letter_spacing,
            },
            word_spacing: match other.word_spacing {
                Some(v) => Some(v),
                None => self.word_spacing,
            },
            font_fallbacks: match other.font_fallbacks {
                Some(v) => Some(v),
                None => self.font_fallbacks,
            },
            text_shadow: match other.text_shadow {
                Some(v) => Some(v),
                None => self.text_shadow,
            },
            overline: match other.overline {
                Some(v) => Some(v),
                None => self.overline,
            },
            underline_style: match other.underline_style {
                Some(v) => Some(v),
                None => self.underline_style,
            },
            strikethrough_style: match other.strikethrough_style {
                Some(v) => Some(v),
                None => self.strikethrough_style,
            },
            word_break: match other.word_break {
                Some(v) => Some(v),
                None => self.word_break,
            },
            unset_mask: self.unset_mask | other.unset_mask,
            scroll_margin_top: match other.scroll_margin_top {
                Some(v) => Some(v),
                None => self.scroll_margin_top,
            },
            scroll_margin_right: match other.scroll_margin_right {
                Some(v) => Some(v),
                None => self.scroll_margin_right,
            },
            scroll_margin_bottom: match other.scroll_margin_bottom {
                Some(v) => Some(v),
                None => self.scroll_margin_bottom,
            },
            scroll_margin_left: match other.scroll_margin_left {
                Some(v) => Some(v),
                None => self.scroll_margin_left,
            },
            scroll_margin_inline_start: match other.scroll_margin_inline_start {
                Some(v) => Some(v),
                None => self.scroll_margin_inline_start,
            },
            scroll_margin_inline_end: match other.scroll_margin_inline_end {
                Some(v) => Some(v),
                None => self.scroll_margin_inline_end,
            },
            scroll_margin_block_start: match other.scroll_margin_block_start {
                Some(v) => Some(v),
                None => self.scroll_margin_block_start,
            },
            scroll_margin_block_end: match other.scroll_margin_block_end {
                Some(v) => Some(v),
                None => self.scroll_margin_block_end,
            },
        };
        // Explicit unsets in `other` clear lower-precedence values
        // (they do not resurface), and the merged mask retains
        // only groups that are still unset after the merge.
        merged = merged.apply_unset_mask(other.unset_mask);
        merged.prune_unset_mask()
    }

    /// Clear the fields selected by `mask` (see [`StyleUnset`]).
    pub const fn apply_unset_mask(mut self, mask: u32) -> Style {
        if mask & StyleUnset::Width.bit() != 0 {
            self.width = None;
        }
        if mask & StyleUnset::Height.bit() != 0 {
            self.height = None;
        }
        if mask & StyleUnset::MinSize.bit() != 0 {
            self.min_width = None;
            self.min_height = None;
        }
        if mask & StyleUnset::MaxSize.bit() != 0 {
            self.max_width = None;
            self.max_height = None;
        }
        if mask & StyleUnset::Padding.bit() != 0 {
            self.padding = None;
            self.padding_x = None;
            self.padding_y = None;
            self.padding_top = None;
            self.padding_right = None;
            self.padding_bottom = None;
            self.padding_left = None;
            self.padding_inline_start = None;
            self.padding_inline_end = None;
            self.padding_block_start = None;
            self.padding_block_end = None;
        }
        if mask & StyleUnset::Margin.bit() != 0 {
            self.margin = None;
            self.margin_x = None;
            self.margin_y = None;
            self.margin_top = None;
            self.margin_right = None;
            self.margin_bottom = None;
            self.margin_left = None;
            self.margin_inline_start = None;
            self.margin_inline_end = None;
            self.margin_block_start = None;
            self.margin_block_end = None;
            self.margin_left_auto = None;
            self.margin_right_auto = None;
            self.margin_top_auto = None;
            self.margin_bottom_auto = None;
        }
        if mask & StyleUnset::Background.bit() != 0 {
            self.background = None;
        }
        if mask & StyleUnset::Foreground.bit() != 0 {
            self.foreground = None;
        }
        if mask & StyleUnset::BorderColor.bit() != 0 {
            self.border_color = None;
        }
        if mask & StyleUnset::BorderWidth.bit() != 0 {
            self.border_width = None;
            self.border_top = None;
            self.border_right = None;
            self.border_bottom = None;
            self.border_left = None;
            self.border_inline_start = None;
            self.border_inline_end = None;
            self.border_block_start = None;
            self.border_block_end = None;
        }
        if mask & StyleUnset::Radius.bit() != 0 {
            self.radius = None;
            self.radius_tl = None;
            self.radius_tr = None;
            self.radius_br = None;
            self.radius_bl = None;
            self.radius_ss = None;
            self.radius_se = None;
            self.radius_es = None;
            self.radius_ee = None;
        }
        if mask & StyleUnset::FontSize.bit() != 0 {
            self.font_size = None;
        }
        if mask & StyleUnset::Spacing.bit() != 0 {
            self.letter_spacing = None;
            self.word_spacing = None;
        }
        if mask & StyleUnset::Gap.bit() != 0 {
            self.gap = None;
            self.row_gap = None;
            self.column_gap = None;
        }
        if mask & StyleUnset::Overflow.bit() != 0 {
            self.overflow_x = None;
            self.overflow_y = None;
        }
        if mask & StyleUnset::ZIndex.bit() != 0 {
            self.z_index = None;
        }
        if mask & StyleUnset::Opacity.bit() != 0 {
            self.opacity = None;
        }
        self
    }

    /// Drop unset bits whose group ended up set again.
    pub const fn prune_unset_mask(mut self) -> Style {
        if self.width.is_some() {
            self.unset_mask &= !StyleUnset::Width.bit();
        }
        if self.height.is_some() {
            self.unset_mask &= !StyleUnset::Height.bit();
        }
        if self.min_width.is_some() || self.min_height.is_some() {
            self.unset_mask &= !StyleUnset::MinSize.bit();
        }
        if self.max_width.is_some() || self.max_height.is_some() {
            self.unset_mask &= !StyleUnset::MaxSize.bit();
        }
        if self.padding.is_some()
            || self.padding_x.is_some()
            || self.padding_y.is_some()
            || self.padding_top.is_some()
            || self.padding_right.is_some()
            || self.padding_bottom.is_some()
            || self.padding_left.is_some()
            || self.padding_inline_start.is_some()
            || self.padding_inline_end.is_some()
            || self.padding_block_start.is_some()
            || self.padding_block_end.is_some()
        {
            self.unset_mask &= !StyleUnset::Padding.bit();
        }
        if self.margin.is_some()
            || self.margin_x.is_some()
            || self.margin_y.is_some()
            || self.margin_top.is_some()
            || self.margin_right.is_some()
            || self.margin_bottom.is_some()
            || self.margin_left.is_some()
            || self.margin_inline_start.is_some()
            || self.margin_inline_end.is_some()
            || self.margin_block_start.is_some()
            || self.margin_block_end.is_some()
            || self.margin_left_auto.is_some()
            || self.margin_right_auto.is_some()
            || self.margin_top_auto.is_some()
            || self.margin_bottom_auto.is_some()
        {
            self.unset_mask &= !StyleUnset::Margin.bit();
        }
        if self.background.is_some() {
            self.unset_mask &= !StyleUnset::Background.bit();
        }
        if self.foreground.is_some() {
            self.unset_mask &= !StyleUnset::Foreground.bit();
        }
        if self.border_color.is_some() {
            self.unset_mask &= !StyleUnset::BorderColor.bit();
        }
        if self.border_width.is_some()
            || self.border_top.is_some()
            || self.border_right.is_some()
            || self.border_bottom.is_some()
            || self.border_left.is_some()
            || self.border_inline_start.is_some()
            || self.border_inline_end.is_some()
            || self.border_block_start.is_some()
            || self.border_block_end.is_some()
        {
            self.unset_mask &= !StyleUnset::BorderWidth.bit();
        }
        if self.radius.is_some()
            || self.radius_tl.is_some()
            || self.radius_tr.is_some()
            || self.radius_br.is_some()
            || self.radius_bl.is_some()
            || self.radius_ss.is_some()
            || self.radius_se.is_some()
            || self.radius_es.is_some()
            || self.radius_ee.is_some()
        {
            self.unset_mask &= !StyleUnset::Radius.bit();
        }
        if self.font_size.is_some() {
            self.unset_mask &= !StyleUnset::FontSize.bit();
        }
        if self.letter_spacing.is_some() || self.word_spacing.is_some() {
            self.unset_mask &= !StyleUnset::Spacing.bit();
        }
        if self.gap.is_some() || self.row_gap.is_some() || self.column_gap.is_some() {
            self.unset_mask &= !StyleUnset::Gap.bit();
        }
        if self.overflow_x.is_some() || self.overflow_y.is_some() {
            self.unset_mask &= !StyleUnset::Overflow.bit();
        }
        if self.z_index.is_some() {
            self.unset_mask &= !StyleUnset::ZIndex.bit();
        }
        if self.opacity.is_some() {
            self.unset_mask &= !StyleUnset::Opacity.bit();
        }
        self
    }

    /// Explicitly unset a property group: lower-precedence values
    /// do not resurface (deterministic reset semantics).
    #[must_use]
    pub const fn unset(mut self, prop: StyleUnset) -> Style {
        self.unset_mask |= prop.bit();
        self.apply_unset_mask(prop.bit())
    }

    /// Scroll-target margin on all sides (logical px).
    #[must_use]
    pub const fn scroll_margin(mut self, value: f32) -> Style {
        let len = StyleLength::Px(px(value));
        self.scroll_margin_top = Some(len);
        self.scroll_margin_right = Some(len);
        self.scroll_margin_bottom = Some(len);
        self.scroll_margin_left = Some(len);
        self
    }

    /// Scroll-target margin top (logical px).
    #[must_use]
    pub const fn scroll_margin_top(mut self, value: f32) -> Style {
        self.scroll_margin_top = Some(StyleLength::Px(px(value)));
        self
    }

    /// Scroll-target margin right (logical px).
    #[must_use]
    pub const fn scroll_margin_right(mut self, value: f32) -> Style {
        self.scroll_margin_right = Some(StyleLength::Px(px(value)));
        self
    }

    /// Scroll-target margin bottom (logical px).
    #[must_use]
    pub const fn scroll_margin_bottom(mut self, value: f32) -> Style {
        self.scroll_margin_bottom = Some(StyleLength::Px(px(value)));
        self
    }

    /// Scroll-target margin left (logical px).
    #[must_use]
    pub const fn scroll_margin_left(mut self, value: f32) -> Style {
        self.scroll_margin_left = Some(StyleLength::Px(px(value)));
        self
    }

    /// Whether no field is set.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.background.is_none()
            && self.foreground.is_none()
            && self.border_color.is_none()
            && self.border_width.is_none()
            && self.border_top.is_none()
            && self.border_right.is_none()
            && self.border_bottom.is_none()
            && self.border_left.is_none()
            && self.radius.is_none()
            && self.radius_tl.is_none()
            && self.radius_tr.is_none()
            && self.radius_br.is_none()
            && self.radius_bl.is_none()
            && self.padding.is_none()
            && self.padding_x.is_none()
            && self.padding_y.is_none()
            && self.padding_top.is_none()
            && self.padding_right.is_none()
            && self.padding_bottom.is_none()
            && self.padding_left.is_none()
            && self.margin.is_none()
            && self.margin_x.is_none()
            && self.margin_y.is_none()
            && self.margin_top.is_none()
            && self.margin_right.is_none()
            && self.margin_bottom.is_none()
            && self.margin_left.is_none()
            && self.gap.is_none()
            && self.row_gap.is_none()
            && self.column_gap.is_none()
            && self.width.is_none()
            && self.height.is_none()
            && self.min_width.is_none()
            && self.min_height.is_none()
            && self.max_width.is_none()
            && self.max_height.is_none()
            && self.aspect_ratio.is_none()
            && self.font_family.is_none()
            && self.font_size.is_none()
            && self.font_weight.is_none()
            && self.font_style.is_none()
            && self.line_height.is_none()
            && self.text_align.is_none()
            && self.underline.is_none()
            && self.strikethrough.is_none()
            && self.opacity.is_none()
            && self.overflow_x.is_none()
            && self.overflow_y.is_none()
            && self.cursor.is_none()
            && self.shadow.is_none()
            && self.visible.is_none()
    }

    /// Background colour.
    #[must_use]
    pub const fn bg(mut self, color: StyleColor) -> Style {
        self.background = Some(color);
        self
    }

    /// Foreground (text) colour.
    #[must_use]
    pub const fn text_color(mut self, color: StyleColor) -> Style {
        self.foreground = Some(color);
        self
    }

    /// Foreground alias matching GPUI naming.
    #[must_use]
    pub const fn foreground(self, color: StyleColor) -> Style {
        self.text_color(color)
    }

    /// Focus-style ring: border width + colour (GPUI 0.2.2 has no
    /// separate ring property; this is the border-based equivalent).
    #[must_use]
    pub const fn ring(mut self, width: f32, color: StyleColor) -> Style {
        self.border_width = Some(px(width));
        self.border_color = Some(color);
        self
    }

    /// Border colour.
    #[must_use]
    pub const fn border_color(mut self, color: StyleColor) -> Style {
        self.border_color = Some(color);
        self
    }

    /// Background from a palette colour (const-friendly).
    #[must_use]
    pub const fn bg_palette(self, color: Color) -> Style {
        self.bg(StyleColor::Palette(color.family, color.shade))
    }

    /// Foreground from a palette colour (const-friendly).
    #[must_use]
    pub const fn text_palette(self, color: Color) -> Style {
        self.text_color(StyleColor::Palette(color.family, color.shade))
    }

    /// Border colour from a palette colour (const-friendly).
    #[must_use]
    pub const fn border_palette(self, color: Color) -> Style {
        self.border_color(StyleColor::Palette(color.family, color.shade))
    }

    /// Background from a semantic role (const-friendly).
    #[must_use]
    pub const fn bg_semantic(self, role: SemanticColor) -> Style {
        self.bg(StyleColor::Semantic(role))
    }

    /// Foreground from a semantic role (const-friendly).
    #[must_use]
    pub const fn text_semantic(self, role: SemanticColor) -> Style {
        self.text_color(StyleColor::Semantic(role))
    }

    /// Border colour from a semantic role (const-friendly).
    #[must_use]
    pub const fn border_semantic(self, role: SemanticColor) -> Style {
        self.border_color(StyleColor::Semantic(role))
    }

    /// Uniform border width (logical px).
    #[must_use]
    pub const fn border_width(mut self, value: f32) -> Style {
        self.border_width = Some(px(value));
        self
    }

    /// Uniform corner radius (logical px).
    #[must_use]
    pub const fn rounded(mut self, value: f32) -> Style {
        self.radius = Some(px(value));
        self
    }

    /// Top-left corner radius (logical px).
    #[must_use]
    pub const fn rounded_tl(mut self, value: f32) -> Style {
        self.radius_tl = Some(px(value));
        self
    }

    /// Top-right corner radius (logical px).
    #[must_use]
    pub const fn rounded_tr(mut self, value: f32) -> Style {
        self.radius_tr = Some(px(value));
        self
    }

    /// Bottom-right corner radius (logical px).
    #[must_use]
    pub const fn rounded_br(mut self, value: f32) -> Style {
        self.radius_br = Some(px(value));
        self
    }

    /// Bottom-left corner radius (logical px).
    #[must_use]
    pub const fn rounded_bl(mut self, value: f32) -> Style {
        self.radius_bl = Some(px(value));
        self
    }

    /// Padding on all sides (logical px).
    #[must_use]
    pub const fn p(mut self, value: f32) -> Style {
        self.padding = Some(px(value.max(0.0)));
        self
    }

    /// Horizontal padding (logical px).
    #[must_use]
    pub const fn px(mut self, value: f32) -> Style {
        self.padding_x = Some(px(value.max(0.0)));
        self
    }

    /// Vertical padding (logical px).
    #[must_use]
    pub const fn py(mut self, value: f32) -> Style {
        self.padding_y = Some(px(value.max(0.0)));
        self
    }

    /// Top padding (logical px).
    #[must_use]
    pub const fn pt(mut self, value: f32) -> Style {
        self.padding_top = Some(px(value.max(0.0)));
        self
    }

    /// Right padding (logical px).
    #[must_use]
    pub const fn pr(mut self, value: f32) -> Style {
        self.padding_right = Some(px(value.max(0.0)));
        self
    }

    /// Bottom padding (logical px).
    #[must_use]
    pub const fn pb(mut self, value: f32) -> Style {
        self.padding_bottom = Some(px(value.max(0.0)));
        self
    }

    /// Left padding (logical px).
    #[must_use]
    pub const fn pl(mut self, value: f32) -> Style {
        self.padding_left = Some(px(value.max(0.0)));
        self
    }

    /// Margin on all sides (logical px).
    #[must_use]
    pub const fn m(mut self, value: f32) -> Style {
        self.margin = Some(px(value));
        self
    }

    /// Horizontal margin (logical px).
    #[must_use]
    pub const fn mx(mut self, value: f32) -> Style {
        self.margin_x = Some(px(value));
        self
    }

    /// Vertical margin (logical px).
    #[must_use]
    pub const fn my(mut self, value: f32) -> Style {
        self.margin_y = Some(px(value));
        self
    }

    /// Top margin (logical px).
    #[must_use]
    pub const fn mt(mut self, value: f32) -> Style {
        self.margin_top = Some(px(value));
        self
    }

    /// Right margin (logical px).
    #[must_use]
    pub const fn mr(mut self, value: f32) -> Style {
        self.margin_right = Some(px(value));
        self
    }

    /// Bottom margin (logical px).
    #[must_use]
    pub const fn mb(mut self, value: f32) -> Style {
        self.margin_bottom = Some(px(value));
        self
    }

    /// Left margin (logical px).
    #[must_use]
    pub const fn ml(mut self, value: f32) -> Style {
        self.margin_left = Some(px(value));
        self
    }

    /// Gap between items on both axes (logical px).
    #[must_use]
    pub const fn gap(mut self, value: f32) -> Style {
        self.gap = Some(px(value));
        self
    }

    /// Row gap (logical px).
    #[must_use]
    pub const fn row_gap(mut self, value: f32) -> Style {
        self.row_gap = Some(px(value));
        self
    }

    /// Column gap (logical px).
    #[must_use]
    pub const fn column_gap(mut self, value: f32) -> Style {
        self.column_gap = Some(px(value));
        self
    }

    /// Width (logical px).
    #[must_use]
    pub const fn w(mut self, value: f32) -> Style {
        self.width = Some(StyleLength::Px(px(value)));
        self
    }

    /// Height (logical px).
    #[must_use]
    pub const fn h(mut self, value: f32) -> Style {
        self.height = Some(StyleLength::Px(px(value)));
        self
    }

    /// Width as a fraction of the parent (1.0 = full).
    #[must_use]
    pub const fn w_percent(mut self, fraction: f32) -> Style {
        self.width = Some(StyleLength::Percent(fraction));
        self
    }

    /// Height as a fraction of the parent (1.0 = full).
    #[must_use]
    pub const fn h_percent(mut self, fraction: f32) -> Style {
        self.height = Some(StyleLength::Percent(fraction));
        self
    }

    /// Full size (100% × 100%).
    #[must_use]
    pub const fn size_full(self) -> Style {
        self.w_percent(1.0).h_percent(1.0)
    }

    /// Width from any [`StyleLength`] (px/rem/percent/auto).
    #[must_use]
    pub const fn w_length(mut self, value: StyleLength) -> Style {
        self.width = Some(value);
        self
    }

    /// Height from any [`StyleLength`].
    #[must_use]
    pub const fn h_length(mut self, value: StyleLength) -> Style {
        self.height = Some(value);
        self
    }

    /// Width and height from [`StyleLength`]s.
    #[must_use]
    pub const fn size_length(self, width: StyleLength, height: StyleLength) -> Style {
        self.w_length(width).h_length(height)
    }

    /// Width in rems.
    #[must_use]
    pub const fn w_rem(mut self, value: f32) -> Style {
        self.width = Some(StyleLength::Rems(Rems(value)));
        self
    }

    /// Height in rems.
    #[must_use]
    pub const fn h_rem(mut self, value: f32) -> Style {
        self.height = Some(StyleLength::Rems(Rems(value)));
        self
    }

    /// Automatic width (clears an inherited definite width).
    #[must_use]
    pub const fn w_auto(mut self) -> Style {
        self.width = Some(StyleLength::Auto);
        self
    }

    /// Automatic height (clears an inherited definite height).
    #[must_use]
    pub const fn h_auto(mut self) -> Style {
        self.height = Some(StyleLength::Auto);
        self
    }

    /// Automatic size on both axes.
    #[must_use]
    pub const fn size_auto(self) -> Style {
        self.w_auto().h_auto()
    }

    /// Minimum width from any [`StyleLength`].
    #[must_use]
    pub const fn min_w_length(mut self, value: StyleLength) -> Style {
        self.min_width = Some(value);
        self
    }

    /// Minimum height from any [`StyleLength`].
    #[must_use]
    pub const fn min_h_length(mut self, value: StyleLength) -> Style {
        self.min_height = Some(value);
        self
    }

    /// Maximum width from any [`StyleLength`].
    #[must_use]
    pub const fn max_w_length(mut self, value: StyleLength) -> Style {
        self.max_width = Some(value);
        self
    }

    /// Maximum height from any [`StyleLength`].
    #[must_use]
    pub const fn max_h_length(mut self, value: StyleLength) -> Style {
        self.max_height = Some(value);
        self
    }

    /// Minimum width (logical px).
    #[must_use]
    pub const fn min_w(mut self, value: f32) -> Style {
        self.min_width = Some(StyleLength::Px(px(value)));
        self
    }

    /// Minimum height (logical px).
    #[must_use]
    pub const fn min_h(mut self, value: f32) -> Style {
        self.min_height = Some(StyleLength::Px(px(value)));
        self
    }

    /// Maximum width (logical px).
    #[must_use]
    pub const fn max_w(mut self, value: f32) -> Style {
        self.max_width = Some(StyleLength::Px(px(value)));
        self
    }

    /// Maximum height (logical px).
    #[must_use]
    pub const fn max_h(mut self, value: f32) -> Style {
        self.max_height = Some(StyleLength::Px(px(value)));
        self
    }

    /// Aspect ratio (width / height).
    #[must_use]
    pub const fn aspect_ratio(mut self, ratio: f32) -> Style {
        self.aspect_ratio = Some(ratio);
        self
    }

    /// Font family name.
    #[must_use]
    pub const fn font_family(mut self, family: &'static str) -> Style {
        self.font_family = Some(family);
        self
    }

    /// Font size (logical px).
    #[must_use]
    pub const fn font_size(mut self, value: f32) -> Style {
        self.font_size = Some(px(value));
        self
    }

    /// Font weight.
    #[must_use]
    pub const fn font_weight(mut self, weight: Weight) -> Style {
        self.font_weight = Some(weight);
        self
    }

    /// Font style.
    #[must_use]
    pub const fn font_style(mut self, style: StyleFontStyle) -> Style {
        self.font_style = Some(style);
        self
    }

    /// Line height (logical px).
    #[must_use]
    pub const fn line_height(mut self, value: f32) -> Style {
        self.line_height = Some(px(value));
        self
    }

    /// Text alignment.
    #[must_use]
    pub const fn text_align(mut self, align: TextAlign) -> Style {
        self.text_align = Some(align);
        self
    }

    /// Underline decoration on/off.
    #[must_use]
    pub const fn underline(mut self, enabled: bool) -> Style {
        self.underline = Some(enabled);
        self
    }

    /// Strikethrough decoration on/off.
    #[must_use]
    pub const fn strikethrough(mut self, enabled: bool) -> Style {
        self.strikethrough = Some(enabled);
        self
    }

    /// Opacity multiplier (clamped to 0.0–1.0 at apply time).
    #[must_use]
    pub const fn opacity(mut self, value: f32) -> Style {
        self.opacity = Some(value);
        self
    }

    /// Horizontal overflow behaviour.
    #[must_use]
    pub const fn overflow_x(mut self, overflow: StyleOverflow) -> Style {
        self.overflow_x = Some(overflow);
        self
    }

    /// Vertical overflow behaviour.
    #[must_use]
    pub const fn overflow_y(mut self, overflow: StyleOverflow) -> Style {
        self.overflow_y = Some(overflow);
        self
    }

    /// Mouse cursor.
    #[must_use]
    pub const fn cursor(mut self, cursor: CursorStyle) -> Style {
        self.cursor = Some(cursor);
        self
    }

    /// Shadow token level.
    #[must_use]
    pub const fn shadow(mut self, level: ShadowLevel) -> Style {
        self.shadow = Some(level);
        self
    }

    /// Visibility flag (`false` hides the element).
    #[must_use]
    pub const fn visible(mut self, visible: bool) -> Style {
        self.visible = Some(visible);
        self
    }

    /// CSS-like visibility (wins over `visible`).
    #[must_use]
    pub const fn visibility(mut self, visibility: StyleVisibility) -> Style {
        self.visibility = Some(visibility);
        self
    }

    /// Relative positioning (default): offsets shift the painted
    /// box without affecting siblings.
    #[must_use]
    pub const fn relative(mut self) -> Style {
        self.position = Some(StylePosition::Relative);
        self
    }

    /// Absolute positioning: removed from flow, placed by insets
    /// against the nearest positioned ancestor.
    #[must_use]
    pub const fn absolute(mut self) -> Style {
        self.position = Some(StylePosition::Absolute);
        self
    }

    /// Top inset (logical px; negative allowed).
    #[must_use]
    pub const fn top(mut self, value: f32) -> Style {
        self.inset_top = Some(StyleLength::Px(px(value)));
        self
    }

    /// Right inset (logical px; negative allowed).
    #[must_use]
    pub const fn right(mut self, value: f32) -> Style {
        self.inset_right = Some(StyleLength::Px(px(value)));
        self
    }

    /// Bottom inset (logical px; negative allowed).
    #[must_use]
    pub const fn bottom(mut self, value: f32) -> Style {
        self.inset_bottom = Some(StyleLength::Px(px(value)));
        self
    }

    /// Left inset (logical px; negative allowed).
    #[must_use]
    pub const fn left(mut self, value: f32) -> Style {
        self.inset_left = Some(StyleLength::Px(px(value)));
        self
    }

    /// All insets (logical px; negative allowed).
    #[must_use]
    pub const fn inset(self, value: f32) -> Style {
        self.top(value).right(value).bottom(value).left(value)
    }

    /// Horizontal insets (logical px).
    #[must_use]
    pub const fn inset_x(self, value: f32) -> Style {
        self.left(value).right(value)
    }

    /// Vertical insets (logical px).
    #[must_use]
    pub const fn inset_y(self, value: f32) -> Style {
        self.top(value).bottom(value)
    }

    /// Logical inline-start margin (left under LTR; physical
    /// `ml` wins when both are set).
    #[must_use]
    pub const fn ms(mut self, value: f32) -> Style {
        self.margin_inline_start = Some(px(value));
        self
    }

    /// Logical inline-end margin (right under LTR).
    #[must_use]
    pub const fn me(mut self, value: f32) -> Style {
        self.margin_inline_end = Some(px(value));
        self
    }

    /// Logical inline-start padding (left under LTR; negative
    /// values clamp to 0 — padding cannot be negative).
    #[must_use]
    pub const fn ps(mut self, value: f32) -> Style {
        self.padding_inline_start = Some(px(value.max(0.0)));
        self
    }

    /// Logical inline-end padding (right under LTR).
    #[must_use]
    pub const fn pe(mut self, value: f32) -> Style {
        self.padding_inline_end = Some(px(value.max(0.0)));
        self
    }

    /// Whitespace handling (Normal/Nowrap — GPUI's supported set).
    #[must_use]
    pub const fn white_space(mut self, white_space: StyleWhiteSpace) -> Style {
        self.white_space = Some(white_space);
        self
    }

    /// Maximum displayed lines before truncation.
    #[must_use]
    pub const fn line_clamp(mut self, lines: usize) -> Style {
        self.line_clamp = Some(if lines == 0 { 1 } else { lines });
        self
    }

    /// Text truncation mode.
    #[must_use]
    pub const fn text_overflow(mut self, overflow: StyleTextOverflow) -> Style {
        self.text_overflow = Some(overflow);
        self
    }

    /// Visual text transform (display text only).
    #[must_use]
    pub const fn text_transform(mut self, transform: TextTransform) -> Style {
        self.text_transform = Some(transform);
        self
    }

    /// First-line text indent (logical px; consumed by Label).
    #[must_use]
    pub const fn text_indent(mut self, value: f32) -> Style {
        self.text_indent = Some(px(value));
        self
    }

    /// Whether text selection interactions are enabled.
    #[must_use]
    pub const fn user_select(mut self, enabled: bool) -> Style {
        self.user_select = Some(enabled);
        self
    }

    /// Pointer-events policy (see `StylePointerEvents`).
    #[must_use]
    pub const fn pointer_events(mut self, events: StylePointerEvents) -> Style {
        self.pointer_events = Some(events);
        self
    }

    /// Fixed positioning (viewport-pinned via PlainUI's fixed
    /// elements; absolute fallback on raw GPUI elements).
    #[must_use]
    pub const fn fixed(mut self) -> Style {
        self.position = Some(StylePosition::Fixed);
        self
    }

    /// Sticky positioning (scroll-pinned via PlainUI's sticky
    /// elements; relative fallback on raw GPUI elements).
    #[must_use]
    pub const fn sticky(mut self) -> Style {
        self.position = Some(StylePosition::Sticky);
        self
    }

    /// Static positioning (in flow; insets ignored).
    #[must_use]
    pub const fn position_static(mut self) -> Style {
        self.position = Some(StylePosition::Static);
        self
    }

    /// Explicit stacking level (negative allowed).
    #[must_use]
    pub const fn z_index(mut self, value: i32) -> Style {
        self.z_index = Some(value);
        self
    }

    /// Automatic stacking (source order).
    #[must_use]
    pub const fn z_auto(mut self) -> Style {
        self.z_index = None;
        self
    }

    /// Named stacking layer (shared layer policy).
    #[must_use]
    pub const fn layer(mut self, layer: StackingLayer) -> Style {
        self.z_index = Some(layer.z());
        self
    }

    /// Layout direction for logical-property resolution in this
    /// subtree (consumed by PlainUI containers).
    #[must_use]
    pub const fn direction(mut self, direction: StyleDirection) -> Style {
        self.direction = Some(direction);
        self
    }

    /// Logical inline-start inset (left under LTR, right under RTL).
    #[must_use]
    pub const fn inset_inline_start(mut self, value: f32) -> Style {
        self.inset_inline_start = Some(StyleLength::Px(px(value)));
        self
    }

    /// Logical inline-end inset.
    #[must_use]
    pub const fn inset_inline_end(mut self, value: f32) -> Style {
        self.inset_inline_end = Some(StyleLength::Px(px(value)));
        self
    }

    /// Both logical inline insets.
    #[must_use]
    pub const fn inset_inline(self, value: f32) -> Style {
        self.inset_inline_start(value).inset_inline_end(value)
    }

    /// Logical block-start inset (top).
    #[must_use]
    pub const fn inset_block_start(mut self, value: f32) -> Style {
        self.inset_block_start = Some(StyleLength::Px(px(value)));
        self
    }

    /// Logical block-end inset (bottom).
    #[must_use]
    pub const fn inset_block_end(mut self, value: f32) -> Style {
        self.inset_block_end = Some(StyleLength::Px(px(value)));
        self
    }

    /// Both logical block insets.
    #[must_use]
    pub const fn inset_block(self, value: f32) -> Style {
        self.inset_block_start(value).inset_block_end(value)
    }

    /// Logical block-start margin (top).
    #[must_use]
    pub const fn mtb(mut self, value: f32) -> Style {
        self.margin_block_start = Some(px(value));
        self
    }

    /// Logical block-end margin (bottom).
    #[must_use]
    pub const fn mbb(mut self, value: f32) -> Style {
        self.margin_block_end = Some(px(value));
        self
    }

    /// Logical block margins (both ends).
    #[must_use]
    pub const fn margin_block(self, value: f32) -> Style {
        self.mtb(value).mbb(value)
    }

    /// Logical inline margins (both ends).
    #[must_use]
    pub const fn margin_inline(self, value: f32) -> Style {
        self.ms(value).me(value)
    }

    /// Logical block-start padding (top; negatives clamp to 0).
    #[must_use]
    pub const fn ptb(mut self, value: f32) -> Style {
        self.padding_block_start = Some(px(value.max(0.0)));
        self
    }

    /// Logical block-end padding (bottom).
    #[must_use]
    pub const fn pbk(mut self, value: f32) -> Style {
        self.padding_block_end = Some(px(value.max(0.0)));
        self
    }

    /// Logical block paddings (both ends).
    #[must_use]
    pub const fn padding_block(self, value: f32) -> Style {
        self.ptb(value).pbk(value)
    }

    /// Logical inline paddings (both ends).
    #[must_use]
    pub const fn padding_inline(self, value: f32) -> Style {
        self.ps(value).pe(value)
    }

    /// Logical inline-start border width.
    #[must_use]
    pub const fn border_inline_start(mut self, value: f32) -> Style {
        self.border_inline_start = Some(px(value.max(0.0)));
        self
    }

    /// Logical inline-end border width.
    #[must_use]
    pub const fn border_inline_end(mut self, value: f32) -> Style {
        self.border_inline_end = Some(px(value.max(0.0)));
        self
    }

    /// Logical block-start border width (top).
    #[must_use]
    pub const fn border_block_start(mut self, value: f32) -> Style {
        self.border_block_start = Some(px(value.max(0.0)));
        self
    }

    /// Logical block-end border width (bottom).
    #[must_use]
    pub const fn border_block_end(mut self, value: f32) -> Style {
        self.border_block_end = Some(px(value.max(0.0)));
        self
    }

    /// Start-start corner radius (top-left under LTR).
    #[must_use]
    pub const fn radius_ss(mut self, value: f32) -> Style {
        self.radius_ss = Some(px(value.max(0.0)));
        self
    }

    /// Start-end corner radius (top-right under LTR).
    #[must_use]
    pub const fn radius_se(mut self, value: f32) -> Style {
        self.radius_se = Some(px(value.max(0.0)));
        self
    }

    /// End-start corner radius (bottom-left under LTR).
    #[must_use]
    pub const fn radius_es(mut self, value: f32) -> Style {
        self.radius_es = Some(px(value.max(0.0)));
        self
    }

    /// End-end corner radius (bottom-right under LTR).
    #[must_use]
    pub const fn radius_ee(mut self, value: f32) -> Style {
        self.radius_ee = Some(px(value.max(0.0)));
        self
    }

    /// Automatic left margin (absorbs free space).
    #[must_use]
    pub const fn ml_auto(mut self) -> Style {
        self.margin_left_auto = Some(true);
        self
    }

    /// Automatic right margin.
    #[must_use]
    pub const fn mr_auto(mut self) -> Style {
        self.margin_right_auto = Some(true);
        self
    }

    /// Automatic horizontal margins (centering in rows).
    #[must_use]
    pub const fn mx_auto(self) -> Style {
        self.ml_auto().mr_auto()
    }

    /// Automatic top margin.
    #[must_use]
    pub const fn mt_auto(mut self) -> Style {
        self.margin_top_auto = Some(true);
        self
    }

    /// Automatic bottom margin.
    #[must_use]
    pub const fn mb_auto(mut self) -> Style {
        self.margin_bottom_auto = Some(true);
        self
    }

    /// Automatic vertical margins.
    #[must_use]
    pub const fn my_auto(self) -> Style {
        self.mt_auto().mb_auto()
    }

    /// Automatic margins on all sides.
    #[must_use]
    pub const fn margin_auto(self) -> Style {
        self.mx_auto().my_auto()
    }

    /// Width as a percentage of the viewport width (`50` = 50vw).
    #[must_use]
    pub const fn w_vw(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ViewportWidth(percent / 100.0));
        self
    }

    /// Height as a percentage of the viewport height.
    #[must_use]
    pub const fn h_vh(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ViewportHeight(percent / 100.0));
        self
    }

    /// Width as a percentage of the smaller viewport axis.
    #[must_use]
    pub const fn w_vmin(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ViewportMin(percent / 100.0));
        self
    }

    /// Height as a percentage of the smaller viewport axis.
    #[must_use]
    pub const fn h_vmin(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ViewportMin(percent / 100.0));
        self
    }

    /// Width as a percentage of the larger viewport axis.
    #[must_use]
    pub const fn w_vmax(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ViewportMax(percent / 100.0));
        self
    }

    /// Height as a percentage of the larger viewport axis.
    #[must_use]
    pub const fn h_vmax(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ViewportMax(percent / 100.0));
        self
    }

    /// Width as a percentage of the nearest container's width.
    #[must_use]
    pub const fn w_cqw(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ContainerWidth(percent / 100.0));
        self
    }

    /// Height as a percentage of the nearest container's height.
    #[must_use]
    pub const fn h_cqh(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ContainerHeight(percent / 100.0));
        self
    }

    /// Width as a percentage of the smaller container axis.
    #[must_use]
    pub const fn w_cqmin(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ContainerMin(percent / 100.0));
        self
    }

    /// Height as a percentage of the smaller container axis.
    #[must_use]
    pub const fn h_cqmin(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ContainerMin(percent / 100.0));
        self
    }

    /// Width as a percentage of the larger container axis.
    #[must_use]
    pub const fn w_cqmax(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ContainerMax(percent / 100.0));
        self
    }

    /// Height as a percentage of the larger container axis.
    #[must_use]
    pub const fn h_cqmax(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ContainerMax(percent / 100.0));
        self
    }

    /// Width as a percentage of the container's inline size.
    #[must_use]
    pub const fn w_cqi(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ContainerInline(percent / 100.0));
        self
    }

    /// Height as a percentage of the container's block size.
    #[must_use]
    pub const fn h_cqb(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ContainerBlock(percent / 100.0));
        self
    }

    /// Inline size as a percentage of the container inline size.
    #[must_use]
    pub const fn inline_cqi(mut self, percent: f32) -> Style {
        self.width = Some(StyleLength::ContainerInline(percent / 100.0));
        self
    }

    /// Block size as a percentage of the container block size.
    #[must_use]
    pub const fn block_cqb(mut self, percent: f32) -> Style {
        self.height = Some(StyleLength::ContainerBlock(percent / 100.0));
        self
    }

    /// Minimum-content intrinsic width.
    #[must_use]
    pub const fn w_min_content(mut self) -> Style {
        self.width = Some(StyleLength::MinContent);
        self
    }

    /// Minimum-content intrinsic height.
    #[must_use]
    pub const fn h_min_content(mut self) -> Style {
        self.height = Some(StyleLength::MinContent);
        self
    }

    /// Maximum-content intrinsic width.
    #[must_use]
    pub const fn w_max_content(mut self) -> Style {
        self.width = Some(StyleLength::MaxContent);
        self
    }

    /// Maximum-content intrinsic height.
    #[must_use]
    pub const fn h_max_content(mut self) -> Style {
        self.height = Some(StyleLength::MaxContent);
        self
    }

    /// Fit-content width clamped to `limit_px`.
    #[must_use]
    pub const fn w_fit_content(mut self, limit_px: f32) -> Style {
        self.width = Some(StyleLength::FitContent(DefiniteLength::Absolute(
            AbsoluteLength::Pixels(px(limit_px.max(0.0))),
        )));
        self
    }

    /// Fit-content height clamped to `limit_px`.
    #[must_use]
    pub const fn h_fit_content(mut self, limit_px: f32) -> Style {
        self.height = Some(StyleLength::FitContent(DefiniteLength::Absolute(
            AbsoluteLength::Pixels(px(limit_px.max(0.0))),
        )));
        self
    }

    /// Logical inline size (width in horizontal writing).
    #[must_use]
    pub const fn inline_size(mut self, value: StyleLength) -> Style {
        self.width = Some(value);
        self
    }

    /// Logical block size (height in horizontal writing).
    #[must_use]
    pub const fn block_size(mut self, value: StyleLength) -> Style {
        self.height = Some(value);
        self
    }

    /// Minimum logical inline size.
    #[must_use]
    pub const fn min_inline_size(mut self, value: StyleLength) -> Style {
        self.min_width = Some(value);
        self
    }

    /// Maximum logical inline size.
    #[must_use]
    pub const fn max_inline_size(mut self, value: StyleLength) -> Style {
        self.max_width = Some(value);
        self
    }

    /// Minimum logical block size.
    #[must_use]
    pub const fn min_block_size(mut self, value: StyleLength) -> Style {
        self.min_height = Some(value);
        self
    }

    /// Maximum logical block size.
    #[must_use]
    pub const fn max_block_size(mut self, value: StyleLength) -> Style {
        self.max_height = Some(value);
        self
    }

    /// Cross-axis self alignment.
    #[must_use]
    pub const fn align_self(mut self, value: StyleAlignSelf) -> Style {
        self.align_self = Some(value);
        self
    }

    /// Align self to cross-axis start.
    #[must_use]
    pub const fn align_self_start(mut self) -> Style {
        self.align_self = Some(StyleAlignSelf::Start);
        self
    }

    /// Align self to cross-axis end.
    #[must_use]
    pub const fn align_self_end(mut self) -> Style {
        self.align_self = Some(StyleAlignSelf::End);
        self
    }

    /// Align self centered on the cross axis.
    #[must_use]
    pub const fn align_self_center(mut self) -> Style {
        self.align_self = Some(StyleAlignSelf::Center);
        self
    }

    /// Align self stretched on the cross axis.
    #[must_use]
    pub const fn align_self_stretch(mut self) -> Style {
        self.align_self = Some(StyleAlignSelf::Stretch);
        self
    }

    /// Align self on the text baseline.
    #[must_use]
    pub const fn align_self_baseline(mut self) -> Style {
        self.align_self = Some(StyleAlignSelf::Baseline);
        self
    }

    /// Inline-axis self alignment within a grid parent.
    #[must_use]
    pub const fn justify_self(mut self, value: StyleAlignSelf) -> Style {
        self.justify_self = Some(value);
        self
    }

    /// Justify self to inline-start.
    #[must_use]
    pub const fn justify_self_start(mut self) -> Style {
        self.justify_self = Some(StyleAlignSelf::Start);
        self
    }

    /// Justify self to inline-end.
    #[must_use]
    pub const fn justify_self_end(mut self) -> Style {
        self.justify_self = Some(StyleAlignSelf::End);
        self
    }

    /// Justify self centered on the inline axis.
    #[must_use]
    pub const fn justify_self_center(mut self) -> Style {
        self.justify_self = Some(StyleAlignSelf::Center);
        self
    }

    /// Justify self stretched on the inline axis.
    #[must_use]
    pub const fn justify_self_stretch(mut self) -> Style {
        self.justify_self = Some(StyleAlignSelf::Stretch);
        self
    }

    /// Letter spacing (logical px; negative tightens).
    #[must_use]
    pub const fn letter_spacing(mut self, value: f32) -> Style {
        self.letter_spacing = Some(px(value));
        self
    }

    /// Word spacing (logical px; negative tightens).
    #[must_use]
    pub const fn word_spacing(mut self, value: f32) -> Style {
        self.word_spacing = Some(px(value));
        self
    }

    /// Ordered fallback font families (static names; system and
    /// emoji fallback still apply after these).
    #[must_use]
    pub const fn font_fallbacks(mut self, fallbacks: &'static [&'static str]) -> Style {
        self.font_fallbacks = Some(fallbacks);
        self
    }

    /// Offset text shadow.
    #[must_use]
    pub const fn text_shadow(mut self, shadow: StyleTextShadow) -> Style {
        self.text_shadow = Some(shadow);
        self
    }

    /// Overline decoration.
    #[must_use]
    pub const fn overline(mut self, style: StyleUnderline) -> Style {
        self.overline = Some(style);
        self
    }

    /// Explicit underline style (wins over `underline(bool)`).
    #[must_use]
    pub const fn underline_style(mut self, style: StyleUnderline) -> Style {
        self.underline_style = Some(style);
        self
    }

    /// Explicit strikethrough style (wins over the bool).
    #[must_use]
    pub const fn strikethrough_style(mut self, style: StyleStrikethrough) -> Style {
        self.strikethrough_style = Some(style);
        self
    }

    /// Word-breaking behaviour.
    #[must_use]
    pub const fn word_break(mut self, word_break: StyleWordBreak) -> Style {
        self.word_break = Some(word_break);
        self
    }

    /// Overflow on both axes.
    #[must_use]
    pub const fn overflow(self, overflow: StyleOverflow) -> Style {
        self.overflow_x(overflow).overflow_y(overflow)
    }

    /// Reset every field to unspecified (merge identity helpers:
    /// `Style::reset()` keeps nothing; use `merge` to unset a
    /// single property by merging an empty style — fields already
    /// set are kept, per merge semantics).
    #[must_use]
    pub const fn reset() -> Style {
        Style::new()
    }

    /// Apply this style onto a GPUI `Styled` element (or a
    /// `StyleRefinement`, which also implements `Styled`), resolving
    /// colours against `theme`. Only set fields are written.
    pub fn apply<E: Styled>(mut self, mut element: E, theme: &Theme) -> E {
        // Explicit unsets clear their property groups even when
        // this style is applied without a merge.
        self = self.apply_unset_mask(self.unset_mask);
        if let Some(color) = self.background {
            element = element.bg(color.resolve(theme));
        }
        if let Some(color) = self.foreground {
            element = element.text_color(color.resolve(theme));
        }
        if let Some(color) = self.border_color {
            element = element.border_color(color.resolve(theme));
        }
        if let Some(family) = self.font_family {
            element = element.font_family(family.to_owned());
        }
        if let Some(size) = self.font_size {
            element = element.text_size(size);
        }
        if let Some(weight) = self.font_weight {
            element = element.font_weight(weight.to_gpui());
        }
        if self.font_style == Some(StyleFontStyle::Italic) {
            element = element.italic();
        }
        if let Some(height) = self.line_height {
            element = element.line_height(height);
        }
        if let Some(align) = self.text_align {
            element = element.text_align(align);
        }
        match self.underline {
            Some(true) => element = element.underline(),
            Some(false) => element = element.text_decoration_none(),
            None => {}
        }
        if self.strikethrough == Some(true) {
            element.text_style().get_or_insert_default().strikethrough =
                Some(gpui::StrikethroughStyle {
                    thickness: px(1.0),
                    color: None,
                });
        }
        if let Some(opacity) = self.opacity {
            element.style().opacity = Some(opacity.clamp(0.0, 1.0));
        }
        if let Some(cursor) = self.cursor {
            element = element.cursor(cursor);
        }
        if let Some(level) = self.shadow {
            element = element.shadow(theme.tokens.shadow(level, theme.colors.shadow));
        }
        if self.visible == Some(false) {
            element.style().display = Some(Display::None);
        }
        match self.visibility {
            Some(StyleVisibility::Visible) => {
                element.style().visibility = Some(gpui::Visibility::Visible);
            }
            Some(StyleVisibility::Hidden) => {
                element.style().visibility = Some(gpui::Visibility::Hidden);
            }
            Some(StyleVisibility::None) => {
                element.style().display = Some(Display::None);
            }
            None => {}
        }
        match self.position {
            Some(StylePosition::Relative) | Some(StylePosition::Static) => {
                element = element.relative()
            }
            Some(StylePosition::Absolute) => element = element.absolute(),
            Some(StylePosition::Fixed) => element = element.fixed(),
            Some(StylePosition::Sticky) => element = element.sticky(),
            None => {}
        }
        if let Some(z_index) = self.z_index {
            element.style().z_index = Some(z_index);
        }
        if let Some(pointer_events) = self.pointer_events {
            element.style().pointer_events = Some(match pointer_events {
                StylePointerEvents::Auto => gpui::PointerEvents::Auto,
                StylePointerEvents::None => gpui::PointerEvents::None,
            });
        }
        if let Some(justify_self) = self.justify_self.and_then(StyleAlignSelf::to_gpui) {
            element.style().justify_self = Some(justify_self);
        }
        if self.white_space.is_some()
            || self.line_clamp.is_some()
            || self.text_overflow.is_some()
            || self.letter_spacing.is_some()
            || self.word_spacing.is_some()
            || self.font_fallbacks.is_some()
            || self.text_shadow.is_some()
            || self.overline.is_some()
            || self.underline_style.is_some()
            || self.strikethrough_style.is_some()
            || self.word_break.is_some()
        {
            let text_color = self
                .foreground
                .map(|color| color.resolve(theme))
                .unwrap_or_else(|| theme.colors.get(SemanticColor::Foreground));
            let text_style = element.text_style().get_or_insert_default();
            if let Some(white_space) = self.white_space {
                text_style.white_space = Some(white_space.to_gpui());
            }
            if let Some(clamp) = self.line_clamp {
                text_style.line_clamp = Some(clamp);
            }
            if let Some(overflow) = self.text_overflow {
                text_style.text_overflow = Some(gpui::TextOverflow::Truncate(match overflow {
                    StyleTextOverflow::Clip => gpui::SharedString::default(),
                    StyleTextOverflow::Ellipsis => "…".into(),
                }));
            }
            if let Some(spacing) = self.letter_spacing {
                text_style.letter_spacing = Some(spacing);
            }
            if let Some(spacing) = self.word_spacing {
                text_style.word_spacing = Some(spacing);
            }
            if let Some(fallbacks) = self.font_fallbacks {
                text_style.font_fallbacks = Some(gpui::FontFallbacks::from_fonts(
                    fallbacks.iter().map(|name| name.to_string()).collect(),
                ));
            }
            if let Some(shadow) = self.text_shadow {
                text_style.text_shadow = Some(shadow.to_gpui(theme, text_color));
            }
            if let Some(overline) = self.overline {
                text_style.overline = Some(overline.to_gpui(theme, text_color));
            }
            if let Some(underline) = self.underline_style {
                text_style.underline = Some(underline.to_gpui(theme, text_color));
            }
            if let Some(strikethrough) = self.strikethrough_style {
                text_style.strikethrough = Some(strikethrough.to_gpui(theme, text_color));
            }
            if let Some(word_break) = self.word_break {
                text_style.word_break = Some(word_break.to_gpui());
            }
        }

        let style = element.style();
        // Corner radii, border widths, padding, margins, gaps, sizes:
        // set refinement fields directly (side-specific wins over
        // axis wins over uniform).
        // Logical-to-physical mapping for this application
        // (physical properties win over logical ones per corner/side).
        let ltr = inline_start_is_left();
        let (radius_ss_phys, radius_se_phys, radius_es_phys, radius_ee_phys) = if ltr {
            (
                self.radius_ss,
                self.radius_se,
                self.radius_es,
                self.radius_ee,
            )
        } else {
            (
                self.radius_se,
                self.radius_ss,
                self.radius_ee,
                self.radius_es,
            )
        };
        if self.radius.is_some()
            || self.radius_tl.is_some()
            || self.radius_tr.is_some()
            || self.radius_br.is_some()
            || self.radius_bl.is_some()
            || self.radius_ss.is_some()
            || self.radius_se.is_some()
            || self.radius_es.is_some()
            || self.radius_ee.is_some()
        {
            let pick =
                |specific: Option<Pixels>| specific.or(self.radius).map(AbsoluteLength::Pixels);
            style.corner_radii.top_left = pick(self.radius_tl.or(radius_ss_phys));
            style.corner_radii.top_right = pick(self.radius_tr.or(radius_se_phys));
            style.corner_radii.bottom_right = pick(self.radius_br.or(radius_ee_phys));
            style.corner_radii.bottom_left = pick(self.radius_bl.or(radius_es_phys));
        }
        let (border_inline_start_phys, border_inline_end_phys) = if ltr {
            (self.border_inline_start, self.border_inline_end)
        } else {
            (self.border_inline_end, self.border_inline_start)
        };
        if self.border_width.is_some()
            || self.border_top.is_some()
            || self.border_right.is_some()
            || self.border_bottom.is_some()
            || self.border_left.is_some()
            || self.border_inline_start.is_some()
            || self.border_inline_end.is_some()
            || self.border_block_start.is_some()
            || self.border_block_end.is_some()
        {
            let pick = |specific: Option<Pixels>| {
                specific.or(self.border_width).map(AbsoluteLength::Pixels)
            };
            style.border_widths.top = pick(self.border_top.or(self.border_block_start));
            style.border_widths.right = pick(self.border_right.or(border_inline_end_phys));
            style.border_widths.bottom = pick(self.border_bottom.or(self.border_block_end));
            style.border_widths.left = pick(self.border_left.or(border_inline_start_phys));
        }
        let padding_pick = |specific: Option<Pixels>, axis: Option<Pixels>| {
            specific
                .or(axis)
                .or(self.padding)
                .map(|value| DefiniteLength::Absolute(AbsoluteLength::Pixels(value)))
        };
        let (padding_inline_start_phys, padding_inline_end_phys) = if ltr {
            (self.padding_inline_start, self.padding_inline_end)
        } else {
            (self.padding_inline_end, self.padding_inline_start)
        };
        if self.padding.is_some()
            || self.padding_x.is_some()
            || self.padding_y.is_some()
            || self.padding_top.is_some()
            || self.padding_right.is_some()
            || self.padding_bottom.is_some()
            || self.padding_left.is_some()
            || self.padding_inline_start.is_some()
            || self.padding_inline_end.is_some()
            || self.padding_block_start.is_some()
            || self.padding_block_end.is_some()
        {
            style.padding = gpui::EdgesRefinement {
                top: padding_pick(
                    self.padding_top.or(self.padding_block_start),
                    self.padding_y,
                ),
                right: padding_pick(
                    self.padding_right.or(padding_inline_end_phys),
                    self.padding_x,
                ),
                bottom: padding_pick(
                    self.padding_bottom.or(self.padding_block_end),
                    self.padding_y,
                ),
                left: padding_pick(
                    self.padding_left.or(padding_inline_start_phys),
                    self.padding_x,
                ),
            };
        }
        let margin_pick = |specific: Option<Pixels>, axis: Option<Pixels>| {
            specific
                .or(axis)
                .or(self.margin)
                .map(|value| DefiniteLength::Absolute(AbsoluteLength::Pixels(value)).into())
        };
        let (margin_inline_start_phys, margin_inline_end_phys) = if ltr {
            (self.margin_inline_start, self.margin_inline_end)
        } else {
            (self.margin_inline_end, self.margin_inline_start)
        };
        if self.margin.is_some()
            || self.margin_x.is_some()
            || self.margin_y.is_some()
            || self.margin_top.is_some()
            || self.margin_right.is_some()
            || self.margin_bottom.is_some()
            || self.margin_left.is_some()
            || self.margin_inline_start.is_some()
            || self.margin_inline_end.is_some()
            || self.margin_block_start.is_some()
            || self.margin_block_end.is_some()
            || self.margin_left_auto == Some(true)
            || self.margin_right_auto == Some(true)
            || self.margin_top_auto == Some(true)
            || self.margin_bottom_auto == Some(true)
        {
            style.margin = gpui::EdgesRefinement {
                top: margin_pick(self.margin_top.or(self.margin_block_start), self.margin_y),
                right: margin_pick(self.margin_right.or(margin_inline_end_phys), self.margin_x),
                bottom: margin_pick(self.margin_bottom.or(self.margin_block_end), self.margin_y),
                left: margin_pick(self.margin_left.or(margin_inline_start_phys), self.margin_x),
            };
            if self.margin_left_auto == Some(true) {
                style.margin.left = Some(gpui::Length::Auto);
            }
            if self.margin_right_auto == Some(true) {
                style.margin.right = Some(gpui::Length::Auto);
            }
            if self.margin_top_auto == Some(true) {
                style.margin.top = Some(gpui::Length::Auto);
            }
            if self.margin_bottom_auto == Some(true) {
                style.margin.bottom = Some(gpui::Length::Auto);
            }
        }
        if self.position != Some(StylePosition::Static)
            && (self.inset_top.is_some()
                || self.inset_right.is_some()
                || self.inset_bottom.is_some()
                || self.inset_left.is_some()
                || self.inset_inline_start.is_some()
                || self.inset_inline_end.is_some()
                || self.inset_block_start.is_some()
                || self.inset_block_end.is_some())
        {
            let (inset_inline_start_phys, inset_inline_end_phys) = if ltr {
                (self.inset_inline_start, self.inset_inline_end)
            } else {
                (self.inset_inline_end, self.inset_inline_start)
            };
            style.inset = gpui::EdgesRefinement {
                top: self
                    .inset_top
                    .or(self.inset_block_start)
                    .map(StyleLength::to_gpui_length),
                right: self
                    .inset_right
                    .or(inset_inline_end_phys)
                    .map(StyleLength::to_gpui_length),
                bottom: self
                    .inset_bottom
                    .or(self.inset_block_end)
                    .map(StyleLength::to_gpui_length),
                left: self
                    .inset_left
                    .or(inset_inline_start_phys)
                    .map(StyleLength::to_gpui_length),
            };
        }
        if self.gap.is_some() || self.row_gap.is_some() || self.column_gap.is_some() {
            style.gap = gpui::SizeRefinement {
                width: self
                    .column_gap
                    .or(self.gap)
                    .map(|value| DefiniteLength::Absolute(AbsoluteLength::Pixels(value))),
                height: self
                    .row_gap
                    .or(self.gap)
                    .map(|value| DefiniteLength::Absolute(AbsoluteLength::Pixels(value))),
            };
        }
        if let Some(width) = self.width {
            style.size.width = Some(width.to_gpui_length());
        }
        if let Some(height) = self.height {
            style.size.height = Some(height.to_gpui_length());
        }
        if let Some(min_width) = self.min_width {
            style.min_size.width = Some(min_width.to_gpui_length());
        }
        if let Some(min_height) = self.min_height {
            style.min_size.height = Some(min_height.to_gpui_length());
        }
        if let Some(max_width) = self.max_width {
            style.max_size.width = Some(max_width.to_gpui_length());
        }
        if let Some(max_height) = self.max_height {
            style.max_size.height = Some(max_height.to_gpui_length());
        }
        if let Some(ratio) = self.aspect_ratio {
            style.aspect_ratio = Some(ratio);
        }
        if let Some(align_self) = self.align_self.and_then(StyleAlignSelf::to_gpui) {
            style.align_self = Some(align_self);
        }
        if self.overflow_x.is_some() || self.overflow_y.is_some() {
            style.overflow = gpui::PointRefinement {
                x: self.overflow_x.map(StyleOverflow::to_gpui),
                y: self.overflow_y.map(StyleOverflow::to_gpui),
            };
        }
        element
    }

    /// Build a standalone `StyleRefinement` from this style.
    #[must_use]
    pub fn to_refinement(self, theme: &Theme) -> StyleRefinement {
        self.apply(StyleRefinement::default(), theme)
    }
}

impl std::ops::Add for Style {
    type Output = Style;

    fn add(self, rhs: Style) -> Style {
        self.merge(rhs)
    }
}

/// Base + conditional style set carried by interactive components.
///
/// Precedence (deterministic, lowest to highest): component variant
/// (built-in) → `style` (with `disabled` merged in when disabled) →
/// focus style → hover style → active style. This mirrors GPUI's own
/// refinement order (base → focus → hover → active), so simultaneous
/// states resolve exactly like native GPUI elements.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StyleProps {
    /// Base overrides.
    pub style: Style,
    /// Hover overrides.
    pub hover: Style,
    /// Focus overrides.
    pub focus: Style,
    /// Active/pressed overrides.
    pub active: Style,
    /// Disabled overrides (merged over `style` when disabled).
    pub disabled: Style,
}

impl StyleProps {
    /// Empty props.
    pub const fn new() -> StyleProps {
        StyleProps {
            style: Style::new(),
            hover: Style::new(),
            focus: Style::new(),
            active: Style::new(),
            disabled: Style::new(),
        }
    }

    /// Merge `other` over `self` field-wise per sub-state (later wins).
    #[must_use]
    pub fn merge(self, other: StyleProps) -> StyleProps {
        StyleProps {
            style: self.style.merge(other.style),
            hover: self.hover.merge(other.hover),
            focus: self.focus.merge(other.focus),
            active: self.active.merge(other.active),
            disabled: self.disabled.merge(other.disabled),
        }
    }

    /// Effective base style for the given disabled state.
    #[must_use]
    pub fn effective(self, disabled: bool) -> Style {
        if disabled {
            self.style.merge(self.disabled)
        } else {
            self.style
        }
    }

    /// Apply base (+ disabled merge) and conditional focus/hover
    /// refinements to an interactive element. When `disabled`, the
    /// conditional hover/focus styles are *not* applied — a disabled
    /// control must never look interactive.
    pub fn apply_all<E>(self, element: E, theme: &Theme, disabled: bool) -> E
    where
        E: Styled + gpui::InteractiveElement,
    {
        let element = self.effective(disabled).apply(element, theme);
        if disabled {
            return element;
        }
        let element = if self.focus.is_empty() {
            element
        } else {
            let focus = self.focus;
            let theme = theme.clone();
            element.focus(move |style| focus.apply(style, &theme))
        };
        if self.hover.is_empty() {
            element
        } else {
            let hover = self.hover;
            let theme = theme.clone();
            element.hover(move |style| hover.apply(style, &theme))
        }
    }

    /// Apply the active/pressed refinement (stateful elements only —
    /// GPUI 0.2.2 exposes `active` on `StatefulInteractiveElement`).
    /// Skipped while disabled.
    pub fn apply_active<E>(self, element: E, theme: &Theme, disabled: bool) -> E
    where
        E: Styled + gpui::StatefulInteractiveElement,
    {
        if disabled || self.active.is_empty() {
            element
        } else {
            let active = self.active;
            let theme = theme.clone();
            element.active(move |style| active.apply(style, &theme))
        }
    }
}

/// Extension trait giving every GPUI `Styled` element a
/// `plain_style` entry point:
///
/// ```text
/// div().plain_style(&PRIMARY_STYLE, &theme)
/// ```
pub trait PlainStyleExt: Styled + Sized {
    /// Apply a reusable [`Style`] resolved against `theme`.
    fn plain_style(self, style: &Style, theme: &Theme) -> Self {
        style.apply_to(self, theme)
    }
}

impl<T: Styled> PlainStyleExt for T {}

/// Apply helper used by [`PlainStyleExt`] (separate name avoids
/// clashing with GPUI's own `Styled::style` accessor).
impl Style {
    /// Apply by reference (see [`Style::apply`]).
    pub fn apply_to<E: Styled>(self, element: E, theme: &Theme) -> E {
        self.apply(element, theme)
    }
}
