//! builder (split from `select.rs`; see the parent module docs).

use crate::components::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::style::{Style, StyleProps};
use crate::theme::Theme;
use gpui::{AnyElement, App, ElementId, FocusHandle, IntoElement, Window};
use std::rc::Rc;

use super::config::*;
use super::*;

/// Shared uncontrolled value state for [`Select::uncontrolled`].
#[derive(Debug)]
pub struct SelectHandle<V>(pub Rc<std::cell::RefCell<Option<V>>>);

impl<V: Clone> SelectHandle<V> {
    /// New handle holding `value`.
    #[must_use]
    pub fn new(value: Option<V>) -> SelectHandle<V> {
        SelectHandle(Rc::new(std::cell::RefCell::new(value)))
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

impl<V: Clone> Clone for SelectHandle<V> {
    fn clone(&self) -> Self {
        SelectHandle(self.0.clone())
    }
}

/// A labelled group of already-registered option values,
/// rendered with a header row in the popup (see
/// [`Select::group`]).
#[derive(Clone, Debug)]
pub struct SelectGroup<V> {
    /// Header text shown above the group's first row.
    pub label: gpui::SharedString,
    /// Option values belonging to the group (matched by value).
    pub values: Vec<V>,
    /// Disabled groups render muted and their options are
    /// unselectable (merged into the disabled set at render).
    pub disabled: bool,
}

impl<V> SelectGroup<V> {
    /// New enabled group.
    #[must_use]
    pub fn new(label: impl Into<gpui::SharedString>, values: Vec<V>) -> SelectGroup<V> {
        SelectGroup {
            label: label.into(),
            values,
            disabled: false,
        }
    }

    /// New disabled group.
    #[must_use]
    pub fn disabled(label: impl Into<gpui::SharedString>, values: Vec<V>) -> SelectGroup<V> {
        SelectGroup {
            label: label.into(),
            values,
            disabled: true,
        }
    }
}

/// Controlled select dropdown.
#[allow(clippy::struct_excessive_bools)] // open/disabled/wrap-navigation/typeahead are independent states
pub struct Select<V> {
    pub(super) id: ElementId,
    pub(super) theme: Option<Theme>,
    pub(super) value: Option<V>,
    pub(super) handle: Option<SelectHandle<V>>,
    pub(super) placeholder: gpui::SharedString,
    pub(super) options: Vec<(V, gpui::SharedString)>,
    pub(super) empty_text: gpui::SharedString,
    pub(super) open: bool,
    pub(super) disabled: bool,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) on_change: Option<SelectHandler<V>>,
    pub(super) on_open_change: Option<OpenHandler>,
    pub(super) highlighted: Option<usize>,
    pub(super) on_highlight_change: Option<HighlightHandler>,
    pub(super) tooltip: Option<TooltipSpec>,
    pub(super) styles: StyleProps,
    pub(super) leading_slot: Option<AnyElement>,
    pub(super) trailing_slot: Option<AnyElement>,
    pub(super) trigger_renderer: Option<super::SelectTriggerRenderer>,
    pub(super) item_renderer: Option<super::SelectOptionRenderer<V>>,
    pub(super) on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    pub(super) effect: Option<crate::effects::EffectConfig>,
    pub(super) accessibility: crate::accessibility::AccessibilityInfo,
    pub(super) overlay: crate::overlay::OverlayConfig,
    pub(super) dismiss: crate::overlay::DismissConfig,
    pub(super) disabled_values: Vec<V>,
    pub(super) groups: Vec<SelectGroup<V>>,
    pub(super) peer_id: Option<String>,
    pub(super) wrap_navigation: bool,
    pub(super) typeahead_enabled: bool,
}

impl<V> std::fmt::Debug for Select<V>
where
    V: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Select")
            .field("value", &self.value)
            .field("options", &self.options.len())
            .field("open", &self.open)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl<V> Select<V> {
    /// New select. `value` is the current selection (or `None`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: Option<V>) -> Select<V> {
        let mut select = Select {
            id: id.into(),
            theme: None,
            value,
            handle: None,
            placeholder: "Select…".into(),
            options: Vec::new(),
            empty_text: "No options".into(),
            open: false,
            disabled: false,
            focus_handle: None,
            on_change: None,
            on_open_change: None,
            highlighted: None,
            on_highlight_change: None,
            tooltip: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::ComboBox,
            ),
            leading_slot: None,
            trailing_slot: None,
            trigger_renderer: None,
            item_renderer: None,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            motion: None,
            effect: None,
            overlay: crate::overlay::OverlayConfig::new()
                .preferred(crate::overlay::OverlayPlacement::BottomStart)
                .gap_px(4.0),
            dismiss: crate::overlay::DismissConfig::new(),
            disabled_values: Vec::new(),
            groups: Vec::new(),
            peer_id: None,
            wrap_navigation: true,
            typeahead_enabled: true,
        };
        let defaults = crate::config::current().select.clone();
        if let Some(placeholder) = defaults.placeholder {
            select.placeholder = placeholder.into();
        }
        if let Some(v) = defaults.disabled {
            select.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            select.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            select.effect = Some(*effect);
        }
        if defaults.overlay != crate::overlay::OverlayConfig::default() {
            select.overlay = defaults.overlay;
        }
        if defaults.dismiss != crate::overlay::DismissConfig::new() {
            select.dismiss = defaults.dismiss;
        }
        if let Some(preset) = crate::config::current().select_preset_name()
            && let Some(preset_config) = crate::config::current().select_named(preset)
        {
            select.overlay = preset_config.overlay;
            select.dismiss = preset_config.dismiss;
        }
        select.config((*crate::config::current().select).clone())
    }

    /// Uncontrolled select backed by a shared [`SelectHandle`]:
    /// selection writes through the handle (and still fires
    /// `on_change` when set); open/highlight state remains
    /// builder-owned props as with [`Select::new`].
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: SelectHandle<V>) -> Select<V>
    where
        V: Clone,
    {
        let value = handle.get();
        let mut select = Select::new(id, value);
        select.handle = Some(handle);
        select
    }

    /// Hover/focus tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> Select<V> {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> Select<V> {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Select<V> {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Select<V> {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Select<V> {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Select<V> {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Select<V> {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Select<V> {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Select<V> {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Select<V> {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Select<V> {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Select<V> {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-leave handler (suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Select<V> {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Apply a reusable [`SelectConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: SelectConfig) -> Select<V> {
        if let Some(v) = config.placeholder {
            self.placeholder = v.into();
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.tooltip {
            self.tooltip = Some(crate::components::tooltip::TooltipSpec::from_static(v));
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
    /// Mark one option value as disabled (skipped by keyboard, not clickable).
    #[must_use]
    pub fn disabled_option(mut self, value: V) -> Select<V> {
        self.disabled_values.push(value);
        self
    }

    /// Mark several option values as disabled.
    #[must_use]
    pub fn disabled_options(mut self, values: impl IntoIterator<Item = V>) -> Select<V> {
        self.disabled_values.extend(values);
        self
    }

    /// Popup placement/collision configuration.
    #[must_use]
    pub fn overlay(mut self, overlay: crate::overlay::OverlayConfig) -> Select<V> {
        self.overlay = overlay;
        self
    }

    /// Preferred popup placement.
    #[must_use]
    pub fn placement(mut self, placement: crate::overlay::OverlayPlacement) -> Select<V> {
        self.overlay = self.overlay.preferred(placement);
        self
    }

    /// Popup dismissal behaviour.
    #[must_use]
    pub fn dismiss(mut self, dismiss: crate::overlay::DismissConfig) -> Select<V> {
        self.dismiss = dismiss;
        self
    }

    /// Named preset from the active config (`[selects.<name>]`).
    #[must_use]
    pub fn preset(self, name: &str) -> Select<V> {
        match crate::config::current().select_named(name) {
            Some(config) => {
                let mut select = self;
                select.overlay = config.overlay;
                select.dismiss = config.dismiss;
                select
            }
            None => self,
        }
    }
    /// Leading slot element (icon/decoration before the selected label).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> Select<V> {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Trailing slot element (after the label, before the chevron).
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> Select<V> {
        self.trailing_slot = Some(element.into_any_element());
        self
    }

    /// Custom trigger-content renderer (see [`super::SelectTriggerRenderer`]).
    /// When set, it replaces the leading/label/trailing/chevron
    /// content inside the trigger chrome (focus, keyboard and panel
    /// anchoring are preserved); `.leading(..)`/`.trailing(..)` are
    /// then ignored.
    #[must_use]
    pub fn trigger_renderer(
        mut self,
        renderer: impl Fn(&str, bool, bool) -> AnyElement + 'static,
    ) -> Select<V> {
        self.trigger_renderer = Some(Rc::new(renderer));
        self
    }

    /// Custom option-row content renderer
    /// (see [`super::SelectOptionRenderer`]). The panel is
    /// virtualized, so every row takes the first row's height.
    /// Replaces each row's label+checkmark; the accessibility `Option` node still carries
    /// the option label as its name.
    #[must_use]
    pub fn item_renderer(
        mut self,
        renderer: impl Fn(&V, &str, usize, bool, bool) -> AnyElement + 'static,
    ) -> Select<V> {
        self.item_renderer = Some(Rc::new(renderer));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Select<V> {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Select<V> {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Select<V> {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Select<V> {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Select<V> {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> Select<V> {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Text shown in the panel when there are no options.
    #[must_use]
    pub fn empty_text(mut self, text: impl Into<gpui::SharedString>) -> Select<V> {
        self.empty_text = text.into();
        self
    }

    /// Placeholder shown with no selection.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<gpui::SharedString>) -> Select<V> {
        self.placeholder = placeholder.into();
        self
    }

    /// Add an option.
    #[must_use]
    /// Register a labelled group over already-added option
    /// values: a non-interactive header row appears above the
    /// group's first option in the popup. Values keep their
    /// flat order and indexes (keyboard/typeahead unchanged).
    pub fn group(mut self, label: impl Into<gpui::SharedString>, values: Vec<V>) -> Select<V> {
        self.groups.push(SelectGroup::new(label, values));
        self
    }

    /// Disabled variant of [`Self::group`]: header renders and
    /// the group's options are unselectable.
    #[must_use]
    pub fn disabled_group(
        mut self,
        label: impl Into<gpui::SharedString>,
        values: Vec<V>,
    ) -> Select<V> {
        self.groups.push(SelectGroup::disabled(label, values));
        self
    }

    /// Add a single option.
    #[must_use]
    pub fn option(mut self, value: V, label: impl Into<gpui::SharedString>) -> Select<V> {
        self.options.push((value, label.into()));
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> Select<V> {
        self.open = open;
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Select<V> {
        self.disabled = disabled;
        self
    }

    /// Behavioral variant: keyboard navigation wraps at the
    /// ends (default true, shared `SelectionBehavior`).
    #[must_use]
    pub fn wrap_navigation(mut self, wrap: bool) -> Select<V> {
        self.wrap_navigation = wrap;
        self
    }

    /// Behavioral variant: single-character typeahead
    /// (default true).
    #[must_use]
    pub fn typeahead(mut self, enabled: bool) -> Select<V> {
        self.typeahead_enabled = enabled;
        self
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`): wrap/disabled
    /// seed this select (later builders override).
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> Select<V> {
        if let Some(preset) = crate::config::current().behavior_preset_named(name) {
            if let Some(wrap) = preset.wrap {
                self.wrap_navigation = wrap;
            }
            if let Some(disabled) = preset.disabled {
                self.disabled = disabled;
            }
        }
        self
    }

    /// Automatic peer-state publishing id (open/selected/
    /// disabled published from trigger, keyboard, and option
    /// activation paths).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> Select<V> {
        self.peer_id = Some(id.into());
        self
    }

    /// Focus handle enabling keyboard open/navigation/selection.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Select<V> {
        self.focus_handle = Some(handle);
        self
    }

    /// Selection handler.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(V, &mut Window, &mut App) + 'static) -> Select<V> {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Controlled keyboard highlight index (`None` = selected option).
    #[must_use]
    pub fn highlighted(mut self, highlighted: Option<usize>) -> Select<V> {
        self.highlighted = highlighted;
        self
    }

    /// Highlight-change handler (keyboard navigation).
    #[must_use]
    pub fn on_highlight_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Select<V> {
        self.on_highlight_change = Some(Rc::new(handler));
        self
    }

    /// Open-state handler (controlled `open`).
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Select<V> {
        self.on_open_change = Some(Rc::new(handler));
        self
    }
}
