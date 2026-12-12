//! NumberInput: a numeric text field with steppers, built on
//! the shared `TextInputState` entity and `RangeBehavior`.
//!
//! Typing commits a parsed, in-range, step-normalized value
//! (invalid text marks the field invalid and never commits);
//! chevron steppers and Up/Down arrow keys (captured before the
//! text field's own key handling) adjust by step. Semantic
//! `SetValue`/`Increment`/`Decrement` actions run the same
//! normalization through the Semantic Action Engine. Create it
//! like the text input itself:
//! `cx.new(|cx| NumberInputState::new(cx, 0.0, 100.0, 25.0).placeholder("0"))`
//! and embed the entity as a child element.

use crate::components::text_input::{TextInputState, ValidationState};
use crate::icons::{Icon, IconKind};
use crate::interaction::RangeBehavior;
use gpui::{
    App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    SharedString, Styled, Window, div, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

/// Number change handler receiving the committed value.
pub type NumberHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// Value formatter (committed value -> display text).
pub type NumberFormatter = Rc<dyn Fn(f32) -> String + 'static>;

struct NumberCore {
    min: f32,
    max: f32,
    step: Cell<Option<f32>>,
    value: Cell<f32>,
    disabled: Cell<bool>,
    read_only: Cell<bool>,
    invalid: Cell<bool>,
    placeholder: RefCell<String>,
    on_change: RefCell<Option<NumberHandler>>,
    format: RefCell<Option<NumberFormatter>>,
    // Builder generation vs. last-applied-to-inner generation.
    generation: Cell<u64>,
    applied_generation: Cell<u64>,
}

impl NumberCore {
    fn behavior(&self) -> RangeBehavior {
        let mut behavior = RangeBehavior::new(self.min, self.max, self.value.get())
            .disabled(self.disabled.get())
            .read_only(self.read_only.get());
        if let Some(step) = self.step.get() {
            behavior = behavior.with_step(step);
        }
        behavior
    }

    fn format_value(&self, value: f32) -> String {
        match &*self.format.borrow() {
            Some(format) => format(value),
            None => format!("{value}"),
        }
    }

    fn bump(&self) {
        self.generation.set(self.generation.get() + 1);
    }

    /// Commit a normalized value: store, clear invalid, fire handler.
    fn commit(&self, next: f32, window: &mut Window, cx: &mut App) {
        #[allow(clippy::float_cmp)]
        // exact change detection: handler fires only on an actual value change
        let changed = next != self.value.get();
        self.value.set(next);
        self.invalid.set(false);
        if changed && let Some(handler) = &*self.on_change.borrow() {
            handler(next, window, cx);
        }
    }

    /// Step by `direction` (+1/-1) through the shared behaviour
    /// and reflect the result into the text field. Returns
    /// whether the committed value changed.
    fn step_by(
        &self,
        input: &Entity<TextInputState>,
        direction: f32,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let mut behavior = self.behavior();
        let next = if direction > 0.0 {
            behavior.increment()
        } else {
            behavior.decrement()
        };
        let Some(next) = next else {
            return false;
        };
        #[allow(clippy::float_cmp)] // exact change detection for text-field sync
        let changed = next != self.value.get();
        self.commit(next, window, cx);
        if changed {
            let text = self.format_value(next);
            input.update(cx, |state, inner_cx| {
                if state.set_value(text) {
                    inner_cx.notify();
                }
            });
        }
        changed
    }
}

/// Reusable number-input defaults (applied at construction
/// from the active config; later builders override).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct NumberInputConfig {
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Read-only state.
    pub read_only: Option<bool>,
    /// Step size (must be > 0).
    pub step: Option<f32>,
}

impl NumberInputConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> NumberInputConfig {
        NumberInputConfig {
            disabled: None,
            read_only: None,
            step: None,
        }
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> NumberInputConfig {
        self.disabled = Some(value);
        self
    }

    /// Set read-only.
    #[must_use]
    pub const fn read_only(mut self, value: bool) -> NumberInputConfig {
        self.read_only = Some(value);
        self
    }

