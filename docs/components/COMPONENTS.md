# General-purpose components

Newer components built on the shared headless behaviours
(`interaction.rs`), the Semantic Action Engine, and the
config/motion/effect/accessibility contracts every standard
component follows. Runtime behaviour is owner-verified in the
native Showcase (agents compile only).

## Slider (horizontal + vertical)

`Slider::new(id, min, max, value)` is horizontal by default;
`.orientation(Orientation::Vertical)` renders a vertical track
that fills upward from the bottom. Pointer geometry, the
`ThumbOnly` drag policy hit-test, and paint all follow the
orientation; keyboard (arrows/Home/End), step snapping,
controlled/uncontrolled (`SliderHandle`) and semantic actions
(`SetValue`/`Increment`/`Decrement`) are orientation-independent.
Config: `SliderConfig::orientation(..)` or TOML
`[components.slider] orientation = "vertical"`.

## Collapsible

One disclosure unit: a ghost header `Button` (chevron
`ChevronRight` collapsed / `ChevronDown` expanded) plus content
shown while open.

```rust
Collapsible::uncontrolled("details", "Delivery details", handle)
    .child(body)
    .on_toggle(|open, _window, _cx| { /* requested state */ })

Collapsible::new("details", "Delivery details")
    .open(true)              // controlled
    .child(body)
```

Semantics: root role `Group` with live `expanded` state;
`Expand`/`Collapse`/`Invoke` semantic actions run the same
`ExpandableBehavior` toggle as header clicks. Disabled blocks
both paths. `CollapsibleConfig` carries disabled/styles/motion/
effect/accessibility/custom-variant; TOML:
`[components.collapsible] disabled = true`.

## Accordion

Grouped `Collapsible` items (`AccordionItem::new(id, label,
content).disabled(..)`) with two modes:

- `AccordionMode::Single` (default): opening one closes others.
- `AccordionMode::Multiple`: items toggle independently.

State is controlled (`.open_flags(..)` / `.open_indices(..)` +
`.on_change(|indices| ..)`), or uncontrolled via
`Accordion::uncontrolled(id, AccordionHandle)` (shared
`Rc<RefCell<Vec<bool>>>`, inspect with `open_indices()`).
TOML: `[components.accordion] disabled = .., mode =
"single"|"multiple"`.

```rust
Accordion::uncontrolled("faq", handle)
    .item(AccordionItem::new("faq-shipping", "Shipping", body))
    .item(AccordionItem::new("faq-returns", "Returns", body))
    .on_change(|open_indices, _w, _cx| { /* persist */ });
```

## ListBox

Keyboard-navigable option list on `SelectionBehavior`:

```rust
ListBox::uncontrolled("fruits", items, handle)
    .multiple(false)          // default single
    .required(false)
    .wrap(true)
    .focus_handle(focus)
    .on_change(|selected_indices, _w, _cx| { /* persist */ })
```

- Single mode: arrows/Home/End move **and select** (selection
  follows focus); Space/Enter re-selects the active row.
- Multiple mode: arrows move the active row only, Space/Enter
  toggles it. Active-row persistence across rebuilds comes from
  the uncontrolled `ListBoxHandle` (controlled multi-mode
  without a handle resets active to the first selected row).
- Single-character typeahead jumps to the next matching label.
- Per-row semantic actions (`Select`, `AddToSelection`,
  `RemoveFromSelection`, `Invoke`) run
  `SelectionBehavior::handle_select`; the container registers
  `selection_required` / `can_select_multiple`.
- TOML: `[components.listbox] disabled/multiple/required/wrap`.

## NumberInput

Entity component (`NumberInputState`, created with `cx.new`
like `TextInputState`) wrapping a text field + chevron
steppers, normalizing through `RangeBehavior`:

```rust
cx.new(|cx| NumberInputState::new(cx, 0.0, 100.0, 25.0)
    .step(5.0)
    .placeholder("0–100")
    .format(|v| format!("{v:.0}"))
    .on_change(|value, _w, _cx| { /* committed */ }));
```

- Typing commits only finite, in-range text (step-normalized);
  invalid text is marked invalid (validation styling) and never
  commits or fires `on_change`. Steppers clamp by step.
- Up/Down arrows step (captured before the text field's own key
  handling, propagation stopped).
- Semantic `SetValue`/`Increment`/`Decrement` on the root range
  node run the same normalization; `SetText` on the inner field
  commits through the typed path.
- `set_value(..)` is external sync (clamped/stepped, no
  `on_change`); `value()` reads the committed value.
- TOML: `[components.number_input] disabled/read_only/step`.

## Field / FieldGroup, SearchField, TagsInput, PinInput

Entity components built on `TextInputState` (create with
`cx.new`, embed the entity like `Input`):

