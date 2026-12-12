//! alert_dialog (split from `overlays.rs`; see the parent module docs).

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::overlay_layer::LayerContext;
use crate::overlay::{DismissConfig, DismissReason, OverlayKind};
use crate::slots::Slot;
use crate::theme::Theme;
use gpui::{App, ElementId, FocusHandle, IntoElement, ParentElement, Styled, Window, div};
use std::rc::Rc;

use super::dialog::*;

/// Shared uncontrolled open state for
/// [`AlertDialog::uncontrolled`] (same handle type as `Dialog`).
pub type AlertDialogHandle = DialogHandle;

/// Confirm/cancel handler (runs the caller's action; the dialog
/// itself never performs destructive work).
pub(crate) type AlertDialogHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Alert dialog: a Dialog preset with strict dismissal by default
/// and confirm/cancel actions. It never performs destructive work
/// itself — actions run only through user callbacks.
pub struct AlertDialog {
    pub(super) dialog: Dialog,
    pub(super) confirm_label: String,
    pub(super) cancel_label: Option<String>,
    pub(super) on_confirm: Option<AlertDialogHandler>,
    pub(super) on_cancel: Option<AlertDialogHandler>,
    pub(super) destructive: bool,
}

impl AlertDialog {
    /// New alert dialog (outside-click dismissal off by default).
    #[must_use]
    pub fn new() -> AlertDialog {
        let mut dialog = Dialog::new();
        dialog.config.dismiss = DismissConfig::strict().on_escape(true);
        dialog.kind = OverlayKind::AlertDialog;
        dialog.accessibility = AccessibilityInfo::for_role(SemanticRole::AlertDialog);
        dialog.close_button = false;
        AlertDialog {
            dialog,
            confirm_label: "OK".to_string(),
            cancel_label: None,
            on_confirm: None,
            on_cancel: None,
            destructive: false,
        }
    }

    /// Uncontrolled alert dialog backed by a shared handle
    /// (handle wins over `.open(..)`; `on_open_change` still
    /// fires when set).
    #[must_use]
    pub fn uncontrolled(handle: AlertDialogHandle) -> AlertDialog {
        let mut alert = AlertDialog::new();
        alert.dialog = Dialog::uncontrolled(handle);
        // `uncontrolled` re-runs Dialog::new, which would lose the
        // alert presets set above; re-apply them.
        alert.dialog.kind = OverlayKind::AlertDialog;
        alert.dialog.accessibility = AccessibilityInfo::for_role(SemanticRole::AlertDialog);
        alert.dialog.close_button = false;
        alert.dialog.config.dismiss = DismissConfig::strict().on_escape(true);
        alert
    }

    /// Requested writing direction (forwarded to the dialog).
    #[must_use]
    pub fn direction(mut self, direction: crate::text_engine::ParagraphDirection) -> AlertDialog {
        self.dialog = self.dialog.direction(direction);
        self
    }

    /// Title text.
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> AlertDialog {
        self.dialog = self.dialog.title(title);
        self
    }

    /// Description text.
    #[must_use]
    pub fn description(mut self, description: impl Into<gpui::SharedString>) -> AlertDialog {
        self.dialog = self.dialog.description(description);
        self
    }

    /// Body content.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> AlertDialog {
        self.dialog = self.dialog.content(content);
        self
    }

    /// Confirm button label + handler (runs handler, then closes).
    #[must_use]
    pub fn confirm(
        mut self,
        label: impl Into<String>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> AlertDialog {
        self.confirm_label = label.into();
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    /// Cancel button label + handler (runs handler, then closes).
    #[must_use]
    pub fn cancel(
        mut self,
        label: impl Into<String>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> AlertDialog {
        self.cancel_label = Some(label.into());
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    /// Destructive confirm styling (does not execute anything itself).
    #[must_use]
    pub fn destructive(mut self, value: bool) -> AlertDialog {
        self.destructive = value;
        self
    }

    /// Reusable configuration. The underlying dialog constructor
    /// auto-applies the global/scoped `dialog` config and named
    /// preset first; this explicit `.config(..)` overrides them
    /// (the strict alert-dismissal defaults set by `new` are kept
    /// unless this config replaces them).
    #[must_use]
    pub fn config(mut self, config: DialogConfig) -> AlertDialog {
        self.dialog = self.dialog.config(config);
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> AlertDialog {
        self.dialog = self.dialog.open(open);
        self
    }

    /// Open-change notification.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> AlertDialog {
        self.dialog = self.dialog.on_open_change(handler);
        self
    }

    /// Focus handles inside the dialog (trap order; first is initial).
    #[must_use]
    pub fn focus_handles(mut self, handles: Vec<FocusHandle>) -> AlertDialog {
        self.dialog = self.dialog.focus_handles(handles);
        self
    }

    /// Explicit identity.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> AlertDialog {
        self.dialog = self.dialog.id(id);
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> AlertDialog {
        self.dialog = self.dialog.key(key);
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> AlertDialog {
        self.dialog = self.dialog.theme(theme);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> AlertDialog {
        self.dialog = self.dialog.accessibility(config);
        self
    }
}

impl Default for AlertDialog {
    fn default() -> AlertDialog {
        AlertDialog::new()
    }
}

impl IntoElement for AlertDialog {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        let AlertDialog {
            mut dialog,
            confirm_label,
            cancel_label,
            on_confirm,
            on_cancel,
            destructive,
        } = self;
        let actions = Slot::context_factory(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let mut row = div()
                .flex()
                .flex_row()
                .justify_end()
                .gap(theme.tokens.spacing(2.0));
            if let Some(label) = &cancel_label {
                let actions = ctx.actions.clone();
                let label = label.clone();
                let cancel_handler = on_cancel.clone();
                row = row.child(
                    crate::components::button::Button::new(gpui::SharedString::from(label))
                        .variant(crate::components::button::ButtonVariant::Secondary)
                        .on_click(move |_event, window, cx| {
                            if let Some(handler) = &cancel_handler {
                                handler(window, cx);
                            }
                            actions.close(window, cx, DismissReason::ActionSelected);
                        })
                        .into_any_element(),
                );
            }
            let actions = ctx.actions.clone();
            let confirm_handler = on_confirm.clone();
            row = row.child(
                crate::components::button::Button::new(gpui::SharedString::from(
                    confirm_label.clone(),
                ))
                .variant(if destructive {
                    crate::components::button::ButtonVariant::Destructive
                } else {
                    crate::components::button::ButtonVariant::Solid
                })
                .on_click(move |_event, window, cx| {
                    if let Some(handler) = &confirm_handler {
                        handler(window, cx);
                    }
                    actions.close(window, cx, DismissReason::ActionSelected);
                })
                .into_any_element(),
            );
            row.into_any_element()
        });
        dialog.actions = actions;
        dialog.into_element()
    }
}
