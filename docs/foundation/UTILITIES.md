# Typed Utilities

PlainUI utilities are type-safe Rust builders on the shared
[`Style`](../../crates/plainui/src/styling/style/mod.rs) bag and the layout primitives
— no CSS text, no runtime parsing. Styles are plain `Copy` data, so
they work in `const` items and merge field-wise (`merge` / `+`):
later set fields win, unset fields inherit.

```text
const CARD: Style = Style::new()
    .bg_semantic(SemanticColor::Card)
    .rounded(12.0)
    .p(16.0)
    .w_rem(20.0)          // rem length (root font scale)
    .ms(8.0);             // logical inline-start margin (LTR: left)

let label = Label::new("dismiss")
    .style(Style::new().text_transform(TextTransform::Uppercase));

let clamped = Label::new("A long label …")
    .style(Style::new().line_clamp(1).text_overflow(StyleTextOverflow::Ellipsis));
```

(Shown as text, not doctests — like the rest of the crate docs.)

## Lengths

`StyleLength` covers everything GPUI's size system can express:

- `Px(Pixels)` — logical pixels (`Style::w(120.0)`),
- `Rems(Rems)` — root-relative (`w_rem(2.0)`, TOML `"2rem"`),
- `Percent(f32)` — fraction of parent (`w_percent(0.5)`, TOML `"50%"`),
- `Auto` — explicit auto; clears an inherited definite size
  (`w_auto()`, TOML `"auto"`). Distinct from leaving the field
  unset, which inherits.

Generic setters: `w_length/h_length/size_length/min_w_length/…`.
`StyleLength::parse("50%")` / `parse("2rem")` / `parse("auto")`
mirror the TOML forms. Viewport/container units do not exist in
GPUI 0.3.0 (see `.dev/docs/research/CSS_COVERAGE.md`).

## Logical properties

GPUI has no logical properties or text direction, so PlainUI maps
the inline axis to the physical axis under LTR and documents it:
`ms`/`me` (inline-start/end margin) and `ps`/`pe` (padding) map to
left/right; a physical `ml`/`pl` set on the same style wins over
the logical one.

## Visibility & positioning

- `visibility(StyleVisibility::Hidden)` keeps layout space, does
  not paint, and is hidden from accessibility — not the same as
  `opacity(0.0)`.
- `visibility(StyleVisibility::None)` / `visible(false)` is
  display-none: no layout, paint, hit-testing, or a11y node.
- `relative()` / `absolute()` with `top/right/bottom/left`,
  `inset`, `inset_x`, `inset_y` (negative insets allowed).
  `fixed`/`sticky` do not exist in GPUI 0.3.0 — see the coverage
  matrix for the overlay-engine alternative.

## Overflow shorthand

`overflow(StyleOverflow::Hidden)` sets both axes;
`overflow_x`/`overflow_y` set one. `Scroll` makes the axis
scrollable (with `ScrollHandle` tracking on stateful divs).

## Conditional styles

Interactive components carry `StyleProps` (base + hover/focus/
active/disabled) with builders `hover_style`, `focus_style`,
`active_style`, `disabled_style`, and closure forms
`hover(|s| …)` etc. Precedence is deterministic:
variant → base (+disabled merge) → focus → hover → active.

For parent/group effects use `StyleScope` (see `.dev/docs/research/CSS_COVERAGE.md`):

```text
StyleScope::new("card")
    .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(8.0))
    .hover_style(Style::new().bg_semantic(SemanticColor::Primary))
    .when(ScopeCondition::DataEquals("kind", "hero"), hero_style)
    .data("kind", "hero")
    .child(content)
```

Hover is tracked live; focus needs `.focus_handle(..)`;
checked/selected/open/disabled/invalid are owner-supplied values
the owner rebuilds with (an entity `cx.notify()` per change is the
normal pattern).

## Cursor, selection, pointer events

- `cursor(CursorStyle)` — GPUI's full cursor set.
- `user_select(bool)` — honored by `TextInput`/`SelectableText`:
  selection gestures (drag, double-click word, select-all,
  shift-select) are gated; caret movement and editing still work.
- `pointer_events(StylePointerEvents)` — real hit-test
  transparency (vendored GPUI patch): `None` elements paint and
  lay out normally but are skipped by hit-testing (no hover, no
  click interception, no scroll blocking), inherited by
  descendants unless they set `Auto`. Keyboard focus and
  semantic actions are unaffected (separate policies). See
  `CONDITIONAL_STYLES.md` for the distinctions vs opacity/
  visibility/disabled.

## TOML equivalents

Every builder above has a schema-v1 TOML key in style presets
(`[styles.<name>]` and component variant tables): lengths accept
numbers (px), `"50%"`, `"2rem"`, `"120px"`, `"auto"`; strings for
`visibility`, `position`, `white_space`, `text_overflow`,
`text_transform`, `pointer_events`; numbers (signed where legal)
for insets/margins/logical properties; booleans for `visible` and
`user_select`. Unknown keys and invalid values are load errors.
See `CONFIGURATION.md`.
