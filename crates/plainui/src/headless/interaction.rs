//! Unified interaction handlers: one reusable config for pointer,
//! keyboard, and focus callbacks, applied to any element through
//! [`InteractionExt::interaction`].
//!
//! Only handlers explicitly set are registered (unset slots cost
//! nothing), and handlers compose: the wrapper div sits around the
//! element, GPUI's capture/bubble dispatch still applies, and
//! `cx.stop_propagation()` from any handler behaves exactly as in
//! raw GPUI. Component-native builders (`.on_click(..)` on Button,
//! etc.) remain the preferred path where a component owns the
//! event semantically; this config is for cross-cutting wrappers
//! (overlay triggers, custom composites).

use gpui::{
    App, ClickEvent, Div, InteractiveElement, IntoElement, KeyDownEvent, KeyUpEvent,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, StatefulInteractiveElement,
    Window, div,
};
use std::rc::Rc;

/// Click handler.
pub type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// Double-click handler.
pub type DoubleClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// Mouse-down handler.
pub type MouseDownHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App)>;
/// Mouse-up handler.
pub type MouseUpHandler = Rc<dyn Fn(&MouseUpEvent, &mut Window, &mut App)>;
/// Mouse-move handler.
pub type MouseMoveHandler = Rc<dyn Fn(&MouseMoveEvent, &mut Window, &mut App)>;
/// Mouse-enter/leave and focus/blur handler (no event payload).
pub type SimpleHandler = Rc<dyn Fn(&mut Window, &mut App)>;
/// Key-down handler.
pub type KeyDownHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App)>;
/// Key-up handler.
pub type KeyUpHandler = Rc<dyn Fn(&KeyUpEvent, &mut Window, &mut App)>;

/// Reusable interaction handler set (runtime closures; never in
/// const configs). Unset slots register nothing.
#[derive(Clone, Default)]
pub struct InteractionHandlers {
    /// Master switch: when `false`, no handlers are registered.
    pub enabled: bool,
    /// Click.
    pub on_click: Option<ClickHandler>,
    /// Double click.
    pub on_double_click: Option<DoubleClickHandler>,
    /// Pointer down.
    pub on_mouse_down: Option<MouseDownHandler>,
    /// Pointer up.
    pub on_mouse_up: Option<MouseUpHandler>,
    /// Pointer move.
    pub on_mouse_move: Option<MouseMoveHandler>,
    /// Pointer enter.
    pub on_mouse_enter: Option<SimpleHandler>,
    /// Pointer leave.
    pub on_mouse_leave: Option<SimpleHandler>,
    /// Key down (needs a focus handle on the wrapped subtree to
    /// receive keyboard events).
    pub on_key_down: Option<KeyDownHandler>,
    /// Key up.
    pub on_key_up: Option<KeyUpHandler>,
}

impl InteractionHandlers {
    /// Empty config (disabled handlers, enabled switch on).
    #[must_use]
    pub fn new() -> InteractionHandlers {
        InteractionHandlers {
            enabled: true,
            on_click: None,
            on_double_click: None,
            on_mouse_down: None,
            on_mouse_up: None,
            on_mouse_move: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_key_down: None,
            on_key_up: None,
        }
    }

    /// Master switch.
    #[must_use]
    pub fn enabled(mut self, value: bool) -> InteractionHandlers {
        self.enabled = value;
        self
    }

    /// Click handler.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Double-click handler.
    #[must_use]
    pub fn on_double_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_double_click = Some(Rc::new(handler));
        self
    }

    /// Pointer-down handler.
    #[must_use]
    pub fn on_mouse_down(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_mouse_down = Some(Rc::new(handler));
        self
    }

    /// Pointer-up handler.
    #[must_use]
    pub fn on_mouse_up(
        mut self,
        handler: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_mouse_up = Some(Rc::new(handler));
        self
    }

    /// Pointer-move handler.
    #[must_use]
    pub fn on_mouse_move(
        mut self,
        handler: impl Fn(&MouseMoveEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_mouse_move = Some(Rc::new(handler));
        self
    }

    /// Pointer-enter handler.
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_mouse_enter = Some(Rc::new(handler));
        self
    }

    /// Pointer-leave handler.
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_mouse_leave = Some(Rc::new(handler));
        self
    }

    /// Key-down handler.
    #[must_use]
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_key_down = Some(Rc::new(handler));
        self
    }

    /// Key-up handler.
    #[must_use]
    pub fn on_key_up(
        mut self,
        handler: impl Fn(&KeyUpEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionHandlers {
        self.on_key_up = Some(Rc::new(handler));
        self
    }

    /// Whether any handler slot is set (and enabled).
    #[must_use]
    pub fn is_active(&self) -> bool {
        self.enabled
            && (self.on_click.is_some()
                || self.on_double_click.is_some()
                || self.on_mouse_down.is_some()
                || self.on_mouse_up.is_some()
                || self.on_mouse_move.is_some()
                || self.on_mouse_enter.is_some()
                || self.on_mouse_leave.is_some()
                || self.on_key_down.is_some()
                || self.on_key_up.is_some())
    }
}

/// Headless press behaviour: pointer/key activation semantics
/// shared by buttons and custom pressable compositions. Pure
/// state — wire the events from any element (or
/// [`InteractionHandlers`]) into the `pointer_*`/`key_*` methods.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PressableState {
    hovered: bool,
    pressed: bool,
    focused: bool,
    disabled: bool,
}

impl PressableState {
    /// Idle state.
    #[must_use]
    pub const fn new() -> PressableState {
        PressableState {
            hovered: false,
            pressed: false,
            focused: false,
            disabled: false,
        }
    }

    /// Whether the pointer is over the element.
    #[must_use]
    pub const fn is_hovered(self) -> bool {
        self.hovered
    }

    /// Whether the element is currently pressed.
    #[must_use]
    pub const fn is_pressed(self) -> bool {
        self.pressed
    }

    /// Whether the element has keyboard focus.
    #[must_use]
    pub const fn is_focused(self) -> bool {
        self.focused
    }

    /// Whether interaction is disabled.
    #[must_use]
    pub const fn is_disabled(self) -> bool {
        self.disabled
    }

    /// Pointer entered/left.
    pub fn set_hovered(&mut self, hovered: bool) {
        self.hovered = hovered;
    }

    /// Focus changed.
    pub fn set_focused(&mut self, focused: bool) {
        self.focused = focused;
        if !focused {
            self.pressed = false;
        }
    }

