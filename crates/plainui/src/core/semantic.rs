//! Semantic colours: design *roles*, separated from the raw palette.
//!
//! Components should consume roles from this module (via
//! [`SemanticColors::get`]) instead of hard-coding palette shades, so a
//! theme change re-skins every component at once. Hover/pressed are
//! translucent **state overlays** to composite over a base colour (see
//! [`SemanticColors::hover_over`]) rather than a duplicate set of
//! per-role hover colours — that keeps the role list small and the state
//! behaviour consistent across every surface.
//!
//! Roles are GPUI [`Hsla`] values because that is what GPUI styles
//! consume directly (`bg`, `text_color`, `border_color`, shadows).

use crate::colors::{BLACK, WHITE, manipulate, palette};
use gpui::{Hsla, Rgba};
use std::collections::BTreeMap;

/// A semantic colour role. Exhaustive and type-safe: use the variant,
/// not a string, to resolve a colour from [`SemanticColors`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SemanticColor {
    /// Window/app background.
    Background,
    /// Primary text/content on [`SemanticColor::Background`].
    Foreground,
    /// Default raised/content surface.
    Surface,
    /// Content on [`SemanticColor::Surface`].
    SurfaceForeground,
    /// Elevated surface (cards, menus) above `Surface`.
    SurfaceElevated,
    /// Content on [`SemanticColor::SurfaceElevated`].
    SurfaceElevatedForeground,
    /// Recessed surface (inset wells, tracks).
    SurfaceSunken,
    /// Primary brand/action colour.
    Primary,
    /// Content on [`SemanticColor::Primary`].
    PrimaryForeground,
    /// Secondary action colour (quieter than primary).
    Secondary,
    /// Content on [`SemanticColor::Secondary`].
    SecondaryForeground,
    /// Accent colour for highlights/badges (distinct from primary).
    Accent,
    /// content on [`SemanticColor::Accent`].
    AccentForeground,
    /// Subtle filled backgrounds (chips, inactive tracks).
    Muted,
    /// Content on [`SemanticColor::Muted`] / de-emphasised text.
    MutedForeground,
    /// Standard border colour.
    Border,
    /// Hairline divider colour (usually `Border` at lower alpha).
    Divider,
    /// Text-input background.
    Input,
    /// Text inside inputs.
    InputForeground,
    /// Input border colour.
    InputBorder,
    /// Focus ring colour.
    FocusRing,
    /// Text-selection highlight.
    Selection,
    /// Selected text content.
    SelectionForeground,
    /// Modal scrim/overlay colour (translucent).
    Overlay,
    /// Destructive action colour.
    Destructive,
    /// Content on [`SemanticColor::Destructive`].
    DestructiveForeground,
    /// Success status colour.
    Success,
    /// Content on [`SemanticColor::Success`].
    SuccessForeground,
    /// Warning status colour.
    Warning,
    /// Content on [`SemanticColor::Warning`].
    WarningForeground,
    /// Informational status colour.
    Info,
    /// Content on [`SemanticColor::Info`].
    InfoForeground,
    /// Disabled surface colour.
    Disabled,
    /// Disabled content colour.
    DisabledForeground,
    /// Hover state overlay (translucent; composite over a base colour).
    Hover,
    /// Pressed/active state overlay (translucent).
    Pressed,
    /// Link colour.
    Link,
    /// Shadow colour (translucent black in both built-in themes).
    Shadow,
}

impl SemanticColor {
    /// All roles, in declaration order.
    pub const ALL: [SemanticColor; 38] = [
        SemanticColor::Background,
        SemanticColor::Foreground,
        SemanticColor::Surface,
        SemanticColor::SurfaceForeground,
        SemanticColor::SurfaceElevated,
        SemanticColor::SurfaceElevatedForeground,
        SemanticColor::SurfaceSunken,
        SemanticColor::Primary,
        SemanticColor::PrimaryForeground,
        SemanticColor::Secondary,
        SemanticColor::SecondaryForeground,
        SemanticColor::Accent,
        SemanticColor::AccentForeground,
        SemanticColor::Muted,
        SemanticColor::MutedForeground,
        SemanticColor::Border,
        SemanticColor::Divider,
        SemanticColor::Input,
        SemanticColor::InputForeground,
        SemanticColor::InputBorder,
        SemanticColor::FocusRing,
        SemanticColor::Selection,
        SemanticColor::SelectionForeground,
        SemanticColor::Overlay,
        SemanticColor::Destructive,
        SemanticColor::DestructiveForeground,
        SemanticColor::Success,
        SemanticColor::SuccessForeground,
        SemanticColor::Warning,
        SemanticColor::WarningForeground,
        SemanticColor::Info,
        SemanticColor::InfoForeground,
        SemanticColor::Disabled,
        SemanticColor::DisabledForeground,
        SemanticColor::Hover,
        SemanticColor::Pressed,
        SemanticColor::Link,
        SemanticColor::Shadow,
    ];

