//! `plainui.toml` (schema v1) → [`PlainUIConfig`] mapping.
//!
//! Supported schema (all values optional; unknown fields are a
//! validation error, never silently ignored):
//!
//! ```text
//! schema = 1
//! [theme] default = "light" | "dark" | "system"
//! [colors.light] / [colors.dark]   <role> = "#RRGGBB[AA]"
//! [radius] / [border]              <token> = <px >= 0>
//! [spacing] unit = <px > 0>
//! [typography] font_family = "...", font_size = <px > 0>, line_height = <multiplier > 0>
//! [shadow] opacity = <multiplier >= 0>
//! [tooltip] placement/gap/padding/hover_delay/hide_delay/auto_flip/auto_shift
//! [scrollbar] width/style/visibility/auto_hide
//! [components.button] variant/size/radius
//! [styles.<name>]                  style keys (+ extends, .hover/.focus/.active/.disabled)
//! [tooltips.<name>]                text/placement/gap/padding/hover_delay/hide_delay/auto_flip/auto_shift
//! [themes.<name>]                  mode + colors.<role>
//! [variants.button.<name>]         style keys
//! [breakpoints]                    <name> = <px > 0>
//! ```
//!
//! Style keys: `background`, `foreground`/`text_color`,
//! `border_color`, `border_width`, `radius`, `padding`, `padding_x`,
//! `padding_y`, `padding_top/right/bottom/left`, `margin*` (same
//! shape), `gap`, `row_gap`, `column_gap`, `width`, `height`,
//! `min_width`, `min_height`, `max_width`, `max_height`, `opacity`
//! (0..=1), `font_family`, `font_size`, `line_height` (px),
//! `font_weight` is intentionally unsupported in v1 (no global
//! weight token exists), `shadow` (level name), `underline`,
//! `strikethrough`, `visible`, `extends` (styles only).
//! Colour values are `#RRGGBB[AA]` hex or a semantic role name.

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

type Result<T> = std::result::Result<T, ConfigError>;

fn validation(message: impl Into<String>) -> ConfigError {
    ConfigError::Validation(message.into())
}

fn take<'a>(values: &mut HashMap<String, TomlValue>, path: &str) -> Option<TomlValue> {
    values.remove(path)
}

fn want_str(values: &mut HashMap<String, TomlValue>, path: &str) -> Result<Option<String>> {
    Ok(match take(values, path) {
        Some(TomlValue::String(s)) => Some(s),
        Some(_) => return Err(validation(format!("{path}: expected a string"))),
        None => None,
    })
}