    /// Disabled changed (clears any in-flight press).
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
        if disabled {
            self.pressed = false;
        }
    }

    /// Pointer pressed. Returns whether the press was accepted.
    pub fn pointer_down(&mut self) -> bool {
        if self.disabled {
            return false;
        }
        self.pressed = true;
        true
    }

    /// Pointer released. Returns `true` when this release
    /// activates (press started here and not disabled).
    pub fn pointer_up(&mut self) -> bool {
        let activate = self.pressed && !self.disabled;
        self.pressed = false;
        activate
    }

    /// Pointer cancelled (dragged away, capture lost, …).
    pub fn pointer_cancel(&mut self) {
        self.pressed = false;
    }

    /// Key-down activation (`Enter`/`Space` while focused).
    /// Returns `true` on activation; Space repeats are ignored
    /// after the first (`key_up` releases).
    #[must_use]
    pub fn key_down(self, key: &str) -> bool {
        !self.disabled && self.focused && (key == "enter" || key == "space")
    }

    /// Key-up activation for `Space` (button convention: Space
    /// activates on release, Enter on press).
    #[must_use]
    pub fn key_up(self, key: &str) -> bool {
        !self.disabled && self.focused && key == "space"
    }
}

/// Headless toggle behaviour (checked/disabled) for switches,
/// checkboxes, and custom toggles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToggleableState {
    checked: bool,
    disabled: bool,
}

impl ToggleableState {
    /// Unchecked, enabled state.
    #[must_use]
    pub const fn new() -> ToggleableState {
        ToggleableState {
            checked: false,
            disabled: false,
        }
    }

    /// State with an initial checked value.
    #[must_use]
    pub const fn checked(value: bool) -> ToggleableState {
        ToggleableState {
            checked: value,
            disabled: false,
        }
    }

    /// Whether toggled on.
    #[must_use]
    pub const fn is_checked(self) -> bool {
        self.checked
    }

    /// Whether disabled.
    #[must_use]
    pub const fn is_disabled(self) -> bool {
        self.disabled
    }

    /// Disabled changed.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    /// Set the checked value (no-op while disabled when
    /// `value` would change it). Returns the current value.
    pub fn set_checked(&mut self, value: bool) -> bool {
        if !self.disabled {
            self.checked = value;
        }
        self.checked
    }

    /// Toggle. Returns the new value, or `None` while disabled.
    pub fn toggle(&mut self) -> Option<bool> {
        if self.disabled {
            return None;
        }
        self.checked = !self.checked;
        Some(self.checked)
    }
}

/// Headless single-selection behaviour (tabs, radio groups,
/// listboxes, menus) with optional disabled items and wrapping.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SelectableState {
    selected: Option<usize>,
    count: usize,
    wrap: bool,
    disabled: Vec<bool>,
}

impl SelectableState {
    /// Empty selection over `count` items.
    #[must_use]
    pub fn new(count: usize) -> SelectableState {
        SelectableState {
            selected: None,
            count,
            wrap: true,
            disabled: vec![false; count],
        }
    }

    /// Currently selected index.
    #[must_use]
    pub const fn selected_index(&self) -> Option<usize> {
        self.selected
    }

    /// Item count.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.count
    }

    /// Whether navigation wraps at the ends.
    #[must_use]
    pub const fn wrap(&self) -> bool {
        self.wrap
    }

    /// Enable wrapping navigation.
    pub fn set_wrap(&mut self, wrap: bool) {
        self.wrap = wrap;
    }

    /// Whether item `index` is disabled.
    #[must_use]
    pub fn is_disabled(&self, index: usize) -> bool {
        self.disabled.get(index).copied().unwrap_or(true)
    }

    /// Disable/enable an item (selecting another item if the
    /// current selection becomes disabled).
    pub fn set_disabled(&mut self, index: usize, disabled: bool) {
        if index >= self.count {
            return;
        }
        if self.disabled.len() < self.count {
            self.disabled.resize(self.count, false);
        }
        self.disabled[index] = disabled;
        if disabled && self.selected == Some(index) {
            self.selected = self.first_enabled_from(index + 1);
        }
    }

    /// Resize the item set (selection clamps to enabled items).
    pub fn set_count(&mut self, count: usize) {
        self.count = count;
        self.disabled.resize(count, false);
        if let Some(selected) = self.selected {
            if selected >= count || self.is_disabled(selected) {
                self.selected = self.first_enabled_from(0);
            }
        }
    }

    /// Select `index`. Returns whether the selection changed.
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.count || self.is_disabled(index) {
            return false;
        }
        let changed = self.selected != Some(index);
        self.selected = Some(index);
        changed
    }

    /// Clear the selection.
    pub fn clear(&mut self) {
        self.selected = None;
    }

    /// Move to the next enabled item. Returns the new selection.
    pub fn move_next(&mut self) -> Option<usize> {
        let start = match self.selected {
            Some(index) => index + 1,
            None => 0,
        };
        self.selected = self.first_enabled_from(start).or_else(|| {
            if self.wrap {
                self.first_enabled_from(0)
            } else {
                None
            }
        });
        self.selected
    }

    /// Move to the previous enabled item.
    pub fn move_previous(&mut self) -> Option<usize> {
        let Some(current) = self.selected else {
            return self.move_last();
        };
        let mut index = current;
        loop {
            if index == 0 {
                if !self.wrap {
                    return self.selected;
                }
                index = self.count;
            }
            index -= 1;
            if index >= self.count {
                continue;
            }
            if !self.is_disabled(index) {
                self.selected = Some(index);
                return self.selected;
            }
            if index == 0 {
                return self.selected;
            }
        }
    }

    /// Select the first enabled item.
    pub fn move_first(&mut self) -> Option<usize> {
        self.selected = self.first_enabled_from(0);
        self.selected
    }

    /// Select the last enabled item.
    pub fn move_last(&mut self) -> Option<usize> {
        let mut index = self.count;
        while index > 0 {
            index -= 1;
            if !self.is_disabled(index) {
                self.selected = Some(index);
                return self.selected;
            }
        }
        self.selected = None;
        None
    }

    fn first_enabled_from(&self, start: usize) -> Option<usize> {
        (start..self.count).find(|index| !self.is_disabled(*index))
    }
}

/// Three-state toggle value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TriState {
    /// Off.
    #[default]
    Unchecked,
    /// On.
    Checked,
    /// Mixed/indeterminate.
    Indeterminate,
}

