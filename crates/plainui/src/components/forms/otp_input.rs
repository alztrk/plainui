//! OTPInput: a one-time-code field of N digit boxes (default
//! 6) over a single hidden editing state.
//!
//! Controlled: pass the current digits to [`OTPInput::new`]
//! (non-digits are filtered, the value is truncated to
//! `.length(..)`) and keep them in sync from `on_change`;
//! `on_complete` fires when an edit makes the value reach the
//! full length. Uncontrolled: back it with an
//! [`OTPInputHandle`], which also carries the caret between
//! renders (in controlled mode the caret is at the end, and
//! clicking an earlier box truncates the value there through
//! `on_change`).
//!
//! Keyboard (needs `.focus_handle(..)`): digits insert at the
//! caret, Backspace/Delete remove, Left/Right/Home/End move
//! the caret (uncontrolled), Ctrl/Cmd+V pastes digits from the
//! clipboard, and digit characters arriving via `key_char`
//! (including multi-digit sequences) are inserted as well.
//! Clicking a box focuses the root and moves the caret there.
//! The root exposes the existing `TextInput` accessibility
//! role with a "`{entered} of {length} digits entered`"
//! value text; individual boxes are presentational.

use crate::accessibility::{AccessibilityInfo, SemanticRole};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// OTP change handler receiving the new digit string.
pub type OtpChangeHandler = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;

/// OTP completion handler receiving the full digit string
/// (fires when an edit reaches the configured length).
pub type OtpCompleteHandler = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;

/// Digits only (ASCII), in order.
fn digits_of(text: &str) -> String {
    text.chars().filter(|ch| ch.is_ascii_digit()).collect()
}

/// Shared uncontrolled state for [`OTPInput::uncontrolled`]:
/// the digit string plus the caret index, carried between
/// renders like the other PlainUI handles.
#[derive(Clone, Debug)]
pub struct OTPInputHandle {
    value: Rc<RefCell<String>>,
    caret: Rc<Cell<usize>>,
}

impl OTPInputHandle {
    /// New handle holding `value` (digits only; caret at the end).
    #[must_use]
    pub fn new(value: impl Into<String>) -> OTPInputHandle {
        let digits = digits_of(&value.into());
        let caret = digits.chars().count();
        OTPInputHandle {
            value: Rc::new(RefCell::new(digits)),
            caret: Rc::new(Cell::new(caret)),
        }
    }

    /// Current digit string.
    #[must_use]
    pub fn get(&self) -> String {
        self.value.borrow().clone()
    }

    /// Set the digit string (digits only; caret moves to the end).
    pub fn set(&self, value: impl Into<String>) {
        let digits = digits_of(&value.into());
        self.caret.set(digits.chars().count());
        *self.value.borrow_mut() = digits;
    }

    /// Caret index (0..=digit count, clamped when read).
    #[must_use]
    pub fn caret(&self) -> usize {
        self.caret.get()
    }

    /// Set the caret index (clamped to the digit count when read).
    pub fn set_caret(&self, caret: usize) {
        self.caret.set(caret);
    }
}

/// N-box one-time-code input.
pub struct OTPInput {
    id: ElementId,
    theme: Option<Theme>,
    length: usize,
    value: String,
    handle: Option<OTPInputHandle>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<OtpChangeHandler>,
    on_complete: Option<OtpCompleteHandler>,
    styles: StyleProps,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for OTPInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OTPInput")
            .field("length", &self.length)
            .field(
                "digits",
                &self.value.chars().filter(|c| c.is_ascii_digit()).count(),
            )
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl OTPInput {
    /// New controlled OTP input holding `value` (digits are
    /// filtered and truncated to the length when rendered).
    /// Default length is 6; set it with `.length(..)`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: impl Into<String>) -> OTPInput {
        OTPInput {
            id: id.into(),
            theme: None,
            length: 6,
            value: value.into(),
            handle: None,
            disabled: false,
            focus_handle: None,
            on_change: None,
            on_complete: None,
            styles: StyleProps::default(),
            accessibility: AccessibilityInfo::for_role(SemanticRole::TextInput),
        }
    }

