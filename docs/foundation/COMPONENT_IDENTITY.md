# Component Identity

How PlainUI components keep independent runtime state (animation,
presence, tooltip timers, overlay open state) without forcing users
to hand out ids for static trees — and without the collisions the
old label-derived approach allowed.

## The GPUI contract (vendored 0.3.0 + PlainUI patch)

GPUI element state is keyed by `GlobalElementId`: the stack of
explicit `ElementId`s from ancestors. Upstream 0.3.0 gives elements
whose `id()` returns `None` **no** identity at all (stateless
fallback — elapsed time cannot persist). The vendored patch
(`gpui-patch: structural generated element ids`) assigns every
id-less element a generated positional segment
(`NamedInteger("plainui-generated", n)` by draw order, reset per
frame), so:

- **Static trees**: identity is structural (tree position) — stable
  across frames, independent of content. Two
  `Badge::new("Active").config(ANIMATED_BADGE)` siblings have fully
  independent state. Changing a label never changes identity.
- **Explicit ids win**: `.id(..)` / constructor ids (Checkbox,
  Button, …) and `.key(..)` on id-less components pin identity
  across insertion/removal/reordering — use them for dynamic lists.
- **Honest limits**: positional identity shifts when siblings are
  inserted/removed/reordered or conditionally skipped. PlainUI does
  not claim stability it cannot provide; dynamic collections should
  use keys. No per-render random ids, no label hashes, no global
  counters, no pointer addresses are used anywhere.

## How components use it

| Component class | Identity source |
| --- | --- |
| Constructor-id components (Button, Checkbox, Switch, Slider, Select, RadioButton, Spinner, Skeleton, ProgressBar, ScrollArea…) | constructor id (explicit, required) |
| Id-less components (Badge, Card, Separator, Label, Avatar, Tabs, RadioGroup, TextInput) | structural positional by default; `.id(..)`/`.key(..)` override |
| Tooltips | trigger-derived or explicit (`Tooltip::new(id, …)`); stateless triggers still hover correctly via per-frame measurement |
| Overlays | explicit identity → trigger identity → positional; stack keys are the resulting global paths |
| `MotionExt::animate(..)` | explicit id parameter (documented GPUI `with_animation` parity) |
| `AnimatedView`/`EffectView`/`PresenceView` | `new(id, …)` explicit or `new_idless(…)` structural |

Config-level motion/effects (`wrap_config_motion_effect`) take
`Option<&ElementId>`: `Some` derives `"{id}#motion"`/`"{id}#effect"`,
`None` uses the idless views (structural). Stateless components
without motion/effect carry no runtime state at all (no wrapper
cost beyond the element itself — wrappers activate only when a
config actually sets motion/effect).

## Cleanup

- GPUI drops per-element state when an element leaves the tree
  (timers/tasks cancelled with it).
- Cross-element registries (container measurements, tooltip shared
  cells, accessibility nodes, overlay stack, focus scopes, toast
  manager) are **frame-generation swept** (`lifecycle.rs`): entries
  not touched within the last frame are dropped — removal and
  window-close cleanup without FIFO eviction of live entries.
- Remount isolation: a re-mounted component at the same position
  with the same explicit id resumes its prior state (GPUI contract);
  at a new position/key it starts fresh. Window close drops all
  window-keyed state (`clear_window` on each registry).
