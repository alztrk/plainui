//! Internationalization (i18n): locale parsing, string tables
//! with fallback chains and `{placeholder}` formatting,
//! plural-key selection, a reactive [`Translator`], and
//! locale-aware number grouping.
//!
//! This is a deliberately small, dependency-free subset (no
//! ICU): fallback is `lang-Script-REGION → lang-Script →
//! lang-REGION → lang → default locale → key`, plurals are the
//! `_one`/`_other` key convention, and number grouping covers
//! the common separator conventions per language.

use crate::reactive::Signal;
use gpui::App;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Parsed locale tag (`language[-Script][-REGION]`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Locale {
    /// Lowercase language subtag (2-3 letters normally).
    pub language: String,
    /// Script subtag (Titlecase, 4 letters) when present.
    pub script: Option<String>,
    /// Region subtag (UPPERCASE letters or 3 digits) when present.
    pub region: Option<String>,
}

impl Locale {
    /// Parse `"en"`, `"en-US"`, `"zh-Hans-CN"`, `"tr_TR"`…
    /// Returns `None` for empty/malformed input.
    #[must_use]
    pub fn parse(tag: &str) -> Option<Locale> {
        let normalized = tag.trim().replace('_', "-");
        if normalized.is_empty() {
            return None;
        }
        let mut parts = normalized.split('-');
        let language = parts.next()?.to_lowercase();
        if language.is_empty()
            || language.len() > 8
            || !language.chars().all(|c| c.is_ascii_alphabetic())
        {
            return None;
        }
        let mut script = None;
        let mut region = None;
        for part in parts {
            if part.is_empty() {
                return None;
            }
            if part.len() == 4
                && part.chars().all(|c| c.is_ascii_alphabetic())
                && region.is_none()
                && script.is_none()
            {
                let lower = part.to_lowercase();
                script = Some(lower[..1].to_uppercase() + &lower[1..]);
            } else if region.is_none() {
                region = Some(part.to_uppercase());
            } else {
                return None;
            }
        }
        Some(Locale {
            language,
            script,
            region,
        })
    }

    /// Language-only locale.
    #[must_use]
    pub fn language_only(language: impl Into<String>) -> Locale {
        Locale {
            language: language.into().to_lowercase(),
            script: None,
            region: None,
        }
    }

    /// Canonical BCP-47-style tag.
    #[must_use]
    pub fn to_bcp47(&self) -> String {
        let mut tag = self.language.clone();
        if let Some(script) = &self.script {
            tag.push('-');
            tag.push_str(script);
        }
        if let Some(region) = &self.region {
            tag.push('-');
            tag.push_str(region);
        }
        tag
    }

    /// Fallback chain from most to least specific.
    #[must_use]
    pub fn fallback_chain(&self) -> Vec<Locale> {
        let mut chain = vec![self.clone()];
        match (&self.script, &self.region) {
            (Some(script), Some(region)) => {
                chain.push(Locale {
                    language: self.language.clone(),
                    script: Some(script.clone()),
                    region: None,
                });
                chain.push(Locale {
                    language: self.language.clone(),
                    script: None,
                    region: Some(region.clone()),
                });
            }
            (Some(script), None) => {
                chain.push(Locale {
                    language: self.language.clone(),
                    script: Some(script.clone()),
                    region: None,
                });
            }
            (None, Some(region)) => {
                chain.push(Locale {
                    language: self.language.clone(),
                    script: None,
                    region: Some(region.clone()),
                });
            }
            (None, None) => {}
        }
        chain.push(Locale::language_only(self.language.clone()));
        chain.dedup();
        chain
    }
}

impl core::fmt::Display for Locale {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.to_bcp47())
    }
}

/// Translation table with a default locale fallback.
#[derive(Clone)]
pub struct StringTable {
    default_locale: Locale,
    entries: Rc<RefCell<HashMap<String, HashMap<String, String>>>>,
}

impl std::fmt::Debug for StringTable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("StringTable")
            .field("default_locale", &self.default_locale)
            .field("locales", &self.entries.borrow().len())
            .finish()
    }
}

impl StringTable {
    /// New table with `default_locale` as the final fallback.
    #[must_use]
    pub fn new(default_locale: Locale) -> StringTable {
        StringTable {
            default_locale,
            entries: Rc::new(RefCell::new(HashMap::new())),
        }
    }

    /// Default locale.
    #[must_use]
    pub fn default_locale(&self) -> &Locale {
        &self.default_locale
    }

    /// Set one translation.
    pub fn set(&self, locale: &Locale, key: &str, value: impl Into<String>) {
        self.entries
            .borrow_mut()
            .entry(locale.to_bcp47())
            .or_default()
            .insert(key.to_string(), value.into());
    }

