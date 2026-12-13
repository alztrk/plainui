use std::{
    cell::Cell,
    ffi::{c_uint, c_void},
};

use gpui::WindowAppearance;
use gpui_util::ResultExt;
use windows::Win32::{
    Graphics::Gdi::{
        COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_GRAYTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT,
        COLOR_HOTLIGHT, COLOR_WINDOW, COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
    },
    UI::{
        Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
        WindowsAndMessaging::{
            SPI_GETHIGHCONTRAST, SPI_GETWHEELSCROLLCHARS, SPI_GETWHEELSCROLLLINES,
            SPI_SETHIGHCONTRAST, SPI_SETWHEELSCROLLCHARS, SPI_SETWHEELSCROLLLINES,
            SYSTEM_PARAMETERS_INFO_ACTION, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
            SystemParametersInfoW,
        },
    },
};

/// Canonical 8 Win32 `GetSysColor` indices tracked for high-contrast sync.
pub(crate) const HIGH_CONTRAST_SYS_COLOR_INDICES: [SYS_COLOR_INDEX; 8] = [
    COLOR_WINDOW,
    COLOR_WINDOWTEXT,
    COLOR_BTNFACE,
    COLOR_BTNTEXT,
    COLOR_HIGHLIGHT,
    COLOR_HIGHLIGHTTEXT,
    COLOR_HOTLIGHT,
    COLOR_GRAYTEXT,
];

/// Cached `(high_contrast_on, sys_colors)` signature used to deduplicate
/// redundant Win32 theme/colour change notifications.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct HighContrastSignature {
    pub(crate) high_contrast_on: bool,
    pub(crate) sys_colors: [u32; 8],
}

impl HighContrastSignature {
    /// Query Windows for the current high-contrast flag and canonical 8
    /// system colours via `SPI_GETHIGHCONTRAST` + `GetSysColor`.
    pub(crate) fn query_system() -> Self {
        let mut hc = HIGHCONTRASTW {
            cbSize: std::mem::size_of::<HIGHCONTRASTW>() as u32,
            ..Default::default()
        };
        let high_contrast_on = unsafe {
            SystemParametersInfoW(
                SPI_GETHIGHCONTRAST,
                hc.cbSize,
                Some((&mut hc as *mut HIGHCONTRASTW).cast::<c_void>()),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS::default(),
            )
            .is_ok()
                && (hc.dwFlags.0 & HCF_HIGHCONTRASTON.0) != 0
        };
        let mut sys_colors = [0u32; 8];
        for (slot, index) in sys_colors
            .iter_mut()
            .zip(HIGH_CONTRAST_SYS_COLOR_INDICES.iter().copied())
        {
            *slot = unsafe { GetSysColor(index) };
        }
        Self {
            high_contrast_on,
            sys_colors,
        }
    }

    /// Infer dark/light polarity from `COLOR_WINDOW` relative luminance
    /// (`< 0.5` -> `Dark`, otherwise `Light`).
    pub(crate) fn preferred_appearance(&self) -> WindowAppearance {
        let raw = self.sys_colors[0];
        let r = (raw & 0xFF) as u8;
        let g = ((raw >> 8) & 0xFF) as u8;
        let b = ((raw >> 16) & 0xFF) as u8;
        if colorref_luminance(r, g, b) < 0.5 {
            WindowAppearance::Dark
        } else {
            WindowAppearance::Light
        }
    }
}

