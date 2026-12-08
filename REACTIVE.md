# Reactive State & Forms

Two cooperating layers in the library root:

- `plainui::reactive` — signals, derived signals, batching and
  view binding.
- `plainui::forms` — validated fields on signals, aggregated
  into a form with submit/reset.

Runtime behaviour is owner-verified in the Showcase
**Reactive State & Forms** page (agents compile only).

## Signals

```rust
let count = Signal::new(0);
let doubled = count.derive(|n| *n * 2);

let _subscription = count.subscribe(|value, _cx| {
    // react to every committed change
});

count.set(21, cx);           // doubled.get() == 42
count.set_if_changed(21, cx); // false — no notification
```

- `Signal<T>` is a cheap `Rc` clone; `get()` clones the value,
  `with(|v| ..)` reads without cloning.
- Mutation is `set(value, cx)` (GPUI-first: subscribers receive
  the triggering `&mut App` so they can `cx.notify()` views).
  `set_if_changed` (for `PartialEq`) skips no-op writes.
- `derive(|&T| U) -> Signal<U>` is push-based: recomputed on
  every source set, notified through the same `cx`. The derived
  signal keeps its forwarding subscription alive for exactly its
  own lifetime.
- `batch(cx, |cx| { .. })` coalesces bursts: each touched signal
  notifies at most once, after the closure, with its final
  value. Nested batches flush at the outermost exit.
- `bind_view(weak_entity)` returns a subscription that
  `cx.notify()`s the view on every change — store it in the
  view struct. Dropping any `Subscription` unregisters it.
  Registries are bounded (4096 subscribers/signal; excess
  subscriptions are inactive, never panicking).
- `setter_for(signal)` adapts a signal to the common
  `Fn(T, &mut Window, &mut App)` component-handler shape.

## Form fields

```rust
let name = FormField::new("name", String::new())
    .validator("required", required_validator());
let age = FormField::new("age", 0.0f32)
    .validator("range", range_validator(0.0, 150.0));

let form = Form::new().add(name.clone()).add(age.clone());

// Two-way text binding: handler at construction + sync after.
let input = cx.new(|cx| {
    TextInputState::new(cx)
        .placeholder("Your name")
        .on_change(name.text_on_change())
});
let _binding = name.bind_text_input(&input, cx); // store this!
```

- `field.set(.., cx)` is user interaction (marks touched);
  `field.sync(.., cx)` is external state (no touched). Both
  write the same backing signal components/subscribers read.
- Validators are named `Fn(&T) -> Result<(), String>`; they run
  on demand in `errors()`/`is_valid()` — no cached error state.
  Built-ins: `required_validator()`, `min_length_validator(n)`,
  `range_validator(min, max)`.
- Text binding (`T: Display + FromStr`): successful parses
  commit and clear the parse error; failed parses keep the last
  committed value and record the parse error (listed first in
  `errors()` under the `"parse"` validator). Programmatic
  signal changes rewrite the text without firing the input's
  change handler (no loops).
- `field.change_handler()` fits `Fn(T, &mut Window, &mut App)`
  component handlers (checkbox/switch/slider-style).
- `reset(cx)` restores the initial value and clears
  touched/parse state.

## Form aggregation

```rust
if form.submit(window, cx, |_window, _cx| { /* persist */ }) {
    // valid — handler ran
}
// form.errors() -> Vec<(field_name, message)>
// form.validate_all() marks everything touched
// form.reset(cx)   restores every field
```

`Form` type-erases fields behind `FormFieldLike`,
`validate_all()` is the show-all-errors gesture, and `submit`
runs it before invoking the success handler. Rebuild-time
reads (`value()`, `errors()`, `is_valid()`) are pure — paint
them directly; subscribe to signals only where a view must
re-render on change.
