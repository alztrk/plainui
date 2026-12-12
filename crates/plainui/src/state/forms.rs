//! Form engine: validated fields on reactive signals, aggregated
//! into a [`Form`] with submit/reset semantics.
//!
//! A [`FormField<T>`] owns a [`Signal<T>`] (the single source of
//! truth components bind to), an initial value for reset, named
//! validators, touched state, and an optional parse error from
//! text binding. Validation is computed on demand
//! (`errors()`/`is_valid()`) — no cached error state to go stale.
//! [`Form`] aggregates heterogeneous fields behind `FormFieldLike`
//! with `validate_all`/`errors`/`reset`/`submit`.
//!
//! Binding: `field.change_handler()` fits component change
//! handlers (`Fn(T, &mut Window, &mut App)`); for text fields,
//! `field.text_on_change()` is wired at `TextInputState`
//! construction and `field.bind_text_input(..)` keeps the text
//! in sync with programmatic signal changes afterwards.

use crate::components::text_input::TextInputState;
use crate::reactive::{Signal, Subscription};
use gpui::{App, Entity, Window};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::str::FromStr;

/// Field validator: `Ok(())` valid, `Err(message)` invalid.
pub type FieldValidator<T> = Rc<dyn Fn(&T) -> Result<(), String> + 'static>;

/// Field change handler receiving the new value (the shape
/// returned by `FormField::change_handler`).
pub type FormChangeHandler<T> = Rc<dyn Fn(T, &mut Window, &mut App) + 'static>;

/// Required (non-empty after trimming) string validator.
pub fn required_validator() -> impl Fn(&String) -> Result<(), String> {
    |value: &String| {
        if value.trim().is_empty() {
            Err("This field is required.".to_string())
        } else {
            Ok(())
        }
    }
}

/// Minimum-length string validator.
pub fn min_length_validator(min: usize) -> impl Fn(&String) -> Result<(), String> {
    move |value: &String| {
        if value.chars().count() < min {
            Err(format!("Must be at least {min} characters."))
        } else {
            Ok(())
        }
    }
}

/// Inclusive range validator for `f32` fields.
pub fn range_validator(min: f32, max: f32) -> impl Fn(&f32) -> Result<(), String> {
    move |value: &f32| {
        if *value < min || *value > max {
            Err(format!("Must be between {min} and {max}."))
        } else {
            Ok(())
        }
    }
}

struct FormFieldCore<T> {
    name: String,
    initial: T,
    signal: Signal<T>,
    validators: RefCell<Vec<(String, FieldValidator<T>)>>,
    touched: Cell<bool>,
    parse_error: RefCell<Option<String>>,
}

/// One validated form field. Clone to share (cheap `Rc` core).
pub struct FormField<T> {
    core: Rc<FormFieldCore<T>>,
}

impl<T> Clone for FormField<T> {
    fn clone(&self) -> FormField<T> {
        FormField {
            core: self.core.clone(),
        }
    }
}

impl<T> std::fmt::Debug for FormField<T>
where
    T: std::fmt::Debug + Clone + 'static,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FormField")
            .field("name", &self.core.name)
            .field("value", &self.core.signal.get())
            .field("touched", &self.core.touched.get())
            .finish()
    }
}

