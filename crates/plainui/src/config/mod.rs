//! PlainUI configuration engine: zero-config defaults, optional
//! `plainui.toml` (feature `toml-config`, on by default), and
//! programmatic [`PlainUIConfig`] overrides sharing one schema.
//!
//! Discovery order at initialization (first found wins):
//! 1. explicitly given path ([`PlainUI::init_with_config`])
//! 2. `$PLAINUI_CONFIG`
//! 3. `./plainui.toml` in the working directory
//! 4. `plainui.toml` next to the executable
//! 5. built-in defaults
//!
//! A found-but-invalid file is an error — discovery never silently
//! falls through to another file. The library never creates or
//! modifies config files, never scans directories recursively, and
//! never reads/parses config during rendering: parsing happens only
//! at init or an explicit [`PlainUI::reload`], which parses and
//! validates fully before atomically swapping the live config (a
//! bad reload leaves the working config untouched).
//!
//! Precedence, lowest to highest: built-in defaults → config file →
//! programmatic overrides → scoped config → scoped/explicit theme
//! and per-component builders.

#[cfg(feature = "toml-config")]
pub(crate) mod schema;

mod init;
mod merge;
#[cfg(feature = "toml-config")]
mod name_parsing;
mod presets_core;
mod presets_misc;
mod presets_motion_effects;
mod presets_overlay;
mod scoped;
mod types;
pub use init::{PlainUI, PlainUIBuilder, from_toml_str};
pub use merge::{ComponentConfigMerge, default_breakpoint};
#[cfg(feature = "toml-config")]
pub(crate) use name_parsing::{
    border_from_name, parse_hex_color, parse_placement_name, radius_from_name, shadow_from_name,
};
pub use scoped::current;
pub(crate) use scoped::{apply_config_overrides, with_scoped_config};
pub use types::{
    ButtonDefaults, ConfigError, PalettePreset, PlainUIConfig, ScrollbarDefaults, ShadowPreset,
    StylePreset, ThemeDefault, TooltipDefaults, TypographyPreset, apply_palette,
};