    /// Set step.
    #[must_use]
    pub const fn step(mut self, value: f32) -> NumberInputConfig {
        self.step = Some(value);
        self
    }
}

impl crate::config::ComponentConfigMerge for NumberInputConfig {
    fn merged(self, other: NumberInputConfig) -> NumberInputConfig {
        NumberInputConfig {
            disabled: other.disabled.or(self.disabled),
            read_only: other.read_only.or(self.read_only),
            step: other.step.or(self.step),
        }
    }
}

/// Parse typed text: commits only finite, in-range values
/// (step-normalized); anything else marks the field invalid.
fn commit_from_text(
    core: &NumberCore,
    text: &str,
    input: &Entity<TextInputState>,
    window: &mut Window,
    cx: &mut App,
) {
    let trimmed = text.trim();
    let parsed = trimmed.parse::<f32>().ok().filter(|v| v.is_finite());
    match parsed {
        Some(value) if value >= core.min && value <= core.max => {
            let mut behavior = core.behavior();
            if let Some(next) = behavior.request_set(value) {
                core.commit(next, window, cx);
                core.invalid.set(false);
                input.update(cx, |state, inner_cx| {
                    state.set_validation(ValidationState::None, inner_cx);
                });
                return;
            }
            core.invalid.set(true);
        }
        _ => {
            core.invalid.set(true);
        }
    }
    input.update(cx, |state, inner_cx| {
        state.set_validation(ValidationState::Invalid, inner_cx);
    });
}

/// Numeric input entity (owning a `TextInputState`).
pub struct NumberInputState {
    core: Rc<NumberCore>,
    input: Entity<TextInputState>,
}

impl std::fmt::Debug for NumberInputState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("NumberInputState")
            .field("value", &self.core.value.get())
            .field("min", &self.core.min)
            .field("max", &self.core.max)
            .finish_non_exhaustive()
    }
}

impl NumberInputState {
    /// New number input over `[min, max]` starting at `value`
    /// (clamped/stepped by the shared range behaviour).
    #[must_use]
    pub fn new(cx: &mut Context<Self>, min: f32, max: f32, value: f32) -> NumberInputState {
        let (min, max) = if max > min {
            (min, max)
        } else {
            (min, min + 1.0)
        };
        let defaults = *crate::config::current().number_input;
        let mut initial_range = RangeBehavior::new(min, max, value);
        if let Some(step) = defaults.step.filter(|step| *step > 0.0) {
            initial_range = initial_range.with_step(step);
        }
        let initial = initial_range.value();
        let core = Rc::new(NumberCore {
            min,
            max,
            step: Cell::new(defaults.step.filter(|step| *step > 0.0)),
            value: Cell::new(initial),
            disabled: Cell::new(defaults.disabled.unwrap_or(false)),
            read_only: Cell::new(defaults.read_only.unwrap_or(false)),
            invalid: Cell::new(false),
            placeholder: RefCell::new(String::new()),
            on_change: RefCell::new(None),
            format: RefCell::new(None),
            generation: Cell::new(1),
            applied_generation: Cell::new(0),
        });
        let input = {
            let text_core = core.clone();
            let input_slot: Rc<RefCell<Option<Entity<TextInputState>>>> =
                Rc::new(RefCell::new(None));
            let handler_input_slot = input_slot.clone();
            let created = cx.new(|inner_cx| {
                let mut state = TextInputState::new(inner_cx).on_change({
                    // The entity does not exist yet inside its own
                    // constructor; the slot is filled right after
                    // creation below, before any edit can occur.
                    let text_core = text_core.clone();
                    let handler_input_slot = handler_input_slot.clone();
                    move |text: &str, window: &mut Window, app: &mut App| {
                        let Some(input) = handler_input_slot.borrow().clone() else {
                            return;
                        };
                        commit_from_text(&text_core, text, &input, window, app);
                    }
                });
                let formatted = text_core.format_value(text_core.value.get());
                state.set_value(formatted);
                state
            });
            *input_slot.borrow_mut() = Some(created.clone());
            created
        };
        NumberInputState { core, input }
    }