    /// Stable human-readable role name (for tooling/showcase).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            SemanticColor::Background => "background",
            SemanticColor::Foreground => "foreground",
            SemanticColor::Surface => "surface",
            SemanticColor::SurfaceForeground => "surface-foreground",
            SemanticColor::SurfaceElevated => "surface-elevated",
            SemanticColor::SurfaceElevatedForeground => "surface-elevated-foreground",
            SemanticColor::SurfaceSunken => "surface-sunken",
            SemanticColor::Primary => "primary",
            SemanticColor::PrimaryForeground => "primary-foreground",
            SemanticColor::Secondary => "secondary",
            SemanticColor::SecondaryForeground => "secondary-foreground",
            SemanticColor::Accent => "accent",
            SemanticColor::AccentForeground => "accent-foreground",
            SemanticColor::Muted => "muted",
            SemanticColor::MutedForeground => "muted-foreground",
            SemanticColor::Border => "border",
            SemanticColor::Divider => "divider",
            SemanticColor::Input => "input",
            SemanticColor::InputForeground => "input-foreground",
            SemanticColor::InputBorder => "input-border",
            SemanticColor::FocusRing => "focus-ring",
            SemanticColor::Selection => "selection",
            SemanticColor::SelectionForeground => "selection-foreground",
            SemanticColor::Overlay => "overlay",
            SemanticColor::Destructive => "destructive",
            SemanticColor::DestructiveForeground => "destructive-foreground",
            SemanticColor::Success => "success",
            SemanticColor::SuccessForeground => "success-foreground",
            SemanticColor::Warning => "warning",
            SemanticColor::WarningForeground => "warning-foreground",
            SemanticColor::Info => "info",
            SemanticColor::InfoForeground => "info-foreground",
            SemanticColor::Disabled => "disabled",
            SemanticColor::DisabledForeground => "disabled-foreground",
            SemanticColor::Hover => "hover",
            SemanticColor::Pressed => "pressed",
            SemanticColor::Link => "link",
            SemanticColor::Shadow => "shadow",
        }
    }
}

fn hsla(colour: Rgba) -> Hsla {
    Hsla::from(colour)
}

fn hsla_alpha(colour: Rgba, alpha: f32) -> Hsla {
    Hsla::from(manipulate::with_opacity(colour, alpha))
}

