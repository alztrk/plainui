//! parsers (split from `schema.rs`; see the parent module docs).

use crate::config::{PlainUIConfig, StylePreset, shadow_from_name};
use crate::style::Style;
use std::collections::HashMap;
use toml::Value as TomlValue;

use super::style_keys::*;
use super::values::*;

pub(super) fn section_names(
    tables: &std::collections::HashSet<String>,
    prefix: &str,
) -> Vec<String> {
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

pub(super) fn parse_effect_shadows(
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

#[allow(clippy::large_types_passed_by_value)] // value is stored by move into the matched config slot
pub(super) fn set_component_custom_variant(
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
        "breadcrumb" => &mut config.breadcrumb.custom_variant,
        "pagination" => &mut config.pagination.custom_variant,
        "stepper" => &mut config.stepper.custom_variant,
        "navigation_menu" => &mut config.navigation_menu.custom_variant,
        "carousel" => &mut config.carousel.custom_variant,
        "rating" => &mut config.rating.custom_variant,
        "sidebar" => &mut config.sidebar.custom_variant,
        "toolbar" => &mut config.toolbar.custom_variant,
        "status_bar" => &mut config.status_bar.custom_variant,
        "title_bar" => &mut config.title_bar.custom_variant,
        "split_panel" => &mut config.split_panel.custom_variant,
        "multi_split_panel" => &mut config.multi_split_panel.custom_variant,
        "resizable_panel" => &mut config.resizable_panel.custom_variant,
        "dockable_panel" => &mut config.dockable_panel.custom_variant,
        "data_grid" => &mut config.data_grid.custom_variant,
        "split_button" => &mut config.split_button.custom_variant,
        "button_group" => &mut config.button_group.custom_variant,
        "toggle_group" => &mut config.toggle_group.custom_variant,
        "segmented_control" => &mut config.segmented_control.custom_variant,
        "input_group" => &mut config.input_group.custom_variant,
        "otp_input" => &mut config.otp_input.custom_variant,
        "range_slider" => &mut config.range_slider.custom_variant,
        "calendar" => &mut config.calendar.custom_variant,
        "date_picker" => &mut config.date_picker.custom_variant,
        "time_picker" => &mut config.time_picker.custom_variant,
        "date_range_picker" => &mut config.date_range_picker.custom_variant,
        "list_view" => &mut config.list_view.custom_variant,
        "table" => &mut config.table.custom_variant,
        "data_table" => &mut config.data_table.custom_variant,
        "tree_view" => &mut config.tree_view.custom_variant,
        "tree_grid" => &mut config.tree_grid.custom_variant,
        "property_grid" => &mut config.property_grid.custom_variant,
        "file_explorer" => &mut config.file_explorer.custom_variant,
        "kanban" => &mut config.kanban.custom_variant,
        "command_palette" => &mut config.command_palette.custom_variant,
        _ => return,
    };
    *slot = Some(style);
}

pub(super) fn set_component_motion(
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
        "alert" => config.alert.motion = Some(motion),
        "banner" => config.banner.motion = Some(motion),
        "aspect_ratio" => config.aspect_ratio.motion = Some(motion),
        "avatar_group" => config.avatar_group.motion = Some(motion),
        "chip" => config.chip.motion = Some(motion),
        "empty_state" => config.empty_state.motion = Some(motion),
        "image" => config.image.motion = Some(motion),
        "kbd" => config.kbd.motion = Some(motion),
        "rating" => config.rating.motion = Some(motion),
        "timeline" => config.timeline.motion = Some(motion),
        "typography" => config.typography.motion = Some(motion),
        "carousel" => config.carousel.motion = Some(motion),
        "breadcrumb" => config.breadcrumb.motion = Some(motion),
        "pagination" => config.pagination.motion = Some(motion),
        "stepper" => config.stepper.motion = Some(motion),
        "navigation_menu" => config.navigation_menu.motion = Some(motion),
        "combobox" => config.combobox.motion = Some(motion),
        "multi_select" => config.multi_select.motion = Some(motion),
        "autocomplete" => config.autocomplete.motion = Some(motion),
        "data_grid" => config.data_grid.motion = Some(motion),
        "split_button" => config.split_button.motion = Some(motion),
        "button_group" => config.button_group.motion = Some(motion),
        "toggle_group" => config.toggle_group.motion = Some(motion),
        "segmented_control" => config.segmented_control.motion = Some(motion),
        "input_group" => config.input_group.motion = Some(motion),
        "otp_input" => config.otp_input.motion = Some(motion),
        "range_slider" => config.range_slider.motion = Some(motion),
        "calendar" => config.calendar.motion = Some(motion),
        "date_picker" => config.date_picker.motion = Some(motion),
        "time_picker" => config.time_picker.motion = Some(motion),
        "date_range_picker" => config.date_range_picker.motion = Some(motion),
        "command_palette" => config.command_palette.motion = Some(motion),
        "list_view" => config.list_view.motion = Some(motion),
        "table" => config.table.motion = Some(motion),
        "data_table" => config.data_table.motion = Some(motion),
        "tree_view" => config.tree_view.motion = Some(motion),
        "tree_grid" => config.tree_grid.motion = Some(motion),
        "property_grid" => config.property_grid.motion = Some(motion),
        "file_explorer" => config.file_explorer.motion = Some(motion),
        "kanban" => config.kanban.motion = Some(motion),
        _ => {}
    }
}