impl<T> FormField<T>
where
    T: Clone + 'static,
{
    /// New field with `initial` value.
    #[must_use]
    pub fn new(name: impl Into<String>, initial: T) -> FormField<T> {
        FormField {
            core: Rc::new(FormFieldCore {
                name: name.into(),
                initial: initial.clone(),
                signal: Signal::new(initial),
                validators: RefCell::new(Vec::new()),
                touched: Cell::new(false),
                parse_error: RefCell::new(None),
            }),
        }
    }

    /// Field name (used in aggregate errors).
    #[must_use]
    pub fn name(&self) -> &str {
        &self.core.name
    }

    /// The backing signal (bind components/subscribers to this).
    #[must_use]
    pub fn signal(&self) -> Signal<T> {
        self.core.signal.clone()
    }

    /// Current value.
    #[must_use]
    pub fn value(&self) -> T {
        self.core.signal.get()
    }

    /// Set from user interaction: marks touched and notifies.
    pub fn set(&self, value: T, cx: &mut App) {
        self.core.touched.set(true);
        self.core.signal.set(value, cx);
    }

    /// Programmatic sync without marking touched (external state
    /// flowing in, e.g. loading a record into the form).
    pub fn sync(&self, value: T, cx: &mut App) {
        self.core.signal.set(value, cx);
    }

    /// Whether the user has interacted with this field.
    #[must_use]
    pub fn touched(&self) -> bool {
        self.core.touched.get()
    }

    /// Mark touched without changing the value.
    pub fn mark_touched(&self) {
        self.core.touched.set(true);
    }

    /// Add a named validator (builder form; the core is shared,
    /// so validators added through any clone apply everywhere).
    #[must_use]
    pub fn validator(
        self,
        name: impl Into<String>,
        validator: impl Fn(&T) -> Result<(), String> + 'static,
    ) -> FormField<T> {
        self.add_validator(name, validator);
        self
    }

    /// Add a named validator after construction.
    pub fn add_validator(
        &self,
        name: impl Into<String>,
        validator: impl Fn(&T) -> Result<(), String> + 'static,
    ) {
        self.core
            .validators
            .borrow_mut()
            .push((name.into(), Rc::new(validator)));
    }

    /// Current validation errors as `(validator_name, message)`
    /// pairs (parse error first, when present). Computed on
    /// demand from the current value.
    #[must_use]
    pub fn errors(&self) -> Vec<(String, String)> {
        let mut errors = Vec::new();
        if let Some(message) = self.core.parse_error.borrow().as_ref() {
            errors.push(("parse".to_string(), message.clone()));
        }
        let value = self.core.signal.get();
        for (name, validator) in self.core.validators.borrow().iter() {
            if let Err(message) = validator(&value) {
                errors.push((name.clone(), message));
            }
        }
        errors
    }

    /// Whether the field currently validates (parse + validators).
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.errors().is_empty()
    }

    /// Restore the initial value, clear touched/parse state.
    pub fn reset(&self, cx: &mut App) {
        self.core.touched.set(false);
        *self.core.parse_error.borrow_mut() = None;
        self.core.signal.set(self.core.initial.clone(), cx);
    }

    /// Change handler for components whose handler shape is
    /// `Fn(T, &mut Window, &mut App)` (checkbox/switch/slider…):
    /// marks touched and writes the signal.
    #[must_use]
    pub fn change_handler(&self) -> FormChangeHandler<T> {
        let field = self.clone();
        Rc::new(move |value, _window, app| {
            field.set(value, app);
        })
    }
}

impl<T> FormField<T>
where
    T: Clone + std::fmt::Display + FromStr + 'static,
    <T as FromStr>::Err: std::fmt::Display,
{
    /// Wire into a text input at construction:
    /// `TextInputState::new(cx).on_change(field.text_on_change())`.
    /// Successful parses commit (and clear the parse error);
    /// failed parses keep the last committed value and record
    /// the parse error in `errors()`.
    pub fn text_on_change(&self) -> impl Fn(&str, &mut Window, &mut App) + 'static {
        let field = self.clone();
        move |text: &str, _window, app| {
            let trimmed = text.trim();
            match trimmed.parse::<T>() {
                Ok(value) => {
                    *field.core.parse_error.borrow_mut() = None;
                    field.set(value, app);
                }
                Err(error) => {
                    field.core.touched.set(true);
                    *field.core.parse_error.borrow_mut() = Some(error.to_string());
                }
            }
        }
    }

    /// Keep a text input's contents synced with this field:
    /// programmatic signal changes rewrite the text (without
    /// firing the input's change handler). Pair with
    /// [`Self::text_on_change`] at the input's construction for
    /// the input-to-field direction.
    pub fn bind_text_input(&self, input: &Entity<TextInputState>, cx: &mut App) -> Subscription {
        let input = input.clone();
        // Initial sync.
        let initial = self.core.signal.get().to_string();
        input.update(cx, |state, inner_cx| {
            if state.set_value(initial) {
                inner_cx.notify();
            }
        });
        self.core.signal.subscribe(move |value, app| {
            let text = value.to_string();
            input.update(app, |state, inner_cx| {
                if state.set_value(text) {
                    inner_cx.notify();
                }
            });
        })
    }
}

