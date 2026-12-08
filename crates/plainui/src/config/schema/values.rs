//! values (split from `schema.rs`; see the parent module docs).

use crate::config::{
    ButtonDefaults, ConfigError, PlainUIConfig, ScrollbarDefaults, StylePreset, ThemeDefault,
    TooltipDefaults, border_from_name, parse_hex_color, parse_placement_name, radius_from_name,
    shadow_from_name,
};
use crate::semantic::SemanticColors;
use crate::style::{Style, StyleColor};
use crate::theme::{Theme, ThemeMode};
use std::collections::HashMap;
use toml::Value as TomlValue;

use super::parsers::*;
use super::style_keys::*;
use super::*;

pub(super) type Result<T> = std::result::Result<T, ConfigError>;

pub(super) fn validation(message: impl Into<String>) -> ConfigError {
    ConfigError::Validation(message.into())
}

pub(super) fn take<'a>(values: &mut HashMap<String, TomlValue>, path: &str) -> Option<TomlValue> {
    values.remove(path)
}

pub(super) fn want_str(
    values: &mut HashMap<String, TomlValue>,
    path: &str,
) -> Result<Option<String>> {
    Ok(match take(values, path) {
        Some(TomlValue::String(s)) => Some(s),
        Some(_) => return Err(validation(format!("{path}: expected a string"))),
        None => None,
    })
}

pub(super) fn want_f32(values: &mut HashMap<String, TomlValue>, path: &str) -> Result<Option<f32>> {
    Ok(match take(values, path) {
        Some(v) => Some(
            v.as_float()
                .or_else(|| v.as_integer().map(|i| i as f64))
                .ok_or_else(|| validation(format!("{path}: expected a number")))?
                as f32,
        ),
        None => None,
    })
}

pub(super) fn want_nonnegative(
    values: &mut HashMap<String, TomlValue>,
    path: &str,
) -> Result<Option<f32>> {
    let Some(value) = want_f32(values, path)? else {
        return Ok(None);
    };
    if value < 0.0 || !value.is_finite() {
        return Err(validation(format!(
            "{path}: must be a finite number >= 0, got {value}"
        )));
    }
    Ok(Some(value))
}

pub(super) fn want_positive(
    values: &mut HashMap<String, TomlValue>,
    path: &str,
) -> Result<Option<f32>> {
    let Some(value) = want_f32(values, path)? else {
        return Ok(None);
    };
    if value <= 0.0 || !value.is_finite() {
        return Err(validation(format!(
            "{path}: must be a finite number > 0, got {value}"
        )));
    }
    Ok(Some(value))
}

pub(super) fn want_bool(
    values: &mut HashMap<String, TomlValue>,
    path: &str,
) -> Result<Option<bool>> {
    Ok(match take(values, path) {
        Some(TomlValue::Boolean(b)) => Some(b),
        Some(_) => return Err(validation(format!("{path}: expected a boolean"))),
        None => None,
    })
}

pub(super) fn want_u64(values: &mut HashMap<String, TomlValue>, path: &str) -> Result<Option<u64>> {
    Ok(match take(values, path) {
        Some(v) => {
            let n = v
                .as_integer()
                .ok_or_else(|| validation(format!("{path}: expected an integer")))?;
            if n < 0 {
                return Err(validation(format!("{path}: must be >= 0, got {n}")));
            }
            Some(n as u64)
        }
        None => None,
    })
}

pub(super) fn want_color(value: &TomlValue, path: &str) -> Result<StyleColor> {
    let TomlValue::String(raw) = value else {
        return Err(validation(format!("{path}: expected a colour string")));
    };
    if let Some(role) = SemanticColors::role_from_name(raw) {
        return Ok(StyleColor::Semantic(role));
    }
    parse_hex_color(raw).map(StyleColor::Custom).ok_or_else(|| {
        validation(format!(
            "{path}: invalid colour {raw:?} (expected #RRGGBB or a semantic role)"
        ))
    })
}

/// Keys directly under `prefix.` (no further dots in the remainder).
pub(super) fn direct_keys(values: &HashMap<String, TomlValue>, prefix: &str) -> Vec<String> {
    values
        .keys()
        .filter_map(|key| {
            key.strip_prefix(prefix)
                .filter(|rest| !rest.contains('.'))
                .map(ToOwned::to_owned)
        })
        .collect()
}