impl TriState {
    /// Boolean view (indeterminate reads as false for display).
    #[must_use]
    pub const fn is_checked(self) -> bool {
        matches!(self, TriState::Checked)
    }
}

/// Immutable toggle behaviour configuration (controlled when
/// `checked` is `Some`, uncontrolled otherwise).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ToggleBehaviorConfig {
    /// Controlled value (`None` = uncontrolled).
    pub checked: Option<TriState>,
    /// Initial value for uncontrolled mode.
    pub default_checked: Option<TriState>,
    /// Disabled (no activation changes).
    pub disabled: bool,
    /// Read-only (state cannot be changed by interaction, but
    /// programmatic/external updates still apply).
    pub read_only: bool,
    /// Cycle through `Indeterminate` on toggle.
    pub allow_indeterminate: bool,
}

impl ToggleBehaviorConfig {
    /// Uncontrolled, unchecked, enabled.
    #[must_use]
    pub const fn uncontrolled() -> ToggleBehaviorConfig {
        ToggleBehaviorConfig {
            checked: None,
            default_checked: None,
            disabled: false,
            read_only: false,
            allow_indeterminate: false,
        }
    }

    /// Controlled at `checked`.
    #[must_use]
    pub const fn controlled(checked: TriState) -> ToggleBehaviorConfig {
        ToggleBehaviorConfig {
            checked: Some(checked),
            default_checked: None,
            disabled: false,
            read_only: false,
            allow_indeterminate: false,
        }
    }

    /// Disabled override.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> ToggleBehaviorConfig {
        self.disabled = value;
        self
    }

    /// Read-only override.
    #[must_use]
    pub const fn read_only(mut self, value: bool) -> ToggleBehaviorConfig {
        self.read_only = value;
        self
    }

    /// Allow the indeterminate state in the toggle cycle.
    #[must_use]
    pub const fn allow_indeterminate(mut self, value: bool) -> ToggleBehaviorConfig {
        self.allow_indeterminate = value;
        self
    }
}

/// Shared toggle behaviour (checkbox / switch / toggle-button /
/// custom toggles). Controlled mode never mutates internally:
/// interaction returns the requested next state in
/// [`ToggleBehavior::toggle`] / action handling for the owner to
/// apply; uncontrolled mode applies immediately.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToggleBehavior {
    config: ToggleBehaviorConfig,
    internal: TriState,
}

impl ToggleBehavior {
    /// New behaviour from `config`.
    #[must_use]
    pub const fn new(config: ToggleBehaviorConfig) -> ToggleBehavior {
        ToggleBehavior {
            config,
            internal: match config.default_checked {
                Some(value) => value,
                None => TriState::Unchecked,
            },
        }
    }

    /// Uncontrolled behaviour starting at `default`.
    #[must_use]
    pub const fn uncontrolled(default: TriState) -> ToggleBehavior {
        ToggleBehavior::new(ToggleBehaviorConfig {
            checked: None,
            default_checked: Some(default),
            disabled: false,
            read_only: false,
            allow_indeterminate: false,
        })
    }

    /// Current effective state.
    #[must_use]
    pub const fn state(&self) -> TriState {
        match self.config.checked {
            Some(value) => value,
            None => self.internal,
        }
    }

    /// Whether controlled.
    #[must_use]
    pub const fn is_controlled(&self) -> bool {
        self.config.checked.is_some()
    }

    /// Configuration (external `checked` updates go through
    /// [`ToggleBehavior::set_controlled`]).
    #[must_use]
    pub const fn config(&self) -> ToggleBehaviorConfig {
        self.config
    }

    /// Replace the configuration (e.g. controlled value changes
    /// from the owner). Internal uncontrolled state is kept.
    pub fn set_config(&mut self, config: ToggleBehaviorConfig) {
        self.config = config;
    }

    /// External controlled-value sync.
    pub fn set_controlled(&mut self, value: Option<TriState>) {
        self.config.checked = value;
    }

    /// Disabled/read-only flags.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.config.disabled
    }

    /// Whether interaction may change the state.
    #[must_use]
    pub const fn is_read_only(&self) -> bool {
        self.config.read_only
    }

    fn next_state(&self) -> TriState {
        match (self.state(), self.config.allow_indeterminate) {
            (TriState::Unchecked, _) => TriState::Checked,
            (TriState::Checked, true) => TriState::Indeterminate,
            (TriState::Checked, false) => TriState::Unchecked,
            // With indeterminate outside the cycle (checkbox
            // semantics), toggling from indeterminate checks.
            (TriState::Indeterminate, true) => TriState::Unchecked,
            (TriState::Indeterminate, false) => TriState::Checked,
        }
    }

    /// Request a toggle (pointer/keyboard activation). Returns
    /// the requested next state when activation is allowed;
    /// uncontrolled mode also applies it. `None` while
    /// disabled/read-only.
    pub fn toggle(&mut self) -> Option<TriState> {
        if self.config.disabled || self.config.read_only {
            return None;
        }
        let next = self.next_state();
        if self.config.checked.is_none() {
            self.internal = next;
        }
        Some(next)
    }

    /// Programmatic set (external update; always applies in
    /// uncontrolled mode, and records the request in controlled
    /// mode by returning it). Returns the requested value.
    pub fn request_set(&mut self, value: TriState) -> TriState {
        if self.config.checked.is_none() {
            self.internal = value;
        }
        value
    }

    /// Handle a semantic action (`Toggle`/`Invoke` cycle).
    pub fn handle_action(
        &mut self,
        action: crate::semantic_actions::SemanticAction,
    ) -> Result<TriState, crate::semantic_actions::ActionError> {
        use crate::semantic_actions::{ActionError, SemanticAction};
        match action {
            SemanticAction::Toggle | SemanticAction::Invoke => {
                if self.config.disabled {
                    return Err(ActionError::Disabled);
                }
                if self.config.read_only {
                    return Err(ActionError::ReadOnly);
                }
                Ok(self.toggle().unwrap_or(self.state()))
            }
            _ => Err(ActionError::Unsupported),
        }
    }
}

/// Controlled/uncontrolled expandable behaviour (accordion,
/// collapsible, popover triggers, expandable panels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ExpandableBehavior {
    controlled: Option<bool>,
    internal: bool,
    disabled: bool,
}

impl Default for ExpandableBehavior {
    fn default() -> ExpandableBehavior {
        ExpandableBehavior {
            controlled: None,
            internal: false,
            disabled: false,
        }
    }
}