/// Type-erased field contract for [`Form`] aggregation.
pub trait FormFieldLike: 'static {
    /// Field name.
    fn field_name(&self) -> &str;
    /// `(validator, message)` errors for the current value.
    fn field_errors(&self) -> Vec<(String, String)>;
    /// Whether the field currently validates.
    fn field_is_valid(&self) -> bool;
    /// Whether the user has interacted.
    fn field_touched(&self) -> bool;
    /// Mark touched (used by `validate_all`).
    fn field_mark_touched(&self);
    /// Restore initial state.
    fn field_reset(&self, cx: &mut App);
}

impl<T> FormFieldLike for FormField<T>
where
    T: Clone + 'static,
{
    fn field_name(&self) -> &str {
        self.name()
    }

    fn field_errors(&self) -> Vec<(String, String)> {
        self.errors()
    }

    fn field_is_valid(&self) -> bool {
        self.is_valid()
    }

    fn field_touched(&self) -> bool {
        self.touched()
    }

    fn field_mark_touched(&self) {
        self.mark_touched();
    }

    fn field_reset(&self, cx: &mut App) {
        self.reset(cx);
    }
}

/// Aggregated form: validate-all, error collection, submit and
/// reset across heterogeneous fields.
#[derive(Clone, Default)]
pub struct Form {
    fields: Rc<RefCell<Vec<Rc<dyn FormFieldLike>>>>,
}

impl std::fmt::Debug for Form {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Form")
            .field("fields", &self.fields.borrow().len())
            .finish()
    }
}

impl Form {
    /// New empty form.
    #[must_use]
    pub fn new() -> Form {
        Form::default()
    }

    /// Register a field (builder form).
    #[must_use]
    #[allow(clippy::should_implement_trait)] // builder-style registration, not std `Add` arithmetic
    pub fn add<F>(self, field: F) -> Form
    where
        F: FormFieldLike,
    {
        self.fields.borrow_mut().push(Rc::new(field));
        self
    }

    /// Number of registered fields.
    #[must_use]
    pub fn field_count(&self) -> usize {
        self.fields.borrow().len()
    }

    /// All current errors as `(field_name, message)` pairs.
    #[must_use]
    pub fn errors(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for field in self.fields.borrow().iter() {
            for (_validator, message) in field.field_errors() {
                out.push((field.field_name().to_string(), message));
            }
        }
        out
    }

    /// Whether every field currently validates (no touched change).
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.fields
            .borrow()
            .iter()
            .all(|field| field.field_is_valid())
    }

    /// Whether any field is touched (user interacted somewhere).
    #[must_use]
    pub fn is_touched(&self) -> bool {
        self.fields
            .borrow()
            .iter()
            .any(|field| field.field_touched())
    }

    /// Mark every field touched and report validity — the
    /// show-all-errors gesture on submit.
    #[must_use]
    pub fn validate_all(&self) -> bool {
        let fields = self.fields.borrow();
        for field in fields.iter() {
            field.field_mark_touched();
        }
        fields.iter().all(|field| field.field_is_valid())
    }

    /// Reset every field to its initial value.
    pub fn reset(&self, cx: &mut App) {
        for field in self.fields.borrow().iter() {
            field.field_reset(cx);
        }
    }

    /// Validate-all, then run `on_valid` when the form is valid.
    /// Returns whether the handler ran.
    pub fn submit(
        &self,
        window: &mut Window,
        cx: &mut App,
        on_valid: impl Fn(&mut Window, &mut App),
    ) -> bool {
        if self.validate_all() {
            on_valid(window, cx);
            true
        } else {
            false
        }
    }
}
