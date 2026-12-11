//! PasswordInput: a masked text field with a visibility-toggle
//! button, built on the shared `TextInputState` entity (the
//! same entity-wrapping pattern as `NumberInputState`).
//!
//! Create it like the number input itself:
//! `cx.new(|cx| PasswordInputState::new(cx).placeholder("Password"))`
//! and embed the entity as a child element. The inner field
//! starts masked (`TextInputState::set_password(true)`); the
//! trailing eye button toggles masking through the same setter
//! and flips its accessible label between "Show password" and
//! "Hide password".
//!
//! Builder parity with `TextInputState`: style/hover/focus/
//! active/disabled styles, leading/trailing slots, accessibility
//! config/label/description, focus-visible, identity, font,
//! paragraph direction, validation, focus/submit handlers,
//! behavior preset/peer id, read-only, initial value, mouse
//! enter/leave, and inner motion/effect (via
//! `text_input_config`) all delegate to the inner entity.
//! Builders with no `&mut` setter on the inner entity are
//! stored as deferred applications and re-applied idempotently
//! at sync; the wrapper's own disabled/read-only/masking/theme
//! flags are applied last and win. `on_change` stays the
//! wrapper's (it also receives external syncs through the
//! core). Render adds no second accessible node: styling,
//! focus ring and semantics come from the inner render.

use crate::components::text_input::{TextInputState, ValidationState};
use crate::icons::{Icon, IconKind};
use crate::style::Style as PlainStyle;
use crate::theme::Theme;
use crate::tokens::{TextSize, Weight};
use gpui::{
    App, AppContext, Context, ElementId, Entity, FocusHandle, Focusable, InteractiveElement,
    IntoElement, ParentElement, Render, SharedString, StatefulInteractiveElement, Styled,
    WeakEntity, Window, div, px,
};
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

/// Deferred `TextInputState` builder application. The inner
/// entity's consuming builders (`style`, `accessibility`,
/// `leading`, ...) have no `&mut` setters, so wrapper builders
/// store them here and `sync_inner` re-applies them (in order,
/// idempotently) to the owned inner state via a spare-swap.
type TextInputApply = Rc<dyn Fn(TextInputState) -> TextInputState + 'static>;

/// Mouse enter/leave handler (sibling-component convention).
pub type PasswordMouseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Password change handler receiving the new (unmasked) value.
pub type PasswordHandler = Rc<dyn Fn(&str, &mut Window, &mut App) + 'static>;

struct PasswordCore {
    visible: Cell<bool>,
    disabled: Cell<bool>,
    read_only: Cell<bool>,
    placeholder: RefCell<String>,
    initial: RefCell<Option<String>>,
    last_value: RefCell<String>,
    theme: RefCell<Option<Theme>>,
    validation: Cell<ValidationState>,
    paragraph_direction: RefCell<Option<crate::text_engine::ParagraphDirection>>,
    apply_inner: RefCell<Vec<TextInputApply>>,
    on_mouse_enter: RefCell<Option<PasswordMouseHandler>>,
    on_mouse_leave: RefCell<Option<PasswordMouseHandler>>,
    on_change: RefCell<Option<PasswordHandler>>,
    weak_self: RefCell<Option<WeakEntity<PasswordInputState>>>,
    // Builder generation vs. last-applied-to-inner generation.
    generation: Cell<u64>,
    applied_generation: Cell<u64>,
}

impl PasswordCore {
    fn bump(&self) {
        self.generation.set(self.generation.get() + 1);
    }

    /// Flip masking on the inner field and repaint this entity
    /// (the toggle icon/label are rendered here).
    fn toggle_visibility(&self, input: &Entity<TextInputState>, cx: &mut App) {
        let next = !self.visible.get();
        self.visible.set(next);
        input.update(cx, |state, inner_cx| {
            state.set_password(!next);
            inner_cx.notify();
        });
        if let Some(this) = self.weak_self.borrow().clone() {
            let _ = this.update(cx, |_state, inner_cx| inner_cx.notify());
        }
    }
}

/// Reusable password-input defaults (mirrors the minimal
/// `NumberInputConfig` sibling shape; central `PlainUIConfig`
/// registration happens centrally, not here).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PasswordInputConfig {
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Read-only state.
    pub read_only: Option<bool>,
    /// Initially shown in clear text.
    pub visible: Option<bool>,
}

