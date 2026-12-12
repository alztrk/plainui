//! Multi-design systems: named token/theme/variant packages
//! over the shared behaviour engines.
//!
//! A design system is data — accent, density, radius scale,
//! typography and bundled component-config defaults — applied
//! through the existing `Theme`/`DesignSystem` derivations and
//! scoped config. No component behaviour forks exist per
//! system: mouse/keyboard/semantic/accessibility contracts are
//! identical everywhere (see DESIGN_SYSTEMS rules in
//! `DESIGN_SYSTEMS_ROADMAP.md`). Presets are *inspired by*
//! the named families with original token values.

use crate::config::{ButtonDefaults, PlainUIConfig};
use crate::theme::{DesignSystem, Theme};
use crate::tokens::{Density, Radius};
use gpui::Hsla;

/// Built-in design-system families.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DesignSystemKind {
    /// PlainUI's default modern look (baseline, delivered first).
    #[default]
    PlainModern,
    /// Material-inspired: purple accent, larger radii, Roboto.
    Material,
    /// Fluent-inspired: blue accent, small radii, compact, Segoe UI.
    Fluent,
    /// Cupertino-inspired: iOS blue, pill radii, airy spacing.
    Cupertino,
    /// Minimal: neutral gray accent, sharp corners, compact.
    Minimal,
    /// Retro: warm amber, square corners, monospace type.
    Retro,
    /// Headless: Plain Modern tokens with an explicit
    /// no-visual-opinion contract (consumers restyle via
    /// `StyleProps`/custom variants; behaviours are the API).
    Headless,
}

impl DesignSystemKind {
    /// All built-in kinds, in presentation order.
    #[must_use]
    pub const fn all() -> [DesignSystemKind; 7] {
        [
            DesignSystemKind::PlainModern,
            DesignSystemKind::Material,
            DesignSystemKind::Fluent,
            DesignSystemKind::Cupertino,
            DesignSystemKind::Minimal,
            DesignSystemKind::Retro,
            DesignSystemKind::Headless,
        ]
    }

    /// Stable machine name.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            DesignSystemKind::PlainModern => "plain-modern",
            DesignSystemKind::Material => "material",
            DesignSystemKind::Fluent => "fluent",
            DesignSystemKind::Cupertino => "cupertino",
            DesignSystemKind::Minimal => "minimal",
            DesignSystemKind::Retro => "retro",
            DesignSystemKind::Headless => "headless",
        }
    }

    /// Display name.
    #[must_use]
    pub const fn display_name(self) -> &'static str {
        match self {
            DesignSystemKind::PlainModern => "Plain Modern",
            DesignSystemKind::Material => "Material",
            DesignSystemKind::Fluent => "Fluent",
            DesignSystemKind::Cupertino => "Cupertino",
            DesignSystemKind::Minimal => "Minimal",
            DesignSystemKind::Retro => "Retro",
            DesignSystemKind::Headless => "Headless",
        }
    }

    /// Parse a machine/display name (case/space-insensitive).
    #[must_use]
    pub fn from_name(name: &str) -> Option<DesignSystemKind> {
        let normalized = name.trim().to_lowercase().replace([' ', '_'], "-");
        DesignSystemKind::all().into_iter().find(|kind| {
            kind.as_str() == normalized || kind.display_name().to_lowercase() == normalized
        })
    }

    /// Accent color for this system (`None` keeps the base theme's).
    #[must_use]
    pub const fn accent(self) -> Option<Hsla> {
        Some(match self {
            DesignSystemKind::PlainModern | DesignSystemKind::Headless => return None,
            DesignSystemKind::Material => Hsla {
                h: 263.0,
                s: 0.47,
                l: 0.48,
                a: 1.0,
            },
            DesignSystemKind::Fluent => Hsla {
                h: 207.0,
                s: 0.85,
                l: 0.40,
                a: 1.0,
            },
            DesignSystemKind::Cupertino => Hsla {
                h: 211.0,
                s: 1.0,
                l: 0.52,
                a: 1.0,
            },
            DesignSystemKind::Minimal => Hsla {
                h: 0.0,
                s: 0.0,
                l: 0.38,
                a: 1.0,
            },
            DesignSystemKind::Retro => Hsla {
                h: 36.0,
                s: 0.85,
                l: 0.50,
                a: 1.0,
            },
        })
    }

    /// Density for this system.
    #[must_use]
    pub const fn density(self) -> Density {
        match self {
            DesignSystemKind::PlainModern
            | DesignSystemKind::Headless
            | DesignSystemKind::Material
            | DesignSystemKind::Retro => Density::Comfortable,
            DesignSystemKind::Fluent | DesignSystemKind::Minimal => Density::Compact,
            DesignSystemKind::Cupertino => Density::Custom(1.15),
        }
    }

    /// Radius scale factor applied to the xs..2xl steps.
    #[must_use]
    pub const fn radius_factor(self) -> f32 {
        match self {
            DesignSystemKind::PlainModern | DesignSystemKind::Headless => 1.0,
            DesignSystemKind::Material => 1.5,
            DesignSystemKind::Fluent => 0.7,
            DesignSystemKind::Cupertino => 2.0,
            DesignSystemKind::Minimal => 0.35,
            DesignSystemKind::Retro => 0.0,
        }
    }

    /// Preferred font family name (token only; GPUI falls back
    /// when the family is unavailable on the host).
    #[must_use]
    pub const fn font_family(self) -> Option<&'static str> {
        Some(match self {
            DesignSystemKind::PlainModern
            | DesignSystemKind::Headless
            | DesignSystemKind::Minimal => return None,
            DesignSystemKind::Material => "Roboto",
            DesignSystemKind::Fluent => "Segoe UI",
            DesignSystemKind::Cupertino => "SF Pro Text",
            DesignSystemKind::Retro => "Courier New",
        })
    }

    /// Bundled button radius token for this system.
    #[must_use]
    pub const fn button_radius(self) -> Option<Radius> {
        Some(match self {
            DesignSystemKind::PlainModern | DesignSystemKind::Headless => return None,
            DesignSystemKind::Material => Radius::Lg,
            DesignSystemKind::Fluent => Radius::Sm,
            DesignSystemKind::Cupertino => Radius::Full,
            DesignSystemKind::Minimal | DesignSystemKind::Retro => Radius::None,
        })
    }
}

