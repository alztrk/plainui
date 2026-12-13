//! OS system colours and high-contrast palette mapping.
//!
//! Reads the 8 canonical Windows `GetSysColor` indices behind
//! `#[cfg(target_os = "windows")]`, infers light/dark [`ThemeMode`] polarity
//! from the window background's WCAG relative luminance, maps them onto all
//! 38 [`SemanticColor`](crate::semantic::SemanticColor) roles, and provides
//! built-in WCAG AAA (≥ 7.0:1) dark/light high-contrast palettes for
//! non-Windows platforms or forced [`HighContrastPreference::On`].
//!
//! Signature caching deduplicates repeated `(high_contrast_on, sys_colors)`
//! updates so unchanged OS notifications incur zero palette rebuilds, and
//! render-path checks read a cached atomic flag with zero OS polling.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};

use gpui::{Hsla, Rgba, rgb};

use crate::accessibility::{
    ContrastLevel, HighContrastPreference, contrast_ratio, relative_luminance,
};
use crate::colors::{BLACK, WHITE};
use crate::semantic::SemanticColors;
use crate::theme::ThemeMode;

/// Canonical OS high-contrast colour tokens mapped to Windows `GetSysColor`
/// (`COLOR_*`) indices.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SystemColor {
    /// `COLOR_WINDOW` (5): primary window/surface background.
    Window,
    /// `COLOR_WINDOWTEXT` (8): primary text and borders on [`Self::Window`].
    WindowText,
    /// `COLOR_BTNFACE` (15): button and elevated surface background.
    ButtonFace,
    /// `COLOR_BTNTEXT` (18): text on [`Self::ButtonFace`].
    ButtonText,
    /// `COLOR_HIGHLIGHT` (13): selected/accented control background.
    Highlight,
    /// `COLOR_HIGHLIGHTTEXT` (14): text on [`Self::Highlight`].
    HighlightText,
    /// `COLOR_HOTLIGHT` (26): hyperlink and active informational colour.
    Hotlight,
    /// `COLOR_GRAYTEXT` (17): disabled text colour.
    GrayText,
}

impl SystemColor {
    /// All 8 canonical system colour tokens in signature order.
    pub const ALL: [SystemColor; 8] = [
        SystemColor::Window,
        SystemColor::WindowText,
        SystemColor::ButtonFace,
        SystemColor::ButtonText,
        SystemColor::Highlight,
        SystemColor::HighlightText,
        SystemColor::Hotlight,
        SystemColor::GrayText,
    ];

    /// Stable machine name for diagnostics and tooling.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            SystemColor::Window => "window",
            SystemColor::WindowText => "window-text",
            SystemColor::ButtonFace => "button-face",
            SystemColor::ButtonText => "button-text",
            SystemColor::Highlight => "highlight",
            SystemColor::HighlightText => "highlight-text",
            SystemColor::Hotlight => "hotlight",
            SystemColor::GrayText => "gray-text",
        }
    }

    /// Corresponding Win32 `GetSysColor` (`COLOR_*`) index.
    #[must_use]
    pub const fn win32_index(self) -> i32 {
        match self {
            SystemColor::Window => 5,         // COLOR_WINDOW
            SystemColor::WindowText => 8,     // COLOR_WINDOWTEXT
            SystemColor::ButtonFace => 15,    // COLOR_BTNFACE
            SystemColor::ButtonText => 18,    // COLOR_BTNTEXT
            SystemColor::Highlight => 13,     // COLOR_HIGHLIGHT
            SystemColor::HighlightText => 14, // COLOR_HIGHLIGHTTEXT
            SystemColor::Hotlight => 26,      // COLOR_HOTLIGHT
            SystemColor::GrayText => 17,      // COLOR_GRAYTEXT
        }
    }

    /// Read this single system colour from the OS (`None` on non-Windows).
    #[must_use]
    pub fn read(self) -> Option<Hsla> {
        read_system_color(self)
    }
}