    /// Uncontrolled OTP input backed by a shared
    /// [`OTPInputHandle`] (digits and caret live in the handle).
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: OTPInputHandle) -> OTPInput {
        OTPInput {
            handle: Some(handle),
            ..OTPInput::new(id, String::new())
        }
    }

    /// Number of digit boxes (default 6, minimum 1).
    #[must_use]
    pub fn length(mut self, length: usize) -> OTPInput {
        self.length = length.max(1);
        self
    }

    /// Disabled state (editing and box clicks blocked).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> OTPInput {
        self.disabled = disabled;
        self
    }

    /// Focus handle on the root: enables keyboard entry and
    /// box-click focusing.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> OTPInput {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler receiving the new digit string after
    /// every accepted edit.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> OTPInput {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Completion handler fired when an edit makes the value
    /// reach the configured length.
    #[must_use]
    pub fn on_complete(
        mut self,
        handler: impl Fn(String, &mut Window, &mut App) + 'static,
    ) -> OTPInput {
        self.on_complete = Some(Rc::new(handler));
        self
    }

    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> OTPInput {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> OTPInput {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of the digit boxes).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> OTPInput {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> OTPInput {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> OTPInput {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> OTPInput {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> OTPInput {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> OTPInput {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> OTPInput {
        self.styles.disabled = build(Style::new());
        self
    }
}

/// Commit an edit: store into the handle (when uncontrolled),
/// fire `on_change`, and fire `on_complete` when the new value
/// first reaches `length` digits. Returns whether the value
/// changed.
#[allow(clippy::too_many_arguments)]
fn commit_otp(
    handle: &Option<OTPInputHandle>,
    on_change: &Option<OtpChangeHandler>,
    on_complete: &Option<OtpCompleteHandler>,
    previous: &str,
    next: String,
    caret: usize,
    length: usize,
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if next == previous {
        return false;
    }
    let complete = next.chars().count() == length;
    if let Some(handle) = handle {
        handle.set(next.clone());
        handle.set_caret(caret.min(next.chars().count()));
    }
    if let Some(handler) = on_change {
        handler(next.clone(), window, cx);
    }
    if complete && let Some(handler) = on_complete {
        handler(next, window, cx);
    }
    true
}

/// Insert `inserted` digits at `caret` in `current`, truncated
/// to `length`; returns the new string and caret.
fn insert_at(current: &str, caret: usize, inserted: &str, length: usize) -> (String, usize) {
    let chars: Vec<char> = current.chars().collect();
    let caret = caret.min(chars.len());
    let insert_chars: Vec<char> = inserted.chars().filter(|c| c.is_ascii_digit()).collect();
    let mut next: Vec<char> = Vec::with_capacity(chars.len() + insert_chars.len());
    next.extend_from_slice(&chars[..caret]);
    next.extend_from_slice(&insert_chars);
    next.extend_from_slice(&chars[caret..]);
    next.truncate(length);
    let next_caret = (caret + insert_chars.len()).min(next.len());
    (next.into_iter().collect(), next_caret)
}

impl IntoElement for OTPInput {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let length = self.length;
        let raw = match &self.handle {
            Some(handle) => handle.get(),
            None => self.value.clone(),
        };
        let digits: String = digits_of(&raw).chars().take(length).collect();
        let digit_chars: Vec<char> = digits.chars().collect();
        let digit_count = digit_chars.len();
        let caret = match &self.handle {
            Some(handle) => handle.caret().min(digit_count),
            None => digit_count,
        };
        let active_index = caret.min(length - 1);

        let mut a11y_info = self.accessibility.clone();
        a11y_info.value_text = Some(format!("{digit_count} of {length} digits entered").into());
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();

        let box_size = tokens.control_height(ControlSize::Md);
        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .cursor(if self.disabled {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::PointingHand
            });

        for index in 0..length {
            let is_active = index == active_index;
            let digit = digit_chars.get(index).copied();
            let border_color = if self.disabled {
                colors.get(SemanticColor::Border)
            } else if is_active {
                colors.primary
            } else {
                colors.input_border
            };
            let background = if self.disabled {
                colors.get(SemanticColor::Disabled)
            } else {
                colors.get(SemanticColor::Surface)
            };
            let mut bx = div()
                .id(gpui::ElementId::NamedChild(
                    Box::new(self.id.clone()),
                    format!("box-{index}").into(),
                ))
                .flex()
                .items_center()
                .justify_center()
                .w(box_size)
                .h(box_size)
                .rounded_token(tokens, Radius::Md)
                .border_1()
                .border_color(border_color)
                .bg(background)
                .typography_token(tokens, TextSize::Base, Weight::Medium, LineHeight::Snug)
                .text_theme(
                    &theme,
                    if self.disabled {
                        SemanticColor::DisabledForeground
                    } else {
                        SemanticColor::Foreground
                    },
                );
            if let Some(digit) = digit {
                bx = bx.child(digit.to_string());
            }
            if !self.disabled {
                let click_handle = self.handle.clone();
                let click_change = self.on_change.clone();
                let click_complete = self.on_complete.clone();
                let click_digits = digits.clone();
                let click_focus = self.focus_handle.clone();
                bx = bx.on_click(move |_event: &ClickEvent, window, cx| {
                    if let Some(focus) = &click_focus {
                        focus.focus(window);
                    }
                    // Move the caret to this box: keep digits
                    // before it and drop the rest (retype from
                    // here). In controlled mode this flows
                    // through on_change like any other edit.
                    let keep: String = click_digits.chars().take(index).collect();
                    commit_otp(
                        &click_handle,
                        &click_change,
                        &click_complete,
                        &click_digits,
                        keep,
                        index,
                        length,
                        window,
                        cx,
                    );
                });
            }
            root = root.child(bx);
        }

        if !self.disabled {
            if let Some(focus) = &self.focus_handle {
                root = root.track_focus(focus).tab_stop(true);
                let handler_digits = digits.clone();
                let handler_caret = caret;
                let key_handle = self.handle.clone();
                let key_change = self.on_change.clone();
                let key_complete = self.on_complete.clone();
                root = root.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let key = event.keystroke.key.as_str();
                    let current = handler_digits.clone();
                    let apply =
                        |next: String, next_caret: usize, window: &mut Window, cx: &mut App| {
                            commit_otp(
                                &key_handle,
                                &key_change,
                                &key_complete,
                                &current,
                                next,
                                next_caret,
                                length,
                                window,
                                cx,
                            );
                        };
                    match key {
                        "backspace" => {
                            if handler_caret > 0 {
                                let mut chars: Vec<char> = current.chars().collect();
                                chars.remove(handler_caret - 1);
                                let next: String = chars.into_iter().collect();
                                apply(next, handler_caret - 1, window, cx);
                            }
                        }
                        "delete" => {
                            if handler_caret < current.chars().count() {
                                let mut chars: Vec<char> = current.chars().collect();
                                chars.remove(handler_caret);
                                let next: String = chars.into_iter().collect();
                                apply(next, handler_caret, window, cx);
                            }
                        }
                        "left" => {
                            if let Some(handle) = &key_handle {
                                handle.set_caret(handler_caret.saturating_sub(1));
                            }
                        }
                        "right" => {
                            if let Some(handle) = &key_handle {
                                handle.set_caret((handler_caret + 1).min(current.chars().count()));
                            }
                        }
                        "home" => {
                            if let Some(handle) = &key_handle {
                                handle.set_caret(0);
                            }
                        }
                        "end" => {
                            if let Some(handle) = &key_handle {
                                handle.set_caret(current.chars().count());
                            }
                        }
                        _ if event.keystroke.modifiers.secondary() && key == "v" => {
                            if let Some(text) =
                                cx.read_from_clipboard().and_then(|item| item.text())
                            {
                                let inserted = digits_of(&text);
                                if !inserted.is_empty() {
                                    let (next, next_caret) =
                                        insert_at(&current, handler_caret, &inserted, length);
                                    apply(next, next_caret, window, cx);
                                }
                            }
                        }
                        _ => {
                            let inserted_text = event.keystroke.key_char.as_deref().unwrap_or(key);
                            let inserted = digits_of(inserted_text);
                            if !inserted.is_empty() {
                                let (next, next_caret) =
                                    insert_at(&current, handler_caret, &inserted, length);
                                apply(next, next_caret, window, cx);
                            }
                        }
                    }
                });
                let focus = self.focus_handle.clone();
                root = root.on_click(move |_event: &ClickEvent, window, _cx| {
                    if let Some(handle) = &focus {
                        handle.focus(window);
                    }
                });
            }
        }

        let styled = self.styles.apply_all(root, &theme, self.disabled);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, a11y_focus)
    }
}
