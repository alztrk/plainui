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
//! role; individual boxes are presentational. Following the
//! `TextInput` convention for non-password fields, both the
//! UIA Value pattern (`value_text`) and the Text pattern
//! (`text_value`) carry the raw digit string verbatim, so a
//! Value-pattern read/write round-trips exactly (a client
//! writing the read value back gets the same digits). The
//! "`{entered} of {length} digits entered`" count prose lives
//! in the accessible description instead (appended after any
//! user-supplied description). The caret is exposed as a
//! collapsed selection range (`selection_start` =
//! `selection_end` = caret byte offset; digits are ASCII, so
//! byte offset == char index): UIA Text reports it via
//! `GetSelection`/`SupportedTextSelection`. There is still no
//! selection model — automation `SetTextSelection` remains
//! `Unsupported` (no way to set a non-collapsed selection).
//! Digits are visible in the boxes unless `.masked(true)` is
//! set (bullets, PIN-style); masking is presentation only.
//!
//! Automation writes: `SetText(String)` (UIA Value pattern —
//! `SetValue` on an Edit control arrives as text) and
//! `SetValue(f64)` (programmatic clients) both *replace* the
//! whole value: non-digits are filtered out (the same rule as
//! construction and paste), the result is truncated to
//! `.length(..)`, the caret moves to the end, and the edit goes
//! through the same [`commit_otp`] path as typing/paste — one
//! `on_change` with the full new digit string, plus `on_complete`
//! when it reaches the configured length. `SetValue(f64)` only
//! accepts finite, non-negative, integral values (it is rendered
//! as an integer digit string first); anything else is
//! `InvalidValue`. Disabled inputs answer `Disabled`;
//! `SetTextSelection` is `Unsupported` (no selection model).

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
use std::sync::Arc;

/// OTP change handler receiving the new digit string.
pub type OtpChangeHandler = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;

/// OTP completion handler receiving the full digit string
/// (fires when an edit reaches the configured length).
pub type OtpCompleteHandler = Rc<dyn Fn(String, &mut Window, &mut App) + 'static>;