impl ExpandableBehavior {
    /// Collapsed uncontrolled behaviour.
    #[must_use]
    pub const fn new() -> ExpandableBehavior {
        ExpandableBehavior {
            controlled: None,
            internal: false,
            disabled: false,
        }
    }

    /// Controlled at `open`.
    #[must_use]
    pub const fn controlled(open: bool) -> ExpandableBehavior {
        ExpandableBehavior {
            controlled: Some(open),
            internal: open,
            disabled: false,
        }
    }

    /// Effective open state.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        match self.controlled {
            Some(value) => value,
            None => self.internal,
        }
    }

    /// Whether controlled.
    #[must_use]
    pub const fn is_controlled(&self) -> bool {
        self.controlled.is_some()
    }

    /// Disabled flag.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Disabled override.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    /// External controlled sync.
    pub fn set_controlled(&mut self, open: Option<bool>) {
        self.controlled = open;
    }

    /// Request open. Returns the requested state, or `None`
    /// while disabled. Uncontrolled applies immediately.
    pub fn open(&mut self) -> Option<bool> {
        self.request_set(true)
    }

    /// Request close.
    pub fn close(&mut self) -> Option<bool> {
        self.request_set(false)
    }

    /// Request toggle.
    pub fn toggle_open(&mut self) -> Option<bool> {
        self.request_set(!self.is_open())
    }

    fn request_set(&mut self, value: bool) -> Option<bool> {
        if self.disabled {
            return None;
        }
        if self.controlled.is_none() {
            self.internal = value;
        }
        Some(value)
    }

    /// Handle `Expand`/`Collapse`/`Invoke` semantic actions.
    pub fn handle_action(
        &mut self,
        action: crate::semantic_actions::SemanticAction,
    ) -> Result<bool, crate::semantic_actions::ActionError> {
        use crate::semantic_actions::{ActionError, SemanticAction};
        match action {
            SemanticAction::Expand => self.open().ok_or(ActionError::Disabled),
            SemanticAction::Collapse | SemanticAction::Dismiss => {
                self.close().ok_or(ActionError::Disabled)
            }
            SemanticAction::Invoke => self.toggle_open().ok_or(ActionError::Disabled),
            _ => Err(ActionError::Unsupported),
        }
    }
}

/// Shared range behaviour (slider / progress / future number
/// inputs): clamped, stepped value with controlled support.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RangeBehavior {
    min: f32,
    max: f32,
    step: Option<f32>,
    controlled: Option<f32>,
    internal: f32,
    disabled: bool,
    read_only: bool,
}

impl Default for RangeBehavior {
    fn default() -> RangeBehavior {
        RangeBehavior {
            min: 0.0,
            max: 100.0,
            step: None,
            controlled: None,
            internal: 0.0,
            disabled: false,
            read_only: false,
        }
    }
}

impl RangeBehavior {
    /// New range `min..=max` starting uncontrolled at `value`.
    #[must_use]
    pub fn new(min: f32, max: f32, value: f32) -> RangeBehavior {
        let mut behavior = RangeBehavior {
            min,
            max,
            step: None,
            controlled: None,
            internal: value,
            disabled: false,
            read_only: false,
        };
        behavior.internal = behavior.clamp(value);
        behavior
    }

    /// Controlled range pinned at `value`.
    #[must_use]
    pub fn controlled(min: f32, max: f32, value: f32) -> RangeBehavior {
        let mut behavior = RangeBehavior::new(min, max, value);
        behavior.controlled = Some(behavior.clamp(value));
        behavior
    }

    /// Step for increment/decrement and value snapping.
    #[must_use]
    pub const fn with_step(mut self, step: f32) -> RangeBehavior {
        self.step = Some(if step > 0.0 { step } else { 1.0 });
        self
    }

    /// Disabled override.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> RangeBehavior {
        self.disabled = value;
        self
    }

    /// Read-only override.
    #[must_use]
    pub const fn read_only(mut self, value: bool) -> RangeBehavior {
        self.read_only = value;
        self
    }

    /// Range bounds.
    #[must_use]
    pub const fn bounds(&self) -> (f32, f32) {
        (self.min, self.max)
    }

    /// Configured step, if any.
    #[must_use]
    pub const fn step(&self) -> Option<f32> {
        self.step
    }

    /// Effective value.
    #[must_use]
    pub const fn value(&self) -> f32 {
        match self.controlled {
            Some(value) => value,
            None => self.internal,
        }
    }

    /// Normalized progress 0..1.
    #[must_use]
    pub fn normalized(&self) -> f32 {
        let span = self.max - self.min;
        if span <= 0.0 {
            return 0.0;
        }
        ((self.value() - self.min) / span).clamp(0.0, 1.0)
    }

    fn clamp(&self, value: f32) -> f32 {
        let mut value = value.clamp(self.min.min(self.max), self.min.max(self.max));
        if let Some(step) = self.step.filter(|step| *step > 0.0) {
            let steps = ((value - self.min) / step).round();
            value = self.min + steps * step;
            value = value.clamp(self.min.min(self.max), self.min.max(self.max));
        }
        value
    }

    /// Request a new value (clamped/stepped). Returns the
    /// effective requested value, or `None` while
    /// disabled/read-only. Uncontrolled applies immediately.
    pub fn request_set(&mut self, value: f32) -> Option<f32> {
        if self.disabled || self.read_only {
            return None;
        }
        let next = self.clamp(value);
        if self.controlled.is_none() {
            self.internal = next;
        }
        Some(next)
    }

    /// External controlled sync (no clamping beyond range).
    pub fn set_controlled(&mut self, value: Option<f32>) {
        self.controlled = value.map(|v| self.clamp(v));
    }

    /// Increment by step (or 1% of range when no step is set,
    /// matching the slider keyboard behaviour).
    pub fn increment(&mut self) -> Option<f32> {
        let delta = self.step.unwrap_or((self.max - self.min) / 100.0);
        self.request_set(self.value() + delta)
    }

    /// Decrement by step (or 1% of range when unset).
    pub fn decrement(&mut self) -> Option<f32> {
        let delta = self.step.unwrap_or((self.max - self.min) / 100.0);
        self.request_set(self.value() - delta)
    }

    /// Jump to minimum.
    pub fn home(&mut self) -> Option<f32> {
        self.request_set(self.min)
    }

    /// Jump to maximum.
    pub fn end(&mut self) -> Option<f32> {
        self.request_set(self.max)
    }

    /// Handle semantic actions (`SetValue`/`Increment`/`Decrement`).
    pub fn handle_action(
        &mut self,
        action: crate::semantic_actions::SemanticAction,
    ) -> Result<f32, crate::semantic_actions::ActionError> {
        use crate::semantic_actions::{ActionError, SemanticAction};
        if self.disabled {
            return Err(ActionError::Disabled);
        }
        if self.read_only {
            return Err(ActionError::ReadOnly);
        }
        match action {
            SemanticAction::SetValue(value) => Ok(self
                .request_set(value as f32)
                .unwrap_or_else(|| self.value())),
            SemanticAction::Increment => Ok(self.increment().unwrap_or_else(|| self.value())),
            SemanticAction::Decrement => Ok(self.decrement().unwrap_or_else(|| self.value())),
            _ => Err(ActionError::Unsupported),
        }
    }
}