/// The full semantic colour set for one theme polarity.
///
/// Fields are public so themes callers can tweak individual roles;
/// [`SemanticColors::get`] is the preferred read API for components.
/// Extra application-specific roles can be stored with
/// [`SemanticColors::set_custom`] without forking the struct.
#[derive(Clone, Debug, PartialEq)]
pub struct SemanticColors {
    /// Window/app background.
    pub background: Hsla,
    /// Primary text/content on the background.
    pub foreground: Hsla,
    /// Default surface.
    pub surface: Hsla,
    /// Content on `surface`.
    pub surface_foreground: Hsla,
    /// Elevated surface.
    pub surface_elevated: Hsla,
    /// Content on `surface_elevated`.
    pub surface_elevated_foreground: Hsla,
    /// Recessed surface.
    pub surface_sunken: Hsla,
    /// Primary brand/action colour.
    pub primary: Hsla,
    /// Content on `primary`.
    pub primary_foreground: Hsla,
    /// Secondary action colour.
    pub secondary: Hsla,
    /// Content on `secondary`.
    pub secondary_foreground: Hsla,
    /// Accent colour.
    pub accent: Hsla,
    /// Content on `accent`.
    pub accent_foreground: Hsla,
    /// Muted fill.
    pub muted: Hsla,
    /// Content on `muted` / de-emphasised text.
    pub muted_foreground: Hsla,
    /// Border colour.
    pub border: Hsla,
    /// Divider colour.
    pub divider: Hsla,
    /// Input background.
    pub input: Hsla,
    /// Input text colour.
    pub input_foreground: Hsla,
    /// Input border colour.
    pub input_border: Hsla,
    /// Focus ring colour.
    pub focus_ring: Hsla,
    /// Selection highlight.
    pub selection: Hsla,
    /// Selected content colour.
    pub selection_foreground: Hsla,
    /// Overlay scrim colour.
    pub overlay: Hsla,
    /// Destructive colour.
    pub destructive: Hsla,
    /// Content on `destructive`.
    pub destructive_foreground: Hsla,
    /// Success colour.
    pub success: Hsla,
    /// Content on `success`.
    pub success_foreground: Hsla,
    /// Warning colour.
    pub warning: Hsla,
    /// Content on `warning`.
    pub warning_foreground: Hsla,
    /// Info colour.
    pub info: Hsla,
    /// Content on `info`.
    pub info_foreground: Hsla,
    /// Disabled surface.
    pub disabled: Hsla,
    /// Disabled content.
    pub disabled_foreground: Hsla,
    /// Hover overlay (composite over a base colour).
    pub hover: Hsla,
    /// Pressed overlay (composite over a base colour).
    pub pressed: Hsla,
    /// Link colour.
    pub link: Hsla,
    /// Shadow colour.
    pub shadow: Hsla,
    /// Application-specific extra roles (`None` in built-in themes).
    pub custom: std::sync::Arc<BTreeMap<String, Hsla>>,
}

impl SemanticColors {
    /// Built-in light theme colours.
    #[must_use]
    pub fn light() -> SemanticColors {
        use crate::colors::Shade;
        SemanticColors {
            background: hsla(palette::MIST.get(Shade::S50)),
            foreground: hsla(palette::INK.get(Shade::S900)),
            surface: hsla(WHITE),
            surface_foreground: hsla(palette::INK.get(Shade::S900)),
            // One step tinted (INK 50, `#f5f7f9`) so elevated surfaces
            // are distinct from the white `Surface` (E4); still AA with
            // `surface_elevated_foreground` (INK 950 on INK 50 ≈ 15.9:1).
            surface_elevated: hsla(palette::INK.get(Shade::S50)),
            surface_elevated_foreground: hsla(palette::INK.get(Shade::S950)),
            surface_sunken: hsla(palette::MIST.get(Shade::S100)),
            primary: hsla(palette::AZURE.get(Shade::S700)),
            primary_foreground: hsla(WHITE),
            secondary: hsla(palette::INK.get(Shade::S100)),
            secondary_foreground: hsla(palette::INK.get(Shade::S900)),
            accent: hsla(palette::LAGOON.get(Shade::S700)),
            accent_foreground: hsla(WHITE),
            muted: hsla(palette::INK.get(Shade::S100)),
            muted_foreground: hsla(palette::INK.get(Shade::S700)),
            // Borders target >= ~2.5:1 against their surfaces (E3):
            // INK 500 ≈ 3.29:1 on white and ≈ 3.06:1 on the tinted
            // elevated/input surfaces (one step, INK 400, only reached
            // ≈ 2.35:1, so two steps from the former INK 300).
            border: hsla(palette::INK.get(Shade::S500)),
            divider: hsla_alpha(palette::INK.get(Shade::S500), 0.6),
            // Own near-white tint (STONE 50, `#f9f6f4`) so inputs are
            // distinct from both `Surface` (white) and `Background`
            // (MIST 50) without relying on the border alone (E4).
            input: hsla(palette::STONE.get(Shade::S50)),
            input_foreground: hsla(palette::INK.get(Shade::S900)),
            input_border: hsla(palette::INK.get(Shade::S600)),
            focus_ring: hsla(palette::AZURE.get(Shade::S600)),
            selection: hsla(palette::AZURE.get(Shade::S200)),
            selection_foreground: hsla(palette::INK.get(Shade::S950)),
            overlay: hsla_alpha(BLACK, 0.45),
            destructive: hsla(palette::SCARLET.get(Shade::S600)),
            destructive_foreground: hsla(WHITE),
            success: hsla(palette::MEADOW.get(Shade::S700)),
            success_foreground: hsla(WHITE),
            warning: hsla(palette::AMBER.get(Shade::S300)),
            warning_foreground: hsla(palette::INK.get(Shade::S950)),
            info: hsla(palette::AZURE.get(Shade::S600)),
            info_foreground: hsla(WHITE),
            disabled: hsla(palette::INK.get(Shade::S100)),
            disabled_foreground: hsla(palette::INK.get(Shade::S500)),
            hover: hsla_alpha(palette::INK.get(Shade::S950), 0.06),
            pressed: hsla_alpha(palette::INK.get(Shade::S950), 0.12),
            link: hsla(palette::AZURE.get(Shade::S700)),
            shadow: hsla_alpha(BLACK, 0.18),
            custom: std::sync::Arc::new(BTreeMap::new()),
        }
    }

