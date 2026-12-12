//! Fonts: runtime registration from bytes and font-stack
//! application to GPUI text styles.
//!
//! GPUI 0.2.2 registers fonts through its text system
//! (`add_fonts` from raw bytes) — there is no font-file
//! discovery API, so discovery stays with the application
//! (walk a directory in your code, pass the bytes here).
//! [`FontStack`] composes family + fallbacks onto a
//! `gpui::TextStyle`; theme typography tokens
//! (`font_family`/`font_fallbacks`) feed it via
//! [`FontStack::from_typography`].

use gpui::{TextStyle, Window};
use std::borrow::Cow;
use std::sync::Arc;

/// A font family plus ordered fallbacks.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FontStack {
    /// Primary family (`None` keeps the style's current family).
    pub family: Option<String>,
    /// Fallback families in priority order.
    pub fallbacks: Vec<String>,
}

impl FontStack {
    /// New stack with a primary family.
    #[must_use]
    pub fn new(family: impl Into<String>) -> FontStack {
        FontStack {
            family: Some(family.into()),
            fallbacks: Vec::new(),
        }
    }

    /// Stack from theme typography tokens.
    #[must_use]
    pub fn from_typography(tokens: &crate::tokens::TypographyTokens) -> FontStack {
        FontStack {
            family: tokens
                .font_family
                .as_ref()
                .map(std::string::ToString::to_string),
            fallbacks: tokens.font_fallbacks.as_ref().map_or_default(|fallbacks| {
                fallbacks
                    .iter()
                    .map(std::string::ToString::to_string)
                    .collect()
            }),
        }
    }

    /// Append a fallback family.
    #[must_use]
    pub fn fallback(mut self, family: impl Into<String>) -> FontStack {
        self.fallbacks.push(family.into());
        self
    }

    /// Apply to a text style (unset fields keep current values).
    pub fn apply(&self, style: &mut TextStyle) {
        if let Some(family) = &self.family {
            style.font_family = family.clone().into();
        }
        if !self.fallbacks.is_empty() {
            style.font_fallbacks = Some(gpui::FontFallbacks(Arc::new(self.fallbacks.clone())));
        }
    }

    /// Apply to a fresh default style and return it.
    #[must_use]
    pub fn to_text_style(&self) -> TextStyle {
        let mut style = TextStyle::default();
        self.apply(&mut style);
        style
    }
}

/// Register fonts from owned byte buffers with GPUI's text
/// system. Returns the GPUI error message on failure.
/// # Errors
///
/// Returns the GPUI text-system error message if the fonts cannot
/// be registered.
pub fn register_fonts(window: &mut Window, fonts: Vec<Vec<u8>>) -> Result<(), String> {
    let cows: Vec<Cow<'static, [u8]>> = fonts.into_iter().map(Cow::Owned).collect();
    window
        .text_system()
        .add_fonts(cows)
        .map_err(|error| error.to_string())
}

/// Register one embedded font (`include_bytes!` payload).
/// # Errors
///
/// Returns the GPUI text-system error message if the font cannot
/// be registered.
pub fn register_font_bytes(window: &mut Window, bytes: &'static [u8]) -> Result<(), String> {
    window
        .text_system()
        .add_fonts(vec![Cow::Borrowed(bytes)])
        .map_err(|error| error.to_string())
}

/// All font family names the text system knows (sorted,
/// de-duplicated by GPUI).
#[must_use]
pub fn available_font_families(window: &Window) -> Vec<String> {
    window.text_system().all_font_names()
}

/// Whether `family` is available (case-insensitive).
#[must_use]
pub fn has_font_family(window: &Window, family: &str) -> bool {
    window
        .text_system()
        .all_font_names()
        .iter()
        .any(|candidate| candidate.eq_ignore_ascii_case(family))
}
