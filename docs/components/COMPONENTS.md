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

## Conventions shared by these components

- Controlled vs uncontrolled is explicit; requested changes
  always flow through the same closure/semantic-action path.
- Every component exposes `.theme(..)`, `.config(..)`,
  `.style(..)`/`StyleProps`, accessibility builders, peer ids
  where applicable, and config-level motion/effect wrapping.
- Metadata (`plainui::metadata`) registers each component with
  its role, headless behaviour (`expandable`/`range`), variants
  and verified semantic actions.