    /// Built-in dark theme colours.
    #[must_use]
    pub fn dark() -> SemanticColors {
        use crate::colors::Shade;
        SemanticColors {
            background: hsla(palette::MIST.get(Shade::S950)),
            foreground: hsla(palette::MIST.get(Shade::S50)),
            surface: hsla(palette::MIST.get(Shade::S900)),
            surface_foreground: hsla(palette::MIST.get(Shade::S50)),
            surface_elevated: hsla(palette::MIST.get(Shade::S800)),
            surface_elevated_foreground: hsla(palette::MIST.get(Shade::S50)),
            // INK 950 (`#181c21`): the darkest step in the palette,
            // one step beyond `Background` (MIST 950) so sunken wells
            // are distinct from the window background (E4).
            surface_sunken: hsla(palette::INK.get(Shade::S950)),
            primary: hsla(palette::AZURE.get(Shade::S400)),
            primary_foreground: hsla(palette::INK.get(Shade::S950)),
            // Same-step MIST shades (E17): dark surfaces are warm
            // MIST, so these roles stay in-family instead of mixing
            // cool INK fills. Contrast improves too: MIST 300 on
            // MIST 800 (`muted_foreground` on `muted`) ≈ 5.81:1 (was
            // INK 300 on INK 800 ≈ 4.06:1); MIST 100 on MIST 800
            // (`secondary_foreground` on `secondary`) ≈ 8.54:1.
            secondary: hsla(palette::MIST.get(Shade::S800)),
            secondary_foreground: hsla(palette::MIST.get(Shade::S100)),
            accent: hsla(palette::LAGOON.get(Shade::S400)),
            accent_foreground: hsla(palette::INK.get(Shade::S950)),
            muted: hsla(palette::MIST.get(Shade::S800)),
            muted_foreground: hsla(palette::MIST.get(Shade::S300)),
            // Borders target >= ~2.5:1 against their surfaces (E3):
            // MIST 500 ≈ 3.03:1 on `SurfaceElevated` (MIST 800) and
            // ≈ 4.14:1 on the input surface (one step, MIST 600, only
            // reached ≈ 2.11:1 on elevated, so two steps from the
            // former MIST 700).
            border: hsla(palette::MIST.get(Shade::S500)),
            divider: hsla_alpha(palette::MIST.get(Shade::S500), 0.6),
            // INK 900 (`#292e35`): one step cooler/darker than
            // `Surface` (MIST 900) so inputs are distinct from it (E4).
            input: hsla(palette::INK.get(Shade::S900)),
            input_foreground: hsla(palette::MIST.get(Shade::S50)),
            input_border: hsla(palette::MIST.get(Shade::S400)),
            focus_ring: hsla(palette::AZURE.get(Shade::S400)),
            selection: hsla(palette::AZURE.get(Shade::S800)),
            selection_foreground: hsla(palette::AZURE.get(Shade::S100)),
            overlay: hsla_alpha(BLACK, 0.6),
            destructive: hsla(palette::SCARLET.get(Shade::S400)),
            destructive_foreground: hsla(palette::INK.get(Shade::S950)),
            success: hsla(palette::MEADOW.get(Shade::S400)),
            success_foreground: hsla(palette::INK.get(Shade::S950)),
            warning: hsla(palette::AMBER.get(Shade::S400)),
            warning_foreground: hsla(palette::INK.get(Shade::S950)),
            info: hsla(palette::AZURE.get(Shade::S400)),
            info_foreground: hsla(palette::INK.get(Shade::S950)),
            disabled: hsla(palette::MIST.get(Shade::S800)),
            disabled_foreground: hsla(palette::MIST.get(Shade::S500)),
            hover: hsla_alpha(WHITE, 0.08),
            pressed: hsla_alpha(WHITE, 0.16),
            link: hsla(palette::AZURE.get(Shade::S300)),
            shadow: hsla_alpha(BLACK, 0.5),
            custom: std::sync::Arc::new(BTreeMap::new()),
        }
    }

