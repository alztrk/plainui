//! merge (split from `mod.rs`; see the parent module docs).

use super::types::*;

impl PlainUIConfig {
    /// Merge programmatic overrides over this config, field by field:
    /// set scalar fields in `overrides` win; vec entries replace by
    /// key or append.
    #[must_use]
    #[allow(clippy::too_many_lines)] // field-by-field merge in one pass
    pub fn merge_overrides(mut self, overrides: PlainUIConfig) -> PlainUIConfig {
        if overrides.theme_default.is_some() {
            self.theme_default = overrides.theme_default;
        }
        if overrides.high_contrast_policy.is_some() {
            self.high_contrast_policy = overrides.high_contrast_policy;
        }
        merge_vec(&mut self.light_colors, overrides.light_colors);
        merge_vec(&mut self.dark_colors, overrides.dark_colors);
        merge_vec(&mut self.radius_overrides, overrides.radius_overrides);
        merge_vec(&mut self.border_overrides, overrides.border_overrides);
        merge_vec(&mut self.styles, overrides.styles);
        merge_vec(&mut self.behavior_presets, overrides.behavior_presets);
        merge_vec(&mut self.samplers, overrides.samplers);
        merge_vec(&mut self.materials, overrides.materials);
        merge_vec(&mut self.button_structures, overrides.button_structures);
        merge_vec(&mut self.button_behaviors, overrides.button_behaviors);
        merge_vec(&mut self.tooltips, overrides.tooltips);
        merge_vec(&mut self.themes, overrides.themes);
        merge_vec(&mut self.button_variants, overrides.button_variants);
        merge_vec(&mut self.breakpoints, overrides.breakpoints);
        merge_vec(&mut self.layouts, overrides.layouts);
        for (component, name, style) in overrides.component_variants {
            if let Some(existing) = self
                .component_variants
                .iter_mut()
                .find(|(c, n, _)| *c == component && *n == name)
            {
                existing.2 = style;
            } else {
                self.component_variants.push((component, name, style));
            }
        }
        merge_vec(&mut self.grids, overrides.grids);
        merge_vec(&mut self.popovers, overrides.popovers);
        merge_vec(&mut self.dialogs, overrides.dialogs);
        merge_vec(&mut self.drawers, overrides.drawers);
        merge_vec(&mut self.hover_cards, overrides.hover_cards);
        if overrides.popover_preset.is_some() {
            self.popover_preset = overrides.popover_preset;
        }
        if overrides.dialog_preset.is_some() {
            self.dialog_preset = overrides.dialog_preset;
        }
        if overrides.drawer_preset.is_some() {
            self.drawer_preset = overrides.drawer_preset;
        }
        if overrides.hover_card_preset.is_some() {
            self.hover_card_preset = overrides.hover_card_preset;
        }
        merge_vec(&mut self.menus, overrides.menus);
        if overrides.menu_preset.is_some() {
            self.menu_preset = overrides.menu_preset;
        }
        merge_vec(&mut self.selects, overrides.selects);
        if overrides.select_preset.is_some() {
            self.select_preset = overrides.select_preset;
        }
        if *overrides.popover != crate::components::overlays::PopoverConfig::new() {
            *self.popover = std::mem::take(&mut *self.popover).merged(*overrides.popover);
        }
        if *overrides.dialog != crate::components::overlays::DialogConfig::new() {
            *self.dialog = std::mem::take(&mut *self.dialog).merged(*overrides.dialog);
        }
        if *overrides.drawer != crate::components::overlays::DrawerConfig::new() {
            *self.drawer = std::mem::take(&mut *self.drawer).merged(*overrides.drawer);
        }
        if *overrides.menu != crate::components::menus::MenuConfig::new() {
            *self.menu = std::mem::take(&mut *self.menu).merged(*overrides.menu);
        }
        if *overrides.hover_card != crate::components::overlays::HoverCardConfig::new() {
            *self.hover_card = std::mem::take(&mut *self.hover_card).merged(*overrides.hover_card);
        }
        if overrides.icon_pack.is_some() {
            self.icon_pack = overrides.icon_pack;
        }
        for (role, source) in overrides.icon_semantic {
            match self.icon_semantic.iter_mut().find(|(r, _)| *r == role) {
                Some(existing) => existing.1 = source,
                None => self.icon_semantic.push((role, source)),
            }
        }
        if overrides.icon_default_size.is_some() {
            self.icon_default_size = overrides.icon_default_size;
        }
        if overrides.icon_default_stroke.is_some() {
            self.icon_default_stroke = overrides.icon_default_stroke;
        }
        if overrides.motion != crate::motion::MotionConfig::default() {
            self.motion = overrides.motion;
        }
        merge_vec(&mut self.easings, overrides.easings);
        merge_vec(&mut self.transitions, overrides.transitions);
        merge_vec(&mut self.springs, overrides.springs);
        merge_vec(&mut self.animations, overrides.animations);
        merge_vec(&mut self.staggers, overrides.staggers);
        merge_vec(&mut self.gradients, overrides.gradients);
        merge_vec(&mut self.effects, overrides.effects);
        merge_vec(&mut self.transforms, overrides.transforms);
        merge_vec(&mut self.filters, overrides.filters);
        merge_vec(&mut self.advanced_gradients, overrides.advanced_gradients);
        merge_vec(&mut self.glasses, overrides.glasses);
        merge_vec(&mut self.glass_materials, overrides.glass_materials);
        merge_vec(&mut self.commands, overrides.commands);
        if overrides.rendering != crate::rendering::RenderingConfig::default() {
            self.rendering = overrides.rendering;
        }
        if overrides.accessibility != crate::accessibility::AccessibilityConfig::new() {
            self.accessibility = overrides.accessibility;
        }
        if overrides.focus != crate::focus::FocusConfig::new() {
            self.focus = overrides.focus;
        }
        if overrides.notifications != crate::components::toast::NotificationDefaults::default() {
            self.notifications = overrides.notifications;
        }
        if overrides.overlay_defaults != crate::overlay::OverlayDefaults::default() {
            self.overlay_defaults = overrides.overlay_defaults;
        }
        if overrides.spacing_unit.is_some() {
            self.spacing_unit = overrides.spacing_unit;
        }
        if overrides.font_family.is_some() {
            self.font_family = overrides.font_family;
        }
        if overrides.font_size_base.is_some() {
            self.font_size_base = overrides.font_size_base;
        }
        if overrides.line_height_multiplier.is_some() {
            self.line_height_multiplier = overrides.line_height_multiplier;
        }
        if overrides.font_weight_default.is_some() {
            self.font_weight_default = overrides.font_weight_default;
        }
        if overrides.shadow_opacity.is_some() {
            self.shadow_opacity = overrides.shadow_opacity;
        }
        let tooltip = &overrides.tooltip;
        if tooltip.placement.is_some() {
            self.tooltip.placement = tooltip.placement;
        }
        if tooltip.gap.is_some() {
            self.tooltip.gap = tooltip.gap;
        }
        if tooltip.padding.is_some() {
            self.tooltip.padding = tooltip.padding;
        }
        if tooltip.hover_delay_ms.is_some() {
            self.tooltip.hover_delay_ms = tooltip.hover_delay_ms;
        }
        if tooltip.hide_delay_ms.is_some() {
            self.tooltip.hide_delay_ms = tooltip.hide_delay_ms;
        }
        if tooltip.auto_flip.is_some() {
            self.tooltip.auto_flip = tooltip.auto_flip;
        }
        if tooltip.auto_shift.is_some() {
            self.tooltip.auto_shift = tooltip.auto_shift;
        }
        let scrollbar = &overrides.scrollbar;
        if scrollbar.width.is_some() {
            self.scrollbar.width = scrollbar.width;
        }
        if scrollbar.style.is_some() {
            self.scrollbar.style = scrollbar.style;
        }
        if scrollbar.visibility.is_some() {
            self.scrollbar.visibility = scrollbar.visibility;
        }
        if scrollbar.snap_interval.is_some() {
            self.scrollbar.snap_interval = scrollbar.snap_interval;
        }
        if scrollbar.snap_align.is_some() {
            self.scrollbar.snap_align = scrollbar.snap_align;
        }
        if scrollbar.smooth_scroll.is_some() {
            self.scrollbar.smooth_scroll = scrollbar.smooth_scroll;
        }
        if scrollbar.scroll_duration_ms.is_some() {
            self.scrollbar.scroll_duration_ms = scrollbar.scroll_duration_ms;
        }
        if scrollbar.scroll_padding_top.is_some() {
            self.scrollbar.scroll_padding_top = scrollbar.scroll_padding_top;
        }
        if scrollbar.scroll_padding_right.is_some() {
            self.scrollbar.scroll_padding_right = scrollbar.scroll_padding_right;
        }
        if scrollbar.scroll_padding_bottom.is_some() {
            self.scrollbar.scroll_padding_bottom = scrollbar.scroll_padding_bottom;
        }
        if scrollbar.scroll_padding_left.is_some() {
            self.scrollbar.scroll_padding_left = scrollbar.scroll_padding_left;
        }
        if scrollbar.overscroll_x.is_some() {
            self.scrollbar.overscroll_x = scrollbar.overscroll_x;
        }
        if scrollbar.overscroll_y.is_some() {
            self.scrollbar.overscroll_y = scrollbar.overscroll_y;
        }
        let button = &overrides.button;
        if button.variant.is_some() {
            self.button.variant.clone_from(&button.variant);
        }
        if button.size.is_some() {
            self.button.size.clone_from(&button.size);
        }
        if button.radius.is_some() {
            self.button.radius = button.radius;
        }
        if button.motion.is_some() {
            self.button.motion.clone_from(&button.motion);
        }
        if button.effect.is_some() {
            self.button.effect.clone_from(&button.effect);
        }
        merge_vec(&mut self.typographies, overrides.typographies);
        merge_vec(&mut self.shadows, overrides.shadows);
        merge_vec(&mut self.palettes, overrides.palettes);
        merge_vec(&mut self.container_queries, overrides.container_queries);
        merge_vec(&mut self.icons, overrides.icons);
        merge_vec(
            &mut self.responsive_conditions,
            overrides.responsive_conditions,
        );
        merge_vec(&mut self.badge_variants, overrides.badge_variants);
        merge_vec(&mut self.shaders, overrides.shaders);
        merge_vec(&mut self.tabs_variants, overrides.tabs_variants);
        *self.badge = merge_component_config(std::mem::take(&mut *self.badge), *overrides.badge);
        *self.card = merge_component_config(std::mem::take(&mut *self.card), *overrides.card);
        *self.checkbox =
            merge_component_config(std::mem::take(&mut *self.checkbox), *overrides.checkbox);
        *self.switch = merge_component_config(std::mem::take(&mut *self.switch), *overrides.switch);
        *self.slider = merge_component_config(std::mem::take(&mut *self.slider), *overrides.slider);
        *self.separator =
            merge_component_config(std::mem::take(&mut *self.separator), *overrides.separator);
        *self.progress =
            merge_component_config(std::mem::take(&mut *self.progress), *overrides.progress);
        *self.label = merge_component_config(std::mem::take(&mut *self.label), *overrides.label);
        *self.avatar = merge_component_config(std::mem::take(&mut *self.avatar), *overrides.avatar);
        *self.spinner =
            merge_component_config(std::mem::take(&mut *self.spinner), *overrides.spinner);
        *self.skeleton =
            merge_component_config(std::mem::take(&mut *self.skeleton), *overrides.skeleton);
        *self.tabs = merge_component_config(std::mem::take(&mut *self.tabs), *overrides.tabs);
        *self.select = merge_component_config(std::mem::take(&mut *self.select), *overrides.select);
        *self.radio = merge_component_config(std::mem::take(&mut *self.radio), *overrides.radio);
        *self.input = merge_component_config(std::mem::take(&mut *self.input), *overrides.input);
        *self.collapsible = merge_component_config(
            std::mem::take(&mut *self.collapsible),
            *overrides.collapsible,
        );
        *self.accordion =
            merge_component_config(std::mem::take(&mut *self.accordion), *overrides.accordion);
        *self.listbox =
            merge_component_config(std::mem::take(&mut *self.listbox), *overrides.listbox);
        *self.number_input = merge_component_config(
            std::mem::take(&mut *self.number_input),
            *overrides.number_input,
        );
        *self.alert = merge_component_config(std::mem::take(&mut *self.alert), *overrides.alert);
        *self.banner = merge_component_config(std::mem::take(&mut *self.banner), *overrides.banner);
        *self.aspect_ratio = merge_component_config(
            std::mem::take(&mut *self.aspect_ratio),
            *overrides.aspect_ratio,
        );
        *self.avatar_group = merge_component_config(
            std::mem::take(&mut *self.avatar_group),
            *overrides.avatar_group,
        );
        *self.chip = merge_component_config(std::mem::take(&mut *self.chip), *overrides.chip);
        *self.empty_state = merge_component_config(
            std::mem::take(&mut *self.empty_state),
            *overrides.empty_state,
        );
        *self.image = merge_component_config(std::mem::take(&mut *self.image), *overrides.image);
        *self.kbd = merge_component_config(std::mem::take(&mut *self.kbd), *overrides.kbd);
        *self.rating = merge_component_config(std::mem::take(&mut *self.rating), *overrides.rating);
        *self.timeline =
            merge_component_config(std::mem::take(&mut *self.timeline), *overrides.timeline);
        *self.typography =
            merge_component_config(std::mem::take(&mut *self.typography), *overrides.typography);
        *self.carousel =
            merge_component_config(std::mem::take(&mut *self.carousel), *overrides.carousel);
        *self.breadcrumb =
            merge_component_config(std::mem::take(&mut *self.breadcrumb), *overrides.breadcrumb);
        *self.pagination =
            merge_component_config(std::mem::take(&mut *self.pagination), *overrides.pagination);
        *self.stepper =
            merge_component_config(std::mem::take(&mut *self.stepper), *overrides.stepper);
        *self.navigation_menu = merge_component_config(
            std::mem::take(&mut *self.navigation_menu),
            *overrides.navigation_menu,
        );
        *self.password_input = merge_component_config(
            std::mem::take(&mut *self.password_input),
            *overrides.password_input,
        );
        *self.masked_input = merge_component_config(
            std::mem::take(&mut *self.masked_input),
            *overrides.masked_input,
        );
        *self.sidebar =
            merge_component_config(std::mem::take(&mut *self.sidebar), *overrides.sidebar);
        *self.toolbar =
            merge_component_config(std::mem::take(&mut *self.toolbar), *overrides.toolbar);
        *self.status_bar =
            merge_component_config(std::mem::take(&mut *self.status_bar), *overrides.status_bar);
        *self.title_bar =
            merge_component_config(std::mem::take(&mut *self.title_bar), *overrides.title_bar);
        *self.split_panel = merge_component_config(
            std::mem::take(&mut *self.split_panel),
            *overrides.split_panel,
        );
        *self.multi_split_panel = merge_component_config(
            std::mem::take(&mut *self.multi_split_panel),
            *overrides.multi_split_panel,
        );
        *self.resizable_panel = merge_component_config(
            std::mem::take(&mut *self.resizable_panel),
            *overrides.resizable_panel,
        );
        *self.dockable_panel = merge_component_config(
            std::mem::take(&mut *self.dockable_panel),
            *overrides.dockable_panel,
        );
        *self.sheet = merge_component_config(std::mem::take(&mut *self.sheet), *overrides.sheet);
        *self.combobox =
            merge_component_config(std::mem::take(&mut *self.combobox), *overrides.combobox);
        *self.multi_select = merge_component_config(
            std::mem::take(&mut *self.multi_select),
            *overrides.multi_select,
        );
        *self.autocomplete = merge_component_config(
            std::mem::take(&mut *self.autocomplete),
            *overrides.autocomplete,
        );
        *self.toggle_group = merge_component_config(
            std::mem::take(&mut *self.toggle_group),
            *overrides.toggle_group,
        );
        *self.segmented_control = merge_component_config(
            std::mem::take(&mut *self.segmented_control),
            *overrides.segmented_control,
        );
        *self.input_group = merge_component_config(
            std::mem::take(&mut *self.input_group),
            *overrides.input_group,
        );
        *self.otp_input =
            merge_component_config(std::mem::take(&mut *self.otp_input), *overrides.otp_input);
        *self.range_slider = merge_component_config(
            std::mem::take(&mut *self.range_slider),
            *overrides.range_slider,
        );
        *self.calendar =
            merge_component_config(std::mem::take(&mut *self.calendar), *overrides.calendar);
        *self.date_picker = merge_component_config(
            std::mem::take(&mut *self.date_picker),
            *overrides.date_picker,
        );
        *self.time_picker = merge_component_config(
            std::mem::take(&mut *self.time_picker),
            *overrides.time_picker,
        );
        *self.date_range_picker = merge_component_config(
            std::mem::take(&mut *self.date_range_picker),
            *overrides.date_range_picker,
        );
        *self.command_palette = merge_component_config(
            std::mem::take(&mut *self.command_palette),
            *overrides.command_palette,
        );
        *self.list_view =
            merge_component_config(std::mem::take(&mut *self.list_view), *overrides.list_view);
        *self.table = merge_component_config(std::mem::take(&mut *self.table), *overrides.table);
        *self.data_table =
            merge_component_config(std::mem::take(&mut *self.data_table), *overrides.data_table);
        *self.tree_view =
            merge_component_config(std::mem::take(&mut *self.tree_view), *overrides.tree_view);
        *self.tree_grid =
            merge_component_config(std::mem::take(&mut *self.tree_grid), *overrides.tree_grid);
        *self.property_grid = merge_component_config(
            std::mem::take(&mut *self.property_grid),
            *overrides.property_grid,
        );
        *self.file_explorer = merge_component_config(
            std::mem::take(&mut *self.file_explorer),
            *overrides.file_explorer,
        );
        *self.kanban = merge_component_config(std::mem::take(&mut *self.kanban), *overrides.kanban);
        *self.data_grid =
            merge_component_config(std::mem::take(&mut *self.data_grid), *overrides.data_grid);
        *self.split_button = merge_component_config(
            std::mem::take(&mut *self.split_button),
            *overrides.split_button,
        );
        *self.button_group = merge_component_config(
            std::mem::take(&mut *self.button_group),
            *overrides.button_group,
        );
        *self.selectable_text = merge_component_config(
            std::mem::take(&mut *self.selectable_text),
            *overrides.selectable_text,
        );
        self
    }
}