/// Pressable behaviour with loading policy: wraps
/// [`PressableState`] and blocks activation while loading
/// (visually distinct from disabled; state queries still work).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PressableBehavior {
    state: PressableState,
    loading: bool,
}

impl PressableBehavior {
    /// Idle behaviour.
    #[must_use]
    pub const fn new() -> PressableBehavior {
        PressableBehavior {
            state: PressableState::new(),
            loading: false,
        }
    }

    /// Underlying press state.
    #[must_use]
    pub const fn state(&self) -> PressableState {
        self.state
    }

    /// Loading flag.
    #[must_use]
    pub const fn is_loading(&self) -> bool {
        self.loading
    }

    /// Set loading (blocks activation like disabled, without
    /// changing disabled styling semantics).
    pub fn set_loading(&mut self, loading: bool) {
        self.loading = loading;
        if loading {
            self.state.pointer_cancel();
        }
    }

    /// Disabled flag passthrough.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.state.is_disabled()
    }

    /// Set disabled.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.state.set_disabled(disabled);
    }

    /// Pointer down (accepted unless disabled/loading).
    pub fn pointer_down(&mut self) -> bool {
        !self.loading && self.state.pointer_down()
    }

    /// Pointer up: `true` when this release activates.
    pub fn pointer_up(&mut self) -> bool {
        let activated = self.state.pointer_up();
        activated && !self.loading
    }

    /// Pointer cancel.
    pub fn pointer_cancel(&mut self) {
        self.state.pointer_cancel();
    }

    /// Hover/focus passthroughs.
    pub fn set_hovered(&mut self, hovered: bool) {
        self.state.set_hovered(hovered);
    }

    /// Focus passthrough.
    pub fn set_focused(&mut self, focused: bool) {
        self.state.set_focused(focused);
    }

    /// Handle `Invoke` semantic actions (blocked while
    /// disabled/loading).
    pub fn handle_action(
        &mut self,
        action: crate::semantic_actions::SemanticAction,
    ) -> Result<(), crate::semantic_actions::ActionError> {
        use crate::semantic_actions::{ActionError, SemanticAction};
        match action {
            SemanticAction::Invoke => {
                if self.state.is_disabled() {
                    Err(ActionError::Disabled)
                } else if self.loading {
                    Err(ActionError::Unsupported)
                } else {
                    Ok(())
                }
            }
            _ => Err(ActionError::Unsupported),
        }
    }
}

/// Selection behaviour with active/selected distinction,
/// optional/required policy, disabled items, optional
/// multi-selection, and label typeahead. Foundation for
/// listbox/tabs/radio/select/menu compositions.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SelectionBehavior {
    count: usize,
    disabled: Vec<bool>,
    selected: Vec<bool>,
    active: Option<usize>,
    required: bool,
    multiple: bool,
    wrap: bool,
}

impl SelectionBehavior {
    /// Empty selection over `count` items (single, optional).
    #[must_use]
    pub fn new(count: usize) -> SelectionBehavior {
        SelectionBehavior {
            count,
            disabled: vec![false; count],
            selected: vec![false; count],
            active: None,
            required: false,
            multiple: false,
            wrap: true,
        }
    }

    /// Require a selection (deselecting the last item is refused).
    #[must_use]
    pub const fn required(mut self, value: bool) -> SelectionBehavior {
        self.required = value;
        self
    }

    /// Allow multiple selection.
    #[must_use]
    pub const fn multiple(mut self, value: bool) -> SelectionBehavior {
        self.multiple = value;
        self
    }

    /// Wrap navigation at the ends.
    #[must_use]
    pub const fn wrap(mut self, value: bool) -> SelectionBehavior {
        self.wrap = value;
        self
    }