    /// Resolve a role to its colour.
    #[must_use]
    pub fn get(&self, role: SemanticColor) -> Hsla {
        match role {
            SemanticColor::Background => self.background,
            SemanticColor::Foreground => self.foreground,
            SemanticColor::Surface => self.surface,
            SemanticColor::SurfaceForeground => self.surface_foreground,
            SemanticColor::SurfaceElevated => self.surface_elevated,
            SemanticColor::SurfaceElevatedForeground => self.surface_elevated_foreground,
            SemanticColor::SurfaceSunken => self.surface_sunken,
            SemanticColor::Primary => self.primary,
            SemanticColor::PrimaryForeground => self.primary_foreground,
            SemanticColor::Secondary => self.secondary,
            SemanticColor::SecondaryForeground => self.secondary_foreground,
            SemanticColor::Accent => self.accent,
            SemanticColor::AccentForeground => self.accent_foreground,
            SemanticColor::Muted => self.muted,
            SemanticColor::MutedForeground => self.muted_foreground,
            SemanticColor::Border => self.border,
            SemanticColor::Divider => self.divider,
            SemanticColor::Input => self.input,
            SemanticColor::InputForeground => self.input_foreground,
            SemanticColor::InputBorder => self.input_border,
            SemanticColor::FocusRing => self.focus_ring,
            SemanticColor::Selection => self.selection,
            SemanticColor::SelectionForeground => self.selection_foreground,
            SemanticColor::Overlay => self.overlay,
            SemanticColor::Destructive => self.destructive,
            SemanticColor::DestructiveForeground => self.destructive_foreground,
            SemanticColor::Success => self.success,
            SemanticColor::SuccessForeground => self.success_foreground,
            SemanticColor::Warning => self.warning,
            SemanticColor::WarningForeground => self.warning_foreground,
            SemanticColor::Info => self.info,
            SemanticColor::InfoForeground => self.info_foreground,
            SemanticColor::Disabled => self.disabled,
            SemanticColor::DisabledForeground => self.disabled_foreground,
            SemanticColor::Hover => self.hover,
            SemanticColor::Pressed => self.pressed,
            SemanticColor::Link => self.link,
            SemanticColor::Shadow => self.shadow,
        }
    }

