//! group (split from `button.rs`; see the parent module docs).
//!
//! Toolbar semantics: the group registers as a `Toolbar`
//! accessibility node (same `wrap_accessible` pattern as the
//! radio/tabs containers) and — when at least two buttons carry a
//! focus handle — arrow keys rove focus between them along the
//! group orientation (Left/Right horizontally, Up/Down vertically,
//! plus Home/End), reusing [`crate::focus::roving_index`] instead
//! of a group-local focus system. `AccessibilityInfo` has no
//! orientation field, so orientation is expressed through the
//! layout direction and the roving axis rather than published
//! a11y state.

use crate::components::tooltip::IntoTooltipSpec;
use crate::connected::{GroupOrientation, GroupPosition};
use crate::styling::TokenStyleExt;
use gpui::{
    AnyElement, App, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div,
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
    /// Roving arrow-key navigation between focusable buttons.
    pub(super) roving_navigation: bool,
    /// Container semantics (Toolbar role by default).
    pub(super) accessibility: crate::accessibility::AccessibilityInfo,
}

impl ButtonGroup {
    /// Group of already-configured buttons.
    #[must_use]
    pub fn new(buttons: Vec<Button>) -> ButtonGroup {
        ButtonGroup {
            buttons,
            vertical: false,
            roving_navigation: true,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Toolbar,
            ),
        }
    }

    /// Stack vertically.
    #[must_use]
    pub fn vertical(mut self, vertical: bool) -> ButtonGroup {
        self.vertical = vertical;
        self
    }

    /// Roving arrow-key navigation (default on): Left/Right move
    /// focus in a horizontal group, Up/Down in a vertical one,
    /// Home/End jump to the ends. Only buttons with a
    /// [`FocusHandle`] participate (disabled/loading buttons are
    /// skipped); with fewer than two such buttons this is a no-op.
    #[must_use]
    pub fn roving_navigation(mut self, enabled: bool) -> ButtonGroup {
        self.roving_navigation = enabled;
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> ButtonGroup {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name for the toolbar container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> ButtonGroup {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description for the toolbar container.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> ButtonGroup {
        self.accessibility.description = Some(description.into());
        self
    }
}

impl IntoElement for ButtonGroup {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let mut buttons = self.buttons;
        // Roving focus: compose each focusable button's existing
        // key-down handler (the handler core_render attaches only
        // when a focus handle is set) with orientation-aware
        // roving over the group's handles — the same handles the
        // buttons already track focus with, moved through the
        // shared `crate::focus` helpers.
        if self.roving_navigation {
            let handles: Vec<FocusHandle> = buttons
                .iter()
                .filter(|button| !button.disabled && !button.loading)
                .filter_map(|button| button.focus_handle.clone())
                .collect();
            if handles.len() >= 2 {
                let vertical = self.vertical;
                for button in buttons.iter_mut() {
                    if button.disabled || button.loading || button.focus_handle.is_none() {
                        continue;
                    }
                    let handles = handles.clone();
                    let previous: Option<super::KeyDownHandler> = button.on_key_down.take();
                    button.on_key_down = Some(Rc::new(move |event, window, cx| {
                        if let Some(previous) = &previous {
                            previous(event, window, cx);
                        }
                        let key = event.keystroke.key.as_str();
                        let canonical = match (key, vertical) {
                            ("right", false) | ("down", true) => Some("right"),
                            ("left", false) | ("up", true) => Some("left"),
                            ("home" | "end", _) => Some(key),
                            _ => None,
                        };
                        let Some(canonical) = canonical else {
                            return;
                        };
                        let Some(current) =
                            handles.iter().position(|handle| handle.is_focused(window))
                        else {
                            return;
                        };
                        if let Some(next) =
                            crate::focus::roving_index(current, handles.len(), canonical)
                        {
                            handles[next].focus(window);
                            crate::focus::track(window, &handles[next]);
                            cx.stop_propagation();
                        }
                    }));
                }
            }
        }
        let count = buttons.len();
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
        for (index, button) in buttons.into_iter().enumerate() {
            let position = GroupPosition::for_index(index, count);
            let join = match position {
                GroupPosition::Single => Join::None,
                GroupPosition::First => Join::First,
                GroupPosition::Middle => Join::Middle,
                GroupPosition::Last => Join::Last,
            };
            element = element.child(button.joined_oriented(join, orientation));
        }
        crate::accessibility::wrap_accessible(element.into_any_element(), self.accessibility, None)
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
