//! presets_overlay (split from `mod.rs`; see the parent module docs).

use super::merge::*;
use super::types::*;

impl PlainUIConfig {
    /// Register/replace a named popover preset.
    #[must_use]
    pub fn popover_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::overlays::PopoverConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.popovers, name.into(), config);
        self
    }

    /// Look up a named popover preset.
    #[must_use]
    pub fn popover_named(&self, name: &str) -> Option<crate::components::overlays::PopoverConfig> {
        self.popovers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// The `[components.popover] preset` name, if set.
    #[must_use]
    pub fn popover_preset_name(&self) -> Option<&str> {
        self.popover_preset.as_deref()
    }

    /// Register/replace a named dialog preset.
    #[must_use]
    pub fn dialog_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::overlays::DialogConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.dialogs, name.into(), config);
        self
    }

    /// Look up a named dialog preset.
    #[must_use]
    pub fn dialog_named(&self, name: &str) -> Option<crate::components::overlays::DialogConfig> {
        self.dialogs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// The `[components.dialog] preset` name, if set.
    #[must_use]
    pub fn dialog_preset_name(&self) -> Option<&str> {
        self.dialog_preset.as_deref()
    }

    /// Register/replace a named drawer preset.
    #[must_use]
    pub fn drawer_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::overlays::DrawerConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.drawers, name.into(), config);
        self
    }

    /// Look up a named drawer preset.
    #[must_use]
    pub fn drawer_named(&self, name: &str) -> Option<crate::components::overlays::DrawerConfig> {
        self.drawers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// The `[components.drawer] preset` name, if set.
    #[must_use]
    pub fn drawer_preset_name(&self) -> Option<&str> {
        self.drawer_preset.as_deref()
    }

    /// Register/replace a named hover-card preset.
    #[must_use]
    pub fn hover_card_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::overlays::HoverCardConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.hover_cards, name.into(), config);
        self
    }

    /// Look up a named hover-card preset.
    #[must_use]
    pub fn hover_card_named(
        &self,
        name: &str,
    ) -> Option<crate::components::overlays::HoverCardConfig> {
        self.hover_cards
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// The `[components.hover_card] preset` name, if set.
    #[must_use]
    pub fn hover_card_preset_name(&self) -> Option<&str> {
        self.hover_card_preset.as_deref()
    }

    /// Register/replace a named menu preset.
    #[must_use]
    pub fn menu_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::menus::MenuConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.menus, name.into(), config);
        self
    }

    /// Look up a named menu preset.
    #[must_use]
    pub fn menu_named(&self, name: &str) -> Option<crate::components::menus::MenuConfig> {
        self.menus
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// The `[components.dropdown_menu] preset` name, if set.
    #[must_use]
    pub fn menu_preset_name(&self) -> Option<&str> {
        self.menu_preset.as_deref()
    }

    /// Register/replace a named select preset.
    #[must_use]
    pub fn select_preset(
        mut self,
        name: impl Into<String>,
        config: crate::components::select::SelectConfig,
    ) -> PlainUIConfig {
        upsert(&mut self.selects, name.into(), config);
        self
    }

    /// Popover defaults (merged over built-ins at construction).
    #[must_use]
    pub fn popover_defaults(
        mut self,
        config: crate::components::overlays::PopoverConfig,
    ) -> PlainUIConfig {
        *self.popover = std::mem::take(&mut *self.popover).merged(config);
        self
    }

    /// Dialog defaults (merged over built-ins at construction).
    #[must_use]
    pub fn dialog_defaults(
        mut self,
        config: crate::components::overlays::DialogConfig,
    ) -> PlainUIConfig {
        *self.dialog = std::mem::take(&mut *self.dialog).merged(config);
        self
    }

    /// Drawer defaults (merged over built-ins at construction).
    #[must_use]
    pub fn drawer_defaults(
        mut self,
        config: crate::components::overlays::DrawerConfig,
    ) -> PlainUIConfig {
        *self.drawer = std::mem::take(&mut *self.drawer).merged(config);
        self
    }

    /// Dropdown-menu defaults (merged over built-ins at construction).
    #[must_use]
    pub fn menu_defaults(mut self, config: crate::components::menus::MenuConfig) -> PlainUIConfig {
        *self.menu = std::mem::take(&mut *self.menu).merged(config);
        self
    }

    /// Hover-card defaults (merged over built-ins at construction).
    #[must_use]
    pub fn hover_card_defaults(
        mut self,
        config: crate::components::overlays::HoverCardConfig,
    ) -> PlainUIConfig {
        *self.hover_card = std::mem::take(&mut *self.hover_card).merged(config);
        self
    }

    /// Global default icon pack for `Icon::semantic(..)` icons.
    #[must_use]
    pub fn icons(mut self, pack: crate::icons::IconPack) -> PlainUIConfig {
        self.icon_pack = Some(pack);
        self
    }

    /// Semantic icon override (wins over the pack mapping).
    #[must_use]
    pub fn icon_semantic(
        mut self,
        role: crate::icons::SemanticIcon,
        source: impl Into<crate::icons::IconSource>,
    ) -> PlainUIConfig {
        let source = source.into();
        match self.icon_semantic.iter_mut().find(|(r, _)| *r == role) {
            Some(existing) => existing.1 = source,
            None => self.icon_semantic.push((role, source)),
        }
        self
    }

    /// Default size/stroke applied to semantic icons that don't
    /// set their own.
    #[must_use]
    pub fn icon_defaults(mut self, size: Option<f32>, stroke: Option<f32>) -> PlainUIConfig {
        self.icon_default_size = size;
        self.icon_default_stroke = stroke;
        self
    }

    /// Look up a named select preset.
    #[must_use]
    pub fn select_named(&self, name: &str) -> Option<crate::components::select::SelectConfig> {
        self.selects
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }

    /// The `[components.select] preset` name, if set.
    #[must_use]
    pub fn select_preset_name(&self) -> Option<&str> {
        self.select_preset.as_deref()
    }
}
