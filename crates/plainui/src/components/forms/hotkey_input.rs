//! HotkeyInput: captures one keyboard combination inside its
//! own focused control and displays it (`Ctrl+Shift+K` style).
//!
//! Recording is scoped to this control's focus — there is no
//! global key capture. Escape or Backspace clears the binding
//! (Escape itself is never recorded). Modifier-only presses are
//! ignored until a real key arrives.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use gpui::{
    App, Context, FocusHandle, Focusable, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, Render, Styled, Window, div,
};

use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};

/// Hotkey change handler receiving the formatted binding
/// (`""` when cleared).
pub type HotkeyChangeHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

/// Format a keystroke as `Ctrl+Alt+Shift+Meta+Key` (present
/// modifiers only, key lower-cased where single-character).
#[must_use]
pub fn format_hotkey(event: &KeyDownEvent) -> String {
    let keystroke = &event.keystroke;
    let mut parts: Vec<String> = Vec::new();
    if keystroke.modifiers.control {
        parts.push("Ctrl".to_string());
    }
    if keystroke.modifiers.alt {
        parts.push("Alt".to_string());
    }
    if keystroke.modifiers.shift {
        // Shift+letter reads as the capital letter itself;
        // keep the modifier only for non-letter keys.
        if !keystroke.key.chars().all(|ch| ch.is_ascii_alphabetic()) {
            parts.push("Shift".to_string());
        }
    }
    if keystroke.modifiers.platform {
        parts.push("Meta".to_string());
    }
    let key = &keystroke.key;
    parts.push(match key.as_str() {
        " " => "Space".to_string(),
        _ if key.chars().count() == 1 => key.to_uppercase(),
        _ => key.clone(),
    });
    parts.join("+")
}

/// Whether `key` names a modifier press on its own (never a
/// complete binding).
#[must_use]
pub fn is_modifier_only(key: &str) -> bool {
    matches!(
        key.to_ascii_lowercase().as_str(),
        "shift" | "control" | "ctrl" | "alt" | "meta" | "cmd" | "command" | "option" | "super"
    )
}

/// Focus-scoped hotkey recorder entity.
pub struct HotkeyInputState {
    focus: FocusHandle,
    binding: RefCell<String>,
    disabled: Cell<bool>,
    placeholder: RefCell<String>,
    theme: RefCell<Option<Theme>>,
    on_change: RefCell<Option<HotkeyChangeHandler>>,
}

impl std::fmt::Debug for HotkeyInputState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HotkeyInputState")
            .field("binding", &self.binding.borrow().clone())
            .field("disabled", &self.disabled.get())
            .finish_non_exhaustive()
    }
}

impl HotkeyInputState {
    /// New empty hotkey input.
    #[must_use]
    pub fn new(cx: &mut Context<Self>) -> HotkeyInputState {
        HotkeyInputState {
            focus: cx.focus_handle(),
            binding: RefCell::new(String::new()),
            disabled: Cell::new(false),
            placeholder: RefCell::new("Press a shortcut".to_string()),
            theme: RefCell::new(None),
            on_change: RefCell::new(None),
        }
    }

    /// Current formatted binding (`""` when none).
    #[must_use]
    pub fn value(&self) -> String {
        self.binding.borrow().clone()
    }

    /// The recorded keystroke parts, if any.
    #[must_use]
    pub fn binding(&self) -> Option<String> {
        let binding = self.binding.borrow().clone();
        (!binding.is_empty()).then_some(binding)
    }

    /// Set/clear the binding programmatically (no callback).
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        *self.binding.borrow_mut() = value.into();
        cx.notify();
    }

    /// Clear the binding (no callback).
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_value("", cx);
    }

    // -- configuration builders --

    /// Placeholder shown while empty.
    #[must_use]
    pub fn placeholder(self, placeholder: impl Into<String>) -> HotkeyInputState {
        *self.placeholder.borrow_mut() = placeholder.into();
        self
    }

    /// Initial binding text.
    #[must_use]
    pub fn initial_value(self, value: impl Into<String>) -> HotkeyInputState {
        *self.binding.borrow_mut() = value.into();
        self
    }

    /// Disabled state (recording blocked).
    #[must_use]
    pub fn disabled(self, disabled: bool) -> HotkeyInputState {
        self.disabled.set(disabled);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(self, theme: Theme) -> HotkeyInputState {
        *self.theme.borrow_mut() = Some(theme);
        self
    }

    /// Change handler (fires on record and on clear).
    #[must_use]
    pub fn on_change(
        self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> HotkeyInputState {
        *self.on_change.borrow_mut() = Some(Rc::new(handler));
        self
    }

    fn record(&self, formatted: &str, window: &mut Window, cx: &mut App) {
        {
            let mut binding = self.binding.borrow_mut();
            binding.clear();
            binding.push_str(formatted);
        }
        if let Some(handler) = &*self.on_change.borrow() {
            handler(formatted, window, cx);
        }
    }
}

impl Focusable for HotkeyInputState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for HotkeyInputState {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = resolve_theme(self.theme.borrow().clone());
        let tokens = theme.tokens.clone();
        let disabled = self.disabled.get();
        let focused = self.focus.is_focused(window);
        let binding = self.binding.borrow().clone();
        let placeholder = self.placeholder.borrow().clone();

        let border = if disabled {
            SemanticColor::Disabled
        } else if focused {
            SemanticColor::FocusRing
        } else {
            SemanticColor::InputBorder
        };
        let text_color = if disabled {
            SemanticColor::DisabledForeground
        } else if binding.is_empty() {
            SemanticColor::MutedForeground
        } else {
            SemanticColor::InputForeground
        };

        div()
            .id(gpui::ElementId::View(cx.entity_id()))
            .flex()
            .flex_row()
            .items_center()
            .px(tokens.spacing(2.5))
            .py(tokens.spacing(1.5))
            .rounded_token(&tokens, Radius::Md)
            .border_1()
            .border_theme(&theme, border)
            .bg(theme.colors.get(if disabled {
                SemanticColor::Disabled
            } else {
                SemanticColor::Input
            }))
            .track_focus(&self.focus)
            .tab_stop(true)
            .typography_token(&tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
            .text_theme(&theme, text_color)
            .on_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                if this.disabled.get() {
                    return;
                }
                let key = event.keystroke.key.as_str();
                if key == "escape" || key == "backspace" || key == "delete" {
                    this.record("", window, cx);
                    cx.notify();
                    window.prevent_default();
                    return;
                }
                if is_modifier_only(key) {
                    return;
                }
                let formatted = format_hotkey(event);
                this.record(&formatted, window, cx);
                cx.notify();
                window.prevent_default();
            }))
            .child(if binding.is_empty() {
                placeholder
            } else {
                binding
            })
            .into_any_element()
    }
}
