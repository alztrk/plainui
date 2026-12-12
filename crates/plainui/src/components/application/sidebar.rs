//! Sidebar: collapsible navigation container with sections,
//! an active item, and header/footer slots.
//!
//! Controlled (active index + `on_select`) or uncontrolled via a
//! shared [`SidebarHandle`] (mirrors the `SwitchHandle` /
//! `TabsHandle` contract). Collapsed mode renders icon-only rows
//! at a narrower width; section headers are hidden while collapsed.

use super::layout_persistence::LayoutBoolPersistence;
use crate::app::persistence::PersistStore;
use crate::components::actions::button::IconButton;
use crate::icons::Icon;
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Selection handler receiving the flattened item index
/// (sections in order, items in order).
pub type SidebarSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Collapsed-change handler receiving the new collapsed value,
/// invoked from the opt-in collapse toggle (see
/// [`Sidebar::on_collapsed_change`]).
pub type SidebarCollapsedHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Sidebar::uncontrolled`].
#[derive(Clone, Debug)]
pub struct SidebarHandle(pub Rc<RefCell<Option<usize>>>);

impl SidebarHandle {
    /// New handle with initial active index.
    #[must_use]
    pub fn new(active: Option<usize>) -> SidebarHandle {
        SidebarHandle(Rc::new(RefCell::new(active)))
    }

    /// Current active index.
    #[must_use]
    pub fn get(&self) -> Option<usize> {
        *self.0.borrow()
    }

    /// Set active index.
    pub fn set(&self, active: Option<usize>) {
        *self.0.borrow_mut() = active;
    }
}

/// One navigation entry. `icon` is any element (e.g. `crate::icons::Icon`).
pub struct SidebarItem {
    id: ElementId,
    label: gpui::SharedString,
    icon: Option<AnyElement>,
    disabled: bool,
}

impl std::fmt::Debug for SidebarItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SidebarItem")
            .field("label", &self.label)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl SidebarItem {
    /// New item with a stable id and visible label.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: impl Into<gpui::SharedString>) -> SidebarItem {
        SidebarItem {
            id: id.into(),
            label: label.into(),
            icon: None,
            disabled: false,
        }
    }

    /// Leading icon element (kept visible in collapsed mode).
    #[must_use]
    pub fn icon(mut self, icon: impl IntoElement) -> SidebarItem {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Disabled state (not selectable, still occupies its index).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> SidebarItem {
        self.disabled = disabled;
        self
    }
}

/// A titled group of sidebar items.
#[derive(Debug, Default)]
pub struct SidebarSection {
    header: Option<gpui::SharedString>,
    items: Vec<SidebarItem>,
}

impl SidebarSection {
    /// New empty section.
    #[must_use]
    pub fn new() -> SidebarSection {
        SidebarSection::default()
    }

    /// Section header text (hidden while the sidebar is collapsed).
    #[must_use]
    pub fn header(mut self, header: impl Into<gpui::SharedString>) -> SidebarSection {
        self.header = Some(header.into());
        self
    }

    /// Append an item.
    #[must_use]
    pub fn item(mut self, item: SidebarItem) -> SidebarSection {
        self.items.push(item);
        self
    }
}

/// Reusable sidebar configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SidebarConfig {
    /// Collapsed (icon-only) mode.
    pub collapsed: Option<bool>,
    /// Expanded width (logical px).
    pub width: Option<f32>,
    /// Collapsed width (logical px).
    pub collapsed_width: Option<f32>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl SidebarConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> SidebarConfig {
        SidebarConfig {
            collapsed: None,
            width: None,
            collapsed_width: None,
            disabled: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set collapsed mode.
    #[must_use]
    pub const fn collapsed(mut self, value: bool) -> SidebarConfig {
        self.collapsed = Some(value);
        self
    }

    /// Set expanded width (logical px).
    #[must_use]
    pub const fn width(mut self, value: f32) -> SidebarConfig {
        self.width = Some(value);
        self
    }

    /// Set collapsed width (logical px).
    #[must_use]
    pub const fn collapsed_width(mut self, value: f32) -> SidebarConfig {
        self.collapsed_width = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> SidebarConfig {
        self.disabled = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> SidebarConfig {
        self.custom_variant = Some(value);
        self
    }
}

/// Collapsible navigation sidebar.
pub struct Sidebar {
    id: ElementId,
    theme: Option<Theme>,
    active: Option<usize>,
    handle: Option<SidebarHandle>,
    collapsed: bool,
    collapsed_persist: Option<LayoutBoolPersistence>,
    width: f32,
    collapsed_width: f32,
    sections: Vec<SidebarSection>,
    header_slot: Option<AnyElement>,
    footer_slot: Option<AnyElement>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_select: Option<SidebarSelectHandler>,
    on_collapsed_change: Option<SidebarCollapsedHandler>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Sidebar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sidebar")
            .field("active", &self.active)
            .field("collapsed", &self.collapsed)
            .field("sections", &self.sections.len())
            .finish_non_exhaustive()
    }
}

impl Sidebar {
    /// New sidebar with controlled `active` index (flattened
    /// across sections; `None` = no selection). The active
    /// global/scoped config is applied over the built-in defaults,
    /// so explicit `.config(..)`/builders still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, active: Option<usize>) -> Sidebar {
        (Sidebar {
            id: id.into(),
            theme: None,
            active,
            handle: None,
            collapsed: false,
            collapsed_persist: None,
            width: 240.0,
            collapsed_width: 64.0,
            sections: Vec::new(),
            header_slot: None,
            footer_slot: None,
            disabled: false,
            focus_handle: None,
            on_select: None,
            on_collapsed_change: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        })
        .config((*crate::config::current().sidebar).clone())
    }

    /// Uncontrolled sidebar backed by a shared [`SidebarHandle`].
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: SidebarHandle) -> Sidebar {
        Sidebar {
            handle: Some(handle),
            ..Sidebar::new(id, None)
        }
    }

    /// Apply a reusable [`SidebarConfig`]: only set fields apply.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // builder consumes config by value by design
    pub fn config(mut self, config: SidebarConfig) -> Sidebar {
        if let Some(v) = config.collapsed {
            self.collapsed = v;
        }
        if let Some(v) = config.width {
            self.width = v.max(0.0);
        }
        if let Some(v) = config.collapsed_width {
            self.collapsed_width = v.max(0.0);
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Sidebar {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides (merged over component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Sidebar {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Sidebar {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Sidebar {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Sidebar {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Sidebar {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Header slot (above the sections; rendered in both modes).
    #[must_use]
    pub fn header_slot(mut self, element: impl IntoElement) -> Sidebar {
        self.header_slot = Some(element.into_any_element());
        self
    }

    /// Footer slot (pinned below the sections, after a spacer).
    #[must_use]
    pub fn footer_slot(mut self, element: impl IntoElement) -> Sidebar {
        self.footer_slot = Some(element.into_any_element());
        self
    }

    /// Append a section.
    #[must_use]
    pub fn section(mut self, section: SidebarSection) -> Sidebar {
        self.sections.push(section);
        self
    }

    /// Collapsed (icon-only) mode.
    #[must_use]
    pub fn collapsed(mut self, collapsed: bool) -> Sidebar {
        self.collapsed = collapsed;
        self
    }

    /// Load the persisted collapsed flag from `store` under
    /// `key` (synchronously, at this builder call; stored value
    /// wins over the current flag — call after `.collapsed(..)`).
    ///
    /// Save side: the actual change trigger is the opt-in
    /// collapse toggle shown when [`Self::on_collapsed_change`]
    /// is registered (the sidebar otherwise has no internal
    /// collapse toggle; note the shared [`SidebarHandle`] carries
    /// the active *item* index only, not the collapsed flag).
    /// On toggle: in uncontrolled handle mode
    /// ([`Sidebar::uncontrolled`]) the panel auto-saves through
    /// the retained binding (deduped there); in controlled mode
    /// the panel does not write — save via the binding from the
    /// callback (`binding.save(next)`) and drive the new value
    /// back with `.collapsed(next)` on rebuild. Without a
    /// registered handler there is no toggle and no save
    /// trigger: persist app-driven changes with
    /// `save_layout_bool` or the retained binding's `save`.
    /// For per-frame rebuilds use
    /// [`Self::persist_collapsed_bound`] with a retained
    /// [`LayoutBoolPersistence`] so rebuilds return the
    /// binding's cached value instead of re-reading the store
    /// (uncontrolled visual updates after a toggle rely on that
    /// cached value, or on the one-shot form re-reading the
    /// just-saved store).
    #[must_use]
    pub fn persist_collapsed(self, store: Rc<dyn PersistStore>, key: impl Into<String>) -> Sidebar {
        self.persist_collapsed_bound(LayoutBoolPersistence::new(store, key))
    }

    /// [`Self::persist_collapsed`] with a caller-retained
    /// binding; this sidebar keeps a clone of it for
    /// [`Self::persist_last_error`] and cache continuity.
    #[must_use]
    pub fn persist_collapsed_bound(mut self, persist: LayoutBoolPersistence) -> Sidebar {
        self.collapsed = persist.load_or(self.collapsed);
        self.collapsed_persist = Some(persist);
        self
    }

    /// Last persistence save error recorded on the bound
    /// collapsed persistence, when any save through it failed.
    #[must_use]
    pub fn persist_last_error(&self) -> Option<String> {
        self.collapsed_persist
            .as_ref()
            .and_then(LayoutBoolPersistence::last_error)
    }

    /// Expanded width in logical px (default 240).
    #[must_use]
    pub fn width(mut self, width: f32) -> Sidebar {
        self.width = width.max(0.0);
        self
    }

    /// Collapsed width in logical px (default 64).
    #[must_use]
    pub fn collapsed_width(mut self, width: f32) -> Sidebar {
        self.collapsed_width = width.max(0.0);
        self
    }

    /// Controlled active index (flattened; clamped at render).
    #[must_use]
    pub fn active(mut self, active: Option<usize>) -> Sidebar {
        self.active = active;
        self
    }

    /// Disabled state (items are not selectable).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Sidebar {
        self.disabled = disabled;
        self
    }

    /// Focus handle enabling Up/Down keyboard navigation between
    /// enabled items (selection follows focus, like `Tabs`).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Sidebar {
        self.focus_handle = Some(handle);
        self
    }

    /// Collapsed-change handler receiving the new collapsed
    /// value. Registering it shows the opt-in collapse toggle
    /// button at the top of the sidebar (chevron icon; hidden
    /// while disabled) — clicking it computes `!collapsed`,
    /// auto-saves through the binding in uncontrolled handle
    /// mode only, and always invokes this handler (see
    /// [`Self::persist_collapsed`] for the controlled-mode
    /// save-via-binding contract). The handler's presence
    /// alone never fires it; only the toggle clicks it.
    #[must_use]
    pub fn on_collapsed_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Sidebar {
        self.on_collapsed_change = Some(Rc::new(handler));
        self
    }

    /// Selection handler receiving the new flattened index.
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Sidebar {
        self.on_select = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Sidebar {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // sidebar assembly + wiring in one pass
    fn into_element(mut self) -> AnyElement {
        let comp_id = self.id.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let total: usize = self.sections.iter().map(|s| s.items.len()).sum();
        let active = self
            .handle
            .as_ref()
            .map_or(self.active, SidebarHandle::get)
            .filter(|index| *index < total);
        let disabled_all = self.disabled;
        let on_select = self.on_select.clone();
        let handle = self.handle.clone();
        let collapsed = self.collapsed;

        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .h_full()
            .w(px(if collapsed {
                self.collapsed_width
            } else {
                self.width
            }))
            .bg(colors.get(SemanticColor::Surface))
            .border_r_1()
            .border_color(colors.get(SemanticColor::Border))
            .gap(tokens.spacing(2.0))
            .p(tokens.spacing(2.0));

        // Opt-in collapse toggle (only when a handler is
        // registered): the sidebar's sole internal collapsed
        // change trigger. Uncontrolled (handle) mode
        // auto-saves through the binding; controlled mode
        // leaves saving to the callback (see
        // `persist_collapsed` docs).
        if !disabled_all && let Some(collapsed_handler) = self.on_collapsed_change.clone() {
            let next_collapsed = !collapsed;
            let toggle_persist = self.collapsed_persist.clone();
            let auto_save = handle.is_some();
            let toggle_icon = if collapsed {
                Icon::ChevronRight.size(16.0)
            } else {
                Icon::ChevronLeft.size(16.0)
            };
            root = root.child(
                IconButton::new(
                    (comp_id.clone(), "collapse-toggle"),
                    toggle_icon.into_any_element(),
                )
                .theme(theme.clone())
                .accessible_label(if collapsed {
                    "Expand sidebar"
                } else {
                    "Collapse sidebar"
                })
                .on_click(move |_event, window, cx| {
                    if auto_save && let Some(persist) = &toggle_persist {
                        let _ = persist.save(next_collapsed);
                    }
                    collapsed_handler(next_collapsed, window, cx);
                }),
            );
        }

        if let Some(header) = self.header_slot.take() {
            root = root.child(header);
        }

        let mut flat_index = 0usize;
        let mut enabled_flags: Vec<bool> = Vec::with_capacity(total);
        for section in &self.sections {
            for item in &section.items {
                enabled_flags.push(!disabled_all && !item.disabled);
            }
        }
        for section in self.sections {
            if !collapsed && let Some(header) = &section.header {
                root = root.child(
                    div()
                        .px(tokens.spacing(2.0))
                        .pt(tokens.spacing(3.0))
                        .pb(tokens.spacing(1.0))
                        .typography_token(tokens, TextSize::Sm, Weight::SemiBold, LineHeight::Snug)
                        .text_theme(&theme, SemanticColor::MutedForeground)
                        .child(header.clone()),
                );
            }
            for mut item in section.items {
                let index = flat_index;
                flat_index += 1;
                let is_active = active == Some(index);
                let item_disabled = disabled_all || item.disabled;
                let mut row = div()
                    .id(item.id.clone())
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing(2.0))
                    .px(tokens.spacing(2.0))
                    .py(tokens.spacing(2.0))
                    .rounded_token(tokens, Radius::Sm)
                    .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                    .cursor(if item_disabled {
                        CursorStyle::OperationNotAllowed
                    } else {
                        CursorStyle::PointingHand
                    });
                row = if is_active && !item_disabled {
                    row.bg(colors.selection)
                        .text_theme(&theme, SemanticColor::SelectionForeground)
                } else if item_disabled {
                    row.text_theme(&theme, SemanticColor::DisabledForeground)
                } else {
                    row.text_theme(&theme, SemanticColor::SurfaceForeground)
                };
                if let Some(icon) = item.icon.take() {
                    row = row.child(div().flex().flex_none().items_center().child(icon));
                }
                if !collapsed {
                    row = row.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .truncate()
                            .child(item.label.clone()),
                    );
                }
                if !item_disabled {
                    let click_handler = on_select.clone();
                    let click_handle = handle.clone();
                    row = row.on_click(move |_event: &ClickEvent, window, cx| {
                        if let Some(handle) = &click_handle {
                            handle.set(Some(index));
                        }
                        if let Some(handler) = &click_handler {
                            handler(index, window, cx);
                        }
                    });
                }
                let mut info = crate::accessibility::AccessibilityInfo::for_role(
                    crate::accessibility::SemanticRole::MenuItem,
                );
                info.name = Some(item.label.clone());
                info.selected = Some(is_active);
                info.disabled = item_disabled;
                let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
                    let handler = on_select.clone();
                    let semantic_handle = handle.clone();
                    Rc::new(move |action, _bounds, window, cx| {
                        use crate::semantic_actions::SemanticAction;
                        if item_disabled {
                            return Err(crate::semantic_actions::ActionError::Disabled);
                        }
                        match action {
                            SemanticAction::Invoke
                            | SemanticAction::Select
                            | SemanticAction::AddToSelection => {
                                if let Some(handle) = &semantic_handle {
                                    handle.set(Some(index));
                                }
                                if let Some(handler) = &handler {
                                    handler(index, window, cx);
                                }
                                Ok(())
                            }
                            _ => Err(crate::semantic_actions::ActionError::Unsupported),
                        }
                    })
                };
                root = root.child(crate::accessibility::wrap_accessible_with_actions(
                    row.into_any_element(),
                    info,
                    None,
                    semantic_handler,
                ));
            }
        }

        root = root.child(div().flex_1());
        if let Some(footer) = self.footer_slot.take() {
            root = root.child(footer);
        }

        if !disabled_all && let Some(focus) = &self.focus_handle {
            root = root.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            root = root.focus(move |style| style.border_color(ring));
            let key_handler = on_select.clone();
            let key_handle = handle.clone();
            let key_flags = enabled_flags.clone();
            root =
                root.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    if key_flags.iter().all(|enabled| !enabled) {
                        return;
                    }
                    let current = key_handle.as_ref().and_then(SidebarHandle::get).or(
                        if key_flags.is_empty() {
                            None
                        } else {
                            key_flags.iter().position(|enabled| *enabled)
                        },
                    );
                    let step = |from: Option<usize>, forward: bool| -> Option<usize> {
                        let count = key_flags.len();
                        if count == 0 {
                            return None;
                        }
                        let Some(mut index) = from else {
                            return key_flags.iter().position(|enabled| *enabled);
                        };
                        for _ in 0..count {
                            index = if forward {
                                (index + 1) % count
                            } else {
                                (index + count - 1) % count
                            };
                            if key_flags[index] {
                                return Some(index);
                            }
                        }
                        None
                    };
                    let next = match event.keystroke.key.as_str() {
                        "down" => step(current, true),
                        "up" => step(current, false),
                        "home" => key_flags.iter().position(|enabled| *enabled),
                        "end" => key_flags.iter().rposition(|enabled| *enabled),
                        _ => None,
                    };
                    if let Some(next) = next {
                        if let Some(handle) = &key_handle {
                            handle.set(Some(next));
                        }
                        if let Some(handler) = &key_handler {
                            handler(next, window, cx);
                        }
                    }
                });
        }

        let a11y_focus = self.focus_handle.clone();
        let a11y_info = self.accessibility.clone();
        let styled = self.styles.apply_all(root, &theme, disabled_all);
        let _ = comp_id;
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, a11y_focus)
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SidebarConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}
