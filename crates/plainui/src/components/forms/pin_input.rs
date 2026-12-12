//! PinInput: PIN-style masked code entry over the shared
//! [`OTPInput`] implementation.
//!
//! OTPInput and PinInput share identical editing behaviour
//! (boxes, caret, paste, automation writes); they differ only in
//! defaults: PinInput masks digits by default (`.masked(true)`)
//! and defaults to a 4-box length. One implementation, two
//! builders — no duplicated editing engine.

use gpui::{App, ElementId, FocusHandle, IntoElement, Window};

use crate::components::forms::otp_input::{OTPInput, OTPInputHandle};

/// Shared handle for [`PinInput`] (same state type as OTP).
pub type PinInputHandle = OTPInputHandle;

/// Masked code input (see module docs).
pub struct PinInput {
    inner: OTPInput,
}

impl PinInput {
    /// New controlled PIN input holding `value` (default length
    /// 4, masked).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: impl Into<String>) -> PinInput {
        PinInput {
            inner: OTPInput::new(id, value).length(4).masked(true),
        }
    }

    /// Uncontrolled PIN input backed by a shared handle.
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: OTPInputHandle) -> PinInput {
        PinInput {
            inner: OTPInput::uncontrolled(id, handle).length(4).masked(true),
        }
    }

    /// Number of boxes.
    #[must_use]
    pub fn length(mut self, length: usize) -> PinInput {
        self.inner = self.inner.length(length);
        self
    }

    /// Show digits instead of bullets.
    #[must_use]
    pub fn masked(mut self, masked: bool) -> PinInput {
        self.inner = self.inner.masked(masked);
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> PinInput {
        self.inner = self.inner.disabled(disabled);
        self
    }

    /// Focus handle enabling keyboard entry.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> PinInput {
        self.inner = self.inner.focus_handle(handle);
        self
    }

    /// Change handler.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> PinInput {
        self.inner = self.inner.on_change(handler);
        self
    }

    /// Completion handler (fires at full length).
    #[must_use]
    pub fn on_complete(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> PinInput {
        self.inner = self.inner.on_complete(handler);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: crate::theme::Theme) -> PinInput {
        self.inner = self.inner.theme(theme);
        self
    }
}

impl IntoElement for PinInput {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        self.inner.into_element()
    }
}