#[allow(clippy::large_types_passed_by_value)] // value is stored by move into the matched config slot
pub(super) fn set_component_effect(
    config: &mut PlainUIConfig,
    name: &str,
    effect: crate::effects::EffectConfig,
) {
    match name {
        "badge" => config.badge.effect = Some(Box::new(effect)),
        "card" => config.card.effect = Some(Box::new(effect)),
        "checkbox" => config.checkbox.effect = Some(Box::new(effect)),
        "switch" => config.switch.effect = Some(Box::new(effect)),
        "slider" => config.slider.effect = Some(Box::new(effect)),
        "separator" => config.separator.effect = Some(Box::new(effect)),
        "progress" => config.progress.effect = Some(Box::new(effect)),
        "label" => config.label.effect = Some(Box::new(effect)),
        "avatar" => config.avatar.effect = Some(Box::new(effect)),
        "spinner" => config.spinner.effect = Some(Box::new(effect)),
        "skeleton" => config.skeleton.effect = Some(Box::new(effect)),
        "tabs" => config.tabs.effect = Some(Box::new(effect)),
        "select" => config.select.effect = Some(Box::new(effect)),
        "radio" => config.radio.effect = Some(Box::new(effect)),
        "input" => config.input.effect = Some(Box::new(effect)),
        "alert" => config.alert.effect = Some(Box::new(effect)),
        "banner" => config.banner.effect = Some(Box::new(effect)),
        "aspect_ratio" => config.aspect_ratio.effect = Some(Box::new(effect)),
        "avatar_group" => config.avatar_group.effect = Some(Box::new(effect)),
        "chip" => config.chip.effect = Some(Box::new(effect)),
        "empty_state" => config.empty_state.effect = Some(Box::new(effect)),
        "image" => config.image.effect = Some(Box::new(effect)),
        "kbd" => config.kbd.effect = Some(Box::new(effect)),
        "rating" => config.rating.effect = Some(Box::new(effect)),
        "timeline" => config.timeline.effect = Some(Box::new(effect)),
        "typography" => config.typography.effect = Some(Box::new(effect)),
        "carousel" => config.carousel.effect = Some(Box::new(effect)),
        "breadcrumb" => config.breadcrumb.effect = Some(Box::new(effect)),
        "pagination" => config.pagination.effect = Some(Box::new(effect)),
        "stepper" => config.stepper.effect = Some(Box::new(effect)),
        "navigation_menu" => config.navigation_menu.effect = Some(Box::new(effect)),
        "combobox" => config.combobox.effect = Some(Box::new(effect)),
        "multi_select" => config.multi_select.effect = Some(Box::new(effect)),
        "autocomplete" => config.autocomplete.effect = Some(Box::new(effect)),
        "data_grid" => config.data_grid.effect = Some(Box::new(effect)),
        "split_button" => config.split_button.effect = Some(Box::new(effect)),
        "button_group" => config.button_group.effect = Some(Box::new(effect)),
        "toggle_group" => config.toggle_group.effect = Some(Box::new(effect)),
        "segmented_control" => config.segmented_control.effect = Some(Box::new(effect)),
        "input_group" => config.input_group.effect = Some(Box::new(effect)),
        "otp_input" => config.otp_input.effect = Some(Box::new(effect)),
        "range_slider" => config.range_slider.effect = Some(Box::new(effect)),
        "calendar" => config.calendar.effect = Some(Box::new(effect)),
        "date_picker" => config.date_picker.effect = Some(Box::new(effect)),
        "time_picker" => config.time_picker.effect = Some(Box::new(effect)),
        "date_range_picker" => config.date_range_picker.effect = Some(Box::new(effect)),
        "command_palette" => config.command_palette.effect = Some(Box::new(effect)),
        "list_view" => config.list_view.effect = Some(Box::new(effect)),
        "table" => config.table.effect = Some(Box::new(effect)),
        "data_table" => config.data_table.effect = Some(Box::new(effect)),
        "tree_view" => config.tree_view.effect = Some(Box::new(effect)),
        "tree_grid" => config.tree_grid.effect = Some(Box::new(effect)),
        "property_grid" => config.property_grid.effect = Some(Box::new(effect)),
        "file_explorer" => config.file_explorer.effect = Some(Box::new(effect)),
        "kanban" => config.kanban.effect = Some(Box::new(effect)),
        _ => {}
    }
}

