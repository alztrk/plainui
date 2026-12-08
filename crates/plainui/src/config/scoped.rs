//! scoped (split from `mod.rs`; see the parent module docs).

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

use super::init::*;
use super::merge::*;
use super::name_parsing::*;
use super::presets_core::*;
use super::presets_misc::*;
use super::presets_motion_effects::*;
use super::presets_overlay::*;
use super::types::*;
use super::*;

thread_local! {
    static CURRENT_CONFIG: RefCell<Rc<PlainUIConfig>> =
        RefCell::new(Rc::new(PlainUIConfig::default()));
    static CONFIG_SCOPES: RefCell<Vec<Rc<PlainUIConfig>>> = RefCell::new(Vec::new());
}

/// The live configuration (scoped override if inside a scope, else
/// the process configuration). Cheap: an `Rc` clone.
#[must_use]
pub fn current() -> Rc<PlainUIConfig> {
    CONFIG_SCOPES.with(|scopes| {
        if let Some(top) = scopes.borrow().last() {
            return top.clone();
        }
        CURRENT_CONFIG.with(|current| current.borrow().clone())
    })
}

/// RAII guard for a scoped configuration (panic-safe pop on drop).
pub(crate) struct ScopedConfigGuard;

impl ScopedConfigGuard {
    /// Push `config` onto the scope stack.
    pub(crate) fn new(config: &Rc<PlainUIConfig>) -> ScopedConfigGuard {
        CONFIG_SCOPES.with(|scopes| scopes.borrow_mut().push(config.clone()));
        ScopedConfigGuard
    }
}

impl Drop for ScopedConfigGuard {
    fn drop(&mut self) {
        CONFIG_SCOPES.with(|scopes| {
            scopes.borrow_mut().pop();
        });
    }
}

/// Run `f` with `config` as the active scoped configuration.
pub(crate) fn with_scoped_config<R>(config: &Rc<PlainUIConfig>, f: impl FnOnce() -> R) -> R {
    let _guard = ScopedConfigGuard::new(config);
    f()
}

pub(super) fn set_current(config: PlainUIConfig) {
    CURRENT_CONFIG.with(|current| {
        *current.borrow_mut() = Rc::new(config);
    });
}

/// Apply this config's token/colour/font/shadow overrides to a
/// resolved theme. Called on every theme resolution; fast-path
/// returns immediately when nothing is overridden.
pub(crate) fn apply_config_overrides(theme: &mut Theme) {
    let config = current();
    if !config.has_overrides() {
        return;
    }
    let colors = match theme.mode {
        ThemeMode::Light => &config.light_colors,
        ThemeMode::Dark => &config.dark_colors,
    };
    for (role, color) in colors {
        theme.colors.set(*role, *color);
    }
    for (radius, value) in &config.radius_overrides {
        match radius {
            Radius::None => theme.tokens.radius_none = *value,
            Radius::Xs => theme.tokens.radius_xs = *value,
            Radius::Sm => theme.tokens.radius_sm = *value,
            Radius::Md => theme.tokens.radius_md = *value,
            Radius::Lg => theme.tokens.radius_lg = *value,
            Radius::Xl => theme.tokens.radius_xl = *value,
            Radius::TwoXl => theme.tokens.radius_2xl = *value,
            Radius::Full => {}
        }
    }
    for (width, value) in &config.border_overrides {
        match width {
            BorderWidth::None => theme.tokens.border_none = *value,
            BorderWidth::Hairline => theme.tokens.border_hairline = *value,
            BorderWidth::Thin => theme.tokens.border_thin = *value,
            BorderWidth::Medium => theme.tokens.border_medium = *value,
            BorderWidth::Thick => theme.tokens.border_thick = *value,
        }
    }
    if let Some(unit) = config.spacing_unit {
        theme.tokens.spacing_unit = unit;
    }
    if let Some(family) = &config.font_family {
        theme.tokens.typography.font_family = Some(family.clone().into());
    }
    if let Some(size) = config.font_size_base {
        theme.tokens.typography.size_base = size;
    }
    if let Some(multiplier) = config.line_height_multiplier {
        theme.tokens.typography.line_height_normal = theme.tokens.typography.size_base * multiplier;
    }
    if let Some(multiplier) = config.shadow_opacity {
        theme.colors.shadow.a = (theme.colors.shadow.a * multiplier).clamp(0.0, 1.0);
    }
}
