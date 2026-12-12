//! Theme engine: built-in light/dark themes, system following, custom
//! themes, inheritance/overrides, density, and accent colouring.
//!
//! A [`Theme`] is plain, cloneable data (tokens + semantic colours). It
//! carries no rendering state and no globals: applications store one
//! theme per window, per subtree, or per component — whichever scope
//! they need — and re-render is triggered by mutating that state and
//! calling GPUI's usual `cx.notify()`. Nothing in a theme polls the OS
//! or schedules frames by itself, so changing a theme costs exactly one
//! ordinary GPUI frame.
//!
//! ```rust
//! use plainui::theme::{Density, Theme};
//!
//! let mut theme = Theme::dark().with_density(Density::Compact);
//! let scoped = theme.clone().with_density(Density::Comfortable);
//! assert_ne!(theme.tokens.spacing(4.0), scoped.tokens.spacing(4.0));
//! ```

use crate::colors::{BLACK, ColorFamily, Oklch, Shade, WHITE, manipulate};
use crate::semantic::SemanticColors;
use crate::tokens::Tokens;

/// Component density (re-exported from [`crate::tokens`] for theme call sites).
pub use crate::tokens::Density;
use gpui::{Hsla, Rgba, WindowAppearance};

/// Theme polarity (a custom theme is a light or dark base plus
/// overrides; there is no third polarity to stay compatible with).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ThemeMode {
    /// Light polarity.
    Light,
    /// Dark polarity.
    Dark,
}

impl ThemeMode {
    /// Map a GPUI/OS window appearance onto a polarity.
    #[must_use]
    pub const fn from_appearance(appearance: WindowAppearance) -> ThemeMode {
        match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => ThemeMode::Dark,
            WindowAppearance::Light | WindowAppearance::VibrantLight => ThemeMode::Light,
        }
    }

    /// The opposite polarity.
    #[must_use]
    pub const fn opposite(self) -> ThemeMode {
        match self {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        }
    }
}

/// A complete PlainUI theme: tokens + semantic colours + identity.
#[derive(Clone, Debug, PartialEq)]
pub struct Theme {
    /// Display name (e.g. `"Light"`, `"Midnight"` for custom themes).
    pub name: String,
    /// Base polarity this theme was derived from.
    pub mode: ThemeMode,
    /// Design tokens (spacing, typography, radii, motion…).
    pub tokens: Tokens,
    /// Semantic colours.
    pub colors: SemanticColors,
}

impl Default for Theme {
    fn default() -> Theme {
        Theme::light()
    }
}

static GLOBAL_THEME: std::sync::RwLock<Option<std::sync::Arc<Theme>>> =
    std::sync::RwLock::new(None);

/// Set the process-wide default theme used by components that were not
/// given an explicit `.theme(..)`.
///
/// This is the ergonomic default for whole applications: call once at
/// startup (and again on theme switches), then build components without
/// threading a `Theme` value through every constructor. Explicit
/// per-component themes always win over the global one. GPUI
/// applications are single-main-threaded; the lock is uncontended in
/// practice and cloning a theme is cheap (colours are `Copy` values).
pub fn set_global_theme(theme: Theme) {
    if let Ok(mut slot) = GLOBAL_THEME.write() {
        *slot = Some(std::sync::Arc::new(theme));
    }
}

/// Current global theme, if one was set with [`set_global_theme`].
#[must_use]
pub fn global_theme() -> Option<Theme> {
    GLOBAL_THEME
        .read()
        .ok()
        .and_then(|slot| slot.as_ref().map(|rc| (**rc).clone()))
}

