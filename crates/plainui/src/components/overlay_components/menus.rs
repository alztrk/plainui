//! Dropdown menu and context menu on the shared overlay layer:
//! roving keyboard navigation, typeahead, checkbox/radio items,
//! and submenus — one implementation for both surfaces.

use super::overlay_layer::{
    AnchoredLayer, LayerActions, LayerContext, OpenChangeHandler, OverlayContentBuilder,
    TriggerMode,
};
use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::effects::EffectConfig;
use crate::icons::{Icon, IconKind};
use crate::interaction::{InteractionExt, InteractionHandlers};
use crate::motion::{AnimationConfig, AnimationTrigger};
use crate::overlay::{DismissConfig, DismissReason, OverlayConfig, OverlayKind, OverlayPlacement};
use crate::semantic::SemanticColor;
use crate::slots::Slot;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{IconSize, LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

/// Menu selection handler.
pub type MenuSelectHandler<V> = Rc<dyn Fn(V, &mut Window, &mut App)>;

/// Shared uncontrolled open state for
/// [`DropdownMenu::uncontrolled`] (and `ContextMenu`, which
/// shares this implementation). Passed to the layer as its
/// controlled value; layer-driven changes are written back
/// through the wrapped open-change handler, which then still
/// forwards to the user's `on_open_change` when set.
#[derive(Clone, Debug, Default)]
pub struct DropdownMenuHandle(pub Rc<Cell<bool>>);

impl DropdownMenuHandle {
    /// New handle with the given initial open state.
    #[must_use]
    pub fn new(open: bool) -> DropdownMenuHandle {
        DropdownMenuHandle(Rc::new(Cell::new(open)))
    }

    /// Current open state.
    #[must_use]
    pub fn get(&self) -> bool {
        self.0.get()
    }

    /// Current open state (alias of [`Self::get`]).
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.0.get()
    }

    /// Set open state.
    pub fn set(&self, open: bool) {
        self.0.set(open);
    }

    /// Set open state (alias of [`Self::set`]).
    pub fn set_open(&self, open: bool) {
        self.0.set(open);
    }

    /// Open.
    pub fn open(&self) {
        self.0.set(true);
    }

    /// Close.
    pub fn close(&self) {
        self.0.set(false);
    }

    /// Toggle; returns the new state.
    #[must_use]
    pub fn toggle(&self) -> bool {
        let next = !self.0.get();
        self.0.set(next);
        next
    }
}

/// Shared uncontrolled open state for `ContextMenu::uncontrolled`.
pub type ContextMenuHandle = DropdownMenuHandle;

