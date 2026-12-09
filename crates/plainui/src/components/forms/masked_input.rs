//! MaskedInput: a text field that formats its value through a
//! mask pattern as the user types, built on the shared
//! `TextInputState` entity (the same entity-wrapping pattern as
//! `NumberInputState`).
//!
//! Pattern language: `0` and `#` are digit slots, `A` is a
//! letter slot, `*` accepts any character; every other
//! character is a fixed literal emitted between filled slots
//! (e.g. `"0000-00-00"` for a date). Non-matching typed
//! characters are skipped; the formatted result is written
//! back into the inner field and reported through `on_change`.
//!
//! Create it like the number input itself:
//! `cx.new(|cx| MaskedInputState::new(cx, "0000-00-00"))` and
//! embed the entity as a child element.
//!
//! Limitation: formatting writes the value back through
//! `TextInputState::set_value`, which places the selection at
//! the end — mid-string edits therefore re-anchor the caret to
//! the end (the common append/backspace flow is unaffected).

use crate::components::text_input::TextInputState;
use crate::theme::Theme;
use gpui::{
    App, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Window, div,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Mask change handler receiving the formatted value.
pub type MaskedHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

/// Whether `ch` satisfies the mask slot `slot`.
fn slot_accepts(slot: char, ch: char) -> bool {
    match slot {
        '0' | '#' => ch.is_ascii_digit(),
        'A' => ch.is_alphabetic(),
        '*' => true,
        _ => false,
    }
}

/// Whether `pattern_char` is a mask slot.
fn is_slot(pattern_char: char) -> bool {
    matches!(pattern_char, '0' | '#' | 'A' | '*')
}

/// Format `raw` through `pattern`: slot characters (`0`/`#`
/// digit, `A` letter, `*` any) consume the next matching
/// character from `raw` (skipping non-matching ones); literal
/// characters are emitted only once a following slot is filled
/// (no trailing literals).
#[must_use]
pub fn format_with_mask(pattern: &str, raw: &str) -> String {
    let mut out = String::new();
    let mut pending_literals = String::new();
    let mut candidates = raw.chars();
    for pattern_char in pattern.chars() {
        if is_slot(pattern_char) {
            let accepted = candidates
                .by_ref()
                .find(|ch| slot_accepts(pattern_char, *ch));
            match accepted {
                Some(ch) => {
                    out.push_str(&pending_literals);
                    pending_literals.clear();
                    out.push(ch);
                }
                None => break,
            }
        } else {
            pending_literals.push(pattern_char);
        }
    }
    out
}

struct MaskCore {
    pattern: String,
    disabled: Cell<bool>,
    read_only: Cell<bool>,
    placeholder: RefCell<String>,
    initial: RefCell<Option<String>>,
    last_formatted: RefCell<String>,
    applying: Cell<bool>,
    theme: RefCell<Option<Theme>>,
    on_change: RefCell<Option<MaskedHandler>>,
    // Builder generation vs. last-applied-to-inner generation.
    generation: Cell<u64>,
    applied_generation: Cell<u64>,
}

impl MaskCore {
    fn bump(&self) {
        self.generation.set(self.generation.get() + 1);
    }

    /// Format an edited value and write it back into the inner
    /// field (guarded against reentrancy). Fires `on_change`
    /// with the formatted value when it differs from the last
    /// formatted value.
    fn apply_edit(
        &self,
        raw: &str,
        input: &Entity<TextInputState>,
        window: &mut Window,
        cx: &mut App,
    ) {
        if self.applying.get() {
            return;
        }
        let formatted = format_with_mask(&self.pattern, raw);
        if formatted != *self.last_formatted.borrow() {
            *self.last_formatted.borrow_mut() = formatted.clone();
            self.applying.set(true);
            input.update(cx, |state, inner_cx| {
                if state.set_value(formatted.clone()) {
                    inner_cx.notify();
                }
            });
            self.applying.set(false);
            if let Some(handler) = &*self.on_change.borrow() {
                handler(&formatted, window, cx);
            }
        }
    }
}

/// Masked input entity (owning a `TextInputState`).
pub struct MaskedInputState {
    core: Rc<MaskCore>,
    input: Entity<TextInputState>,
}

impl std::fmt::Debug for MaskedInputState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MaskedInputState")
            .field("pattern", &self.core.pattern)
            .field("value", &self.core.last_formatted.borrow())
            .field("disabled", &self.core.disabled.get())
            .finish_non_exhaustive()
    }
}