thread_local! {
    /// Scoped-theme stack (innermost last). Container-like scopes push
    /// during child construction; resolution consults the topmost
    /// scope between explicit per-component themes and the global
    /// default, so nested scopes inherit by only overriding what
    /// they set (the pushed theme is already fully resolved by the
    /// container against its parent scope).
    static THEME_SCOPES: std::cell::RefCell<Vec<Theme>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

/// RAII guard for a scoped theme: popping is guaranteed on drop,
/// including panic unwinding and early returns.
pub(crate) struct ScopedThemeGuard;

impl ScopedThemeGuard {
    /// Push `theme` onto the scope stack.
    pub(crate) fn new(theme: &Theme) -> ScopedThemeGuard {
        THEME_SCOPES.with(|scopes| scopes.borrow_mut().push(theme.clone()));
        ScopedThemeGuard
    }
}

impl Drop for ScopedThemeGuard {
    fn drop(&mut self) {
        THEME_SCOPES.with(|scopes| {
            scopes.borrow_mut().pop();
        });
    }
}

/// Run `f` with `theme` as the active scoped theme (used by
/// container-style scopes while converting children). Panic-safe:
/// the scope is popped by RAII guard even if `f` unwinds.
pub(crate) fn with_scoped_theme<R>(theme: &Theme, f: impl FnOnce() -> R) -> R {
    let _guard = ScopedThemeGuard::new(theme);
    f()
}

fn scoped_theme() -> Option<Theme> {
    THEME_SCOPES.with(|scopes| scopes.borrow().last().cloned())
}

/// Resolve an optional explicit theme:
/// explicit > scoped > global > light, then config token/colour
/// overrides (from `plainui.toml` / programmatic config) applied.
pub(crate) fn resolve_theme(explicit: Option<Theme>) -> Theme {
    let mut theme = explicit
        .or_else(scoped_theme)
        .or_else(global_theme)
        .unwrap_or_default();
    crate::config::apply_config_overrides(&mut theme);
    theme
}

impl Theme {
    /// Built-in light theme.
    #[must_use]
    pub fn light() -> Theme {
        Theme {
            name: "Light".to_string(),
            mode: ThemeMode::Light,
            tokens: Tokens::default(),
            colors: SemanticColors::light(),
        }
    }

    /// Built-in dark theme.
    #[must_use]
    pub fn dark() -> Theme {
        Theme {
            name: "Dark".to_string(),
            mode: ThemeMode::Dark,
            tokens: Tokens::default(),
            colors: SemanticColors::dark(),
        }
    }

    /// Built-in theme for a polarity.
    #[must_use]
    pub fn from_mode(mode: ThemeMode) -> Theme {
        match mode {
            ThemeMode::Light => Theme::light(),
            ThemeMode::Dark => Theme::dark(),
        }
    }

    /// Theme following the current OS window appearance (GPUI
    /// `App::window_appearance`, available in the pinned GPUI 0.2.2).
    /// Reads the current value only — reacting to later OS changes is
    /// the application's job (store the theme, refresh on appearance
    /// notifications, then `cx.notify()`).
    #[must_use]
    pub fn system(cx: &gpui::App) -> Theme {
        Theme::from_mode(ThemeMode::from_appearance(cx.window_appearance()))
    }

    /// New custom theme: built-in base for `mode`, renamed, then mutated
    /// by `customise` (rename again inside if you like).
    #[must_use]
    pub fn custom<F>(name: impl Into<String>, mode: ThemeMode, customise: F) -> Theme
    where
        F: FnOnce(&mut Theme),
    {
        let mut theme = Theme::from_mode(mode);
        theme.name = name.into();
        customise(&mut theme);
        theme
    }

    /// Set component density (compact / comfortable / custom factor).
    #[must_use]
    pub fn with_density(mut self, density: Density) -> Theme {
        self.tokens.density = density;
        self
    }

    /// Recolour the theme around `accent`: primary, focus ring, link,
    /// and selection follow the accent hue, and the sibling roles are
    /// derived from the accent's own OKLCH coordinates (see
    /// `apply_accent_family`) so no stale hue from the previous theme
    /// leaks in (E6). Foregrounds are chosen for contrast.
    #[must_use]
    pub fn with_accent(mut self, accent: Hsla) -> Theme {
        self.apply_accent_family(accent);
        self
    }

    /// Recolour primary from a whole colour family (light step in light
    /// themes, dark step in dark themes), preserving contrast. Like
    /// [`Self::with_accent`] this also updates selection and the
    /// derived Accent/Info/Secondary roles (E6), so both re-skin
    /// paths stay consistent.
    #[must_use]
    pub fn with_primary_family(mut self, family: &ColorFamily) -> Theme {
        let (shade, foreground) = match self.mode {
            ThemeMode::Light => (Shade::S700, WHITE),
            ThemeMode::Dark => (Shade::S400, crate::colors::palette::INK.get(Shade::S950)),
        };
        let primary = family.get(shade);
        self.colors.primary = primary.into();
        self.colors.primary_foreground = foreground.into();
        self.apply_accent_family(primary.into());
        // `apply_accent_family` recomputes the primary foreground via
        // `best_foreground`; restore the family's mode-step foreground
        // (identical in practice for the built-in families).
        self.colors.primary_foreground = foreground.into();
        self
    }

    /// Shared accent-family derivation (E6): primary/focus/link/
    /// selection follow `accent`; `Accent` is the same lightness with
    /// hue rotated +60° and chroma muted ×0.85, `Info` is hue rotated
    /// +180° at ×0.9 chroma, and `Secondary` is the desaturated
    /// primary (×0.35 chroma, same hue/lightness). Derivation in
    /// OKLCH keeps the roles harmonious for any accent hue (a neutral
    /// accent yields neutral siblings) and each foreground is picked
    /// by `best_foreground`, which always reaches AA (≥ ~4.58:1)
    /// against any solid background.
    fn apply_accent_family(&mut self, accent: Hsla) {
        let accent_rgba = Rgba::from(accent);
        self.colors.primary = accent;
        self.colors.primary_foreground = best_foreground(accent_rgba).into();
        self.colors.focus_ring = accent;
        self.colors.link = accent;
        self.colors.selection = Hsla { a: 0.28, ..accent };
        self.colors.selection_foreground = self.colors.foreground;
        let base = Oklch::from_hsla(accent);
        let derived = |hue_shift: f32, chroma_factor: f32| -> Hsla {
            let mut colour = Oklch::new(
                base.l,
                base.c * chroma_factor,
                (base.h + hue_shift).rem_euclid(360.0),
            );
            colour.alpha = 1.0;
            colour.to_hsla()
        };
        let accent_role = derived(60.0, 0.85);
        self.colors.accent = accent_role;
        self.colors.accent_foreground = best_foreground(Rgba::from(accent_role)).into();
        let info_role = derived(180.0, 0.9);
        self.colors.info = info_role;
        self.colors.info_foreground = best_foreground(Rgba::from(info_role)).into();
        let secondary_role = derived(0.0, 0.35);
        self.colors.secondary = secondary_role;
        self.colors.secondary_foreground = best_foreground(Rgba::from(secondary_role)).into();
    }

    /// Apply `overrides` to a clone of this theme (inheritance +
    /// override; the original is untouched). This is the scoped /
    /// component-level customisation mechanism: derive a theme for a
    /// subtree without mutating the window's theme.
    #[must_use]
    pub fn applied(&self, overrides: &ThemeOverrides) -> Theme {
        let mut theme = self.clone();
        if let Some(name) = &overrides.name {
            theme.name.clone_from(name);
        }
        if let Some(tokens) = &overrides.tokens {
            theme.tokens.clone_from(tokens);
        }
        if let Some(colours) = &overrides.colors {
            theme.colors.clone_from(colours);
        }
        if let Some(density) = overrides.density {
            theme.tokens.density = density;
        }
        if let Some(accent) = overrides.accent {
            theme = theme.with_accent(accent);
        }
        theme
    }

    /// Consuming form of [`Theme::applied`].
    #[must_use]
    pub fn with_overrides(self, overrides: &ThemeOverrides) -> Theme {
        self.applied(overrides)
    }

    /// Convenience: clone with a new density (component-level density).
    #[must_use]
    pub fn scoped_density(&self, density: Density) -> Theme {
        self.clone().with_density(density)
    }
}

/// A named design-system bundle: one theme (tokens + semantic
/// colours) treated as a unit. Design systems differ only in this
/// data — behaviour engines are shared — so a custom design
/// system is a `Theme` plus these derivations, no new behaviour
/// code. Pass [`DesignSystem::theme`] to components, or install
/// the bundle globally with [`DesignSystem::install_global`].
#[derive(Clone, Debug, PartialEq)]
pub struct DesignSystem {
    /// Presentation name (mirrors `theme.name` unless set via
    /// [`DesignSystem::named`]).
    pub name: String,
    /// The bundled theme.
    pub theme: Theme,
    /// Bundled component-config defaults (scrollbar, button,
    /// variants, TOML presets…), applied as scoped config where
    /// the design system is in scope.
    pub config: Option<std::rc::Rc<crate::config::PlainUIConfig>>,
}

impl DesignSystem {
    /// Wrap a theme as a design system (no bundled config).
    #[must_use]
    pub fn new(theme: Theme) -> DesignSystem {
        let name = theme.name.clone();
        DesignSystem {
            name,
            theme,
            config: None,
        }
    }

    /// Name this presentation (sets both the bundle name and
    /// the theme's display name).
    #[must_use]
    pub fn named(mut self, name: impl Into<String>) -> DesignSystem {
        self.name = name.into();
        self.theme.name = self.name.clone();
        self
    }

    /// Apply a named colour palette preset to the bundled
    /// theme (semantic role overrides by polarity).
    #[must_use]
    pub fn with_palette_preset(mut self, preset: &crate::config::PalettePreset) -> DesignSystem {
        crate::config::apply_palette(&mut self.theme, preset);
        self
    }

    /// Apply a typography preset to the bundled theme tokens
    /// (font family / base size / line-height multiplier).
    #[must_use]
    pub fn with_typography_preset(
        mut self,
        preset: &crate::config::TypographyPreset,
    ) -> DesignSystem {
        if let Some(family) = &preset.font_family {
            self.theme.tokens.typography.font_family = Some(family.clone().into());
        }
        if let Some(size) = preset.font_size {
            self.theme.tokens.typography.size_base = size;
        }
        if let Some(multiplier) = preset.line_height {
            self.theme.tokens.typography.line_height_normal =
                self.theme.tokens.typography.size_base * multiplier;
        }
        self
    }

    /// Bundle component-config defaults with this design system.
    #[must_use]
    pub fn with_config(mut self, config: crate::config::PlainUIConfig) -> DesignSystem {
        self.config = Some(std::rc::Rc::new(config));
        self
    }

    /// Run `f` with this design system's theme (and bundled
    /// config, when present) as the scoped context.
    pub fn with_scoped<R>(&self, f: impl FnOnce() -> R) -> R {
        match &self.config {
            Some(config) => crate::theme::with_scoped_theme(&self.theme, || {
                crate::config::with_scoped_config(config, f)
            }),
            None => crate::theme::with_scoped_theme(&self.theme, f),
        }
    }

    /// Built-in light design system.
    #[must_use]
    pub fn light() -> DesignSystem {
        DesignSystem::new(Theme::light())
    }

    /// Built-in dark design system.
    #[must_use]
    pub fn dark() -> DesignSystem {
        DesignSystem::new(Theme::dark())
    }

    /// Derive a copy with new density (bundled config and
    /// presentation name are preserved).
    #[must_use]
    pub fn with_density(mut self, density: Density) -> DesignSystem {
        self.theme = self.theme.with_density(density);
        self
    }

    /// Derive a copy recoloured around `accent` (bundled
    /// config and presentation name are preserved).
    #[must_use]
    pub fn with_accent(mut self, accent: Hsla) -> DesignSystem {
        self.theme = self.theme.with_accent(accent);
        self
    }

    /// Derive a copy with `overrides` applied (bundled config
    /// is preserved; an override name also renames the bundle).
    #[must_use]
    pub fn with_overrides(mut self, overrides: &ThemeOverrides) -> DesignSystem {
        self.theme = self.theme.with_overrides(overrides);
        self.name = self.theme.name.clone();
        self
    }

    /// Install as the process-wide default theme.
    pub fn install_global(&self) {
        set_global_theme(self.theme.clone());
    }

    /// Consume into the bundled theme.
    #[must_use]
    pub fn into_theme(self) -> Theme {
        self.theme
    }
}

fn best_foreground(background: Rgba) -> Rgba {
    let white_contrast = manipulate::contrast_ratio(background, WHITE);
    let black_contrast = manipulate::contrast_ratio(background, BLACK);
    if white_contrast >= black_contrast {
        WHITE
    } else {
        BLACK
    }
}

/// Partial theme overrides for inheritance/scoping. `None` fields keep
/// the base theme's value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ThemeOverrides {
    /// Override display name.
    pub name: Option<String>,
    /// Replace all tokens.
    pub tokens: Option<Tokens>,
    /// Replace all semantic colours.
    pub colors: Option<SemanticColors>,
    /// Recolour around this accent (applied last).
    pub accent: Option<Hsla>,
    /// Override density only.
    pub density: Option<Density>,
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;

    #[test]
    fn builtins_have_expected_mode_and_name() {
        assert_eq!(Theme::light().mode, ThemeMode::Light);
        assert_eq!(Theme::dark().mode, ThemeMode::Dark);
        assert_eq!(Theme::default().name, "Light");
        assert_eq!(ThemeMode::Dark.opposite(), ThemeMode::Light);
    }

    #[test]
    fn appearance_mapping() {
        assert_eq!(
            ThemeMode::from_appearance(WindowAppearance::Dark),
            ThemeMode::Dark
        );
        assert_eq!(
            ThemeMode::from_appearance(WindowAppearance::VibrantLight),
            ThemeMode::Light
        );
        assert_eq!(
            Theme::from_mode(ThemeMode::from_appearance(WindowAppearance::VibrantDark)).name,
            "Dark"
        );
    }

    #[test]
    fn custom_theme_and_density() {
        let theme = Theme::custom("Midnight", ThemeMode::Dark, |theme| {
            theme.tokens.spacing_unit = 8.0;
        })
        .with_density(Density::Compact);
        assert_eq!(theme.name, "Midnight");
        assert_eq!(theme.mode, ThemeMode::Dark);
        assert_eq!(theme.tokens.spacing(1.0), gpui::px(8.0 * 0.85));
    }

    #[test]
    fn overrides_do_not_mutate_base() {
        let base = Theme::light();
        let scoped = base.applied(&ThemeOverrides {
            density: Some(Density::Compact),
            name: Some("Scoped".to_string()),
            ..ThemeOverrides::default()
        });
        assert_eq!(base.tokens.density, Density::Comfortable);
        assert_eq!(scoped.tokens.density, Density::Compact);
        assert_eq!(scoped.name, "Scoped");
        assert_eq!(base.scoped_density(Density::Compact).mode, ThemeMode::Light);
    }

    #[test]
    fn accent_recolours_primary_with_contrast() {
        let accent = crate::colors::palette::BERRY.get(crate::colors::Shade::S600);
        let theme = Theme::light().with_accent(accent.into());
        assert_eq!(theme.colors.primary, accent.into());
        let fg = Rgba::from(theme.colors.primary_foreground);
        assert!(manipulate::contrast_ratio(Rgba::from(theme.colors.primary), fg) >= 4.5);
    }

    #[test]
    fn primary_family_follows_mode() {
        let family = crate::colors::palette::MEADOW;
        let light = Theme::light().with_primary_family(&family);
        let dark = Theme::dark().with_primary_family(&family);
        assert_eq!(light.colors.primary, family.get(Shade::S700).into());
        assert_eq!(dark.colors.primary, family.get(Shade::S400).into());
    }

    #[test]
    fn multiple_themes_coexist_independently() {
        let mut window_a = Theme::light();
        let window_b = Theme::dark();
        window_a.tokens.spacing_unit = 10.0;
        assert_eq!(window_b.tokens.spacing_unit, 4.0);
        assert_ne!(window_a.colors.background, window_b.colors.background);
    }
}
