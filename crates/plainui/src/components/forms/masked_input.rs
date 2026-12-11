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
//!
//! Builder parity with `TextInputState` (styles, slots,
//! accessibility, focus-visible, identity, font, paragraph
//! direction, validation, focus/submit handlers, behavior
//! preset/peer id, mouse enter/leave, inner motion/effect via
//! `text_input_config`) delegates to the inner entity exactly
//! as in `PasswordInputState`. The mask pattern stays
//! constructor-owned (not part of `MaskedInputConfig`).

use crate::components::text_input::{TextInputState, ValidationState};
use crate::style::Style as PlainStyle;
use crate::theme::Theme;
use crate::tokens::{TextSize, Weight};
use gpui::{
    App, AppContext, Context, ElementId, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled, Window,
    div,
};
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

/// Deferred `TextInputState` builder application (see
/// `PasswordInputState`): applied idempotently at sync via a
/// spare-swap, preserving the inner focus handle/tasks.
type TextInputApply = Rc<dyn Fn(TextInputState) -> TextInputState + 'static>;

/// Mouse enter/leave handler (sibling-component convention).
pub type MaskedMouseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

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
    validation: Cell<ValidationState>,
    paragraph_direction: RefCell<Option<crate::text_engine::ParagraphDirection>>,
    apply_inner: RefCell<Vec<TextInputApply>>,
    on_mouse_enter: RefCell<Option<MaskedMouseHandler>>,
    on_mouse_leave: RefCell<Option<MaskedMouseHandler>>,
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

/// Reusable masked-input defaults (mirrors the minimal
/// `NumberInputConfig` sibling shape; central `PlainUIConfig`
/// registration happens centrally, not here). The mask pattern
/// itself stays constructor-owned.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MaskedInputConfig {
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Read-only state.
    pub read_only: Option<bool>,
    /// Placeholder text.
    pub placeholder: Option<&'static str>,
}

impl MaskedInputConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> MaskedInputConfig {
        MaskedInputConfig {
            disabled: None,
            read_only: None,
            placeholder: None,
        }
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> MaskedInputConfig {
        self.disabled = Some(value);
        self
    }

    /// Set read-only.
    #[must_use]
    pub const fn read_only(mut self, value: bool) -> MaskedInputConfig {
        self.read_only = Some(value);
        self
    }

    /// Set placeholder.
    #[must_use]
    pub const fn placeholder(mut self, value: &'static str) -> MaskedInputConfig {
        self.placeholder = Some(value);
        self
    }
}