    /// Assign a colour to a semantic role (theme/config overrides).
    pub fn set(&mut self, role: SemanticColor, colour: Hsla) {
        match role {
            SemanticColor::Background => self.background = colour,
            SemanticColor::Foreground => self.foreground = colour,
            SemanticColor::Surface => self.surface = colour,
            SemanticColor::SurfaceForeground => self.surface_foreground = colour,
            SemanticColor::SurfaceElevated => self.surface_elevated = colour,
            SemanticColor::SurfaceElevatedForeground => self.surface_elevated_foreground = colour,
            SemanticColor::SurfaceSunken => self.surface_sunken = colour,
            SemanticColor::Primary => self.primary = colour,
            SemanticColor::PrimaryForeground => self.primary_foreground = colour,
            SemanticColor::Secondary => self.secondary = colour,
            SemanticColor::SecondaryForeground => self.secondary_foreground = colour,
            SemanticColor::Accent => self.accent = colour,
            SemanticColor::AccentForeground => self.accent_foreground = colour,
            SemanticColor::Muted => self.muted = colour,
            SemanticColor::MutedForeground => self.muted_foreground = colour,
            SemanticColor::Border => self.border = colour,
            SemanticColor::Divider => self.divider = colour,
            SemanticColor::Input => self.input = colour,
            SemanticColor::InputForeground => self.input_foreground = colour,
            SemanticColor::InputBorder => self.input_border = colour,
            SemanticColor::FocusRing => self.focus_ring = colour,
            SemanticColor::Selection => self.selection = colour,
            SemanticColor::SelectionForeground => self.selection_foreground = colour,
            SemanticColor::Overlay => self.overlay = colour,
            SemanticColor::Destructive => self.destructive = colour,
            SemanticColor::DestructiveForeground => self.destructive_foreground = colour,
            SemanticColor::Success => self.success = colour,
            SemanticColor::SuccessForeground => self.success_foreground = colour,
            SemanticColor::Warning => self.warning = colour,
            SemanticColor::WarningForeground => self.warning_foreground = colour,
            SemanticColor::Info => self.info = colour,
            SemanticColor::InfoForeground => self.info_foreground = colour,
            SemanticColor::Disabled => self.disabled = colour,
            SemanticColor::DisabledForeground => self.disabled_foreground = colour,
            SemanticColor::Hover => self.hover = colour,
            SemanticColor::Pressed => self.pressed = colour,
            SemanticColor::Link => self.link = colour,
            SemanticColor::Shadow => self.shadow = colour,
        }
    }

    /// Look up a role by its snake_case field name (`primary`,
    /// `surface-foreground`, …); `-` and `_` are interchangeable.
    #[must_use]
    pub fn role_from_name(name: &str) -> Option<SemanticColor> {
        use SemanticColor::{
            Accent, AccentForeground, Background, Border, Destructive, DestructiveForeground,
            Disabled, DisabledForeground, Divider, FocusRing, Foreground, Hover, Info,
            InfoForeground, Input, InputBorder, InputForeground, Link, Muted, MutedForeground,
            Overlay, Pressed, Primary, PrimaryForeground, Secondary, SecondaryForeground,
            Selection, SelectionForeground, Shadow, Success, SuccessForeground, Surface,
            SurfaceElevated, SurfaceElevatedForeground, SurfaceForeground, SurfaceSunken, Warning,
            WarningForeground,
        };
        Some(match name.replace('-', "_").as_str() {
            "background" => Background,
            "foreground" => Foreground,
            "surface" => Surface,
            "surface_foreground" => SurfaceForeground,
            "surface_elevated" => SurfaceElevated,
            "surface_elevated_foreground" => SurfaceElevatedForeground,
            "surface_sunken" => SurfaceSunken,
            "primary" => Primary,
            "primary_foreground" => PrimaryForeground,
            "secondary" => Secondary,
            "secondary_foreground" => SecondaryForeground,
            "accent" => Accent,
            "accent_foreground" => AccentForeground,
            "muted" => Muted,
            "muted_foreground" => MutedForeground,
            "border" => Border,
            "divider" => Divider,
            "input" => Input,
            "input_foreground" => InputForeground,
            "input_border" => InputBorder,
            "focus_ring" => FocusRing,
            "selection" => Selection,
            "selection_foreground" => SelectionForeground,
            "overlay" => Overlay,
            "destructive" => Destructive,
            "destructive_foreground" => DestructiveForeground,
            "success" => Success,
            "success_foreground" => SuccessForeground,
            "warning" => Warning,
            "warning_foreground" => WarningForeground,
            "info" => Info,
            "info_foreground" => InfoForeground,
            "disabled" => Disabled,
            "disabled_foreground" => DisabledForeground,
            "hover" => Hover,
            "pressed" => Pressed,
            "link" => Link,
            "shadow" => Shadow,
            _ => return None,
        })
    }

    /// Store an application-specific role (extensibility without
    /// forking the semantic struct). Allocates only on this call.
    pub fn set_custom(&mut self, name: impl Into<String>, colour: Hsla) {
        std::sync::Arc::make_mut(&mut self.custom).insert(name.into(), colour);
    }

    /// Look up an application-specific role.
    #[must_use]
    pub fn get_custom(&self, name: &str) -> Option<Hsla> {
        self.custom.get(name).copied()
    }

