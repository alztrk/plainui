//! group (split from `button.rs`; see the parent module docs).

use crate::components::tooltip::IntoTooltipSpec;
use crate::connected::{GroupOrientation, GroupPosition};
use crate::styling::TokenStyleExt;
use gpui::{
    App, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    Window, div,
};
use std::rc::Rc;

use super::button::*;
use super::core_types::*;

/// Joined group of buttons (shared borders, squared inner corners).
#[derive(Debug)]
pub struct ButtonGroup {
    pub(super) buttons: Vec<Button>,
    /// Vertical stacking instead of horizontal.
    pub(super) vertical: bool,
}

impl ButtonGroup {
    /// Group of already-configured buttons.
    #[must_use]
    pub fn new(buttons: Vec<Button>) -> ButtonGroup {
        ButtonGroup {
            buttons,
            vertical: false,
        }
    }

    /// Stack vertically.
    #[must_use]
    pub fn vertical(mut self, vertical: bool) -> ButtonGroup {
        self.vertical = vertical;
        self
    }
}

impl IntoElement for ButtonGroup {
    type Element = Div;

    fn into_element(self) -> Div {
        let count = self.buttons.len();
        let mut element = div().flex();
        element = if self.vertical {
            element.flex_col()
        } else {
            element.flex_row()
        };
        let orientation = if self.vertical {
            GroupOrientation::Vertical
        } else {
            GroupOrientation::Horizontal
        };
        for (index, button) in self.buttons.into_iter().enumerate() {
            let position = GroupPosition::for_index(index, count);
            let join = match position {
                GroupPosition::Single => Join::None,
                GroupPosition::First => Join::First,
                GroupPosition::Middle => Join::Middle,
                GroupPosition::Last => Join::Last,
            };
            element = element.child(button.joined_oriented(join, orientation));
        }
        element
    }
}

/// Toggle change handler: receives the *new* selected value.
pub type ToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`ToggleButton::uncontrolled`].
#[derive(Clone, Debug)]
pub struct ToggleHandle(pub std::rc::Rc<std::cell::Cell<bool>>);

impl ToggleHandle {
    /// New handle with initial value.
    #[must_use]
    pub fn new(selected: bool) -> ToggleHandle {
        ToggleHandle(std::rc::Rc::new(std::cell::Cell::new(selected)))
    }

    /// Current value.
    #[must_use]
    pub fn get(&self) -> bool {
        self.0.get()
    }

    /// Set value.
    pub fn set(&self, selected: bool) {
        self.0.set(selected);
    }
}