pub(super) fn upsert<K: PartialEq, V>(vec: &mut Vec<(K, V)>, key: K, value: V) {
    if let Some(existing) = vec.iter_mut().find(|(k, _)| *k == key) {
        existing.1 = value;
    } else {
        vec.push((key, value));
    }
}

/// Merge two component configs of the same type field-wise via
/// their `merge_overrides`-style per-type helper trait object shim:
/// implemented per config type below through macro-like explicit
/// functions generated by `merge_component_config_for!` invocations
/// in each component module is overkill — instead each config type
/// provides `merged(other)` used here.
pub(super) fn merge_component_config<C>(base: C, overrides: C) -> C
where
    C: ComponentConfigMerge,
{
    base.merged(overrides)
}

/// Field-wise merge contract for component config structs.
pub trait ComponentConfigMerge: Sized {
    /// Merge `other` over `self` (set fields in `other` win).
    #[must_use]
    fn merged(self, other: Self) -> Self;
}

// Application-shell configs have no `ComponentConfigMerge` impl in
// their own modules; implement the (crate-local) trait here so the
// central `PlainUIConfig` fields above can merge field-wise like
// every other component config.
impl ComponentConfigMerge for crate::components::sidebar::SidebarConfig {
    fn merged(self, other: Self) -> Self {
        Self {
            collapsed: other.collapsed.or(self.collapsed),
            width: other.width.or(self.width),
            collapsed_width: other.collapsed_width.or(self.collapsed_width),
            disabled: other.disabled.or(self.disabled),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
        }
    }
}