#[allow(clippy::float_cmp)] // exact identity scale: 1.0 must leave tokens bit-identical
fn scale_radii(theme: &mut Theme, factor: f32) {
    if factor == 1.0 {
        return;
    }
    let tokens = &mut theme.tokens;
    tokens.radius_xs *= factor;
    tokens.radius_sm *= factor;
    tokens.radius_md *= factor;
    tokens.radius_lg *= factor;
    tokens.radius_xl *= factor;
    tokens.radius_2xl *= factor;
    // `Full` is a computed sentinel (pill), intentionally unscaled:
    // systems opt out via their bundled button radius token.
}

impl DesignSystem {
    /// Built-in design system by kind (light base).
    #[must_use]
    pub fn preset(kind: DesignSystemKind) -> DesignSystem {
        DesignSystem::preset_from(Theme::light(), kind)
    }

    /// Built-in design system by kind (dark base).
    #[must_use]
    pub fn preset_dark(kind: DesignSystemKind) -> DesignSystem {
        DesignSystem::preset_from(Theme::dark(), kind)
    }

    fn preset_from(mut theme: Theme, kind: DesignSystemKind) -> DesignSystem {
        let mut system = DesignSystem::new(theme.clone()).named(kind.display_name());
        if let Some(accent) = kind.accent() {
            system = system.with_accent(accent);
        }
        system = system.with_density(kind.density());
        theme = system.theme.clone();
        scale_radii(&mut theme, kind.radius_factor());
        if let Some(family) = kind.font_family() {
            theme.tokens.typography.font_family = Some(family.into());
        }
        system.theme = theme;
        if let Some(radius) = kind.button_radius() {
            let config = PlainUIConfig {
                button: Box::new(ButtonDefaults {
                    radius: Some(radius),
                    ..ButtonDefaults::default()
                }),
                ..PlainUIConfig::default()
            };
            system = system.with_config(config);
        }
        system
    }

    /// Built-in design system by machine/display name.
    #[must_use]
    pub fn preset_named(name: &str) -> Option<DesignSystem> {
        DesignSystemKind::from_name(name).map(DesignSystem::preset)
    }

    /// All built-in design systems (light), in presentation order.
    #[must_use]
    pub fn all_presets() -> Vec<DesignSystem> {
        DesignSystemKind::all()
            .into_iter()
            .map(DesignSystem::preset)
            .collect()
    }
}