/// Complete set of the 8 canonical OS system colours (opaque `Hsla`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SystemColorPalette {
    /// `COLOR_WINDOW` (5).
    pub window: Hsla,
    /// `COLOR_WINDOWTEXT` (8).
    pub window_text: Hsla,
    /// `COLOR_BTNFACE` (15).
    pub button_face: Hsla,
    /// `COLOR_BTNTEXT` (18).
    pub button_text: Hsla,
    /// `COLOR_HIGHLIGHT` (13).
    pub highlight: Hsla,
    /// `COLOR_HIGHLIGHTTEXT` (14).
    pub highlight_text: Hsla,
    /// `COLOR_HOTLIGHT` (26).
    pub hotlight: Hsla,
    /// `COLOR_GRAYTEXT` (17).
    pub gray_text: Hsla,
}

impl SystemColorPalette {
    /// Built-in dark high-contrast palette (every paired text/surface role
    /// meets WCAG AAA ≥ 7.0:1).
    #[must_use]
    pub fn default_dark() -> SystemColorPalette {
        SystemColorPalette {
            window: opaque(Hsla::from(rgb(0x000000))),
            window_text: opaque(Hsla::from(rgb(0xFFFFFF))),
            button_face: opaque(Hsla::from(rgb(0x0D0D0D))),
            button_text: opaque(Hsla::from(rgb(0xFFFFFF))),
            highlight: opaque(Hsla::from(rgb(0x1AEBFF))),
            highlight_text: opaque(Hsla::from(rgb(0x000000))),
            hotlight: opaque(Hsla::from(rgb(0xFFFF00))),
            gray_text: opaque(Hsla::from(rgb(0x3FF23F))),
        }
    }

    /// Built-in light high-contrast palette (every paired text/surface role
    /// meets WCAG AAA ≥ 7.0:1).
    #[must_use]
    pub fn default_light() -> SystemColorPalette {
        SystemColorPalette {
            window: opaque(Hsla::from(rgb(0xFFFFFF))),
            window_text: opaque(Hsla::from(rgb(0x000000))),
            button_face: opaque(Hsla::from(rgb(0xF5F5F5))),
            button_text: opaque(Hsla::from(rgb(0x000000))),
            highlight: opaque(Hsla::from(rgb(0x37006E))),
            highlight_text: opaque(Hsla::from(rgb(0xFFFFFF))),
            hotlight: opaque(Hsla::from(rgb(0x00009F))),
            gray_text: opaque(Hsla::from(rgb(0x600000))),
        }
    }

    /// Construct from 8 packed Win32 `COLORREF` values (`0x00BBGGRR`) in
    /// [`SystemColor::ALL`] order.
    #[must_use]
    pub fn from_colorrefs(raw: [u32; 8]) -> SystemColorPalette {
        SystemColorPalette {
            window: colorref_to_hsla(raw[0]),
            window_text: colorref_to_hsla(raw[1]),
            button_face: colorref_to_hsla(raw[2]),
            button_text: colorref_to_hsla(raw[3]),
            highlight: colorref_to_hsla(raw[4]),
            highlight_text: colorref_to_hsla(raw[5]),
            hotlight: colorref_to_hsla(raw[6]),
            gray_text: colorref_to_hsla(raw[7]),
        }
    }

    /// Look up one token from this palette.
    #[must_use]
    pub const fn get(&self, token: SystemColor) -> Hsla {
        match token {
            SystemColor::Window => self.window,
            SystemColor::WindowText => self.window_text,
            SystemColor::ButtonFace => self.button_face,
            SystemColor::ButtonText => self.button_text,
            SystemColor::Highlight => self.highlight,
            SystemColor::HighlightText => self.highlight_text,
            SystemColor::Hotlight => self.hotlight,
            SystemColor::GrayText => self.gray_text,
        }
    }

    /// Infer [`ThemeMode`] polarity from [`Self::window`]'s relative luminance
    /// (`< 0.5` → [`ThemeMode::Dark`], otherwise [`ThemeMode::Light`]).
    #[must_use]
    pub fn theme_mode(&self) -> ThemeMode {
        theme_mode_from_window_background(self.window)
    }

