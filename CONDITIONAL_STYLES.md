# Conditional Styles, Inheritance & Unset

## Two mechanisms

1. **Component states** — `StyleProps` on interactive
   components: base → disabled merge → focus → hover → active
   (GPUI refinement order). Deterministic, unchanged.
2. **Scopes** — `StyleScope` resolves [`Style`]s at layout time
   against a snapshot: hover (live), focus/focus-within (via a
   supplied `FocusHandle`), owner-supplied
   checked/selected/open/disabled/invalid/loading, data
   attributes, peer states, and structural position.

Precedence inside a scope: base style, then matching rules in
declaration order (later rules win per field). Combined with
component states: scope styles apply to the scope root element;
inner components keep their own StyleProps precedence.

## Conditions (`ScopeCondition`)

- Atomic: `Always`, `Hover`, `Focus`, `FocusWithin`, `Checked`,
  `Selected`, `Open`, `Disabled`, `Invalid`, `Loading`,
  `DataEquals`, `DataPresent`.
- Combinators: `.and(..)`, `.or(..)`, `.not(..)` (typed, no
  string parsing; allocation-free except the boxed tree you
  built).
- Peer: `Peer { id, state }` / `when_peer(id, state, style)`.
  Peers publish via `publish_peer_state(window, id, snapshot)`
  on change; `StyleScope` automatically publishes its own hover
  under its scope id, so scope→scope peers work with no wiring.
  Clear with `clear_peer_state` on unmount. Unpublished peers
  simply don't match.
- Structural: `FirstChild`, `LastChild`, `OnlyChild`,
  `OddChild`, `EvenChild`, `NthChild(n)` (1-based),
  `NthChildAnB { a, b }` — matched against the snapshot's
  structural index/count (supplied via `StyleScope::at(i, n)`;
  z-order and dense placement never change structural indices).

## Inheritance & reset

Property semantics in the `Style` data model:

| Concept | Meaning |
| --- | --- |
| Unspecified (`None`) | inherit whatever lower precedence provides |
| Explicit value | wins at this level |
| `Auto` (lengths) | definite auto size (clears inherited definite sizes) |
| Unset (`Style::unset(group)`) | explicit clear: lower values do **not** resurface |

Naturally inherited properties (GPUI text-style chain):
typography (family/size/weight/style/spacing/decorations),
text colour, cursor; PlainUI-scoped: direction, user-select
(consumed by text components), pointer-events (inherited via
the vendored hit-test scope stack). Box properties
(width/margin/padding/position…) never inherit.

Reset examples:

```text
Style::reset()                       // everything unspecified
base.merge(Style::new().unset(StyleUnset::Background))
component.style(Style::new().unset(StyleUnset::Padding))
```

`unset` composes through `merge`: the mask propagates until a
later merge sets the group again (then the bit prunes).
`Style::reset()` is exactly `Style::new()` (merge identity).

Precedence (low → high): component built-in defaults → TOML
component defaults → variant (incl. custom `extends`) → named
preset → reusable style → inline `style()` → conditional
states (focus < hover < active; disabled merges over base and
suppresses hover/focus/active).

## Pointer events

`pointer_events(StylePointerEvents::None)` (vendored GPUI hit
transparency): the element paints and occupies layout normally
but is skipped by hit-testing (no hover, no click interception,
no scroll blocking), inherited by descendants unless they set
`Auto` explicitly. Keyboard focus, semantic actions, and
programmatic interaction are unaffected — those are separate
policies (`disabled`, read-only). This is distinct from
opacity 0 (still hit-testable), visibility hidden (not
painted/hit-testable, space kept), display none (no layout),
and disabled (component-level interaction gating).
