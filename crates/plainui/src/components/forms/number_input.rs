//! NumberInput: a numeric text field with hold-to-repeat steppers, built on
//! the shared `TextInputState` entity and `RangeBehavior`.
//!
//! Typing commits a parsed, in-range, step-normalized value
//! (invalid text marks the field invalid and never commits);
//! chevron steppers apply one step on pointer press and repeat
//! after an initial delay while held (unless disabled, read-only,
//! `hold_to_repeat(false)`, or reduced/disabled motion is active),
//! and Up/Down arrow keys (captured before the text field's own
//! key handling) adjust by a single step. Semantic
//! `SetValue`/`Increment`/`Decrement` actions run the same
//! normalization through the Semantic Action Engine. Create it
//! like the text input itself:
//! `cx.new(|cx| NumberInputState::new(cx, 0.0, 100.0, 25.0).placeholder("0"))`
//! and embed the entity as a child element.

use crate::components::text_input::{TextInputState, ValidationState};
use crate::icons::{Icon, IconKind};
use crate::interaction::RangeBehavior;
use crate::motion::MotionPreference;
use gpui::{
    App, AppContext, ClickEvent, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, SharedString, Styled, Task, Window, div, px,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

/// Default wait time between the initial step on pointer press and the
/// first repeated step while holding a stepper button (400 ms).
pub const DEFAULT_HOLD_REPEAT_DELAY: Duration = Duration::from_millis(400);

/// Default cadence between consecutive repeated steps while holding a
/// stepper button (60 ms).
pub const DEFAULT_HOLD_REPEAT_INTERVAL: Duration = Duration::from_millis(60);

/// Lower bound for both initial delay and repeat cadence (16 ms) to
/// prevent tight CPU timer loops on zero or sub-frame durations.
pub const MIN_HOLD_REPEAT_INTERVAL: Duration = Duration::from_millis(16);

/// Hold-to-repeat stepping configuration for [`NumberInputState`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoldRepeatConfig {
    /// Enable hold-to-repeat stepping while holding a chevron button (default: `true`).
    pub enabled: bool,
    /// Wait time between the initial step and the first repeated step (default: 400 ms).
    pub initial_delay: Duration,
    /// Cadence between consecutive repeated steps (default: 60 ms).
    pub repeat_interval: Duration,
}

impl Default for HoldRepeatConfig {
    fn default() -> HoldRepeatConfig {
        HoldRepeatConfig::new()
    }
}

impl HoldRepeatConfig {
    /// Default hold-to-repeat configuration (enabled, 400 ms delay, 60 ms cadence).
    #[must_use]
    pub const fn new() -> HoldRepeatConfig {
        HoldRepeatConfig {
            enabled: true,
            initial_delay: DEFAULT_HOLD_REPEAT_DELAY,
            repeat_interval: DEFAULT_HOLD_REPEAT_INTERVAL,
        }
    }

    /// Enable or disable hold-to-repeat stepping.
    #[must_use]
    pub const fn enabled(mut self, enabled: bool) -> HoldRepeatConfig {
        self.enabled = enabled;
        self
    }

    /// Set the initial delay before repeating starts (clamped at runtime to
    /// at least [`MIN_HOLD_REPEAT_INTERVAL`]).
    #[must_use]
    pub const fn initial_delay(mut self, delay: Duration) -> HoldRepeatConfig {
        self.initial_delay = delay;
        self
    }

    /// Set the cadence between repeated steps (clamped at runtime to at
    /// least [`MIN_HOLD_REPEAT_INTERVAL`]).
    #[must_use]
    pub const fn repeat_interval(mut self, interval: Duration) -> HoldRepeatConfig {
        self.repeat_interval = interval;
        self
    }

    /// Effective initial delay clamped to [`MIN_HOLD_REPEAT_INTERVAL`].
    #[must_use]
    pub fn effective_initial_delay(self) -> Duration {
        self.initial_delay.max(MIN_HOLD_REPEAT_INTERVAL)
    }

    /// Effective repeat cadence clamped to [`MIN_HOLD_REPEAT_INTERVAL`].
    #[must_use]
    pub fn effective_repeat_interval(self) -> Duration {
        self.repeat_interval.max(MIN_HOLD_REPEAT_INTERVAL)
    }
}

/// Pure cadence helper: tick `0` waits the clamped initial delay; subsequent
/// ticks wait the clamped repeat interval.
pub(crate) fn repeat_tick_delay(tick: usize, config: HoldRepeatConfig) -> Duration {
    if tick == 0 {
        config.effective_initial_delay()
    } else {
        config.effective_repeat_interval()
    }
}

