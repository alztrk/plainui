//! values (split from `schema.rs`; see the parent module docs).

use crate::config::{ConfigError, parse_hex_color};
use crate::semantic::SemanticColors;
use crate::style::StyleColor;
use std::collections::HashMap;
use toml::Value as TomlValue;

pub(super) type Result<T> = std::result::Result<T, ConfigError>;

pub(super) fn validation(message: impl Into<String>) -> ConfigError {
    ConfigError::Validation(message.into())
}

pub(super) fn take(values: &mut HashMap<String, TomlValue>, path: &str) -> Option<TomlValue> {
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

#[allow(clippy::cast_possible_truncation)] // TOML numbers are narrowed to the f32 px/value domain by design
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
            Some(u64::try_from(n).unwrap_or(0)) // n >= 0 checked above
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

/// Process-wide deduplicating string interner for TOML config fields
/// whose public `Copy` config structs carry `&'static str`. Repeated
/// `PlainUI::reload()` calls reuse existing entries instead of leaking
/// fresh allocations on every reload.
pub(super) fn intern_str(text: &str) -> &'static str {
    use std::collections::HashSet;
    use std::sync::{Mutex, OnceLock};

    static POOL: OnceLock<Mutex<HashSet<&'static str>>> = OnceLock::new();
    let pool = POOL.get_or_init(|| Mutex::new(HashSet::new()));
    let mut guard = pool
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(&existing) = guard.get(text) {
        return existing;
    }
    let leaked: &'static str = Box::leak(text.to_owned().into_boxed_str());
    guard.insert(leaked);
    leaked
}

/// Process-wide deduplicating slice interner for `Copy`/`PartialEq`
/// config slices (font fallback lists, transition properties, animation
/// keyframes).
pub(super) fn intern_slice<T: PartialEq + Send + Sync + 'static>(items: Vec<T>) -> &'static [T] {
    use std::any::{Any, TypeId};
    use std::sync::{Mutex, OnceLock};

    static POOLS: OnceLock<Mutex<HashMap<TypeId, Box<dyn Any + Send>>>> = OnceLock::new();
    let pools = POOLS.get_or_init(|| Mutex::new(HashMap::new()));
    let mut guard = pools
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let entry = guard
        .entry(TypeId::of::<T>())
        .or_insert_with(|| Box::new(Vec::<&'static [T]>::new()));
    if let Some(pool) = entry.downcast_mut::<Vec<&'static [T]>>() {
        if let Some(&existing) = pool.iter().find(|slice| **slice == items.as_slice()) {
            return existing;
        }
        let leaked: &'static [T] = Box::leak(items.into_boxed_slice());
        pool.push(leaked);
        return leaked;
    }
    Box::leak(items.into_boxed_slice())
}
