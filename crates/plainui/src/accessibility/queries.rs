//! queries (split from `mod.rs`; see the parent module docs).

use crate::style::Style;
use gpui::{
    AnyElement, App, Bounds, Display, Element, ElementId, FocusHandle, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, Pixels, Position, SharedString, Style as GpuiStyle,
    Window, WindowId, point, px,
};
use std::cell::RefCell;
use std::collections::HashMap;

use super::config::*;
use super::element::*;
use super::role::*;
use super::tree::*;
use super::uia::*;
use super::*;

/// Automation id for an element path (the stable runtime
/// identity used by UIA and semantic-action dispatch).
#[must_use]
pub fn path_automation_id(path: &[ElementId]) -> String {
    path_key(path)
}

pub(crate) use crate::lifecycle::path_key;

/// Number of live nodes for a window (diagnostics/inspector).
#[must_use]
pub fn node_count(window_id: WindowId) -> usize {
    ACCESSIBILITY_REGISTRY.with(|registry| registry.borrow().get(&window_id).map_or(0, Vec::len))
}

/// Drop all nodes for a window (window-close cleanup).
pub fn clear_window(window_id: WindowId) {
    ACCESSIBILITY_REGISTRY.with(|registry| {
        registry.borrow_mut().remove(&window_id);
    });
}

/// Native accessibility platform support actually implemented.
/// `MetadataOnly` = semantic tree only, no OS bridge yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccessibilityPlatform {
    /// Semantic model + tree only; no screen-reader bridge.
    MetadataOnly,
    /// Windows UI Automation provider (fragment tree + control
    /// patterns over synthetic input; no UIA events).
    WindowsUiAutomation,
    /// macOS Accessibility API (future).
    MacOsAccessibility,
    /// Linux AT-SPI (future).
    LinuxAtSpi,
}

impl AccessibilityPlatform {
    /// Support available on this build: on Windows the live tree
    /// is bridged to UI Automation (fragment navigation +
    /// Invoke/Toggle/SelectionItem/ExpandCollapse/Value/
    /// RangeValue patterns via synthetic input at element
    /// centres); elsewhere semantic metadata only. Native events
    /// are not raised on any platform.
    #[must_use]
    pub const fn current() -> AccessibilityPlatform {
        #[cfg(target_os = "windows")]
        {
            AccessibilityPlatform::WindowsUiAutomation
        }
        #[cfg(not(target_os = "windows"))]
        {
            AccessibilityPlatform::MetadataOnly
        }
    }
}

/// WCAG contrast level thresholds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContrastLevel {
    /// AA, normal text (4.5:1).
    AaNormal,
    /// AA, large text (3:1).
    AaLarge,
    /// AAA, normal text (7:1).
    AaaNormal,
    /// AAA, large text (4.5:1).
    AaaLarge,
}

impl ContrastLevel {
    /// Minimum contrast ratio.
    #[must_use]
    pub const fn ratio(self) -> f32 {
        match self {
            ContrastLevel::AaNormal | ContrastLevel::AaaLarge => 4.5,
            ContrastLevel::AaLarge => 3.0,
            ContrastLevel::AaaNormal => 7.0,
        }
    }
}

/// WCAG relative luminance of an `Hsla` colour.
#[must_use]
pub fn relative_luminance(color: Hsla) -> f32 {
    let rgba = crate::rendering::hsla_to_rgba8(color);
    let channel = |value: u8| -> f32 {
        let c = f32::from(value) / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(rgba[0]) + 0.7152 * channel(rgba[1]) + 0.0722 * channel(rgba[2])
}

/// WCAG contrast ratio between two colours (1.0..=21.0).
#[must_use]
pub fn contrast_ratio(first: Hsla, second: Hsla) -> f32 {
    let l1 = relative_luminance(first);
    let l2 = relative_luminance(second);
    let (lighter, darker) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (lighter + 0.05) / (darker + 0.05)
}

/// Whether `foreground` on `background` meets a WCAG level.
/// (Helper only — no theme is claimed accessible by default.)
#[must_use]
pub fn meets_contrast(foreground: Hsla, background: Hsla, level: ContrastLevel) -> bool {
    contrast_ratio(foreground, background) >= level.ratio()
}