/// Pure reduced-motion policy helper: hold-to-repeat starts only when
/// hold-to-repeat is enabled, global motion is enabled, and the effective
/// motion preference resolves to [`MotionPreference::Full`].
pub(crate) fn should_start_hold_repeat(
    hold_enabled: bool,
    motion_enabled: bool,
    effective_preference: MotionPreference,
) -> bool {
    hold_enabled && motion_enabled && matches!(effective_preference, MotionPreference::Full)
}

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
    hold_repeat: Cell<HoldRepeatConfig>,
    motion_preference: Cell<Option<MotionPreference>>,
    repeat_generation: Cell<u64>,
    repeat_active: Cell<bool>,
    repeat_task: RefCell<Option<Task<()>>>,
    capture_owner: String,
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

/// Idempotently invalidate any active repeat generation and drop the timer task
/// (used directly by pointer-capture loss callbacks and by [`stop_repeat`]).
fn stop_repeat_state(core: &NumberCore) {
    core.repeat_generation
        .set(core.repeat_generation.get().wrapping_add(1));
    core.repeat_active.set(false);
    let old_task = core.repeat_task.borrow_mut().take();
    drop(old_task);
}

/// Idempotently stop hold-to-repeat and release pointer capture if held.
fn stop_repeat(core: &NumberCore, window: &mut Window) {
    stop_repeat_state(core);
    let _ = crate::pointer_capture::release(window, &core.capture_owner);
}