    /// Item count.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.count
    }

    /// Active (focus/roving) index.
    #[must_use]
    pub const fn active_index(&self) -> Option<usize> {
        self.active
    }

    /// Whether item `index` is selected.
    #[must_use]
    pub fn is_selected(&self, index: usize) -> bool {
        self.selected.get(index).copied().unwrap_or(false)
    }

    /// Selected indices in order.
    #[must_use]
    pub fn selected_indices(&self) -> Vec<usize> {
        self.selected
            .iter()
            .enumerate()
            .filter_map(|(ix, on)| (*on).then_some(ix))
            .collect()
    }

    /// First selected index.
    #[must_use]
    pub fn selected_index(&self) -> Option<usize> {
        self.selected.iter().position(|on| *on)
    }

    /// Disable/enable an item (clears its selection if required
    /// allows; moves active off it).
    pub fn set_disabled(&mut self, index: usize, disabled: bool) {
        if index >= self.count {
            return;
        }
        self.disabled[index] = disabled;
        if disabled {
            if self.active == Some(index) {
                self.active = self.next_enabled(index + 1, true);
            }
            if self.selected[index] && !self.required {
                self.selected[index] = false;
            }
        }
    }

    /// Controlled sync: replace selection with `selected`
    /// (cleared when `None` or disabled/out of range); active
    /// follows the selected item. Used by controlled standard
    /// components (tabs/radio/select) whose value lives with
    /// the owner -- the behaviour then owns normalization
    /// (single/required/disabled) for every input path.
    pub fn sync_selected(&mut self, selected: Option<usize>) {
        self.selected.iter_mut().for_each(|on| *on = false);
        if let Some(index) = selected {
            if index < self.count && !self.disabled[index] {
                self.selected[index] = true;
                self.active = Some(index);
            }
        }
    }

    /// Set active (roving) index without selecting.
    pub fn set_active(&mut self, index: usize) -> bool {
        if index < self.count && !self.disabled[index] {
            self.active = Some(index);
            true
        } else {
            false
        }
    }

    /// Select `index` (single mode replaces; multi adds).
    /// Returns whether the selection changed.
    pub fn select(&mut self, index: usize) -> bool {
        if index >= self.count || self.disabled[index] {
            return false;
        }
        let before = self.selected.clone();
        if !self.multiple {
            self.selected.iter_mut().for_each(|on| *on = false);
        }
        self.selected[index] = true;
        self.active = Some(index);
        before != self.selected
    }

    /// Toggle selection of `index` (multi mode; single mode
    /// behaves like select, or deselect if allowed).
    pub fn toggle_select(&mut self, index: usize) -> bool {
        if index >= self.count || self.disabled[index] {
            return false;
        }
        if self.multiple {
            self.selected[index] = !self.selected[index];
            self.active = Some(index);
            true
        } else if self.selected[index] {
            if self.required {
                false
            } else {
                self.selected[index] = false;
                true
            }
        } else {
            self.select(index)
        }
    }

    /// Clear selection (refused when required and non-empty).
    pub fn clear(&mut self) -> bool {
        if self.required && self.selected.iter().any(|on| *on) {
            return false;
        }
        self.selected.iter_mut().for_each(|on| *on = false);
        true
    }

    fn next_enabled(&self, start: usize, wrap: bool) -> Option<usize> {
        if self.count == 0 {
            return None;
        }
        for step in 0..self.count {
            let ix = match start.checked_add(step) {
                Some(ix) if ix < self.count => ix,
                _ => {
                    if wrap {
                        (start + step) % self.count
                    } else {
                        return None;
                    }
                }
            };
            if !self.disabled[ix] {
                return Some(ix);
            }
        }
        None
    }

    /// Move active to the next enabled item and return it.
    pub fn move_next(&mut self) -> Option<usize> {
        let start = self.active.map_or(0, |ix| ix + 1);
        self.active = self.next_enabled(start, self.wrap);
        self.active
    }

    /// Move active to the previous enabled item.
    pub fn move_previous(&mut self) -> Option<usize> {
        let Some(current) = self.active else {
            return self.move_last();
        };
        let mut ix = current;
        loop {
            if ix == 0 {
                if !self.wrap || self.count == 0 {
                    return self.active;
                }
                ix = self.count;
            }
            ix -= 1;
            if !self.disabled[ix] {
                self.active = Some(ix);
                return self.active;
            }
            if ix == 0 {
                return self.active;
            }
        }
    }

    /// Activate first enabled item.
    pub fn move_first(&mut self) -> Option<usize> {
        self.active = self.next_enabled(0, false);
        self.active
    }

    /// Activate last enabled item.
    pub fn move_last(&mut self) -> Option<usize> {
        let mut ix = self.count;
        while ix > 0 {
            ix -= 1;
            if !self.disabled[ix] {
                self.active = Some(ix);
                return self.active;
            }
        }
        self.active = None;
        None
    }

    /// First enabled item whose label starts with `prefix`
    /// (case-insensitive), searching from active+1 with wrap.
    /// Sets active and returns the index.
    pub fn typeahead(&mut self, labels: &[&str], prefix: &str) -> Option<usize> {
        if prefix.is_empty() || labels.is_empty() {
            return None;
        }
        let needle = prefix.to_lowercase();
        let start = self.active.map_or(0, |ix| ix + 1);
        for step in 0..labels.len().min(self.count) {
            let ix = (start + step) % labels.len().min(self.count).max(1);
            if ix < labels.len() && !self.disabled.get(ix).copied().unwrap_or(true) {
                if labels[ix].to_lowercase().starts_with(&needle) {
                    self.active = Some(ix);
                    return Some(ix);
                }
            }
        }
        None
    }

    /// Handle `Select` semantic actions for `index`.
    pub fn handle_select(
        &mut self,
        index: usize,
        action: crate::semantic_actions::SemanticAction,
    ) -> Result<bool, crate::semantic_actions::ActionError> {
        use crate::semantic_actions::{ActionError, SemanticAction};
        match action {
            SemanticAction::Select => Ok(self.select(index)),
            SemanticAction::AddToSelection => {
                if self.multiple {
                    Ok(self.select(index))
                } else {
                    Err(ActionError::Unsupported)
                }
            }
            SemanticAction::RemoveFromSelection => {
                if self.multiple && index < self.count && !self.disabled[index] {
                    let was = self.selected[index];
                    if was && !(self.required && self.selected_indices().len() <= 1) {
                        self.selected[index] = false;
                        Ok(true)
                    } else {
                        Ok(false)
                    }
                } else {
                    Err(ActionError::Unsupported)
                }
            }
            _ => Err(ActionError::Unsupported),
        }
    }
}

/// Overlay trigger behaviour: open/close/toggle state machine
/// shared by tooltip/popover/menu/select-style triggers.
/// Rendering and anchoring stay with the shared overlay engine;
/// this owns only the trigger's open-state contract.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct OverlayTriggerBehavior {
    controlled: Option<bool>,
    internal: bool,
    disabled: bool,
}

impl OverlayTriggerBehavior {
    /// Closed uncontrolled trigger.
    #[must_use]
    pub const fn new() -> OverlayTriggerBehavior {
        OverlayTriggerBehavior {
            controlled: None,
            internal: false,
            disabled: false,
        }
    }

    /// Controlled trigger at `open`.
    #[must_use]
    pub const fn controlled(open: bool) -> OverlayTriggerBehavior {
        OverlayTriggerBehavior {
            controlled: Some(open),
            internal: open,
            disabled: false,
        }
    }

