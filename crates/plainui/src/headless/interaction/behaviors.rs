//! behaviors (split from `interaction.rs`; see the parent module docs).

use super::states::*;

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
    pub(super) config: ToggleBehaviorConfig,
    pub(super) internal: TriState,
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

    fn next_state(self) -> TriState {
        match (self.state(), self.config.allow_indeterminate) {
            // With indeterminate outside the cycle (checkbox
            // semantics), toggling from indeterminate checks.
            (TriState::Unchecked, _) | (TriState::Indeterminate, false) => TriState::Checked,
            (TriState::Checked, true) => TriState::Indeterminate,
            (TriState::Checked, false) | (TriState::Indeterminate, true) => TriState::Unchecked,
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
    /// # Errors
    ///
    /// Returns [`ActionError::Disabled`] while disabled,
    /// [`ActionError::ReadOnly`] while read-only, or
    /// [`ActionError::Unsupported`] for actions other than
    /// `Toggle`/`Invoke`.
    #[allow(clippy::needless_pass_by_value)] // public handler API: action is matched by value like every other handler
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
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ExpandableBehavior {
    pub(super) controlled: Option<bool>,
    pub(super) internal: bool,
    pub(super) disabled: bool,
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
    /// # Errors
    ///
    /// Returns [`ActionError::Disabled`] while disabled, or
    /// [`ActionError::Unsupported`] for other actions.
    #[allow(clippy::needless_pass_by_value)] // public handler API: action is matched by value like every other handler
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
    pub(super) min: f32,
    pub(super) max: f32,
    pub(super) step: Option<f32>,
    pub(super) controlled: Option<f32>,
    pub(super) internal: f32,
    pub(super) disabled: bool,
    pub(super) read_only: bool,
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

    /// Page increment: ten steps (or 10% of range when no step is
    /// set) — the PageUp key behaviour.
    pub fn page_increment(&mut self) -> Option<f32> {
        let delta = self
            .step
            .map_or((self.max - self.min) / 10.0, |step| step * 10.0);
        self.request_set(self.value() + delta)
    }

    /// Page decrement (PageDown).
    pub fn page_decrement(&mut self) -> Option<f32> {
        let delta = self
            .step
            .map_or((self.max - self.min) / 10.0, |step| step * 10.0);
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
    /// # Errors
    ///
    /// Returns [`ActionError::Disabled`] while disabled,
    /// [`ActionError::ReadOnly`] while read-only, or
    /// [`ActionError::Unsupported`] for other actions.
    #[allow(clippy::needless_pass_by_value, clippy::cast_possible_truncation)] // public handler API takes the action by value; SetValue f64 is narrowed to the f32 value domain (request_set clamps)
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
    pub(super) state: PressableState,
    pub(super) loading: bool,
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
    /// # Errors
    ///
    /// Returns [`ActionError::Disabled`] while disabled, or
    /// [`ActionError::Unsupported`] while loading or for actions other
    /// than `Invoke`.
    #[allow(clippy::needless_pass_by_value)] // public handler API: action is matched by value like every other handler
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
    pub(super) count: usize,
    pub(super) disabled: Vec<bool>,
    pub(super) selected: Vec<bool>,
    pub(super) active: Option<usize>,
    pub(super) required: bool,
    pub(super) multiple: bool,
    pub(super) wrap: bool,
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
        if let Some(index) = selected
            && index < self.count
            && !self.disabled[index]
        {
            self.selected[index] = true;
            self.active = Some(index);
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
            if ix < labels.len()
                && !self.disabled.get(ix).copied().unwrap_or(true)
                && labels[ix].to_lowercase().starts_with(&needle)
            {
                self.active = Some(ix);
                return Some(ix);
            }
        }
        None
    }

    /// Handle `Select` semantic actions for `index`.
    /// # Errors
    ///
    /// Returns [`ActionError::Unsupported`] for actions other than
    /// `Select`/`AddToSelection`/`RemoveFromSelection`, for
    /// `AddToSelection` on a single-selection behaviour, or when the
    /// removal target is out of range, disabled, or would remove the
    /// last required selection.
    #[allow(clippy::needless_pass_by_value)] // public handler API: action is matched by value like every other handler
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
    pub(super) controlled: Option<bool>,
    pub(super) internal: bool,
    pub(super) disabled: bool,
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
    /// # Errors
    ///
    /// Returns [`ActionError::Disabled`] while disabled, or
    /// [`ActionError::Unsupported`] for other actions.
    #[allow(clippy::needless_pass_by_value)] // public handler API: action is matched by value like every other handler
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
