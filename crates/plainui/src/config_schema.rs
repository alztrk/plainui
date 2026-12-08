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
//! [drawers.<name>]                 side/width/height/modal/drag_dismiss/resizable/drag_threshold_px/drag_velocity_px_per_ms/min_size/max_size
//! [menus.<name>]                   placement/gap/dismiss_on_*/typeahead/close_on_select/submenu_open_delay_ms/submenu_close_delay_ms
//! [hover_cards.<name>]             placement/gap/show_delay_ms/hide_delay_ms
//! [selects.<name>]                 placement/gap/dismiss_on_escape/dismiss_on_outside_click
//! [icons]                          pack/size/stroke + [icons.semantic] role = "pack:icon[:style]" | "core:Kind"
//! [glass.<name>]                   kind/tint/blur_radius/saturation/contrast/opacity/radius/border_color/border_width/refraction_px/thickness_px/chromatic_px/noise/fresnel/specular/sheen/edge_width_px/specular_dir_x/specular_dir_y/quality/reduced_transparency
//! [commands.<id>]                  title/enabled/keybinding (id may contain dots, e.g. "demo.increment")
//! [effects.<name>]                 background/opacity/radius/border_*/translate_*/blur/backdrop_blur/...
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
            "width" => style = style.w_length(style_length_from_value(&value, &path)?),
            "height" => style = style.h_length(style_length_from_value(&value, &path)?),
            "min_width" => {
                style = style.min_w_length(style_length_from_value(&value, &path)?);
            }
            "min_height" => {
                style = style.min_h_length(style_length_from_value(&value, &path)?);
            }
            "max_width" => {
                style = style.max_w_length(style_length_from_value(&value, &path)?);
            }
            "max_height" => {
                style = style.max_h_length(style_length_from_value(&value, &path)?);
            }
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
            "visibility" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style = style.visibility(match s.trim().to_lowercase().as_str() {
                    "visible" => crate::style::StyleVisibility::Visible,
                    "hidden" => crate::style::StyleVisibility::Hidden,
                    "none" => crate::style::StyleVisibility::None,
                    other => {
                        return Err(validation(format!(
                            "{path}: unknown visibility {other:?} (expected visible, hidden, or none)"
                        )))
                    }
                });
            }
            "position" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style = match s.trim().to_lowercase().as_str() {
                    "relative" => style.relative(),
                    "absolute" => style.absolute(),
                    "fixed" => style.fixed(),
                    "sticky" => style.sticky(),
                    "static" => style.position_static(),
                    other => {
                        return Err(validation(format!(
                            "{path}: unknown position {other:?} (expected relative, absolute, fixed, sticky, or static)"
                        )));
                    }
                };
            }
            "inset" => {
                let len = style_length_signed_from_value(&value, &path)?;
                style.inset_top = Some(len);
                style.inset_right = Some(len);
                style.inset_bottom = Some(len);
                style.inset_left = Some(len);
            }
            "inset_x" => {
                let len = style_length_signed_from_value(&value, &path)?;
                style.inset_left = Some(len);
                style.inset_right = Some(len);
            }
            "inset_y" => {
                let len = style_length_signed_from_value(&value, &path)?;
                style.inset_top = Some(len);
                style.inset_bottom = Some(len);
            }
            "top" => style.inset_top = Some(style_length_signed_from_value(&value, &path)?),
            "right" => {
                style.inset_right = Some(style_length_signed_from_value(&value, &path)?);
            }
            "bottom" => {
                style.inset_bottom = Some(style_length_signed_from_value(&value, &path)?);
            }
            "left" => style.inset_left = Some(style_length_signed_from_value(&value, &path)?),
            "inset_inline_start" => {
                style.inset_inline_start = Some(style_length_signed_from_value(&value, &path)?);
            }
            "inset_inline_end" => {
                style.inset_inline_end = Some(style_length_signed_from_value(&value, &path)?);
            }
            "inset_block_start" => {
                style.inset_block_start = Some(style_length_signed_from_value(&value, &path)?);
            }
            "inset_block_end" => {
                style.inset_block_end = Some(style_length_signed_from_value(&value, &path)?);
            }
            "margin_inline_start" | "ms" => {
                style = style.ms(num_signed(&value, &path)?);
            }
            "margin_inline_end" | "me" => {
                style = style.me(num_signed(&value, &path)?);
            }
            "margin_block_start" => {
                style = style.mtb(num_signed(&value, &path)?);
            }
            "margin_block_end" => {
                style = style.mbb(num_signed(&value, &path)?);
            }
            "margin_block" => style = style.margin_block(num_signed(&value, &path)?),
            "margin_inline" => style = style.margin_inline(num_signed(&value, &path)?),
            "padding_inline_start" | "ps" => {
                style = style.ps(num(&value, &path)?);
            }
            "padding_inline_end" | "pe" => {
                style = style.pe(num(&value, &path)?);
            }
            "padding_block_start" => style = style.ptb(num(&value, &path)?),
            "padding_block_end" => style = style.pbk(num(&value, &path)?),
            "padding_block" => style = style.padding_block(num(&value, &path)?),
            "padding_inline" => style = style.padding_inline(num(&value, &path)?),
            "border_inline_start" => style = style.border_inline_start(num(&value, &path)?),
            "border_inline_end" => style = style.border_inline_end(num(&value, &path)?),
            "border_block_start" => style = style.border_block_start(num(&value, &path)?),
            "border_block_end" => style = style.border_block_end(num(&value, &path)?),
            "radius_ss" | "radius_start_start" => style = style.radius_ss(num(&value, &path)?),
            "radius_se" | "radius_start_end" => style = style.radius_se(num(&value, &path)?),
            "radius_es" | "radius_end_start" => style = style.radius_es(num(&value, &path)?),
            "radius_ee" | "radius_end_end" => style = style.radius_ee(num(&value, &path)?),
            "margin_left_auto" | "ml_auto" => {
                let TomlValue::Boolean(b) = value else {
                    return Err(validation(format!("{path}: expected a boolean")));
                };
                if b {
                    style = style.ml_auto();
                }
            }
            "margin_right_auto" | "mr_auto" => {
                let TomlValue::Boolean(b) = value else {
                    return Err(validation(format!("{path}: expected a boolean")));
                };
                if b {
                    style = style.mr_auto();
                }
            }
            "margin_top_auto" | "mt_auto" => {
                let TomlValue::Boolean(b) = value else {
                    return Err(validation(format!("{path}: expected a boolean")));
                };
                if b {
                    style = style.mt_auto();
                }
            }
            "margin_bottom_auto" | "mb_auto" => {
                let TomlValue::Boolean(b) = value else {
                    return Err(validation(format!("{path}: expected a boolean")));
                };
                if b {
                    style = style.mb_auto();
                }
            }
            "align_self" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style = style.align_self(match s.trim().to_lowercase().as_str() {
                    "auto" => crate::style::StyleAlignSelf::Auto,
                    "start" => crate::style::StyleAlignSelf::Start,
                    "end" => crate::style::StyleAlignSelf::End,
                    "center" => crate::style::StyleAlignSelf::Center,
                    "stretch" => crate::style::StyleAlignSelf::Stretch,
                    "baseline" => crate::style::StyleAlignSelf::Baseline,
                    other => {
                        return Err(validation(format!("{path}: unknown align_self {other:?}")));
                    }
                });
            }
            "z_index" => {
                let Some(z) = value.as_integer() else {
                    return Err(validation(format!("{path}: expected an integer")));
                };
                let z = i32::try_from(z)
                    .map_err(|_| validation(format!("{path}: value out of range")))?;
                style = style.z_index(z);
            }
            "layer" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                let layer = crate::style::StackingLayer::from_name(s)
                    .ok_or_else(|| validation(format!("{path}: unknown stacking layer {s:?}")))?;
                style = style.layer(layer);
            }
            "direction" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style = style.direction(match s.trim().to_lowercase().as_str() {
                    "ltr" => crate::style::StyleDirection::Ltr,
                    "rtl" => crate::style::StyleDirection::Rtl,
                    other => {
                        return Err(validation(format!(
                            "{path}: unknown direction {other:?} (expected ltr or rtl)"
                        )));
                    }
                });
            }
            "letter_spacing" => style = style.letter_spacing(num_signed(&value, &path)?),
            "word_spacing" => style = style.word_spacing(num_signed(&value, &path)?),
            "font_fallbacks" => {
                let TomlValue::Array(entries) = &value else {
                    return Err(validation(format!("{path}: expected an array of strings")));
                };
                let mut names: Vec<&'static str> = Vec::new();
                for entry in entries {
                    let TomlValue::String(s) = entry else {
                        return Err(validation(format!(
                            "{path}: every fallback must be a string"
                        )));
                    };
                    // Static storage for a config-load-time name
                    // (same bounded leak rationale as font_family).
                    names.push(Box::leak(s.clone().into_boxed_str()));
                }
                style = style.font_fallbacks(Box::leak(names.into_boxed_slice()));
            }
            "word_break" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style = style.word_break(match s.trim().to_lowercase().as_str() {
                    "normal" => crate::style::StyleWordBreak::Normal,
                    "break-all" | "break_all" => crate::style::StyleWordBreak::BreakAll,
                    "keep-all" | "keep_all" => crate::style::StyleWordBreak::KeepAll,
                    "break-word" | "break_word" => crate::style::StyleWordBreak::BreakWord,
                    other => {
                        return Err(validation(format!("{path}: unknown word_break {other:?}")));
                    }
                });
            }
            "text_shadow_offset_x" => {
                style.text_shadow = Some(
                    style
                        .text_shadow
                        .unwrap_or_default()
                        .offset_x(num_signed(&value, &path)?),
                );
            }
            "text_shadow_offset_y" => {
                style.text_shadow = Some(
                    style
                        .text_shadow
                        .unwrap_or_default()
                        .offset_y(num_signed(&value, &path)?),
                );
            }
            "text_shadow_blur" => {
                style.text_shadow = Some(
                    style
                        .text_shadow
                        .unwrap_or_default()
                        .blur(num(&value, &path)?),
                );
            }
            "text_shadow_color" => {
                style.text_shadow = Some(
                    style
                        .text_shadow
                        .unwrap_or_default()
                        .color(want_color(&value, &path)?),
                );
            }
            "overline_thickness" => {
                style.overline = Some(
                    style
                        .overline
                        .unwrap_or_default()
                        .thickness(num(&value, &path)?),
                );
            }
            "overline_color" => {
                style.overline = Some(
                    style
                        .overline
                        .unwrap_or_default()
                        .color(want_color(&value, &path)?),
                );
            }
            "overline_kind" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style.overline = Some(
                    style
                        .overline
                        .unwrap_or_default()
                        .kind(line_kind_from_name(s, &path)?),
                );
            }
            "underline_thickness" => {
                style.underline_style = Some(
                    style
                        .underline_style
                        .unwrap_or_default()
                        .thickness(num(&value, &path)?),
                );
            }
            "underline_color" => {
                style.underline_style = Some(
                    style
                        .underline_style
                        .unwrap_or_default()
                        .color(want_color(&value, &path)?),
                );
            }
            "underline_kind" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style.underline_style = Some(
                    style
                        .underline_style
                        .unwrap_or_default()
                        .kind(line_kind_from_name(s, &path)?),
                );
            }
            "strikethrough_thickness" => {
                style.strikethrough_style = Some(
                    style
                        .strikethrough_style
                        .unwrap_or_default()
                        .thickness(num(&value, &path)?),
                );
            }
            "strikethrough_color" => {
                style.strikethrough_style = Some(
                    style
                        .strikethrough_style
                        .unwrap_or_default()
                        .color(want_color(&value, &path)?),
                );
            }
            "white_space" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style = style.white_space(match s.trim().to_lowercase().as_str() {
                    "normal" => crate::style::StyleWhiteSpace::Normal,
                    "nowrap" | "no-wrap" => crate::style::StyleWhiteSpace::NoWrap,
                    "pre" => crate::style::StyleWhiteSpace::Pre,
                    "pre-wrap" | "pre_wrap" => crate::style::StyleWhiteSpace::PreWrap,
                    "pre-line" | "pre_line" => crate::style::StyleWhiteSpace::PreLine,
                    "break-spaces" | "break_spaces" => crate::style::StyleWhiteSpace::BreakSpaces,
                    other => {
                        return Err(validation(format!(
                            "{path}: unknown white_space {other:?} (expected normal or nowrap)"
                        )));
                    }
                });
            }
            "line_clamp" => {
                let Some(lines) = value.as_integer().filter(|lines| *lines >= 1) else {
                    return Err(validation(format!("{path}: expected an integer >= 1")));
                };
                let lines = usize::try_from(lines)
                    .map_err(|_| validation(format!("{path}: value too large")))?;
                style = style.line_clamp(lines);
            }
            "text_overflow" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style = style.text_overflow(match s.trim().to_lowercase().as_str() {
                    "clip" => crate::style::StyleTextOverflow::Clip,
                    "ellipsis" => crate::style::StyleTextOverflow::Ellipsis,
                    other => {
                        return Err(validation(format!(
                            "{path}: unknown text_overflow {other:?} (expected clip or ellipsis)"
                        )));
                    }
                });
            }
            "text_transform" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style = style.text_transform(match s.trim().to_lowercase().as_str() {
                    "none" => crate::style::TextTransform::None,
                    "uppercase" => crate::style::TextTransform::Uppercase,
                    "lowercase" => crate::style::TextTransform::Lowercase,
                    "capitalize" => crate::style::TextTransform::Capitalize,
                    other => {
                        return Err(validation(format!(
                            "{path}: unknown text_transform {other:?}"
                        )));
                    }
                });
            }
            "text_indent" => style = style.text_indent(num_signed(&value, &path)?),
            "user_select" => {
                let TomlValue::Boolean(b) = value else {
                    return Err(validation(format!("{path}: expected a boolean")));
                };
                style = style.user_select(b);
            }
            "pointer_events" => {
                let TomlValue::String(s) = &value else {
                    return Err(validation(format!("{path}: expected a string")));
                };
                style = style.pointer_events(match s.trim().to_lowercase().as_str() {
                    "auto" => crate::style::StylePointerEvents::Auto,
                    "none" => crate::style::StylePointerEvents::None,
                    other => {
                        return Err(validation(format!(
                            "{path}: unknown pointer_events {other:?} (expected auto or none)"
                        )));
                    }
                });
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

fn negate_style_length(len: crate::style::StyleLength) -> Option<crate::style::StyleLength> {
    use crate::style::StyleLength;
    Some(match len {
        StyleLength::Px(p) => StyleLength::Px(-p),
        StyleLength::Rems(r) => StyleLength::Rems(-r),
        StyleLength::Percent(f) => StyleLength::Percent(-f),
        StyleLength::ViewportWidth(f) => StyleLength::ViewportWidth(-f),
        StyleLength::ViewportHeight(f) => StyleLength::ViewportHeight(-f),
        StyleLength::ViewportMin(f) => StyleLength::ViewportMin(-f),
        StyleLength::ViewportMax(f) => StyleLength::ViewportMax(-f),
        StyleLength::ContainerWidth(f) => StyleLength::ContainerWidth(-f),
        StyleLength::ContainerHeight(f) => StyleLength::ContainerHeight(-f),
        StyleLength::ContainerMin(f) => StyleLength::ContainerMin(-f),
        StyleLength::ContainerMax(f) => StyleLength::ContainerMax(-f),
        StyleLength::ContainerInline(f) => StyleLength::ContainerInline(-f),
        StyleLength::ContainerBlock(f) => StyleLength::ContainerBlock(-f),
        StyleLength::Auto | StyleLength::MinContent | StyleLength::MaxContent => return None,
        StyleLength::FitContent(_) => return None,
    })
}

/// Signed length (insets may be negative): a TOML number (px) or a
/// length string with an optional leading `-`.
fn line_kind_from_name(name: &str, path: &str) -> Result<crate::style::StyleLineKind> {
    Ok(match name.trim().to_lowercase().as_str() {
        "solid" => crate::style::StyleLineKind::Solid,
        "double" => crate::style::StyleLineKind::Double,
        "dotted" => crate::style::StyleLineKind::Dotted,
        "dashed" => crate::style::StyleLineKind::Dashed,
        "wavy" => crate::style::StyleLineKind::Wavy,
        other => {
            return Err(validation(format!(
                "{path}: unknown decoration line style {other:?}"
            )));
        }
    })
}

fn style_length_signed_from_value(
    value: &TomlValue,
    path: &str,
) -> Result<crate::style::StyleLength> {
    if let TomlValue::String(s) = value {
        let trimmed = s.trim();
        if let Some(rest) = trimmed.strip_prefix('-') {
            let parsed = crate::style::StyleLength::parse(rest.trim())
                .ok_or_else(|| validation(format!("{path}: expected a signed length")))?;
            return negate_style_length(parsed)
                .ok_or_else(|| validation(format!("{path}: negative length not allowed here")));
        }
        return crate::style::StyleLength::parse(trimmed)
            .ok_or_else(|| validation(format!("{path}: expected a signed length")));
    }
    Ok(crate::style::StyleLength::Px(gpui::px(num_signed(
        value, path,
    )?)))
}

/// Length from a TOML number (px) or string (`"50%"`, `"2rem"`,
/// `"120px"`, or `"auto"`).
fn style_length_from_value(value: &TomlValue, path: &str) -> Result<crate::style::StyleLength> {
    if let TomlValue::String(s) = value {
        return crate::style::StyleLength::parse(s).ok_or_else(|| {
            validation(format!(
                "{path}: expected a number, percentage, rem/px length, or \"auto\""
            ))
        });
    }
    Ok(crate::style::StyleLength::Px(gpui::px(num(value, path)?)))
}

/// Signed number (margins/insets may be negative).
fn num_signed(value: &TomlValue, path: &str) -> Result<f32> {
    let v = value
        .as_float()
        .or_else(|| value.as_integer().map(|i| i as f64))
        .ok_or_else(|| validation(format!("{path}: expected a number")))? as f32;
    if !v.is_finite() {
        return Err(validation(format!("{path}: must be finite, got {v}")));
    }
    Ok(v)
}

fn section_names(tables: &std::collections::HashSet<String>, prefix: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for table in tables {
        if let Some(rest) = table.strip_prefix(prefix) {
            let name = rest.split('.').next().unwrap_or(rest).to_string();
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names.sort();
    names
}

fn parse_effect_shadows(
    values: &mut HashMap<String, TomlValue>,
    prefix: &str,
    name: &str,
    effect: &mut crate::effects::EffectConfig,
) -> Result<()> {
    use crate::effects::ShadowConfig;
    if let Some(TomlValue::Array(shadows)) = values.remove(&format!("{prefix}shadows")) {
        if shadows.len() > 16 {
            return Err(validation(format!(
                "effects.{name}.shadows: at most 16 shadow layers are stored \
                 (rendering.max_shadow_layers truncates further at resolve)"
            )));
        }
        for (index, entry) in shadows.iter().enumerate() {
            let path = format!("{prefix}shadows[{index}]");
            let TomlValue::Table(map) = entry else {
                return Err(validation(format!("{path}: expected a shadow table")));
            };
            let mut shadow = ShadowConfig::new();
            match map.get("level") {
                Some(TomlValue::String(raw)) => {
                    let level = shadow_from_name(raw).ok_or_else(|| {
                        validation(format!("{path}.level: unknown shadow level {raw:?}"))
                    })?;
                    shadow = ShadowConfig::elevation(level);
                }
                Some(_) => {
                    return Err(validation(format!("{path}.level: expected a string")));
                }
                None => {}
            }
            if let Some(raw) = map.get("color") {
                shadow = shadow.color(want_color(raw, &format!("{path}.color"))?);
            }
            let get_num = |key: &str| -> Result<Option<f32>> {
                match map.get(key) {
                    Some(value) => Ok(Some(signed_num(value, &format!("{path}.{key}"))?)),
                    None => Ok(None),
                }
            };
            if let Some(v) = get_num("offset_x")? {
                shadow.offset_x = v;
            }
            if let Some(v) = get_num("offset_y")? {
                shadow.offset_y = v;
            }
            if let Some(v) = get_num("blur")? {
                if v < 0.0 {
                    return Err(validation(format!("{path}.blur: must be >= 0")));
                }
                shadow.blur = v;
            }
            if let Some(v) = get_num("spread")? {
                shadow.spread = v;
            }
            *effect = effect.shadow(shadow);
        }
    }
    Ok(())
}

fn set_component_custom_variant(
    config: &mut PlainUIConfig,
    name: &str,
    style: crate::style::Style,
) {
    let slot = match name {
        "checkbox" => &mut config.checkbox.custom_variant,
        "switch" => &mut config.switch.custom_variant,
        "slider" => &mut config.slider.custom_variant,
        "separator" => &mut config.separator.custom_variant,
        "progress" => &mut config.progress.custom_variant,
        "label" => &mut config.label.custom_variant,
        "avatar" => &mut config.avatar.custom_variant,
        "spinner" => &mut config.spinner.custom_variant,
        "skeleton" => &mut config.skeleton.custom_variant,
        "select" => &mut config.select.custom_variant,
        "radio" => &mut config.radio.custom_variant,
        "input" => &mut config.input.custom_variant,
        _ => return,
    };
    *slot = Some(style);
}

fn set_component_motion(
    config: &mut PlainUIConfig,
    name: &str,
    motion: crate::motion::AnimationConfig,
) {
    match name {
        "badge" => config.badge.motion = Some(motion),
        "card" => config.card.motion = Some(motion),
        "checkbox" => config.checkbox.motion = Some(motion),
        "switch" => config.switch.motion = Some(motion),
        "slider" => config.slider.motion = Some(motion),
        "separator" => config.separator.motion = Some(motion),
        "progress" => config.progress.motion = Some(motion),
        "label" => config.label.motion = Some(motion),
        "avatar" => config.avatar.motion = Some(motion),
        "spinner" => config.spinner.motion = Some(motion),
        "skeleton" => config.skeleton.motion = Some(motion),
        "tabs" => config.tabs.motion = Some(motion),
        "select" => config.select.motion = Some(motion),
        "radio" => config.radio.motion = Some(motion),
        "input" => config.input.motion = Some(motion),
        _ => {}
    }
}

fn set_component_effect(
    config: &mut PlainUIConfig,
    name: &str,
    effect: crate::effects::EffectConfig,
) {
    match name {
        "badge" => config.badge.effect = Some(effect),
        "card" => config.card.effect = Some(effect),
        "checkbox" => config.checkbox.effect = Some(effect),
        "switch" => config.switch.effect = Some(effect),
        "slider" => config.slider.effect = Some(effect),
        "separator" => config.separator.effect = Some(effect),
        "progress" => config.progress.effect = Some(effect),
        "label" => config.label.effect = Some(effect),
        "avatar" => config.avatar.effect = Some(effect),
        "spinner" => config.spinner.effect = Some(effect),
        "skeleton" => config.skeleton.effect = Some(effect),
        "tabs" => config.tabs.effect = Some(effect),
        "select" => config.select.effect = Some(effect),
        "radio" => config.radio.effect = Some(effect),
        "input" => config.input.effect = Some(effect),
        _ => {}
    }
}

fn set_component_accessible_label(config: &mut PlainUIConfig, name: &str, label: &'static str) {
    let slot = match name {
        "badge" => &mut config.badge.accessibility.label,
        "card" => &mut config.card.accessibility.label,
        "checkbox" => &mut config.checkbox.accessibility.label,
        "switch" => &mut config.switch.accessibility.label,
        "slider" => &mut config.slider.accessibility.label,
        "separator" => &mut config.separator.accessibility.label,
        "progress" => &mut config.progress.accessibility.label,
        "label" => &mut config.label.accessibility.label,
        "avatar" => &mut config.avatar.accessibility.label,
        "spinner" => &mut config.spinner.accessibility.label,
        "skeleton" => &mut config.skeleton.accessibility.label,
        "tabs" => &mut config.tabs.accessibility.label,
        "select" => &mut config.select.accessibility.label,
        "radio" => &mut config.radio.accessibility.label,
        "input" => &mut config.input.accessibility.label,
        _ => return,
    };
    *slot = Some(label);
}

fn set_component_accessible_description(
    config: &mut PlainUIConfig,
    name: &str,
    description: &'static str,
) {
    let slot = match name {
        "badge" => &mut config.badge.accessibility.description,
        "card" => &mut config.card.accessibility.description,
        "checkbox" => &mut config.checkbox.accessibility.description,
        "switch" => &mut config.switch.accessibility.description,
        "slider" => &mut config.slider.accessibility.description,
        "separator" => &mut config.separator.accessibility.description,
        "progress" => &mut config.progress.accessibility.description,
        "label" => &mut config.label.accessibility.description,
        "avatar" => &mut config.avatar.accessibility.description,
        "spinner" => &mut config.spinner.accessibility.description,
        "skeleton" => &mut config.skeleton.accessibility.description,
        "tabs" => &mut config.tabs.accessibility.description,
        "select" => &mut config.select.accessibility.description,
        "radio" => &mut config.radio.accessibility.description,
        "input" => &mut config.input.accessibility.description,
        _ => return,
    };
    *slot = Some(description);
}

fn parse_icon_reference(raw: &str, key: &str) -> Result<crate::icons::IconSource> {
    crate::icons::parse_icon_reference(raw).map_err(|error| validation(format!("{key}: {error}")))
}

fn parse_overlay_placement(raw: &str, path: &str) -> Result<crate::overlay::OverlayPlacement> {
    crate::overlay::OverlayPlacement::from_name(raw)
        .ok_or_else(|| validation(format!("{path}: unknown placement {raw:?}")))
}

fn parse_track_parts(
    values: &mut HashMap<String, TomlValue>,
    path: &str,
) -> Result<Vec<crate::layout::GridTemplatePart>> {
    let Some(raw) = values.remove(path) else {
        return Ok(Vec::new());
    };
    let TomlValue::Array(entries) = raw else {
        return Err(validation(format!(
            "{path}: expected an array of track strings"
        )));
    };
    let mut out = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let TomlValue::String(text) = entry else {
            return Err(validation(format!(
                "{path}[{index}]: expected a track string"
            )));
        };
        out.push(
            crate::layout::GridTemplatePart::from_css(text)
                .map_err(|e| validation(format!("{path}[{index}]: {e}")))?,
        );
    }
    Ok(out)
}

fn parse_track_sizes(
    values: &mut HashMap<String, TomlValue>,
    path: &str,
) -> Result<Vec<crate::layout::GridTrackSize>> {
    let Some(raw) = values.remove(path) else {
        return Ok(Vec::new());
    };
    let TomlValue::Array(entries) = raw else {
        return Err(validation(format!(
            "{path}: expected an array of track strings"
        )));
    };
    let mut out = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        let TomlValue::String(text) = entry else {
            return Err(validation(format!(
                "{path}[{index}]: expected a track string"
            )));
        };
        out.push(
            crate::layout::GridTrackSize::from_css(text)
                .map_err(|e| validation(format!("{path}[{index}]: {e}")))?,
        );
    }
    Ok(out)
}

fn parse_inner_effect(
    values: &mut HashMap<String, TomlValue>,
    prefix: &str,
    field: &str,
) -> Result<Option<crate::effects::InnerShadowConfig>> {
    let base = format!("{prefix}{field}");
    let color_path = format!("{base}.color");
    let Some(raw_color) = values.remove(&color_path) else {
        if values
            .keys()
            .any(|key| key.starts_with(&format!("{base}.")))
        {
            return Err(validation(format!(
                "{base}.color: required when {base}.* is set"
            )));
        }
        return Ok(None);
    };
    let color = want_color(&raw_color, &color_path)?;
    let mut inner = crate::effects::InnerShadowConfig::new(color);
    if let Some(v) = want_nonnegative(values, &format!("{base}.blur"))? {
        inner.blur = v;
    }
    for key in ["offset_x", "offset_y"] {
        let path = format!("{base}.{key}");
        if let Some(v) = want_f32(values, &path)? {
            if !v.is_finite() {
                return Err(validation(format!("{path}: must be finite, got {v}")));
            }
            if key == "offset_x" {
                inner.offset_x = v;
            } else {
                inner.offset_y = v;
            }
        }
    }
    if let Some(v) = want_nonnegative(values, &format!("{base}.intensity"))? {
        if v > 1.0 {
            return Err(validation(format!(
                "{base}.intensity: must be within 0..=1"
            )));
        }
        inner.intensity = v;
    }
    Ok(Some(inner))
}

fn signed_num(value: &TomlValue, path: &str) -> Result<f32> {
    let v = value
        .as_float()
        .or_else(|| value.as_integer().map(|i| i as f64))
        .ok_or_else(|| validation(format!("{path}: expected a number")))? as f32;
    if !v.is_finite() {
        return Err(validation(format!("{path}: must be finite, got {v}")));
    }
    Ok(v)
}

/// Parse a peer-state name for TOML conditions.
fn peer_state_from_name(name: &str) -> Option<crate::responsive::PeerState> {
    use crate::responsive::PeerState;
    Some(match name.trim().to_lowercase().as_str() {
        "hover" => PeerState::Hover,
        "focus" => PeerState::Focus,
        "focus-visible" | "focus_visible" => PeerState::FocusVisible,
        "checked" => PeerState::Checked,
        "selected" => PeerState::Selected,
        "open" => PeerState::Open,
        "disabled" => PeerState::Disabled,
        "invalid" => PeerState::Invalid,
        "loading" => PeerState::Loading,
        "indeterminate" => PeerState::Indeterminate,
        _ => return None,
    })
}

/// Parse `[styles.<name>.conditions.<label>]` tables into
/// typed `(ScopeCondition, Style)` rules (label-sorted, so
/// later labels win per field when applied). Each label
/// table carries a `type` key (`peer`, `hover`, `focus`,
/// `focus-within`, `checked`, `selected`, `open`,
/// `disabled`, `invalid`, `loading`, `always`,
/// `first_child`, `last_child`, `only_child`, `odd_child`,
/// `even_child`, `nth_child`, `nth_child_anb`, `and`, `or`,
/// `not`) plus its parameters (`id`/`state` for peer, `n`
/// for nth-child, `a`/`b` for An+B, `values` label list for
/// and/or, `value` label for not); remaining keys are the
/// style payload.
fn style_conditions_from(
    values: &mut HashMap<String, TomlValue>,
    preset_name: &str,
) -> Result<Vec<(crate::responsive::ScopeCondition, Style)>> {
    use crate::responsive::ScopeCondition;
    let prefix = format!("styles.{preset_name}.conditions.");
    let mut labels: Vec<String> = Vec::new();
    for key in values.keys() {
        if let Some(rest) = key.strip_prefix(&prefix) {
            let label = rest.split('.').next().unwrap_or(rest).to_string();
            if !labels.contains(&label) {
                labels.push(label);
            }
        }
    }
    labels.sort();
    let mut resolved: HashMap<String, (ScopeCondition, Style)> = HashMap::new();
    let mut visiting: Vec<String> = Vec::new();
    fn resolve(
        values: &mut HashMap<String, TomlValue>,
        prefix: &str,
        label: &str,
        labels: &[String],
        resolved: &mut HashMap<String, (ScopeCondition, Style)>,
        visiting: &mut Vec<String>,
    ) -> Result<ScopeCondition> {
        if let Some((condition, _)) = resolved.get(label) {
            return Ok(condition.clone());
        }
        if visiting.iter().any(|v| v == label) {
            return Err(validation(format!(
                "{prefix}{label}: cyclic condition reference ({})",
                visiting.join(" -> ")
            )));
        }
        if !labels.iter().any(|l| l == label) {
            return Err(validation(format!(
                "{prefix}{label}: unknown condition label {label:?}"
            )));
        }
        let base = format!("{prefix}{label}");
        let ty = want_str(values, &format!("{base}.type"))?
            .ok_or_else(|| validation(format!("{base}.type: missing condition type")))?;
        visiting.push(label.to_string());
        let result = (|| -> Result<ScopeCondition> {
            Ok(match ty.trim().to_lowercase().as_str() {
                "peer" => {
                    let id = want_str(values, &format!("{base}.id"))?.ok_or_else(|| {
                        validation(format!("{base}.id: peer condition needs an id"))
                    })?;
                    let state_name =
                        want_str(values, &format!("{base}.state"))?.ok_or_else(|| {
                            validation(format!("{base}.state: peer condition needs a state"))
                        })?;
                    let state = peer_state_from_name(&state_name).ok_or_else(|| {
                        validation(format!(
                            "{base}.state: unknown peer state {state_name:?} (expected hover, focus, focus-visible, checked, selected, open, disabled, invalid, loading, or indeterminate)"
                        ))
                    })?;
                    ScopeCondition::Peer {
                        id: Box::leak(id.into_boxed_str()),
                        state,
                    }
                }
                "hover" => ScopeCondition::Hover,
                "focus" => ScopeCondition::Focus,
                "focus-within" | "focus_within" => ScopeCondition::FocusWithin,
                "checked" => ScopeCondition::Checked,
                "selected" => ScopeCondition::Selected,
                "open" => ScopeCondition::Open,
                "disabled" => ScopeCondition::Disabled,
                "invalid" => ScopeCondition::Invalid,
                "loading" => ScopeCondition::Loading,
                "always" => ScopeCondition::Always,
                "first_child" | "first-child" => ScopeCondition::FirstChild,
                "last_child" | "last-child" => ScopeCondition::LastChild,
                "only_child" | "only-child" => ScopeCondition::OnlyChild,
                "odd_child" | "odd-child" => ScopeCondition::OddChild,
                "even_child" | "even-child" => ScopeCondition::EvenChild,
                "nth_child" | "nth-child" => {
                    let n_raw = take(values, &format!("{base}.n")).ok_or_else(|| {
                        validation(format!("{base}.n: nth-child needs a position"))
                    })?;
                    let n = n_raw
                        .as_integer()
                        .ok_or_else(|| validation(format!("{base}.n: expected an integer")))?;
                    if n < 1 {
                        return Err(validation(format!(
                            "{base}.n: position must be >= 1, got {n}"
                        )));
                    }
                    ScopeCondition::NthChild(n as usize)
                }
                "nth_child_anb" | "nth-child-anb" => {
                    let get_int =
                        |values: &mut HashMap<String, TomlValue>, key: &str| -> Result<i32> {
                            match take(values, &format!("{base}.{key}")) {
                                Some(v) => v.as_integer().map(|n| n as i32).ok_or_else(|| {
                                    validation(format!("{base}.{key}: expected an integer"))
                                }),
                                None => Ok(0),
                            }
                        };
                    let a = get_int(values, "a")?;
                    let b = get_int(values, "b")?;
                    ScopeCondition::NthChildAnB { a, b }
                }
                "and" | "or" => {
                    let raw = take(values, &format!("{base}.values")).ok_or_else(|| {
                        validation(format!("{base}.values: combinator needs a label list"))
                    })?;
                    let TomlValue::Array(entries) = raw else {
                        return Err(validation(format!(
                            "{base}.values: expected an array of condition labels"
                        )));
                    };
                    if entries.is_empty() {
                        return Err(validation(format!(
                            "{base}.values: combinator needs at least one label"
                        )));
                    }
                    let mut combined: Option<ScopeCondition> = None;
                    for entry in &entries {
                        let TomlValue::String(ref_name) = entry else {
                            return Err(validation(format!(
                                "{base}.values: expected condition label strings"
                            )));
                        };
                        let next = resolve(values, prefix, ref_name, labels, resolved, visiting)?;
                        combined = Some(match (combined, ty.trim().to_lowercase().as_str()) {
                            (None, _) => next,
                            (Some(prev), "and") => {
                                ScopeCondition::And(Box::new(prev), Box::new(next))
                            }
                            (Some(prev), _) => ScopeCondition::Or(Box::new(prev), Box::new(next)),
                        });
                    }
                    combined.expect("non-empty checked above")
                }
                "not" => {
                    let raw = want_str(values, &format!("{base}.value"))?.ok_or_else(|| {
                        validation(format!("{base}.value: not needs a condition label"))
                    })?;
                    let inner = resolve(values, prefix, &raw, labels, resolved, visiting)?;
                    ScopeCondition::Not(Box::new(inner))
                }
                other => {
                    return Err(validation(format!(
                        "{base}.type: unknown condition type {other:?}"
                    )));
                }
            })
        })();
        visiting.pop();
        let condition = result?;
        let style = style_from_keys(values, &format!("{base}."))?;
        resolved.insert(label.to_string(), (condition.clone(), style));
        Ok(condition)
    }
    let mut out = Vec::new();
    for label in &labels {
        resolve(
            values,
            &prefix,
            label,
            &labels,
            &mut resolved,
            &mut visiting,
        )?;
        if let Some((condition, style)) = resolved.get(label) {
            out.push((condition.clone(), *style));
        }
    }
    Ok(out)
}

fn preset_from(
    values: &mut HashMap<String, TomlValue>,
    name: &str,
    visiting: &mut Vec<String>,
    memo: &mut HashMap<String, StylePreset>,
) -> Result<StylePreset> {
    // Resolving a base preset consumes its keys from `values`;
    // the memo keeps the base intact when it is itself resolved
    // as a top-level preset afterwards.
    if let Some(cached) = memo.get(name) {
        return Ok(cached.clone());
    }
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
            let resolved = preset_from(values, base_name, visiting, memo);
            visiting.pop();
            resolved?
        }
        None => StylePreset::new(),
    };
    let _ = values.remove(&format!("{prefix}.extends"));
    let own_conditions = style_conditions_from(values, name)?;
    let resolved = StylePreset {
        conditions: {
            let mut conditions = base.conditions.clone();
            conditions.extend(own_conditions);
            conditions
        },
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
    };
    memo.insert(name.to_string(), resolved.clone());
    Ok(resolved)
}

