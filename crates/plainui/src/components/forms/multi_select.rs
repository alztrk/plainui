//! MultiSelect: a multi-value select reusing `Select`'s panel
//! pattern — selected values render as removable chips in the
//! trigger (built-in rendering, not slotted), panel rows toggle
//! membership (the panel stays open), and changes report the full
//! new value list through `on_change(Vec<V>)`.
//!
//! Value ordering is deterministic: the reported list always
//! follows option order (not click order), so owners can diff or
//! persist it directly. Chips render in the same option order.
//! Open/highlight state is controlled (owner props) exactly like
//! `Select`; keyboard (with a focus handle, as on `Select`):
//! ArrowUp/Down move the highlight, Enter/Space toggle the
//! highlighted option without closing, Escape closes.

use crate::accessibility::{AccessibilityInfo, SemanticRole};
use crate::components::forms::virtual_panel::{
    PanelEntry, PanelList, empty_row, header_row, list_box, list_max_height, panel_entries,
    row_label, scroll_target,
};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Change handler receiving the full new value list (option order).
pub type MultiSelectChangeHandler<V> = Rc<dyn Fn(Vec<V>, &mut Window, &mut App) + 'static>;
/// Open-state handler receiving the new open value.
pub type MultiSelectOpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Highlight-change handler receiving the new highlight index.
pub type MultiSelectHighlightHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;
/// Custom trigger-content renderer: `(selected_labels_in_option_order,
/// open, disabled)`. Cx-less because `IntoElement::into_element`
/// has no `Window`/`App`. Replaces the chip area *inside* the
/// trigger chrome (focus, keyboard, panel anchoring and the
/// leading/trailing slots stay); chip remove affordances are then
/// lost unless the renderer provides its own.
pub type MultiSelectTriggerRenderer =
    Rc<dyn Fn(&[gpui::SharedString], bool, bool) -> AnyElement + 'static>;
/// Custom option-row content renderer: `(value, label, index,
/// selected, highlighted)`. Cx-less because the panel builder only
/// receives a `LayerContext`. Replaces the row label+checkmark;
/// row chrome, click handling and the accessibility `Option` node
/// (name = label) stay.
pub type MultiSelectOptionRenderer<V> =
    Rc<dyn Fn(&V, &str, usize, bool, bool) -> AnyElement + 'static>;

/// Toggle `value` in a copy of `current`, re-ordered by `options`.
fn toggled<V: PartialEq + Clone>(
    options: &[(V, gpui::SharedString)],
    current: &[V],
    value: &V,
    max_selections: Option<usize>,
) -> Vec<V> {
    let mut members: Vec<V> = current.to_vec();
    if let Some(position) = members.iter().position(|member| member == value) {
        members.remove(position);
    } else {
        if let Some(max) = max_selections
            && members.len() >= max
        {
            return current.to_vec();
        }
        members.push(value.clone());
    }
    options
        .iter()
        .map(|(option, _label)| option.clone())
        .filter(|option| members.contains(option))
        .collect()
}

/// Shared uncontrolled value state for [`MultiSelect::uncontrolled`]
/// (mirrors `SelectHandle`).
#[derive(Debug)]
pub struct MultiSelectHandle<V>(pub Rc<RefCell<Vec<V>>>);

impl<V: Clone> MultiSelectHandle<V> {
    /// New handle holding `values`.
    #[must_use]
    pub fn new(values: Vec<V>) -> MultiSelectHandle<V> {
        MultiSelectHandle(Rc::new(RefCell::new(values)))
    }

    /// Current selected values.
    #[must_use]
    pub fn get(&self) -> Vec<V> {
        self.0.borrow().clone()
    }

    /// Set the selected values.
    pub fn set(&self, values: Vec<V>) {
        *self.0.borrow_mut() = values;
    }
}

impl<V: Clone> Clone for MultiSelectHandle<V> {
    fn clone(&self) -> Self {
        MultiSelectHandle(self.0.clone())
    }
}

/// Reusable multi-select defaults (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MultiSelectConfig {
    /// Placeholder text (shown when nothing is selected).
    pub placeholder: Option<&'static str>,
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
}

