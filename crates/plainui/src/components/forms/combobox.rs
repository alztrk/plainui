//! Combobox: an editable combo box — a caller-supplied text-input
//! entity ([`TextInputState`]) plus a filtered dropdown list panel,
//! built on the shared [`AnchoredLayer`](crate::components::overlay_layer::AnchoredLayer)
//! machinery and the same controlled `open` / `on_open_change` /
//! `highlighted` props as [`Select`](crate::components::forms::select::Select).
//!
//! The text entity is created by the owner (entities need a `cx`,
//! which builders do not have), mirroring `PropertyGrid`'s text
//! editors and `NumberInputState`'s wrapped entity:
//! `cx.new(|cx| TextInputState::new(cx).placeholder("…"))`.
//!
//! Reading the query text: `into_element` and the overlay content
//! builder are both `cx`-less, so the current entity text cannot be
//! read there. Instead the layer is wrapped in [`EntityTextSync`],
//! a thin element (modelled on `FocusWatcher`) whose
//! `request_layout` runs *before* the child's on the same frame and
//! copies `entity.read(cx).value()` into a shared mirror cell that
//! the panel builder reads. Keyboard handlers (which do have a
//! `cx`) read the entity directly. This is the same constraint
//! `NumberInputState` solves by being an entity with `Render`;
//! here the wrapper element provides the one `cx`-bearing moment
//! per frame that a builder-owned component has.
//!
//! Keyboard (captured on the trigger row, like `NumberInput`'s
//! steppers, so the entity keeps its own editing keys): Down/Up
//! open and move the highlight (wrapping), typing/backspace opens
//! the panel, Escape closes. Enter resolves in this order:
//! (1) the explicitly highlighted filtered option, (2) an option
//! whose label exactly matches the query (case-insensitive),
//! (3) when `allow_custom` is set, a free-text commit through
//! `on_change_custom`, (4) the first filtered option. Picking an
//! option writes its label back into the text entity.
//!
//! Open/highlight state is controlled (owner props), exactly like
//! `Select`: handlers only *request* changes.

use super::text_input::TextInputState;
use crate::accessibility::{AccessibilityInfo, SemanticRole};
use crate::components::forms::virtual_panel::{
    PanelEntry, PanelList, empty_row, header_row, list_box, list_max_height, row_label,
    scroll_target,
};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{
    AnyElement, App, Bounds, CursorStyle, Element, ElementId, Entity, GlobalElementId,
    InspectorElementId, InteractiveElement, IntoElement, KeyDownEvent, LayoutId, ParentElement,
    Pixels, StatefulInteractiveElement, Styled, Window, div,
};
use std::cell::RefCell;
use std::rc::Rc;

/// Change handler receiving the newly selected value.
pub type ComboboxChangeHandler<V> = Rc<dyn Fn(V, &mut Window, &mut App) + 'static>;
/// Free-text commit handler receiving the typed query.
pub type ComboboxCustomHandler = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;
/// Open-state handler receiving the new open value.
pub type ComboboxOpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Highlight-change handler receiving the new index *within the
/// currently filtered list*.
pub type ComboboxHighlightHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;
/// Custom trigger-content renderer: `(input_entity, open, disabled)`.
/// Cx-less because `IntoElement::into_element` has no
/// `Window`/`App`. Replaces the input+chevron content *inside* the
/// trigger row (key capture and styles stay); the renderer **must**
/// render the handed entity or editing stops working, and should
/// provide its own toggle affordance if wanted (typing still opens).
pub type ComboboxTriggerRenderer =
    Rc<dyn Fn(&Entity<TextInputState>, bool, bool) -> AnyElement + 'static>;
/// Custom option-row content renderer: `(value, label, index,
/// selected, highlighted)` where `index` is into `options`.
/// Cx-less because the panel builder only receives a
/// `LayerContext`. Replaces the row label+checkmark; the row
/// chrome, click handling and accessibility `Option` node
/// (name = label) stay.
pub type ComboboxOptionRenderer<V> =
    Rc<dyn Fn(&V, &str, usize, bool, bool) -> AnyElement + 'static>;

/// Shared uncontrolled value state for [`Combobox::uncontrolled`]
/// (mirrors `SelectHandle`).
#[derive(Debug)]
pub struct ComboboxHandle<V>(pub Rc<RefCell<Option<V>>>);