/// Resolve one `[variants.<section>.<name>]` style with optional
/// same-registry `extends` inheritance (cycle-validated, same
/// rules as `[styles.*]` presets). `section` includes the trailing
/// dot, e.g. `"variants.checkbox."`.
fn variant_style_from(
    values: &mut HashMap<String, TomlValue>,
    section: &str,
    name: &str,
    visiting: &mut Vec<String>,
    memo: &mut HashMap<String, Style>,
) -> Result<Style> {
    let full = format!("{section}{name}");
    if let Some(cached) = memo.get(&full) {
        return Ok(*cached);
    }
    if visiting.iter().any(|n| n == &full) {
        let chain = visiting.join(" -> ");
        return Err(validation(format!(
            "cyclic custom-variant inheritance: {chain} -> {full}"
        )));
    }
    let extends = match values.get(&format!("{full}.extends")) {
        Some(TomlValue::String(base)) => Some(base.clone()),
        Some(_) => {
            return Err(validation(format!(
                "{full}.extends: expected a variant name string"
            )));
        }
        None => None,
    };
    let base = match &extends {
        Some(base_name) => {
            visiting.push(full.clone());
            let resolved = variant_style_from(values, section, base_name, visiting, memo);
            visiting.pop();
            resolved?
        }
        None => Style::new(),
    };
    let _ = values.remove(&format!("{full}.extends"));
    let resolved = base.merge(style_from_keys(values, &format!("{full}."))?);
    memo.insert(full, resolved);
    Ok(resolved)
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
            "auto-hide" | "auto_hide" | "autohide" => {
                crate::components::scrollbar::ScrollbarVisibility::AutoHide
            }
            "hidden" => crate::components::scrollbar::ScrollbarVisibility::Hidden,
            other => {
                return Err(validation(format!(
                    "scrollbar.visibility: unknown value {other:?}"
                )));
            }
        }),
        (None, Some(true)) => Some(crate::components::scrollbar::ScrollbarVisibility::AutoHide),
        (None, Some(false)) => Some(crate::components::scrollbar::ScrollbarVisibility::Always),
        (None, None) => None,
    };
    scrollbar.snap_interval = want_positive(&mut values, "scrollbar.snap_interval")?;
    if let Some(raw) = want_str(&mut values, "scrollbar.snap_align")? {
        scrollbar.snap_align = Some(match raw.trim().to_lowercase().as_str() {
            "start" => crate::components::scrollbar::ScrollSnapAlign::Start,
            "center" => crate::components::scrollbar::ScrollSnapAlign::Center,
            "end" => crate::components::scrollbar::ScrollSnapAlign::End,
            other => {
                return Err(validation(format!(
                    "scrollbar.snap_align: unknown value {other:?} (expected start, center, or end)"
                )));
            }
        });
    }
    scrollbar.smooth_scroll = want_bool(&mut values, "scrollbar.smooth_scroll")?;
    if let Some(duration) = want_u64(&mut values, "scrollbar.scroll_duration_ms")? {
        scrollbar.scroll_duration_ms = Some(duration);
    }
    scrollbar.scroll_padding_top = want_nonnegative(&mut values, "scrollbar.scroll_padding_top")?;
    scrollbar.scroll_padding_right =
        want_nonnegative(&mut values, "scrollbar.scroll_padding_right")?;
    scrollbar.scroll_padding_bottom =
        want_nonnegative(&mut values, "scrollbar.scroll_padding_bottom")?;
    scrollbar.scroll_padding_left = want_nonnegative(&mut values, "scrollbar.scroll_padding_left")?;
    for (key, target) in [
        ("scrollbar.overscroll_x", &mut scrollbar.overscroll_x),
        ("scrollbar.overscroll_y", &mut scrollbar.overscroll_y),
    ] {
        if let Some(raw) = want_str(&mut values, key)? {
            *target = Some(match raw.trim().to_lowercase().as_str() {
                "auto" => crate::components::scrollbar::OverscrollBehavior::Auto,
                "contain" => crate::components::scrollbar::OverscrollBehavior::Contain,
                "none" => crate::components::scrollbar::OverscrollBehavior::None,
                other => {
                    return Err(validation(format!(
                        "{key}: unknown overscroll behavior {other:?} (expected auto, contain, or none)"
                    )));
                }
            });
        }
    }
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
    button.motion = want_str(&mut values, "components.button.motion")?;
    button.effect = want_str(&mut values, "components.button.effect")?;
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

    // Named grid presets ([grids.<name>]; track lists use CSS-like
    // strings such as "120px", "1fr", "repeat(auto-fit, minmax(180px, 1fr))").
    {
        use crate::layout::{GridConfig, GridFlow};
        let mut grid_names: Vec<String> = Vec::new();
        for table in &doc.tables {
            if let Some(rest) = table.strip_prefix("grids.") {
                let name = rest.split('.').next().unwrap_or(rest).to_string();
                if !grid_names.contains(&name) {
                    grid_names.push(name);
                }
            }
        }
        grid_names.sort();
        for name in &grid_names {
            let prefix = format!("grids.{name}.");
            let mut grid = GridConfig::new();
            if let Some(n) = want_u64(&mut values, &format!("{prefix}cols"))? {
                grid.cols = Some(
                    u16::try_from(n)
                        .map_err(|_| validation(format!("{prefix}cols: value too large")))?
                        .max(1),
                );
            }
            if let Some(n) = want_u64(&mut values, &format!("{prefix}rows"))? {
                grid.rows = Some(
                    u16::try_from(n)
                        .map_err(|_| validation(format!("{prefix}rows: value too large")))?
                        .max(1),
                );
            }
            grid.gap = want_nonnegative(&mut values, &format!("{prefix}gap"))?;
            grid.row_gap = want_nonnegative(&mut values, &format!("{prefix}row_gap"))?;
            grid.column_gap = want_nonnegative(&mut values, &format!("{prefix}column_gap"))?;
            if let Some(raw) = want_str(&mut values, &format!("{prefix}auto_flow"))? {
                grid.auto_flow = Some(GridFlow::from_name(&raw).ok_or_else(|| {
                    validation(format!(
                        "{prefix}auto_flow: unknown flow {raw:?} (expected row, column, row-dense, or column-dense)"
                    ))
                })?);
            }
            grid.column_template =
                parse_track_parts(&mut values, &format!("{prefix}column_template"))?;
            grid.row_template = parse_track_parts(&mut values, &format!("{prefix}row_template"))?;
            grid.auto_columns = parse_track_sizes(&mut values, &format!("{prefix}auto_columns"))?;
            grid.auto_rows = parse_track_sizes(&mut values, &format!("{prefix}auto_rows"))?;
            if let Some(raw) = values.remove(&format!("{prefix}areas")) {
                let TomlValue::Array(rows) = raw else {
                    return Err(validation(format!(
                        "{prefix}areas: expected an array of row strings"
                    )));
                };
                let mut parsed: Vec<Vec<String>> = Vec::new();
                for row in rows {
                    let TomlValue::String(row) = row else {
                        return Err(validation(format!(
                            "{prefix}areas: every row must be a string"
                        )));
                    };
                    parsed.push(row.split_whitespace().map(ToString::to_string).collect());
                }
                crate::layout::validate_grid_areas(&parsed)
                    .map_err(|message| validation(format!("{prefix}areas: {message}")))?;
                grid.areas = parsed;
            }
            config = config.grid_preset(name.clone(), grid);
        }
    }

    // Named overlay presets + global overlay defaults.
    let mut dialog_backdrop_refs: Vec<(String, String)> = Vec::new();
    let mut dialog_animation_refs: Vec<(String, Option<String>, Option<String>)> = Vec::new();
    {
        use crate::components::menus::MenuConfig;
        use crate::components::overlay_layer::{EdgeSide, ToastPosition};
        use crate::components::overlays::{
            DialogConfig, DrawerConfig, HoverCardConfig, PopoverConfig,
        };
        use crate::overlay::OverlayDefaults;

        // [overlays] + [overlays.defaults]
        {
            let mut defaults = OverlayDefaults::default();
            defaults.padding = want_nonnegative(&mut values, "overlays.viewport_padding")?;
            defaults.gap = want_nonnegative(&mut values, "overlays.anchor_gap")?;
            if let Some(raw) = want_str(&mut values, "overlays.defaults.placement")? {
                defaults.placement = Some(parse_overlay_placement(
                    &raw,
                    "overlays.defaults.placement",
                )?);
            }
            if let Some(raw) = want_str(&mut values, "overlays.defaults.collision")? {
                match raw.trim().to_lowercase().as_str() {
                    "flip-shift" => {
                        defaults.auto_flip = Some(true);
                        defaults.auto_shift = Some(true);
                    }
                    "flip" => {
                        defaults.auto_flip = Some(true);
                        defaults.auto_shift = Some(false);
                    }
                    "shift" => {
                        defaults.auto_flip = Some(false);
                        defaults.auto_shift = Some(true);
                    }
                    "none" => {
                        defaults.auto_flip = Some(false);
                        defaults.auto_shift = Some(false);
                    }
                    other => {
                        return Err(validation(format!(
                            "overlays.defaults.collision: unknown value {other:?} (expected flip-shift, flip, shift, or none)"
                        )));
                    }
                }
            }
            defaults.dismiss_on_escape =
                want_bool(&mut values, "overlays.defaults.dismiss_on_escape")?;
            config.overlay_defaults = defaults;
        }

        // [popovers.<name>]
        for name in section_names(&doc.tables, "popovers.") {
            let prefix = format!("popovers.{name}.");
            let mut preset = PopoverConfig::new();
            if let Some(raw) = want_str(&mut values, &format!("{prefix}placement"))? {
                preset = preset.placement(parse_overlay_placement(
                    &raw,
                    &format!("{prefix}placement"),
                )?);
            }
            if let Some(gap) = want_nonnegative(&mut values, &format!("{prefix}gap"))? {
                preset = preset.gap_px(gap);
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}dismiss_on_escape"))? {
                preset.dismiss.on_escape = v;
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}dismiss_on_outside_click"))? {
                preset.dismiss.on_outside_click = v;
            }
            config = config.popover_preset(name, preset);
        }

        // [dialogs.<name>] (backdrop_effect/animations resolve later)
        for name in section_names(&doc.tables, "dialogs.") {
            let prefix = format!("dialogs.{name}.");
            let mut preset = DialogConfig::new();
            if let Some(v) = want_bool(&mut values, &format!("{prefix}modal"))? {
                preset.modal = v;
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}focus_trap"))? {
                preset.trap.enabled = v;
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}restore_focus"))? {
                preset.trap.restore_on_close = v;
            }
            if let Some(alpha) = want_nonnegative(&mut values, &format!("{prefix}backdrop_alpha"))?
            {
                if alpha > 1.0 {
                    return Err(validation(format!(
                        "{prefix}backdrop_alpha: must be within 0..=1"
                    )));
                }
                preset.backdrop_alpha = alpha;
            }
            if let Some(blur) = want_nonnegative(&mut values, &format!("{prefix}backdrop_blur"))? {
                preset.backdrop_blur = Some(blur);
            }
            preset.max_width = want_nonnegative(&mut values, &format!("{prefix}max_width"))?;
            preset.max_height = want_nonnegative(&mut values, &format!("{prefix}max_height"))?;
            if let Some(raw) = want_str(&mut values, &format!("{prefix}backdrop_effect"))? {
                dialog_backdrop_refs.push((name.clone(), raw));
            }
            let enter_name = want_str(&mut values, &format!("{prefix}enter_animation"))?;
            let exit_name = want_str(&mut values, &format!("{prefix}exit_animation"))?;
            if enter_name.is_some() || exit_name.is_some() {
                dialog_animation_refs.push((name.clone(), enter_name, exit_name));
            }
            config = config.dialog_preset(name, preset);
        }

        // [drawers.<name>]
        for name in section_names(&doc.tables, "drawers.") {
            let prefix = format!("drawers.{name}.");
            let mut preset = DrawerConfig::new();
            if let Some(raw) = want_str(&mut values, &format!("{prefix}side"))? {
                preset.side = EdgeSide::from_name(&raw).ok_or_else(|| {
                    validation(format!(
                        "{prefix}side: unknown side {raw:?} (expected left, right, top, or bottom)"
                    ))
                })?;
            }
            preset.width = want_nonnegative(&mut values, &format!("{prefix}width"))?;
            preset.height = want_nonnegative(&mut values, &format!("{prefix}height"))?;
            if let Some(v) = want_bool(&mut values, &format!("{prefix}modal"))? {
                preset.modal = v;
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}drag_dismiss"))? {
                preset = preset.drag_dismiss(v);
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}resizable"))? {
                preset = preset.resizable(v);
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}drag_threshold_px"))? {
                preset = preset.drag_threshold_px(v);
            }
            if let Some(v) =
                want_nonnegative(&mut values, &format!("{prefix}drag_velocity_px_per_ms"))?
            {
                let spec = preset
                    .drag
                    .unwrap_or_else(|| crate::components::DragSpec::new(preset.side));
                preset.drag = Some(crate::components::DragSpec {
                    velocity_px_per_ms: v,
                    ..spec
                });
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}min_size"))? {
                let spec = preset
                    .drag
                    .unwrap_or_else(|| crate::components::DragSpec::new(preset.side));
                preset.drag = Some(crate::components::DragSpec {
                    min_size: Some(v),
                    ..spec
                });
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}max_size"))? {
                let spec = preset
                    .drag
                    .unwrap_or_else(|| crate::components::DragSpec::new(preset.side));
                preset.drag = Some(crate::components::DragSpec {
                    max_size: Some(v),
                    ..spec
                });
            }
            config = config.drawer_preset(name, preset);
        }

        // [menus.<name>]
        for name in section_names(&doc.tables, "menus.") {
            let prefix = format!("menus.{name}.");
            let mut preset = MenuConfig::new();
            if let Some(raw) = want_str(&mut values, &format!("{prefix}placement"))? {
                preset = preset.placement(parse_overlay_placement(
                    &raw,
                    &format!("{prefix}placement"),
                )?);
            }
            if let Some(gap) = want_nonnegative(&mut values, &format!("{prefix}gap"))? {
                preset.overlay = preset.overlay.gap_px(gap);
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}dismiss_on_escape"))? {
                preset.dismiss.on_escape = v;
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}dismiss_on_outside_click"))? {
                preset.dismiss.on_outside_click = v;
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}typeahead"))? {
                preset.typeahead = v;
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}close_on_select"))? {
                preset.close_on_select = v;
            }
            if let Some(ms) = want_u64(&mut values, &format!("{prefix}submenu_open_delay_ms"))? {
                preset = preset.submenu_open_delay(std::time::Duration::from_millis(ms));
            }
            if let Some(ms) = want_u64(&mut values, &format!("{prefix}submenu_close_delay_ms"))? {
                preset = preset.submenu_close_delay(std::time::Duration::from_millis(ms));
            }
            config = config.menu_preset(name, preset);
        }

        // [hover_cards.<name>]
        for name in section_names(&doc.tables, "hover_cards.") {
            let prefix = format!("hover_cards.{name}.");
            let mut preset = HoverCardConfig::new();
            if let Some(raw) = want_str(&mut values, &format!("{prefix}placement"))? {
                preset = preset.placement(parse_overlay_placement(
                    &raw,
                    &format!("{prefix}placement"),
                )?);
            }
            if let Some(gap) = want_nonnegative(&mut values, &format!("{prefix}gap"))? {
                preset.overlay = preset.overlay.gap_px(gap);
            }
            if let Some(ms) = want_u64(&mut values, &format!("{prefix}show_delay_ms"))? {
                preset = preset.show_delay(std::time::Duration::from_millis(ms));
            }
            if let Some(ms) = want_u64(&mut values, &format!("{prefix}hide_delay_ms"))? {
                preset = preset.hide_delay(std::time::Duration::from_millis(ms));
            }
            config = config.hover_card_preset(name, preset);
        }

        // [selects.<name>]
        for name in section_names(&doc.tables, "selects.") {
            let prefix = format!("selects.{name}.");
            let mut preset = crate::components::select::SelectConfig::new();
            if let Some(raw) = want_str(&mut values, &format!("{prefix}placement"))? {
                preset = preset.placement(parse_overlay_placement(
                    &raw,
                    &format!("{prefix}placement"),
                )?);
            }
            if let Some(gap) = want_nonnegative(&mut values, &format!("{prefix}gap"))? {
                preset.overlay = preset.overlay.gap_px(gap);
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}dismiss_on_escape"))? {
                preset.dismiss.on_escape = v;
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}dismiss_on_outside_click"))? {
                preset.dismiss.on_outside_click = v;
            }
            config = config.select_preset(name, preset);
        }

        // [notifications]
        {
            let mut notifications = crate::components::toast::NotificationDefaults::default();
            if let Some(raw) = want_str(&mut values, "notifications.position")? {
                notifications.position = ToastPosition::from_name(&raw).ok_or_else(|| {
                    validation(format!(
                        "notifications.position: unknown value {raw:?} (expected top-start, top-center, top-end, bottom-start, bottom-center, or bottom-end)"
                    ))
                })?;
            }
            if let Some(ms) = want_u64(&mut values, "notifications.duration_ms")? {
                notifications.duration_ms = ms;
            }
            if let Some(n) = want_u64(&mut values, "notifications.max_visible")? {
                notifications.max_visible = usize::try_from(n)
                    .map_err(|_| validation("notifications.max_visible: value too large"))?
                    .max(1);
            }
            if let Some(v) = want_bool(&mut values, "notifications.pause_on_hover")? {
                notifications.pause_on_hover = v;
            }
            config.notifications = notifications;
        }

        // [components.<overlay>] preset selections
        config.popover_preset = want_str(&mut values, "components.popover.preset")?;
        config.dialog_preset = want_str(&mut values, "components.dialog.preset")?;
        config.drawer_preset = want_str(&mut values, "components.drawer.preset")?;
        config.menu_preset = want_str(&mut values, "components.dropdown_menu.preset")?;
        config.hover_card_preset = want_str(&mut values, "components.hover_card.preset")?;
        config.select_preset = want_str(&mut values, "components.select.preset")?;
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
        let mut variant_memo: HashMap<String, Style> = HashMap::new();
        for name in &names {
            let style = variant_style_from(
                &mut values,
                section,
                name,
                &mut Vec::new(),
                &mut variant_memo,
            )?;
            if target == 0 {
                config.badge_variants.push((name.clone(), style));
            } else {
                config.tabs_variants.push((name.clone(), style));
            }
        }
    }

    // Generic custom-variant registries ([variants.<component>.<name>])
    // for components without a dedicated registry field.
    for component in [
        "checkbox",
        "switch",
        "slider",
        "separator",
        "progress",
        "label",
        "avatar",
        "spinner",
        "skeleton",
        "select",
        "radio",
        "input",
    ] {
        let section = format!("variants.{component}.");
        let mut names: Vec<String> = Vec::new();
        for table in &doc.tables {
            if let Some(rest) = table.strip_prefix(&section) {
                let name = rest.split('.').next().unwrap_or(rest).to_string();
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names.sort();
        let mut variant_memo: HashMap<String, Style> = HashMap::new();
        for name in &names {
            let style = variant_style_from(
                &mut values,
                &section,
                name,
                &mut Vec::new(),
                &mut variant_memo,
            )?;
            if let Some(existing) = config
                .component_variants
                .iter_mut()
                .find(|(c, n, _)| c == component && n == name)
            {
                existing.2 = style;
            } else {
                config
                    .component_variants
                    .push((component.to_string(), name.clone(), style));
            }
        }
    }

    // --- Per-component defaults ([components.*]) ---
    let mut component_motion_refs: Vec<(String, String)> = Vec::new();
    let mut component_variant_refs: Vec<(String, String)> = Vec::new();
    let mut component_effect_refs: Vec<(String, String)> = Vec::new();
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
        if let Some(raw) = want_str(&mut values, "components.slider.orientation")? {
            config.slider.orientation = Some(match raw.trim().to_lowercase().as_str() {
                "horizontal" => Orientation::Horizontal,
                "vertical" => Orientation::Vertical,
                other => {
                    return Err(validation(format!(
                        "components.slider.orientation: unknown value {other:?}"
                    )));
                }
            });
        }
        config.number_input.disabled = want_bool(&mut values, "components.number_input.disabled")?;
        config.number_input.read_only =
            want_bool(&mut values, "components.number_input.read_only")?;
        config.number_input.step = want_positive(&mut values, "components.number_input.step")?;
        config.listbox.disabled = want_bool(&mut values, "components.listbox.disabled")?;
        config.listbox.multiple = want_bool(&mut values, "components.listbox.multiple")?;
        config.listbox.required = want_bool(&mut values, "components.listbox.required")?;
        config.listbox.wrap = want_bool(&mut values, "components.listbox.wrap")?;
        config.collapsible.disabled = want_bool(&mut values, "components.collapsible.disabled")?;
        config.accordion.disabled = want_bool(&mut values, "components.accordion.disabled")?;
        if let Some(raw) = want_str(&mut values, "components.accordion.mode")? {
            config.accordion.mode = Some(
                crate::components::collapsible::AccordionMode::from_name(&raw).ok_or_else(|| {
                    validation(format!(
                        "components.accordion.mode: unknown value {raw:?} (expected single|multiple)"
                    ))
                })?,
            );
        }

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
        if let Some(raw) = want_str(&mut values, "components.select.placement")? {
            config.select.overlay = config.select.overlay.preferred(
                crate::overlay::OverlayPlacement::from_name(&raw).ok_or_else(|| {
                    validation(format!(
                        "components.select.placement: unknown placement {raw:?}"
                    ))
                })?,
            );
        }
        if let Some(gap) = want_nonnegative(&mut values, "components.select.gap")? {
            config.select.overlay = config.select.overlay.gap_px(gap);
        }
        if let Some(v) = want_bool(&mut values, "components.select.dismiss_on_escape")? {
            config.select.dismiss.on_escape = v;
        }
        if let Some(v) = want_bool(&mut values, "components.select.dismiss_on_outside_click")? {
            config.select.dismiss.on_outside_click = v;
        }
        config.radio.disabled = want_bool(&mut values, "components.radio.disabled")?;

        if let Some(raw) = want_str(&mut values, "components.input.placeholder")? {
            config.input.placeholder = Some(Box::leak(raw.into_boxed_str()) as &'static str);
        }
        config.input.disabled = want_bool(&mut values, "components.input.disabled")?;
        config.input.readonly = want_bool(&mut values, "components.input.readonly")?;
        config.input.password = want_bool(&mut values, "components.input.password")?;

        // Overlay component defaults ([components.popover|dialog|
        // drawer|dropdown_menu|hover_card]) — same keys as the
        // named preset registries, applied at construction under
        // any named preset.
        if let Some(raw) = want_str(&mut values, "components.popover.placement")? {
            config.popover = config.popover.placement(parse_overlay_placement(
                &raw,
                "components.popover.placement",
            )?);
        }
        if let Some(gap) = want_nonnegative(&mut values, "components.popover.gap")? {
            config.popover = config.popover.gap_px(gap);
        }
        if let Some(ms) = want_u64(&mut values, "components.popover.hover_delay_ms")? {
            config.popover.overlay = config
                .popover
                .overlay
                .hover_delay(std::time::Duration::from_millis(ms));
        }
        if let Some(ms) = want_u64(&mut values, "components.popover.hide_delay_ms")? {
            config.popover.overlay = config
                .popover
                .overlay
                .hide_delay(std::time::Duration::from_millis(ms));
        }
        if let Some(raw) = want_str(&mut values, "components.popover.trigger_mode")? {
            config.popover.trigger_mode = match raw.trim().to_lowercase().as_str() {
                "click" => crate::components::overlay_layer::TriggerMode::Click,
                "hover" => crate::components::overlay_layer::TriggerMode::Hover,
                "focus" => crate::components::overlay_layer::TriggerMode::Focus,
                "programmatic" => crate::components::overlay_layer::TriggerMode::Programmatic,
                other => {
                    return Err(validation(format!(
                        "components.popover.trigger_mode: unknown value {other:?}"
                    )));
                }
            };
        }
        if let Some(v) = want_bool(&mut values, "components.popover.dismiss_on_escape")? {
            config.popover.dismiss.on_escape = v;
        }
        if let Some(v) = want_bool(&mut values, "components.popover.dismiss_on_outside_click")? {
            config.popover.dismiss.on_outside_click = v;
        }

        if let Some(v) = want_bool(&mut values, "components.dialog.modal")? {
            config.dialog.modal = v;
        }
        if let Some(v) = want_bool(&mut values, "components.dialog.focus_trap")? {
            config.dialog.trap.enabled = v;
        }
        if let Some(v) = want_bool(&mut values, "components.dialog.restore_focus")? {
            config.dialog.trap.restore_on_close = v;
        }
        if let Some(alpha) = want_nonnegative(&mut values, "components.dialog.backdrop_alpha")? {
            if alpha > 1.0 {
                return Err(validation(
                    "components.dialog.backdrop_alpha: must be within 0..=1".to_string(),
                ));
            }
            config.dialog.backdrop_alpha = alpha;
        }
        if let Some(blur) = want_nonnegative(&mut values, "components.dialog.backdrop_blur")? {
            config.dialog.backdrop_blur = Some(blur);
        }
        if let Some(v) = want_nonnegative(&mut values, "components.dialog.max_width")? {
            config.dialog.max_width = Some(v);
        }
        if let Some(v) = want_nonnegative(&mut values, "components.dialog.max_height")? {
            config.dialog.max_height = Some(v);
        }
        if let Some(v) = want_bool(&mut values, "components.dialog.dismiss_on_escape")? {
            config.dialog.dismiss.on_escape = v;
        }
        if let Some(v) = want_bool(&mut values, "components.dialog.dismiss_on_outside_click")? {
            config.dialog.dismiss.on_outside_click = v;
        }

        if let Some(raw) = want_str(&mut values, "components.drawer.side")? {
            config.drawer.side =
                crate::components::overlay_layer::EdgeSide::from_name(&raw).ok_or_else(|| {
                    validation(format!(
                        "components.drawer.side: unknown side {raw:?} (expected left, right, top, or bottom)"
                    ))
                })?;
        }
        if let Some(v) = want_nonnegative(&mut values, "components.drawer.width")? {
            config.drawer.width = Some(v);
        }
        if let Some(v) = want_nonnegative(&mut values, "components.drawer.height")? {
            config.drawer.height = Some(v);
        }
        if let Some(v) = want_bool(&mut values, "components.drawer.modal")? {
            config.drawer.modal = v;
        }
        if let Some(alpha) = want_nonnegative(&mut values, "components.drawer.backdrop_alpha")? {
            if alpha > 1.0 {
                return Err(validation(
                    "components.drawer.backdrop_alpha: must be within 0..=1".to_string(),
                ));
            }
            config.drawer.backdrop_alpha = alpha;
        }
        if let Some(blur) = want_nonnegative(&mut values, "components.drawer.backdrop_blur")? {
            config.drawer.backdrop_blur = Some(blur);
        }
        if let Some(v) = want_bool(&mut values, "components.drawer.drag_dismiss")? {
            config.drawer = config.drawer.drag_dismiss(v);
        }
        if let Some(v) = want_bool(&mut values, "components.drawer.resizable")? {
            config.drawer = config.drawer.resizable(v);
        }
        if let Some(v) = want_nonnegative(&mut values, "components.drawer.drag_threshold_px")? {
            config.drawer = config.drawer.drag_threshold_px(v);
        }
        if let Some(v) = want_nonnegative(&mut values, "components.drawer.drag_velocity_px_per_ms")?
        {
            let spec = config
                .drawer
                .drag
                .unwrap_or_else(|| crate::components::DragSpec::new(config.drawer.side));
            config.drawer.drag = Some(crate::components::DragSpec {
                velocity_px_per_ms: v,
                ..spec
            });
        }
        if let Some(v) = want_nonnegative(&mut values, "components.drawer.min_size")? {
            let spec = config
                .drawer
                .drag
                .unwrap_or_else(|| crate::components::DragSpec::new(config.drawer.side));
            config.drawer.drag = Some(crate::components::DragSpec {
                min_size: Some(v),
                ..spec
            });
        }
        if let Some(v) = want_nonnegative(&mut values, "components.drawer.max_size")? {
            let spec = config
                .drawer
                .drag
                .unwrap_or_else(|| crate::components::DragSpec::new(config.drawer.side));
            config.drawer.drag = Some(crate::components::DragSpec {
                max_size: Some(v),
                ..spec
            });
        }
        if let Some(v) = want_bool(&mut values, "components.drawer.dismiss_on_escape")? {
            config.drawer.dismiss.on_escape = v;
        }
        if let Some(v) = want_bool(&mut values, "components.drawer.dismiss_on_outside_click")? {
            config.drawer.dismiss.on_outside_click = v;
        }

        if let Some(raw) = want_str(&mut values, "components.dropdown_menu.placement")? {
            config.menu = config.menu.placement(parse_overlay_placement(
                &raw,
                "components.dropdown_menu.placement",
            )?);
        }
        if let Some(gap) = want_nonnegative(&mut values, "components.dropdown_menu.gap")? {
            config.menu.overlay = config.menu.overlay.gap_px(gap);
        }
        if let Some(v) = want_bool(&mut values, "components.dropdown_menu.typeahead")? {
            config.menu.typeahead = v;
        }
        if let Some(v) = want_bool(&mut values, "components.dropdown_menu.close_on_select")? {
            config.menu.close_on_select = v;
        }
        if let Some(ms) = want_u64(
            &mut values,
            "components.dropdown_menu.submenu_open_delay_ms",
        )? {
            config.menu = config
                .menu
                .submenu_open_delay(std::time::Duration::from_millis(ms));
        }
        if let Some(ms) = want_u64(
            &mut values,
            "components.dropdown_menu.submenu_close_delay_ms",
        )? {
            config.menu = config
                .menu
                .submenu_close_delay(std::time::Duration::from_millis(ms));
        }
        if let Some(v) = want_bool(&mut values, "components.dropdown_menu.dismiss_on_escape")? {
            config.menu.dismiss.on_escape = v;
        }
        if let Some(v) = want_bool(
            &mut values,
            "components.dropdown_menu.dismiss_on_outside_click",
        )? {
            config.menu.dismiss.on_outside_click = v;
        }

        if let Some(raw) = want_str(&mut values, "components.hover_card.placement")? {
            config.hover_card = config.hover_card.placement(parse_overlay_placement(
                &raw,
                "components.hover_card.placement",
            )?);
        }
        if let Some(gap) = want_nonnegative(&mut values, "components.hover_card.gap")? {
            config.hover_card.overlay = config.hover_card.overlay.gap_px(gap);
        }
        if let Some(ms) = want_u64(&mut values, "components.hover_card.show_delay_ms")? {
            config.hover_card = config
                .hover_card
                .show_delay(std::time::Duration::from_millis(ms));
        }
        if let Some(ms) = want_u64(&mut values, "components.hover_card.hide_delay_ms")? {
            config.hover_card = config
                .hover_card
                .hide_delay(std::time::Duration::from_millis(ms));
        }
        if let Some(v) = want_bool(&mut values, "components.hover_card.dismiss_on_escape")? {
            config.hover_card.dismiss.on_escape = v;
        }
        if let Some(v) = want_bool(
            &mut values,
            "components.hover_card.dismiss_on_outside_click",
        )? {
            config.hover_card.dismiss.on_outside_click = v;
        }

        // Motion/effect preset references resolve after the
        // [animations.*]/[effects.*] registries are parsed.
        for name in [
            "badge",
            "card",
            "checkbox",
            "switch",
            "slider",
            "separator",
            "progress",
            "label",
            "avatar",
            "spinner",
            "skeleton",
            "tabs",
            "select",
            "radio",
            "input",
        ] {
            if let Some(raw) = want_str(&mut values, &format!("components.{name}.motion"))? {
                component_motion_refs.push((name.to_string(), raw));
            }
            if let Some(raw) = want_str(&mut values, &format!("components.{name}.effect"))? {
                component_effect_refs.push((name.to_string(), raw));
            }
            if let Some(raw) =
                want_str(&mut values, &format!("components.{name}.accessible_label"))?
            {
                set_component_accessible_label(
                    &mut config,
                    name,
                    Box::leak(raw.into_boxed_str()) as &'static str,
                );
            }
            if let Some(raw) = want_str(
                &mut values,
                &format!("components.{name}.accessible_description"),
            )? {
                set_component_accessible_description(
                    &mut config,
                    name,
                    Box::leak(raw.into_boxed_str()) as &'static str,
                );
            }
            if matches!(
                name,
                "checkbox"
                    | "switch"
                    | "slider"
                    | "separator"
                    | "progress"
                    | "label"
                    | "avatar"
                    | "spinner"
                    | "skeleton"
                    | "select"
                    | "radio"
                    | "input"
            ) {
                if let Some(raw) = want_str(&mut values, &format!("components.{name}.variant"))? {
                    component_variant_refs.push((name.to_string(), raw));
                }
            }
        }
    }

    // --- Icon pack configuration ([icons] pack/size/stroke +
    // [icons.semantic] role overrides) ---
    {
        use crate::icons::{IconPack, SemanticIcon};
        if let Some(raw) = want_str(&mut values, "icons.pack")? {
            let pack = IconPack::from_name(&raw).ok_or_else(|| {
                validation(format!(
                    "icons.pack: unknown pack {raw:?} (expected core, lucide, tabler, phosphor, fluent, heroicons, material, iconoir, bootstrap, or radix)"
                ))
            })?;
            if !pack.enabled() {
                return Err(validation(format!(
                    "icons.pack: pack {} is not enabled (enable the {} Cargo feature)",
                    pack.name(),
                    pack.name()
                )));
            }
            config.icon_pack = Some(pack);
        }
        if let Some(size) = want_positive(&mut values, "icons.size")? {
            config.icon_default_size = Some(size);
        }
        if let Some(stroke) = want_positive(&mut values, "icons.stroke")? {
            if let Some(pack) = config.icon_pack {
                let any_stroke = pack
                    .meta()
                    .map(|meta| {
                        meta.styles
                            .iter()
                            .any(|style| crate::icons::supports_stroke(pack, style))
                    })
                    .unwrap_or(false);
                if !any_stroke {
                    return Err(validation(format!(
                        "icons.stroke: pack {} has no stroke-based styles",
                        pack.name()
                    )));
                }
            }
            config.icon_default_stroke = Some(stroke);
        }
        for role in SemanticIcon::ALL {
            let key = format!("icons.semantic.{}", role.name());
            let Some(raw) = want_str(&mut values, &key)? else {
                continue;
            };
            let source = parse_icon_reference(&raw, &key)?;
            config = config.icon_semantic(role, source);
        }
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

    // --- Motion & Effects registries ([motion], [easings.*],
    // [springs.*], [transitions.*], [animations.*], [stagger.*],
    // [gradients.*], [effects.*], [transforms.*], [filters.*]) ---
    {
        use crate::effects::{
            ColorFilterConfig, EffectConfig, GradientConfig, GradientDirection, TransformConfig,
        };
        use crate::motion::{
            AnimationConfig, AnimationDirection, AnimationFillMode, AnimationRepeat, Easing,
            Keyframe, MotionConfig, MotionPreference, Property, SpringConfig, StaggerConfig,
            StaggerOrder, Transition,
        };

        // Global motion defaults.
        let mut motion = MotionConfig::default();
        if let Some(enabled) = want_bool(&mut values, "motion.enabled")? {
            motion.enabled = enabled;
        }
        if let Some(raw) = want_str(&mut values, "motion.preference")? {
            motion.preference = match raw.trim().to_lowercase().as_str() {
                "system" => MotionPreference::System,
                "full" => MotionPreference::Full,
                "reduced" => MotionPreference::Reduced,
                "disabled" => MotionPreference::Disabled,
                other => {
                    return Err(validation(format!(
                        "motion.preference: unknown value {other:?} (expected system, full, reduced, or disabled)"
                    )));
                }
            };
        }
        if let Some(d) = want_u64(&mut values, "motion.default_duration")? {
            motion.default_duration_ms = d;
        }
        if let Some(raw) = want_str(&mut values, "motion.default_easing")? {
            motion.default_easing = config.easing_named(&raw).ok_or_else(|| {
                validation(format!("motion.default_easing: unknown easing {raw:?}"))
            })?;
        }
        config.motion = motion;

        // Accessibility + focus defaults.
        {
            use crate::accessibility::{AccessibilityConfig, HighContrastPreference};
            use crate::focus::FocusConfig;
            let mut accessibility = AccessibilityConfig::new();
            if let Some(v) = want_bool(&mut values, "accessibility.enabled")? {
                accessibility.enabled = v;
            }
            if let Some(raw) = want_str(&mut values, "accessibility.high_contrast")? {
                accessibility.high_contrast =
                    HighContrastPreference::from_name(&raw).ok_or_else(|| {
                        validation(format!(
                            "accessibility.high_contrast: unknown value {raw:?} (expected system, on, or off)"
                        ))
                    })?;
            }
            if let Some(raw) = want_str(&mut values, "accessibility.reduced_motion")? {
                config.motion.preference = match raw.trim().to_lowercase().as_str() {
                    "system" | "auto" => MotionPreference::System,
                    "full" | "on" => MotionPreference::Full,
                    "reduced" => MotionPreference::Reduced,
                    "disabled" | "off" => MotionPreference::Disabled,
                    other => {
                        return Err(validation(format!(
                            "accessibility.reduced_motion: unknown value {other:?} (expected system, full, reduced, or disabled)"
                        )));
                    }
                };
            }
            config.accessibility = accessibility;

            let mut focus = FocusConfig::new();
            if let Some(v) = want_bool(&mut values, "focus.restore_on_close")? {
                focus.restore_on_close = v;
            }
            if let Some(v) = want_bool(&mut values, "focus.keyboard_navigation")? {
                focus.keyboard_navigation = v;
            }
            if let Some(v) = want_bool(&mut values, "focus.focus_visible")? {
                focus.focus_visible = v;
            }
            if let Some(v) = want_bool(&mut values, "focus.directional_navigation")? {
                focus.directional_navigation = v;
            }
            if let Some(v) = want_bool(&mut values, "focus.wrap_navigation")? {
                focus.wrap_navigation = v;
            }
            config.focus = focus;
        }

        // Rendering engine limits.
        let mut rendering = crate::rendering::RenderingConfig::default();
        if let Some(n) = want_u64(&mut values, "rendering.gradient_cache_entries")? {
            rendering.gradient_cache_entries = usize::try_from(n).unwrap_or(usize::MAX).max(1);
        }
        if let Some(n) = want_u64(&mut values, "rendering.gradient_texture_max")? {
            rendering.gradient_texture_max_px = u32::try_from(n).unwrap_or(u32::MAX).max(1);
        }
        if let Some(n) = want_u64(&mut values, "rendering.gradient_cache_max_bytes")? {
            rendering.gradient_cache_max_bytes = usize::try_from(n).unwrap_or(usize::MAX).max(1);
        }
        if let Some(n) = want_u64(&mut values, "rendering.max_shadow_layers")? {
            rendering.max_shadow_layers = usize::try_from(n).unwrap_or(usize::MAX).max(1);
        }
        if let Some(n) = want_u64(&mut values, "rendering.texture_budget_mb")? {
            rendering.texture_budget_mb = u32::try_from(n).unwrap_or(u32::MAX);
        }
        let mut blur_explicit = false;
        if let Some(raw) = want_str(&mut values, "rendering.blur_quality")? {
            blur_explicit = true;
            rendering.blur_quality =
                crate::effects::BlurQuality::from_name(&raw).ok_or_else(|| {
                    validation(format!(
                        "rendering.blur_quality: unknown value {raw:?} \
                     (expected auto, low, medium, or high)"
                    ))
                })?;
        }
        // Graphics quality + memory budgets ([graphics] /
        // [graphics.memory]); explicit [rendering] keys win
        // where both are set because parsing order applies
        // quality first, then the rendering keys above were
        // already read -- quality mapping therefore only fills
        // fields still at their defaults.
        if let Some(raw) = want_str(&mut values, "graphics.quality")? {
            match raw.trim().to_lowercase().as_str() {
                "performance" | "low" => {
                    if !blur_explicit {
                        rendering.blur_quality = crate::effects::BlurQuality::Low;
                    }
                    if rendering.gradient_texture_max_px == 256 {
                        rendering.gradient_texture_max_px = 128;
                    }
                }
                "balanced" | "medium" => {}
                "quality" | "high" => {
                    if !blur_explicit {
                        rendering.blur_quality = crate::effects::BlurQuality::High;
                    }
                    if rendering.gradient_texture_max_px == 256 {
                        rendering.gradient_texture_max_px = 512;
                    }
                }
                other => {
                    return Err(validation(format!(
                        "graphics.quality: unknown value {other:?} (expected performance, balanced, or quality)"
                    )));
                }
            }
        }
        if let Some(n) = want_u64(&mut values, "graphics.memory.texture_pool_budget_mb")? {
            rendering.texture_budget_mb = u32::try_from(n).unwrap_or(u32::MAX);
        }
        if let Some(n) = want_u64(&mut values, "graphics.memory.render_target_budget_mb")? {
            rendering.render_target_budget_mb = u32::try_from(n).unwrap_or(u32::MAX);
        }
        if let Some(n) = want_u64(&mut values, "graphics.memory.shader_cache_budget_mb")? {
            rendering.shader_cache_budget_mb = u32::try_from(n).unwrap_or(u32::MAX);
        }
        config.rendering = rendering;

        // Named easing curves: cubic_bezier = [x1, y1, x2, y2],
        // steps = <n>, or curve = "<built-in name>".
        for name in section_names(&doc.tables, "easings.") {
            let prefix = format!("easings.{name}.");
            let bezier = values.remove(&format!("{prefix}cubic_bezier"));
            let steps = want_u64(&mut values, &format!("{prefix}steps"))?;
            let curve = want_str(&mut values, &format!("{prefix}curve"))?;
            let set_count = usize::from(bezier.is_some())
                + usize::from(steps.is_some())
                + usize::from(curve.is_some());
            if set_count != 1 {
                return Err(validation(format!(
                    "easings.{name}: set exactly one of cubic_bezier, steps, or curve"
                )));
            }
            let easing = if let Some(TomlValue::Array(points)) = bezier {
                if points.len() != 4 {
                    return Err(validation(format!(
                        "easings.{name}.cubic_bezier: expected exactly 4 numbers [x1, y1, x2, y2]"
                    )));
                }
                let mut coords = [0.0f32; 4];
                for (i, point) in points.iter().enumerate() {
                    coords[i] = num(point, &format!("easings.{name}.cubic_bezier"))?;
                }
                Easing::cubic_bezier(coords[0], coords[1], coords[2], coords[3])
            } else if let Some(steps) = steps {
                let steps = u32::try_from(steps)
                    .map_err(|_| validation(format!("easings.{name}.steps: value too large")))?;
                if steps == 0 {
                    return Err(validation(format!("easings.{name}.steps: must be >= 1")));
                }
                Easing::steps(steps)
            } else {
                let curve_name = curve.unwrap_or_default();
                Easing::from_name(&curve_name).ok_or_else(|| {
                    validation(format!(
                        "easings.{name}.curve: unknown easing curve {curve_name:?}"
                    ))
                })?
            };
            config = config.easing_preset(name, easing);
        }

        // Named springs.
        for name in section_names(&doc.tables, "springs.") {
            let prefix = format!("springs.{name}.");
            let mut spring = SpringConfig::new();
            if let Some(mass) = want_positive(&mut values, &format!("{prefix}mass"))? {
                spring.mass = mass;
            }
            if let Some(stiffness) = want_positive(&mut values, &format!("{prefix}stiffness"))? {
                spring.stiffness = stiffness;
            }
            if let Some(damping) = want_nonnegative(&mut values, &format!("{prefix}damping"))? {
                spring.damping = damping;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}rest_displacement"))? {
                spring.rest_displacement = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}rest_speed"))? {
                spring.rest_speed = v;
            }
            config = config.spring_preset(name, spring);
        }

        // Named transitions (easing/spring are name references).
        for name in section_names(&doc.tables, "transitions.") {
            let prefix = format!("transitions.{name}.");
            let mut transition = Transition::new();
            if let Some(d) = want_u64(&mut values, &format!("{prefix}duration"))? {
                transition.duration_ms = d;
            }
            if let Some(d) = want_u64(&mut values, &format!("{prefix}delay"))? {
                transition.delay_ms = d;
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}easing"))? {
                transition.easing = config.easing_named(&raw).ok_or_else(|| {
                    validation(format!("transitions.{name}.easing: unknown easing {raw:?}"))
                })?;
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}spring"))? {
                transition.spring = Some(config.spring_named(&raw).ok_or_else(|| {
                    validation(format!("transitions.{name}.spring: unknown spring {raw:?}"))
                })?);
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}properties"))? {
                let mut properties = Vec::new();
                for part in raw.split(',').map(str::trim).filter(|p| !p.is_empty()) {
                    properties.push(Property::from_name(part).ok_or_else(|| {
                        validation(format!(
                            "transitions.{name}.properties: unknown property {part:?}"
                        ))
                    })?);
                }
                // `Transition` holds a static slice; leak the
                // bounded config-load list (same precedent as
                // TOML font families above).
                transition.properties =
                    Some(Box::leak(properties.into_boxed_slice()) as &'static [Property]);
            }
            config = config.transition_preset(name, transition);
        }

        // Named animations (spring/easing are name references;
        // keyframes is an array of tables).
        for name in section_names(&doc.tables, "animations.") {
            let prefix = format!("animations.{name}.");
            let mut animation = AnimationConfig::new();
            if let Some(d) = want_u64(&mut values, &format!("{prefix}duration"))? {
                animation.duration_ms = d;
            }
            if let Some(d) = want_u64(&mut values, &format!("{prefix}delay"))? {
                animation.delay_ms = d;
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}easing"))? {
                animation.easing = config.easing_named(&raw).ok_or_else(|| {
                    validation(format!("animations.{name}.easing: unknown easing {raw:?}"))
                })?;
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}spring"))? {
                animation.spring = Some(config.spring_named(&raw).ok_or_else(|| {
                    validation(format!("animations.{name}.spring: unknown spring {raw:?}"))
                })?);
            }
            let repeat_raw = want_str(&mut values, &format!("{prefix}repeat"))?;
            let repeat_count = want_u64(&mut values, &format!("{prefix}repeat_count"))?;
            if repeat_raw.is_some() && repeat_count.is_some() {
                return Err(validation(format!(
                    "animations.{name}: set either repeat or repeat_count, not both"
                )));
            }
            if let Some(raw) = repeat_raw {
                animation.repeat = match raw.trim().to_lowercase().as_str() {
                    "once" => AnimationRepeat::Once,
                    "forever" => AnimationRepeat::Forever,
                    other => {
                        return Err(validation(format!(
                            "animations.{name}.repeat: unknown value {other:?} (expected once or forever)"
                        )));
                    }
                };
            }
            if let Some(count) = repeat_count {
                let count = u32::try_from(count).map_err(|_| {
                    validation(format!("animations.{name}.repeat_count: value too large"))
                })?;
                animation.repeat = AnimationRepeat::Count(count.max(1));
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}direction"))? {
                animation.direction = match raw.trim().to_lowercase().replace('-', "_").as_str() {
                    "normal" => AnimationDirection::Normal,
                    "reverse" => AnimationDirection::Reverse,
                    "alternate" => AnimationDirection::Alternate,
                    "alternate_reverse" => AnimationDirection::AlternateReverse,
                    other => {
                        return Err(validation(format!(
                            "animations.{name}.direction: unknown value {other:?}"
                        )));
                    }
                };
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}fill"))? {
                animation.fill = match raw.trim().to_lowercase().as_str() {
                    "none" => AnimationFillMode::None,
                    "forwards" => AnimationFillMode::Forwards,
                    "backwards" => AnimationFillMode::Backwards,
                    "both" => AnimationFillMode::Both,
                    other => {
                        return Err(validation(format!(
                            "animations.{name}.fill: unknown value {other:?}"
                        )));
                    }
                };
            }
            if let Some(speed) = want_positive(&mut values, &format!("{prefix}speed"))? {
                animation.speed = speed;
            }
            if let Some(opacity) = want_nonnegative(&mut values, &format!("{prefix}opacity"))? {
                if opacity > 1.0 {
                    return Err(validation(format!(
                        "animations.{name}.opacity: must be within 0..=1"
                    )));
                }
                animation.opacity = Some(opacity);
            }
            if let Some(scale) = want_positive(&mut values, &format!("{prefix}scale"))? {
                animation.scale = Some(scale);
            }
            if let Some(v) = want_f32(&mut values, &format!("{prefix}translate_x"))? {
                if !v.is_finite() {
                    return Err(validation(format!(
                        "animations.{name}.translate_x: must be finite"
                    )));
                }
                animation.translate_x = Some(v);
            }
            if let Some(v) = want_f32(&mut values, &format!("{prefix}translate_y"))? {
                if !v.is_finite() {
                    return Err(validation(format!(
                        "animations.{name}.translate_y: must be finite"
                    )));
                }
                animation.translate_y = Some(v);
            }
            if let Some(v) = want_f32(&mut values, &format!("{prefix}rotate"))? {
                if !v.is_finite() {
                    return Err(validation(format!(
                        "animations.{name}.rotate: must be finite"
                    )));
                }
                animation.rotate = Some(v);
            }
            if let Some(TomlValue::Array(frames)) = values.remove(&format!("{prefix}keyframes")) {
                let mut keyframes: Vec<Keyframe> = Vec::new();
                for (index, frame) in frames.iter().enumerate() {
                    let TomlValue::Table(map) = frame else {
                        return Err(validation(format!(
                            "animations.{name}.keyframes[{index}]: expected a keyframe table"
                        )));
                    };
                    let get_num = |key: &str| -> Result<Option<f32>> {
                        match map.get(key) {
                            Some(value) => Ok(Some(signed_num(
                                value,
                                &format!("{prefix}keyframes[{index}].{key}"),
                            )?)),
                            None => Ok(None),
                        }
                    };
                    let offset = get_num("offset")?.ok_or_else(|| {
                        validation(format!(
                            "animations.{name}.keyframes[{index}].offset: required"
                        ))
                    })?;
                    if !(0.0..=1.0).contains(&offset) {
                        return Err(validation(format!(
                            "animations.{name}.keyframes[{index}].offset: must be within 0..=1"
                        )));
                    }
                    let mut keyframe = Keyframe::new(offset);
                    if let Some(v) = get_num("opacity")? {
                        if v > 1.0 {
                            return Err(validation(format!(
                                "animations.{name}.keyframes[{index}].opacity: must be within 0..=1"
                            )));
                        }
                        keyframe.opacity = Some(v);
                    }
                    if let Some(v) = get_num("scale")? {
                        keyframe.scale = Some(v);
                    }
                    if let Some(v) = get_num("translate_x")? {
                        keyframe.translate_x = Some(v);
                    }
                    if let Some(v) = get_num("translate_y")? {
                        keyframe.translate_y = Some(v);
                    }
                    if let Some(v) = get_num("rotate")? {
                        keyframe.rotate = Some(v);
                    }
                    if let Some(TomlValue::String(raw)) = map.get("easing") {
                        keyframe.easing = Some(config.easing_named(raw).ok_or_else(|| {
                            validation(format!(
                                "animations.{name}.keyframes[{index}].easing: unknown easing {raw:?}"
                            ))
                        })?);
                    } else if map.contains_key("easing") {
                        return Err(validation(format!(
                            "animations.{name}.keyframes[{index}].easing: expected a string"
                        )));
                    }
                    keyframes.push(keyframe);
                }
                animation.keyframes =
                    Box::leak(keyframes.into_boxed_slice()) as &'static [Keyframe];
            }
            config = config.animation_preset(name, animation);
        }

        // Named gradients.
        for name in section_names(&doc.tables, "gradients.") {
            let prefix = format!("gradients.{name}.");
            let from_raw = values
                .remove(&format!("{prefix}from"))
                .ok_or_else(|| validation(format!("gradients.{name}.from: required")))?;
            let from = want_color(&from_raw, &format!("{prefix}from"))?;
            let to_raw = values
                .remove(&format!("{prefix}to"))
                .ok_or_else(|| validation(format!("gradients.{name}.to: required")))?;
            let to = want_color(&to_raw, &format!("{prefix}to"))?;
            let mut gradient = GradientConfig::new(from, to);
            if let Some(raw) = want_str(&mut values, &format!("{prefix}direction"))? {
                gradient.direction = GradientDirection::from_name(&raw).ok_or_else(|| {
                    validation(format!(
                        "gradients.{name}.direction: unknown direction {raw:?}"
                    ))
                })?;
            }
            if let Some(angle) = want_f32(&mut values, &format!("{prefix}angle"))? {
                if !angle.is_finite() {
                    return Err(validation(format!(
                        "gradients.{name}.angle: must be finite"
                    )));
                }
                gradient.direction = GradientDirection::Angle(angle);
            }
            if let Some(stop) = want_nonnegative(&mut values, &format!("{prefix}from_stop"))? {
                if stop > 1.0 {
                    return Err(validation(format!(
                        "gradients.{name}.from_stop: must be within 0..=1"
                    )));
                }
                gradient.from_stop = stop;
            }
            if let Some(stop) = want_nonnegative(&mut values, &format!("{prefix}to_stop"))? {
                if stop > 1.0 {
                    return Err(validation(format!(
                        "gradients.{name}.to_stop: must be within 0..=1"
                    )));
                }
                gradient.to_stop = stop;
            }
            config = config.gradient_preset(name, gradient);
        }

        // Named custom shader presets ([shaders.<name>]; parsed
        // before effects so custom_shader references resolve).
        for name in section_names(&doc.tables, "shaders.") {
            let prefix = format!("shaders.{name}.");
            let Some(raw_source) = want_str(&mut values, &format!("{prefix}source"))? else {
                return Err(validation(format!(
                    "{prefix}source: required (HLSL fragment source)"
                )));
            };
            let mut shader =
                crate::shaders::ShaderConfig::new(Box::leak(raw_source.into_boxed_str()));
            if let Some(TomlValue::Array(uniforms)) = values.remove(&format!("{prefix}uniforms")) {
                if uniforms.len() > 8 {
                    return Err(validation(format!(
                        "{prefix}uniforms: at most 8 uniform values are supported"
                    )));
                }
                for (index, entry) in uniforms.iter().enumerate() {
                    let TomlValue::Array(parts) = entry else {
                        return Err(validation(format!(
                            "{prefix}uniforms[{index}]: expected [x, y, z, w]"
                        )));
                    };
                    if parts.len() != 4 {
                        return Err(validation(format!(
                            "{prefix}uniforms[{index}]: expected exactly 4 numbers"
                        )));
                    }
                    let mut values4 = [0.0f32; 4];
                    for (slot, part) in parts.iter().enumerate() {
                        values4[slot] =
                            signed_num(part, &format!("{prefix}uniforms[{index}][{slot}]"))?;
                    }
                    shader = shader.uniform(index, values4);
                }
            }
            config = config.shader_preset(name, shader);
        }

        // Named sampler presets ([samplers.<name>]).
        for name in section_names(&doc.tables, "samplers.") {
            let prefix = format!("samplers.{name}.");
            let mut sampler = crate::shaders::SamplerConfig::new();
            if let Some(raw) = want_str(&mut values, &format!("{prefix}filter"))? {
                sampler.filter = match raw.trim().to_lowercase().as_str() {
                    "nearest" => crate::shaders::SamplerFilter::Nearest,
                    "linear" => crate::shaders::SamplerFilter::Linear,
                    other => {
                        return Err(validation(format!(
                            "{prefix}filter: unknown value {other:?} (expected nearest or linear)"
                        )));
                    }
                };
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}mip_filter"))? {
                sampler.mip_filter = match raw.trim().to_lowercase().as_str() {
                    "none" => crate::shaders::SamplerMipFilter::None,
                    "linear" => crate::shaders::SamplerMipFilter::Linear,
                    other => {
                        return Err(validation(format!(
                            "{prefix}mip_filter: unknown value {other:?} (expected none or linear)"
                        )));
                    }
                };
            }
            let address_raw = want_str(&mut values, &format!("{prefix}address"))?.or_else(|| {
                values
                    .remove(&format!("{prefix}address_mode"))
                    .and_then(|v| {
                        if let TomlValue::String(s) = v {
                            Some(s)
                        } else {
                            None
                        }
                    })
            });
            if let Some(raw) = address_raw {
                sampler.address = match raw.trim().to_lowercase().as_str() {
                    "clamp" => crate::shaders::SamplerAddressMode::Clamp,
                    "wrap" | "repeat" => crate::shaders::SamplerAddressMode::Wrap,
                    "mirror" => crate::shaders::SamplerAddressMode::Mirror,
                    other => {
                        return Err(validation(format!(
                            "{prefix}address: unknown value {other:?} (expected clamp, wrap, or mirror)"
                        )));
                    }
                };
            }
            config = config.sampler_preset(name, sampler);
        }

        // Named shader materials ([materials.<name>]):
        // `shader = "<[shaders.*] preset>"` plus numeric
        // parameters (sorted by name, scalar uniforms).
        for name in section_names(&doc.tables, "materials.") {
            let prefix = format!("materials.{name}.");
            let shader_name =
                want_str(&mut values, &format!("{prefix}shader"))?.ok_or_else(|| {
                    validation(format!(
                        "{prefix}shader: required (registered shader preset name)"
                    ))
                })?;
            let shader = config.shader_named(&shader_name).ok_or_else(|| {
                validation(format!(
                    "{prefix}shader: unknown shader preset {shader_name:?} (no [shaders.{shader_name}] table)"
                ))
            })?;
            let mut material = crate::shaders::ShaderMaterial::new(shader);
            let mut param_keys: Vec<String> = values
                .keys()
                .filter(|key| key.starts_with(&prefix))
                .map(|key| key[prefix.len()..].to_string())
                .collect();
            param_keys.sort();
            for key in param_keys {
                let value = want_f32(&mut values, &format!("{prefix}{key}"))?
                    .ok_or_else(|| validation(format!("{prefix}{key}: expected a number")))?;
                material = material.param(
                    Box::leak(key.into_boxed_str()),
                    crate::shaders::ShaderUniform::Scalar(value),
                );
            }
            config = config.material_preset(name, material);
        }

        // Named glass-engine materials ([glass.<name>]): preset
        // `kind` plus per-field overrides (all keys consumed).
        for name in section_names(&doc.tables, "glass.") {
            let prefix = format!("glass.{name}.");
            let mut material = match want_str(&mut values, &format!("{prefix}kind"))? {
                Some(raw) => {
                    let kind =
                        crate::glass::GlassMaterialKind::from_name(&raw).ok_or_else(|| {
                            validation(format!("{prefix}kind: unknown glass kind {raw:?}"))
                        })?;
                    crate::glass::GlassMaterial::preset(kind)
                }
                None => crate::glass::GlassMaterial::new(),
            };
            if let Some(raw) = values.remove(&format!("{prefix}tint")) {
                material.tint = Some(want_color(&raw, &format!("{prefix}tint"))?);
            }
            if let Some(raw) = values.remove(&format!("{prefix}border_color")) {
                material.border_color = Some(want_color(&raw, &format!("{prefix}border_color"))?);
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}blur_radius"))? {
                material.blur_radius = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}saturation"))? {
                material.saturation = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}contrast"))? {
                material.contrast = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}opacity"))? {
                if v > 1.0 {
                    return Err(validation(format!(
                        "glass.{name}.opacity: must be within 0..=1"
                    )));
                }
                material.opacity = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}radius"))? {
                material.radius = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}border_width"))? {
                material.border_width = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}refraction_px"))? {
                material.refraction_px = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}thickness_px"))? {
                material.thickness_px = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}chromatic_px"))? {
                material.chromatic_px = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}noise"))? {
                material.noise = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}fresnel"))? {
                material.fresnel = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}specular"))? {
                material.specular = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}sheen"))? {
                material.sheen = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}edge_width_px"))? {
                material.edge_width_px = v;
            }
            if let Some(v) = want_f32(&mut values, &format!("{prefix}specular_dir_x"))? {
                if !v.is_finite() {
                    return Err(validation(format!(
                        "glass.{name}.specular_dir_x: must be finite"
                    )));
                }
                material.specular_dir.0 = v;
            }
            if let Some(v) = want_f32(&mut values, &format!("{prefix}specular_dir_y"))? {
                if !v.is_finite() {
                    return Err(validation(format!(
                        "glass.{name}.specular_dir_y: must be finite"
                    )));
                }
                material.specular_dir.1 = v;
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}quality"))? {
                material.quality =
                    crate::glass::GlassQuality::from_name(&raw).ok_or_else(|| {
                        validation(format!("{prefix}quality: unknown glass quality {raw:?}"))
                    })?;
            }
            if let Some(v) = want_bool(&mut values, &format!("{prefix}reduced_transparency"))? {
                material.reduced_transparency = v;
            }
            config = config.glass_material_preset(name, material);
        }

        // Named command overrides ([commands.<id>]): ids may
        // contain dots ("demo.increment"), so names are derived
        // by stripping the known scalar field suffixes instead
        // of splitting on the first dot like other registries.
        {
            const COMMAND_FIELDS: [&str; 3] = ["title", "enabled", "keybinding"];
            let mut command_ids: Vec<String> = Vec::new();
            for key in values.keys() {
                let Some(rest) = key.strip_prefix("commands.") else {
                    continue;
                };
                let Some((id, field)) = rest.rsplit_once('.') else {
                    continue;
                };
                if COMMAND_FIELDS.contains(&field)
                    && !id.is_empty()
                    && !command_ids.iter().any(|existing| existing == id)
                {
                    command_ids.push(id.to_string());
                }
            }
            command_ids.sort();
            for id in command_ids {
                let prefix = format!("commands.{id}.");
                let mut command_override = crate::command::CommandOverride::default();
                if let Some(v) = want_str(&mut values, &format!("{prefix}title"))? {
                    command_override.title = Some(v);
                }
                if let Some(v) = want_bool(&mut values, &format!("{prefix}enabled"))? {
                    command_override.enabled = Some(v);
                }
                if let Some(v) = want_str(&mut values, &format!("{prefix}keybinding"))? {
                    command_override.keybinding = Some(v);
                }
                config = config.command_preset(id, command_override);
            }
        }

        // Named effect stacks (gradient/shadow-level are name
        // references; shadows is an array of tables, capacity
        // 16 stored layers).
        // Filter references resolve after [filters.*] below.
        let mut pending_filter_refs: Vec<(String, String)> = Vec::new();
        for name in section_names(&doc.tables, "effects.") {
            let prefix = format!("effects.{name}.");
            let mut effect = EffectConfig::new();
            if let Some(raw) = want_str(&mut values, &format!("{prefix}gradient"))? {
                effect.gradient = Some(config.gradient_named(&raw).ok_or_else(|| {
                    validation(format!("effects.{name}.gradient: unknown gradient {raw:?}"))
                })?);
            }
            if let Some(raw) = values.remove(&format!("{prefix}background")) {
                effect.background = Some(want_color(&raw, &format!("{prefix}background"))?);
            }
            if let Some(opacity) = want_nonnegative(&mut values, &format!("{prefix}opacity"))? {
                if opacity > 1.0 {
                    return Err(validation(format!(
                        "effects.{name}.opacity: must be within 0..=1"
                    )));
                }
                effect.opacity = Some(opacity);
            }
            if let Some(radius) = want_nonnegative(&mut values, &format!("{prefix}radius"))? {
                effect.radius = Some(radius);
            }
            if let Some(raw) = values.remove(&format!("{prefix}border_color")) {
                effect.border_color = Some(want_color(&raw, &format!("{prefix}border_color"))?);
            }
            if let Some(width) = want_nonnegative(&mut values, &format!("{prefix}border_width"))? {
                effect.border_width = Some(width);
            }
            if let Some(width) =
                want_nonnegative(&mut values, &format!("{prefix}border_width_top"))?
            {
                effect.border_width_top = Some(width);
            }
            if let Some(width) =
                want_nonnegative(&mut values, &format!("{prefix}border_width_right"))?
            {
                effect.border_width_right = Some(width);
            }
            if let Some(width) =
                want_nonnegative(&mut values, &format!("{prefix}border_width_bottom"))?
            {
                effect.border_width_bottom = Some(width);
            }
            if let Some(width) =
                want_nonnegative(&mut values, &format!("{prefix}border_width_left"))?
            {
                effect.border_width_left = Some(width);
            }
            if let Some(v) = want_f32(&mut values, &format!("{prefix}translate_x"))? {
                if !v.is_finite() {
                    return Err(validation(format!(
                        "effects.{name}.translate_x: must be finite"
                    )));
                }
                effect.translate_x = v;
            }
            if let Some(v) = want_f32(&mut values, &format!("{prefix}translate_y"))? {
                if !v.is_finite() {
                    return Err(validation(format!(
                        "effects.{name}.translate_y: must be finite"
                    )));
                }
                effect.translate_y = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}blur"))? {
                effect.blur = Some(v);
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}backdrop_blur"))? {
                effect.backdrop_blur = Some(v);
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}blur_quality"))? {
                effect.blur_quality =
                    Some(crate::effects::BlurQuality::from_name(&raw).ok_or_else(|| {
                        validation(format!(
                            "effects.{name}.blur_quality: unknown value {raw:?} \
                             (expected auto, low, medium, or high)"
                        ))
                    })?);
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}custom_shader"))? {
                effect.custom_shader = Some(
                    config.shader_named(&raw).ok_or_else(|| {
                        validation(format!(
                            "effects.{name}.custom_shader: unknown shader preset {raw:?} (no [shaders.{raw}] table)"
                        ))
                    })?,
                );
            }
            if let Some(inner) = parse_inner_effect(&mut values, &prefix, "inner_shadow")? {
                effect.inner_shadow = Some(inner);
            }
            if let Some(inner) = parse_inner_effect(&mut values, &prefix, "inner_glow")? {
                effect.inner_glow = Some(inner);
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}filter"))? {
                pending_filter_refs.push((name.clone(), raw));
            }
            parse_effect_shadows(&mut values, &prefix, &name, &mut effect)?;
            config = config.effect_preset(name, effect);
        }

        // Named transforms (scale/rotate are stored data —
        // capability-gated at render; see EFFECTS.md).
        for name in section_names(&doc.tables, "transforms.") {
            let prefix = format!("transforms.{name}.");
            let mut transform = TransformConfig::new();
            if let Some(v) = want_f32(&mut values, &format!("{prefix}translate_x"))? {
                transform.translate_x = v;
            }
            if let Some(v) = want_f32(&mut values, &format!("{prefix}translate_y"))? {
                transform.translate_y = v;
            }
            if let Some(v) = want_positive(&mut values, &format!("{prefix}scale"))? {
                transform.scale = v;
            }
            if let Some(v) = want_f32(&mut values, &format!("{prefix}rotate"))? {
                transform.rotate_deg = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}opacity"))? {
                if v > 1.0 {
                    return Err(validation(format!(
                        "transforms.{name}.opacity: must be within 0..=1"
                    )));
                }
                transform.opacity = v;
            }
            config = config.transform_preset(name, transform);
        }

        // Named colour filters (stored data; not rendered —
        // see EffectCapabilities).
        for name in section_names(&doc.tables, "filters.") {
            let prefix = format!("filters.{name}.");
            let mut filter = ColorFilterConfig::new();
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}brightness"))? {
                filter.brightness = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}contrast"))? {
                filter.contrast = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}saturate"))? {
                filter.saturate = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}grayscale"))? {
                filter.grayscale = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}sepia"))? {
                filter.sepia = v;
            }
            if let Some(v) = want_f32(&mut values, &format!("{prefix}hue_rotate"))? {
                filter.hue_rotate_deg = v;
            }
            if let Some(v) = want_nonnegative(&mut values, &format!("{prefix}invert"))? {
                filter.invert = v;
            }
            config = config.filter_preset(name, filter);
        }

        // Resolve effect -> filter references now that both
        // registries exist.
        for (effect_name, filter_name) in &pending_filter_refs {
            let filter = config.filter_named(filter_name).ok_or_else(|| {
                validation(format!(
                    "effects.{effect_name}.filter: unknown filter preset {filter_name:?}"
                ))
            })?;
            if let Some((_, effect)) = config.effects.iter_mut().find(|(n, _)| n == effect_name) {
                effect.color_filter = Some(filter);
            }
        }

        // Named stagger definitions (animation is a name
        // reference into [animations.*]; parsed last so cycles
        // are impossible — references only point backwards).
        for name in section_names(&doc.tables, "stagger.") {
            let prefix = format!("stagger.{name}.");
            let mut stagger = StaggerConfig::new();
            if let Some(d) = want_u64(&mut values, &format!("{prefix}delay"))? {
                stagger.delay_ms = d;
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}order"))? {
                stagger.order = match raw.trim().to_lowercase().replace('-', "_").as_str() {
                    "forward" => StaggerOrder::Forward,
                    "reverse" => StaggerOrder::Reverse,
                    "center_out" => StaggerOrder::CenterOut,
                    other => {
                        return Err(validation(format!(
                            "stagger.{name}.order: unknown value {other:?} (expected forward, reverse, or center_out)"
                        )));
                    }
                };
            }
            if let Some(raw) = want_str(&mut values, &format!("{prefix}animation"))? {
                stagger.animation = config.animation_named(&raw).ok_or_else(|| {
                    validation(format!(
                        "stagger.{name}.animation: unknown animation {raw:?}"
                    ))
                })?;
            }
            config = config.stagger_preset(name, stagger);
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
    let mut style_memo: HashMap<String, StylePreset> = HashMap::new();
    for name in &style_names {
        let preset = preset_from(&mut values, name, &mut Vec::new(), &mut style_memo)?;
        config = config.style_preset(name.clone(), preset);
    }

    // Named headless behaviour presets ([behaviors.<name>]).
    let mut behavior_names: Vec<String> = Vec::new();
    for table in &doc.tables {
        if let Some(rest) = table.strip_prefix("behaviors.") {
            let name = rest.split('.').next().unwrap_or(rest).to_string();
            if !behavior_names.contains(&name) {
                behavior_names.push(name);
            }
        }
    }
    behavior_names.sort();
    for name in &behavior_names {
        let prefix = format!("behaviors.{name}.");
        let mut preset = crate::interaction::BehaviorPreset::new();
        if let Some(kind) = want_str(&mut values, &format!("{prefix}kind"))? {
            const KINDS: [&str; 7] = [
                "toggle",
                "range",
                "selection",
                "expandable",
                "overlay",
                "editable",
                "pressable",
            ];
            if !KINDS.contains(&kind.trim().to_lowercase().as_str()) {
                return Err(validation(format!(
                    "{prefix}kind: unknown behaviour kind {kind:?} (expected {})",
                    KINDS.join(", ")
                )));
            }
            preset.kind = Some(Box::leak(kind.trim().to_lowercase().into_boxed_str()));
        }
        if let Some(raw) = want_str(&mut values, &format!("{prefix}checked"))? {
            preset.checked = Some(crate::interaction::tri_state_from_name(&raw).ok_or_else(|| {
                validation(format!(
                    "{prefix}checked: unknown tri-state {raw:?} (expected unchecked, checked, or indeterminate)"
                ))
            })?);
        }
        preset.allow_indeterminate =
            want_bool(&mut values, &format!("{prefix}allow_indeterminate"))?;
        preset.disabled = want_bool(&mut values, &format!("{prefix}disabled"))?;
        preset.read_only = want_bool(&mut values, &format!("{prefix}read_only"))?;
        preset.required = want_bool(&mut values, &format!("{prefix}required"))?;
        preset.multiple = want_bool(&mut values, &format!("{prefix}multiple"))?;
        preset.wrap = want_bool(&mut values, &format!("{prefix}wrap"))?;
        preset.open = want_bool(&mut values, &format!("{prefix}open"))?;
        preset.loading = want_bool(&mut values, &format!("{prefix}loading"))?;
        preset.password = want_bool(&mut values, &format!("{prefix}password"))?;
        preset.invalid = want_bool(&mut values, &format!("{prefix}invalid"))?;
        preset.min = want_f32(&mut values, &format!("{prefix}min"))?;
        preset.max = want_f32(&mut values, &format!("{prefix}max"))?;
        preset.value = want_f32(&mut values, &format!("{prefix}value"))?;
        preset.step = want_f32(&mut values, &format!("{prefix}step"))?;
        if let (Some(min), Some(max)) = (preset.min, preset.max) {
            if min > max {
                return Err(validation(format!(
                    "{prefix}min: minimum {min} exceeds maximum {max}"
                )));
            }
        }
        if let Some(step) = preset.step {
            if step <= 0.0 || !step.is_finite() {
                return Err(validation(format!(
                    "{prefix}step: must be a finite number > 0, got {step}"
                )));
            }
        }
        config = config.behavior_preset(name.clone(), preset);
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
    let mut button_variant_memo: HashMap<String, Style> = HashMap::new();
    for name in &variant_names {
        let style = variant_style_from(
            &mut values,
            "variants.button.",
            name,
            &mut Vec::new(),
            &mut button_variant_memo,
        )?;
        config.button_variants.push((name.clone(), style));
        // Structural + behavioral variant subtables (typed,
        // validated at load; unknown values are errors).
        let prefix = format!("variants.button.{name}.");
        let mut structure = crate::components::button::ButtonStructure::new();
        let mut has_structure = false;
        if let Some(raw) = want_str(&mut values, &format!("{prefix}structure.icon_position"))? {
            structure.icon_position =
                crate::components::button::IconPosition::from_name(&raw).ok_or_else(|| {
                    validation(format!(
                        "{prefix}structure.icon_position: unknown position {raw:?} (expected leading, trailing, above, or below)"
                    ))
                })?;
            has_structure = true;
        }
        if let Some(raw) = want_str(&mut values, &format!("{prefix}structure.content_alignment"))? {
            structure.content_alignment =
                crate::components::button::ContentAlignment::from_name(&raw).ok_or_else(|| {
                    validation(format!(
                        "{prefix}structure.content_alignment: unknown alignment {raw:?} (expected start, center, or end)"
                    ))
                })?;
            has_structure = true;
        }
        if has_structure {
            config = config.button_structure(name.clone(), structure);
        }
        let mut behavior = crate::components::button::ButtonBehavior::new();
        let mut has_behavior = false;
        if let Some(blocks) = want_bool(
            &mut values,
            &format!("{prefix}behavior.loading_blocks_activation"),
        )? {
            behavior.loading_blocks_activation = blocks;
            has_behavior = true;
        }
        if has_behavior {
            config = config.button_behavior(name.clone(), behavior);
        }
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

    // Validate per-component motion/effect references against
    // the registries parsed above.
    if let Some(motion_name) = &config.button.motion {
        if config.animation_named(motion_name).is_none() {
            return Err(validation(format!(
                "components.button.motion: unknown animation preset {motion_name:?} (no [animations.{motion_name}] table)"
            )));
        }
    }
    if let Some(effect_name) = &config.button.effect {
        if config.effect_named(effect_name).is_none() {
            return Err(validation(format!(
                "components.button.effect: unknown effect preset {effect_name:?} (no [effects.{effect_name}] table)"
            )));
        }
    }
    for (dialog_name, effect_name) in &dialog_backdrop_refs {
        let effect = config.effect_named(effect_name).ok_or_else(|| {
            validation(format!(
                "dialogs.{dialog_name}.backdrop_effect: unknown effect preset {effect_name:?} (no [effects.{effect_name}] table)"
            ))
        })?;
        if let Some((_, preset)) = config
            .dialogs
            .iter_mut()
            .find(|(name, _)| name == dialog_name)
        {
            if effect.backdrop_blur.is_some() {
                preset.backdrop_blur = effect.backdrop_blur;
            }
        }
    }
    for (dialog_name, enter_name, exit_name) in &dialog_animation_refs {
        let enter = enter_name
            .as_ref()
            .map(|name| {
                config.animation_named(name).ok_or_else(|| {
                    validation(format!(
                        "dialogs.{dialog_name}.enter_animation: unknown animation preset {name:?} (no [animations.{name}] table)"
                    ))
                })
            })
            .transpose()?;
        let exit = exit_name
            .as_ref()
            .map(|name| {
                config.animation_named(name).ok_or_else(|| {
                    validation(format!(
                        "dialogs.{dialog_name}.exit_animation: unknown animation preset {name:?} (no [animations.{name}] table)"
                    ))
                })
            })
            .transpose()?;
        if let Some((_, preset)) = config
            .dialogs
            .iter_mut()
            .find(|(name, _)| name == dialog_name)
        {
            if enter.is_some() {
                preset.motion = enter;
            }
            if exit.is_some() {
                preset.exit_animation = exit;
            }
        }
    }
    for (name, motion_name) in &component_motion_refs {
        let animation = config.animation_named(motion_name).ok_or_else(|| {
            validation(format!(
                "components.{name}.motion: unknown animation preset {motion_name:?} (no [animations.{motion_name}] table)"
            ))
        })?;
        set_component_motion(&mut config, name, animation);
    }
    for (name, effect_name) in &component_effect_refs {
        let effect = config.effect_named(effect_name).ok_or_else(|| {
            validation(format!(
                "components.{name}.effect: unknown effect preset {effect_name:?} (no [effects.{effect_name}] table)"
            ))
        })?;
        set_component_effect(&mut config, name, effect);
    }
    for (name, variant_name) in &component_variant_refs {
        let style = config
            .custom_variant_named(name, variant_name)
            .ok_or_else(|| {
                validation(format!(
                    "components.{name}.variant: unknown variant {variant_name:?} (no [variants.{name}.{variant_name}] table)"
                ))
            })?;
        set_component_custom_variant(&mut config, name, style);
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