    /// The wrapped text-input entity (escape hatch: embed or
    /// style the field directly).
    #[must_use]
    pub fn text_input(&self) -> Entity<TextInputState> {
        self.input.clone()
    }

    /// Committed numeric value.
    #[must_use]
    pub fn value(&self) -> f32 {
        self.core.value.get()
    }

    /// Programmatically set the committed value (clamped/
    /// stepped; updates the text; does not fire `on_change` —
    /// use [`Self::set_value`]'s sibling semantics of external
    /// sync, mirroring controlled components).
    pub fn set_value(&mut self, value: f32, cx: &mut Context<Self>) {
        // External sync must work even while disabled/read-only,
        // so normalize with a fresh behaviour (no gating flags).
        let mut range = RangeBehavior::new(self.core.min, self.core.max, self.core.value.get());
        if let Some(step) = self.core.step.get() {
            range = range.with_step(step);
        }
        let next = range.request_set(value).unwrap_or_else(|| range.value());
        self.core.value.set(next);
        self.core.invalid.set(false);
        let text = self.core.format_value(next);
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            if state.set_value(text) {
                inner_cx.notify();
            }
            state.set_validation(ValidationState::None, inner_cx);
        });
        cx.notify();
    }

    /// Step size (must be > 0).
    #[must_use]
    pub fn step(self, step: f32) -> NumberInputState {
        self.core.step.set(Some(step).filter(|step| *step > 0.0));
        self.core.bump();
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(self, disabled: bool) -> NumberInputState {
        self.core.disabled.set(disabled);
        self.core.bump();
        self
    }

    /// Read-only state (typing/steppers blocked, focus kept).
    #[must_use]
    pub fn read_only(self, read_only: bool) -> NumberInputState {
        self.core.read_only.set(read_only);
        self.core.bump();
        self
    }

    /// Placeholder text shown when the field is empty.
    #[must_use]
    pub fn placeholder(self, placeholder: impl Into<String>) -> NumberInputState {
        *self.core.placeholder.borrow_mut() = placeholder.into();
        self.core.bump();
        self
    }

    /// Display formatter for committed values.
    #[must_use]
    pub fn format(self, format: impl Fn(f32) -> String + 'static) -> NumberInputState {
        *self.core.format.borrow_mut() = Some(Rc::new(format));
        self.core.bump();
        self
    }

    /// Change handler receiving committed values (typing,
    /// steppers, semantic actions — never external `set_value` sync).
    #[must_use]
    pub fn on_change(
        self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> NumberInputState {
        *self.core.on_change.borrow_mut() = Some(Rc::new(handler));
        self
    }

    /// Apply a reusable [`NumberInputConfig`]: only set fields are
    /// applied; later builders override the config. By-value builder
    /// style matching the sibling entity states (`TextInputState::
    /// config`, `PasswordInputState::config`): the `Rc<NumberCore>`
    /// cells are set here and `sync_inner` pushes
    /// disabled/read-only (and the placeholder) into the inner
    /// [`TextInputState`] on the next render, so no `cx` is needed.
    /// Precedence: built-in defaults → global/scoped
    /// `[components.number_input]` config (auto-applied at
    /// construction in [`Self::new`]) → explicit `.config(..)` →
    /// builders.
    ///
    /// Skipped fields, with evidence: `min`/`max` are not fields of
    /// [`NumberInputConfig`] (nor of the `[components.number_input]`
    /// schema) — the range is an immutable constructor argument
    /// stored as plain `f32`s in the core, so there is nothing honest
    /// to apply post-construction; and there are no styles/a11y fields
    /// on the config or parity builders/styling slots on this entity
    /// — style/accessibility for the field itself goes through the
    /// [`Self::text_input`] escape hatch (the inner entity's own
    /// builders), while this entity's root slider semantics are
    /// derived from the core at render.
    #[must_use]
    pub fn config(self, config: NumberInputConfig) -> NumberInputState {
        if let Some(step) = config.step {
            self.core.step.set(Some(step).filter(|step| *step > 0.0));
        }
        if let Some(v) = config.disabled {
            self.core.disabled.set(v);
        }
        if let Some(v) = config.read_only {
            self.core.read_only.set(v);
        }
        self.core.bump();
        self
    }

    fn sync_inner(&self, cx: &mut Context<Self>) {
        if self.core.generation.get() == self.core.applied_generation.get() {
            return;
        }
        self.core.applied_generation.set(self.core.generation.get());
        let disabled = self.core.disabled.get();
        let read_only = self.core.read_only.get();
        let invalid = self.core.invalid.get();
        let placeholder = self.core.placeholder.borrow().clone();
        let input = self.input.clone();
        input.update(cx, |state, inner_cx| {
            state.set_disabled(disabled);
            state.set_readonly(read_only);
            state.set_placeholder(placeholder);
            state.set_validation(
                if invalid {
                    ValidationState::Invalid
                } else {
                    ValidationState::None
                },
                inner_cx,
            );
        });
    }
}

impl Render for NumberInputState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_inner(cx);
        let core = self.core.clone();
        let input = self.input.clone();
        let disabled = core.disabled.get();
        let read_only = core.read_only.get();
        let entity_id = cx.entity_id();
        let increase = {
            let core = core.clone();
            let input = input.clone();
            let id = gpui::ElementId::NamedChild(
                Arc::new(gpui::ElementId::View(entity_id)),
                SharedString::from("increase"),
            );
            crate::components::button::IconButton::new(id, Icon::new(IconKind::ChevronUp))
                .disabled(disabled || read_only)
                .on_click(move |_event, window, app| {
                    core.step_by(&input, 1.0, window, app);
                })
        };
        let decrease = {
            let core = core.clone();
            let input = input.clone();
            let id = gpui::ElementId::NamedChild(
                Arc::new(gpui::ElementId::View(entity_id)),
                SharedString::from("decrease"),
            );
            crate::components::button::IconButton::new(id, Icon::new(IconKind::ChevronDown))
                .disabled(disabled || read_only)
                .on_click(move |_event, window, app| {
                    core.step_by(&input, -1.0, window, app);
                })
        };
        let key_core = core.clone();
        let key_input = input.clone();
        let row = div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .capture_key_down(
                move |event, window, cx| match event.keystroke.key.as_str() {
                    "up" => {
                        key_core.step_by(&key_input, 1.0, window, cx);
                        cx.stop_propagation();
                    }
                    "down" => {
                        key_core.step_by(&key_input, -1.0, window, cx);
                        cx.stop_propagation();
                    }
                    _ => {}
                },
            )
            .child(div().flex_1().min_w(px(0.0)).child(input.clone()))
            .child(div().flex().flex_col().child(increase).child(decrease));
        // Root semantic node (range value): SetValue /
        // Increment / Decrement run the same RangeBehavior
        // normalization as typing and steppers.
        let mut info = crate::accessibility::AccessibilityInfo::for_role(
            crate::accessibility::SemanticRole::Slider,
        );
        info.value_min = Some(f64::from(core.min));
        info.value_max = Some(f64::from(core.max));
        info.value_now = Some(f64::from(core.value.get()));
        info.value_text = Some(core.format_value(core.value.get()).into());
        info.disabled = disabled;
        info.read_only = read_only;
        let semantic_core = core.clone();
        let semantic_input = input.clone();
        let handler: crate::semantic_actions::SemanticActionHandler =
            Rc::new(move |action, _bounds, window, cx| {
                let mut behavior = semantic_core.behavior();
                let next = behavior.handle_action(action)?;
                semantic_core.commit(next, window, cx);
                let text = semantic_core.format_value(next);
                semantic_input.update(cx, |state, inner_cx| {
                    if state.set_value(text) {
                        inner_cx.notify();
                    }
                });
                Ok(())
            });
        crate::accessibility::wrap_accessible_with_actions(
            row.into_any_element(),
            info,
            None,
            handler,
        )
    }
}