    /// Effective open state.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        match self.controlled {
            Some(value) => value,
            None => self.internal,
        }
    }

    /// Disabled override via builder.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> OverlayTriggerBehavior {
        self.disabled = value;
        self
    }

    /// External controlled sync.
    pub fn set_controlled(&mut self, open: Option<bool>) {
        self.controlled = open;
    }

    /// Request open (`None` while disabled).
    pub fn open(&mut self) -> Option<bool> {
        self.request_set(true)
    }

    /// Request close.
    pub fn close(&mut self) -> Option<bool> {
        self.request_set(false)
    }

    /// Request toggle.
    pub fn toggle(&mut self) -> Option<bool> {
        self.request_set(!self.is_open())
    }

    fn request_set(&mut self, value: bool) -> Option<bool> {
        if self.disabled {
            return None;
        }
        if self.controlled.is_none() {
            self.internal = value;
        }
        Some(value)
    }

    /// Handle `Expand`/`Collapse`/`Dismiss`/`Invoke` actions.
    pub fn handle_action(
        &mut self,
        action: crate::semantic_actions::SemanticAction,
    ) -> Result<bool, crate::semantic_actions::ActionError> {
        use crate::semantic_actions::{ActionError, SemanticAction};
        match action {
            SemanticAction::Expand => self.open().ok_or(ActionError::Disabled),
            SemanticAction::Collapse | SemanticAction::Dismiss => {
                self.close().ok_or(ActionError::Disabled)
            }
            SemanticAction::Invoke => self.toggle().ok_or(ActionError::Disabled),
            _ => Err(ActionError::Unsupported),
        }
    }
}

/// Editable behaviour configuration applied onto a
/// [`TextInputState`](crate::components::TextInputState): the
/// shared policy surface (read-only, disabled, password,
/// validation state) paired with the independent
/// [`TextEditingEngine`](crate::text_engine::TextEditingEngine)
/// (buffer/caret/selection/IME-marked/undo) that both
/// TextInput/Textarea and custom headless editors compose.
/// `TextInputState::editable_config` snapshots this policy
/// from the entity's current fields.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EditableConfig {
    /// Read-only (no edits; selection/copy still work).
    pub read_only: bool,
    /// Disabled (no interaction).
    pub disabled: bool,
    /// Password masking.
    pub password: bool,
    /// Validation state (invalid styling/semantics).
    pub invalid: bool,
    /// Required marker semantics.
    pub required: bool,
}

impl EditableConfig {
    /// Editable default config.
    #[must_use]
    pub const fn new() -> EditableConfig {
        EditableConfig {
            read_only: false,
            disabled: false,
            password: false,
            invalid: false,
            required: false,
        }
    }

    /// Read-only override.
    #[must_use]
    pub const fn read_only(mut self, value: bool) -> EditableConfig {
        self.read_only = value;
        self
    }

    /// Disabled override.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> EditableConfig {
        self.disabled = value;
        self
    }

    /// Password override.
    #[must_use]
    pub const fn password(mut self, value: bool) -> EditableConfig {
        self.password = value;
        self
    }

    /// Invalid override.
    #[must_use]
    pub const fn invalid(mut self, value: bool) -> EditableConfig {
        self.invalid = value;
        self
    }

    /// Apply this policy onto a text-input state.
    pub fn apply(&self, state: &mut crate::components::TextInputState) {
        state.set_readonly(self.read_only);
        state.set_disabled(self.disabled);
        state.set_password(self.password);
        state.set_invalid(self.invalid);
    }
}

/// Parse a tri-state name (`unchecked`/`checked`/
/// `indeterminate`, case-insensitive).
#[must_use]
pub fn tri_state_from_name(name: &str) -> Option<TriState> {
    match name.trim().to_lowercase().as_str() {
        "unchecked" | "uncheck" | "false" | "off" => Some(TriState::Unchecked),
        "checked" | "check" | "true" | "on" => Some(TriState::Checked),
        "indeterminate" => Some(TriState::Indeterminate),
        _ => None,
    }
}

/// Named headless behaviour preset (static data only;
/// registered from `[behaviors.<name>]` TOML tables or built
/// programmatically). Each field is optional and feeds the
/// matching `*_behavior()` constructor below; `kind` names
/// the intended behaviour (`toggle`, `range`, `selection`,
/// `expandable`, `overlay`, `editable`, `pressable`) for
/// validation/documentation -- constructors read the fields
/// they need regardless.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BehaviorPreset {
    /// Intended behaviour kind name.
    pub kind: Option<&'static str>,
    /// Toggle initial/controlled state.
    pub checked: Option<TriState>,
    /// Toggle cycle includes indeterminate.
    pub allow_indeterminate: Option<bool>,
    /// Disabled flag (toggle/range/expandable/overlay/editable/pressable).
    pub disabled: Option<bool>,
    /// Read-only flag (toggle/range/editable).
    pub read_only: Option<bool>,
    /// Selection requires a selection.
    pub required: Option<bool>,
    /// Selection allows multiple items.
    pub multiple: Option<bool>,
    /// Selection navigation wraps at the ends.
    pub wrap: Option<bool>,
    /// Range minimum.
    pub min: Option<f32>,
    /// Range maximum.
    pub max: Option<f32>,
    /// Range initial value.
    pub value: Option<f32>,
    /// Range step.
    pub step: Option<f32>,
    /// Open state (expandable/overlay).
    pub open: Option<bool>,
    /// Pressable loading flag.
    pub loading: Option<bool>,
    /// Editable password masking.
    pub password: Option<bool>,
    /// Editable invalid state.
    pub invalid: Option<bool>,
}

impl BehaviorPreset {
    /// Empty preset (all constructors fall back to defaults).
    #[must_use]
    pub const fn new() -> BehaviorPreset {
        BehaviorPreset {
            kind: None,
            checked: None,
            allow_indeterminate: None,
            disabled: None,
            read_only: None,
            required: None,
            multiple: None,
            wrap: None,
            min: None,
            max: None,
            value: None,
            step: None,
            open: None,
            loading: None,
            password: None,
            invalid: None,
        }
    }

    /// Toggle behaviour from this preset.
    #[must_use]
    pub fn toggle_behavior(&self) -> ToggleBehavior {
        ToggleBehavior::new(ToggleBehaviorConfig {
            checked: self.checked,
            default_checked: self.checked,
            disabled: self.disabled.unwrap_or(false),
            read_only: self.read_only.unwrap_or(false),
            allow_indeterminate: self.allow_indeterminate.unwrap_or(false),
        })
    }

    /// Range behaviour from this preset (`0..=100` defaults).
    #[must_use]
    pub fn range_behavior(&self) -> RangeBehavior {
        let min = self.min.unwrap_or(0.0);
        let max = self.max.unwrap_or(100.0);
        let mut behavior = RangeBehavior::new(min, max, self.value.unwrap_or(min));
        if let Some(step) = self.step {
            behavior = behavior.with_step(step);
        }
        behavior
            .disabled(self.disabled.unwrap_or(false))
            .read_only(self.read_only.unwrap_or(false))
    }