pub(super) fn set_component_accessible_label(
    config: &mut PlainUIConfig,
    name: &str,
    label: &'static str,
) {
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
        "alert" => &mut config.alert.accessibility.label,
        "banner" => &mut config.banner.accessibility.label,
        "aspect_ratio" => &mut config.aspect_ratio.accessibility.label,
        "avatar_group" => &mut config.avatar_group.accessibility.label,
        "chip" => &mut config.chip.accessibility.label,
        "empty_state" => &mut config.empty_state.accessibility.label,
        "image" => &mut config.image.accessibility.label,
        "kbd" => &mut config.kbd.accessibility.label,
        "rating" => &mut config.rating.accessibility.label,
        "timeline" => &mut config.timeline.accessibility.label,
        "typography" => &mut config.typography.accessibility.label,
        "carousel" => &mut config.carousel.accessibility.label,
        "breadcrumb" => &mut config.breadcrumb.accessibility.label,
        "pagination" => &mut config.pagination.accessibility.label,
        "stepper" => &mut config.stepper.accessibility.label,
        "navigation_menu" => &mut config.navigation_menu.accessibility.label,
        "sidebar" => &mut config.sidebar.accessibility.label,
        "toolbar" => &mut config.toolbar.accessibility.label,
        "status_bar" => &mut config.status_bar.accessibility.label,
        "title_bar" => &mut config.title_bar.accessibility.label,
        "split_panel" => &mut config.split_panel.accessibility.label,
        "multi_split_panel" => &mut config.multi_split_panel.accessibility.label,
        "resizable_panel" => &mut config.resizable_panel.accessibility.label,
        "dockable_panel" => &mut config.dockable_panel.accessibility.label,
        "toggle_group" => &mut config.toggle_group.accessibility.label,
        "segmented_control" => &mut config.segmented_control.accessibility.label,
        "input_group" => &mut config.input_group.accessibility.label,
        "otp_input" => &mut config.otp_input.accessibility.label,
        "range_slider" => &mut config.range_slider.accessibility.label,
        "calendar" => &mut config.calendar.accessibility.label,
        "date_picker" => &mut config.date_picker.accessibility.label,
        "time_picker" => &mut config.time_picker.accessibility.label,
        "date_range_picker" => &mut config.date_range_picker.accessibility.label,
        "command_palette" => &mut config.command_palette.accessibility.label,
        "list_view" => &mut config.list_view.accessibility.label,
        "table" => &mut config.table.accessibility.label,
        "data_table" => &mut config.data_table.accessibility.label,
        "tree_view" => &mut config.tree_view.accessibility.label,
        "tree_grid" => &mut config.tree_grid.accessibility.label,
        "property_grid" => &mut config.property_grid.accessibility.label,
        "file_explorer" => &mut config.file_explorer.accessibility.label,
        "kanban" => &mut config.kanban.accessibility.label,
        "data_grid" => &mut config.data_grid.accessibility.label,
        "split_button" => &mut config.split_button.accessibility.label,
        "button_group" => &mut config.button_group.accessibility.label,
        "selectable_text" => &mut config.selectable_text.accessibility.label,
        "combobox" => &mut config.combobox.accessibility.label,
        "multi_select" => &mut config.multi_select.accessibility.label,
        "autocomplete" => &mut config.autocomplete.accessibility.label,
        _ => return,
    };
    *slot = Some(label);
}