impl<V: Clone> ComboboxHandle<V> {
    /// New handle holding `value`.
    #[must_use]
    pub fn new(value: Option<V>) -> ComboboxHandle<V> {
        ComboboxHandle(Rc::new(RefCell::new(value)))
    }

    /// Current selected value.
    #[must_use]
    pub fn get(&self) -> Option<V> {
        self.0.borrow().clone()
    }

    /// Set the selected value.
    pub fn set(&self, value: Option<V>) {
        *self.0.borrow_mut() = value;
    }
}

impl<V: Clone> Clone for ComboboxHandle<V> {
    fn clone(&self) -> Self {
        ComboboxHandle(self.0.clone())
    }
}

/// Reusable combobox defaults (static data only; callbacks and
/// runtime state stay on the builder).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ComboboxConfig {
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Allow free-text commits on Enter.
    pub allow_custom: Option<bool>,
    /// Placeholder shown by the panel when nothing matches.
    pub empty_text: Option<&'static str>,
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

impl ComboboxConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> ComboboxConfig {
        ComboboxConfig {
            disabled: None,
            allow_custom: None,
            empty_text: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> ComboboxConfig {
        self.disabled = Some(value);
        self
    }

    /// Set `allow_custom`.
    #[must_use]
    pub const fn allow_custom(mut self, value: bool) -> ComboboxConfig {
        self.allow_custom = Some(value);
        self
    }

    /// Set the empty-panel text.
    #[must_use]
    pub const fn empty_text(mut self, value: &'static str) -> ComboboxConfig {
        self.empty_text = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> ComboboxConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> ComboboxConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> ComboboxConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> ComboboxConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> ComboboxConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> ComboboxConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for ComboboxConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for ComboboxConfig {
    fn merged(self, other: ComboboxConfig) -> ComboboxConfig {
        ComboboxConfig {
            disabled: other.disabled.or(self.disabled),
            allow_custom: other.allow_custom.or(self.allow_custom),
            empty_text: other.empty_text.or(self.empty_text),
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

/// Indices (into `options`) whose label contains `query`
/// (case-insensitive; empty query matches all) and which are not
/// disabled.
fn filtered_indices<V: PartialEq>(
    options: &[(V, gpui::SharedString)],
    disabled_values: &[V],
    query: &str,
) -> Vec<usize> {
    let needle = query.to_lowercase();
    options
        .iter()
        .enumerate()
        .filter(|(_index, (value, label))| {
            !disabled_values.contains(value)
                && (needle.is_empty() || label.to_lowercase().contains(&needle))
        })
        .map(|(index, _label)| index)
        .collect()
}

/// Highlighted position within `filtered`: the explicit highlight
/// when in range, else the selected option, else the first match.
fn effective_highlight<V: PartialEq>(
    options: &[(V, gpui::SharedString)],
    filtered: &[usize],
    highlighted: Option<usize>,
    value: Option<&V>,
) -> usize {
    highlighted
        .filter(|index| *index < filtered.len())
        .unwrap_or_else(|| {
            filtered
                .iter()
                .position(|&index| Some(&options[index].0) == value)
                .unwrap_or(0)
        })
}

/// Write `text` into the entity (selection to end, notifies).
pub(crate) fn write_back(input: &Entity<TextInputState>, text: &str, cx: &mut App) {
    let text = text.to_string();
    input.update(cx, |state, inner_cx| {
        if state.set_value(text) {
            inner_cx.notify();
        }
    });
}

/// Thin element wrapper that mirrors a text entity's current value
/// into a shared cell during `request_layout` — before the wrapped
/// `AnchoredLayer` invokes its (cx-less) content builder on the
/// same frame. See the module docs.
pub(crate) struct EntityTextSync {
    child: AnyElement,
    input: Entity<TextInputState>,
    mirror: Rc<RefCell<String>>,
    id_hint: Option<ElementId>,
}

impl EntityTextSync {
    /// Wrap `child`, mirroring `input`'s text into `mirror` first.
    #[must_use]
    pub fn new(
        child: AnyElement,
        input: Entity<TextInputState>,
        mirror: Rc<RefCell<String>>,
        id_hint: Option<ElementId>,
    ) -> EntityTextSync {
        EntityTextSync {
            child,
            input,
            mirror,
            id_hint,
        }
    }
}

impl Element for EntityTextSync {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id_hint.clone()
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        *self.mirror.borrow_mut() = self.input.read(cx).value().to_string();
        let child_layout = self.child.request_layout(window, cx);
        let style = gpui::Style {
            position: gpui::Position::Relative,
            display: gpui::Display::Flex,
            ..gpui::Style::default()
        };
        let layout_id = window.request_layout(style, [child_layout], cx);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

/// Editable combo box: text entity + filtered dropdown panel.
pub struct Combobox<V> {
    id: ElementId,
    theme: Option<Theme>,
    value: Option<V>,
    handle: Option<ComboboxHandle<V>>,
    input: Entity<TextInputState>,
    options: Vec<(V, gpui::SharedString)>,
    open: bool,
    disabled: bool,
    disabled_values: Vec<V>,
    allow_custom: bool,
    empty_text: gpui::SharedString,
    highlighted: Option<usize>,
    on_change: Option<ComboboxChangeHandler<V>>,
    on_change_custom: Option<ComboboxCustomHandler>,
    on_open_change: Option<ComboboxOpenHandler>,
    on_highlight_change: Option<ComboboxHighlightHandler>,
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
    groups: Vec<crate::components::forms::select::SelectGroup<V>>,
    trigger_renderer: Option<ComboboxTriggerRenderer>,
    item_renderer: Option<ComboboxOptionRenderer<V>>,
}

impl<V> std::fmt::Debug for Combobox<V>
where
    V: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Combobox")
            .field("value", &self.value)
            .field("options", &self.options.len())
            .field("open", &self.open)
            .field("disabled", &self.disabled)
            .field("allow_custom", &self.allow_custom)
            .finish_non_exhaustive()
    }
}

impl<V> Combobox<V> {
    /// New combobox. `value` is the current selection (or `None`);
    /// `input` is the owner-created text entity that holds the
    /// editable query text.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        value: Option<V>,
        input: Entity<TextInputState>,
    ) -> Combobox<V> {
        (Combobox {
            id: id.into(),
            theme: None,
            value,
            handle: None,
            input,
            options: Vec::new(),
            open: false,
            disabled: false,
            disabled_values: Vec::new(),
            allow_custom: false,
            empty_text: "No matches".into(),
            highlighted: None,
            on_change: None,
            on_change_custom: None,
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
            groups: Vec::new(),
            trigger_renderer: None,
            item_renderer: None,
        })
        .config((*crate::config::current().combobox).clone())
    }

    /// Uncontrolled combobox backed by a shared [`ComboboxHandle`]:
    /// selection writes through the handle (and still fires
    /// `on_change` when set); open/highlight state remains
    /// builder-owned props as with [`Combobox::new`]. Note the
    /// entity's text is authoritative for the query — seed it with
    /// `initial_value(..)` if it should start at the selection.
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        handle: ComboboxHandle<V>,
        input: Entity<TextInputState>,
    ) -> Combobox<V>
    where
        V: Clone,
    {
        let value = handle.get();
        let mut combo = Combobox::new(id, value, input);
        combo.handle = Some(handle);
        combo
    }

    /// Apply a reusable [`ComboboxConfig`]: only set fields are
    /// applied; later builders override the config. Constructors
    /// auto-apply the active global/scoped config (precedence:
    /// built-in defaults → global/scoped config → explicit
    /// `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: ComboboxConfig) -> Combobox<V> {
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.allow_custom {
            self.allow_custom = v;
        }
        if let Some(v) = config.empty_text {
            self.empty_text = v.into();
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

    /// Leading slot element (before the text entity in the trigger row).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> Combobox<V> {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Trailing slot element (after the text entity, before the chevron).
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> Combobox<V> {
        self.trailing_slot = Some(element.into_any_element());
        self
    }

    /// Custom trigger-content renderer
    /// (see [`ComboboxTriggerRenderer`]). When set, it replaces the
    /// input+chevron content inside the trigger row and the
    /// leading/trailing slots are ignored; render the handed entity.
    #[must_use]
    pub fn trigger_renderer(
        mut self,
        renderer: impl Fn(&Entity<TextInputState>, bool, bool) -> AnyElement + 'static,
    ) -> Combobox<V> {
        self.trigger_renderer = Some(Rc::new(renderer));
        self
    }

    /// Custom option-row content renderer
    /// (see [`ComboboxOptionRenderer`]). The panel is
    /// virtualized, so every row takes the first row's height.
    #[must_use]
    pub fn item_renderer(
        mut self,
        renderer: impl Fn(&V, &str, usize, bool, bool) -> AnyElement + 'static,
    ) -> Combobox<V> {
        self.item_renderer = Some(Rc::new(renderer));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Combobox<V> {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides (merged over the component variant;
    /// applied to the trigger row around the text entity).
    #[must_use]
    pub fn style(mut self, style: Style) -> Combobox<V> {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Combobox<V> {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Combobox<V> {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Disabled-state style overrides.
    #[must_use]
    pub fn disabled_style(mut self, style: Style) -> Combobox<V> {
        self.styles.disabled = self.styles.disabled.merge(style);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> Combobox<V> {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Combobox<V> {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Combobox<V> {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Add an option.
    #[must_use]
    /// Labelled option group (sticky header row in the popup).
    /// Headers track the filtered list, so a group whose options
    /// are all filtered out shows no header.
    pub fn group(mut self, label: impl Into<gpui::SharedString>, values: Vec<V>) -> Combobox<V> {
        self.groups
            .push(crate::components::forms::select::SelectGroup::new(
                label, values,
            ));
        self
    }

    /// Disabled variant of [`Self::group`]: like
    /// `disabled_option`, disabled values are excluded from the
    /// filtered popup list.
    #[must_use]
    pub fn disabled_group(
        mut self,
        label: impl Into<gpui::SharedString>,
        values: Vec<V>,
    ) -> Combobox<V> {
        self.groups
            .push(crate::components::forms::select::SelectGroup::disabled(
                label, values,
            ));
        self
    }

    /// Add a single option.
    #[must_use]
    pub fn option(mut self, value: V, label: impl Into<gpui::SharedString>) -> Combobox<V> {
        self.options.push((value, label.into()));
        self
    }

    /// Add several options at once.
    #[must_use]
    pub fn options(
        mut self,
        options: impl IntoIterator<Item = (V, gpui::SharedString)>,
    ) -> Combobox<V> {
        self.options.extend(options);
        self
    }

    /// Mark one option value as disabled (filtered out of keyboard
    /// navigation and not clickable).
    #[must_use]
    pub fn disabled_option(mut self, value: V) -> Combobox<V> {
        self.disabled_values.push(value);
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> Combobox<V> {
        self.open = open;
        self
    }

    /// Disabled state (entity stays editable-looking but keyboard
    /// and chevron activation are inert; disable the entity itself
    /// via its own `disabled(..)` for full inertness).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Combobox<V> {
        self.disabled = disabled;
        self
    }

    /// Allow free-text commits: Enter with a query that matches no
    /// option fires `on_change_custom` (see module docs for the
    /// full Enter priority order).
    #[must_use]
    pub fn allow_custom(mut self, allow: bool) -> Combobox<V> {
        self.allow_custom = allow;
        self
    }

    /// Text shown in the panel when no option matches the query.
    #[must_use]
    pub fn empty_text(mut self, text: impl Into<gpui::SharedString>) -> Combobox<V> {
        self.empty_text = text.into();
        self
    }

    /// Controlled keyboard highlight index *within the currently
    /// filtered list* (`None` = selected option, else first match).
    #[must_use]
    pub fn highlighted(mut self, highlighted: Option<usize>) -> Combobox<V> {
        self.highlighted = highlighted;
        self
    }

    /// Selection handler (option picks; also fired via keyboard).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(V, &mut Window, &mut App) + 'static,
    ) -> Combobox<V> {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Free-text commit handler (only with [`Combobox::allow_custom`]).
    #[must_use]
    pub fn on_change_custom(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> Combobox<V> {
        self.on_change_custom = Some(Rc::new(handler));
        self
    }

    /// Open-state handler (controlled `open`).
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Combobox<V> {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Highlight-change handler (keyboard navigation; index within
    /// the filtered list).
    #[must_use]
    pub fn on_highlight_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Combobox<V> {
        self.on_highlight_change = Some(Rc::new(handler));
        self
    }

    /// Popup placement/collision configuration.
    #[must_use]
    pub fn overlay(mut self, overlay: crate::overlay::OverlayConfig) -> Combobox<V> {
        self.overlay = overlay;
        self
    }

    /// Preferred popup placement.
    #[must_use]
    pub fn placement(mut self, placement: crate::overlay::OverlayPlacement) -> Combobox<V> {
        self.overlay = self.overlay.preferred(placement);
        self
    }

    /// Popup dismissal behaviour.
    #[must_use]
    pub fn dismiss(mut self, dismiss: crate::overlay::DismissConfig) -> Combobox<V> {
        self.dismiss = dismiss;
        self
    }
}

impl<V> IntoElement for Combobox<V>
where
    V: PartialEq + Clone + 'static,
{
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // trigger + panel assembly in one pass
    fn into_element(mut self) -> AnyElement {
        for group in &self.groups {
            if group.disabled {
                self.disabled_values.extend(group.values.iter().cloned());
            }
        }
        // Uncontrolled: effective value reads from the handle and
        // selections write through it (before the user handler).
        if let Some(handle) = &self.handle {
            self.value = handle.get();
            let original = self.on_change.take();
            let handle = handle.clone();
            self.on_change = Some(Rc::new(move |value, window, cx| {
                handle.set(Some(value.clone()));
                if let Some(handler) = &original {
                    handler(value, window, cx);
                }
            }));
        }
        let comp_id = self.id.clone();
        let mut a11y_info = self.accessibility.clone();
        a11y_info.expanded = Some(self.open);
        a11y_info.disabled = self.disabled;
        if let Some(value) = &self.value
            && let Some((_v, label)) = self.options.iter().find(|(v, _l)| v == value)
        {
            a11y_info.value_text = Some(label.clone());
        }
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let comp_theme = self.theme.clone();
        let input = self.input.clone();
        let mirror: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
        let open = self.open;
        let disabled = self.disabled;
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

        // --- Trigger row: text entity + chevron toggle. ---
        let options_snapshot: Vec<(V, gpui::SharedString)> = self.options.clone();
        let disabled_snapshot = self.disabled_values.clone();
        let highlighted_now = self.highlighted;
        let value_key = self.value.clone();
        let allow_custom = self.allow_custom;
        let on_change_key = self.on_change.clone();
        let on_custom_key = self.on_change_custom.clone();
        let on_open_key = self.on_open_change.clone();
        let on_highlight_key = self.on_highlight_change.clone();
        let mirror_key = mirror.clone();
        let input_key = input.clone();
        let mut trigger_row = div()
            .id(self.id.clone())
            .w_full()
            .min_w(tokens.control_height(ControlSize::Md) * 4.0)
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .capture_key_down(move |event: &KeyDownEvent, window, cx| {
                if disabled {
                    return;
                }
                let query = input_key.read(cx).value().to_string();
                let filtered = filtered_indices(&options_snapshot, &disabled_snapshot, &query);
                let request_open = |window: &mut Window, cx: &mut App| {
                    if !open && let Some(handler) = &on_open_key {
                        handler(true, window, cx);
                    }
                };
                match event.keystroke.key.as_str() {
                    "down" | "up" => {
                        cx.stop_propagation();
                        if filtered.is_empty() {
                            request_open(window, cx);
                            return;
                        }
                        // Start from the highlight the panel shows.
                        let current = effective_highlight(
                            &options_snapshot,
                            &filtered,
                            highlighted_now,
                            value_key.as_ref(),
                        );
                        let next = if event.keystroke.key.as_str() == "down" {
                            (current + 1) % filtered.len()
                        } else {
                            (current + filtered.len() - 1) % filtered.len()
                        };
                        if let Some(handler) = &on_highlight_key {
                            handler(next, window, cx);
                        }
                        request_open(window, cx);
                    }
                    "escape" => {
                        if open {
                            cx.stop_propagation();
                            if let Some(handler) = &on_open_key {
                                handler(false, window, cx);
                            }
                        }
                    }
                    "enter" => {
                        // Priority: highlighted → exact label →
                        // custom (allow_custom) → first filtered.
                        let picked = highlighted_now
                            .and_then(|index| filtered.get(index).copied())
                            .or_else(|| {
                                let needle = query.trim().to_lowercase();
                                if needle.is_empty() {
                                    None
                                } else {
                                    filtered.iter().copied().find(|&index| {
                                        options_snapshot[index].1.to_lowercase() == needle
                                    })
                                }
                            });
                        if let Some(index) = picked {
                            let (value, label) = &options_snapshot[index];
                            let label = label.to_string();
                            write_back(&input_key, &label, cx);
                            *mirror_key.borrow_mut() = label;
                            if let Some(handler) = &on_change_key {
                                handler(value.clone(), window, cx);
                            }
                            if let Some(handler) = &on_open_key {
                                handler(false, window, cx);
                            }
                            cx.stop_propagation();
                        } else if allow_custom && !query.trim().is_empty() {
                            if let Some(handler) = &on_custom_key {
                                handler(query.clone(), window, cx);
                            }
                            if let Some(handler) = &on_open_key {
                                handler(false, window, cx);
                            }
                            cx.stop_propagation();
                        } else if let Some(&index) = filtered.first() {
                            let (value, label) = &options_snapshot[index];
                            let label = label.to_string();
                            write_back(&input_key, &label, cx);
                            *mirror_key.borrow_mut() = label;
                            if let Some(handler) = &on_change_key {
                                handler(value.clone(), window, cx);
                            }
                            if let Some(handler) = &on_open_key {
                                handler(false, window, cx);
                            }
                            cx.stop_propagation();
                        }
                    }
                    key if key.chars().count() == 1 || key == "backspace" || key == "space" => {
                        request_open(window, cx);
                    }
                    _ => {}
                }
            });
        let on_open_toggle = self.on_open_change.clone();
        let chevron_open = open;
        trigger_row = match &self.trigger_renderer {
            Some(renderer) => trigger_row.child(renderer(&input, open, disabled)),
            None => trigger_row
                .children(leading_el)
                .child(div().flex_1().child(input.clone()))
                .children(trailing_el)
                .child(
                    div()
                        .id((self.id.clone(), "toggle"))
                        .cursor(if disabled {
                            CursorStyle::OperationNotAllowed
                        } else {
                            CursorStyle::PointingHand
                        })
                        .child(
                            div()
                                .typography_token(
                                    tokens,
                                    TextSize::Sm,
                                    Weight::Normal,
                                    LineHeight::Snug,
                                )
                                .text_color(colors.get(SemanticColor::MutedForeground))
                                .child(if chevron_open {
                                    crate::icons::Icon::semantic(
                                        crate::icons::SemanticIcon::ChevronUp,
                                    )
                                    .size(f32::from(tokens.icon_size(crate::tokens::IconSize::Sm)))
                                    .into_any_element()
                                } else {
                                    crate::icons::Icon::semantic(
                                        crate::icons::SemanticIcon::ChevronDown,
                                    )
                                    .size(f32::from(tokens.icon_size(crate::tokens::IconSize::Sm)))
                                    .into_any_element()
                                }),
                        )
                        .on_click(move |_event, window, cx| {
                            if disabled {
                                return;
                            }
                            if let Some(handler) = &on_open_toggle {
                                handler(!chevron_open, window, cx);
                            }
                        }),
                ),
        };
        let trigger = self.styles.apply_all(trigger_row, &theme, disabled);

        // --- Panel (builder is cx-less: reads the mirror cell). ---
        let options = Rc::new(std::mem::take(&mut self.options));
        let disabled_values = self.disabled_values.clone();
        let value_now = self.value.clone();
        let highlight_prop = self.highlighted;
        let select_id = self.id.clone();
        let empty_text = self.empty_text.clone();
        let on_change_row = self.on_change.clone();
        let item_renderer = self.item_renderer.clone();
        let groups_rows = self.groups.clone();
        let input_row = input.clone();
        let mirror_row = mirror.clone();
        let builder: crate::components::overlay_layer::OverlayContentBuilder = Rc::new(
            move |ctx: &crate::components::overlay_layer::LayerContext| {
                let theme = &ctx.theme;
                let tokens = &theme.tokens;
                let colors = &theme.colors;
                let query = mirror_row.borrow().clone();
                let filtered = filtered_indices(&options, &disabled_values, &query);
                let effective =
                    effective_highlight(&options, &filtered, highlight_prop, value_now.as_ref());
                let content = if filtered.is_empty() {
                    empty_row(theme, empty_text.clone())
                } else {
                    // Group headers precede the first match of each group.
                    let mut shown_groups: Vec<usize> = Vec::new();
                    let mut entries: Vec<PanelEntry> = Vec::with_capacity(filtered.len());
                    for &index in &filtered {
                        if let Some(group_pos) = groups_rows
                            .iter()
                            .position(|group| group.values.contains(&options[index].0))
                            && !shown_groups.contains(&group_pos)
                        {
                            shown_groups.push(group_pos);
                            entries.push(PanelEntry::Header(groups_rows[group_pos].label.clone()));
                        }
                        entries.push(PanelEntry::Option(index));
                    }
                    let entries = Rc::new(entries);
                    let highlighted_index = filtered[effective];
                    let target = scroll_target(&entries, highlighted_index);
                    let row_theme = theme.clone();
                    let options = options.clone();
                    let value_now = value_now.clone();
                    let select_id_row = select_id.clone();
                    let on_change_row = on_change_row.clone();
                    let item_renderer = item_renderer.clone();
                    let input_row = input_row.clone();
                    let mirror_row = mirror_row.clone();
                    let actions = ctx.actions.clone();
                    let render_entry = move |entry: &PanelEntry| -> AnyElement {
                        let theme = &row_theme;
                        let index = match entry {
                            PanelEntry::Header(label) => return header_row(theme, label.clone()),
                            PanelEntry::Option(index) => *index,
                        };
                        let tokens = &theme.tokens;
                        let colors = &theme.colors;
                        let (value, label) = &options[index];
                        let is_selected = Some(value) == value_now.as_ref();
                        let is_highlighted = index == highlighted_index;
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
                                if is_selected {
                                    SemanticColor::Primary
                                } else {
                                    SemanticColor::SurfaceElevatedForeground
                                },
                            )
                            .cursor(CursorStyle::PointingHand);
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
                        {
                            let option_value = value.clone();
                            let label_text = label.to_string();
                            let handler = on_change_row.clone();
                            let actions = actions.clone();
                            let pick_input = input_row.clone();
                            let pick_mirror = mirror_row.clone();
                            let hover_bg = colors.get(SemanticColor::Muted);
                            row = row
                                .on_click(move |_event, window, cx| {
                                    write_back(&pick_input, &label_text, cx);
                                    (*pick_mirror.borrow_mut()).clone_from(&label_text);
                                    if let Some(handler) = &handler {
                                        handler(option_value.clone(), window, cx);
                                    }
                                    // actions.close also forwards to
                                    // on_open_change via the layer.
                                    actions.close(
                                        window,
                                        cx,
                                        crate::overlay::DismissReason::ActionSelected,
                                    );
                                })
                                .hover(move |style| style.bg(hover_bg));
                        }
                        let mut option_info = AccessibilityInfo::for_role(SemanticRole::Option);
                        option_info.name = Some(label.clone());
                        option_info.selected = Some(is_selected);
                        let option_handler: crate::semantic_actions::SemanticActionHandler = {
                            let handler = on_change_row.clone();
                            let semantic_value = value.clone();
                            let label_text = label.to_string();
                            let actions = actions.clone();
                            let pick_input = input_row.clone();
                            let pick_mirror = mirror_row.clone();
                            Rc::new(move |action, _bounds, window, cx| {
                                use crate::semantic_actions::SemanticAction;
                                match action {
                                    SemanticAction::Select | SemanticAction::Invoke => {}
                                    _ => {
                                        return Err(
                                            crate::semantic_actions::ActionError::Unsupported,
                                        );
                                    }
                                }
                                write_back(&pick_input, &label_text, cx);
                                (*pick_mirror.borrow_mut()).clone_from(&label_text);
                                let Some(handler) = &handler else {
                                    return Err(crate::semantic_actions::ActionError::Unsupported);
                                };
                                handler(semantic_value.clone(), window, cx);
                                actions.close(
                                    window,
                                    cx,
                                    crate::overlay::DismissReason::ActionSelected,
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
                    .scroll_to(target)
                    .query(query)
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
                let mut element = list_box(panel.into_any_element(), filtered.len(), false);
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
        .trigger_mode(crate::components::overlay_layer::TriggerMode::Programmatic)
        .id_hint(Some(self.id.clone()))
        .theme(comp_theme.clone())
        .stack_name("combobox")
        .exit_duration(
            motion_cfg
                .and_then(|(config, _trigger)| config.total_duration())
                .unwrap_or(std::time::Duration::from_millis(100)),
        );
        let synced = EntityTextSync::new(
            layer.into_any_element(),
            input,
            mirror,
            Some(self.id.clone()),
        )
        .into_any_element();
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
                synced,
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            None,
            semantic_handler,
        )
    }
}
