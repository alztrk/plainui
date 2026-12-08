//! states (split from `interaction.rs`; see the parent module docs).

use gpui::{
    App, ClickEvent, Div, InteractiveElement, IntoElement, KeyDownEvent, KeyUpEvent,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, StatefulInteractiveElement,
    Window, div,
};
use std::rc::Rc;

use super::behaviors::*;
use super::editable::*;
use super::handlers::*;
use super::preset::*;
use super::*;

/// Headless press behaviour: pointer/key activation semantics
/// shared by buttons and custom pressable compositions. Pure
/// state — wire the events from any element (or
/// [`InteractionHandlers`]) into the `pointer_*`/`key_*` methods.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PressableState {
    pub(super) hovered: bool,
    pub(super) pressed: bool,
    pub(super) focused: bool,
    pub(super) disabled: bool,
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
    pub(super) checked: bool,
    pub(super) disabled: bool,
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
    pub(super) selected: Option<usize>,
    pub(super) count: usize,
    pub(super) wrap: bool,
    pub(super) disabled: Vec<bool>,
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