    /// Bulk-set translations for one locale.
    pub fn extend<'a>(
        &self,
        locale: &Locale,
        entries: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) {
        let mut table = self.entries.borrow_mut();
        let slot = table.entry(locale.to_bcp47()).or_default();
        for (key, value) in entries {
            slot.insert(key.to_string(), value.to_string());
        }
    }

    fn lookup(&self, locale_key: &str, key: &str) -> Option<String> {
        self.entries
            .borrow()
            .get(locale_key)
            .and_then(|strings| strings.get(key).cloned())
    }

    /// Resolve `key` for `locale` through the fallback chain
    /// (locale chain, then default locale chain). `None` when
    /// no table on the chain defines it.
    #[must_use]
    pub fn get(&self, locale: &Locale, key: &str) -> Option<String> {
        for candidate in locale.fallback_chain() {
            if let Some(value) = self.lookup(&candidate.to_bcp47(), key) {
                return Some(value);
            }
        }
        for candidate in self.default_locale.fallback_chain() {
            if let Some(value) = self.lookup(&candidate.to_bcp47(), key) {
                return Some(value);
            }
        }
        None
    }

    /// Resolve + interpolate `{name}` placeholders from `args`.
    /// Missing placeholders are left as-is; a missing key
    /// returns the key itself (interpolated).
    #[must_use]
    pub fn format(&self, locale: &Locale, key: &str, args: &[(&str, String)]) -> String {
        let template = self.get(locale, key).unwrap_or_else(|| key.to_string());
        interpolate(&template, args)
    }

    /// Plural-aware resolution: `{key}_one` when `count == 1`,
    /// else `{key}_other`; falls back to the base `key`.
    #[must_use]
    pub fn plural(
        &self,
        locale: &Locale,
        key: &str,
        count: i64,
        args: &[(&str, String)],
    ) -> String {
        let suffix = if count == 1 { "_one" } else { "_other" };
        let suffixed = format!("{key}{suffix}");
        if self.get(locale, &suffixed).is_some() {
            return self.format(locale, &suffixed, args);
        }
        self.format(locale, key, args)
    }
}

fn interpolate(template: &str, args: &[(&str, String)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        if let Some(close) = after.find('}') {
            let name = &after[..close];
            if let Some((_, value)) = args.iter().find(|(candidate, _)| *candidate == name) {
                out.push_str(value);
            } else {
                out.push('{');
                out.push_str(name);
                out.push('}');
            }
            rest = &after[close + 1..];
        } else {
            out.push_str(&rest[open..]);
            rest = "";
            break;
        }
    }
    out.push_str(rest);
    out
}

/// Reactive translator: a [`StringTable`] plus the current
/// locale as a signal (bind views with `locale_signal().bind_view(..)`).
#[derive(Clone)]
pub struct Translator {
    table: StringTable,
    locale: Signal<String>,
}

// Debug shows the active locale only, not the string table.
#[allow(clippy::missing_fields_in_debug)]
impl std::fmt::Debug for Translator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Translator")
            .field("locale", &self.locale.get())
            .finish()
    }
}

impl Translator {
    /// New translator starting at `initial`.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // pub constructor: the table is stored by move in the Translator
    pub fn new(table: StringTable, initial: Locale) -> Translator {
        Translator {
            locale: Signal::new(initial.to_bcp47()),
            table,
        }
    }

    /// New translator at the table's default locale.
    #[must_use]
    pub fn new_default(table: StringTable) -> Translator {
        let initial = table.default_locale().clone();
        Translator::new(table, initial)
    }

    /// Underlying table.
    #[must_use]
    pub fn table(&self) -> &StringTable {
        &self.table
    }

    /// Current-locale signal (bind views to repaint on switch).
    #[must_use]
    pub fn locale_signal(&self) -> Signal<String> {
        self.locale.clone()
    }

    /// Current locale (parsed; falls back to the table default).
    #[must_use]
    pub fn locale(&self) -> Locale {
        Locale::parse(&self.locale.get()).unwrap_or_else(|| self.table.default_locale().clone())
    }

    /// Switch locale (notifies bound views).
    pub fn set_locale(&self, locale: &Locale, cx: &mut App) {
        self.locale.set(locale.to_bcp47(), cx);
    }

    /// Translate `key` in the current locale (key itself when missing).
    #[must_use]
    pub fn t(&self, key: &str) -> String {
        let locale = self.locale();
        self.table
            .get(&locale, key)
            .unwrap_or_else(|| key.to_string())
    }

    /// Translate + interpolate `{name}` placeholders.
    #[must_use]
    pub fn tf(&self, key: &str, args: &[(&str, String)]) -> String {
        self.table.format(&self.locale(), key, args)
    }

    /// Plural-aware translate ({count} is auto-bound when the
    /// caller passes it in `args` under `"count"` too).
    #[must_use]
    pub fn tp(&self, key: &str, count: i64, args: &[(&str, String)]) -> String {
        self.table.plural(&self.locale(), key, count, args)
    }
}

/// Locale-grouped number formatting:
/// `en` → `1,234,567.89`, `de`/`tr` → `1.234.567,89`,
/// `fr` → `1 234 567,89`, others → `en` style. Scientific
/// notation and non-finite values pass through `Display`.
#[must_use]
pub fn format_number(locale: &Locale, value: f64) -> String {
    if !value.is_finite() {
        return format!("{value}");
    }
    let raw = format!("{value}");
    if raw.contains(['e', 'E']) {
        return raw;
    }
    let (decimal_sep, group_sep): (char, char) = match locale.language.as_str() {
        "de" | "tr" => (',', '.'),
        "fr" => (',', ' '),
        _ => ('.', ','),
    };
    let (sign, unsigned) = match raw.strip_prefix('-') {
        Some(rest) => ("-", rest),
        None => ("", raw.as_str()),
    };
    let (int_part, frac_part) = match unsigned.split_once('.') {
        Some((int, frac)) => (int, Some(frac)),
        None => (unsigned, None),
    };
    let mut grouped = String::new();
    for (index, digit) in int_part.chars().enumerate() {
        if index > 0 && (int_part.len() - index) % 3 == 0 {
            grouped.push(group_sep);
        }
        grouped.push(digit);
    }
    match frac_part {
        Some(frac) => format!("{sign}{grouped}{decimal_sep}{frac}"),
        None => format!("{sign}{grouped}"),
    }
}