```rust
cx.new(|cx| SearchFieldState::new(cx)
    .placeholder("Search")
    .on_change(|text, _w, _cx| { /* live text */ })
    .on_submit(|text, _w, _cx| { /* Enter */ }));

cx.new(|cx| TagsInputState::new(cx, vec!["rust".into()])
    .max_tags(8).max_length(24)
    .on_change(|tags, _w, _cx| { /* full list */ }));

Field::new("Email").required(true)
    .description("We never share your address.")
    .control(email_input)          // any control element
    .error("Enter a valid address."); // optional, destructive colour
```

- `Field`/`FieldGroup` are layout + presentation only; business
  validation stays with the application (pass the message to
  `.error(..)`). The error also becomes the accessibility
  description.
- `SearchField` shows a leading search icon, a clear button
  while non-empty (Escape clears with `.clear_on_escape(..)`),
  and a spinner with `.loading(true)`.
- `TagsInput`: Enter (or a pasted delimiter-separated list)
  adds trimmed tags; duplicates rejected unless
  `.allow_duplicates(true)`; Backspace on an empty entry
  removes the last tag; chips are removable.
- `PinInput` shares the `OTPInput` engine with masking and a
  4-box default (`OTPInput::masked(true)` gives the same boxes
  at any length).

## FileInput / Dropzone, TreeSelect, TransferList

- `FileInputState` owns selected paths and opens the platform
  dialog (`App::prompt_for_paths`) from its Browse button;
  cancellation keeps the previous selection. No file contents
  are read or uploaded. `Dropzone` accepts `ExternalPaths`
  drops and offers an accessible Browse button.
  `.accept_extensions(vec!["png".into()])` restricts the
  applied selection (dialog listing is unfiltered — GPUI
  exposes no dialog filter — so non-matching picks/drops are
  discarded, directories always pass).
- `TreeSelectState` composes `TreeView` in an anchored popup
  with optional search filtering (ancestors of matches kept),
  single/multi selection, and a clear button outside the layer
  trigger.
- `TransferListState` moves labelled items between two columns
  (click to mark, arrow buttons move marked/all, per-column
  search, `.disabled_items(..)`). Rows are tab stops: Up/Down
  move focus between enabled rows, Enter/Space toggles marking.
- `TextInputState::show_clear_button(true)` adds a trailing ×
  that appears while the field has content and clears it
  (firing `on_change("")`).

## Colour, circular progress, loading overlay

```rust
ColorPicker::uncontrolled("picker", handle).show_alpha(true);
ColorSwatch::new(color).selected(true);
parse_hex_color("#2878C8");        // -> Hsla
format_hex_color(color);           // -> "#2878C8"
CircularProgress::new("cp", 0.0, 100.0, 72.0).show_percent(true);
LoadingOverlay::new("busy", content).loading(true).description("Loading…");
```

- One `Hsla` value is the source of truth (`ColorPickerHandle`
  for uncontrolled use); conversions go through
  `parse_hex_color`/`format_hex_color`/`normalize_color`.
  The picker edits saturation/value in a two-dimensional field
  (canvas grid at the current hue, drag with pointer capture)
  plus hue/saturation/lightness/alpha sliders; the header shows
  hex and RGB/HSLA readings.
- `CircularProgress` is a canvas ring: determinate arc,
  optional centre label/percent, or an indeterminate pulsing
  arc; range semantics are exposed to accessibility.
- The picker header carries Copy (hex to clipboard) and Reset
  (back to the construction colour) actions; the saturation/
  value field paints a checkerboard under semi-transparent
  colours.
- `LoadingOverlay` covers only its child region (themed scrim
  + spinner) and blocks pointer input there while loading.

## Slider marks/format, RangeSlider distance, MultiSelect limit

- `Slider::marks(vec![(0.0, "0".into()), (50.0, "50".into())])`
  paints exact-fraction ticks (labels under horizontal tracks);
  `.value_format(|v| format!("{v:.0} units"))` customizes the
  accessible value text.
- `RangeSlider::min_distance(..)` / `.max_distance(..)` bound
  the thumb gap during drag, keyboard and semantic actions;
  crossing is still impossible and both thumbs stay in range.
- `MultiSelect::max_selections(n)` ignores adds beyond `n`
  (removals always allowed).

## Conventions shared by these components

- Controlled vs uncontrolled is explicit; requested changes
  always flow through the same closure/semantic-action path.
- Every component exposes `.theme(..)`, `.config(..)`,
  `.style(..)`/`StyleProps`, accessibility builders, peer ids
  where applicable, and config-level motion/effect wrapping.
- Metadata (`plainui::metadata`) registers each component with
  its role, headless behaviour (`expandable`/`range`), variants
  and verified semantic actions.
