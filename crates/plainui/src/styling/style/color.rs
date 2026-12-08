//! color (split from `style.rs`; see the parent module docs).

use crate::colors::{ColorFamily, Shade};
use crate::semantic::SemanticColor;
use crate::theme::Theme;
use crate::tokens::{ShadowLevel, Weight};
use gpui::{
    AbsoluteLength, CursorStyle, DefiniteLength, Display, Hsla, Overflow, Pixels, Rems,
    StyleRefinement, Styled, TextAlign, px,
};

use super::builders::*;
use super::length::*;
use super::primitives::*;
use super::props::*;
use super::*;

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
