//! ToggleGroup: single- or multi-selection of toggle buttons
//! sharing one selection value, rendered as a row of the existing
//! [`ToggleButton`]s (same rendering core, same
//! [`crate::interaction::ToggleBehavior`] contract).
//!
//! Controlled: pass the selected indices with `.selected(..)` and
//! keep them in sync from `on_change`. Uncontrolled: back the
//! group with a shared [`ToggleGroupHandle`]; activation writes
//! through the handle and still fires `on_change` when set — the
//! same contract as `SwitchHandle` / `RadioGroupHandle`.
//!
//! Selection transitions (click, semantic invoke, keyboard) all
//! run through the shared
//! [`crate::interaction::SelectionBehavior`] in multi mode
//! (`toggle_select`) or single mode (`select`, deselecting when
//! not `required`). Keyboard: with `.focus_handle(..)` the group
//! container takes focus and Left/Right/Home/End move the active
//! item (applying the same selection transition as a click);
//! per-option focus handles are not created by the group — the
//! container is the single tab stop, mirroring `Tabs`.

use crate::accessibility::{AccessibilityInfo, SemanticRole};
use crate::components::button::{ButtonSize, ButtonVariant, ToggleButton};
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Styled, Window, div,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Toggle-group change handler receiving the new selected indices.
pub type ToggleGroupHandler = Rc<dyn Fn(Vec<usize>, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`ToggleGroup::uncontrolled`]:
/// clone the handle into the group each render; selection changes
/// mutate the cell (and still fire `on_change`).
#[derive(Clone, Debug)]
pub struct ToggleGroupHandle(pub Rc<RefCell<Vec<usize>>>);

impl ToggleGroupHandle {
    /// New handle holding `selected` indices.
    #[must_use]
    pub fn new(selected: Vec<usize>) -> ToggleGroupHandle {
        ToggleGroupHandle(Rc::new(RefCell::new(selected)))
    }

    /// Current selected indices.
    #[must_use]
    pub fn get(&self) -> Vec<usize> {
        self.0.borrow().clone()
    }

    /// Set selected indices.
    pub fn set(&self, selected: Vec<usize>) {
        *self.0.borrow_mut() = selected;
    }
}

/// Reusable ToggleGroup configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToggleGroupConfig {
    /// Disabled state.
    pub disabled: Option<bool>,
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
    pub custom_variant: Option<crate::style::Style>,
}

