//! init (split from `mod.rs`; see the parent module docs).

use crate::components::scrollbar::{
    OverscrollBehavior, ScrollSnapAlign, ScrollbarStyle, ScrollbarVisibility,
};
use crate::components::tooltip::TooltipConfig;
use crate::overlay::OverlayPlacement;
use crate::semantic::SemanticColor;
use crate::style::Style;
use crate::theme::{Theme, ThemeMode};
use crate::tokens::{BorderWidth, Radius};
use gpui::Hsla;
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use super::merge::*;
use super::name_parsing::*;
use super::presets_core::*;
use super::presets_misc::*;
use super::presets_motion_effects::*;
use super::presets_overlay::*;
use super::scoped::*;
use super::types::*;
use super::*;

/// Namespace for initialization entry points.
pub struct PlainUI;

impl PlainUI {
    /// Initialize with auto-discovery (see module docs): explicit
    /// env/cwd/executable-adjacent `plainui.toml` if present, else
    /// built-in defaults. Call once at application startup.
    ///
    /// `theme.default = "system"` cannot be applied before a window
    /// exists; for that preference call
    /// `set_global_theme(Theme::system(window))` from your root view
    /// (or use light/dark here).
    pub fn init(cx: &mut gpui::App) -> Result<(), ConfigError> {
        let _ = cx;
        PlainUI::builder().init()
    }

    /// Initialize from an explicit config file path (must exist).
    pub fn init_with_config(
        path: impl AsRef<std::path::Path>,
        cx: &mut gpui::App,
    ) -> Result<(), ConfigError> {
        let _ = cx;
        let config = load_config_file(path.as_ref())?;
        apply_config(config);
        Ok(())
    }

    /// Start a customized initialization.
    #[must_use]
    pub fn builder() -> PlainUIBuilder {
        PlainUIBuilder {
            auto_discover: true,
            path: None,
            overrides: None,
        }
    }

    /// Re-run discovery and atomically swap the live config.
    /// The new config is fully parsed and validated first; on error
    /// the current config stays in effect.
    pub fn reload(cx: &mut gpui::App) -> Result<(), ConfigError> {
        let _ = cx;
        let config = discover_config()?;
        apply_config(config);
        Ok(())
    }

    /// Reload from an explicit path (atomically, see [`PlainUI::reload`]).
    pub fn reload_with_config(
        path: impl AsRef<std::path::Path>,
        cx: &mut gpui::App,
    ) -> Result<(), ConfigError> {
        let _ = cx;
        let config = load_config_file(path.as_ref())?;
        apply_config(config);
        Ok(())
    }

    /// The live configuration.
    #[must_use]
    pub fn config() -> Rc<PlainUIConfig> {
        current()
    }
}

pub(super) fn apply_config(config: PlainUIConfig) {
    crate::rendering::set_rendering_config(config.rendering);
    match config.theme_default {
        Some(ThemeDefault::Light) => crate::theme::set_global_theme(Theme::light()),
        Some(ThemeDefault::Dark) => crate::theme::set_global_theme(Theme::dark()),
        _ => {}
    }
    set_current(config);
}

/// Customizable initialization.
pub struct PlainUIBuilder {
    pub(super) auto_discover: bool,
    pub(super) path: Option<PathBuf>,
    pub(super) overrides: Option<PlainUIConfig>,
}

impl PlainUIBuilder {
    /// Enable/disable automatic discovery (default enabled).
    /// With discovery off and no explicit path, built-in defaults
    /// (plus any programmatic overrides) are used.
    #[must_use]
    pub fn auto_discover(mut self, enabled: bool) -> PlainUIBuilder {
        self.auto_discover = enabled;
        self
    }

    /// Explicit config file (takes precedence over discovery).
    #[must_use]
    pub fn config_path(mut self, path: impl Into<PathBuf>) -> PlainUIBuilder {
        self.path = Some(path.into());
        self
    }

    /// Programmatic overrides merged over the discovered config.
    #[must_use]
    pub fn overrides(mut self, config: PlainUIConfig) -> PlainUIBuilder {
        self.overrides = Some(config);
        self
    }

    /// Initialize the library.
    pub fn init(self) -> Result<(), ConfigError> {
        let mut config = if let Some(path) = &self.path {
            load_config_file(path)?
        } else if self.auto_discover {
            discover_config()?
        } else {
            PlainUIConfig::default()
        };
        if let Some(overrides) = self.overrides {
            config = config.merge_overrides(overrides);
        }
        apply_config(config);
        Ok(())
    }
}

#[cfg(feature = "toml-config")]
pub(super) fn load_config_file(path: &std::path::Path) -> Result<PlainUIConfig, ConfigError> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| ConfigError::Io(format!("{}: {e}", path.display())))?;
    from_toml_str(&text)
}

#[cfg(not(feature = "toml-config"))]
pub(super) fn load_config_file(_path: &std::path::Path) -> Result<PlainUIConfig, ConfigError> {
    Err(ConfigError::FeatureDisabled)
}

#[cfg(feature = "toml-config")]
pub(super) fn discover_config() -> Result<PlainUIConfig, ConfigError> {
    if let Ok(env_path) = std::env::var("PLAINUI_CONFIG") {
        let path = PathBuf::from(env_path);
        if !path.exists() {
            return Err(ConfigError::NotFound(path));
        }
        return load_config_file(&path);
    }
    let cwd_path = PathBuf::from("plainui.toml");
    if cwd_path.exists() {
        return load_config_file(&cwd_path);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let exe_path = dir.join("plainui.toml");
            if exe_path.exists() {
                return load_config_file(&exe_path);
            }
        }
    }
    Ok(PlainUIConfig::default())
}

#[cfg(not(feature = "toml-config"))]
pub(super) fn discover_config() -> Result<PlainUIConfig, ConfigError> {
    Ok(PlainUIConfig::default())
}

/// Parse a config from TOML text (schema v1). Used at init/reload
/// only — never during rendering.
pub fn from_toml_str(_input: &str) -> Result<PlainUIConfig, ConfigError> {
    #[cfg(feature = "toml-config")]
    {
        crate::config_schema::from_toml_str(_input)
    }
    #[cfg(not(feature = "toml-config"))]
    {
        Err(ConfigError::FeatureDisabled)
    }
}
