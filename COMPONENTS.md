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

## Conventions shared by these components

- Controlled vs uncontrolled is explicit; requested changes
  always flow through the same closure/semantic-action path.
- Every component exposes `.theme(..)`, `.config(..)`,
  `.style(..)`/`StyleProps`, accessibility builders, peer ids
  where applicable, and config-level motion/effect wrapping.
- Metadata (`plainui::metadata`) registers each component with
  its role, headless behaviour (`expandable`/`range`), variants
  and verified semantic actions.