impl ToggleGroupConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> ToggleGroupConfig {
        ToggleGroupConfig {
            disabled: None,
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
    pub const fn disabled(mut self, value: bool) -> ToggleGroupConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> ToggleGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> ToggleGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> ToggleGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> ToggleGroupConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> ToggleGroupConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> ToggleGroupConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Group of toggle buttons sharing one selection.
///
/// ```rust
/// use plainui::prelude::*;
/// let group = ToggleGroup::new(vec![("bold".into(), "Bold".into())])
///     .selected(vec![0])
///     .on_change(|selected, _window, _cx| {
///         let _ = selected;
///     });
/// ```
pub struct ToggleGroup {
    theme: Option<Theme>,
    items: Vec<(ElementId, gpui::SharedString)>,
    selected: Vec<usize>,
    handle: Option<ToggleGroupHandle>,
    multiple: bool,
    required: bool,
    disabled: bool,
    variant: ButtonVariant,
    size: ButtonSize,
    focus_handle: Option<FocusHandle>,
    on_change: Option<ToggleGroupHandler>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for ToggleGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToggleGroup")
            .field("items", &self.items.len())
            .field("selected", &self.selected)
            .field("multiple", &self.multiple)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl ToggleGroup {
    /// New controlled group over `options` (id + label per item)
    /// with nothing selected; set the selection with
    /// `.selected(..)` and observe changes with `.on_change(..)`.
    #[must_use]
    pub fn new(options: Vec<(ElementId, gpui::SharedString)>) -> ToggleGroup {
        let mut group = ToggleGroup {
            theme: None,
            items: options,
            selected: Vec::new(),
            handle: None,
            multiple: true,
            required: false,
            disabled: false,
            variant: ButtonVariant::Soft,
            size: ButtonSize::Md,
            focus_handle: None,
            on_change: None,
            styles: StyleProps::default(),
            accessibility: AccessibilityInfo::for_role(SemanticRole::Toolbar),
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().toggle_group.clone();
        if let Some(v) = defaults.disabled {
            group.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            group.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            group.effect = Some(*effect);
        }
        group.config((*crate::config::current().toggle_group).clone())
    }

    /// Uncontrolled group backed by a shared [`ToggleGroupHandle`]:
    /// rendering reads the handle, activation writes through it
    /// (and still fires `on_change` when set).
    #[must_use]
    pub fn uncontrolled(
        handle: ToggleGroupHandle,
        options: Vec<(ElementId, gpui::SharedString)>,
    ) -> ToggleGroup {
        let selected = handle.get();
        ToggleGroup {
            handle: Some(handle),
            ..ToggleGroup::new(options).selected(selected)
        }
    }

    /// Add an option. `id` must be unique among interactive siblings.
    #[must_use]
    pub fn option(
        mut self,
        id: impl Into<ElementId>,
        label: impl Into<gpui::SharedString>,
    ) -> ToggleGroup {
        self.items.push((id.into(), label.into()));
        self
    }

    /// Controlled selected indices (ignored when uncontrolled;
    /// the handle is authoritative then).
    #[must_use]
    pub fn selected(mut self, selected: Vec<usize>) -> ToggleGroup {
        self.selected = selected;
        self
    }

    /// Multi-selection (default true): items toggle independently.
    /// Single mode (`false`) selects at most one item, replacing
    /// the previous selection.
    #[must_use]
    pub fn multiple(mut self, multiple: bool) -> ToggleGroup {
        self.multiple = multiple;
        self
    }

    /// Require a selection: the last selected item cannot be
    /// deselected (default false).
    #[must_use]
    pub fn required(mut self, required: bool) -> ToggleGroup {
        self.required = required;
        self
    }

    /// Change handler receiving the new selected indices.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<usize>, &mut Window, &mut App) + 'static,
    ) -> ToggleGroup {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Focus handle on the group container enabling
    /// Left/Right/Home/End roving selection.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> ToggleGroup {
        self.focus_handle = Some(handle);
        self
    }

    /// Visual variant forwarded to every toggle button.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> ToggleGroup {
        self.variant = variant;
        self
    }

    /// Dimensional size forwarded to every toggle button.
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> ToggleGroup {
        self.size = size;
        self
    }

    /// Disabled state (whole group).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> ToggleGroup {
        self.disabled = disabled;
        self
    }

    /// Apply a reusable [`ToggleGroupConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → instance builders).
    #[must_use]
    pub fn config(mut self, config: ToggleGroupConfig) -> ToggleGroup {
        if let Some(v) = config.disabled {
            self.disabled = v;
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

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> ToggleGroup {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ToggleGroup {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> ToggleGroup {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltips).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> ToggleGroup {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> ToggleGroup {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> ToggleGroup {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> ToggleGroup {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> ToggleGroup {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> ToggleGroup {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> ToggleGroup {
        self.styles.disabled = build(Style::new());
        self
    }
}

/// Synced shared selection behaviour for `selected` over `count`
/// items (rendering reads the authoritative vec/handle directly;
/// transitions go through this).
fn synced_selection(
    count: usize,
    selected: &[usize],
    multiple: bool,
    required: bool,
) -> crate::interaction::SelectionBehavior {
    let mut selection = crate::interaction::SelectionBehavior::new(count)
        .multiple(multiple)
        .required(required);
    for &index in selected {
        selection.select(index);
    }
    selection
}

impl IntoElement for ToggleGroup {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let effective: Vec<usize> = match &self.handle {
            Some(handle) => handle.get(),
            None => self.selected.clone(),
        }
        .into_iter()
        .filter(|index| *index < self.items.len())
        .collect();
        let selection =
            synced_selection(self.items.len(), &effective, self.multiple, self.required);

        let mut row = div()
            .flex()
            .flex_row()
            .gap(theme.tokens.spacing(1.0))
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded_token(&theme.tokens, crate::tokens::Radius::Md);
        for (index, (id, label)) in self.items.clone().into_iter().enumerate() {
            let is_selected = effective.contains(&index);
            let item_selection = selection.clone();
            let item_handle = self.handle.clone();
            let item_handler = self.on_change.clone();
            let button = ToggleButton::new(id, label, is_selected)
                .theme(resolve_theme(self.theme.clone()))
                .variant(self.variant)
                .size(self.size)
                .disabled(self.disabled)
                .on_change(move |_next, window, cx| {
                    let mut item_selection = item_selection.clone();
                    let changed = item_selection.toggle_select(index);
                    if changed {
                        let next = item_selection.selected_indices();
                        if let Some(handle) = &item_handle {
                            handle.set(next.clone());
                        }
                        if let Some(handler) = &item_handler {
                            handler(next, window, cx);
                        }
                    }
                });
            row = row.child(button);
        }

        if !self.disabled
            && let Some(handle) = &self.focus_handle
        {
            row = row.track_focus(handle).tab_stop(true);
            let ring = theme.colors.focus_ring;
            row = row.focus(move |style| style.border_color(ring).border_2());
            let handler = self.on_change.clone();
            let key_handle = self.handle.clone();
            let key_selection = selection.clone();
            let multiple = self.multiple;
            row = row.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if handler.is_none() && key_handle.is_none() {
                    return;
                }
                let mut key_selection = key_selection.clone();
                let Some(next) = (match event.keystroke.key.as_str() {
                    "right" => key_selection.move_next(),
                    "left" => key_selection.move_previous(),
                    "home" => key_selection.move_first(),
                    "end" => key_selection.move_last(),
                    _ => None,
                }) else {
                    return;
                };
                let changed = if multiple {
                    key_selection.toggle_select(next)
                } else {
                    key_selection.select(next)
                };
                if changed {
                    let next_selected = key_selection.selected_indices();
                    if let Some(handle) = &key_handle {
                        handle.set(next_selected.clone());
                    }
                    if let Some(handler) = &handler {
                        handler(next_selected, window, cx);
                    }
                }
            });
        }

        let styled = self.styles.apply_all(row, &theme, self.disabled);
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                styled.into_any_element(),
                None,
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            self.accessibility,
            self.focus_handle.clone(),
        )
    }
}

impl ToggleGroupConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> ToggleGroupConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for ToggleGroupConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for ToggleGroupConfig {
    fn merged(self, other: ToggleGroupConfig) -> ToggleGroupConfig {
        ToggleGroupConfig {
            disabled: other.disabled.or(self.disabled),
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