fn want_f32(values: &mut HashMap<String, TomlValue>, path: &str) -> Result<Option<f32>> {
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

fn want_nonnegative(values: &mut HashMap<String, TomlValue>, path: &str) -> Result<Option<f32>> {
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

fn want_positive(values: &mut HashMap<String, TomlValue>, path: &str) -> Result<Option<f32>> {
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

fn want_bool(values: &mut HashMap<String, TomlValue>, path: &str) -> Result<Option<bool>> {
    Ok(match take(values, path) {
        Some(TomlValue::Boolean(b)) => Some(b),
        Some(_) => return Err(validation(format!("{path}: expected a boolean"))),
        None => None,
    })
}

fn want_u64(values: &mut HashMap<String, TomlValue>, path: &str) -> Result<Option<u64>> {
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

fn want_color(value: &TomlValue, path: &str) -> Result<StyleColor> {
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
fn direct_keys(values: &HashMap<String, TomlValue>, prefix: &str) -> Vec<String> {
    values
        .keys()
        .filter_map(|key| {
            key.strip_prefix(prefix)
                .filter(|rest| !rest.contains('.'))
                .map(ToOwned::to_owned)
        })
        .collect()
}

fn style_from_keys(values: &mut HashMap<String, TomlValue>, prefix: &str) -> Result<Style> {
    let mut style = Style::new();
    for key in direct_keys(values, prefix) {
        let path = format!("{prefix}{key}");
        let value = take(values, &path).expect("key listed");
        match key.as_str() {
            "background" => style = style.bg(want_color(&value, &path)?),
            "foreground" | "text_color" => style = style.text_color(want_color(&value, &path)?),
            "border_color" => style = style.border_color(want_color(&value, &path)?),
            "border_width" => {
                let v = num(&value, &path)?;
                style = style.border_width(v);
            }
            "radius" => style = style.rounded(num(&value, &path)?),
            "padding" => style = style.p(num(&value, &path)?),
            "padding_x" => style = style.px(num(&value, &path)?),
            "padding_y" => style = style.py(num(&value, &path)?),
            "padding_top" => style = style.pt(num(&value, &path)?),
            "padding_right" => style = style.pr(num(&value, &path)?),
            "padding_bottom" => style = style.pb(num(&value, &path)?),
            "padding_left" => style = style.pl(num(&value, &path)?),
            "margin" => style = style.m(num(&value, &path)?),
            "margin_x" => style = style.mx(num(&value, &path)?),
            "margin_y" => style = style.my(num(&value, &path)?),
            "margin_top" => style = style.mt(num(&value, &path)?),
            "margin_right" => style = style.mr(num(&value, &path)?),
            "margin_bottom" => style = style.mb(num(&value, &path)?),
            "margin_left" => style = style.ml(num(&value, &path)?),
            "gap" => style = style.gap(num(&value, &path)?),
            "row_gap" => style = style.row_gap(num(&value, &path)?),
            "column_gap" => style = style.column_gap(num(&value, &path)?),
            "width" => style = style.w(num(&value, &path)?),
            "height" => style = style.h(num(&value, &path)?),
            "min_width" => style = style.min_w(num(&value, &path)?),
            "min_height" => style = style.min_h(num(&value, &path)?),
            "max_width" => style = style.max_w(num(&value, &path)?),
            "max_height" => style = style.max_h(num(&value, &path)?),
            "opacity" => {
                let v = num(&value, &path)?;
                if !(0.0..=1.0).contains(&v) {
                    return Err(validation(format!("{path}: opacity must be within 0..=1")));
                }
                style = style.opacity(v);
            }
            "font_family" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                // `Style` holds a static family name; TOML strings
                // are runtime-owned, so leak one small string per
                // named font (config-load time, bounded) — or reject
                // non-static usage by requiring env-independent
                // names. Documented in CONFIGURATION.md.
                let leaked: &'static str = Box::leak(s.clone().into_boxed_str());
                style = style.font_family(leaked);
            }
            "font_size" => style = style.font_size(num(&value, &path)?),
            "line_height" => style = style.line_height(num(&value, &path)?),
            "shadow" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a shadow level name")));
                };
                let level = shadow_from_name(s)
                    .ok_or_else(|| validation(format!("{path}: unknown shadow level {s:?}")))?;
                style = style.shadow(level);
            }
            "underline" => {
                let TomlValue::Boolean(b) = value else {
                    return Err(validation(format!("{path}: expected a boolean")));
                };
                style = style.underline(b);
            }
            "strikethrough" => {
                let TomlValue::Boolean(b) = value else {
                    return Err(validation(format!("{path}: expected a boolean")));
                };
                style = style.strikethrough(b);
            }
            "visible" => {
                let TomlValue::Boolean(b) = value else {
                    return Err(validation(format!("{path}: expected a boolean")));
                };
                style = style.visible(b);
            }
            "extends" => {
                // Handled by preset resolution, not a style field.
                values.insert(path, value);
            }
            _ => {
                // Leave unconsumed for the final unknown-field check.
                values.insert(path, value);
            }
        }
    }
    Ok(style)
}

fn num(value: &TomlValue, path: &str) -> Result<f32> {
    let v = value
        .as_float()
        .or_else(|| value.as_integer().map(|i| i as f64))
        .ok_or_else(|| validation(format!("{path}: expected a number")))? as f32;
    if v < 0.0 || !v.is_finite() {
        return Err(validation(format!(
            "{path}: must be a finite number >= 0, got {v}"
        )));
    }
    Ok(v)
}

fn preset_from(
    values: &mut HashMap<String, TomlValue>,
    name: &str,
    visiting: &mut Vec<String>,
) -> Result<StylePreset> {
    if visiting.iter().any(|n| n == name) {
        let chain = visiting.join(" -> ");
        return Err(validation(format!(
            "cyclic style preset inheritance: {chain} -> {name}"
        )));
    }
    let prefix = format!("styles.{name}");
    let extends = match values.get(&format!("{prefix}.extends")) {
        Some(TomlValue::String(base)) => Some(base.clone()),
        Some(_) => {
            return Err(validation(format!(
                "{prefix}.extends: expected a preset name string"
            )));
        }
        None => None,
    };
    let base = match &extends {
        Some(base_name) => {
            visiting.push(name.to_string());
            let resolved = preset_from(values, base_name, visiting);
            visiting.pop();
            resolved?
        }
        None => StylePreset::new(),
    };
    let _ = values.remove(&format!("{prefix}.extends"));
    Ok(StylePreset {
        style: base
            .style
            .merge(style_from_keys(values, &format!("{prefix}."))?),
        hover: base
            .hover
            .merge(style_from_keys(values, &format!("{prefix}.hover."))?),
        focus: base
            .focus
            .merge(style_from_keys(values, &format!("{prefix}.focus."))?),
        active: base
            .active
            .merge(style_from_keys(values, &format!("{prefix}.active."))?),
        disabled: base
            .disabled
            .merge(style_from_keys(values, &format!("{prefix}.disabled."))?),
    })
}

/// Parse TOML text into a validated [`PlainUIConfig`].
pub fn from_toml_str(input: &str) -> Result<PlainUIConfig> {
    let table: toml::Table = input
        .parse()
        .map_err(|e: toml::de::Error| ConfigError::Parse(e.to_string()))?;
    let mut values: HashMap<String, TomlValue> = HashMap::new();
    let mut tables: std::collections::HashSet<String> = std::collections::HashSet::new();
    flatten_table(&table, "", &mut values, &mut tables);
    struct Doc {
        tables: std::collections::HashSet<String>,
    }
    let doc = Doc { tables };
    let mut config = PlainUIConfig::default();

    if let Some(schema) = take(&mut values, "schema") {
        match schema.as_integer() {
            Some(1) => {}
            _ => {
                return Err(validation(format!(
                    "unsupported config schema version: {schema:?} (expected 1)"
                )));
            }
        }
    }

    if let Some(raw) = want_str(&mut values, "theme.default")? {
        config.theme_default = Some(match raw.trim().to_lowercase().as_str() {
            "light" => ThemeDefault::Light,
            "dark" => ThemeDefault::Dark,
            "system" => ThemeDefault::System,
            other => {
                return Err(validation(format!(
                    "theme.default: unknown value {other:?} (expected light, dark, or system)"
                )));
            }
        });
    }

    for (prefix, target_light) in [("colors.light.", true), ("colors.dark.", false)] {
        for key in direct_keys(&values, prefix) {
            let path = format!("{prefix}{key}");
            let Some(role) = SemanticColors::role_from_name(&key) else {
                return Err(validation(format!(
                    "{path}: unknown semantic colour role {key:?}"
                )));
            };
            let value = take(&mut values, &path).expect("listed key");
            let TomlValue::String(raw) = &value else {
                return Err(validation(format!("{path}: expected a #RRGGBB colour")));
            };
            let Some(color) = parse_hex_color(raw) else {
                return Err(validation(format!("{path}: invalid colour {raw:?}")));
            };
            if target_light {
                config = config.light_color(role, color);
            } else {
                config = config.dark_color(role, color);
            }
        }
    }

    for key in direct_keys(&values, "radius.") {
        let path = format!("radius.{key}");
        let Some(radius) = radius_from_name(&key) else {
            return Err(validation(format!("{path}: unknown radius token")));
        };
        if let Some(value) = want_nonnegative(&mut values, &path)? {
            config = config.radius(radius, value);
        }
    }
    for key in direct_keys(&values, "border.") {
        let path = format!("border.{key}");
        let Some(width) = border_from_name(&key) else {
            return Err(validation(format!("{path}: unknown border token")));
        };
        if let Some(value) = want_nonnegative(&mut values, &path)? {
            config = config.border(width, value);
        }
    }

    if let Some(unit) = want_positive(&mut values, "spacing.unit")? {
        config = config.spacing_unit(unit);
    }
    if let Some(family) = want_str(&mut values, "typography.font_family")? {
        config = config.font_family(family);
    }
    if let Some(size) = want_positive(&mut values, "typography.font_size")? {
        config = config.font_size(size);
    }
    if let Some(mult) = want_positive(&mut values, "typography.line_height")? {
        config = config.line_height(mult);
    }
    if let Some(raw) = want_str(&mut values, "typography.font_weight")? {
        let weight = match raw.trim().to_lowercase().as_str() {
            "thin" | "100" => crate::tokens::Weight::Thin,
            "extralight" | "extra-light" | "200" => crate::tokens::Weight::ExtraLight,
            "light" | "300" => crate::tokens::Weight::Light,
            "normal" | "400" => crate::tokens::Weight::Normal,
            "medium" | "500" => crate::tokens::Weight::Medium,
            "semibold" | "semi-bold" | "600" => crate::tokens::Weight::SemiBold,
            "bold" | "700" => crate::tokens::Weight::Bold,
            "extrabold" | "extra-bold" | "800" => crate::tokens::Weight::ExtraBold,
            "black" | "900" => crate::tokens::Weight::Black,
            other => {
                return Err(validation(format!(
                    "typography.font_weight: unknown weight {other:?}"
                )));
            }
        };
        config = config.font_weight(weight);
    }
    if let Some(opacity) = want_nonnegative(&mut values, "shadow.opacity")? {
        if opacity > 4.0 {
            return Err(validation("shadow.opacity: multiplier must be <= 4"));
        }
        config = config.shadow_opacity(opacity);
    }

    // Tooltip defaults.
    let mut tooltip = TooltipDefaults::default();
    if let Some(raw) = want_str(&mut values, "tooltip.placement")? {
        tooltip.placement = parse_placement_name(&raw)
            .ok_or_else(|| validation(format!("tooltip.placement: unknown placement {raw:?}")))?;
    }
    tooltip.gap = want_nonnegative(&mut values, "tooltip.gap")?;
    tooltip.padding = want_nonnegative(&mut values, "tooltip.padding")?;
    tooltip.hover_delay_ms = want_u64(&mut values, "tooltip.hover_delay")?;
    tooltip.hide_delay_ms = want_u64(&mut values, "tooltip.hide_delay")?;
    tooltip.auto_flip = want_bool(&mut values, "tooltip.auto_flip")?;
    tooltip.auto_shift = want_bool(&mut values, "tooltip.auto_shift")?;
    config.tooltip = tooltip;

    // Scrollbar defaults.
    let mut scrollbar = ScrollbarDefaults::default();
    scrollbar.width = want_positive(&mut values, "scrollbar.width")?;
    if let Some(raw) = want_str(&mut values, "scrollbar.style")? {
        scrollbar.style = Some(match raw.trim().to_lowercase().as_str() {
            "classic" => crate::components::scrollbar::ScrollbarStyle::Classic,
            "overlay" => crate::components::scrollbar::ScrollbarStyle::Overlay,
            other => {
                return Err(validation(format!(
                    "scrollbar.style: unknown value {other:?} (expected classic or overlay)"
                )));
            }
        });
    }
    let visibility = want_str(&mut values, "scrollbar.visibility")?;
    let auto_hide = want_bool(&mut values, "scrollbar.auto_hide")?;
    if visibility.is_some() && auto_hide.is_some() {
        return Err(validation(
            "scrollbar: set either visibility or auto_hide, not both",
        ));
    }
    scrollbar.visibility = match (visibility.as_deref(), auto_hide) {
        (Some(raw), _) => Some(match raw.trim().to_lowercase().as_str() {
            "auto" => crate::components::scrollbar::ScrollbarVisibility::Auto,
            "always" => crate::components::scrollbar::ScrollbarVisibility::Always,
            "hidden" => crate::components::scrollbar::ScrollbarVisibility::Hidden,
            other => {
                return Err(validation(format!(
                    "scrollbar.visibility: unknown value {other:?}"
                )));
            }
        }),
        (None, Some(true)) => Some(crate::components::scrollbar::ScrollbarVisibility::Auto),
        (None, Some(false)) => Some(crate::components::scrollbar::ScrollbarVisibility::Always),
        (None, None) => None,
    };
    config.scrollbar = scrollbar;

    // Button defaults.
    let mut button = ButtonDefaults::default();
    button.variant = want_str(&mut values, "components.button.variant")?;
    button.size = want_str(&mut values, "components.button.size")?;
    if let Some(raw) = want_str(&mut values, "components.button.radius")? {
        button.radius = Some(radius_from_name(&raw).ok_or_else(|| {
            validation(format!("components.button.radius: unknown token {raw:?}"))
        })?);
    }
    config.button = button.clone();

    // Breakpoints.
    for key in direct_keys(&values, "breakpoints.") {
        let path = format!("breakpoints.{key}");
        if let Some(value) = want_positive(&mut values, &path)? {
            if config.breakpoints.iter().any(|(n, _)| n == &key) {
                return Err(validation(format!("{path}: duplicate breakpoint")));
            }
            config.breakpoints.push((key, value));
        }
    }

    // Named layout presets.
    {
        use crate::layout::{
            LayoutAlignContent, LayoutAlignItems, LayoutConfig, LayoutDirection, LayoutJustify,
        };
        let mut layout_names: Vec<String> = Vec::new();
        for table in &doc.tables {
            if let Some(rest) = table.strip_prefix("layouts.") {
                let name = rest.split('.').next().unwrap_or(rest).to_string();
                if !layout_names.contains(&name) {
                    layout_names.push(name);
                }
            }
        }
        layout_names.sort();
        for name in &layout_names {
            let prefix = format!("layouts.{name}.");
            let mut layout = LayoutConfig::new();
            if let Some(raw) = want_str(&mut values, &format!("{prefix}direction"))? {
                layout.direction = Some(match raw.trim().to_lowercase().as_str() {
                    "row" => LayoutDirection::Row,
                    "column" => LayoutDirection::Column,
                    "row-reverse" => LayoutDirection::RowReverse,
                    "column-reverse" => LayoutDirection::ColumnReverse,
                    other => {
                        return Err(validation(format!(
                            "{prefix}direction: unknown direction {other:?}"
                        )));
                    }
                });
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}align_items"))? {
                layout.align_items = Some(match raw.trim().to_lowercase().as_str() {
                    "start" => LayoutAlignItems::Start,
                    "center" => LayoutAlignItems::Center,
                    "end" => LayoutAlignItems::End,
                    "stretch" => LayoutAlignItems::Stretch,
                    "baseline" => LayoutAlignItems::Baseline,
                    other => {
                        return Err(validation(format!(
                            "{prefix}align_items: unknown value {other:?}"
                        )));
                    }
                });
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}justify"))? {
                layout.justify = Some(match raw.trim().to_lowercase().as_str() {
                    "start" => LayoutJustify::Start,
                    "center" => LayoutJustify::Center,
                    "end" => LayoutJustify::End,
                    "between" => LayoutJustify::Between,
                    "around" => LayoutJustify::Around,
                    "evenly" => LayoutJustify::Evenly,
                    other => {
                        return Err(validation(format!(
                            "{prefix}justify: unknown value {other:?}"
                        )));
                    }
                });
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}align_content"))? {
                layout.align_content = Some(match raw.trim().to_lowercase().as_str() {
                    "start" => LayoutAlignContent::Start,
                    "center" => LayoutAlignContent::Center,
                    "end" => LayoutAlignContent::End,
                    "between" => LayoutAlignContent::Between,
                    "around" => LayoutAlignContent::Around,
                    "evenly" => LayoutAlignContent::Evenly,
                    "stretch" => LayoutAlignContent::Stretch,
                    other => {
                        return Err(validation(format!(
                            "{prefix}align_content: unknown value {other:?}"
                        )));
                    }
                });
            }
            layout.wrap = want_bool(&mut values, &format!("{prefix}wrap"))?;
            layout.gap = want_nonnegative(&mut values, &format!("{prefix}gap"))?;
            layout.row_gap = want_nonnegative(&mut values, &format!("{prefix}row_gap"))?;
            layout.column_gap = want_nonnegative(&mut values, &format!("{prefix}column_gap"))?;
            layout.padding = want_nonnegative(&mut values, &format!("{prefix}padding"))?;
            config = config.layout_preset(name.clone(), layout);
        }
    }

    // --- Badge / Tabs custom variant registries (parsed first so
    // component variant references can be validated against them).
    for (section, target) in [("variants.badge.", 0usize), ("variants.tabs.", 1usize)] {
        let mut names: Vec<String> = Vec::new();
        for table in &doc.tables {
            if let Some(rest) = table.strip_prefix(section) {
                let name = rest.split('.').next().unwrap_or(rest).to_string();
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names.sort();
        for name in &names {
            let style = style_from_keys(&mut values, &format!("{section}{name}."))?;
            if target == 0 {
                config.badge_variants.push((name.clone(), style));
            } else {
                config.tabs_variants.push((name.clone(), style));
            }
        }
    }

    // --- Per-component defaults ([components.*]) ---
    {
        use crate::components::avatar::AvatarSize;
        use crate::components::badge::{BadgeSize, BadgeVariant};
        use crate::components::separator::Orientation;
        use crate::components::skeleton::SkeletonShape;
        use crate::components::tabs::TabsVariant;
        use crate::tokens::{TextSize, Weight};

        if let Some(raw) = want_str(&mut values, "components.badge.variant")? {
            let name = raw.trim().to_lowercase();
            let builtin = match name.as_str() {
                "solid" => Some(BadgeVariant::Solid),
                "secondary" => Some(BadgeVariant::Secondary),
                "soft" => Some(BadgeVariant::Soft),
                "outline" => Some(BadgeVariant::Outline),
                "destructive" => Some(BadgeVariant::Destructive),
                "success" => Some(BadgeVariant::Success),
                "warning" => Some(BadgeVariant::Warning),
                "info" => Some(BadgeVariant::Info),
                _ => None,
            };
            if let Some(variant) = builtin {
                config.badge.variant = Some(variant);
            } else if let Some(style) = config.badge_variant_named(&name) {
                config.badge.custom_variant = Some(style);
            } else {
                return Err(validation(format!(
                    "components.badge.variant: unknown variant {raw:?}"
                )));
            }
        }
        if let Some(raw) = want_str(&mut values, "components.badge.size")? {
            config.badge.size = Some(match raw.trim().to_lowercase().as_str() {
                "sm" => BadgeSize::Sm,
                "md" => BadgeSize::Md,
                other => {
                    return Err(validation(format!(
                        "components.badge.size: unknown size {other:?}"
                    )));
                }
            });
        }
        config.badge.dot = want_bool(&mut values, "components.badge.dot")?;

        config.card.elevated = want_bool(&mut values, "components.card.elevated")?;
        config.card.padding_steps = want_nonnegative(&mut values, "components.card.padding_steps")?;
        if let Some(raw) = values.remove("components.card.background") {
            let value = TomlValue::String(raw.as_str().unwrap_or_default().to_string());
            config.card.background = Some(want_color(&value, "components.card.background")?);
        }

        config.checkbox.checked = want_bool(&mut values, "components.checkbox.checked")?;
        config.checkbox.indeterminate =
            want_bool(&mut values, "components.checkbox.indeterminate")?;
        config.checkbox.disabled = want_bool(&mut values, "components.checkbox.disabled")?;
        config.switch.checked = want_bool(&mut values, "components.switch.checked")?;
        config.switch.disabled = want_bool(&mut values, "components.switch.disabled")?;
        config.slider.disabled = want_bool(&mut values, "components.slider.disabled")?;
        config.slider.step = want_positive(&mut values, "components.slider.step")?;

        if let Some(raw) = want_str(&mut values, "components.separator.orientation")? {
            config.separator.orientation = Some(match raw.trim().to_lowercase().as_str() {
                "horizontal" => Orientation::Horizontal,
                "vertical" => Orientation::Vertical,
                other => {
                    return Err(validation(format!(
                        "components.separator.orientation: unknown value {other:?}"
                    )));
                }
            });
        }
        config.separator.decorative = want_bool(&mut values, "components.separator.decorative")?;
        if let Some(raw) = want_str(&mut values, "components.separator.role")? {
            config.separator.role =
                Some(SemanticColors::role_from_name(&raw).ok_or_else(|| {
                    validation(format!("components.separator.role: unknown role {raw:?}"))
                })?);
        }

        config.progress.indeterminate =
            want_bool(&mut values, "components.progress.indeterminate")?;
        config.progress.show_label = want_bool(&mut values, "components.progress.show_label")?;
        config.progress.height_steps =
            want_nonnegative(&mut values, "components.progress.height_steps")?;

        if let Some(raw) = want_str(&mut values, "components.label.size")? {
            config.label.size = Some(match raw.trim().to_lowercase().as_str() {
                "xs" => TextSize::Xs,
                "sm" => TextSize::Sm,
                "base" => TextSize::Base,
                "md" => TextSize::Md,
                "lg" => TextSize::Lg,
                "xl" => TextSize::Xl,
                other => {
                    return Err(validation(format!(
                        "components.label.size: unknown size {other:?}"
                    )));
                }
            });
        }
        if let Some(raw) = want_str(&mut values, "components.label.weight")? {
            config.label.weight = Some(match raw.trim().to_lowercase().as_str() {
                "500" | "medium" => Weight::Medium,
                "600" | "semibold" | "semi-bold" => Weight::SemiBold,
                "700" | "bold" => Weight::Bold,
                "400" | "normal" => Weight::Normal,
                "300" | "light" => Weight::Light,
                other => {
                    return Err(validation(format!(
                        "components.label.weight: unknown weight {other:?}"
                    )));
                }
            });
        }
        config.label.required = want_bool(&mut values, "components.label.required")?;

        if let Some(raw) = want_str(&mut values, "components.avatar.size")? {
            config.avatar.size = Some(match raw.trim().to_lowercase().as_str() {
                "xs" => AvatarSize::Xs,
                "sm" => AvatarSize::Sm,
                "md" => AvatarSize::Md,
                "lg" => AvatarSize::Lg,
                "xl" => AvatarSize::Xl,
                other => {
                    return Err(validation(format!(
                        "components.avatar.size: unknown size {other:?}"
                    )));
                }
            });
        }

        config.spinner.size_px = want_positive(&mut values, "components.spinner.size")?;
        config.spinner.duration_ms = want_u64(&mut values, "components.spinner.duration_ms")?;
        if let Some(raw) = values.remove("components.spinner.color") {
            let value = TomlValue::String(raw.as_str().unwrap_or_default().to_string());
            config.spinner.color = Some(want_color(&value, "components.spinner.color")?);
        }

        if let Some(raw) = want_str(&mut values, "components.skeleton.shape")? {
            config.skeleton.shape = Some(match raw.trim().to_lowercase().as_str() {
                "block" => SkeletonShape::Block,
                "circle" => SkeletonShape::Circle,
                "text" => SkeletonShape::Text,
                other => {
                    return Err(validation(format!(
                        "components.skeleton.shape: unknown shape {other:?}"
                    )));
                }
            });
        }
        if let Some(lines) = want_u64(&mut values, "components.skeleton.lines")? {
            config.skeleton.lines = Some(
                usize::try_from(lines)
                    .map_err(|_| validation("components.skeleton.lines: value too large"))?,
            );
        }

        if let Some(raw) = want_str(&mut values, "components.tabs.variant")? {
            let name = raw.trim().to_lowercase();
            match name.as_str() {
                "underline" => config.tabs.variant = Some(TabsVariant::Underline),
                "segmented" => config.tabs.variant = Some(TabsVariant::Segmented),
                _ => {
                    if let Some(style) = config.tabs_variant_named(&name) {
                        config.tabs.custom_variant = Some(style);
                    } else {
                        return Err(validation(format!(
                            "components.tabs.variant: unknown variant {raw:?}"
                        )));
                    }
                }
            }
        }

        if let Some(raw) = want_str(&mut values, "components.select.placeholder")? {
            config.select.placeholder = Some(Box::leak(raw.into_boxed_str()) as &'static str);
        }
        config.select.disabled = want_bool(&mut values, "components.select.disabled")?;
        config.radio.disabled = want_bool(&mut values, "components.radio.disabled")?;

        if let Some(raw) = want_str(&mut values, "components.input.placeholder")? {
            config.input.placeholder = Some(Box::leak(raw.into_boxed_str()) as &'static str);
        }
        config.input.disabled = want_bool(&mut values, "components.input.disabled")?;
        config.input.readonly = want_bool(&mut values, "components.input.readonly")?;
        config.input.password = want_bool(&mut values, "components.input.password")?;
    }

    // --- Named registries: typographies, shadows, palettes,
    // container queries, icons, responsive conditions ---
    {
        let mut names: Vec<String> = Vec::new();
        for table in &doc.tables {
            for prefix in [
                "typographies.",
                "shadows.",
                "palettes.",
                "container_queries.",
                "icons.",
                "responsive.",
            ] {
                if let Some(rest) = table.strip_prefix(prefix) {
                    let name = rest.split('.').next().unwrap_or(rest).to_string();
                    if !names.contains(&name) {
                        names.push(name);
                    }
                }
            }
        }
        names.sort();
        for name in &names {
            let mut preset = crate::config::TypographyPreset::default();
            preset.font_family =
                want_str(&mut values, &format!("typographies.{name}.font_family"))?;
            preset.font_size =
                want_positive(&mut values, &format!("typographies.{name}.font_size"))?;
            preset.line_height =
                want_positive(&mut values, &format!("typographies.{name}.line_height"))?;
            if preset.font_family.is_some()
                || preset.font_size.is_some()
                || preset.line_height.is_some()
            {
                config = config.typography_preset(name.clone(), preset);
            }
            let mut shadow = crate::config::ShadowPreset::default();
            if let Some(raw) = want_str(&mut values, &format!("shadows.{name}.level"))? {
                shadow.level = Some(shadow_from_name(&raw).ok_or_else(|| {
                    validation(format!("shadows.{name}.level: unknown level {raw:?}"))
                })?);
            }
            shadow.opacity = want_nonnegative(&mut values, &format!("shadows.{name}.opacity"))?;
            if shadow.level.is_some() || shadow.opacity.is_some() {
                config = config.shadow_preset(name.clone(), shadow);
            }
            let mut palette = crate::config::PalettePreset::default();
            for (prefix, light) in [
                (format!("palettes.{name}.light."), true),
                (format!("palettes.{name}.dark."), false),
            ] {
                for key in direct_keys(&values, &prefix) {
                    let path = format!("{prefix}{key}");
                    let Some(role) = SemanticColors::role_from_name(&key) else {
                        return Err(validation(format!("{path}: unknown semantic role")));
                    };
                    let value = take(&mut values, &path).expect("listed key");
                    let TomlValue::String(raw) = &value else {
                        return Err(validation(format!("{path}: expected a colour")));
                    };
                    let Some(color) = parse_hex_color(raw) else {
                        return Err(validation(format!("{path}: invalid colour {raw:?}")));
                    };
                    if light {
                        palette.light.push((role, color));
                    } else {
                        palette.dark.push((role, color));
                    }
                }
            }
            if !palette.light.is_empty() || !palette.dark.is_empty() {
                config = config.palette_preset(name.clone(), palette);
            }
            let mut condition = crate::responsive::ContainerCondition::new();
            condition.min_width =
                want_nonnegative(&mut values, &format!("container_queries.{name}.min_width"))?;
            condition.max_width =
                want_nonnegative(&mut values, &format!("container_queries.{name}.max_width"))?;
            condition.min_height =
                want_nonnegative(&mut values, &format!("container_queries.{name}.min_height"))?;
            condition.max_height =
                want_nonnegative(&mut values, &format!("container_queries.{name}.max_height"))?;
            if condition.min_width.is_some()
                || condition.max_width.is_some()
                || condition.min_height.is_some()
                || condition.max_height.is_some()
            {
                config = config.container_query_preset(name.clone(), condition);
            }
            let mut icon = crate::icons::IconConfig::new();
            icon.size = want_positive(&mut values, &format!("icons.{name}.size"))?;
            if let Some(raw) = values.remove(&format!("icons.{name}.color")) {
                let value = TomlValue::String(raw.as_str().unwrap_or_default().to_string());
                icon = icon.color(want_color(&value, &format!("icons.{name}.color"))?);
            }
            icon.opacity = want_nonnegative(&mut values, &format!("icons.{name}.opacity"))?;
            if icon.size.is_some() || icon.color.is_some() || icon.opacity.is_some() {
                config = config.icon_preset(name.clone(), icon);
            }
            let mut responsive = crate::responsive::ResponsiveCondition::new();
            responsive.min_width =
                want_nonnegative(&mut values, &format!("responsive.{name}.min_width"))?;
            responsive.max_width =
                want_nonnegative(&mut values, &format!("responsive.{name}.max_width"))?;
            responsive.min_height =
                want_nonnegative(&mut values, &format!("responsive.{name}.min_height"))?;
            responsive.max_height =
                want_nonnegative(&mut values, &format!("responsive.{name}.max_height"))?;
            if let Some(raw) = want_str(&mut values, &format!("responsive.{name}.orientation"))? {
                responsive.orientation = Some(match raw.trim().to_lowercase().as_str() {
                    "portrait" => crate::responsive::ResponsiveOrientation::Portrait,
                    "landscape" => crate::responsive::ResponsiveOrientation::Landscape,
                    other => {
                        return Err(validation(format!(
                            "responsive.{name}.orientation: unknown value {other:?}"
                        )));
                    }
                });
            }
            responsive.min_scale =
                want_positive(&mut values, &format!("responsive.{name}.min_scale"))?;
            responsive.max_scale =
                want_positive(&mut values, &format!("responsive.{name}.max_scale"))?;
            if responsive.min_width.is_some()
                || responsive.max_width.is_some()
                || responsive.min_height.is_some()
                || responsive.max_height.is_some()
                || responsive.orientation.is_some()
                || responsive.min_scale.is_some()
                || responsive.max_scale.is_some()
            {
                config = config.responsive_preset(name.clone(), responsive);
            }
        }
    }

    // Style presets (names from the styles table and its children).
    let mut style_names: Vec<String> = Vec::new();
    for table in &doc.tables {
        if let Some(rest) = table.strip_prefix("styles.") {
            let name = rest.split('.').next().unwrap_or(rest).to_string();
            if !style_names.contains(&name) {
                style_names.push(name);
            }
        }
    }
    style_names.sort();
    for name in &style_names {
        let preset = preset_from(&mut values, name, &mut Vec::new())?;
        config = config.style_preset(name.clone(), preset);
    }

    // Named tooltips.
    let mut tooltip_names: Vec<String> = Vec::new();
    for table in &doc.tables {
        if let Some(rest) = table.strip_prefix("tooltips.") {
            let name = rest.split('.').next().unwrap_or(rest).to_string();
            if !tooltip_names.contains(&name) {
                tooltip_names.push(name);
            }
        }
    }
    tooltip_names.sort();
    for name in &tooltip_names {
        let prefix = format!("tooltips.{name}.");
        values.remove(&format!("{prefix}text"));
        let text = match take(&mut values, &format!("{prefix}text")) {
            Some(TomlValue::String(s)) => Box::leak(s.into_boxed_str()) as &'static str,
            Some(_) => {
                return Err(validation(format!("{prefix}text: expected a string")));
            }
            None => "",
        };
        let mut tip = crate::components::tooltip::TooltipConfig::new(text);
        if let Some(raw) = want_str(&mut values, &format!("{prefix}placement"))? {
            match parse_placement_name(&raw) {
                Some(None) => tip = tip.auto(),
                Some(Some(p)) => tip = tip.placement(p),
                None => {
                    return Err(validation(format!(
                        "{prefix}placement: unknown placement {raw:?}"
                    )));
                }
            }
        }
        if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}gap"))? {
            tip = tip.gap(v);
        }
        if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}padding"))? {
            tip = tip.padding(v);
        }
        if let Some(v) = want_u64(&mut values, &format!("{prefix}hover_delay"))? {
            tip = tip.hover_delay(v);
        }
        if let Some(v) = want_u64(&mut values, &format!("{prefix}hide_delay"))? {
            tip = tip.hide_delay(v);
        }
        if let Some(v) = want_bool(&mut values, &format!("{prefix}auto_flip"))? {
            tip = tip.auto_flip(v);
        }
        if let Some(v) = want_bool(&mut values, &format!("{prefix}auto_shift"))? {
            tip = tip.auto_shift(v);
        }
        config = config.tooltip_preset(name.clone(), tip);
    }

    // Named themes.
    let mut theme_names: Vec<String> = Vec::new();
    for table in &doc.tables {
        if let Some(rest) = table.strip_prefix("themes.") {
            let name = rest.split('.').next().unwrap_or(rest).to_string();
            if !theme_names.contains(&name) {
                theme_names.push(name);
            }
        }
    }
    theme_names.sort();
    for name in &theme_names {
        let mode_raw = want_str(&mut values, &format!("themes.{name}.mode"))?;
        let mode = match mode_raw.as_deref() {
            Some("dark") => ThemeMode::Dark,
            _ => ThemeMode::Light,
        };
        let mut theme = match mode {
            ThemeMode::Light => Theme::light(),
            ThemeMode::Dark => Theme::dark(),
        };
        theme.name = name.clone();
        for key in direct_keys(&values, &format!("themes.{name}.colors.")) {
            let path = format!("themes.{name}.colors.{key}");
            let Some(role) = SemanticColors::role_from_name(&key) else {
                return Err(validation(format!("{path}: unknown semantic role")));
            };
            let value = take(&mut values, &path).expect("listed key");
            let TomlValue::String(raw) = &value else {
                return Err(validation(format!("{path}: expected a colour")));
            };
            let Some(color) = parse_hex_color(raw) else {
                return Err(validation(format!("{path}: invalid colour {raw:?}")));
            };
            theme.colors.set(role, color);
        }
        config = config.theme_preset(name.clone(), theme);
    }

    // Custom button variants.
    let mut variant_names: Vec<String> = Vec::new();
    for table in &doc.tables {
        if let Some(rest) = table.strip_prefix("variants.button.") {
            let name = rest.split('.').next().unwrap_or(rest).to_string();
            if !variant_names.contains(&name) {
                variant_names.push(name);
            }
        }
    }
    variant_names.sort();
    for name in &variant_names {
        let style = style_from_keys(&mut values, &format!("variants.button.{name}."))?;
        config.button_variants.push((name.clone(), style));
    }

    // Validate button variant reference.
    if let Some(variant) = &config.button.variant {
        const BUILTIN: [&str; 9] = [
            "solid",
            "secondary",
            "soft",
            "outline",
            "ghost",
            "link",
            "destructive",
            "elevated",
            "gradient",
        ];
        if !BUILTIN.contains(&variant.trim().to_lowercase().as_str())
            && config.button_variant_named(variant).is_none()
        {
            return Err(validation(format!(
                "components.button.variant: unknown variant {variant:?} (not a built-in and no [variants.button.{variant}] table)"
            )));
        }
    }
    if let Some(size) = &config.button.size {
        if !matches!(
            size.trim().to_lowercase().as_str(),
            "xs" | "sm" | "md" | "lg" | "xl"
        ) {
            return Err(validation(format!(
                "components.button.size: unknown size {size:?}"
            )));
        }
    }

    if let Some(leftover) = values.keys().min() {
        return Err(validation(format!("unsupported config field: {leftover}")));
    }

    Ok(config)
}

fn flatten_table(
    table: &toml::Table,
    prefix: &str,
    values: &mut HashMap<String, TomlValue>,
    tables: &mut std::collections::HashSet<String>,
) {
    for (key, value) in table {
        let path = if prefix.is_empty() {
            key.clone()
        } else {
            format!("{prefix}.{key}")
        };
        match value {
            TomlValue::Table(inner) => {
                tables.insert(path.clone());
                flatten_table(inner, &path, values, tables);
            }
            other => {
                values.insert(path, other.clone());
            }
        }
    }
}