fn colorref_luminance(r: u8, g: u8, b: u8) -> f32 {
    let channel = |value: u8| -> f32 {
        let c = f32::from(value) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(r) + 0.7152 * channel(g) + 0.0722 * channel(b)
}

/// Per-window / settings signature cache for Windows high-contrast state.
#[derive(Default, Debug, Clone)]
pub(crate) struct HighContrastSettings {
    signature: Cell<HighContrastSignature>,
}

impl HighContrastSettings {
    pub(crate) fn new() -> Self {
        Self {
            signature: Cell::new(HighContrastSignature::query_system()),
        }
    }

    #[cfg(test)]
    pub(crate) fn from_signature(signature: HighContrastSignature) -> Self {
        Self {
            signature: Cell::new(signature),
        }
    }

    pub(crate) fn is_high_contrast(&self) -> bool {
        self.signature.get().high_contrast_on
    }

    /// Update the cached signature, returning `true` only when the
    /// `(high_contrast_on, sys_colors)` tuple actually changed.
    pub(crate) fn update_if_changed(&self, next: HighContrastSignature) -> bool {
        if self.signature.get() == next {
            return false;
        }
        self.signature.set(next);
        true
    }

    pub(crate) fn refresh_from_system(&self) -> bool {
        self.update_if_changed(HighContrastSignature::query_system())
    }
}

/// Windows settings pulled from SystemParametersInfo
/// https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-systemparametersinfow
#[derive(Default, Debug, Clone)]
pub(crate) struct WindowsSystemSettings {
    pub(crate) mouse_wheel_settings: MouseWheelSettings,
    pub(crate) high_contrast_settings: HighContrastSettings,
}

#[derive(Default, Debug, Clone)]
pub(crate) struct MouseWheelSettings {
    /// SEE: SPI_GETWHEELSCROLLCHARS
    pub(crate) wheel_scroll_chars: Cell<u32>,
    /// SEE: SPI_GETWHEELSCROLLLINES
    pub(crate) wheel_scroll_lines: Cell<u32>,
}

impl WindowsSystemSettings {
    pub(crate) fn new() -> Self {
        let mut settings = Self::default();
        settings.init();
        settings
    }

    fn init(&mut self) {
        self.mouse_wheel_settings.update();
        self.high_contrast_settings = HighContrastSettings::new();
    }

    pub(crate) fn update(&self, wparam: usize) {
        match SYSTEM_PARAMETERS_INFO_ACTION(wparam as u32) {
            SPI_SETWHEELSCROLLLINES | SPI_SETWHEELSCROLLCHARS => self.update_mouse_wheel_settings(),
            SPI_SETHIGHCONTRAST => {
                let _ = self.high_contrast_settings.refresh_from_system();
            }
            _ => {}
        }
    }

    fn update_mouse_wheel_settings(&self) {
        self.mouse_wheel_settings.update();
    }
}

impl MouseWheelSettings {
    fn update(&self) {
        self.update_wheel_scroll_chars();
        self.update_wheel_scroll_lines();
    }

    fn update_wheel_scroll_chars(&self) {
        let mut value = c_uint::default();
        let result = unsafe {
            SystemParametersInfoW(
                SPI_GETWHEELSCROLLCHARS,
                0,
                Some((&mut value) as *mut c_uint as *mut c_void),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS::default(),
            )
        };

        if result.log_err() != None && self.wheel_scroll_chars.get() != value {
            self.wheel_scroll_chars.set(value);
        }
    }

    fn update_wheel_scroll_lines(&self) {
        let mut value = c_uint::default();
        let result = unsafe {
            SystemParametersInfoW(
                SPI_GETWHEELSCROLLLINES,
                0,
                Some((&mut value) as *mut c_uint as *mut c_void),
                SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS::default(),
            )
        };

        if result.log_err() != None && self.wheel_scroll_lines.get() != value {
            self.wheel_scroll_lines.set(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn high_contrast_signature_deduplicates_and_tracks_polarity() {
        let initial = HighContrastSignature {
            high_contrast_on: false,
            sys_colors: [0x00FF_FFFF; 8],
        };
        let cache = HighContrastSettings::from_signature(initial);
        assert!(!cache.is_high_contrast());
        assert!(!cache.update_if_changed(initial));

        let dark_hc = HighContrastSignature {
            high_contrast_on: true,
            sys_colors: [0x0000_0000; 8],
        };
        assert_eq!(dark_hc.preferred_appearance(), WindowAppearance::Dark);
        assert!(cache.update_if_changed(dark_hc));
        assert!(cache.is_high_contrast());
        assert!(!cache.update_if_changed(dark_hc));

        let light_hc = HighContrastSignature {
            high_contrast_on: true,
            sys_colors: [0x00FF_FFFF; 8],
        };
        assert_eq!(light_hc.preferred_appearance(), WindowAppearance::Light);
        assert!(cache.update_if_changed(light_hc));
    }
}