/// Apply the immediate first step on left-mouse-down and, when permitted by
/// bounds, configuration, and reduced-motion policy, start a generation-guarded
/// zero-polling repeat timer under pointer capture.
fn begin_hold_repeat(
    core: &Rc<NumberCore>,
    input: &Entity<TextInputState>,
    direction: f32,
    window: &mut Window,
    cx: &mut App,
) {
    stop_repeat(core, window);
    if core.disabled.get() || core.read_only.get() {
        return;
    }
    let changed = core.step_by(input, direction, window, cx);
    if !changed || core.disabled.get() || core.read_only.get() {
        return;
    }
    let hold_cfg = core.hold_repeat.get();
    let motion_cfg = crate::config::current().motion;
    let preference = core
        .motion_preference
        .get()
        .unwrap_or(motion_cfg.preference);
    let effective = preference.effective_in(cx);
    if !should_start_hold_repeat(hold_cfg.enabled, motion_cfg.enabled, effective) {
        return;
    }

    let generation = core.repeat_generation.get().wrapping_add(1);
    core.repeat_generation.set(generation);
    core.repeat_active.set(true);

    let lost_core = core.clone();
    let captured = crate::pointer_capture::acquire(
        window,
        core.capture_owner.clone(),
        move |_window, _app| {
            stop_repeat_state(&lost_core);
        },
    );
    if !captured {
        stop_repeat_state(core);
        return;
    }

    let task_core = core.clone();
    let task_input = input.clone();
    let task = window.spawn(cx, async move |async_cx| {
        let mut tick: usize = 0;
        loop {
            let delay = repeat_tick_delay(tick, hold_cfg);
            async_cx.background_executor().timer(delay).await;
            let mut keep_running = false;
            let update_result = async_cx.update(|window, app| {
                if task_core.repeat_generation.get() != generation || !task_core.repeat_active.get()
                {
                    return;
                }
                if task_core.disabled.get() || task_core.read_only.get() {
                    stop_repeat(&task_core, window);
                    return;
                }
                let stepped = task_core.step_by(&task_input, direction, window, app);
                if stepped && !task_core.disabled.get() && !task_core.read_only.get() {
                    keep_running = true;
                } else {
                    stop_repeat(&task_core, window);
                }
            });
            if update_result.is_err() || !keep_running {
                break;
            }
            tick = tick.saturating_add(1);
        }
    });
    if core.repeat_generation.get() == generation && core.repeat_active.get() {
        let old_task = core.repeat_task.borrow_mut().replace(task);
        drop(old_task);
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
    /// Enable hold-to-repeat stepping on chevron buttons.
    pub hold_to_repeat: Option<bool>,
    /// Initial delay before repeating starts (milliseconds).
    pub repeat_delay_ms: Option<u64>,
    /// Cadence between consecutive repeated steps (milliseconds).
    pub repeat_interval_ms: Option<u64>,
}

impl NumberInputConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> NumberInputConfig {
        NumberInputConfig {
            disabled: None,
            read_only: None,
            step: None,
            hold_to_repeat: None,
            repeat_delay_ms: None,
            repeat_interval_ms: None,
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

    /// Set whether chevron hold-to-repeat stepping is enabled.
    #[must_use]
    pub const fn hold_to_repeat(mut self, value: bool) -> NumberInputConfig {
        self.hold_to_repeat = Some(value);
        self
    }

    /// Set the initial hold-to-repeat delay in milliseconds.
    #[must_use]
    pub const fn repeat_delay_ms(mut self, value: u64) -> NumberInputConfig {
        self.repeat_delay_ms = Some(value);
        self
    }

    /// Set the hold-to-repeat cadence in milliseconds.
    #[must_use]
    pub const fn repeat_interval_ms(mut self, value: u64) -> NumberInputConfig {
        self.repeat_interval_ms = Some(value);
        self
    }
}

impl crate::config::ComponentConfigMerge for NumberInputConfig {
    fn merged(self, other: NumberInputConfig) -> NumberInputConfig {
        NumberInputConfig {
            disabled: other.disabled.or(self.disabled),
            read_only: other.read_only.or(self.read_only),
            step: other.step.or(self.step),
            hold_to_repeat: other.hold_to_repeat.or(self.hold_to_repeat),
            repeat_delay_ms: other.repeat_delay_ms.or(self.repeat_delay_ms),
            repeat_interval_ms: other.repeat_interval_ms.or(self.repeat_interval_ms),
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
        let hold_repeat = HoldRepeatConfig {
            enabled: defaults.hold_to_repeat.unwrap_or(true),
            initial_delay: defaults
                .repeat_delay_ms
                .map_or(DEFAULT_HOLD_REPEAT_DELAY, Duration::from_millis),
            repeat_interval: defaults
                .repeat_interval_ms
                .map_or(DEFAULT_HOLD_REPEAT_INTERVAL, Duration::from_millis),
        };
        let capture_owner = format!("number-input-repeat:{:?}", cx.entity_id());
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
            hold_repeat: Cell::new(hold_repeat),
            motion_preference: Cell::new(None),
            repeat_generation: Cell::new(0),
            repeat_active: Cell::new(false),
            repeat_task: RefCell::new(None),
            capture_owner,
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

    /// Configure chevron hold-to-repeat behaviour.
    #[must_use]
    pub fn hold_repeat(self, config: HoldRepeatConfig) -> NumberInputState {
        self.core.hold_repeat.set(config);
        self
    }

    /// Enable or disable hold-to-repeat stepping on chevron buttons
    /// (enabled by default).
    #[must_use]
    pub fn hold_to_repeat(self, enabled: bool) -> NumberInputState {
        let mut cfg = self.core.hold_repeat.get();
        cfg.enabled = enabled;
        self.core.hold_repeat.set(cfg);
        self
    }

    /// Set the initial delay before hold-to-repeat begins repeating
    /// (clamped to at least [`MIN_HOLD_REPEAT_INTERVAL`]).
    #[must_use]
    pub fn repeat_delay(self, delay: Duration) -> NumberInputState {
        let mut cfg = self.core.hold_repeat.get();
        cfg.initial_delay = delay;
        self.core.hold_repeat.set(cfg);
        self
    }

    /// Set the cadence between consecutive hold-to-repeat steps
    /// (clamped to at least [`MIN_HOLD_REPEAT_INTERVAL`]).
    #[must_use]
    pub fn repeat_interval(self, interval: Duration) -> NumberInputState {
        let mut cfg = self.core.hold_repeat.get();
        cfg.repeat_interval = interval;
        self.core.hold_repeat.set(cfg);
        self
    }

    /// Override the reduced-motion preference used for hold-to-repeat
    /// (defaults to `plainui::config::current().motion.preference`).
    #[must_use]
    pub fn motion_preference(self, preference: MotionPreference) -> NumberInputState {
        self.core.motion_preference.set(Some(preference));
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
        let mut hold = self.core.hold_repeat.get();
        if let Some(v) = config.hold_to_repeat {
            hold.enabled = v;
        }
        if let Some(ms) = config.repeat_delay_ms {
            hold.initial_delay = Duration::from_millis(ms);
        }
        if let Some(ms) = config.repeat_interval_ms {
            hold.repeat_interval = Duration::from_millis(ms);
        }
        self.core.hold_repeat.set(hold);
        self.core.bump();
        self
    }

    fn sync_inner(&self, window: &mut Window, cx: &mut Context<Self>) {
        if (self.core.disabled.get() || self.core.read_only.get()) && self.core.repeat_active.get()
        {
            stop_repeat(&self.core, window);
        }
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
    #[allow(clippy::too_many_lines)] // stepper button wiring + keyboard/semantic handlers
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_inner(window, cx);
        let core = self.core.clone();
        let input = self.input.clone();
        let disabled = core.disabled.get();
        let read_only = core.read_only.get();
        let entity_id = cx.entity_id();
        let build_stepper = |child_name: &'static str, icon_kind: IconKind, direction: f32| {
            let down_core = core.clone();
            let down_input = input.clone();
            let up_core = core.clone();
            let up_out_core = core.clone();
            let leave_core = core.clone();
            let click_core = core.clone();
            let click_input = input.clone();
            let id = gpui::ElementId::NamedChild(
                Arc::new(gpui::ElementId::View(entity_id)),
                SharedString::from(child_name),
            );
            crate::components::button::IconButton::new(id, Icon::new(icon_kind))
                .disabled(disabled || read_only)
                .on_mouse_down(move |_event, window, app| {
                    begin_hold_repeat(&down_core, &down_input, direction, window, app);
                })
                .on_mouse_up(move |_event, window, _app| {
                    stop_repeat(&up_core, window);
                })
                .on_mouse_up_out(move |_event, window, _app| {
                    stop_repeat(&up_out_core, window);
                })
                .on_mouse_leave(move |window, _app| {
                    stop_repeat(&leave_core, window);
                })
                .on_click(move |event, window, app| {
                    // Mouse clicks already stepped on mouse-down; only
                    // keyboard / semantic Invoke / touch clicks step here.
                    if !matches!(event, ClickEvent::Mouse(_)) {
                        stop_repeat(&click_core, window);
                        click_core.step_by(&click_input, direction, window, app);
                    }
                })
        };
        let increase = build_stepper("increase", IconKind::ChevronUp, 1.0);
        let decrease = build_stepper("decrease", IconKind::ChevronDown, -1.0);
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
                        stop_repeat(&key_core, window);
                        key_core.step_by(&key_input, 1.0, window, cx);
                        cx.stop_propagation();
                    }
                    "down" => {
                        stop_repeat(&key_core, window);
                        key_core.step_by(&key_input, -1.0, window, cx);
                        cx.stop_propagation();
                    }
                    "escape" if key_core.repeat_active.get() => {
                        if !crate::pointer_capture::cancel(window, cx, &key_core.capture_owner) {
                            stop_repeat(&key_core, window);
                        }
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
                if semantic_core.repeat_active.get() {
                    stop_repeat(&semantic_core, window);
                }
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

#[cfg(test)]
#[allow(clippy::expect_used, clippy::float_cmp)]
mod tests {
    use super::*;
    use crate::accessibility::{SemanticRole, accessibility_tree, path_automation_id};
    use crate::config::ComponentConfigMerge;
    use crate::semantic_actions::{SemanticAction, dispatch as dispatch_semantic_action};
    use gpui::{
        Bounds, Focusable, Modifiers, MouseButton, Pixels, Point, TestAppContext,
        VisualTestContext, point,
    };

    struct NumberRoot {
        input: Entity<NumberInputState>,
    }

    impl Render for NumberRoot {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .p(px(8.0))
                .child(div().w(px(260.0)).child(self.input.clone()))
        }
    }

    struct TestRig {
        input: Entity<NumberInputState>,
        changes: Rc<RefCell<Vec<f32>>>,
        increase_center: Point<Pixels>,
        decrease_center: Point<Pixels>,
        slider_id: String,
        increase_id: String,
        decrease_id: String,
        outside_point: Point<Pixels>,
    }

    fn mount_number_input(
        cx: &mut TestAppContext,
        build: impl FnOnce(NumberInputState) -> NumberInputState + 'static,
    ) -> (TestRig, &mut VisualTestContext) {
        let changes: Rc<RefCell<Vec<f32>>> = Rc::new(RefCell::new(Vec::new()));
        let recorded = changes.clone();
        let build_slot = RefCell::new(Some(build));
        let (root, vcx) = cx.add_window_view(|_window, cx| {
            let build_fn = build_slot.borrow_mut().take().expect("builder once");
            let recorded = recorded.clone();
            let input = cx.new(|inner_cx| {
                build_fn(
                    NumberInputState::new(inner_cx, 0.0, 100.0, 25.0)
                        .step(5.0)
                        .motion_preference(MotionPreference::Full)
                        .on_change(move |value, _w, _cx| {
                            recorded.borrow_mut().push(value);
                        }),
                )
            });
            NumberRoot { input }
        });
        vcx.refresh().expect("initial paint");
        let input = root.read_with(vcx, |root, _cx| root.input.clone());
        let window_id = vcx.update(|window, _app| window.window_handle().window_id());
        let nodes = accessibility_tree(window_id);
        let slider = nodes
            .iter()
            .find(|node| node.info.role == SemanticRole::Slider)
            .expect("root slider node")
            .clone();
        let mut buttons: Vec<_> = nodes
            .iter()
            .filter(|node| node.info.role == SemanticRole::Button)
            .cloned()
            .collect();
        buttons.sort_by(|a, b| {
            f32::from(a.bounds.origin.y)
                .partial_cmp(&f32::from(b.bounds.origin.y))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        assert_eq!(buttons.len(), 2, "expected increase and decrease buttons");
        let increase_bounds: Bounds<Pixels> = buttons[0].bounds;
        let decrease_bounds: Bounds<Pixels> = buttons[1].bounds;
        let outside_point = point(
            decrease_bounds.right() + px(80.0),
            decrease_bounds.bottom() + px(80.0),
        );
        let rig = TestRig {
            input,
            changes,
            increase_center: increase_bounds.center(),
            decrease_center: decrease_bounds.center(),
            slider_id: path_automation_id(&slider.path),
            increase_id: path_automation_id(&buttons[0].path),
            decrease_id: path_automation_id(&buttons[1].path),
            outside_point,
        };
        (rig, vcx)
    }

    #[test]
    fn repeat_tick_delay_and_min_clamping() {
        let default_cfg = HoldRepeatConfig::default();
        assert!(default_cfg.enabled);
        assert_eq!(default_cfg.initial_delay, Duration::from_millis(400));
        assert_eq!(default_cfg.repeat_interval, Duration::from_millis(60));
        assert_eq!(
            repeat_tick_delay(0, default_cfg),
            Duration::from_millis(400)
        );
        assert_eq!(repeat_tick_delay(1, default_cfg), Duration::from_millis(60));
        assert_eq!(repeat_tick_delay(5, default_cfg), Duration::from_millis(60));

        let too_fast = HoldRepeatConfig::new()
            .initial_delay(Duration::from_millis(0))
            .repeat_interval(Duration::from_millis(5));
        assert_eq!(too_fast.effective_initial_delay(), MIN_HOLD_REPEAT_INTERVAL);
        assert_eq!(
            too_fast.effective_repeat_interval(),
            MIN_HOLD_REPEAT_INTERVAL
        );
        assert_eq!(repeat_tick_delay(0, too_fast), MIN_HOLD_REPEAT_INTERVAL);
        assert_eq!(repeat_tick_delay(1, too_fast), MIN_HOLD_REPEAT_INTERVAL);
    }

    #[test]
    fn should_start_hold_repeat_policy_matrix() {
        assert!(should_start_hold_repeat(true, true, MotionPreference::Full));
        assert!(!should_start_hold_repeat(
            false,
            true,
            MotionPreference::Full
        ));
        assert!(!should_start_hold_repeat(
            true,
            false,
            MotionPreference::Full
        ));
        assert!(!should_start_hold_repeat(
            true,
            true,
            MotionPreference::Reduced
        ));
        assert!(!should_start_hold_repeat(
            true,
            true,
            MotionPreference::Disabled
        ));
        assert!(!should_start_hold_repeat(
            true,
            true,
            MotionPreference::System
        ));
    }

    #[test]
    fn number_input_config_merge_and_toml_schema() {
        let base = NumberInputConfig::new()
            .step(2.0)
            .hold_to_repeat(true)
            .repeat_delay_ms(300)
            .repeat_interval_ms(50);
        let override_cfg = NumberInputConfig::new()
            .hold_to_repeat(false)
            .repeat_interval_ms(80);
        let merged = base.merged(override_cfg);
        assert_eq!(merged.step, Some(2.0));
        assert_eq!(merged.hold_to_repeat, Some(false));
        assert_eq!(merged.repeat_delay_ms, Some(300));
        assert_eq!(merged.repeat_interval_ms, Some(80));

        #[cfg(feature = "toml-config")]
        {
            let parsed = crate::config::from_toml_str(
                r"
                [components.number_input]
                step = 2.5
                hold_to_repeat = false
                repeat_delay_ms = 250
                repeat_interval_ms = 45
                ",
            )
            .expect("valid number_input TOML");
            assert_eq!(parsed.number_input.step, Some(2.5));
            assert_eq!(parsed.number_input.hold_to_repeat, Some(false));
            assert_eq!(parsed.number_input.repeat_delay_ms, Some(250));
            assert_eq!(parsed.number_input.repeat_interval_ms, Some(45));
        }
    }

    #[test]
    fn wizard_stepper_api_unchanged() {
        let handle = crate::components::StepperHandle::new(0);
        assert_eq!(handle.get(), 0);
        let _stepper = crate::components::Stepper::uncontrolled(handle)
            .step(crate::components::Step::new("Account"))
            .step(crate::components::Step::new("Confirm"));
    }

    #[gpui::test]
    fn default_constructor_preserves_backward_compatible_defaults(cx: &mut TestAppContext) {
        let entity = cx.new(|cx| NumberInputState::new(cx, 0.0, 100.0, 25.0));
        entity.read_with(cx, |state, cx| {
            assert_eq!(state.value(), 25.0);
            assert_eq!(state.core.hold_repeat.get(), HoldRepeatConfig::default());
            assert_eq!(state.core.motion_preference.get(), None);
            assert!(!state.core.repeat_active.get());
            assert_eq!(state.text_input().read(cx).value(), "25");
        });
    }

    #[gpui::test]
    fn quick_mouse_press_and_release_steps_once_without_double_step(cx: &mut TestAppContext) {
        let (rig, vcx) = mount_number_input(cx, |s| s);
        vcx.simulate_mouse_down(rig.increase_center, MouseButton::Left, Modifiers::default());
        vcx.simulate_mouse_up(rig.increase_center, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);
        assert_eq!(rig.changes.borrow().as_slice(), &[30.0]);

        vcx.background_executor
            .advance_clock(Duration::from_millis(800));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);
        assert_eq!(rig.changes.borrow().as_slice(), &[30.0]);
    }

    #[gpui::test]
    fn hold_to_repeat_steps_after_initial_delay_and_cadence(cx: &mut TestAppContext) {
        let (rig, vcx) = mount_number_input(cx, |s| s);
        vcx.simulate_mouse_down(rig.increase_center, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);

        // Before initial 400 ms delay elapses, no repeat has fired yet.
        vcx.background_executor
            .advance_clock(Duration::from_millis(350));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);

        // Cross the 400 ms initial delay -> first repeated step (35.0).
        vcx.background_executor
            .advance_clock(Duration::from_millis(60));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 35.0);

        // Three more 60 ms intervals -> 40, 45, 50.
        for expected in [40.0_f32, 45.0, 50.0] {
            vcx.background_executor
                .advance_clock(Duration::from_millis(60));
            vcx.run_until_parked();
            assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), expected);
            let text = rig
                .input
                .read_with(vcx, |s, app| s.text_input().read(app).value().to_string());
            assert_eq!(text, format!("{expected}"));
        }

        vcx.simulate_mouse_up(rig.increase_center, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        vcx.background_executor
            .advance_clock(Duration::from_millis(500));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 50.0);
        assert_eq!(
            rig.changes.borrow().as_slice(),
            &[30.0, 35.0, 40.0, 45.0, 50.0]
        );
    }

    #[gpui::test]
    fn hold_to_repeat_stops_cleanly_at_min_and_max_bounds(cx: &mut TestAppContext) {
        let (rig, vcx) = mount_number_input(cx, |s| {
            s.repeat_delay(Duration::from_millis(100))
                .repeat_interval(Duration::from_millis(30))
        });
        rig.input.update(vcx, |s, cx| s.set_value(90.0, cx));
        vcx.refresh().expect("refresh near max");

        vcx.simulate_mouse_down(rig.increase_center, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 95.0);

        // First repeat hits 100.0; next tick observes boundary and stops.
        vcx.background_executor
            .advance_clock(Duration::from_millis(100));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 100.0);

        vcx.background_executor
            .advance_clock(Duration::from_millis(30));
        vcx.run_until_parked();
        vcx.background_executor
            .advance_clock(Duration::from_millis(200));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 100.0);
        assert_eq!(rig.changes.borrow().as_slice(), &[95.0, 100.0]);
        let (active, owner) = rig.input.read_with(vcx, |s, _| {
            (s.core.repeat_active.get(), s.core.capture_owner.clone())
        });
        assert!(!active);
        vcx.update(|window, _| {
            assert!(!crate::pointer_capture::is_owner(window, &owner));
        });

        // Now test min bound on decrease chevron.
        rig.input.update(vcx, |s, cx| s.set_value(5.0, cx));
        rig.changes.borrow_mut().clear();
        vcx.refresh().expect("refresh near min");

        vcx.simulate_mouse_down(rig.decrease_center, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 0.0);
        vcx.background_executor
            .advance_clock(Duration::from_millis(300));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 0.0);
        assert_eq!(rig.changes.borrow().as_slice(), &[0.0]);
    }

    #[gpui::test]
    fn mouse_up_outside_stops_repeat(cx: &mut TestAppContext) {
        let (rig, vcx) = mount_number_input(cx, |s| {
            s.repeat_delay(Duration::from_millis(100))
                .repeat_interval(Duration::from_millis(40))
        });
        vcx.simulate_mouse_down(rig.increase_center, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        vcx.background_executor
            .advance_clock(Duration::from_millis(100));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 35.0);

        vcx.simulate_mouse_up(rig.outside_point, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        vcx.background_executor
            .advance_clock(Duration::from_millis(300));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 35.0);
        assert!(!rig.input.read_with(vcx, |s, _| s.core.repeat_active.get()));
    }

    #[gpui::test]
    fn mouse_leave_stops_repeat_and_releases_capture(cx: &mut TestAppContext) {
        let (rig, vcx) = mount_number_input(cx, |s| {
            s.repeat_delay(Duration::from_millis(100))
                .repeat_interval(Duration::from_millis(40))
        });
        vcx.simulate_mouse_move(rig.increase_center, None, Modifiers::default());
        vcx.run_until_parked();
        vcx.simulate_mouse_down(rig.increase_center, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        vcx.background_executor
            .advance_clock(Duration::from_millis(100));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 35.0);

        vcx.simulate_mouse_move(
            rig.outside_point,
            Some(MouseButton::Left),
            Modifiers::default(),
        );
        vcx.run_until_parked();
        vcx.background_executor
            .advance_clock(Duration::from_millis(300));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 35.0);
        let (active, owner) = rig.input.read_with(vcx, |s, _| {
            (s.core.repeat_active.get(), s.core.capture_owner.clone())
        });
        assert!(!active);
        vcx.update(|window, _| {
            assert!(!crate::pointer_capture::is_owner(window, &owner));
        });
    }

    #[gpui::test]
    fn capture_cancel_escape_and_idempotent_stop_repeat(cx: &mut TestAppContext) {
        let (rig, vcx) = mount_number_input(cx, |s| {
            s.repeat_delay(Duration::from_millis(100))
                .repeat_interval(Duration::from_millis(40))
        });
        // 1. Capture cancel path (simulates unexpected capture loss / window blur).
        vcx.simulate_mouse_down(rig.increase_center, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        let (gen_before, owner) = rig.input.read_with(vcx, |s, _| {
            (s.core.repeat_generation.get(), s.core.capture_owner.clone())
        });
        let cancelled =
            vcx.update(|window, app| crate::pointer_capture::cancel(window, app, &owner));
        assert!(cancelled);
        assert!(!rig.input.read_with(vcx, |s, _| s.core.repeat_active.get()));
        assert_ne!(
            rig.input
                .read_with(vcx, |s, _| s.core.repeat_generation.get()),
            gen_before
        );
        vcx.background_executor
            .advance_clock(Duration::from_millis(300));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);

        // 2. Escape key while holding stops repeat.
        let focus = rig
            .input
            .read_with(vcx, |s, app| s.text_input().read(app).focus_handle(app));
        vcx.update(|window, app| {
            window.focus(&focus, app);
        });
        vcx.refresh().expect("focus refresh");
        vcx.simulate_mouse_down(rig.increase_center, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 35.0);
        assert!(rig.input.read_with(vcx, |s, _| s.core.repeat_active.get()));

        vcx.simulate_keystrokes("escape");
        vcx.run_until_parked();
        assert!(!rig.input.read_with(vcx, |s, _| s.core.repeat_active.get()));
        vcx.background_executor
            .advance_clock(Duration::from_millis(300));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 35.0);

        // 3. Repeated stop_repeat calls are idempotent and advance generation.
        let core = rig.input.read_with(vcx, |s, _| s.core.clone());
        let g0 = core.repeat_generation.get();
        vcx.update(|window, _| {
            stop_repeat(&core, window);
            stop_repeat(&core, window);
        });
        assert!(!core.repeat_active.get());
        assert_eq!(core.repeat_generation.get(), g0.wrapping_add(2));
    }

    #[gpui::test]
    fn reduced_disabled_motion_and_opt_out_stay_single_step(cx: &mut TestAppContext) {
        for mode in [MotionPreference::Reduced, MotionPreference::Disabled] {
            let (rig, vcx) = mount_number_input(cx, move |s| {
                s.motion_preference(mode)
                    .repeat_delay(Duration::from_millis(80))
                    .repeat_interval(Duration::from_millis(20))
            });
            vcx.simulate_mouse_down(rig.increase_center, MouseButton::Left, Modifiers::default());
            vcx.run_until_parked();
            assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);
            let (active, owner) = rig.input.read_with(vcx, |s, _| {
                (s.core.repeat_active.get(), s.core.capture_owner.clone())
            });
            assert!(!active);
            vcx.update(|window, _| {
                assert!(!crate::pointer_capture::is_owner(window, &owner));
            });

            vcx.background_executor
                .advance_clock(Duration::from_millis(500));
            vcx.run_until_parked();
            assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);
            assert_eq!(rig.changes.borrow().as_slice(), &[30.0]);
        }

        // Explicit hold_to_repeat(false) also keeps single-step under Full motion.
        let (rig, vcx) = mount_number_input(cx, |s| {
            s.hold_to_repeat(false)
                .repeat_delay(Duration::from_millis(80))
                .repeat_interval(Duration::from_millis(20))
        });
        vcx.simulate_mouse_down(rig.increase_center, MouseButton::Left, Modifiers::default());
        vcx.run_until_parked();
        vcx.background_executor
            .advance_clock(Duration::from_millis(500));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);
        assert_eq!(rig.changes.borrow().as_slice(), &[30.0]);
    }

    #[gpui::test]
    fn arrow_keys_and_semantic_actions_step_once_without_repeat(cx: &mut TestAppContext) {
        let (rig, vcx) = mount_number_input(cx, |s| s);
        let focus = rig
            .input
            .read_with(vcx, |s, app| s.text_input().read(app).focus_handle(app));
        vcx.update(|window, app| {
            window.focus(&focus, app);
        });
        vcx.refresh().expect("focus refresh");

        vcx.simulate_keystrokes("up");
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);
        assert!(!rig.input.read_with(vcx, |s, _| s.core.repeat_active.get()));

        vcx.simulate_keystrokes("down");
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 25.0);

        vcx.update(|window, app| {
            dispatch_semantic_action(window, app, &rig.slider_id, SemanticAction::Increment)
                .expect("semantic increment");
            dispatch_semantic_action(window, app, &rig.increase_id, SemanticAction::Invoke)
                .expect("chevron invoke");
            dispatch_semantic_action(window, app, &rig.decrease_id, SemanticAction::Invoke)
                .expect("decrease chevron invoke");
        });
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);
        assert!(!rig.input.read_with(vcx, |s, _| s.core.repeat_active.get()));
        vcx.background_executor
            .advance_clock(Duration::from_millis(600));
        vcx.run_until_parked();
        assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 30.0);
    }

    #[gpui::test]
    fn disabled_and_read_only_block_hold_repeat(cx: &mut TestAppContext) {
        for is_disabled in [true, false] {
            let (rig, vcx) = mount_number_input(cx, move |s| {
                if is_disabled {
                    s.disabled(true)
                } else {
                    s.read_only(true)
                }
            });
            vcx.simulate_mouse_down(rig.increase_center, MouseButton::Left, Modifiers::default());
            vcx.run_until_parked();
            vcx.background_executor
                .advance_clock(Duration::from_millis(600));
            vcx.run_until_parked();
            assert_eq!(rig.input.read_with(vcx, |s, _| s.value()), 25.0);
            assert!(rig.changes.borrow().is_empty());
            let (active, owner) = rig.input.read_with(vcx, |s, _| {
                (s.core.repeat_active.get(), s.core.capture_owner.clone())
            });
            assert!(!active);
            vcx.update(|window, _| {
                assert!(!crate::pointer_capture::is_owner(window, &owner));
            });
        }
    }
}