impl PasswordInputConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> PasswordInputConfig {
        PasswordInputConfig {
            disabled: None,
            read_only: None,
            visible: None,
        }
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> PasswordInputConfig {
        self.disabled = Some(value);
        self
    }

    /// Set read-only.
    #[must_use]
    pub const fn read_only(mut self, value: bool) -> PasswordInputConfig {
        self.read_only = Some(value);
        self
    }

    /// Set initially-visible.
    #[must_use]
    pub const fn visible(mut self, value: bool) -> PasswordInputConfig {
        self.visible = Some(value);
        self
    }
}

impl crate::config::ComponentConfigMerge for PasswordInputConfig {
    fn merged(self, other: PasswordInputConfig) -> PasswordInputConfig {
        PasswordInputConfig {
            disabled: other.disabled.or(self.disabled),
            read_only: other.read_only.or(self.read_only),
            visible: other.visible.or(self.visible),
        }
    }
}

/// Password field entity (owning a masked `TextInputState`).
pub struct PasswordInputState {
    core: Rc<PasswordCore>,
    input: Entity<TextInputState>,
}

impl std::fmt::Debug for PasswordInputState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PasswordInputState")
            .field("visible", &self.core.visible.get())
            .field("disabled", &self.core.disabled.get())
            .finish_non_exhaustive()
    }
}

impl PasswordInputState {
    /// New password input (masked by default).
    #[must_use]
    pub fn new(cx: &mut Context<Self>) -> PasswordInputState {
        let core = Rc::new(PasswordCore {
            visible: Cell::new(false),
            disabled: Cell::new(false),
            read_only: Cell::new(false),
            placeholder: RefCell::new(String::new()),
            initial: RefCell::new(None),
            last_value: RefCell::new(String::new()),
            theme: RefCell::new(None),
            validation: Cell::new(ValidationState::None),
            paragraph_direction: RefCell::new(None),
            apply_inner: RefCell::new(Vec::new()),
            on_mouse_enter: RefCell::new(None),
            on_mouse_leave: RefCell::new(None),
            on_change: RefCell::new(None),
            weak_self: RefCell::new(None),
            generation: Cell::new(1),
            applied_generation: Cell::new(0),
        });
        let input = {
            let handler_core = core.clone();
            cx.new(|inner_cx| {
                TextInputState::new(inner_cx).password(true).on_change(
                    move |text: &str, window: &mut Window, app: &mut App| {
                        *handler_core.last_value.borrow_mut() = text.to_string();
                        if let Some(handler) = &*handler_core.on_change.borrow() {
                            handler(text, window, app);
                        }
                    },
                )
            })
        };
        *core.weak_self.borrow_mut() = Some(cx.weak_entity());
        (PasswordInputState { core, input })
            .config((*crate::config::current().password_input).clone())
    }

    /// The wrapped text-input entity (escape hatch: embed or
    /// style the field directly).
    #[must_use]
    pub fn text_input(&self) -> Entity<TextInputState> {
        self.input.clone()
    }

    /// Current (unmasked) value.
    #[must_use]
    pub fn value(&self) -> String {
        self.core.last_value.borrow().clone()
    }

    /// Whether the value is currently shown in clear text.
    #[must_use]
    pub fn is_visible(&self) -> bool {
        self.core.visible.get()
    }