impl MultiSelectConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> MultiSelectConfig {
        MultiSelectConfig {
            placeholder: None,
            disabled: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set placeholder.
    #[must_use]
    pub const fn placeholder(mut self, value: &'static str) -> MultiSelectConfig {
        self.placeholder = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> MultiSelectConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> MultiSelectConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> MultiSelectConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> MultiSelectConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> MultiSelectConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> MultiSelectConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> MultiSelectConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for MultiSelectConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for MultiSelectConfig {
    fn merged(self, other: MultiSelectConfig) -> MultiSelectConfig {
        MultiSelectConfig {
            placeholder: other.placeholder.or(self.placeholder),
            disabled: other.disabled.or(self.disabled),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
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

/// Controlled multi-select dropdown with selection chips.
pub struct MultiSelect<V> {
    id: ElementId,
    theme: Option<Theme>,
    values: Vec<V>,
    handle: Option<MultiSelectHandle<V>>,
    placeholder: gpui::SharedString,
    options: Vec<(V, gpui::SharedString)>,
    empty_text: gpui::SharedString,
    open: bool,
    disabled: bool,
    disabled_values: Vec<V>,
    focus_handle: Option<FocusHandle>,
    highlighted: Option<usize>,
    on_change: Option<MultiSelectChangeHandler<V>>,
    on_open_change: Option<MultiSelectOpenHandler>,
    on_highlight_change: Option<MultiSelectHighlightHandler>,
    styles: StyleProps,
    accessibility: AccessibilityInfo,
    overlay: crate::overlay::OverlayConfig,
    dismiss: crate::overlay::DismissConfig,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    leading_slot: Option<AnyElement>,
    trailing_slot: Option<AnyElement>,
    max_selections: Option<usize>,
    groups: Vec<crate::components::forms::select::SelectGroup<V>>,
    trigger_renderer: Option<MultiSelectTriggerRenderer>,
    item_renderer: Option<MultiSelectOptionRenderer<V>>,
}

impl<V> std::fmt::Debug for MultiSelect<V>
where
    V: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MultiSelect")
            .field("values", &self.values.len())
            .field("options", &self.options.len())
            .field("open", &self.open)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl<V> MultiSelect<V> {
    /// New multi-select. `values` is the current selection.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, values: Vec<V>) -> MultiSelect<V> {
        (MultiSelect {
            id: id.into(),
            theme: None,
            values,
            handle: None,
            placeholder: "Select…".into(),
            options: Vec::new(),
            empty_text: "No options".into(),
            open: false,
            disabled: false,
            disabled_values: Vec::new(),
            focus_handle: None,
            highlighted: None,
            on_change: None,
            on_open_change: None,
            on_highlight_change: None,
            styles: StyleProps::default(),
            accessibility: AccessibilityInfo::for_role(SemanticRole::ComboBox),
            overlay: crate::overlay::OverlayConfig::new()
                .preferred(crate::overlay::OverlayPlacement::BottomStart)
                .gap_px(4.0),
            dismiss: crate::overlay::DismissConfig::new(),
            motion: None,
            effect: None,
            leading_slot: None,
            trailing_slot: None,
            max_selections: None,
            groups: Vec::new(),
            trigger_renderer: None,
            item_renderer: None,
        })
        .config((*crate::config::current().multi_select).clone())
    }

    /// Uncontrolled multi-select backed by a shared
    /// [`MultiSelectHandle`]: toggles/removals write through the
    /// handle (and still fire `on_change` when set);
    /// open/highlight state remains builder-owned props.
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: MultiSelectHandle<V>) -> MultiSelect<V>
    where
        V: Clone,
    {
        let values = handle.get();
        let mut select = MultiSelect::new(id, values);
        select.handle = Some(handle);
        select
    }

    /// Apply a reusable [`MultiSelectConfig`]: only set fields are
    /// applied; later builders override the config. Constructors
    /// auto-apply the active global/scoped config (precedence:
    /// built-in defaults → global/scoped config → explicit
    /// `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: MultiSelectConfig) -> MultiSelect<V> {
        if let Some(v) = config.placeholder {
            self.placeholder = v.into();
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Leading slot element (before the chip area in the trigger).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> MultiSelect<V> {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Trailing slot element (after the chip area, before the chevron).
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> MultiSelect<V> {
        self.trailing_slot = Some(element.into_any_element());
        self
    }

    /// Custom trigger-content renderer
    /// (see [`MultiSelectTriggerRenderer`]). Replaces the chip area
    /// inside the trigger chrome; leading/trailing slots still apply.
    #[must_use]
    pub fn trigger_renderer(
        mut self,
        renderer: impl Fn(&[gpui::SharedString], bool, bool) -> AnyElement + 'static,
    ) -> MultiSelect<V> {
        self.trigger_renderer = Some(Rc::new(renderer));
        self
    }

    /// Custom option-row content renderer
    /// (see [`MultiSelectOptionRenderer`]). The panel is
    /// virtualized, so every row takes the first row's height.
    #[must_use]
    pub fn item_renderer(
        mut self,
        renderer: impl Fn(&V, &str, usize, bool, bool) -> AnyElement + 'static,
    ) -> MultiSelect<V> {
        self.item_renderer = Some(Rc::new(renderer));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> MultiSelect<V> {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> MultiSelect<V> {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> MultiSelect<V> {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> MultiSelect<V> {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Disabled-state style overrides.
    #[must_use]
    pub fn disabled_style(mut self, style: Style) -> MultiSelect<V> {
        self.styles.disabled = self.styles.disabled.merge(style);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> MultiSelect<V> {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> MultiSelect<V> {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> MultiSelect<V> {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Text shown in the panel when there are no options.
    #[must_use]
    pub fn empty_text(mut self, text: impl Into<gpui::SharedString>) -> MultiSelect<V> {
        self.empty_text = text.into();
        self
    }

    /// Placeholder shown with no selection.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<gpui::SharedString>) -> MultiSelect<V> {
        self.placeholder = placeholder.into();
        self
    }

    /// Add an option.
    #[must_use]
    pub fn option(mut self, value: V, label: impl Into<gpui::SharedString>) -> MultiSelect<V> {
        self.options.push((value, label.into()));
        self
    }

    /// Add several options at once.
    #[must_use]
    pub fn options(
        mut self,
        options: impl IntoIterator<Item = (V, gpui::SharedString)>,
    ) -> MultiSelect<V> {
        self.options.extend(options);
        self
    }

    /// Mark one option value as disabled (skipped by keyboard,
    /// not clickable, its row renders muted).
    #[must_use]
    pub fn disabled_option(mut self, value: V) -> MultiSelect<V> {
        self.disabled_values.push(value);
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> MultiSelect<V> {
        self.open = open;
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> MultiSelect<V> {
        self.disabled = disabled;
        self
    }

    /// Focus handle enabling keyboard navigation/toggling.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> MultiSelect<V> {
        self.focus_handle = Some(handle);
        self
    }

    /// Controlled keyboard highlight index (`None` = first option).
    #[must_use]
    pub fn highlighted(mut self, highlighted: Option<usize>) -> MultiSelect<V> {
        self.highlighted = highlighted;
        self
    }

    /// Change handler receiving the full new value list.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(Vec<V>, &mut Window, &mut App) + 'static,
    ) -> MultiSelect<V> {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Open-state handler (controlled `open`).
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> MultiSelect<V> {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Highlight-change handler (keyboard navigation).
    #[must_use]
    pub fn on_highlight_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> MultiSelect<V> {
        self.on_highlight_change = Some(Rc::new(handler));
        self
    }

    /// Popup placement/collision configuration.
    #[must_use]
    pub fn overlay(mut self, overlay: crate::overlay::OverlayConfig) -> MultiSelect<V> {
        self.overlay = overlay;
        self
    }

    /// Preferred popup placement.
    #[must_use]
    pub fn placement(mut self, placement: crate::overlay::OverlayPlacement) -> MultiSelect<V> {
        self.overlay = self.overlay.preferred(placement);
        self
    }

    /// Maximum number of simultaneous selections (adding beyond
    /// the limit is ignored; removals always work). `0` means
    /// unlimited.
    #[must_use]
    pub fn max_selections(mut self, max: usize) -> MultiSelect<V> {
        self.max_selections = (max > 0).then_some(max);
        self
    }

    /// Labelled option group (header row in the popup; values
    /// keep flat indexes). Mirrors `Select::group`.
    #[must_use]
    pub fn group(mut self, label: impl Into<gpui::SharedString>, values: Vec<V>) -> MultiSelect<V> {
        self.groups
            .push(crate::components::forms::select::SelectGroup::new(
                label, values,
            ));
        self
    }

    /// Disabled variant of [`Self::group`].
    #[must_use]
    pub fn disabled_group(
        mut self,
        label: impl Into<gpui::SharedString>,
        values: Vec<V>,
    ) -> MultiSelect<V> {
        self.groups
            .push(crate::components::forms::select::SelectGroup::disabled(
                label, values,
            ));
        self
    }

    /// Popup dismissal behaviour.
    #[must_use]
    pub fn dismiss(mut self, dismiss: crate::overlay::DismissConfig) -> MultiSelect<V> {
        self.dismiss = dismiss;
        self
    }
}

impl<V> IntoElement for MultiSelect<V>
where
    V: PartialEq + Clone + 'static,
{
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // trigger (chips) + panel assembly in one pass
    fn into_element(mut self) -> AnyElement {
        for group in &self.groups {
            if group.disabled {
                self.disabled_values.extend(group.values.iter().cloned());
            }
        }
        let group_headers: Vec<(usize, gpui::SharedString)> = self
            .groups
            .iter()
            .filter_map(|group| {
                self.options
                    .iter()
                    .position(|(value, _label)| group.values.contains(value))
                    .map(|index| (index, group.label.clone()))
            })
            .collect();
        // Uncontrolled: effective values read from the handle and
        // changes write through it (before the user handler).
        if let Some(handle) = &self.handle {
            self.values = handle.get();
            let original = self.on_change.take();
            let handle = handle.clone();
            self.on_change = Some(Rc::new(move |values, window, cx| {
                handle.set(values.clone());
                if let Some(handler) = &original {
                    handler(values, window, cx);
                }
            }));
        }
        let max_selections = self.max_selections;
        let mut a11y_info = self.accessibility.clone();
        a11y_info.expanded = Some(self.open);
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let comp_id = self.id.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let leading_el = self
            .leading_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());
        let trailing_el = self
            .trailing_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let open = self.open;
        let disabled = self.disabled;
        let values_now = self.values.clone();

        // Effective values in option order (chips + value text).
        let ordered_values: Vec<V> = self
            .options
            .iter()
            .map(|(value, _label)| value.clone())
            .filter(|value| values_now.contains(value))
            .collect();
        if !ordered_values.is_empty() {
            let labels: Vec<String> = ordered_values
                .iter()
                .filter_map(|value| {
                    self.options
                        .iter()
                        .find(|(option, _label)| option == value)
                        .map(|(_option, label)| label.to_string())
                })
                .collect();
            a11y_info.value_text = Some(labels.join(", ").into());
        }

        let background = if disabled {
            colors.get(SemanticColor::Disabled)
        } else {
            colors.get(SemanticColor::Input)
        };

        // --- Trigger: chips (or placeholder) + chevron. ---
        let selected_labels: Vec<gpui::SharedString> = ordered_values
            .iter()
            .filter_map(|value| {
                self.options
                    .iter()
                    .find(|(option, _label)| option == value)
                    .map(|(_option, label)| label.clone())
            })
            .collect();
        let custom_trigger = self
            .trigger_renderer
            .as_ref()
            .map(|renderer| renderer(&selected_labels, open, disabled));
        let has_custom_trigger = custom_trigger.is_some();
        let mut chip_row = div()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(tokens.spacing(1.5));
        if let Some(custom) = custom_trigger {
            chip_row = chip_row.child(custom);
        } else if ordered_values.is_empty() {
            chip_row = chip_row.child(
                div()
                    .text_color(colors.get(SemanticColor::MutedForeground))
                    .child(self.placeholder.clone()),
            );
        }
        if !has_custom_trigger {
            for (chip_index, value) in ordered_values.iter().enumerate() {
                let label = self
                    .options
                    .iter()
                    .find(|(option, _label)| option == value)
                    .map_or_else(
                        || gpui::SharedString::from(""),
                        |(_option, label)| label.clone(),
                    );
                let mut chip = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing(1.0))
                    .px(tokens.spacing(2.0))
                    .py(tokens.spacing(0.5))
                    .rounded_token(tokens, Radius::Sm)
                    .bg(colors.get(SemanticColor::Muted))
                    .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::SurfaceForeground)
                    .child(div().child(label));
                if !disabled {
                    let remove_value = value.clone();
                    let handler = self.on_change.clone();
                    let current = values_now.clone();
                    let options_snapshot = self.options.clone();
                    chip = chip.child(
                        div()
                            .id((self.id.clone(), format!("chip-{chip_index}")))
                            .cursor(CursorStyle::PointingHand)
                            .child("×")
                            .on_click(move |_event, window, cx| {
                                cx.stop_propagation();
                                if let Some(handler) = &handler {
                                    handler(
                                        toggled(
                                            &options_snapshot,
                                            &current,
                                            &remove_value,
                                            max_selections,
                                        ),
                                        window,
                                        cx,
                                    );
                                }
                            }),
                    );
                }
                chip_row = chip_row.child(chip);
            }
        }

        let mut trigger = div()
            .id(self.id.clone())
            .w_full()
            .min_w(tokens.control_height(ControlSize::Md) * 4.0)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(tokens.spacing(2.0))
            .px(tokens.spacing(3.0))
            .py(tokens.spacing(1.5))
            .rounded_token(tokens, Radius::Md)
            .border_1()
            .border_color(colors.input_border)
            .bg(background)
            .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
            .cursor(if disabled {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::PointingHand
            })
            .children(leading_el)
            .child(chip_row)
            .children(trailing_el)
            .child(
                div()
                    .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                    .child(if open {
                        crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronUp)
                            .size(f32::from(tokens.icon_size(crate::tokens::IconSize::Sm)))
                            .into_any_element()
                    } else {
                        crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronDown)
                            .size(f32::from(tokens.icon_size(crate::tokens::IconSize::Sm)))
                            .into_any_element()
                    }),
            );

        let hi_idx = self.highlighted.unwrap_or(0);
        if !disabled && let Some(handle) = &self.focus_handle {
            trigger = trigger.track_focus(handle).tab_stop(true);
            let ring = colors.focus_ring;
            trigger = trigger.focus(move |style| style.border_color(ring));
            let options_snapshot = self.options.clone();
            let disabled_snapshot = self.disabled_values.clone();
            let values_key = values_now.clone();
            let key_disabled = disabled;
            let on_highlight_key = self.on_highlight_change.clone();
            let on_change_key = self.on_change.clone();
            let on_open_key = self.on_open_change.clone();
            trigger = trigger.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if key_disabled {
                    return;
                }
                let enabled: Vec<usize> = (0..options_snapshot.len())
                    .filter(|&i| !disabled_snapshot.contains(&options_snapshot[i].0))
                    .collect();
                let highlight = |next: usize, window: &mut Window, cx: &mut App| {
                    if let Some(handler) = &on_highlight_key {
                        handler(next, window, cx);
                    }
                    if let Some(handler) = &on_open_key {
                        handler(true, window, cx);
                    }
                };
                match event.keystroke.key.as_str() {
                    "down" | "up" => {
                        if enabled.is_empty() {
                            return;
                        }
                        let current = if enabled.contains(&hi_idx) {
                            enabled.iter().position(|&i| i == hi_idx).unwrap_or(0)
                        } else {
                            0
                        };
                        let next_pos = if event.keystroke.key.as_str() == "down" {
                            (current + 1) % enabled.len()
                        } else {
                            (current + enabled.len() - 1) % enabled.len()
                        };
                        highlight(enabled[next_pos], window, cx);
                    }
                    "enter" | "space" => {
                        if open {
                            let current = if enabled.contains(&hi_idx) {
                                hi_idx
                            } else if let Some(&first) = enabled.first() {
                                first
                            } else {
                                return;
                            };
                            if let Some(handler) = &on_change_key {
                                handler(
                                    toggled(
                                        &options_snapshot,
                                        &values_key,
                                        &options_snapshot[current].0,
                                        max_selections,
                                    ),
                                    window,
                                    cx,
                                );
                            }
                        } else if let Some(handler) = &on_open_key {
                            handler(true, window, cx);
                        }
                    }
                    "escape" => {
                        if let Some(handler) = &on_open_key {
                            handler(false, window, cx);
                        }
                    }
                    _ => {}
                }
            });
        }

        let trigger = self.styles.apply_all(trigger, &theme, disabled);

        // --- Panel: rows toggle membership, panel stays open. ---
        let options = Rc::new(std::mem::take(&mut self.options));
        let entries = Rc::new(panel_entries(options.len(), &group_headers));
        let disabled_values = Rc::new(self.disabled_values.clone());
        let values_now = Rc::new(values_now);
        let highlight_now = hi_idx;
        let select_id = self.id.clone();
        let empty_text = self.empty_text.clone();
        let on_change_row = self.on_change.clone();
        let item_renderer = self.item_renderer.clone();
        let builder: crate::components::overlay_layer::OverlayContentBuilder = Rc::new(
            move |ctx: &crate::components::overlay_layer::LayerContext| {
                let theme = &ctx.theme;
                let tokens = &theme.tokens;
                let colors = &theme.colors;
                let content = if options.is_empty() {
                    empty_row(theme, empty_text.clone())
                } else {
                    let row_theme = theme.clone();
                    let options = options.clone();
                    let disabled_values = disabled_values.clone();
                    let values_now = values_now.clone();
                    let select_id_row = select_id.clone();
                    let on_change_row = on_change_row.clone();
                    let item_renderer = item_renderer.clone();
                    let render_entry = move |entry: &PanelEntry| -> AnyElement {
                        let theme = &row_theme;
                        let index = match entry {
                            PanelEntry::Header(label) => return header_row(theme, label.clone()),
                            PanelEntry::Option(index) => *index,
                        };
                        let tokens = &theme.tokens;
                        let colors = &theme.colors;
                        let (value, label) = &options[index];
                        let is_selected = values_now.contains(value);
                        let is_disabled = disabled_values.contains(value);
                        let is_highlighted = index == highlight_now && !is_disabled;
                        let mut row = div()
                            .id((select_id_row.clone(), index.to_string()))
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(tokens.spacing(2.0))
                            .px(tokens.spacing(2.0))
                            .py(tokens.spacing(1.5))
                            .rounded_token(tokens, Radius::Sm)
                            .typography_token(
                                tokens,
                                TextSize::Base,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(
                                theme,
                                if is_disabled {
                                    SemanticColor::MutedForeground
                                } else if is_selected {
                                    SemanticColor::Primary
                                } else {
                                    SemanticColor::SurfaceElevatedForeground
                                },
                            )
                            .cursor(if is_disabled {
                                CursorStyle::OperationNotAllowed
                            } else {
                                CursorStyle::PointingHand
                            });
                        row = match &item_renderer {
                            Some(renderer) => row.child(div().flex_1().child(renderer(
                                value,
                                label,
                                index,
                                is_selected,
                                is_highlighted,
                            ))),
                            None => row
                                .child(row_label(label.clone()))
                                .child(div().child(if is_selected { "✓" } else { "" })),
                        };
                        if is_highlighted {
                            row = row.bg(colors.get(SemanticColor::Muted));
                        }
                        if !is_disabled && let Some(handler) = &on_change_row {
                            let option_value = value.clone();
                            let handler = handler.clone();
                            let current = values_now.clone();
                            let options_snapshot = options.clone();
                            let hover_bg = colors.get(SemanticColor::Muted);
                            row = row
                                .on_click(move |_event, window, cx| {
                                    handler(
                                        toggled(
                                            &options_snapshot,
                                            &current,
                                            &option_value,
                                            max_selections,
                                        ),
                                        window,
                                        cx,
                                    );
                                })
                                .hover(move |style| style.bg(hover_bg));
                        }
                        let mut option_info = AccessibilityInfo::for_role(SemanticRole::Option);
                        option_info.name = Some(label.clone());
                        option_info.selected = Some(is_selected);
                        option_info.disabled = is_disabled;
                        let option_handler: crate::semantic_actions::SemanticActionHandler = {
                            let handler = on_change_row.clone();
                            let semantic_value = value.clone();
                            let current = values_now.clone();
                            let options_snapshot = options.clone();
                            Rc::new(move |action, _bounds, window, cx| {
                                use crate::semantic_actions::SemanticAction;
                                match action {
                                    SemanticAction::Select
                                    | SemanticAction::Invoke
                                    | SemanticAction::Toggle
                                    | SemanticAction::AddToSelection
                                    | SemanticAction::RemoveFromSelection => {}
                                    _ => {
                                        return Err(
                                            crate::semantic_actions::ActionError::Unsupported,
                                        );
                                    }
                                }
                                let Some(handler) = &handler else {
                                    return Err(crate::semantic_actions::ActionError::Unsupported);
                                };
                                handler(
                                    toggled(
                                        &options_snapshot,
                                        &current,
                                        &semantic_value,
                                        max_selections,
                                    ),
                                    window,
                                    cx,
                                );
                                Ok(())
                            })
                        };
                        crate::accessibility::wrap_accessible_with_actions(
                            row.into_any_element(),
                            option_info,
                            None,
                            option_handler,
                        )
                    };
                    let measure = entries
                        .iter()
                        .position(|entry| matches!(entry, PanelEntry::Option(_)))
                        .unwrap_or(0);
                    let rows = entries.clone();
                    PanelList::new(
                        (select_id.clone(), "list"),
                        entries.len(),
                        measure,
                        list_max_height(theme),
                        move |range, _window, _cx| rows[range].iter().map(&render_entry).collect(),
                    )
                    .scroll_to(scroll_target(&entries, highlight_now))
                    .into_any_element()
                };
                let panel = div()
                    .id((select_id.clone(), "panel"))
                    .flex()
                    .flex_col()
                    .w(ctx
                        .trigger_width
                        .unwrap_or_else(|| tokens.control_height(ControlSize::Md) * 4.0))
                    .max_h(tokens.spacing(64.0))
                    .rounded_token(tokens, Radius::Md)
                    .border_1()
                    .border_color(colors.get(SemanticColor::Border))
                    .bg(colors.get(SemanticColor::SurfaceElevated))
                    .shadow_theme(theme, ShadowLevel::Lg)
                    .p(tokens.spacing(1.0))
                    .child(content);
                let mut element = list_box(panel.into_any_element(), options.len(), true);
                if ctx.opacity < 0.999 {
                    element = div().opacity(ctx.opacity).child(element).into_any_element();
                }
                element
            },
        );
        let mut overlay_cfg = self.overlay;
        let mut dismiss_cfg = self.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut overlay_cfg, &mut dismiss_cfg);
        let on_open_for_layer = self.on_open_change.clone();
        let on_open_layer: crate::components::overlay_layer::OpenChangeHandler =
            Rc::new(move |open_now, _reason, window, cx| {
                if let Some(handler) = &on_open_for_layer {
                    handler(open_now, window, cx);
                }
            });
        let layer = crate::components::overlay_layer::AnchoredLayer::new(
            trigger.into_any_element(),
            builder,
            overlay_cfg,
            dismiss_cfg,
            crate::overlay::OverlayKind::Menu,
            crate::components::overlay_layer::LayerMode::Anchored,
        )
        .controlled(Some(open), Some(on_open_layer))
        .trigger_mode(crate::components::overlay_layer::TriggerMode::Click)
        .trigger_focus(self.focus_handle.clone())
        .id_hint(Some(self.id.clone()))
        .theme(comp_theme.clone())
        .stack_name("multi-select")
        .exit_duration(
            motion_cfg
                .and_then(|(config, _trigger)| config.total_duration())
                .unwrap_or(std::time::Duration::from_millis(100)),
        );
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = self.on_open_change.clone();
            let trigger_behavior =
                crate::interaction::OverlayTriggerBehavior::controlled(open).disabled(disabled);
            Rc::new(move |action, _bounds, window, cx| {
                let Some(handler) = &handler else {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                };
                let mut behavior = trigger_behavior;
                let next = behavior.handle_action(action)?;
                handler(next, window, cx);
                Ok(())
            })
        };
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                layer.into_any_element(),
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}