    /// Convert this system palette into a full PlainUI [`SemanticColors`] set.
    #[must_use]
    pub fn to_semantic_colors(&self) -> SemanticColors {
        SemanticColors::from_system_colors(*self)
    }
}

/// Convert a Win32 `COLORREF` (`0x00BBGGRR`) into an opaque GPUI [`Hsla`].
#[must_use]
pub fn colorref_to_hsla(colorref: u32) -> Hsla {
    let r = f32::from((colorref & 0xFF) as u8) / 255.0;
    let g = f32::from(((colorref >> 8) & 0xFF) as u8) / 255.0;
    let b = f32::from(((colorref >> 16) & 0xFF) as u8) / 255.0;
    opaque(Hsla::from(Rgba { r, g, b, a: 1.0 }))
}

/// Infer dark/light [`ThemeMode`] polarity from a window background colour's
/// WCAG relative luminance (`< 0.5` → `Dark`, otherwise `Light`).
#[must_use]
pub fn theme_mode_from_window_background(window_bg: Hsla) -> ThemeMode {
    if relative_luminance(window_bg) < 0.5 {
        ThemeMode::Dark
    } else {
        ThemeMode::Light
    }
}

/// Read a single OS system colour (`GetSysColor` on Windows; `None` elsewhere).
#[must_use]
pub fn read_system_color(token: SystemColor) -> Option<Hsla> {
    #[cfg(target_os = "windows")]
    {
        Some(colorref_to_hsla(read_single_colorref_windows(
            token.win32_index(),
        )))
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = token;
        None
    }
}

/// Read the raw `[u32; 8]` Win32 `COLORREF` snapshot (`None` on non-Windows).
#[must_use]
pub fn read_system_color_refs() -> Option<[u32; 8]> {
    #[cfg(target_os = "windows")]
    {
        Some(read_system_color_refs_windows())
    }
    #[cfg(not(target_os = "windows"))]
    {
        None
    }
}

/// Read all 8 canonical OS system colours (`None` on non-Windows).
#[must_use]
pub fn read_system_colors() -> Option<SystemColorPalette> {
    read_system_color_refs().map(SystemColorPalette::from_colorrefs)
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)] // justified: single Win32 GetSysColor query without adding a crate dep
fn read_single_colorref_windows(index: i32) -> u32 {
    // SAFETY: `GetSysColor` accepts a `COLOR_*` integer index and returns a
    // packed `COLORREF` value with no pointers or memory side effects.
    unsafe { GetSysColor(index) }
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)] // justified: single Win32 GetSysColor query without adding a crate dep
fn read_system_color_refs_windows() -> [u32; 8] {
    let mut raw = [0u32; 8];
    for (slot, token) in raw.iter_mut().zip(SystemColor::ALL.iter().copied()) {
        // SAFETY: `GetSysColor` accepts a `COLOR_*` integer index and returns a
        // packed `COLORREF` value with no pointers or memory side effects.
        *slot = unsafe { GetSysColor(token.win32_index()) };
    }
    raw
}

#[cfg(target_os = "windows")]
#[allow(unsafe_code)] // justified: single Win32 GetSysColor FFI declaration
unsafe extern "system" {
    fn GetSysColor(index: i32) -> u32;
}

const fn opaque(color: Hsla) -> Hsla {
    Hsla { a: 1.0, ..color }
}

fn best_hc_foreground(background: Hsla, preferred_window: Hsla) -> Hsla {
    let white = opaque(Hsla::from(WHITE));
    let black = opaque(Hsla::from(BLACK));
    let window = opaque(preferred_window);
    if contrast_ratio(window, background) >= ContrastLevel::AaaNormal.ratio() {
        return window;
    }
    let white_ratio = contrast_ratio(white, background);
    let black_ratio = contrast_ratio(black, background);
    let window_ratio = contrast_ratio(window, background);
    if white_ratio >= black_ratio && white_ratio >= window_ratio {
        white
    } else if black_ratio >= window_ratio {
        black
    } else {
        window
    }
}