/// Digits only (ASCII), in order.
fn digits_of(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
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

/// Reusable OTPInput configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct OTPInputConfig {
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl OTPInputConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> OTPInputConfig {
        OTPInputConfig {
            disabled: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> OTPInputConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> OTPInputConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> OTPInputConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> OTPInputConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> OTPInputConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> OTPInputConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> OTPInputConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// N-box one-time-code input.
pub struct OTPInput {
    id: ElementId,
    theme: Option<Theme>,
    length: usize,
    value: String,
    handle: Option<OTPInputHandle>,
    masked: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<OtpChangeHandler>,
    on_complete: Option<OtpCompleteHandler>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for OTPInput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OTPInput")
            .field("length", &self.length)
            .field(
                "digits",
                &self.value.chars().filter(char::is_ascii_digit).count(),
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
        let mut input = OTPInput {
            id: id.into(),
            theme: None,
            length: 6,
            value: value.into(),
            handle: None,
            masked: false,
            disabled: false,
            focus_handle: None,
            on_change: None,
            on_complete: None,
            styles: StyleProps::default(),
            accessibility: AccessibilityInfo::for_role(SemanticRole::TextInput),
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().otp_input.clone();
        if let Some(v) = defaults.disabled {
            input.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            input.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            input.effect = Some(*effect);
        }
        input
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

    /// Mask entered digits as bullets (PIN-style presentation;
    /// the underlying value and accessibility text stay verbatim).
    #[must_use]
    pub fn masked(mut self, masked: bool) -> OTPInput {
        self.masked = masked;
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

    /// Apply a reusable [`OTPInputConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: OTPInputConfig) -> OTPInput {
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> OTPInput {
        self.styles.style = style.merge(self.styles.style);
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
    handle: Option<&OTPInputHandle>,
    on_change: Option<&OtpChangeHandler>,
    on_complete: Option<&OtpCompleteHandler>,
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
    let insert_chars: Vec<char> = inserted.chars().filter(char::is_ascii_digit).collect();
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

    #[allow(clippy::too_many_lines)] // cell row assembly in one pass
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
        // Value pattern carries the digits verbatim (same
        // convention as TextInput): reading it back and writing
        // it unchanged is a no-op round-trip, unlike prose
        // counts which digit-filter into garbage. The count
        // prose moves to the description.
        a11y_info.value_text = Some(digits.clone().into());
        a11y_info.text_value = Some(digits.clone().into());
        // Collapsed caret selection (ASCII digits: byte offset
        // == caret char index, clamped to the digit count).
        a11y_info.selection_start = Some(caret);
        a11y_info.selection_end = Some(caret);
        let count_text = format!("{digit_count} of {length} digits entered");
        a11y_info.description = Some(match a11y_info.description.take() {
            Some(description) => format!("{description} {count_text}").into(),
            None => count_text.into(),
        });
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let comp_id = self.id.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();

        let box_size = tokens.control_height(ControlSize::Md);
        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded_token(tokens, Radius::Md)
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
                colors.focus_ring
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
                    Arc::new(self.id.clone()),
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
                bx = bx.child(if self.masked {
                    "•".to_string()
                } else {
                    digit.to_string()
                });
            }
            if !self.disabled && !is_active {
                let hover_border = colors.hover_over(colors.input_border);
                bx = bx.hover(move |style| style.border_color(hover_border));
            }
            if !self.disabled {
                let click_handle = self.handle.clone();
                let click_change = self.on_change.clone();
                let click_complete = self.on_complete.clone();
                let click_digits = digits.clone();
                let click_focus = self.focus_handle.clone();
                bx = bx.on_click(move |_event: &ClickEvent, window, cx| {
                    if let Some(focus) = &click_focus {
                        focus.focus(window, cx);
                    }
                    // Move the caret to this box: keep digits
                    // before it and drop the rest (retype from
                    // here). In controlled mode this flows
                    // through on_change like any other edit.
                    let keep: String = click_digits.chars().take(index).collect();
                    commit_otp(
                        click_handle.as_ref(),
                        click_change.as_ref(),
                        click_complete.as_ref(),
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

        if !self.disabled
            && let Some(focus) = &self.focus_handle
        {
            root = root.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            root = root.focus(move |style| style.border_color(ring));
            let handler_digits = digits.clone();
            let handler_caret = caret;
            let key_handle = self.handle.clone();
            let key_change = self.on_change.clone();
            let key_complete = self.on_complete.clone();
            root = root.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                let current = handler_digits.clone();
                let apply = |next: String, next_caret: usize, window: &mut Window, cx: &mut App| {
                    commit_otp(
                        key_handle.as_ref(),
                        key_change.as_ref(),
                        key_complete.as_ref(),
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
                    _ if event.keystroke.modifiers.secondary(cx) && key == "v" => {
                        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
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
            root = root.on_click(move |_event: &ClickEvent, window, cx| {
                if let Some(handle) = &focus {
                    handle.focus(window, cx);
                }
            });
        }

        // Semantic writes (accessibility/programmatic) replace the
        // whole digit string and reuse the typing/paste commit path.
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let semantic_handle = self.handle.clone();
            let semantic_change = self.on_change.clone();
            let semantic_complete = self.on_complete.clone();
            let current_digits = digits.clone();
            let disabled = self.disabled;
            Rc::new(move |action, _bounds, window, cx| {
                use crate::semantic_actions::{ActionError, SemanticAction};
                if disabled {
                    return Err(ActionError::Disabled);
                }
                if semantic_handle.is_none() && semantic_change.is_none() {
                    return Err(ActionError::Unsupported);
                }
                let replacement: String = match action {
                    SemanticAction::SetText(text) => digits_of(&text),
                    SemanticAction::SetValue(value) => {
                        if !value.is_finite() || value < 0.0 || value.fract() != 0.0 {
                            return Err(ActionError::InvalidValue);
                        }
                        digits_of(&format!("{value:.0}"))
                    }
                    _ => return Err(ActionError::Unsupported),
                };
                let next: String = replacement.chars().take(length).collect();
                let caret = next.chars().count();
                commit_otp(
                    semantic_handle.as_ref(),
                    semantic_change.as_ref(),
                    semantic_complete.as_ref(),
                    &current_digits,
                    next,
                    caret,
                    length,
                    window,
                    cx,
                );
                Ok(())
            })
        };

        let styled = self.styles.apply_all(root, &theme, self.disabled);
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                styled.into_any_element(),
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}

impl OTPInputConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> OTPInputConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for OTPInputConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for OTPInputConfig {
    fn merged(self, other: OTPInputConfig) -> OTPInputConfig {
        OTPInputConfig {
            disabled: other.disabled.or(self.disabled),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}