    /// Selection behaviour over `count` items from this preset.
    #[must_use]
    pub fn selection_behavior(&self, count: usize) -> SelectionBehavior {
        SelectionBehavior::new(count)
            .required(self.required.unwrap_or(false))
            .multiple(self.multiple.unwrap_or(false))
            .wrap(self.wrap.unwrap_or(true))
    }

    /// Expandable behaviour from this preset.
    #[must_use]
    pub fn expandable_behavior(&self) -> ExpandableBehavior {
        let mut behavior = match self.open {
            Some(open) => ExpandableBehavior::controlled(open),
            None => ExpandableBehavior::new(),
        };
        behavior.set_disabled(self.disabled.unwrap_or(false));
        behavior
    }

    /// Overlay-trigger behaviour from this preset.
    #[must_use]
    pub fn overlay_trigger_behavior(&self) -> OverlayTriggerBehavior {
        OverlayTriggerBehavior::controlled(self.open.unwrap_or(false))
            .disabled(self.disabled.unwrap_or(false))
    }

    /// Editable policy config from this preset.
    #[must_use]
    pub fn editable_config(&self) -> EditableConfig {
        EditableConfig {
            read_only: self.read_only.unwrap_or(false),
            disabled: self.disabled.unwrap_or(false),
            password: self.password.unwrap_or(false),
            invalid: self.invalid.unwrap_or(false),
            required: self.required.unwrap_or(false),
        }
    }

    /// Pressable behaviour from this preset.
    #[must_use]
    pub fn pressable_behavior(&self) -> PressableBehavior {
        let mut behavior = PressableBehavior::new();
        behavior.set_disabled(self.disabled.unwrap_or(false));
        behavior.set_loading(self.loading.unwrap_or(false));
        behavior
    }
}

/// Apply an [`InteractionHandlers`] to any element.
pub trait InteractionExt: Sized {
    /// Wrap this element in a plain div carrying the configured
    /// pointer/key handlers (mouse down/up/move, key down/up —
    /// the handlers a stateless `Div` supports). For click,
    /// double-click, and mouse enter/leave (stateful-div
    /// handlers), use [`InteractionExt::interaction_id`].
    /// Inactive configs return the element unchanged.
    fn interaction(self, config: InteractionHandlers) -> gpui::AnyElement
    where
        Self: IntoElement;

    /// Like [`InteractionExt::interaction`] but wraps in a
    /// stateful div keyed by `id`, enabling click, double-click,
    /// and mouse enter/leave handlers.
    fn interaction_id(
        self,
        id: impl Into<gpui::ElementId>,
        config: InteractionHandlers,
    ) -> gpui::AnyElement
    where
        Self: IntoElement;
}

impl<E> InteractionExt for E
where
    E: IntoElement,
{
    fn interaction(self, config: InteractionHandlers) -> gpui::AnyElement
    where
        Self: IntoElement,
    {
        if !config.is_active() {
            return self.into_any_element();
        }
        apply_interaction(div().child(self.into_any_element()), &config)
    }

    fn interaction_id(
        self,
        id: impl Into<gpui::ElementId>,
        config: InteractionHandlers,
    ) -> gpui::AnyElement
    where
        Self: IntoElement,
    {
        if !config.is_active() {
            return self.into_any_element();
        }
        apply_interaction_stateful(id, self.into_any_element(), &config)
    }
}

/// Apply the stateless-`Div` handler subset to an existing `Div`.
pub(crate) fn apply_interaction(
    mut element: Div,
    config: &InteractionHandlers,
) -> gpui::AnyElement {
    if !config.enabled {
        return element.into_any_element();
    }
    if let Some(handler) = &config.on_mouse_down {
        let handler = handler.clone();
        element = element.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_up {
        let handler = handler.clone();
        element = element.on_mouse_up(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_move {
        let handler = handler.clone();
        element = element.on_mouse_move(move |event, window, cx| handler(event, window, cx));
    }
    if let Some(handler) = &config.on_key_down {
        let handler = handler.clone();
        element = element.on_key_down(move |event, window, cx| handler(event, window, cx));
    }
    if let Some(handler) = &config.on_key_up {
        let handler = handler.clone();
        element = element.on_key_up(move |event, window, cx| handler(event, window, cx));
    }
    element.into_any_element()
}

/// Apply the full handler set on a stateful wrapper div keyed by
/// `id` (click/double-click/enter/leave included).
pub(crate) fn apply_interaction_stateful(
    id: impl Into<gpui::ElementId>,
    element: gpui::AnyElement,
    config: &InteractionHandlers,
) -> gpui::AnyElement {
    let mut element = <Div as InteractiveElement>::id(div().child(element), id);
    if !config.enabled {
        return element.into_any_element();
    }
    if config.on_click.is_some() || config.on_double_click.is_some() {
        // GPUI 0.2.2 has no on_double_click; ClickEvent.click_count
        // distinguishes single (1) from double (2+) clicks.
        let single = config.on_click.clone();
        let double = config.on_double_click.clone();
        element = element.on_click(move |event, window, cx| {
            if event.click_count() >= 2 {
                if let Some(handler) = &double {
                    handler(event, window, cx);
                }
            } else if let Some(handler) = &single {
                handler(event, window, cx);
            }
        });
    }
    if let Some(handler) = &config.on_mouse_down {
        let handler = handler.clone();
        element = element.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_up {
        let handler = handler.clone();
        element = element.on_mouse_up(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_move {
        let handler = handler.clone();
        element = element.on_mouse_move(move |event, window, cx| handler(event, window, cx));
    }
    if config.on_mouse_enter.is_some() || config.on_mouse_leave.is_some() {
        // GPUI 0.2.2 Stateful has on_hover (transition-only), which
        // maps exactly onto enter/leave edges.
        let enter = config.on_mouse_enter.clone();
        let leave = config.on_mouse_leave.clone();
        element = element.on_hover(move |hovered, window, cx| {
            if *hovered {
                if let Some(handler) = &enter {
                    handler(window, cx);
                }
            } else if let Some(handler) = &leave {
                handler(window, cx);
            }
        });
    }
    if let Some(handler) = &config.on_key_down {
        let handler = handler.clone();
        element = element.on_key_down(move |event, window, cx| handler(event, window, cx));
    }
    if let Some(handler) = &config.on_key_up {
        let handler = handler.clone();
        element = element.on_key_up(move |event, window, cx| handler(event, window, cx));
    }
    element.into_any_element()
}