fn pick_aaa_status_pair(candidates: &[Hsla], window: Hsla, fallbacks: [Hsla; 3]) -> (Hsla, Hsla) {
    let aaa = ContrastLevel::AaaNormal.ratio();
    let mut best_pair = (
        opaque(fallbacks[2]),
        best_hc_foreground(fallbacks[2], window),
    );
    let mut best_score = 0.0_f32;

    for candidate in candidates.iter().copied().chain(fallbacks) {
        let color = opaque(candidate);
        let fg = best_hc_foreground(color, window);
        let vs_window = contrast_ratio(color, window);
        let vs_fg = contrast_ratio(fg, color);
        if vs_window >= aaa && vs_fg >= aaa {
            return (color, fg);
        }
        let score = vs_window.min(vs_fg);
        if score > best_score {
            best_score = score;
            best_pair = (color, fg);
        }
    }
    best_pair
}

impl SemanticColors {
    /// Built-in dark high-contrast palette with WCAG AAA (≥ 7.0:1) contrast on
    /// every text/surface pair.
    #[must_use]
    pub fn high_contrast_dark() -> SemanticColors {
        SemanticColors::from_system_colors(SystemColorPalette::default_dark())
    }

    /// Built-in light high-contrast palette with WCAG AAA (≥ 7.0:1) contrast on
    /// every text/surface pair.
    #[must_use]
    pub fn high_contrast_light() -> SemanticColors {
        SemanticColors::from_system_colors(SystemColorPalette::default_light())
    }

    /// Built-in high-contrast palette matching `mode`.
    #[must_use]
    pub fn high_contrast_for_mode(mode: ThemeMode) -> SemanticColors {
        match mode {
            ThemeMode::Light => SemanticColors::high_contrast_light(),
            ThemeMode::Dark => SemanticColors::high_contrast_dark(),
        }
    }

    /// Map an OS [`SystemColorPalette`] onto all 38 semantic colour roles.
    ///
    /// Preserves full opacity (`a = 1.0`) for surfaces, borders, dividers, and
    /// selection highlights, zeros shadows (`a = 0.0`), and derives
    /// `Destructive`, `Success`, and `Warning` pairs targeting WCAG AAA
    /// (≥ 7.0:1) against both `Window` and their foregrounds.
    #[must_use]
    pub fn from_system_colors(palette: SystemColorPalette) -> SemanticColors {
        let window = opaque(palette.window);
        let window_text = opaque(palette.window_text);
        let button_face = opaque(palette.button_face);
        let button_text = opaque(palette.button_text);
        let highlight = opaque(palette.highlight);
        let highlight_text = opaque(palette.highlight_text);
        let hotlight = opaque(palette.hotlight);
        let gray_text = opaque(palette.gray_text);
        let fallbacks = [highlight, hotlight, window_text];

        let (destructive_candidates, success_candidates, warning_candidates) =
            match palette.theme_mode() {
                ThemeMode::Dark => (
                    [Hsla::from(rgb(0xFF8080)), Hsla::from(rgb(0xFFAAAA))],
                    [Hsla::from(rgb(0x4DFF88)), Hsla::from(rgb(0x80FFAA))],
                    [Hsla::from(rgb(0xFFE04D)), Hsla::from(rgb(0xFFF080))],
                ),
                ThemeMode::Light => (
                    [Hsla::from(rgb(0xA30000)), Hsla::from(rgb(0x7A0000))],
                    [Hsla::from(rgb(0x005C1F)), Hsla::from(rgb(0x004718))],
                    [Hsla::from(rgb(0x6E4400)), Hsla::from(rgb(0x523200))],
                ),
            };

        let (destructive, destructive_foreground) =
            pick_aaa_status_pair(&destructive_candidates, window, fallbacks);
        let (success, success_foreground) =
            pick_aaa_status_pair(&success_candidates, window, fallbacks);
        let (warning, warning_foreground) =
            pick_aaa_status_pair(&warning_candidates, window, fallbacks);
        let info_foreground = best_hc_foreground(hotlight, window);

        SemanticColors {
            background: window,
            foreground: window_text,
            surface: window,
            surface_foreground: window_text,
            surface_elevated: button_face,
            surface_elevated_foreground: button_text,
            surface_sunken: window,
            primary: highlight,
            primary_foreground: highlight_text,
            secondary: button_face,
            secondary_foreground: button_text,
            accent: highlight,
            accent_foreground: highlight_text,
            muted: button_face,
            muted_foreground: button_text,
            border: window_text,
            divider: window_text,
            input: window,
            input_foreground: window_text,
            input_border: window_text,
            focus_ring: highlight,
            selection: highlight,
            selection_foreground: highlight_text,
            overlay: Hsla { a: 0.85, ..window },
            destructive,
            destructive_foreground,
            success,
            success_foreground,
            warning,
            warning_foreground,
            info: hotlight,
            info_foreground,
            disabled: window,
            disabled_foreground: gray_text,
            hover: highlight,
            pressed: highlight,
            link: hotlight,
            shadow: Hsla { a: 0.0, ..window },
            custom: Arc::new(BTreeMap::new()),
        }
    }
}

