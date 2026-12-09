# Positioning: Fixed & Sticky

PlainUI positioning modes (`StylePosition`): `Static` (in flow,
insets ignored), `Relative` (in flow, offset), `Absolute` (out of
flow against the nearest positioned ancestor), `Fixed`
(viewport-pinned), `Sticky` (in flow, scroll-pinned). Relative
and absolute are GPUI/Taffy-native and unchanged. Fixed and sticky
need window/scroll context Taffy's layout pass does not have, so
PlainUI implements them as shared elements over the same layout
tree — no separate render pass, no extra windows.

## Coordinate spaces

- **Window/viewport coordinates**: logical pixels relative to the
  window's top-left. `Window::viewport_size()` is the source;
  DPI scaling happens inside GPUI's layout (scaled px), never
  twice.
- **Layout coordinates**: Taffy positions before ancestor element
  offsets (scroll offsets, transforms) are applied.
- **Paint coordinates**: layout + accumulated element offsets.
  Fixed/sticky shifts are computed and applied in this space at
  prepaint via `Window::with_element_offset`, so the shifted
  bounds are the ones used for painting, hit-testing, and
  accessibility registration alike.

## Fixed

```text
Box::new().fixed().bottom(24.0).right(24.0)          // styled box
Fixed::wrapped(content).bottom(24.0).right(24.0)     // any element
const BAR: Style = Style::new().fixed().bottom(24.0).right(24.0);
Flex::new().child_fixed(Fixed::wrapped(button).bottom(24.0))
```

Behaviour:

- Removed from flow (absolute in the Taffy tree); intrinsic or
  explicit size, min/max, viewport/container units all apply.
- At prepaint the element's shift cancels every ancestor scroll
  offset (nested `ScrollArea`s included) and clears ancestor
  content masks (`Window::with_cleared_content_mask`, vendored
  GPUI patch), so the element paints and hit-tests at the exact
  viewport rect implied by its insets — e.g. `right(24)` puts
  its right edge 24 logical px from the window's right edge.
- Window resize re-anchors automatically (desired origin is
  recomputed from the live viewport size each frame). No frames
  are requested while idle.
- Percentage *sizes* resolve against the containing block
  (absolute layout); viewport-relative sizing is what
  `vw`/`vh` units are for (see `LAYOUT_UNITS` notes in
  `.dev/docs/research/CSS_COVERAGE.md`). Percentage *insets* resolve against the
  viewport.

On a raw GPUI element (`div().fixed()` from the vendored patch)
fixed lays out as absolute — true pinning requires the PlainUI
`Fixed` element (above), which is also what `Box::fixed()`,
`Flex::child_fixed`, and `Grid::child_fixed` produce.

## Sticky

```text
Box::new().sticky().top(0.0)
Sticky::wrapped(header).top(12.0)
Flex::new().child_sticky(Sticky::wrapped(item).inset_inline_start(8.0))
```

Behaviour:

- In flow at its natural position. Inside the nearest ancestor
  `ScrollArea` (resolved by element-path prefix against the
  scroll driver's published viewport state — the *nearest*
  navigator wins, so nested scroll areas behave correctly), when
  scrolling carries it past its inset it pins to the inset and
  releases at its parent's bounds
  (`Window::parent_layout_bounds`, vendored GPUI patch).
- Axes: `top`/`bottom` (block) and `left`/`right` (inline) pin
  independently and may combine; logical `inset_inline_*` /
  `inset_block_*` builders resolve at call time under the
  current direction scope.
- An element taller/wider than the scrollport pins its start
  edge (as in CSS): the far edge stays unreachable by the pin,
  though normal scrolling remains possible outside the pin range.
- Outside any `ScrollArea` a sticky element behaves as relative
  content (the window itself does not scroll in GPUI).
- Raw GPUI scroll containers participate too: every scrollable
  `Div` publishes a scroll context during prepaint (vendored
  patch, `Window::scroll_contexts`), and sticky resolution
  picks the longest matching ancestor path across both sources.
  A window-root scrollable `Div` therefore provides
  viewport-level sticky behaviour; without any scrollable
  ancestor the deterministic fallback is plain relative
  behaviour (documented, never a jump).
- Only the sticky subtree's prepaint offset changes while
  scrolling — no full-window relayout, and no frames are
  requested at rest. Wheel, drag, programmatic, smooth, snap,
  and accessibility scrolling all move the same `ScrollHandle`
  offset, so sticky follows every path uniformly. Identity,
  focus, and semantics are stable across pin/unpin transitions.

## Insets

Shared typed model (`StyleLength`, so px/rem/percent/units all
work): `top/right/bottom/left`, `inset`, `inset_x`, `inset_y`,
plus logical `inset_inline_start/end` and
`inset_block_start/end`. Physical insets win over logical ones
on the same edge (see `UTILITIES.md` precedence). With opposing
insets and auto size, the box stretches between them (Taffy
absolute behaviour, also for fixed); with an explicit size the
start inset (left/top under LTR) wins, matching CSS.

## TOML

```toml
[styles.floating_action]
position = "fixed"
bottom = 24
right = 24
z_index = 20

[styles.sticky_header]
position = "sticky"
top = 0
z_index = 10
```
