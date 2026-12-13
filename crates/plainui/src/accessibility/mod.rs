//! Accessibility Engine: semantic roles, accessible naming/state,
//! and a real window-scoped accessibility tree built from component
//! registrations during paint.
//!
//! Honesty boundary (see `ACCESSIBILITY.md`): this module provides
//! the platform-independent semantic model — roles, names,
//! descriptions, states, relationships, bounds, focus tracking —
//! plus a snapshot/inspector API over the live tree. On Windows
//! the tree is bridged to UI Automation
//! ([`AccessibilityPlatform::WindowsUiAutomation`]): fragment
//! navigation plus Invoke/Toggle/SelectionItem/ExpandCollapse/
//! Value/RangeValue patterns dispatched as synthetic input at
//! element centres. No UIA events are raised, and macOS/Linux
//! report `MetadataOnly`. Metadata alone is never reported as
//! screen-reader support on platforms without a provider.

mod config;
mod element;
mod queries;
mod role;
mod system_colors;
mod tree;
mod uia;
pub use crate::theme::HighContrastThemePolicy;
pub use config::{AccessibilityConfig, AccessibilityInfo, ComponentAccessibilityConfig};
pub use element::{
    AccessibleElement, wrap_accessible, wrap_accessible_dynamic, wrap_accessible_with_actions,
};
pub(crate) use queries::path_key;
pub use queries::{
    AccessibilityPlatform, ContrastLevel, clear_window, contrast_ratio, meets_contrast, node_count,
    path_automation_id, relative_luminance,
};
pub use role::{AriaCurrent, HighContrastPreference, SemanticRole, system_high_contrast};
pub(crate) use system_colors::system_high_contrast_semantic_colors;
pub use system_colors::{
    HighContrastSignature, HighContrastSignatureCache, SystemColor, SystemColorPalette,
    colorref_to_hsla, effective_high_contrast, read_system_color, read_system_color_refs,
    read_system_colors, refresh_system_high_contrast, system_high_contrast_cached,
    system_high_contrast_palette, theme_mode_from_window_background,
};
pub(crate) use tree::sweep_accessibility;
pub use tree::{AccessibilityNode, accessibility_tree};
// `build_uia_snapshot` is consumed by the Windows sync and by
// unit tests on every platform; allow the unused re-export for
// non-Windows non-test builds.
pub use uia::uia_control_type;
#[allow(unused_imports)]
pub(crate) use uia::{build_uia_snapshot, sync_uia_snapshot};