/// Snapshot signature `(high_contrast_on, sys_colors)` used to deduplicate
/// OS high-contrast / system-colour notifications.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct HighContrastSignature {
    /// Whether OS high-contrast mode is currently enabled.
    pub high_contrast_on: bool,
    /// Packed Win32 `COLORREF` (`0x00BBGGRR`) values for [`SystemColor::ALL`].
    pub sys_colors: [u32; 8],
}

impl HighContrastSignature {
    /// Query the OS for the current high-contrast signature.
    ///
    /// On non-Windows targets this returns `high_contrast_on: false` and zeroed
    /// system colours.
    #[must_use]
    pub fn query_system() -> HighContrastSignature {
        let high_contrast_on = crate::accessibility::system_high_contrast().unwrap_or(false);
        let sys_colors = read_system_color_refs().unwrap_or([0; 8]);
        HighContrastSignature {
            high_contrast_on,
            sys_colors,
        }
    }

    /// Decode [`Self::sys_colors`] into a [`SystemColorPalette`].
    #[must_use]
    pub fn palette(&self) -> SystemColorPalette {
        SystemColorPalette::from_colorrefs(self.sys_colors)
    }
}

/// Event-driven signature cache that rebuilds the derived high-contrast
/// [`SemanticColors`] only when `(high_contrast_on, sys_colors)` actually
/// changes.
#[derive(Clone, Debug, Default)]
pub struct HighContrastSignatureCache {
    last: Option<HighContrastSignature>,
    cached_palette: Option<SystemColorPalette>,
    cached_semantic: Option<(ThemeMode, SemanticColors)>,
    rebuilds: u64,
}

impl HighContrastSignatureCache {
    /// Create an empty cache.
    #[must_use]
    pub fn new() -> HighContrastSignatureCache {
        HighContrastSignatureCache::default()
    }

    /// Feed a newly sampled signature into the cache.
    ///
    /// Returns `true` if the signature differed from the cached entry (and the
    /// derived palette was rebuilt), or `false` when the notification was a
    /// duplicate no-op.
    pub fn update(&mut self, next: HighContrastSignature, has_native_colors: bool) -> bool {
        if self.last == Some(next) {
            return false;
        }
        self.last = Some(next);
        self.rebuilds = self.rebuilds.saturating_add(1);
        if next.high_contrast_on && has_native_colors {
            let palette = next.palette();
            let mode = palette.theme_mode();
            let colors = palette.to_semantic_colors();
            self.cached_palette = Some(palette);
            self.cached_semantic = Some((mode, colors));
        } else {
            self.cached_palette = None;
            self.cached_semantic = None;
        }
        true
    }

