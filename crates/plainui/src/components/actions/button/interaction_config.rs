//! interaction_config (split from `button.rs`; see the parent module docs).

use crate::components::spinner::Spinner;
use crate::components::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::connected::{ConnectedGeometry, GroupOrientation, GroupPosition};
use crate::effects::{EffectConfig, EffectView};
use crate::motion::{AnimatedView, AnimationConfig, AnimationTrigger};
use crate::style::{Style, StyleColor, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, IconSize, Radius, TextSize};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, FocusHandle, Hsla,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement,
    Rgba, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;

use super::button::*;
use super::button_config::*;
use super::core_render::*;
use super::core_types::*;
use super::group::*;
use super::icon_button::*;
use super::split_button::*;
use super::tests::*;
use super::toggle::*;
use super::*;

/// Reusable event-handler bundle (runtime closures — deliberately
/// not part of any `const` config). One definition, applied to many
/// components:
///
/// ```text
/// let interaction = InteractionConfig::new()
///     .on_click(log_click)
///     .on_focus(|w, cx| { /* … */ });
/// let save = interaction.clone().apply(Button::new("Save"));
/// ```
#[derive(Clone)]
pub struct InteractionConfig {
    /// Click handler.
    pub on_click: Option<ClickHandler>,
    /// Focus handler.
    pub on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    /// Blur handler.
    pub on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    /// Mouse-enter handler.
    pub on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    /// Mouse-leave handler.
    pub on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    /// Mouse-move handler.
    pub on_mouse_move: Option<MouseMoveHandler>,
    /// Key-down handler.
    pub on_key_down: Option<KeyDownHandler>,
    /// Key-up handler.
    pub on_key_up: Option<KeyUpHandler>,
}

impl InteractionConfig {
    /// Empty interaction bundle.
    #[must_use]
    pub fn new() -> InteractionConfig {
        InteractionConfig {
            on_click: None,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_mouse_move: None,
            on_key_down: None,
            on_key_up: None,
        }
    }

    /// Set the click handler.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_click = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the focus handler.
    #[must_use]
    pub fn on_focus(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the blur handler.
    #[must_use]
    pub fn on_blur(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the mouse-enter handler.
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the mouse-leave handler.
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the mouse-move handler.
    #[must_use]
    pub fn on_mouse_move(
        mut self,
        handler: impl Fn(&gpui::MouseMoveEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_mouse_move = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the key-down handler.
    #[must_use]
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_key_down = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the key-up handler.
    #[must_use]
    pub fn on_key_up(
        mut self,
        handler: impl Fn(&gpui::KeyUpEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_key_up = Some(std::rc::Rc::new(handler));
        self
    }

    /// Apply to a [`Button`] (set handlers win over previous builders).
    #[must_use]
    pub fn apply(self, mut button: Button) -> Button {
        if let Some(handler) = self.on_click {
            button.on_click = Some(handler);
        }
        if let Some(handler) = self.on_focus {
            button.on_focus = Some(handler);
        }
        if let Some(handler) = self.on_blur {
            button.on_blur = Some(handler);
        }
        if let Some(handler) = self.on_mouse_enter {
            button.on_mouse_enter = Some(handler);
        }
        if let Some(handler) = self.on_mouse_leave {
            button.on_mouse_leave = Some(handler);
        }
        if let Some(handler) = self.on_mouse_move {
            button.on_mouse_move = Some(handler);
        }
        if let Some(handler) = self.on_key_down {
            button.on_key_down = Some(handler);
        }
        if let Some(handler) = self.on_key_up {
            button.on_key_up = Some(handler);
        }
        button
    }

    /// Apply to an [`IconButton`].
    #[must_use]
    pub fn apply_icon_button(self, mut button: IconButton) -> IconButton {
        if let Some(handler) = self.on_click {
            button.on_click = Some(handler);
        }
        if let Some(handler) = self.on_focus {
            button.on_focus = Some(handler);
        }
        if let Some(handler) = self.on_blur {
            button.on_blur = Some(handler);
        }
        if let Some(handler) = self.on_mouse_enter {
            button.on_mouse_enter = Some(handler);
        }
        if let Some(handler) = self.on_mouse_leave {
            button.on_mouse_leave = Some(handler);
        }
        if let Some(handler) = self.on_mouse_move {
            button.on_mouse_move = Some(handler);
        }
        if let Some(handler) = self.on_key_down {
            button.on_key_down = Some(handler);
        }
        if let Some(handler) = self.on_key_up {
            button.on_key_up = Some(handler);
        }
        button
    }

    /// Apply to a [`ToggleButton`].
    #[must_use]
    pub fn apply_toggle_button(self, mut button: ToggleButton) -> ToggleButton {
        if let Some(handler) = self.on_click {
            button.on_click = Some(handler);
        }
        if let Some(handler) = self.on_focus {
            button.on_focus = Some(handler);
        }
        if let Some(handler) = self.on_blur {
            button.on_blur = Some(handler);
        }
        if let Some(handler) = self.on_mouse_enter {
            button.on_mouse_enter = Some(handler);
        }
        if let Some(handler) = self.on_mouse_leave {
            button.on_mouse_leave = Some(handler);
        }
        if let Some(handler) = self.on_mouse_move {
            button.on_mouse_move = Some(handler);
        }
        if let Some(handler) = self.on_key_down {
            button.on_key_down = Some(handler);
        }
        if let Some(handler) = self.on_key_up {
            button.on_key_up = Some(handler);
        }
        button
    }
}
