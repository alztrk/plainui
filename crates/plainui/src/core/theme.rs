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

use crate::accessibility::{HighContrastPreference, SystemColorPalette};
use crate::colors::{BLACK, ColorFamily, Oklch, Shade, WHITE, manipulate};
use crate::semantic::SemanticColors;
use crate::tokens::Tokens;

/// Component density (re-exported from [`crate::tokens`] for theme call sites).
pub use crate::tokens::Density;
use gpui::{Hsla, Rgba, WindowAppearance};

/// Policy governing how automatic OS high-contrast mode interacts with an
/// explicitly chosen manual theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum HighContrastThemePolicy {
    /// When OS high contrast is active, overlay manual theme colours with the
    /// system high-contrast palette while preserving spacing, density,
    /// typography, and radius tokens. Default.
    #[default]
    AdaptAllThemes,
    /// Only apply automatic high contrast when the theme source is
    /// system-following (`Theme::system` / `ThemeDefault::System`); an
    /// explicit manual theme (`set_global_theme` / `.theme(..)`) suppresses
    /// automatic high contrast.
    SystemThemeOnly,
}

impl HighContrastThemePolicy {
    /// Stable machine name for config/TOML and diagnostics.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            HighContrastThemePolicy::AdaptAllThemes => "adapt-all-themes",
            HighContrastThemePolicy::SystemThemeOnly => "system-theme-only",
        }
    }

    /// Parse a policy name (`adapt-all-themes` / `adapt-all` or
    /// `system-theme-only` / `system-only`; underscores accepted).
    #[must_use]
    pub fn from_name(name: &str) -> Option<HighContrastThemePolicy> {
        let normalized = name.trim().to_lowercase().replace('_', "-");
        match normalized.as_str() {
            "adapt-all-themes" | "adapt-all" | "all" => {
                Some(HighContrastThemePolicy::AdaptAllThemes)
            }
            "system-theme-only" | "system-only" | "system" => {
                Some(HighContrastThemePolicy::SystemThemeOnly)
            }
            _ => None,
        }
    }
}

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
/// overrides (from `plainui.toml` / programmatic config) and active
/// high-contrast policy applied.
pub(crate) fn resolve_theme(explicit: Option<Theme>) -> Theme {
    let config = crate::config::current();
    let (mut theme, is_explicit_theme) = if let Some(explicit) = explicit {
        (explicit, true)
    } else if let Some(scoped) = scoped_theme() {
        (scoped, true)
    } else if let Some(global) = global_theme() {
        let is_system_default = config.theme_default == Some(crate::config::ThemeDefault::System);
        (global, !is_system_default)
    } else {
        (Theme::default(), false)
    };
    crate::config::apply_config_overrides(&mut theme);
    let _ = apply_high_contrast_if_active(&mut theme, is_explicit_theme);
    theme
}

/// Apply high-contrast palette adaptation to `theme` using explicit inputs
/// (deterministic, pure implementation of the high-contrast priority matrix).
///
/// Preserves `theme.tokens` (spacing, density, typography, radii) whenever
/// high-contrast colours are applied. Returns `true` if `theme` was adapted.
pub fn apply_high_contrast_with_state(
    theme: &mut Theme,
    preference: HighContrastPreference,
    policy: HighContrastThemePolicy,
    is_explicit_theme: bool,
    os_high_contrast: bool,
    os_palette: Option<SystemColorPalette>,
) -> bool {
    match preference {
        HighContrastPreference::Off => false,
        HighContrastPreference::On => {
            if os_high_contrast {
                if let Some(palette) = os_palette {
                    theme.mode = palette.theme_mode();
                    theme.colors = palette.to_semantic_colors();
                } else {
                    theme.colors = SemanticColors::high_contrast_for_mode(theme.mode);
                }
            } else {
                theme.colors = SemanticColors::high_contrast_for_mode(theme.mode);
            }
            true
        }
        HighContrastPreference::System => {
            if !os_high_contrast {
                return false;
            }
            if is_explicit_theme && policy == HighContrastThemePolicy::SystemThemeOnly {
                return false;
            }
            if let Some(palette) = os_palette {
                theme.mode = palette.theme_mode();
                theme.colors = palette.to_semantic_colors();
            } else {
                theme.colors = SemanticColors::high_contrast_for_mode(theme.mode);
            }
            true
        }
    }
}

