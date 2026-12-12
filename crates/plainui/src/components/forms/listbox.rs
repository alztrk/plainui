//! ListBox: a keyboard-navigable option list on the shared
//! `SelectionBehavior`.
//!
//! Rows are selectable by mouse or keyboard (arrows move the
//! active row — in single mode selection follows focus, in
//! multiple mode arrows only move and Space/Enter toggles),
//! with Home/End, wrap-around, disabled items, and single-key
//! typeahead. State is controlled (`.selected(..)` +
//! `.on_change(..)`) or uncontrolled via a shared
//! [`ListBoxHandle`] (selection + active row). Per-row semantic
//! actions (`Select`/`AddToSelection`/`RemoveFromSelection`) run
//! through `SelectionBehavior::handle_select`, the same contract
//! Tabs use.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Change handler receiving the new selected indices.
pub type ListBoxHandler = Rc<dyn Fn(Vec<usize>, &mut Window, &mut App) + 'static>;

/// Internal shared apply path (new selection + new active row)
/// for mouse, keyboard and semantic input.
pub(crate) type ListBoxApplyHandler = Rc<dyn Fn(Vec<usize>, Option<usize>, &mut Window, &mut App)>;

/// Custom item-row content renderer: `(label, index, selected,
/// active)`. Cx-less because `IntoElement::into_element` has no
/// `Window`/`App` (unlike `ListView`'s `uniform_list` callback).
/// Replaces the row's label content; the row chrome, click
/// handling, keyboard/typeahead and accessibility `Option` node
/// (name = label) stay.
pub type ListBoxItemRenderer = Rc<dyn Fn(&str, usize, bool, bool) -> AnyElement + 'static>;

/// Mutable state behind [`ListBoxHandle`] (selected indices +
/// active row; mutate through the handle in normal use).
#[derive(Debug, Default)]
pub struct ListBoxHandleState {
    /// Selected indices.
    pub selected: Vec<usize>,
    /// Active (roving) index.
    pub active: Option<usize>,
}

/// Shared uncontrolled state for [`ListBox::uncontrolled`].
#[derive(Clone, Debug, Default)]
pub struct ListBoxHandle(pub Rc<RefCell<ListBoxHandleState>>);

impl ListBoxHandle {
    /// New handle (empty selection, no active row).
    #[must_use]
    pub fn new() -> ListBoxHandle {
        ListBoxHandle::default()
    }

    /// Currently selected indices.
    #[must_use]
    pub fn selected(&self) -> Vec<usize> {
        self.0.borrow().selected.clone()
    }

    /// Active (roving) index.
    #[must_use]
    pub fn active(&self) -> Option<usize> {
        self.0.borrow().active
    }
}

/// One listbox option.
#[derive(Clone, Debug)]
pub struct ListBoxItem {
    id: ElementId,
    label: String,
    disabled: bool,
}

impl ListBoxItem {
    /// New option (id is the row element identity, unique among siblings).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: impl Into<String>) -> ListBoxItem {
        ListBoxItem {
            id: id.into(),
            label: label.into(),
            disabled: false,
        }
    }

    /// Disabled option (skipped by keyboard, unselectable).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> ListBoxItem {
        self.disabled = disabled;
        self
    }
}

