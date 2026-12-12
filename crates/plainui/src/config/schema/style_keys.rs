//! style_keys (split from `schema.rs`; see the parent module docs).

use crate::config::shadow_from_name;
use crate::style::Style;
use std::collections::HashMap;
use toml::Value as TomlValue;

use super::values::*;

#[allow(clippy::too_many_lines)] // style-key dispatch table in one pass over the listed keys
pub(super) fn style_from_keys(
    values: &mut HashMap<String, TomlValue>,
    prefix: &str,
) -> Result<Style> {
    let mut style = Style::new();
    for key in direct_keys(values, prefix) {
        let path = format!("{prefix}{key}");
        #[allow(clippy::expect_used)]
        // `path` was just listed by direct_keys, so the key is present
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

#[allow(clippy::cast_possible_truncation)] // TOML numbers are narrowed to the f32 px/value domain by design
pub(super) fn num(value: &TomlValue, path: &str) -> Result<f32> {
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

pub(super) fn negate_style_length(
    len: crate::style::StyleLength,
) -> Option<crate::style::StyleLength> {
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
        StyleLength::Auto
        | StyleLength::MinContent
        | StyleLength::MaxContent
        | StyleLength::FitContent(_) => return None,
    })
}

/// Signed length (insets may be negative): a TOML number (px) or a
/// length string with an optional leading `-`.
pub(super) fn line_kind_from_name(name: &str, path: &str) -> Result<crate::style::StyleLineKind> {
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

pub(super) fn style_length_signed_from_value(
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
pub(super) fn style_length_from_value(
    value: &TomlValue,
    path: &str,
) -> Result<crate::style::StyleLength> {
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
#[allow(clippy::cast_possible_truncation)] // TOML numbers are narrowed to the f32 px/value domain by design
pub(super) fn num_signed(value: &TomlValue, path: &str) -> Result<f32> {
    let v = value
        .as_float()
        .or_else(|| value.as_integer().map(|i| i as f64))
        .ok_or_else(|| validation(format!("{path}: expected a number")))? as f32;
    if !v.is_finite() {
        return Err(validation(format!("{path}: must be finite, got {v}")));
    }
    Ok(v)
}