    /// Last observed signature, if initialized.
    #[must_use]
    pub const fn signature(&self) -> Option<HighContrastSignature> {
        self.last
    }

    /// Whether OS high contrast was active in the last observed signature.
    #[must_use]
    pub const fn is_high_contrast(&self) -> bool {
        match self.last {
            Some(sig) => sig.high_contrast_on,
            None => false,
        }
    }

    /// Cached OS system palette (present when high contrast is active on a
    /// platform providing native system colours).
    #[must_use]
    pub const fn palette(&self) -> Option<SystemColorPalette> {
        self.cached_palette
    }

    /// Cached `(ThemeMode, SemanticColors)` derived from the OS palette.
    #[must_use]
    pub fn semantic_colors(&self) -> Option<(ThemeMode, SemanticColors)> {
        self.cached_semantic.clone()
    }

    /// Number of cache rebuilds performed so far (diagnostics & tests).
    #[must_use]
    pub const fn rebuild_count(&self) -> u64 {
        self.rebuilds
    }
}

static SYSTEM_HC_INITIALIZED: AtomicBool = AtomicBool::new(false);
static SYSTEM_HC_ACTIVE: AtomicBool = AtomicBool::new(false);
static SYSTEM_HC_CACHE: RwLock<Option<HighContrastSignatureCache>> = RwLock::new(None);

/// Refresh the process-wide cached OS high-contrast signature and derived
/// palette from the operating system.
///
/// Call this on window creation and from GPUI appearance-change notifications
/// (`Window::observe_window_appearance`). Returns `true` only if the
/// `(high_contrast_on, sys_colors)` signature actually changed.
pub fn refresh_system_high_contrast() -> bool {
    let sig = HighContrastSignature::query_system();
    let has_native_colors = cfg!(target_os = "windows");
    let changed = if let Ok(mut guard) = SYSTEM_HC_CACHE.write() {
        let cache = guard.get_or_insert_with(HighContrastSignatureCache::new);
        cache.update(sig, has_native_colors)
    } else {
        false
    };
    SYSTEM_HC_ACTIVE.store(sig.high_contrast_on, Ordering::Relaxed);
    SYSTEM_HC_INITIALIZED.store(true, Ordering::Release);
    changed
}

fn ensure_system_hc_initialized() {
    if !SYSTEM_HC_INITIALIZED.load(Ordering::Acquire) {
        let _ = refresh_system_high_contrast();
    }
}

/// Fast, zero-polling read of the cached OS high-contrast flag.
///
/// Lazily initializes once on first call; subsequent render-path checks read a
/// single atomic boolean with zero OS calls.
#[must_use]
pub fn system_high_contrast_cached() -> bool {
    ensure_system_hc_initialized();
    SYSTEM_HC_ACTIVE.load(Ordering::Relaxed)
}

/// Cached OS [`SystemColorPalette`] when OS high contrast is active on Windows
/// (`None` when OS high contrast is off or on non-Windows platforms).
#[must_use]
pub fn system_high_contrast_palette() -> Option<SystemColorPalette> {
    ensure_system_hc_initialized();
    if !SYSTEM_HC_ACTIVE.load(Ordering::Relaxed) {
        return None;
    }
    SYSTEM_HC_CACHE
        .read()
        .ok()
        .and_then(|guard| guard.as_ref().and_then(HighContrastSignatureCache::palette))
}

/// Cached `(ThemeMode, SemanticColors)` derived from the OS high-contrast
/// palette (`None` when OS high contrast is off or on non-Windows platforms).
#[must_use]
pub(crate) fn system_high_contrast_semantic_colors() -> Option<(ThemeMode, SemanticColors)> {
    ensure_system_hc_initialized();
    if !SYSTEM_HC_ACTIVE.load(Ordering::Relaxed) {
        return None;
    }
    SYSTEM_HC_CACHE.read().ok().and_then(|guard| {
        guard
            .as_ref()
            .and_then(HighContrastSignatureCache::semantic_colors)
    })
}