impl ComponentConfigMerge for crate::components::toolbar::ToolbarConfig {
    fn merged(self, other: Self) -> Self {
        Self {
            orientation: other.orientation.or(self.orientation),
            density: other.density.or(self.density),
            wrap: other.wrap.or(self.wrap),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
        }
    }
}

impl ComponentConfigMerge for crate::components::status_bar::StatusBarConfig {
    fn merged(self, other: Self) -> Self {
        Self {
            size: other.size.or(self.size),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
        }
    }
}

impl ComponentConfigMerge for crate::components::title_bar::TitleBarConfig {
    fn merged(self, other: Self) -> Self {
        Self {
            dense: other.dense.or(self.dense),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
        }
    }
}

impl ComponentConfigMerge for crate::components::split_panel::SplitPanelConfig {
    fn merged(self, other: Self) -> Self {
        Self {
            orientation: other.orientation.or(self.orientation),
            ratio: other.ratio.or(self.ratio),
            gap: other.gap.or(self.gap),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
        }
    }
}

impl ComponentConfigMerge for crate::components::multi_split_panel::MultiSplitPanelConfig {
    fn merged(self, other: Self) -> Self {
        Self {
            orientation: other.orientation.or(self.orientation),
            divider_size: other.divider_size.or(self.divider_size),
            keyboard_step: other.keyboard_step.or(self.keyboard_step),
            keyboard_coarse_step: other.keyboard_coarse_step.or(self.keyboard_coarse_step),
            density: other.density.or(self.density),
            motion_preference: other.motion_preference.or(self.motion_preference),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
        }
    }
}