    /// Composite the hover overlay over `base` (state colour resolution
    /// without duplicating per-role hover colours).
    #[must_use]
    pub fn hover_over(&self, base: Hsla) -> Hsla {
        composite(self.hover, base)
    }

    /// Composite the pressed overlay over `base`.
    #[must_use]
    pub fn pressed_over(&self, base: Hsla) -> Hsla {
        composite(self.pressed, base)
    }
}

fn composite(foreground: Hsla, background: Hsla) -> Hsla {
    // Source-over compositing in sRGB; both colours are normally opaque
    // backgrounds with a translucent overlay on top.
    manipulate::mix(
        Rgba::from(background),
        Rgba::from(foreground),
        Rgba::from(foreground).a,
    )
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::colors::manipulate::contrast_ratio;

    fn ratio(foreground: SemanticColor, background: SemanticColor, colours: &SemanticColors) {
        let fg = Rgba::from(colours.get(foreground));
        let bg = Rgba::from(colours.get(background));
        let value = contrast_ratio(fg, bg);
        assert!(
            value >= 4.5,
            "{} on {} contrast {value:.2}",
            foreground.name(),
            background.name()
        );
    }

    fn assert_text_pairs(colours: &SemanticColors) {
        use SemanticColor::*;
        for (fg, bg) in [
            (Foreground, Background),
            (SurfaceForeground, Surface),
            (SurfaceElevatedForeground, SurfaceElevated),
            (PrimaryForeground, Primary),
            (SecondaryForeground, Secondary),
            (AccentForeground, Accent),
            (MutedForeground, Muted),
            (InputForeground, Input),
            (DestructiveForeground, Destructive),
            (SuccessForeground, Success),
            (WarningForeground, Warning),
            (InfoForeground, Info),
            (SelectionForeground, Selection),
        ] {
            ratio(fg, bg, colours);
        }
        // Links sit on the background/surface in practice.
        let link = Rgba::from(colours.get(SemanticColor::Link));
        assert!(contrast_ratio(link, Rgba::from(colours.get(SemanticColor::Background))) >= 4.5);
        assert!(contrast_ratio(link, Rgba::from(colours.get(SemanticColor::Surface))) >= 4.5);
    }

    #[test]
    fn light_theme_text_pairs_meet_wcag_aa() {
        assert_text_pairs(&SemanticColors::light());
    }

    #[test]
    fn dark_theme_text_pairs_meet_wcag_aa() {
        assert_text_pairs(&SemanticColors::dark());
    }

    #[test]
    fn roles_are_complete_and_named() {
        assert_eq!(SemanticColor::ALL.len(), 38);
        // Every ALL role resolves (get() is exhaustive) and names are unique.
        let colours = SemanticColors::light();
        for (index, role) in SemanticColor::ALL.iter().enumerate() {
            let _ = colours.get(*role);
            assert!(
                !SemanticColor::ALL[..index].contains(role),
                "duplicate role {}",
                role.name()
            );
            assert_ne!(role.name(), "");
        }
        assert_eq!(SemanticColor::ALL.last(), Some(&SemanticColor::Shadow));
    }

    #[test]
    fn light_and_dark_differ() {
        assert_ne!(
            SemanticColors::light().background,
            SemanticColors::dark().background
        );
        assert_ne!(
            SemanticColors::light().primary,
            SemanticColors::dark().primary
        );
    }

    #[test]
    fn hover_and_pressed_composite_darker_on_light() {
        let colours = SemanticColors::light();
        let base = colours.surface;
        let hovered = colours.hover_over(base);
        let pressed = colours.pressed_over(base);
        let lum = |c: Hsla| crate::colors::manipulate::relative_luminance(Rgba::from(c));
        assert!(lum(hovered) < lum(base));
        assert!(lum(pressed) < lum(hovered));
    }

    #[test]
    fn custom_roles_roundtrip() {
        let mut colours = SemanticColors::light();
        assert_eq!(colours.get_custom("brand-chart"), None);
        colours.set_custom("brand-chart", colours.primary);
        assert_eq!(colours.get_custom("brand-chart"), Some(colours.primary));
    }
}