impl crate::config::ComponentConfigMerge for MaskedInputConfig {
    fn merged(self, other: MaskedInputConfig) -> MaskedInputConfig {
        MaskedInputConfig {
            disabled: other.disabled.or(self.disabled),
            read_only: other.read_only.or(self.read_only),
            placeholder: other.placeholder.or(self.placeholder),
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
            validation: Cell::new(ValidationState::None),
            paragraph_direction: RefCell::new(None),
            apply_inner: RefCell::new(Vec::new()),
            on_mouse_enter: RefCell::new(None),
            on_mouse_leave: RefCell::new(None),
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
        (MaskedInputState { core, input }).config((*crate::config::current().masked_input).clone())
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

    /// Apply a reusable [`MaskedInputConfig`]: only set fields
    /// are applied; later builders override the config. Constructors
    /// auto-apply the active global/scoped config (precedence:
    /// built-in defaults → global/scoped config → explicit
    /// `.config(..)` → builders).
    #[must_use]
    pub fn config(self, config: MaskedInputConfig) -> MaskedInputState {
        if let Some(v) = config.disabled {
            self.core.disabled.set(v);
        }
        if let Some(v) = config.read_only {
            self.core.read_only.set(v);
        }
        if let Some(v) = config.placeholder {
            *self.core.placeholder.borrow_mut() = v.to_string();
        }
        self.core.bump();
        self
    }

    /// Apply a reusable inner [`TextInputConfig`] (placeholder/
    /// styles/accessibility/motion/effect passthrough). Later
    /// builders override; wrapper flags still win at sync.
    #[must_use]
    pub fn text_input_config(
        self,
        config: crate::components::text_input::TextInputConfig,
    ) -> MaskedInputState {
        self.push_apply(move |state| state.config(config.clone()))
    }

    /// Store a deferred inner-builder application; bumps the
    /// sync generation.
    fn push_apply(
        self,
        apply: impl Fn(TextInputState) -> TextInputState + 'static,
    ) -> MaskedInputState {
        self.core
            .apply_inner
            .borrow_mut()
            .push(Rc::new(apply) as TextInputApply);
        self.core.bump();
        self
    }

    /// Accessibility semantics for the inner field (merged into
    /// the inner `TextInput` role node).
    #[must_use]
    pub fn accessibility(
        self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> MaskedInputState {
        self.push_apply(move |state| state.accessibility(config.clone()))
    }

    /// Accessible name of the inner field.
    #[must_use]
    pub fn accessible_label(self, label: impl Into<SharedString>) -> MaskedInputState {
        let label = label.into();
        self.push_apply(move |state| state.accessible_label(label.clone()))
    }

    /// Accessible description of the inner field.
    #[must_use]
    pub fn accessible_description(self, description: impl Into<SharedString>) -> MaskedInputState {
        let description = description.into();
        self.push_apply(move |state| state.accessible_description(description.clone()))
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> MaskedInputState {
        let style = build(PlainStyle::new());
        self.push_apply(move |state| state.focus_visible(|_| style))
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(self, style: PlainStyle) -> MaskedInputState {
        self.push_apply(move |state| state.custom_variant(style))
    }

    /// Explicit element identity for the inner field's
    /// config-level motion/effect state.
    #[must_use]
    pub fn id(self, id: impl Into<ElementId>) -> MaskedInputState {
        let id = id.into();
        self.push_apply(move |state| state.id(id.clone()))
    }

    /// Stable list key for the inner field (alias of `.id(..)`).
    #[must_use]
    pub fn key(self, key: impl Into<ElementId>) -> MaskedInputState {
        let key = key.into();
        self.push_apply(move |state| state.key(key.clone()))
    }

    /// Reusable style overrides for the inner field (applied by
    /// the inner render's own `apply_all`).
    #[must_use]
    pub fn style(self, style: PlainStyle) -> MaskedInputState {
        self.push_apply(move |state| state.style(style))
    }

    /// Enable/disable selection gestures on the inner field.
    #[must_use]
    pub fn user_select(self, enabled: bool) -> MaskedInputState {
        self.push_apply(move |state| state.user_select(enabled))
    }

    /// Hover-state style overrides for the inner field.
    #[must_use]
    pub fn hover_style(self, style: PlainStyle) -> MaskedInputState {
        self.push_apply(move |state| state.hover_style(style))
    }

    /// Focus-state style overrides for the inner field.
    #[must_use]
    pub fn focus_style(self, style: PlainStyle) -> MaskedInputState {
        self.push_apply(move |state| state.focus_style(style))
    }

    /// Active/pressed-state style overrides for the inner field.
    #[must_use]
    pub fn active_style(self, style: PlainStyle) -> MaskedInputState {
        self.push_apply(move |state| state.active_style(style))
    }

    /// Hover-state style built by a closure over an empty style.
    #[must_use]
    pub fn hover(self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> MaskedInputState {
        let style = build(PlainStyle::new());
        self.push_apply(move |state| state.hover(|_| style))
    }

    /// Focus-state style built by a closure over an empty style.
    #[must_use]
    pub fn focus_style_with(
        self,
        build: impl FnOnce(PlainStyle) -> PlainStyle,
    ) -> MaskedInputState {
        let style = build(PlainStyle::new());
        self.push_apply(move |state| state.focus_style_with(|_| style))
    }

    /// Active-state style built by a closure over an empty style.
    #[must_use]
    pub fn active(self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> MaskedInputState {
        let style = build(PlainStyle::new());
        self.push_apply(move |state| state.active(|_| style))
    }

    /// Disabled-state style built by a closure over an empty style.
    #[must_use]
    pub fn disabled_style(self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> MaskedInputState {
        let style = build(PlainStyle::new());
        self.push_apply(move |state| state.disabled_style(|_| style))
    }

    /// Leading slot view inside the inner field.
    #[must_use]
    pub fn leading(self, view: Entity<impl Render>) -> MaskedInputState {
        self.push_apply(move |state| state.leading(view.clone()))
    }

    /// Trailing slot view inside the inner field.
    #[must_use]
    pub fn trailing(self, view: Entity<impl Render>) -> MaskedInputState {
        self.push_apply(move |state| state.trailing(view.clone()))
    }

    /// Focus handler for the inner field (register before
    /// first render for guaranteed wiring, as on `TextInputState`).
    #[must_use]
    pub fn on_focus(self, handler: impl Fn(&mut Window, &mut App) + 'static) -> MaskedInputState {
        let handler: Rc<dyn Fn(&mut Window, &mut App) + 'static> = Rc::new(handler);
        self.push_apply(move |state| {
            let handler = handler.clone();
            state.on_focus(move |window, app| handler(window, app))
        })
    }

    /// Blur handler for the inner field (see `on_focus` note).
    #[must_use]
    pub fn on_blur(self, handler: impl Fn(&mut Window, &mut App) + 'static) -> MaskedInputState {
        let handler: Rc<dyn Fn(&mut Window, &mut App) + 'static> = Rc::new(handler);
        self.push_apply(move |state| {
            let handler = handler.clone();
            state.on_blur(move |window, app| handler(window, app))
        })
    }

    /// Submit handler (Enter in the inner single-line field)
    /// receiving the current formatted value. Note the inner
    /// raw text equals the formatted value after `on_change`
    /// write-back, except mid-edit transients.
    #[must_use]
    pub fn on_submit(
        self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> MaskedInputState {
        let handler: Rc<dyn Fn(&str, &mut Window, &mut App) + 'static> = Rc::new(handler);
        self.push_apply(move |state| {
            let handler = handler.clone();
            state.on_submit(move |text, window, app| handler(text, window, app))
        })
    }

    /// Font size step of the inner field.
    #[must_use]
    pub fn font_size(self, size: TextSize) -> MaskedInputState {
        self.push_apply(move |state| state.font_size(size))
    }

    /// Font weight of the inner field.
    #[must_use]
    pub fn font_weight(self, weight: Weight) -> MaskedInputState {
        self.push_apply(move |state| state.font_weight(weight))
    }

    /// Paragraph direction mode of the inner field.
    #[must_use]
    pub fn paragraph_direction(
        self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> MaskedInputState {
        *self.core.paragraph_direction.borrow_mut() = Some(direction);
        self.core.bump();
        self
    }

    /// Resolved paragraph direction at the inner caret.
    #[must_use]
    pub fn resolved_direction(&self, cx: &App) -> crate::text_engine::TextDirection {
        self.input.read(cx).resolved_direction()
    }

    /// Validation state (border colour) of the inner field.
    #[must_use]
    pub fn validation(self, validation: ValidationState) -> MaskedInputState {
        self.core.validation.set(validation);
        self.core.bump();
        self
    }

    /// Update validation styling after creation.
    pub fn set_validation(&mut self, validation: ValidationState, cx: &mut Context<Self>) {
        self.core.validation.set(validation);
        self.core.bump();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            state.set_validation(validation, inner_cx);
        });
        cx.notify();
    }

    /// Apply a named headless behaviour preset from the active
    /// config as editable policy on the inner field (later
    /// wrapper builders/setters override its flags at sync).
    #[must_use]
    pub fn behavior_preset(self, name: &str) -> MaskedInputState {
        let name = name.to_string();
        self.push_apply(move |state| state.behavior_preset(&name))
    }

    /// Automatic peer-state publishing id for the inner field.
    #[must_use]
    pub fn peer_id(self, id: impl Into<String>) -> MaskedInputState {
        let id = id.into();
        self.push_apply(move |state| state.peer_id(id.clone()))
    }

    /// Mouse-enter handler on the wrapper (suppressed while
    /// disabled; passive — never stops propagation).
    #[must_use]
    pub fn on_mouse_enter(
        self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> MaskedInputState {
        *self.core.on_mouse_enter.borrow_mut() = Some(Rc::new(handler));
        self
    }

    /// Mouse-leave handler on the wrapper (suppressed while
    /// disabled; passive).
    #[must_use]
    pub fn on_mouse_leave(
        self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> MaskedInputState {
        *self.core.on_mouse_leave.borrow_mut() = Some(Rc::new(handler));
        self
    }

    /// Focus the inner field (blocked while disabled).
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        let handle = self.input.read(cx).focus_handle(cx);
        handle.focus(window, cx);
    }

    /// Whether the inner field currently has keyboard focus.
    #[must_use]
    pub fn is_focused(&self, cx: &App) -> bool {
        self.input.read(cx).is_focused()
    }

    /// Headless editable-policy snapshot of the inner field.
    #[must_use]
    pub fn editable_config(&self, cx: &App) -> crate::interaction::EditableConfig {
        self.input.read(cx).editable_config()
    }

    /// Currently selected text in the inner field.
    #[must_use]
    pub fn selected_text(&self, cx: &App) -> String {
        self.input.read(cx).selected_text().to_string()
    }

    /// Selection byte range in the inner field.
    #[must_use]
    pub fn selection_range(&self, cx: &App) -> Range<usize> {
        self.input.read(cx).selection_range()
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
        let validation = self.core.validation.get();
        let paragraph_direction = *self.core.paragraph_direction.borrow();
        let applies = self.core.apply_inner.borrow().clone();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            // Deferred consuming builders have no `&mut`
            // setters on `TextInputState`; spare-swap, apply
            // to the owned state, swap back (see password).
            let spare = TextInputState::new(inner_cx);
            let mut owned = std::mem::replace(state, spare);
            for apply in &applies {
                owned = apply(owned);
            }
            *state = owned;
            // Wrapper-owned flags win over preset/config flags.
            state.set_disabled(disabled);
            state.set_readonly(read_only);
            state.set_placeholder(placeholder);
            state.set_validation(validation, inner_cx);
            if let Some(direction) = paragraph_direction {
                state.set_paragraph_direction(direction);
            }
            if let Some(theme) = theme {
                state.set_theme(theme, inner_cx);
            }
        });
    }
}

impl Focusable for MaskedInputState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for MaskedInputState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_inner(cx);
        let core = &self.core;
        let element = div()
            .id(gpui::ElementId::View(cx.entity_id()))
            .flex()
            .child(div().flex_1().child(self.input.clone()));
        // Passive hover notification (checkbox pattern);
        // never consumes events from the inner field.
        if (core.on_mouse_enter.borrow().is_some() || core.on_mouse_leave.borrow().is_some())
            && !core.disabled.get()
        {
            let enter_handler = core.on_mouse_enter.borrow().clone();
            let leave_handler = core.on_mouse_leave.borrow().clone();
            return element
                .on_hover(move |hovered, window, cx| {
                    if *hovered {
                        if let Some(handler) = &enter_handler {
                            handler(window, cx);
                        }
                    } else if let Some(handler) = &leave_handler {
                        handler(window, cx);
                    }
                })
                .into_any_element();
        }
        element.into_any_element()
    }
}