impl ComponentConfigMerge for crate::components::resizable_panel::ResizablePanelConfig {
    fn merged(self, other: Self) -> Self {
        Self {
            orientation: other.orientation.or(self.orientation),
            ratio: other.ratio.or(self.ratio),
            min_ratio: other.min_ratio.or(self.min_ratio),
            max_ratio: other.max_ratio.or(self.max_ratio),
            divider_size: other.divider_size.or(self.divider_size),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
        }
    }
}

impl ComponentConfigMerge for crate::components::dockable_panel::DockablePanelConfig {
    fn merged(self, other: Self) -> Self {
        Self {
            dock: other.dock.or(self.dock),
            pinned: other.pinned.or(self.pinned),
            closable: other.closable.or(self.closable),
            pinnable: other.pinnable.or(self.pinnable),
            resizable_edge: other.resizable_edge.or(self.resizable_edge),
            floating: other.floating.or(self.floating),
            float_position: other.float_position.or(self.float_position),
            float_bounds: other.float_bounds.or(self.float_bounds),
            float_size: other.float_size.or(self.float_size),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
        }
    }
}

pub(super) fn merge_vec<K: PartialEq + Clone, V: Clone>(
    base: &mut Vec<(K, V)>,
    overrides: Vec<(K, V)>,
) {
    for (key, value) in overrides {
        upsert(base, key, value);
    }
}

/// Built-in breakpoint widths (logical px) when not overridden.
#[must_use]
pub fn default_breakpoint(name: &str) -> Option<f32> {
    Some(match name {
        "sm" => 640.0,
        "md" => 768.0,
        "lg" => 1024.0,
        "xl" => 1280.0,
        "2xl" => 1536.0,
        _ => return None,
    })
}
