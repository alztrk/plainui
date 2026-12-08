# Headless UI & Composition

Headless behaviours in PlainUI are plain, render-independent
state machines with a controlled/uncontrolled contract. Visuals
stay with the caller (any GPUI element tree); behaviour,
keyboard semantics, semantic actions, and accessibility state
come from the shared types in `interaction.rs`.

## Contract (all behaviours)

- **Uncontrolled**: internal state is authoritative; interaction
  methods apply immediately and return the new value.
- **Controlled**: interaction methods return the *requested*
  value without applying it — the owner applies it via
  `set_controlled`/`set_config` after its own logic. Controlled
  state is never mutated behind the owner's back.
- **Disabled** blocks activation on every input path
  (pointer, keyboard, semantic action). **Read-only** blocks
  value changes but keeps selection/focus/copy semantics where
  applicable.
- Semantic actions funnel through
  `handle_action(SemanticAction)` so mouse, keyboard, UIA, and
  programmatic activation share one path (no synthetic clicks).

## Behaviour catalog

| Type | State | Key API |
| --- | --- | --- |
| `PressableBehavior` (+ `PressableState`) | hover/pressed/focused/disabled/loading | `pointer_down/up`, `handle_action(Invoke)` |
| `ToggleBehavior` (+ `ToggleBehaviorConfig`, `TriState`) | checked/unchecked/indeterminate | `toggle`, `handle_action(Toggle|Invoke)` |
| `SelectionBehavior` | active vs selected (single/multi, required, disabled, wrap) | `select`, `toggle_select`, `move_next/previous`, `typeahead` |
| `ExpandableBehavior` | open/closed | `open/close/toggle_open`, `handle_action(Expand|Collapse)` |
| `RangeBehavior` | clamped/stepped value | `request_set`, `increment/decrement/home/end`, `handle_action(SetValue|Increment|Decrement)` |
| `OverlayTriggerBehavior` | trigger open state | `open/close/toggle`, `handle_action(Expand|Collapse|Dismiss|Invoke)` — rendering/anchoring stay with the shared overlay engine |
| `EditableConfig` | policy surface over `TextInputState` | `apply(&mut state)` (value/caret/IME remain TextInput's engine) |

`ToggleableState` and `SelectableState` remain as lightweight
pure helpers; the `*Behavior` types are the full contract.

## Integration status (honest)

Standard components (Button, Checkbox, Switch, Slider, Tabs,
Select…) keep their existing, working internal implementations
and public APIs — they are **not** yet re-implemented on top of
these behaviour types. The behaviours are the shared contract
for custom compositions (see the Showcase Compositions page:
custom toggle/switch, selection group, expandable panel, range
control built from them). Migrating individual standard
components onto them is incremental future work, tracked in
`ROADMAP.md`; unwrap behaviour where a component already
matches the contract exactly.

## Slots

`Slot` kinds: one-shot `Element`, entity `View`, theme
`Factory`, overlay `ContextFactory`, and state `StateFactory`
(receives a `SlotContext` snapshot + theme via
`resolve_with`). Owners resolve slots per frame; factories run
only when resolved. Named slots are component fields
(`leading`, `trailing`, `header`, …) — see `metadata` for each
component's slot list.

## Typed context

`context` module: `ContextKey` marker traits with associated
cloneable values; `with_context` (build-time) and
`ContextProvider`/`ContextConsumer` elements (layout-time,
survives portals/deferred draws/fixed positioning because it
follows the element tree). Nearest provider wins; no string
keys, no global registry.

## Lifecycle

Behaviours are plain data owned by the caller's entity/struct —
no timers, no registries, no per-behaviour frames. Peer/observer
registries are bounded and generation-swept (see
`PERFORMANCE_POLICY.md`); unmount cleanup is dropping the owner
state (plus `clear_peer_state` for published peers).