/// Reusable listbox configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListBoxConfig {
    /// Disabled state (whole list).
    pub disabled: Option<bool>,
    /// Multiple selection.
    pub multiple: Option<bool>,
    /// Require a selection.
    pub required: Option<bool>,
    /// Wrap keyboard navigation at the ends.
    pub wrap: Option<bool>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl ListBoxConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> ListBoxConfig {
        ListBoxConfig {
            disabled: None,
            multiple: None,
            required: None,
            wrap: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> ListBoxConfig {
        self.disabled = Some(value);
        self
    }

    /// Set multiple selection.
    #[must_use]
    pub const fn multiple(mut self, value: bool) -> ListBoxConfig {
        self.multiple = Some(value);
        self
    }

    /// Set required-selection.
    #[must_use]
    pub const fn required(mut self, value: bool) -> ListBoxConfig {
        self.required = Some(value);
        self
    }

    /// Set wrap-around navigation.
    #[must_use]
    pub const fn wrap(mut self, value: bool) -> ListBoxConfig {
        self.wrap = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> ListBoxConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> ListBoxConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> ListBoxConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> ListBoxConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config.
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> ListBoxConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config.
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> ListBoxConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> ListBoxConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for ListBoxConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for ListBoxConfig {
    fn merged(self, other: ListBoxConfig) -> ListBoxConfig {
        ListBoxConfig {
            disabled: other.disabled.or(self.disabled),
            multiple: other.multiple.or(self.multiple),
            required: other.required.or(self.required),
            wrap: other.wrap.or(self.wrap),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}

/// Option listbox (single or multiple selection).
#[allow(clippy::struct_excessive_bools)] // multiple/required/wrap/disabled are independent states
pub struct ListBox {
    id: ElementId,
    items: Vec<ListBoxItem>,
    selected: Vec<usize>,
    active: Option<usize>,
    handle: Option<ListBoxHandle>,
    multiple: bool,
    required: bool,
    wrap: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    scroll_handle: Option<gpui::ScrollHandle>,
    on_change: Option<ListBoxHandler>,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    peer_id: Option<String>,
    accessibility: crate::accessibility::AccessibilityInfo,
    item_renderer: Option<ListBoxItemRenderer>,
}

impl std::fmt::Debug for ListBox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ListBox")
            .field("items", &self.items.len())
            .field("selected", &self.selected)
            .field("multiple", &self.multiple)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl ListBox {
    /// New controlled listbox over `items` (empty selection).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, items: Vec<ListBoxItem>) -> ListBox {
        let mut listbox = ListBox {
            id: id.into(),
            items,
            selected: Vec::new(),
            active: None,
            handle: None,
            multiple: false,
            required: false,
            wrap: true,
            disabled: false,
            focus_handle: None,
            scroll_handle: None,
            on_change: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            peer_id: None,
            item_renderer: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::ListBox,
            ),
        };
        let defaults = crate::config::current().listbox.clone();
        if let Some(v) = defaults.disabled {
            listbox.disabled = v;
        }
        if let Some(v) = defaults.multiple {
            listbox.multiple = v;
        }
        if let Some(v) = defaults.required {
            listbox.required = v;
        }
        if let Some(v) = defaults.wrap {
            listbox.wrap = v;
        }
        if let Some(motion) = defaults.motion {
            listbox.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            listbox.effect = Some(*effect);
        }
        listbox.config((*crate::config::current().listbox).clone())
    }

    /// Uncontrolled listbox backed by a shared handle (selection
    /// and active row persist across rebuilds — required for
    /// multi-mode arrow navigation without selection).
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        items: Vec<ListBoxItem>,
        handle: ListBoxHandle,
    ) -> ListBox {
        ListBox {
            handle: Some(handle),
            ..ListBox::new(id, items)
        }
    }

    /// Controlled selection.
    #[must_use]
    pub fn selected(mut self, selected: Vec<usize>) -> ListBox {
        self.selected = selected;
        self
    }

    /// Controlled active row.
    #[must_use]
    pub fn active(mut self, active: Option<usize>) -> ListBox {
        self.active = active;
        self
    }

    /// Multiple selection mode.
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> ListBox {
        self.multiple = multiple;
        self
    }

    /// Require a selection (last selection cannot be removed).
    #[must_use]
    pub fn required(mut self, required: bool) -> ListBox {
        self.required = required;
        self
    }

    /// Wrap keyboard navigation at the ends.
    #[must_use]
    pub fn wrap(mut self, wrap: bool) -> ListBox {
        self.wrap = wrap;
        self
    }

    /// Disabled state (whole list inert).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> ListBox {
        self.disabled = disabled;
        self
    }

    /// Focus handle: enables keyboard navigation (tab stop).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> ListBox {
        self.focus_handle = Some(handle);
        self
    }

    /// External scroll handle for the overflowing container.
    #[must_use]
    pub fn scroll_handle(mut self, handle: gpui::ScrollHandle) -> ListBox {
        self.scroll_handle = Some(handle);
        self
    }

    /// Change handler receiving the new selected indices.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<usize>, &mut Window, &mut App) + 'static,
    ) -> ListBox {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ListBox {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides (merged over component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> ListBox {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> ListBox {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> ListBox {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> ListBox {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Apply a reusable [`ListBoxConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: ListBoxConfig) -> ListBox {
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.multiple {
            self.multiple = v;
        }
        if let Some(v) = config.required {
            self.required = v;
        }
        if let Some(v) = config.wrap {
            self.wrap = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> ListBox {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> ListBox {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> ListBox {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(mut self, build: impl FnOnce(Style) -> Style) -> ListBox {
        self.accessibility.focus_visible_style = Some(build(Style::new()));
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> ListBox {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Custom item-row content renderer
    /// (see [`ListBoxItemRenderer`]).
    #[must_use]
    pub fn item_renderer(
        mut self,
        renderer: impl Fn(&str, usize, bool, bool) -> AnyElement + 'static,
    ) -> ListBox {
        self.item_renderer = Some(Rc::new(renderer));
        self
    }

    /// Automatic peer-state publishing id.
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> ListBox {
        self.peer_id = Some(id.into());
        self
    }

    fn effective_selected(&self) -> Vec<usize> {
        match &self.handle {
            Some(handle) => handle.0.borrow().selected.clone(),
            None => self.selected.clone(),
        }
    }

    fn effective_active(&self, selected: &[usize]) -> Option<usize> {
        if let Some(handle) = &self.handle
            && let Some(active) = handle.0.borrow().active
        {
            return Some(active);
        }
        self.active.or_else(|| selected.first().copied())
    }

    fn behavior(
        &self,
        selected: &[usize],
        active: Option<usize>,
    ) -> crate::interaction::SelectionBehavior {
        let mut behavior = crate::interaction::SelectionBehavior::new(self.items.len())
            .multiple(self.multiple)
            .required(self.required)
            .wrap(self.wrap);
        for (index, item) in self.items.iter().enumerate() {
            if self.disabled || item.disabled {
                behavior.set_disabled(index, true);
            }
        }
        if self.multiple {
            for &ix in selected {
                behavior.select(ix);
            }
        } else {
            behavior.sync_selected(selected.first().copied());
        }
        if let Some(active) = active {
            behavior.set_active(active);
        }
        behavior
    }
}

impl IntoElement for ListBox {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // list + selection-state assembly in one pass
    fn into_element(self) -> AnyElement {
        let comp_id = self.id.clone();
        let theme = resolve_theme(self.theme.clone());
        let colors = theme.colors.clone();
        let tokens = theme.tokens.clone();
        let selected = self.effective_selected();
        let active = self.effective_active(&selected);
        let behavior = self.behavior(&selected, active);
        let labels: Vec<String> = self.items.iter().map(|item| item.label.clone()).collect();
        let handle = self.handle.clone();
        let on_change = self.on_change.clone();
        let peer_id = self.peer_id.clone();
        let disabled = self.disabled;
        // Shared apply path for mouse, keyboard and semantic input.
        let apply: ListBoxApplyHandler = {
            let handle = handle.clone();
            let on_change = on_change.clone();
            let peer_id = peer_id.clone();
            Rc::new(
                move |next: Vec<usize>, next_active: Option<usize>, window, cx| {
                    if let Some(handle) = &handle {
                        let mut state = handle.0.borrow_mut();
                        state.selected.clone_from(&next);
                        state.active = next_active;
                    }
                    if let Some(peer) = &peer_id {
                        crate::responsive::update_peer_state(window, peer, |peer| {
                            peer.selected = !next.is_empty();
                            peer.disabled = disabled;
                        });
                    }
                    if let Some(handler) = &on_change {
                        handler(next, window, cx);
                    }
                },
            )
        };
        let mut container = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .gap(tokens.spacing(1.0))
            .p(tokens.spacing(1.0))
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded_token(&tokens, crate::tokens::Radius::Md)
            .overflow_y_scroll();
        if let Some(scroll) = &self.scroll_handle {
            container = container.track_scroll(scroll);
        }
        if let Some(focus) = &self.focus_handle {
            container = container.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            container = container.focus(move |style| style.border_color(ring));
        }
        if !disabled && let Some(_focus) = &self.focus_handle {
            let keyboard_behavior = behavior.clone();
            let apply_key = apply.clone();
            let multiple = self.multiple;
            let key_labels = labels.clone();
            container = container.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let mut behavior = keyboard_behavior.clone();
                let mut changed;
                let mut select_active = false;
                match event.keystroke.key.as_str() {
                    "down" => {
                        changed = behavior.move_next().is_some();
                        select_active = !multiple;
                    }
                    "up" => {
                        changed = behavior.move_previous().is_some();
                        select_active = !multiple;
                    }
                    "home" => {
                        changed = behavior.move_first().is_some();
                        select_active = !multiple;
                    }
                    "end" => {
                        changed = behavior.move_last().is_some();
                        select_active = !multiple;
                    }
                    "space" | "enter" => {
                        let Some(active) = behavior.active_index() else {
                            return;
                        };
                        changed = if multiple {
                            behavior.toggle_select(active)
                        } else {
                            behavior.select(active)
                        };
                    }
                    key if key.chars().count() == 1 => {
                        let refs: Vec<&str> = key_labels.iter().map(String::as_str).collect();
                        changed = behavior.typeahead(&refs, key).is_some();
                        select_active = !multiple;
                    }
                    _ => return,
                }
                if select_active && let Some(active) = behavior.active_index() {
                    changed = behavior.select(active) || changed;
                }
                if changed {
                    apply_key(
                        behavior.selected_indices(),
                        behavior.active_index(),
                        window,
                        cx,
                    );
                }
            });
        }
        let item_renderer = self.item_renderer.clone();
        for (index, item) in self.items.into_iter().enumerate() {
            let is_selected = behavior.is_selected(index);
            let is_active = behavior.active_index() == Some(index);
            let item_disabled = disabled || item.disabled;
            let (background, foreground): (Option<Hsla>, Hsla) = if item_disabled {
                (None, colors.get(SemanticColor::DisabledForeground))
            } else if is_selected {
                (
                    Some(colors.primary),
                    colors.get(SemanticColor::PrimaryForeground),
                )
            } else if is_active {
                (
                    Some(colors.get(SemanticColor::Muted)),
                    colors.get(SemanticColor::Foreground),
                )
            } else {
                (None, colors.get(SemanticColor::Foreground))
            };
            let mut row = div()
                .id(item.id.clone())
                .flex()
                .items_center()
                .px(tokens.spacing(3.0))
                .py(tokens.spacing(2.0))
                .rounded_token(&tokens, crate::tokens::Radius::Md)
                .cursor(if item_disabled {
                    CursorStyle::OperationNotAllowed
                } else {
                    CursorStyle::PointingHand
                })
                .text_color(foreground);
            row = match &item_renderer {
                Some(renderer) => row.child(div().flex_1().child(renderer(
                    &item.label,
                    index,
                    is_selected,
                    is_active,
                ))),
                None => row.child(item.label.clone()),
            };
            if let Some(bg) = background {
                row = row.bg(bg);
            }
            if !item_disabled && !is_selected && !is_active {
                let hover_bg = colors.hover_over(colors.get(SemanticColor::Surface));
                row = row.hover(move |style| style.bg(hover_bg));
            }
            if !item_disabled {
                let row_behavior = behavior.clone();
                let apply_click = apply.clone();
                let multiple = self.multiple;
                row = row.on_click(move |_event: &ClickEvent, window, cx| {
                    let mut behavior = row_behavior.clone();
                    let changed = if multiple {
                        behavior.toggle_select(index)
                    } else {
                        behavior.select(index)
                    };
                    if changed {
                        apply_click(
                            behavior.selected_indices(),
                            behavior.active_index(),
                            window,
                            cx,
                        );
                    }
                });
            }
            let mut row_info = crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Option,
            );
            row_info.name = Some(item.label.clone().into());
            row_info.selected = Some(is_selected);
            row_info.disabled = item_disabled;
            let row_handler: crate::semantic_actions::SemanticActionHandler = {
                let row_behavior = behavior.clone();
                let apply_row = apply.clone();
                Rc::new(move |action, _bounds, window, cx| {
                    use crate::semantic_actions::SemanticAction;
                    let mapped = match action {
                        SemanticAction::Invoke => SemanticAction::Select,
                        other => other,
                    };
                    let mut behavior = row_behavior.clone();
                    let changed = behavior.handle_select(index, mapped)?;
                    if changed {
                        apply_row(
                            behavior.selected_indices(),
                            behavior.active_index(),
                            window,
                            cx,
                        );
                    }
                    Ok(())
                })
            };
            let row = crate::accessibility::wrap_accessible_with_actions(
                row.into_any_element(),
                row_info,
                None,
                row_handler,
            );
            container = container.child(row);
        }
        let mut a11y_info = self.accessibility.clone();
        a11y_info.selection_required = self.required;
        a11y_info.can_select_multiple = self.multiple;
        a11y_info.disabled = disabled;
        let root_handler: crate::semantic_actions::SemanticActionHandler = {
            let root_behavior = behavior.clone();
            let apply_root = apply.clone();
            Rc::new(move |action, _bounds, window, cx| {
                use crate::semantic_actions::SemanticAction;
                if action != SemanticAction::Select {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                }
                let Some(active) = root_behavior.active_index() else {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                };
                let mut behavior = root_behavior.clone();
                if behavior.select(active) {
                    apply_root(
                        behavior.selected_indices(),
                        behavior.active_index(),
                        window,
                        cx,
                    );
                }
                Ok(())
            })
        };
        let element = self
            .styles
            .apply_all(container, &theme, disabled)
            .into_any_element();
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                element,
                Some(&comp_id),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            a11y_info,
            self.focus_handle.clone(),
            root_handler,
        )
    }
}
