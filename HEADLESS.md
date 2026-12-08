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
| `EditableConfig` | policy surface over `TextInputState` | `apply(&mut state)`; `TextInputState::editable_config()` snapshots it |
| `TextEditingEngine` (`text_engine`) | buffer/caret/selection/marked range/undo (bounded, 200) | `replace_range`, `undo/redo`, `move_to/select_to`, boundary helpers — render-independent |
| `TextIndexMap` (`text_mapping`) | source <-> rendered <-> UTF-16 offsets | `identity/password`, `source_to_rendered`, `rendered_to_source`, `source_to_utf16` |
| `BehaviorPreset` | static preset data -> behaviours | `toggle_behavior()`, `range_behavior()`, `selection_behavior(count)`, `expandable_behavior()`, `overlay_trigger_behavior()`, `editable_config()`, `pressable_behavior()` |

`ToggleableState` and `SelectableState` remain as lightweight
pure helpers; the `*Behavior` types are the full contract.

## Integration status (honest)

Standard components now run on these behaviours as the single
authoritative state (public APIs unchanged):

- `ToggleBehavior`: Checkbox (tri-state), Switch and
  ToggleButton (binary, `allow_indeterminate = false`).
- `PressableBehavior`: Button/IconButton core gating — loading
  blocks activation on click and semantic paths alike.
- `RangeBehavior`: Slider (drag snap, keyboard
  arrows/Home/End, semantic SetValue/Increment/Decrement;
  default keyboard step = 1% of range) and ProgressBar
  (read-only controlled range; `SetValue` answers `ReadOnly`).
- `SelectionBehavior`: RadioButton/RadioGroup, Tabs, and
  Select (controlled values sync in via `sync_selected`;
  roving, typeahead, required single-select). Select option
  rows and menu-style activation gate through `handle_select`.
- `OverlayTriggerBehavior` / `ExpandableBehavior`: Select and
  SplitButton trigger semantics; Popover/Dialog/AlertDialog/
  Drawer/HoverCard semantic open paths. Rendering and the
  live open state stay with the shared overlay layer — the
  behaviours own the trigger contract, never a second copy of
  open state.
- `TextEditingEngine`: TextInput/Textarea (same entity type)
  and SelectableText hold their buffer/caret/selection/
  marked-range/undo in the engine; the entity adds focus,
  blink, painting, and IME plumbing. Source<->rendered
  coordinate conversion (password bullets, shaped-line
  locals, UTF-16 for IME/UIA) goes through `TextIndexMap`.

Not migrated (honest): DropdownMenu/ContextMenu open state
and Toast queueing are owned by the shared overlay layer's
own state machine (`metadata` reports `headless: None` for
them); menu item activation keeps its existing handler paths.

### Automatic peer publishing

Standard components publish peer state automatically when
given `.peer_id(..)` (see `CONDITIONAL_STYLES.md`): Checkbox,
Switch, Button/IconButton/ToggleButton (hover/focus/state),
SplitButton (open), Slider (hover/disabled + edit paths),
Select (open/selected), RadioButton/RadioGroup
(checked/selected), Tabs (selected), TextInput
(focus/disabled/invalid). Publishing is event-driven; a
*changed* snapshot schedules one coalesced frame so dependent
scopes re-evaluate promptly. The peer registry is bounded
(256) and generation-swept: entries neither published nor
looked up for a frame are dropped on unmount.

Named presets: `[behaviors.<name>]` TOML tables (validated:
kind, tri-state name, flags, range bounds/step) register
`BehaviorPreset`s reachable as
`config.behavior_preset_named(..)` and in code via
`BehaviorPreset { .. }`.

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