impl MaskedInputState {
    /// New masked input for `pattern` (e.g. `"0000-00-00"`).
    #[must_use]
    pub fn new(cx: &mut Context<Self>, pattern: impl Into<String>) -> MaskedInputState {
        let core = Rc::new(MaskCore {
            pattern: pattern.into(),
            disabled: Cell::new(false),
            read_only: Cell::new(false),
            placeholder: RefCell::new(String::new()),
            initial: RefCell::new(None),
            last_formatted: RefCell::new(String::new()),
            applying: Cell::new(false),
            theme: RefCell::new(None),
            on_change: RefCell::new(None),
            generation: Cell::new(1),
            applied_generation: Cell::new(0),
        });
        let input = {
            let text_core = core.clone();
            let input_slot: Rc<RefCell<Option<Entity<TextInputState>>>> =
                Rc::new(RefCell::new(None));
            let handler_input_slot = input_slot.clone();
            let created = cx.new(|inner_cx| {
                // The entity does not exist yet inside its own
                // constructor; the slot is filled right after
                // creation below, before any edit can occur
                // (the `NumberInputState` pattern).
                TextInputState::new(inner_cx).on_change(move |text: &str, window, app| {
                    let Some(input) = handler_input_slot.borrow().clone() else {
                        return;
                    };
                    text_core.apply_edit(text, &input, window, app);
                })
            });
            *input_slot.borrow_mut() = Some(created.clone());
            created
        };
        MaskedInputState { core, input }
    }

    /// The wrapped text-input entity (escape hatch).
    #[must_use]
    pub fn text_input(&self) -> Entity<TextInputState> {
        self.input.clone()
    }

    /// Mask pattern.
    #[must_use]
    pub fn pattern(&self) -> &str {
        &self.core.pattern
    }

    /// Current formatted value.
    #[must_use]
    pub fn value(&self) -> String {
        self.core.last_formatted.borrow().clone()
    }

    /// Programmatically set the value (formatted through the
    /// mask; does not fire `on_change`).
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        let formatted = format_with_mask(&self.core.pattern, &value.into());
        *self.core.last_formatted.borrow_mut() = formatted.clone();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            if state.set_value(formatted) {
                inner_cx.notify();
            }
        });
        cx.notify();
    }

    /// Initial value (formatted through the mask on first render).
    #[must_use]
    pub fn initial_value(self, value: impl Into<String>) -> MaskedInputState {
        *self.core.initial.borrow_mut() = Some(value.into());
        self.core.bump();
        self
    }

    /// Placeholder text shown while empty.
    #[must_use]
    pub fn placeholder(self, placeholder: impl Into<String>) -> MaskedInputState {
        *self.core.placeholder.borrow_mut() = placeholder.into();
        self.core.bump();
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> MaskedInputState {
        self.core.disabled.set(disabled);
        self.core.bump();
        self
    }

    /// Read-only state (typing blocked, focus kept).
    #[must_use]
    pub fn read_only(self, read_only: bool) -> MaskedInputState {
        self.core.read_only.set(read_only);
        self.core.bump();
        self
    }

    /// Theme for the inner field.
    #[must_use]
    pub fn theme(self, theme: Theme) -> MaskedInputState {
        *self.core.theme.borrow_mut() = Some(theme);
        self.core.bump();
        self
    }

    /// Change handler receiving formatted values (never fired
    /// by external `set_value` sync).
    #[must_use]
    pub fn on_change(
        self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> MaskedInputState {
        *self.core.on_change.borrow_mut() = Some(Rc::new(handler));
        self
    }

    fn sync_inner(&self, cx: &mut Context<Self>) {
        // An initial value is applied once, on first render,
        // independent of the builder generation gate below.
        if let Some(raw) = self.core.initial.borrow_mut().take() {
            let formatted = format_with_mask(&self.core.pattern, &raw);
            *self.core.last_formatted.borrow_mut() = formatted.clone();
            let input = self.input.clone();
            input.update(cx, |state, inner_cx| {
                if state.set_value(formatted) {
                    inner_cx.notify();
                }
            });
        }
        if self.core.generation.get() == self.core.applied_generation.get() {
            return;
        }
        self.core.applied_generation.set(self.core.generation.get());
        let disabled = self.core.disabled.get();
        let read_only = self.core.read_only.get();
        let placeholder = self.core.placeholder.borrow().clone();
        let theme = self.core.theme.borrow().clone();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            state.set_disabled(disabled);
            state.set_readonly(read_only);
            state.set_placeholder(placeholder);
            if let Some(theme) = theme {
                state.set_theme(theme, inner_cx);
            }
        });
    }
}

impl Render for MaskedInputState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_inner(cx);
        div().flex().child(div().flex_1().child(self.input.clone()))
    }
}