/// Effective `(controlled, on_open_change)` for the layer (see
/// [`DropdownMenuHandle`]); without a handle this is the `::new`
/// behaviour unchanged.
fn menu_effective_controlled(
    handle: Option<&DropdownMenuHandle>,
    open: Option<bool>,
    handler: Option<&OpenChangeHandler>,
) -> (Option<bool>, Option<OpenChangeHandler>) {
    match handle {
        Some(handle) => {
            let handle = handle.clone();
            let user = handler.cloned();
            (
                Some(handle.get()),
                Some(Rc::new(move |next, reason, window, cx| {
                    handle.set(next);
                    if let Some(user) = &user {
                        user(next, reason, window, cx);
                    }
                })),
            )
        }
        None => (open, handler.cloned()),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MenuItemKind {
    Item,
    Separator,
    Header,
}

/// One menu entry (item, separator, or group header).
pub struct MenuItem<V> {
    value: Option<V>,
    label: gpui::SharedString,
    icon: Slot,
    description: Option<String>,
    shortcut: Option<String>,
    disabled: bool,
    destructive: bool,
    checked: Option<bool>,
    radio: Option<bool>,
    close_on_select: Option<bool>,
    submenu: Option<Box<DropdownMenu<V>>>,
    kind: MenuItemKind,
}

impl<V> MenuItem<V> {
    /// Selectable item with a value and label.
    #[must_use]
    pub fn new(value: V, label: impl Into<gpui::SharedString>) -> MenuItem<V> {
        MenuItem {
            value: Some(value),
            label: label.into(),
            icon: Slot::Empty,
            description: None,
            shortcut: None,
            disabled: false,
            destructive: false,
            checked: None,
            radio: None,
            close_on_select: None,
            submenu: None,
            kind: MenuItemKind::Item,
        }
    }

    /// Horizontal separator row.
    #[must_use]
    pub fn separator() -> MenuItem<V> {
        MenuItem {
            value: None,
            label: "".into(),
            icon: Slot::Empty,
            description: None,
            shortcut: None,
            disabled: true,
            destructive: false,
            checked: None,
            radio: None,
            close_on_select: None,
            submenu: None,
            kind: MenuItemKind::Separator,
        }
    }

    /// Non-interactive group header row.
    #[must_use]
    pub fn header(label: impl Into<gpui::SharedString>) -> MenuItem<V> {
        MenuItem {
            value: None,
            label: label.into(),
            icon: Slot::Empty,
            description: None,
            shortcut: None,
            disabled: true,
            destructive: false,
            checked: None,
            radio: None,
            close_on_select: None,
            submenu: None,
            kind: MenuItemKind::Header,
        }
    }

    /// Leading icon slot.
    #[must_use]
    pub fn icon(mut self, icon: impl IntoElement) -> MenuItem<V> {
        self.icon = Slot::element(icon);
        self
    }

    /// Secondary description line.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> MenuItem<V> {
        self.description = Some(description.into());
        self
    }

    /// Shortcut hint text (rendered, not bound — bind via your
    /// app's keymap; typeahead uses the label).
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> MenuItem<V> {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Disabled state (skipped by keyboard navigation).
    #[must_use]
    pub fn disabled(mut self, value: bool) -> MenuItem<V> {
        self.disabled = value;
        self
    }

    /// Destructive styling.
    #[must_use]
    pub fn destructive(mut self, value: bool) -> MenuItem<V> {
        self.destructive = value;
        self
    }

    /// Checkbox item state (`Some` renders a check column).
    #[must_use]
    pub fn checkbox(mut self, checked: bool) -> MenuItem<V> {
        self.checked = Some(checked);
        self
    }

    /// Radio item state (`Some` renders a dot column).
    #[must_use]
    pub fn radio(mut self, selected: bool) -> MenuItem<V> {
        self.radio = Some(selected);
        self
    }

    /// Whether selecting this item closes the menu (overrides config).
    #[must_use]
    pub fn close_on_select(mut self, value: bool) -> MenuItem<V> {
        self.close_on_select = Some(value);
        self
    }

    /// Submenu (opens on hover/Enter; anchored to this row).
    #[must_use]
    pub fn submenu(mut self, menu: DropdownMenu<V>) -> MenuItem<V> {
        self.submenu = Some(Box::new(menu));
        self
    }
}

/// Reusable dropdown-menu configuration (const-friendly).
#[derive(Clone, Debug, PartialEq)]
pub struct MenuConfig {
    /// Placement/collision configuration.
    pub overlay: OverlayConfig,
    /// Dismissal behaviour.
    pub dismiss: DismissConfig,
    /// Enter animation.
    pub motion: Option<AnimationConfig>,
    /// Surface effect stack.
    pub effect: Option<Box<EffectConfig>>,
    /// Typeahead search while open.
    pub typeahead: bool,
    /// Close after a selection (per-item override available).
    pub close_on_select: bool,
    /// Hover-intent delay before a submenu opens on row hover.
    pub submenu_open_delay: Duration,
    /// Hover-intent grace before an open submenu closes when the
    /// pointer leaves its row (cancelled by entering the submenu
    /// surface or the safe triangle toward it).
    pub submenu_close_delay: Duration,
    /// Requested writing direction (`Auto` = no mirroring).
    pub direction: crate::text_engine::ParagraphDirection,
}

impl Default for MenuConfig {
    fn default() -> MenuConfig {
        MenuConfig::new()
    }
}

impl MenuConfig {
    /// Defaults: bottom-start preferred, typeahead on, close on select.
    #[must_use]
    pub const fn new() -> MenuConfig {
        MenuConfig {
            overlay: OverlayConfig::new()
                .preferred(OverlayPlacement::BottomStart)
                .gap_px(8.0),
            dismiss: DismissConfig::new(),
            motion: None,
            effect: None,
            typeahead: true,
            close_on_select: true,
            submenu_open_delay: Duration::from_millis(150),
            submenu_close_delay: Duration::from_millis(300),
            direction: crate::text_engine::ParagraphDirection::Auto,
        }
    }

    /// Requested writing direction.
    #[must_use]
    pub const fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> MenuConfig {
        self.direction = direction;
        self
    }

    /// Preferred placement.
    #[must_use]
    pub const fn placement(mut self, placement: OverlayPlacement) -> MenuConfig {
        self.overlay = self.overlay.preferred(placement);
        self
    }

    /// Typeahead on/off.
    #[must_use]
    pub const fn typeahead(mut self, value: bool) -> MenuConfig {
        self.typeahead = value;
        self
    }

    /// Close on select.
    #[must_use]
    pub const fn close_on_select(mut self, value: bool) -> MenuConfig {
        self.close_on_select = value;
        self
    }

    /// Enter animation.
    #[must_use]
    pub const fn motion(mut self, motion: AnimationConfig) -> MenuConfig {
        self.motion = Some(motion);
        self
    }

    /// Surface effect stack.
    #[must_use]
    pub fn effect(mut self, effect: EffectConfig) -> MenuConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Dismissal behaviour.
    #[must_use]
    pub const fn dismiss(mut self, dismiss: DismissConfig) -> MenuConfig {
        self.dismiss = dismiss;
        self
    }

    /// Hover-intent delay before a submenu opens on hover.
    #[must_use]
    pub const fn submenu_open_delay(mut self, delay: Duration) -> MenuConfig {
        self.submenu_open_delay = delay;
        self
    }

    /// Hover-intent grace before an open submenu closes on leave.
    #[must_use]
    pub const fn submenu_close_delay(mut self, delay: Duration) -> MenuConfig {
        self.submenu_close_delay = delay;
        self
    }

    /// Merge `other` over `self`.
    #[must_use]
    pub fn merged(self, other: MenuConfig) -> MenuConfig {
        MenuConfig {
            overlay: other.overlay,
            dismiss: other.dismiss,
            motion: other.motion.or(self.motion),
            effect: other.effect.or(self.effect),
            typeahead: other.typeahead,
            close_on_select: other.close_on_select,
            submenu_open_delay: other.submenu_open_delay,
            submenu_close_delay: other.submenu_close_delay,
            direction: other.direction,
        }
    }
}

#[derive(Clone)]
struct KeyEntry<V> {
    label_lower: String,
    enabled: bool,
    has_submenu: bool,
    value: Option<V>,
}

fn enabled_indices<V>(entries: &[KeyEntry<V>]) -> Vec<usize> {
    entries
        .iter()
        .enumerate()
        .filter(|(_, entry)| entry.enabled)
        .map(|(index, _)| index)
        .collect()
}

fn effective_index<V>(entries: &[KeyEntry<V>], current: usize) -> usize {
    let enabled = enabled_indices(entries);
    if enabled.contains(&current) {
        return current;
    }
    enabled.first().copied().unwrap_or(current)
}

/// Dropdown menu: anchored trigger, roving keyboard navigation,
/// typeahead, checkbox/radio/submenu items.
pub struct DropdownMenu<V> {
    trigger: Slot,
    items: Vec<MenuItem<V>>,
    config: MenuConfig,
    on_select: Option<MenuSelectHandler<V>>,
    handle: Option<DropdownMenuHandle>,
    open: Option<bool>,
    on_open_change: Option<OpenChangeHandler>,
    identity: Option<ElementId>,
    trigger_mode: TriggerMode,
    trigger_focus: Option<FocusHandle>,
    theme: Option<Theme>,
    accessibility: AccessibilityInfo,
}

impl<V> DropdownMenu<V> {
    /// New empty dropdown menu.
    #[must_use]
    pub fn new() -> DropdownMenu<V> {
        let mut menu = DropdownMenu {
            trigger: Slot::Empty,
            items: Vec::new(),
            config: MenuConfig::new(),
            on_select: None,
            handle: None,
            open: None,
            on_open_change: None,
            identity: None,
            trigger_mode: TriggerMode::Click,
            trigger_focus: None,
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Menu),
        };
        menu.config = menu.config.merged((*crate::config::current().menu).clone());
        if let Some(preset) = crate::config::current().menu_preset_name()
            && let Some(config) = crate::config::current().menu_named(preset)
        {
            menu.config = menu.config.merged(config);
        }
        menu
    }

    /// Uncontrolled menu backed by a shared handle: the handle
    /// value wins over any `.open(..)` prop, layer-driven
    /// changes are written back to it, and `on_open_change`
    /// (when set) still fires.
    #[must_use]
    pub fn uncontrolled(handle: DropdownMenuHandle) -> DropdownMenu<V> {
        DropdownMenu {
            handle: Some(handle),
            ..DropdownMenu::new()
        }
    }

    /// Requested writing direction (mirrors anchored
    /// `Start`/`End` placements under RTL; `Auto` = unchanged).
    #[must_use]
    pub const fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> DropdownMenu<V> {
        self.config.direction = direction;
        self
    }

    /// Trigger element.
    #[must_use]
    pub fn trigger(mut self, trigger: impl IntoElement) -> DropdownMenu<V> {
        self.trigger = Slot::element(trigger);
        self
    }

    /// Append an item.
    #[must_use]
    pub fn item(mut self, item: MenuItem<V>) -> DropdownMenu<V> {
        self.items.push(item);
        self
    }

    /// Replace all items.
    #[must_use]
    pub fn items(mut self, items: Vec<MenuItem<V>>) -> DropdownMenu<V> {
        self.items = items;
        self
    }

    /// Selection handler (receives the item value).
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(V, &mut Window, &mut App) + 'static,
    ) -> DropdownMenu<V> {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Reusable configuration. Constructors auto-apply the
    /// global/scoped component config, then the named preset (when
    /// one is configured), first; an explicit `.config(..)` here
    /// overrides both.
    #[must_use]
    pub fn config(mut self, config: MenuConfig) -> DropdownMenu<V> {
        self.config = self.config.merged(config);
        self
    }

    /// Hover-intent delay before a submenu opens on hover.
    #[must_use]
    pub fn submenu_open_delay(mut self, delay: Duration) -> DropdownMenu<V> {
        self.config.submenu_open_delay = delay;
        self
    }

    /// Hover-intent grace before an open submenu closes on leave.
    #[must_use]
    pub fn submenu_close_delay(mut self, delay: Duration) -> DropdownMenu<V> {
        self.config.submenu_close_delay = delay;
        self
    }

    /// Named preset from the active config (`[menus.<name>]`).
    #[must_use]
    pub fn preset(self, name: &str) -> DropdownMenu<V> {
        match crate::config::current().menu_named(name) {
            Some(config) => self.config(config),
            None => self,
        }
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> DropdownMenu<V> {
        self.open = Some(open);
        self
    }

    /// Open-change notification.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> DropdownMenu<V> {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Explicit identity.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> DropdownMenu<V> {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> DropdownMenu<V> {
        self.identity = Some(key.into());
        self
    }

    /// Trigger focus handle (focus-visible + context-menu keyboard open).
    #[must_use]
    pub fn trigger_focus(mut self, handle: FocusHandle) -> DropdownMenu<V> {
        self.trigger_focus = Some(handle);
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> DropdownMenu<V> {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> DropdownMenu<V> {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> DropdownMenu<V> {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> DropdownMenu<V> {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> DropdownMenu<V> {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

impl<V> Default for DropdownMenu<V> {
    fn default() -> DropdownMenu<V> {
        DropdownMenu::new()
    }
}

#[allow(
    clippy::too_many_lines,
    clippy::too_many_arguments,
    clippy::large_types_passed_by_value
)] // assembly in one pass; effect moves into the static closure
fn menu_content_builder<V>(
    items: Vec<MenuItem<V>>,
    on_select: Option<MenuSelectHandler<V>>,
    motion: Option<AnimationConfig>,
    effect: Option<EffectConfig>,
    typeahead_enabled: bool,
    close_on_select_default: bool,
    _theme: Option<Theme>,
    submenu_open_delay: Duration,
    submenu_close_delay: Duration,
    parent_actions: Option<LayerActions>,
    direction: crate::text_engine::ParagraphDirection,
) -> OverlayContentBuilder
where
    V: Clone + 'static,
{
    let entries: Vec<KeyEntry<V>> = items
        .iter()
        .map(|item| KeyEntry {
            label_lower: item.label.to_lowercase(),
            enabled: item.kind == MenuItemKind::Item && !item.disabled,
            has_submenu: item.submenu.is_some(),
            value: item.value.clone(),
        })
        .collect();
    let items = RefCell::new(items);
    Rc::new(move |ctx: &LayerContext| {
        let theme = &ctx.theme;
        let highlight = effective_index(&entries, ctx.menu_index);
        let actions = ctx.actions.clone();
        // Rows accumulate into the scrollable list; the chrome
        // surface wraps it below (max height + scroll).
        let mut col = div().flex().flex_col().w_full();
        let mut items = items.borrow_mut();
        for (index, mut item) in items.drain(..).enumerate() {
            match item.kind {
                MenuItemKind::Separator => {
                    col = col.child(
                        div()
                            .h(px(1.0))
                            .my(theme.tokens.spacing(1.0))
                            .bg(theme.colors.get(SemanticColor::Border)),
                    );
                }
                MenuItemKind::Header => {
                    col = col.child(
                        div()
                            .px(theme.tokens.spacing(2.0))
                            .py(theme.tokens.spacing(1.0))
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::SemiBold,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(item.label.clone()),
                    );
                }
                MenuItemKind::Item => {
                    let is_highlighted = index == highlight && !item.disabled;
                    let is_expanded = item.submenu.is_some() && ctx.submenu_index == Some(index);
                    // Check/radio marks as components in the mark
                    // column (no Circle icon kind exists, so the
                    // radio mark is a token-sized drawn circle).
                    let mark_size = theme.tokens.icon_size(IconSize::Sm);
                    let mark: AnyElement = if item.checked == Some(true) {
                        Icon::new(IconKind::Check)
                            .size_px(mark_size)
                            .into_any_element()
                    } else if item.radio == Some(true) {
                        div()
                            .size(mark_size)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .size(mark_size / 2.0)
                                    .rounded_token(&theme.tokens, Radius::Full)
                                    .bg(theme.colors.get(if item.destructive {
                                        SemanticColor::Destructive
                                    } else {
                                        SemanticColor::SurfaceElevatedForeground
                                    })),
                            )
                            .into_any_element()
                    } else if item.radio == Some(false) {
                        div()
                            .size(mark_size)
                            .rounded_token(&theme.tokens, Radius::Full)
                            .border_1()
                            .border_color(theme.colors.get(SemanticColor::MutedForeground))
                            .into_any_element()
                    } else {
                        div().into_any_element()
                    };
                    let mut row = div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(theme.tokens.spacing(2.0))
                        .px(theme.tokens.spacing(2.0))
                        .py(theme.tokens.spacing(1.5))
                        .rounded_token(&theme.tokens, Radius::Sm)
                        .typography_token(
                            &theme.tokens,
                            TextSize::Base,
                            Weight::Normal,
                            LineHeight::Snug,
                        )
                        .text_color(if item.disabled {
                            theme.colors.get(SemanticColor::DisabledForeground)
                        } else if item.destructive {
                            theme.colors.get(SemanticColor::Destructive)
                        } else {
                            theme.colors.get(SemanticColor::SurfaceElevatedForeground)
                        })
                        .cursor(if item.disabled {
                            gpui::CursorStyle::OperationNotAllowed
                        } else {
                            gpui::CursorStyle::PointingHand
                        });
                    if is_highlighted {
                        row = row.bg(theme.colors.get(SemanticColor::Muted));
                    }
                    if is_expanded {
                        row = row.bg(theme.colors.get(SemanticColor::Selection));
                    }
                    let mut left = div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(theme.tokens.spacing(2.0))
                        .child(
                            div()
                                .w(theme.tokens.spacing(5.0))
                                .flex()
                                .justify_center()
                                .child(mark),
                        );
                    if !item.icon.is_empty() {
                        left = left.child(item.icon.resolve(theme));
                    }
                    let mut label_col = div()
                        .flex()
                        .flex_col()
                        .child(div().child(item.label.clone()));
                    if let Some(description) = &item.description {
                        label_col = label_col.child(
                            div()
                                .typography_token(
                                    &theme.tokens,
                                    TextSize::Sm,
                                    Weight::Normal,
                                    LineHeight::Snug,
                                )
                                .text_theme(theme, SemanticColor::MutedForeground)
                                .child(description.clone()),
                        );
                    }
                    left = left.child(label_col);
                    row = row.child(left);
                    row = row.child(div().flex_1());
                    if let Some(shortcut) = &item.shortcut {
                        row = row.child(
                            div()
                                .typography_token(
                                    &theme.tokens,
                                    TextSize::Sm,
                                    Weight::Normal,
                                    LineHeight::Snug,
                                )
                                .text_theme(theme, SemanticColor::MutedForeground)
                                .child(shortcut.clone()),
                        );
                    }
                    let has_submenu = item.submenu.is_some();
                    if has_submenu {
                        row = row.child(
                            Icon::new(IconKind::ChevronRight)
                                .size_px(theme.tokens.icon_size(IconSize::Sm)),
                        );
                    }
                    // Interactions.
                    if item.disabled {
                        let mut row_info = crate::accessibility::AccessibilityInfo::for_role(
                            if item.checked.is_some() {
                                SemanticRole::MenuItemCheckbox
                            } else if item.radio.is_some() {
                                SemanticRole::MenuItemRadio
                            } else {
                                SemanticRole::MenuItem
                            },
                        );
                        row_info.name = Some(item.label.clone());
                        row_info.checked = item.checked;
                        row_info.selected = item.radio;
                        row_info.disabled = true;
                        col = col.child(crate::accessibility::wrap_accessible_with_actions(
                            row.into_any_element(),
                            row_info,
                            None,
                            std::rc::Rc::new(|_action, _bounds, _window, _cx| {
                                Err(crate::semantic_actions::ActionError::Disabled)
                            }),
                        ));
                    } else {
                        let enter_actions = actions.clone();
                        let leave_actions = actions.clone();
                        let click_actions = actions.clone();
                        let click_value = item.value.clone();
                        let semantic_click_value = click_value.clone();
                        let click_select = on_select.clone();
                        let close_default = close_on_select_default;
                        let item_close = item.close_on_select;
                        let submenu_flag = has_submenu;
                        let open_delay = submenu_open_delay;
                        let close_delay = submenu_close_delay;
                        let mut interaction = InteractionHandlers::new()
                            .on_mouse_enter(move |window, _cx| {
                                enter_actions.set_menu_index(window, index);
                                if submenu_flag {
                                    enter_actions.schedule_submenu_open(window, index, open_delay);
                                } else {
                                    enter_actions.schedule_submenu_close(window, close_delay);
                                }
                            })
                            .on_mouse_leave(move |window, _cx| {
                                if submenu_flag {
                                    leave_actions.schedule_submenu_close(window, close_delay);
                                }
                            })
                            .on_click(move |_event, window, cx| {
                                if submenu_flag {
                                    click_actions.set_submenu(window, Some(index));
                                    return;
                                }
                                if let Some(value) = &click_value
                                    && let Some(handler) = &click_select
                                {
                                    handler(value.clone(), window, cx);
                                }
                                if item_close.unwrap_or(close_default) {
                                    click_actions.close(window, cx, DismissReason::ActionSelected);
                                }
                            });
                        interaction.enabled = true;
                        let row_el = row
                            .into_any_element()
                            .interaction_id(ElementId::Integer(index as u64), interaction);
                        let mut row_info = crate::accessibility::AccessibilityInfo::for_role(
                            if item.checked.is_some() {
                                SemanticRole::MenuItemCheckbox
                            } else if item.radio.is_some() {
                                SemanticRole::MenuItemRadio
                            } else {
                                SemanticRole::MenuItem
                            },
                        );
                        row_info.name = Some(item.label.clone());
                        row_info.description = item.description.clone().map(Into::into);
                        row_info.checked = item.checked;
                        row_info.selected = item.radio;
                        if has_submenu {
                            row_info.expanded = Some(ctx.submenu_index == Some(index));
                        }
                        let row_semantic: crate::semantic_actions::SemanticActionHandler = {
                            let handler = on_select.clone();
                            let semantic_value = semantic_click_value;
                            let semantic_actions = actions.clone();
                            let item_close_sem = item_close;
                            let close_default_sem = close_default;
                            std::rc::Rc::new(move |action, _bounds, window, cx| {
                                use crate::semantic_actions::{ActionError, SemanticAction};
                                match action {
                                    SemanticAction::Invoke | SemanticAction::Select => {
                                        if submenu_flag {
                                            semantic_actions.set_submenu(window, Some(index));
                                            return Ok(());
                                        }
                                        if let Some(value) = &semantic_value
                                            && let Some(handler) = &handler
                                        {
                                            handler(value.clone(), window, cx);
                                        }
                                        if item_close_sem.unwrap_or(close_default_sem) {
                                            semantic_actions.close(
                                                window,
                                                cx,
                                                DismissReason::ActionSelected,
                                            );
                                        }
                                        Ok(())
                                    }
                                    _ => Err(ActionError::Unsupported),
                                }
                            })
                        };
                        let row_el = crate::accessibility::wrap_accessible_with_actions(
                            row_el,
                            row_info,
                            None,
                            row_semantic,
                        );
                        // Submenu layer anchored to this row (included
                        // only while this item is the open submenu).
                        if has_submenu && ctx.submenu_index == Some(index) {
                            #[allow(clippy::expect_used)] // guarded by has_submenu above
                            let submenu = item.submenu.take().expect("submenu present");
                            let sub_builder = menu_content_builder_taken(
                                *submenu,
                                on_select.clone(),
                                close_on_select_default,
                                Some(actions.clone()),
                            );
                            let parent = actions.clone();
                            let focus = ctx.focus_handle.clone();
                            let nested = AnchoredLayer::new(
                                row_el,
                                sub_builder,
                                OverlayConfig::new()
                                    .preferred(OverlayPlacement::RightStart)
                                    .gap_px(f32::from(theme.tokens.spacing(2.0))),
                                DismissConfig::new(),
                                OverlayKind::Menu,
                                super::overlay_layer::LayerMode::Anchored,
                            )
                            .controlled(
                                None,
                                Some(Rc::new(move |open, reason, window, cx| {
                                    if open {
                                        return;
                                    }
                                    // The submenu layer unmounts when
                                    // the parent clears submenu state;
                                    // its advance will never run again
                                    // to pop its stack entry. Pop here
                                    // so the stale entry cannot shadow
                                    // the parent for Escape dismissal.
                                    crate::overlay::stack_pop_key(
                                        window.window_handle().window_id(),
                                        &ElementId::NamedInteger(
                                            gpui::SharedString::from("submenu"),
                                            index as u64,
                                        ),
                                    );
                                    parent.set_submenu(window, None);
                                    if reason == DismissReason::ActionSelected
                                        || (reason == DismissReason::OutsideClick
                                            && !parent.contains_pointer(window))
                                    {
                                        parent.close(window, cx, reason);
                                    } else if reason == DismissReason::Escape
                                        && let Some(handle) = &focus
                                    {
                                        handle.focus(window, cx);
                                    }
                                })),
                            )
                            .id_hint(Some(("submenu", index).into()))
                            .trigger_mode(TriggerMode::Programmatic)
                            .direction(direction)
                            .initial_open(true)
                            .theme(Some(theme.clone()));
                            col = col.child(nested.into_any_element());
                        } else {
                            col = col.child(row_el);
                        }
                    }
                }
            }
            // Items are rebuilt fresh by the owner's render on the
            // next frame (into_element runs per frame), so drained
            // items are simply dropped here.
        }
        // Chrome surface around the scrollable list: capped at
        // the viewport height (minus margins) so long menus
        // scroll instead of clipping at the frame edge. The
        // scroll handle is the layer runtime's persistent one.
        let menu_max_h =
            (ctx.viewport.height - theme.tokens.spacing(8.0)).max(theme.tokens.spacing(24.0));
        let scroll_key = ctx.scroll_handle.clone();
        let mut surface = div()
            .flex()
            .flex_col()
            .w(if parent_actions.is_some() {
                theme.tokens.spacing(56.0)
            } else {
                ctx.trigger_width.unwrap_or(theme.tokens.spacing(56.0))
            })
            .p(theme.tokens.spacing(1.0))
            .rounded_token(&theme.tokens, Radius::Lg)
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .bg(theme.colors.get(SemanticColor::SurfaceElevated))
            .text_color(theme.colors.get(SemanticColor::SurfaceElevatedForeground))
            .shadow_theme(theme, ShadowLevel::Lg)
            .child(
                col.id("menu-items")
                    .max_h(menu_max_h)
                    .overflow_y_scroll()
                    .track_scroll(&ctx.scroll_handle),
            );
        if let Some(handle) = &ctx.focus_handle {
            let entries_key = entries.clone();
            let actions_key = actions.clone();
            let select_key = on_select.clone();
            let typeahead_flag = typeahead_enabled;
            let scroll_nav = scroll_key.clone();
            surface =
                surface
                    .track_focus(handle)
                    .tab_stop(true)
                    .on_key_down(move |event, window, cx| {
                        let key = event.keystroke.key.as_str();
                        let enabled = enabled_indices(&entries_key);
                        if enabled.is_empty() {
                            return;
                        }
                        let current = effective_index(&entries_key, actions_key.menu_index(window));
                        let handled = match key {
                            "down" | "right" => {
                                let pos = enabled.iter().position(|&i| i == current).unwrap_or(0);
                                let next = enabled[(pos + 1) % enabled.len()];
                                actions_key.set_menu_index(window, next);
                                actions_key.set_submenu(window, None);
                                scroll_nav.scroll_to_item(next);
                                true
                            }
                            "up" | "left" => {
                                let pos = enabled.iter().position(|&i| i == current).unwrap_or(0);
                                let next = enabled[(pos + enabled.len() - 1) % enabled.len()];
                                actions_key.set_menu_index(window, next);
                                actions_key.set_submenu(window, None);
                                scroll_nav.scroll_to_item(next);
                                true
                            }
                            "home" => {
                                actions_key.set_menu_index(window, enabled[0]);
                                scroll_nav.scroll_to_item(enabled[0]);
                                true
                            }
                            "end" => {
                                if let Some(last) = enabled.last() {
                                    actions_key.set_menu_index(window, *last);
                                    scroll_nav.scroll_to_item(*last);
                                }
                                true
                            }
                            "pageup" => {
                                let pos = enabled.iter().position(|&i| i == current).unwrap_or(0);
                                let next = enabled[pos.saturating_sub(10)];
                                actions_key.set_menu_index(window, next);
                                scroll_nav.scroll_to_item(next);
                                true
                            }
                            "pagedown" => {
                                let pos = enabled.iter().position(|&i| i == current).unwrap_or(0);
                                let next = enabled[(pos + 10).min(enabled.len() - 1)];
                                actions_key.set_menu_index(window, next);
                                scroll_nav.scroll_to_item(next);
                                true
                            }
                            "enter" | "space" => {
                                let entry = &entries_key[current];
                                if entry.has_submenu {
                                    actions_key.set_submenu(window, Some(current));
                                } else {
                                    if let Some(value) = &entry.value
                                        && let Some(handler) = &select_key
                                    {
                                        handler(value.clone(), window, cx);
                                    }
                                    actions_key.close(window, cx, DismissReason::ActionSelected);
                                }
                                true
                            }
                            _ => {
                                if typeahead_flag
                                    && key.chars().count() == 1
                                    && let Some(ch) = key.chars().next()
                                {
                                    let labels: Vec<(usize, String)> = enabled
                                        .iter()
                                        .map(|&i| (i, entries_key[i].label_lower.clone()))
                                        .collect();
                                    if let Some(idx) = actions_key.typeahead(window, ch, &labels) {
                                        actions_key.set_menu_index(window, idx);
                                        actions_key.set_submenu(window, None);
                                        scroll_nav.scroll_to_item(idx);
                                        true
                                    } else {
                                        false
                                    }
                                } else {
                                    false
                                }
                            }
                        };
                        if handled {
                            cx.stop_propagation();
                        }
                    });
        }
        // Nested submenu surface: pointer arrival cancels the
        // parent's pending close (hover-intent safe crossing).
        if let Some(parent) = &parent_actions {
            let parent = parent.clone();
            surface = surface.on_mouse_move(move |_event, window, _cx| {
                parent.cancel_submenu_close(window);
            });
        }
        let mut element = surface.into_any_element();
        if ctx.opacity < 0.999 {
            element = div().opacity(ctx.opacity).child(element).into_any_element();
        }
        crate::motion::wrap_config_motion_effect(
            element,
            None,
            motion.map(|config| (config, AnimationTrigger::Mount)),
            effect,
            Some(theme.clone()),
        )
    })
}

fn menu_content_builder_taken<V>(
    menu: DropdownMenu<V>,
    on_select: Option<MenuSelectHandler<V>>,
    close_on_select_default: bool,
    parent_actions: Option<LayerActions>,
) -> OverlayContentBuilder
where
    V: Clone + 'static,
{
    let DropdownMenu {
        items,
        config,
        theme,
        ..
    } = menu;
    menu_content_builder(
        items,
        on_select,
        config.motion,
        config.effect.as_deref().copied(),
        config.typeahead,
        close_on_select_default,
        theme,
        config.submenu_open_delay,
        config.submenu_close_delay,
        parent_actions,
        config.direction,
    )
}

impl<V> IntoElement for DropdownMenu<V>
where
    V: Clone + 'static,
{
    type Element = gpui::AnyElement;

    fn into_element(mut self) -> gpui::AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let trigger_el = if self.trigger.is_empty() {
            div().into_any_element()
        } else {
            self.trigger.resolve(&theme)
        };
        let motion_cfg = self.config.motion;
        let effect_cfg = self.config.effect.as_deref().copied();
        let builder = menu_content_builder(
            std::mem::take(&mut self.items),
            self.on_select.clone(),
            motion_cfg,
            effect_cfg,
            self.config.typeahead,
            self.config.close_on_select,
            self.theme.clone(),
            self.config.submenu_open_delay,
            self.config.submenu_close_delay,
            None,
            self.config.direction,
        );
        let exit = motion_cfg
            .and_then(crate::motion::AnimationConfig::total_duration)
            .unwrap_or(Duration::from_millis(100));
        let mut overlay_cfg = self.config.overlay;
        let mut dismiss_cfg = self.config.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut overlay_cfg, &mut dismiss_cfg);
        let (controlled_open, open_change) = menu_effective_controlled(
            self.handle.as_ref(),
            self.open,
            self.on_open_change.as_ref(),
        );
        let mut accessibility = self.accessibility.clone();
        accessibility.expanded = self
            .handle
            .as_ref()
            .map_or(self.open, |handle| Some(handle.get()))
            .or(accessibility.expanded);
        let layer = AnchoredLayer::new(
            trigger_el,
            builder,
            overlay_cfg,
            dismiss_cfg,
            OverlayKind::Menu,
            super::overlay_layer::LayerMode::Anchored,
        )
        .controlled(controlled_open, open_change)
        .direction(self.config.direction)
        .trigger_mode(self.trigger_mode)
        .trigger_focus(self.trigger_focus.clone())
        .id_hint(self.identity.clone())
        .theme(self.theme.clone())
        .stack_name("menu")
        .exit_duration(exit);
        // Shared trigger contract: semantic Expand/Collapse/
        // Dismiss/Invoke route through the same
        // OverlayTriggerBehavior the layer's controlled open
        // uses (the layer remains the live open-state owner;
        // no second open state is introduced).
        let menu_trigger =
            crate::interaction::OverlayTriggerBehavior::controlled(self.open.unwrap_or(false));
        let menu_open_change = self.on_open_change.clone();
        let menu_handle = self.handle.clone();
        let menu_handler: crate::semantic_actions::SemanticActionHandler = {
            let handle = menu_handle.clone();
            std::rc::Rc::new(move |action, _bounds, window, cx| {
                if let Some(handle) = &handle {
                    // Handle-backed: semantic actions drive the
                    // handle even without an `on_open_change`.
                    let mut behavior =
                        crate::interaction::OverlayTriggerBehavior::controlled(handle.get());
                    let next = behavior.handle_action(action)?;
                    handle.set(next);
                    if let Some(handler) = &menu_open_change {
                        handler(
                            next,
                            crate::overlay::DismissReason::Programmatic,
                            window,
                            cx,
                        );
                    }
                    return Ok(());
                }
                let Some(handler) = &menu_open_change else {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                };
                let mut behavior = menu_trigger;
                let next = behavior.handle_action(action)?;
                handler(
                    next,
                    crate::overlay::DismissReason::Programmatic,
                    window,
                    cx,
                );
                Ok(())
            })
        };
        crate::accessibility::wrap_accessible_with_actions(
            layer.into_any_element(),
            accessibility,
            self.trigger_focus.clone(),
            menu_handler,
        )
    }
}

/// Right-click (and Shift+F10 / Menu-key) context menu sharing the
/// dropdown-menu item/keyboard/typeahead implementation.
pub struct ContextMenu<V> {
    inner: DropdownMenu<V>,
}

impl<V> ContextMenu<V> {
    /// New context menu for the given trigger element area.
    #[must_use]
    pub fn new() -> ContextMenu<V> {
        let mut inner = DropdownMenu::new();
        inner.trigger_mode = TriggerMode::ContextMenu;
        ContextMenu { inner }
    }

    /// Uncontrolled context menu backed by a shared handle
    /// (handle wins over `.open(..)`; `on_open_change` still
    /// fires when set).
    #[must_use]
    pub fn uncontrolled(handle: ContextMenuHandle) -> ContextMenu<V> {
        let mut inner = DropdownMenu::uncontrolled(handle);
        inner.trigger_mode = TriggerMode::ContextMenu;
        ContextMenu { inner }
    }

    /// Requested writing direction (forwarded to the menu).
    #[must_use]
    pub fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> ContextMenu<V> {
        self.inner = self.inner.direction(direction);
        self
    }

    /// Trigger area element (right-click target).
    #[must_use]
    pub fn trigger(mut self, trigger: impl IntoElement) -> ContextMenu<V> {
        self.inner = self.inner.trigger(trigger);
        self
    }

    /// Append an item.
    #[must_use]
    pub fn item(mut self, item: MenuItem<V>) -> ContextMenu<V> {
        self.inner = self.inner.item(item);
        self
    }

    /// Replace all items.
    #[must_use]
    pub fn items(mut self, items: Vec<MenuItem<V>>) -> ContextMenu<V> {
        self.inner = self.inner.items(items);
        self
    }

    /// Selection handler.
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(V, &mut Window, &mut App) + 'static,
    ) -> ContextMenu<V> {
        self.inner = self.inner.on_select(handler);
        self
    }

    /// Reusable configuration.
    #[must_use]
    pub fn config(mut self, config: MenuConfig) -> ContextMenu<V> {
        self.inner = self.inner.config(config);
        self
    }

    /// Hover-intent delay before a submenu opens on hover.
    #[must_use]
    pub fn submenu_open_delay(mut self, delay: Duration) -> ContextMenu<V> {
        self.inner = self.inner.submenu_open_delay(delay);
        self
    }

    /// Hover-intent grace before an open submenu closes on leave.
    #[must_use]
    pub fn submenu_close_delay(mut self, delay: Duration) -> ContextMenu<V> {
        self.inner = self.inner.submenu_close_delay(delay);
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> ContextMenu<V> {
        self.inner = self.inner.open(open);
        self
    }

    /// Open-change notification.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> ContextMenu<V> {
        self.inner = self.inner.on_open_change(handler);
        self
    }

    /// Explicit identity.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> ContextMenu<V> {
        self.inner = self.inner.id(id);
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> ContextMenu<V> {
        self.inner = self.inner.key(key);
        self
    }

    /// Trigger focus handle (Shift+F10 / Menu-key opening).
    #[must_use]
    pub fn trigger_focus(mut self, handle: FocusHandle) -> ContextMenu<V> {
        self.inner = self.inner.trigger_focus(handle);
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ContextMenu<V> {
        self.inner = self.inner.theme(theme);
        self
    }
}

impl<V> Default for ContextMenu<V> {
    fn default() -> ContextMenu<V> {
        ContextMenu::new()
    }
}

impl<V> IntoElement for ContextMenu<V>
where
    V: Clone + 'static,
{
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        self.inner.into_element()
    }
}