/// Apply high-contrast adaptation to `theme` when active under the current
/// configuration and cached OS high-contrast state.
///
/// Fast-path returns immediately in a single branch when
/// `[accessibility] high_contrast = "off"` or OS high contrast is inactive.
pub fn apply_high_contrast_if_active(theme: &mut Theme, is_explicit_theme: bool) -> bool {
    let config = crate::config::current();
    let preference = config.accessibility.high_contrast;
    if preference == HighContrastPreference::Off {
        return false;
    }
    let os_high_contrast = crate::accessibility::system_high_contrast_cached();
    if preference == HighContrastPreference::System && !os_high_contrast {
        return false;
    }
    let policy = config.effective_high_contrast_policy();
    if preference == HighContrastPreference::System
        && is_explicit_theme
        && policy == HighContrastThemePolicy::SystemThemeOnly
    {
        return false;
    }
    if os_high_contrast
        && let Some((mode, colors)) = crate::accessibility::system_high_contrast_semantic_colors()
    {
        theme.mode = mode;
        theme.colors = colors;
        return true;
    }
    theme.colors = SemanticColors::high_contrast_for_mode(theme.mode);
    true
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

    /// Built-in light high-contrast theme (WCAG AAA ≥ 7.0:1 text pairs).
    #[must_use]
    pub fn high_contrast_light() -> Theme {
        Theme {
            name: "High Contrast Light".to_string(),
            mode: ThemeMode::Light,
            tokens: Tokens::default(),
            colors: SemanticColors::high_contrast_light(),
        }
    }

    /// Built-in dark high-contrast theme (WCAG AAA ≥ 7.0:1 text pairs).
    #[must_use]
    pub fn high_contrast_dark() -> Theme {
        Theme {
            name: "High Contrast Dark".to_string(),
            mode: ThemeMode::Dark,
            tokens: Tokens::default(),
            colors: SemanticColors::high_contrast_dark(),
        }
    }

    /// Built-in high-contrast theme for a polarity.
    #[must_use]
    pub fn high_contrast(mode: ThemeMode) -> Theme {
        match mode {
            ThemeMode::Light => Theme::high_contrast_light(),
            ThemeMode::Dark => Theme::high_contrast_dark(),
        }
    }

    /// Build a high-contrast theme directly from an OS [`SystemColorPalette`],
    /// deriving [`ThemeMode`] polarity from the window background luminance.
    #[must_use]
    pub fn from_system_colors(palette: SystemColorPalette) -> Theme {
        Theme {
            name: "System High Contrast".to_string(),
            mode: palette.theme_mode(),
            tokens: Tokens::default(),
            colors: palette.to_semantic_colors(),
        }
    }

    /// Theme following the current OS window appearance and high-contrast
    /// state. Refreshes the cached OS high-contrast signature (deduplicated
    /// when unchanged) and applies the active high-contrast policy.
    /// Reacting to later OS changes is event-driven via
    /// `Window::observe_window_appearance`.
    #[must_use]
    pub fn system(cx: &gpui::App) -> Theme {
        let _ = crate::accessibility::refresh_system_high_contrast();
        let mut theme = Theme::from_mode(ThemeMode::from_appearance(cx.window_appearance()));
        let _ = apply_high_contrast_if_active(&mut theme, false);
        theme
    }

    /// Theme following `window`'s current appearance and native high-contrast
    /// flag (`Window::is_high_contrast`).
    #[must_use]
    pub fn system_for_window(window: &gpui::Window) -> Theme {
        let _ = crate::accessibility::refresh_system_high_contrast();
        let mut theme = Theme::from_mode(ThemeMode::from_appearance(window.appearance()));
        let config = crate::config::current();
        let os_hc = window.is_high_contrast();
        let palette = if os_hc {
            crate::accessibility::system_high_contrast_palette()
        } else {
            None
        };
        let _ = apply_high_contrast_with_state(
            &mut theme,
            config.accessibility.high_contrast,
            config.effective_high_contrast_policy(),
            false,
            os_hc,
            palette,
        );
        theme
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

    #[test]
    fn high_contrast_policy_parses_names() {
        assert_eq!(
            HighContrastThemePolicy::from_name("adapt-all-themes"),
            Some(HighContrastThemePolicy::AdaptAllThemes)
        );
        assert_eq!(
            HighContrastThemePolicy::from_name("adapt_all"),
            Some(HighContrastThemePolicy::AdaptAllThemes)
        );
        assert_eq!(
            HighContrastThemePolicy::from_name("system-theme-only"),
            Some(HighContrastThemePolicy::SystemThemeOnly)
        );
        assert_eq!(
            HighContrastThemePolicy::from_name("system_only"),
            Some(HighContrastThemePolicy::SystemThemeOnly)
        );
        assert_eq!(HighContrastThemePolicy::from_name("unknown"), None);
    }

    #[test]
    #[allow(clippy::too_many_lines)] // covers all 7 rows of the priority matrix in one spec test
    fn high_contrast_priority_matrix_all_seven_rows() {
        let os_light_palette = SystemColorPalette::default_light();
        let os_dark_palette = SystemColorPalette::default_dark();
        let mut base_custom = Theme::custom("Brand", ThemeMode::Dark, |t| {
            t.tokens.spacing_unit = 6.0;
            t.tokens.density = Density::Compact;
        });
        let original_colors = base_custom.colors.clone();

        // Row 1: Off + OS on/off -> user theme untouched
        for os_hc in [false, true] {
            let mut theme = base_custom.clone();
            assert!(!apply_high_contrast_with_state(
                &mut theme,
                HighContrastPreference::Off,
                HighContrastThemePolicy::AdaptAllThemes,
                false,
                os_hc,
                Some(os_light_palette),
            ));
            assert_eq!(theme.colors, original_colors);
            assert_eq!(theme.mode, ThemeMode::Dark);
        }

        // Row 2: On + OS on -> OS SystemColor HC palette, preserving tokens
        let mut row2 = base_custom.clone();
        assert!(apply_high_contrast_with_state(
            &mut row2,
            HighContrastPreference::On,
            HighContrastThemePolicy::SystemThemeOnly,
            true,
            true,
            Some(os_light_palette),
        ));
        assert_eq!(row2.mode, ThemeMode::Light);
        assert_eq!(row2.colors, os_light_palette.to_semantic_colors());
        assert_eq!(row2.tokens.spacing_unit, 6.0);
        assert_eq!(row2.tokens.density, Density::Compact);

        // Row 3: On + OS off -> built-in HC matching theme's current ThemeMode, preserving tokens
        let mut row3_dark = base_custom.clone();
        assert!(apply_high_contrast_with_state(
            &mut row3_dark,
            HighContrastPreference::On,
            HighContrastThemePolicy::SystemThemeOnly,
            true,
            false,
            None,
        ));
        assert_eq!(row3_dark.mode, ThemeMode::Dark);
        assert_eq!(row3_dark.colors, SemanticColors::high_contrast_dark());
        assert_eq!(row3_dark.tokens.spacing_unit, 6.0);

        let mut row3_light = Theme::light().with_density(Density::Spacious);
        assert!(apply_high_contrast_with_state(
            &mut row3_light,
            HighContrastPreference::On,
            HighContrastThemePolicy::AdaptAllThemes,
            true,
            false,
            None,
        ));
        assert_eq!(row3_light.mode, ThemeMode::Light);
        assert_eq!(row3_light.colors, SemanticColors::high_contrast_light());
        assert_eq!(row3_light.tokens.density, Density::Spacious);

        // Row 4: System + OS off -> normal theme untouched (fast-path)
        let mut row4 = base_custom.clone();
        assert!(!apply_high_contrast_with_state(
            &mut row4,
            HighContrastPreference::System,
            HighContrastThemePolicy::AdaptAllThemes,
            false,
            false,
            None,
        ));
        assert_eq!(row4.colors, original_colors);

        // Row 5: System + OS on + system theme (is_explicit = false) -> OS palette under both policies
        for policy in [
            HighContrastThemePolicy::AdaptAllThemes,
            HighContrastThemePolicy::SystemThemeOnly,
        ] {
            let mut row5 = Theme::light();
            assert!(apply_high_contrast_with_state(
                &mut row5,
                HighContrastPreference::System,
                policy,
                false,
                true,
                Some(os_dark_palette),
            ));
            assert_eq!(row5.mode, ThemeMode::Dark);
            assert_eq!(row5.colors, os_dark_palette.to_semantic_colors());
        }

        // Row 6: System + OS on + manual theme + AdaptAllThemes -> OS palette, tokens preserved
        let mut row6 = base_custom.clone();
        assert!(apply_high_contrast_with_state(
            &mut row6,
            HighContrastPreference::System,
            HighContrastThemePolicy::AdaptAllThemes,
            true,
            true,
            Some(os_light_palette),
        ));
        assert_eq!(row6.mode, ThemeMode::Light);
        assert_eq!(row6.colors, os_light_palette.to_semantic_colors());
        assert_eq!(row6.tokens.spacing_unit, 6.0);
        assert_eq!(row6.tokens.density, Density::Compact);

        // Row 7: System + OS on + manual theme + SystemThemeOnly -> manual theme preserved
        assert!(!apply_high_contrast_with_state(
            &mut base_custom,
            HighContrastPreference::System,
            HighContrastThemePolicy::SystemThemeOnly,
            true,
            true,
            Some(os_light_palette),
        ));
        assert_eq!(base_custom.colors, original_colors);
        assert_eq!(base_custom.mode, ThemeMode::Dark);
    }

    #[test]
    fn resolve_theme_honors_scoped_high_contrast_preference() {
        let mut cfg = crate::config::PlainUIConfig::new();
        cfg.accessibility.high_contrast = HighContrastPreference::On;
        let rc = std::rc::Rc::new(cfg);
        let resolved = crate::config::with_scoped_config(&rc, || {
            resolve_theme(Some(Theme::dark().with_density(Density::Compact)))
        });
        assert_eq!(resolved.tokens.density, Density::Compact);
        assert_eq!(resolved.colors.shadow.a, 0.0);
        assert!(
            crate::accessibility::contrast_ratio(
                resolved.colors.foreground,
                resolved.colors.background
            ) >= 7.0
        );
    }

    #[cfg(feature = "toml-config")]
    #[test]
    fn toml_parses_high_contrast_policy_in_theme_and_accessibility_tables() {
        let from_theme = crate::config::from_toml_str(
            r#"
            [theme]
            high_contrast_policy = "system-theme-only"
            "#,
        );
        assert_eq!(
            from_theme
                .as_ref()
                .map(crate::config::PlainUIConfig::effective_high_contrast_policy),
            Ok(HighContrastThemePolicy::SystemThemeOnly)
        );

        let from_a11y = crate::config::from_toml_str(
            r#"
            [accessibility]
            high_contrast = "on"
            high_contrast_policy = "adapt-all-themes"
            "#,
        );
        assert_eq!(
            from_a11y.as_ref().map(|c| c.accessibility.high_contrast),
            Ok(HighContrastPreference::On)
        );
        assert_eq!(
            from_a11y
                .as_ref()
                .map(crate::config::PlainUIConfig::effective_high_contrast_policy),
            Ok(HighContrastThemePolicy::AdaptAllThemes)
        );

        assert!(
            crate::config::from_toml_str(
                r#"
                [accessibility]
                high_contrast_policy = "invalid-policy"
                "#,
            )
            .is_err()
        );
    }
}