    /// Set visibility programmatically (updates the inner
    /// field's masking; does not fire `on_change`).
    pub fn set_visible(&mut self, visible: bool, cx: &mut Context<Self>) {
        self.core.visible.set(visible);
        self.core.bump();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            state.set_password(!visible);
            inner_cx.notify();
        });
        cx.notify();
    }

    /// Programmatically replace the value (selection moves to
    /// the end of the inner field; does not fire `on_change`).
    pub fn set_value(&mut self, value: impl Into<String>, cx: &mut Context<Self>) {
        let value = value.into();
        *self.core.last_value.borrow_mut() = value.clone();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            if state.set_value(value) {
                inner_cx.notify();
            }
        });
        cx.notify();
    }

    /// Start shown in clear text (`true`) or masked (default).
    #[must_use]
    pub fn initial_visible(self, visible: bool) -> PasswordInputState {
        self.core.visible.set(visible);
        self.core.bump();
        self
    }

    /// Placeholder text shown while empty.
    #[must_use]
    pub fn placeholder(self, placeholder: impl Into<String>) -> PasswordInputState {
        *self.core.placeholder.borrow_mut() = placeholder.into();
        self.core.bump();
        self
    }

    /// Disabled state (field and toggle blocked).
    #[must_use]
    pub fn disabled(self, disabled: bool) -> PasswordInputState {
        self.core.disabled.set(disabled);
        self.core.bump();
        self
    }

    /// Theme for the inner field and toggle button.
    #[must_use]
    pub fn theme(self, theme: Theme) -> PasswordInputState {
        *self.core.theme.borrow_mut() = Some(theme);
        self.core.bump();
        self
    }

    /// Change handler receiving the new value after every edit.
    #[must_use]
    pub fn on_change(
        self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> PasswordInputState {
        *self.core.on_change.borrow_mut() = Some(Rc::new(handler));
        self
    }

    /// Read-only state (typing blocked, focus kept; the
    /// visibility toggle remains usable).
    #[must_use]
    pub fn read_only(self, read_only: bool) -> PasswordInputState {
        self.core.read_only.set(read_only);
        self.core.bump();
        self
    }

    /// Initial value (applied once on first render; selection
    /// at the end of the inner field; does not fire `on_change`).
    #[must_use]
    pub fn initial_value(self, value: impl Into<String>) -> PasswordInputState {
        *self.core.initial.borrow_mut() = Some(value.into());
        self.core.bump();
        self
    }

    /// Apply a reusable [`PasswordInputConfig`]: only set fields
    /// are applied; later builders override the config. Constructors
    /// auto-apply the active global/scoped config (precedence:
    /// built-in defaults → global/scoped config → explicit
    /// `.config(..)` → builders).
    #[must_use]
    pub fn config(self, config: PasswordInputConfig) -> PasswordInputState {
        if let Some(v) = config.disabled {
            self.core.disabled.set(v);
        }
        if let Some(v) = config.read_only {
            self.core.read_only.set(v);
        }
        if let Some(v) = config.visible {
            self.core.visible.set(v);
        }
        self.core.bump();
        self
    }

    /// Apply a reusable inner [`TextInputConfig`] (placeholder/
    /// styles/accessibility/motion/effect passthrough). Later
    /// builders override; the wrapper's own `disabled`/
    /// `read_only`/masking/theme still win at sync time.
    #[must_use]
    pub fn text_input_config(
        self,
        config: crate::components::text_input::TextInputConfig,
    ) -> PasswordInputState {
        self.push_apply(move |state| state.config(config.clone()))
    }

    /// Store a deferred inner-builder application (see
    /// `TextInputApply`); bumps the sync generation.
    fn push_apply(
        self,
        apply: impl Fn(TextInputState) -> TextInputState + 'static,
    ) -> PasswordInputState {
        self.core
            .apply_inner
            .borrow_mut()
            .push(Rc::new(apply) as TextInputApply);
        self.core.bump();
        self
    }

    /// Accessibility semantics for the inner field (role/name/
    /// state + tree registration; merged into the inner
    /// `TextInput` role node, not a second wrapper node).
    #[must_use]
    pub fn accessibility(
        self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> PasswordInputState {
        self.push_apply(move |state| state.accessibility(config.clone()))
    }

    /// Accessible name of the inner field.
    #[must_use]
    pub fn accessible_label(self, label: impl Into<SharedString>) -> PasswordInputState {
        let label = label.into();
        self.push_apply(move |state| state.accessible_label(label.clone()))
    }

    /// Accessible description of the inner field.
    #[must_use]
    pub fn accessible_description(
        self,
        description: impl Into<SharedString>,
    ) -> PasswordInputState {
        let description = description.into();
        self.push_apply(move |state| state.accessible_description(description.clone()))
    }

    /// Focus-visible indicator style (keyboard focus only) for
    /// the inner field.
    #[must_use]
    pub fn focus_visible(self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> PasswordInputState {
        let style = build(PlainStyle::new());
        self.push_apply(move |state| state.focus_visible(|_| style))
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(self, style: PlainStyle) -> PasswordInputState {
        self.push_apply(move |state| state.custom_variant(style))
    }

    /// Explicit element identity for the inner field's
    /// config-level motion/effect state.
    #[must_use]
    pub fn id(self, id: impl Into<ElementId>) -> PasswordInputState {
        let id = id.into();
        self.push_apply(move |state| state.id(id.clone()))
    }

    /// Stable list key for the inner field (alias of `.id(..)`).
    #[must_use]
    pub fn key(self, key: impl Into<ElementId>) -> PasswordInputState {
        let key = key.into();
        self.push_apply(move |state| state.key(key.clone()))
    }

    /// Reusable style overrides for the inner field (merged
    /// over its defaults; applied by the inner render's own
    /// `apply_all`).
    #[must_use]
    pub fn style(self, style: PlainStyle) -> PasswordInputState {
        self.push_apply(move |state| state.style(style))
    }

    /// Enable/disable selection gestures on the inner field.
    #[must_use]
    pub fn user_select(self, enabled: bool) -> PasswordInputState {
        self.push_apply(move |state| state.user_select(enabled))
    }

    /// Hover-state style overrides for the inner field.
    #[must_use]
    pub fn hover_style(self, style: PlainStyle) -> PasswordInputState {
        self.push_apply(move |state| state.hover_style(style))
    }

    /// Focus-state style overrides for the inner field.
    #[must_use]
    pub fn focus_style(self, style: PlainStyle) -> PasswordInputState {
        self.push_apply(move |state| state.focus_style(style))
    }

    /// Active/pressed-state style overrides for the inner field.
    #[must_use]
    pub fn active_style(self, style: PlainStyle) -> PasswordInputState {
        self.push_apply(move |state| state.active_style(style))
    }

    /// Hover-state style built by a closure over an empty style.
    #[must_use]
    pub fn hover(self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> PasswordInputState {
        let style = build(PlainStyle::new());
        self.push_apply(move |state| state.hover(|_| style))
    }

    /// Focus-state style built by a closure over an empty style.
    #[must_use]
    pub fn focus_style_with(
        self,
        build: impl FnOnce(PlainStyle) -> PlainStyle,
    ) -> PasswordInputState {
        let style = build(PlainStyle::new());
        self.push_apply(move |state| state.focus_style_with(|_| style))
    }

    /// Active-state style built by a closure over an empty style.
    #[must_use]
    pub fn active(self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> PasswordInputState {
        let style = build(PlainStyle::new());
        self.push_apply(move |state| state.active(|_| style))
    }

    /// Disabled-state style built by a closure over an empty style.
    #[must_use]
    pub fn disabled_style(
        self,
        build: impl FnOnce(PlainStyle) -> PlainStyle,
    ) -> PasswordInputState {
        let style = build(PlainStyle::new());
        self.push_apply(move |state| state.disabled_style(|_| style))
    }

    /// Leading slot view inside the inner field (icon/
    /// decoration before the text; the visibility toggle stays
    /// outside, after the field).
    #[must_use]
    pub fn leading(self, view: Entity<impl Render>) -> PasswordInputState {
        self.push_apply(move |state| state.leading(view.clone()))
    }

    /// Trailing slot view inside the inner field (rendered
    /// before the outside visibility toggle).
    #[must_use]
    pub fn trailing(self, view: Entity<impl Render>) -> PasswordInputState {
        self.push_apply(move |state| state.trailing(view.clone()))
    }

    /// Focus handler for the inner field (register before
    /// first render for guaranteed wiring, as on `TextInputState`).
    #[must_use]
    pub fn on_focus(self, handler: impl Fn(&mut Window, &mut App) + 'static) -> PasswordInputState {
        let handler: Rc<dyn Fn(&mut Window, &mut App) + 'static> = Rc::new(handler);
        self.push_apply(move |state| {
            let handler = handler.clone();
            state.on_focus(move |window, app| handler(window, app))
        })
    }

    /// Blur handler for the inner field (see `on_focus` note).
    #[must_use]
    pub fn on_blur(self, handler: impl Fn(&mut Window, &mut App) + 'static) -> PasswordInputState {
        let handler: Rc<dyn Fn(&mut Window, &mut App) + 'static> = Rc::new(handler);
        self.push_apply(move |state| {
            let handler = handler.clone();
            state.on_blur(move |window, app| handler(window, app))
        })
    }

    /// Submit handler (Enter in the inner single-line field)
    /// receiving the current (unmasked) value.
    #[must_use]
    pub fn on_submit(
        self,
        handler: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> PasswordInputState {
        let handler: Rc<dyn Fn(&str, &mut Window, &mut App) + 'static> = Rc::new(handler);
        self.push_apply(move |state| {
            let handler = handler.clone();
            state.on_submit(move |text, window, app| handler(text, window, app))
        })
    }

    /// Font size step of the inner field.
    #[must_use]
    pub fn font_size(self, size: TextSize) -> PasswordInputState {
        self.push_apply(move |state| state.font_size(size))
    }

    /// Font weight of the inner field.
    #[must_use]
    pub fn font_weight(self, weight: Weight) -> PasswordInputState {
        self.push_apply(move |state| state.font_weight(weight))
    }

    /// Paragraph direction mode of the inner field.
    #[must_use]
    pub fn paragraph_direction(
        self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> PasswordInputState {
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
    pub fn validation(self, validation: ValidationState) -> PasswordInputState {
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
    pub fn behavior_preset(self, name: &str) -> PasswordInputState {
        let name = name.to_string();
        self.push_apply(move |state| state.behavior_preset(&name))
    }

    /// Automatic peer-state publishing id for the inner field.
    #[must_use]
    pub fn peer_id(self, id: impl Into<String>) -> PasswordInputState {
        let id = id.into();
        self.push_apply(move |state| state.peer_id(id.clone()))
    }

    /// Mouse-enter handler on the wrapper row (suppressed
    /// while disabled; passive — never stops propagation).
    #[must_use]
    pub fn on_mouse_enter(
        self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> PasswordInputState {
        *self.core.on_mouse_enter.borrow_mut() = Some(Rc::new(handler));
        self
    }

    /// Mouse-leave handler on the wrapper row (suppressed
    /// while disabled; passive).
    #[must_use]
    pub fn on_mouse_leave(
        self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> PasswordInputState {
        *self.core.on_mouse_leave.borrow_mut() = Some(Rc::new(handler));
        self
    }

    /// Focus the inner field (blocked while disabled, as on
    /// `TextInputState`).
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

    /// Currently selected text in the inner field (`""` for a caret).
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
            *self.core.last_value.borrow_mut() = raw.clone();
            let input = self.input.clone();
            input.update(cx, |state, inner_cx| {
                if state.set_value(raw) {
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
        let masked = !self.core.visible.get();
        let placeholder = self.core.placeholder.borrow().clone();
        let theme = self.core.theme.borrow().clone();
        let validation = self.core.validation.get();
        let paragraph_direction = *self.core.paragraph_direction.borrow();
        let applies = self.core.apply_inner.borrow().clone();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            // Deferred consuming builders (styles/a11y/slots/
            // motion via config/...) have no &mut setters on
            // `TextInputState`; swap in a spare, apply them to
            // the owned state (preserving its focus handle,
            // tasks and subscriptions), then swap back. The
            // spare is dropped. Re-application is idempotent
            // (same-order merges/replacements).
            let spare = TextInputState::new(inner_cx);
            let mut owned = std::mem::replace(state, spare);
            for apply in &applies {
                owned = apply(owned);
            }
            *state = owned;
            // Wrapper-owned flags win over preset/config flags.
            state.set_disabled(disabled);
            state.set_readonly(read_only);
            state.set_password(masked);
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

impl Focusable for PasswordInputState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.input.read(cx).focus_handle(cx)
    }
}

impl Render for PasswordInputState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_inner(cx);
        let core = self.core.clone();
        let input = self.input.clone();
        let disabled = core.disabled.get();
        let visible = core.visible.get();
        let entity_id = cx.entity_id();
        let toggle = {
            let core_for_toggle = core.clone();
            let input = input.clone();
            let id = gpui::ElementId::NamedChild(
                Arc::new(gpui::ElementId::View(entity_id)),
                gpui::SharedString::from("visibility-toggle"),
            );
            let mut button =
                crate::components::button::IconButton::new(id, Icon::new(IconKind::Eye))
                    .disabled(disabled)
                    .accessible_label(if visible {
                        "Hide password"
                    } else {
                        "Show password"
                    })
                    .on_click(move |_event, _window, app| {
                        core_for_toggle.toggle_visibility(&input, app);
                    });
            if let Some(theme) = core.theme.borrow().clone() {
                button = button.theme(theme);
            }
            button
        };
        let row = div()
            .id(gpui::ElementId::View(cx.entity_id()))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .child(div().flex_1().child(input))
            .child(toggle);
        // Passive hover notification on the wrapper row
        // (checkbox pattern); never consumes events, so the
        // inner field's keyboard/IME/mouse handling is intact.
        if (core.on_mouse_enter.borrow().is_some() || core.on_mouse_leave.borrow().is_some())
            && !disabled
        {
            let enter_handler = core.on_mouse_enter.borrow().clone();
            let leave_handler = core.on_mouse_leave.borrow().clone();
            return row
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
        row.into_any_element()
    }
}