/// Fast-path check for whether high contrast is currently active under the
/// live `[accessibility] high_contrast` configuration.
#[must_use]
pub fn effective_high_contrast() -> bool {
    match crate::config::current().accessibility.high_contrast {
        HighContrastPreference::Off => false,
        HighContrastPreference::On => true,
        HighContrastPreference::System => system_high_contrast_cached(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::semantic::SemanticColor;

    fn assert_aaa_pairs(colors: &SemanticColors) {
        use SemanticColor::*;
        let aaa = ContrastLevel::AaaNormal.ratio();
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
            (DisabledForeground, Disabled),
        ] {
            let ratio = contrast_ratio(colors.get(fg), colors.get(bg));
            assert!(
                ratio >= aaa,
                "{} on {} contrast {ratio:.2} < AAA {aaa:.1}",
                fg.name(),
                bg.name()
            );
        }
        // Links must also meet AAA on Background, Surface, and SurfaceElevated.
        for bg in [Background, Surface, SurfaceElevated] {
            let ratio = contrast_ratio(colors.get(Link), colors.get(bg));
            assert!(
                ratio >= aaa,
                "link on {} contrast {ratio:.2} < AAA {aaa:.1}",
                bg.name()
            );
        }
        // Borders and dividers must be opaque and high-contrast against Background.
        assert!((colors.border.a - 1.0).abs() < f32::EPSILON);
        assert!((colors.divider.a - 1.0).abs() < f32::EPSILON);
        assert!((colors.selection.a - 1.0).abs() < f32::EPSILON);
        assert!(colors.shadow.a.abs() < f32::EPSILON);
        assert!(contrast_ratio(colors.border, colors.background) >= aaa);
    }

    #[test]
    fn built_in_high_contrast_palettes_meet_wcag_aaa() {
        assert_aaa_pairs(&SemanticColors::high_contrast_dark());
        assert_aaa_pairs(&SemanticColors::high_contrast_light());
    }

    #[test]
    fn all_eight_system_color_tokens_have_expected_win32_indices() {
        assert_eq!(SystemColor::ALL.len(), 8);
        assert_eq!(SystemColor::Window.win32_index(), 5);
        assert_eq!(SystemColor::WindowText.win32_index(), 8);
        assert_eq!(SystemColor::ButtonFace.win32_index(), 15);
        assert_eq!(SystemColor::ButtonText.win32_index(), 18);
        assert_eq!(SystemColor::Highlight.win32_index(), 13);
        assert_eq!(SystemColor::HighlightText.win32_index(), 14);
        assert_eq!(SystemColor::Hotlight.win32_index(), 26);
        assert_eq!(SystemColor::GrayText.win32_index(), 17);
    }

    #[test]
    fn luminance_polarity_detects_dark_and_light_windows() {
        // Windows Night Sky (#000000) & Aquatic (#202020) & Dusk (#2D3236) -> Dark
        assert_eq!(
            theme_mode_from_window_background(colorref_to_hsla(0x0000_0000)),
            ThemeMode::Dark
        );
        assert_eq!(
            theme_mode_from_window_background(colorref_to_hsla(0x0020_2020)),
            ThemeMode::Dark
        );
        assert_eq!(
            theme_mode_from_window_background(colorref_to_hsla(0x0036_322D)),
            ThemeMode::Dark
        );
        // Windows Desert (#FFFAEF) & High Contrast White (#FFFFFF) -> Light
        assert_eq!(
            theme_mode_from_window_background(colorref_to_hsla(0x00EF_FAFF)),
            ThemeMode::Light
        );
        assert_eq!(
            theme_mode_from_window_background(colorref_to_hsla(0x00FF_FFFF)),
            ThemeMode::Light
        );
    }

    #[test]
    fn windows_aquatic_and_desert_palettes_map_to_aaa_status_roles() {
        // Windows 11 Aquatic-like dark HC palette (COLORREF = 0x00BBGGRR)
        let aquatic = SystemColorPalette::from_colorrefs([
            0x0020_2020, // Window: #202020
            0x00FF_FFFF, // WindowText: #FFFFFF
            0x0020_2020, // ButtonFace: #202020
            0x00FF_FFFF, // ButtonText: #FFFFFF
            0x00F1_E98E, // Highlight: #8EE9F1
            0x0000_0000, // HighlightText: #000000
            0x00FE_C375, // Hotlight: #75C3FE
            0x00A6_A6A6, // GrayText: #A6A6A6
        ]);
        assert_eq!(aquatic.theme_mode(), ThemeMode::Dark);
        let dark_sem = aquatic.to_semantic_colors();
        assert!(contrast_ratio(dark_sem.destructive, dark_sem.background) >= 7.0);
        assert!(contrast_ratio(dark_sem.destructive_foreground, dark_sem.destructive) >= 7.0);
        assert!(contrast_ratio(dark_sem.success, dark_sem.background) >= 7.0);
        assert!(contrast_ratio(dark_sem.warning, dark_sem.background) >= 7.0);

        // Windows 11 Desert-like light HC palette (COLORREF = 0x00BBGGRR)
        let desert = SystemColorPalette::from_colorrefs([
            0x00EF_FAFF, // Window: #FFFAEF
            0x0000_003D, // WindowText: #3D0000
            0x00EF_FAFF, // ButtonFace: #FFFAEF
            0x0000_0020, // ButtonText: #200000
            0x0075_5490, // Highlight: #905475
            0x00FF_FFFF, // HighlightText: #FFFFFF
            0x0090_001C, // Hotlight: #1C0090
            0x0067_6767, // GrayText: #676767
        ]);
        assert_eq!(desert.theme_mode(), ThemeMode::Light);
        let light_sem = desert.to_semantic_colors();
        assert!(contrast_ratio(light_sem.destructive, light_sem.background) >= 7.0);
        assert!(contrast_ratio(light_sem.destructive_foreground, light_sem.destructive) >= 7.0);
        assert!(contrast_ratio(light_sem.success, light_sem.background) >= 7.0);
        assert!(contrast_ratio(light_sem.warning, light_sem.background) >= 7.0);
    }

    #[test]
    fn signature_cache_deduplicates_identical_events_and_rebuilds_on_change() {
        let mut cache = HighContrastSignatureCache::new();
        let off = HighContrastSignature {
            high_contrast_on: false,
            sys_colors: [0x00FF_FFFF; 8],
        };
        assert!(cache.update(off, true));
        assert_eq!(cache.rebuild_count(), 1);
        assert!(!cache.is_high_contrast());
        assert!(cache.palette().is_none());

        // Identical notification is deduplicated (zero rebuild).
        assert!(!cache.update(off, true));
        assert_eq!(cache.rebuild_count(), 1);

        // Enabling HC triggers a rebuild.
        let hc_dark = HighContrastSignature {
            high_contrast_on: true,
            sys_colors: [
                0x0000_0000,
                0x00FF_FFFF,
                0x0010_1010,
                0x00FF_FFFF,
                0x00FF_EB1A,
                0x0000_0000,
                0x0000_FFFF,
                0x003F_F23F,
            ],
        };
        assert!(cache.update(hc_dark, true));
        assert_eq!(cache.rebuild_count(), 2);
        assert!(cache.is_high_contrast());
        assert_eq!(
            cache.semantic_colors().map(|(mode, _)| mode),
            Some(ThemeMode::Dark)
        );

        // Repeated identical HC event (e.g. WM_THEMECHANGED + WM_SYSCOLORCHANGE burst)
        // does not trigger another rebuild.
        assert!(!cache.update(hc_dark, true));
        assert_eq!(cache.rebuild_count(), 2);

        // Changing a single system colour (e.g. Hotlight) invalidates the signature.
        let mut hc_dark_edited = hc_dark;
        hc_dark_edited.sys_colors[6] = 0x00FF_8000;
        assert!(cache.update(hc_dark_edited, true));
        assert_eq!(cache.rebuild_count(), 3);
    }
}
