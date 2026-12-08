//! editable (split from `interaction.rs`; see the parent module docs).

use gpui::{
    App, ClickEvent, Div, InteractiveElement, IntoElement, KeyDownEvent, KeyUpEvent,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, StatefulInteractiveElement,
    Window, div,
};
use std::rc::Rc;

use super::behaviors::*;
use super::handlers::*;
use super::preset::*;
use super::states::*;
use super::*;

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