pub(super) fn set_component_accessible_description(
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
        "alert" => &mut config.alert.accessibility.description,
        "banner" => &mut config.banner.accessibility.description,
        "aspect_ratio" => &mut config.aspect_ratio.accessibility.description,
        "avatar_group" => &mut config.avatar_group.accessibility.description,
        "chip" => &mut config.chip.accessibility.description,
        "empty_state" => &mut config.empty_state.accessibility.description,
        "image" => &mut config.image.accessibility.description,
        "kbd" => &mut config.kbd.accessibility.description,
        "rating" => &mut config.rating.accessibility.description,
        "timeline" => &mut config.timeline.accessibility.description,
        "typography" => &mut config.typography.accessibility.description,
        "carousel" => &mut config.carousel.accessibility.description,
        "breadcrumb" => &mut config.breadcrumb.accessibility.description,
        "pagination" => &mut config.pagination.accessibility.description,
        "stepper" => &mut config.stepper.accessibility.description,
        "navigation_menu" => &mut config.navigation_menu.accessibility.description,
        "sidebar" => &mut config.sidebar.accessibility.description,
        "toolbar" => &mut config.toolbar.accessibility.description,
        "status_bar" => &mut config.status_bar.accessibility.description,
        "title_bar" => &mut config.title_bar.accessibility.description,
        "split_panel" => &mut config.split_panel.accessibility.description,
        "multi_split_panel" => &mut config.multi_split_panel.accessibility.description,
        "resizable_panel" => &mut config.resizable_panel.accessibility.description,
        "dockable_panel" => &mut config.dockable_panel.accessibility.description,
        "toggle_group" => &mut config.toggle_group.accessibility.description,
        "segmented_control" => &mut config.segmented_control.accessibility.description,
        "input_group" => &mut config.input_group.accessibility.description,
        "otp_input" => &mut config.otp_input.accessibility.description,
        "range_slider" => &mut config.range_slider.accessibility.description,
        "calendar" => &mut config.calendar.accessibility.description,
        "date_picker" => &mut config.date_picker.accessibility.description,
        "time_picker" => &mut config.time_picker.accessibility.description,
        "date_range_picker" => &mut config.date_range_picker.accessibility.description,
        "command_palette" => &mut config.command_palette.accessibility.description,
        "list_view" => &mut config.list_view.accessibility.description,
        "table" => &mut config.table.accessibility.description,
        "data_table" => &mut config.data_table.accessibility.description,
        "tree_view" => &mut config.tree_view.accessibility.description,
        "tree_grid" => &mut config.tree_grid.accessibility.description,
        "property_grid" => &mut config.property_grid.accessibility.description,
        "file_explorer" => &mut config.file_explorer.accessibility.description,
        "kanban" => &mut config.kanban.accessibility.description,
        "data_grid" => &mut config.data_grid.accessibility.description,
        "split_button" => &mut config.split_button.accessibility.description,
        "button_group" => &mut config.button_group.accessibility.description,
        "selectable_text" => &mut config.selectable_text.accessibility.description,
        "combobox" => &mut config.combobox.accessibility.description,
        "multi_select" => &mut config.multi_select.accessibility.description,
        "autocomplete" => &mut config.autocomplete.accessibility.description,
        _ => return,
    };
    *slot = Some(description);
}

pub(super) fn parse_icon_reference(raw: &str, key: &str) -> Result<crate::icons::IconSource> {
    crate::icons::parse_icon_reference(raw).map_err(|error| validation(format!("{key}: {error}")))
}

pub(super) fn parse_overlay_placement(
    raw: &str,
    path: &str,
) -> Result<crate::overlay::OverlayPlacement> {
    crate::overlay::OverlayPlacement::from_name(raw)
        .ok_or_else(|| validation(format!("{path}: unknown placement {raw:?}")))
}

pub(super) fn parse_track_parts(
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

pub(super) fn parse_track_sizes(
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

pub(super) fn parse_inner_effect(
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

#[allow(clippy::cast_possible_truncation)] // TOML numbers are narrowed to the f32 px/value domain by design
pub(super) fn signed_num(value: &TomlValue, path: &str) -> Result<f32> {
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
pub(super) fn peer_state_from_name(name: &str) -> Option<crate::responsive::PeerState> {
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
#[allow(clippy::too_many_lines)] // condition-key dispatch plus payload assembly in one table walk
pub(super) fn style_conditions_from(
    values: &mut HashMap<String, TomlValue>,
    preset_name: &str,
) -> Result<Vec<(crate::responsive::ScopeCondition, Style)>> {
    #[allow(clippy::too_many_lines, clippy::expect_used)] // recursive condition resolution; expect guarded by the non-empty check above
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
                        id: intern_str(&id),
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
                    ScopeCondition::NthChild(usize::try_from(n).unwrap_or(usize::MAX)) // n >= 1 checked above
                }
                "nth_child_anb" | "nth-child-anb" => {
                    let get_int =
                        |values: &mut HashMap<String, TomlValue>, key: &str| -> Result<i32> {
                            match take(values, &format!("{base}.{key}")) {
                                Some(v) => v
                                    .as_integer()
                                    .map(|n| {
                                        i32::try_from(n).unwrap_or(if n < 0 {
                                            i32::MIN
                                        } else {
                                            i32::MAX
                                        })
                                    })
                                    .ok_or_else(|| {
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

pub(super) fn preset_from(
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
pub(super) fn variant_style_from(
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
