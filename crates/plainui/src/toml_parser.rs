//! Minimal TOML subset parser for `plainui.toml`.
//!
//! Deliberately small and dependency-free (the `toml-config` cargo
//! feature can be turned off to exclude even this): sections,
//! dotted keys, strings (basic with escapes + literal), integers,
//! floats, booleans, and single-line arrays of scalars. Anything
//! outside the subset is a descriptive parse error, never a silent
//! misread. The document is flattened to full dotted paths, which
//! is all the configuration schema mapping needs.

use std::collections::{HashMap, HashSet};

/// A parsed scalar/array value.
#[derive(Clone, Debug, PartialEq)]
pub enum TomlValue {
    /// `"..."` or `'...'` string.
    Str(String),
    /// Integer.
    Int(i64),
    /// Float.
    Float(f64),
    /// Boolean.
    Bool(bool),
    /// Single-line array of scalars.
    Array(Vec<TomlValue>),
}

impl TomlValue {
    /// As f64 (ints widen).
    #[must_use]
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            TomlValue::Int(i) => Some(*i as f64),
            TomlValue::Float(f) => Some(*f),
            _ => None,
        }
    }

    /// As i64 (floats must be integral).
    #[must_use]
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            TomlValue::Int(i) => Some(*i),
            TomlValue::Float(f)
                if f.fract() == 0.0 && *f >= i64::MIN as f64 && *f <= i64::MAX as f64 =>
            {
                Some(*f as i64)
            }
            _ => None,
        }
    }
}

/// Flattened parsed document.
#[derive(Clone, Debug, Default)]
pub struct TomlDoc {
    /// Full dotted path → value.
    pub values: HashMap<String, TomlValue>,
    /// Declared table paths (including implicit parents).
    pub tables: HashSet<String>,
}

fn strip_comment(line: &str) -> &str {
    let mut in_str = false;
    let mut escaped = false;
    for (i, ch) in line.char_indices() {
        if escaped {
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_str => escaped = true,
            '"' => in_str = !in_str,
            '#' if !in_str => return &line[..i],
            _ => {}
        }
    }
    line
}

fn valid_segment(seg: &str) -> bool {
    !seg.is_empty()
        && seg
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

fn parse_string(raw: &str, line_no: usize) -> Result<String, String> {
    let raw = raw.trim();
    if let Some(rest) = raw.strip_prefix('"') {
        let mut out = String::new();
        let mut chars = rest.chars().peekable();
        while let Some(ch) = chars.next() {
            match ch {
                '"' => {
                    let leftover: String = chars.collect();
                    if leftover.trim().is_empty() {
                        return Ok(out);
                    }
                    return Err(format!("line {line_no}: trailing content after string"));
                }
                '\\' => match chars.next() {
                    Some('n') => out.push('\n'),
                    Some('t') => out.push('\t'),
                    Some('r') => out.push('\r'),
                    Some('"') => out.push('"'),
                    Some('\\') => out.push('\\'),
                    Some(other) => {
                        return Err(format!("line {line_no}: unsupported escape \\{other}"));
                    }
                    None => return Err(format!("line {line_no}: unterminated string")),
                },
                _ => out.push(ch),
            }
        }
        return Err(format!("line {line_no}: unterminated string"));
    }
    if let Some(rest) = raw.strip_prefix('\'') {
        return match rest.strip_suffix('\'') {
            Some(inner) => Ok(inner.to_string()),
            None => Err(format!("line {line_no}: unterminated literal string")),
        };
    }
    Err(format!("line {line_no}: expected string"))
}

fn parse_value(raw: &str, line_no: usize) -> Result<TomlValue, String> {
    let raw = raw.trim();
    if raw.starts_with('"') || raw.starts_with('\'') {
        return Ok(TomlValue::Str(parse_string(raw, line_no)?));
    }
    if raw.starts_with('[') {
        if !raw.ends_with(']') {
            return Err(format!(
                "line {line_no}: multi-line arrays are not supported by the plainui.toml subset parser"
            ));
        }
        let inner = raw[1..raw.len() - 1].trim();
        if inner.is_empty() {
            return Ok(TomlValue::Array(Vec::new()));
        }
        let mut items = Vec::new();
        for part in split_array(inner) {
            items.push(parse_value(part.trim(), line_no)?);
        }
        return Ok(TomlValue::Array(items));
    }
    if raw == "true" {
        return Ok(TomlValue::Bool(true));
    }
    if raw == "false" {
        return Ok(TomlValue::Bool(false));
    }
    let cleaned: String = raw.chars().filter(|c| *c != '_').collect();
    if let Ok(i) = cleaned.parse::<i64>() {
        return Ok(TomlValue::Int(i));
    }
    if let Ok(f) = cleaned.parse::<f64>() {
        return Ok(TomlValue::Float(f));
    }
    Err(format!("line {line_no}: unsupported value {raw:?}"))
}

fn split_array(inner: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut cur = String::new();
    let mut in_str = false;
    let mut escaped = false;
    for ch in inner.chars() {
        if escaped {
            cur.push(ch);
            escaped = false;
            continue;
        }
        match ch {
            '\\' if in_str => {
                cur.push(ch);
                escaped = true;
            }
            '"' => {
                in_str = !in_str;
                cur.push(ch);
            }
            ',' if !in_str => {
                parts.push(std::mem::take(&mut cur));
            }
            _ => cur.push(ch),
        }
    }
    if !cur.trim().is_empty() {
        parts.push(cur);
    }
    parts
}

/// Parse `input` into a flattened document.
pub fn parse(input: &str) -> Result<TomlDoc, String> {
    let mut doc = TomlDoc::default();
    let mut current_table = String::new();
    for (index, raw_line) in input.lines().enumerate() {
        let line_no = index + 1;
        let line = strip_comment(raw_line).trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            let Some(path) = rest.strip_suffix(']') else {
                return Err(format!("line {line_no}: malformed table header"));
            };
            let path = path.trim();
            if path.is_empty() || !path.split('.').all(valid_segment) {
                return Err(format!("line {line_no}: invalid table path {path:?}"));
            }
            if !doc.tables.insert(path.to_string()) {
                return Err(format!("line {line_no}: duplicate table [{path}]"));
            }
            // Record implicit parents too.
            let mut parent = String::new();
            for seg in path.split('.') {
                if !parent.is_empty() {
                    doc.tables.insert(parent.clone());
                }
                if parent.is_empty() {
                    parent = seg.to_string();
                } else {
                    parent.push('.');
                    parent.push_str(seg);
                }
            }
            current_table = path.to_string();
            continue;
        }
        let Some(eq) = line.find('=') else {
            return Err(format!("line {line_no}: expected `key = value`"));
        };
        let key = line[..eq].trim();
        if key.is_empty() || !key.split('.').all(valid_segment) {
            return Err(format!("line {line_no}: invalid key {key:?}"));
        }
        let value = parse_value(line[eq + 1..].trim(), line_no)?;
        let full = if current_table.is_empty() {
            key.to_string()
        } else {
            format!("{current_table}.{key}")
        };
        if doc.values.insert(full.clone(), value).is_some() {
            return Err(format!("line {line_no}: duplicate key {full:?}"));
        }
    }
    Ok(doc)
}
