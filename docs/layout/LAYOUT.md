# Layout: Flex, Grid, Containers

Layout primitives live in
[`layout`](../../crates/plainui/src/layout_engine/layout/mod.rs) and run on GPUI's Taffy
layout (flex fully upstream; grid track templates via the minimal
vendored patch). Definitions are reusable data (`LayoutConfig`,
`GridConfig`), identical definitions load from `plainui.toml`
presets, and responsive overrides evaluate at layout time — no
per-frame polling anywhere. See `.dev/docs/research/CSS_COVERAGE.md` for the full
capability matrix including honest gaps.

## Flex

```text
Flex::new()
    .row()
    .gap(12.0)
    .items_center()
    .justify_between()
    .child(Label::new("Left"))
    .child(Spacer::new())
    .child(Button::new("Right"))
```

- Direction: `row`, `column`, `row_reverse`, `column_reverse`.
- Wrap: `wrap`, `nowrap`, `wrap_reverse` (lines stack backwards).
- Alignment: `items_start/center/end/baseline`,
  `justify_start/center/between`, `align_content_*`, per-item
  `align_self_*` via `Flex` item builders (`grow`, `shrink`,
  `basis_px`, `basis_percent`).
- **Ordering**: GPUI/Taffy 0.9 has no `order` property.
  `child_ordered(order, child)` stable-sorts children before
  layout (ties keep insertion order). Focus and accessibility
  order follow the same sorted sequence — there is one order,
  not a divergent visual/DOM pair.
- Scroll-wheel: `.on_scroll(handler)` on an explicit `.id(..)`.
- Responsive: `.responsive(condition, LayoutConfig)` /
  `.container_query(name, condition, LayoutConfig)` merge config
  at layout time.

Stacks: `Stack()` (column, gap 8), `VStack()`, `HStack()`,
`Wrap`, `Split`, `Center`, `Spacer`. `Box` is the styled shell:
`PlainBox::new().style(..).child(..)` (named `PlainBox` in the
prelude to avoid clashing with GPUI concepts).

## Grid

Counts, explicit templates, implicit tracks, auto-flow, gaps:

```text
Grid::new()
    .column_tracks([GridTrackSize::Px(120.0), GridTrackSize::Fr(1.0)])
    .auto_flow(GridFlow::Row)
    .child_at(content, row, column, row_span, column_span)
```

Track sizes: `Px`, `Percent`, `Fr`, `Auto`, `MinContent`,
`MaxContent`, `FitContent(px)`, `MinMax(min, max)`. Templates
accept repeats: `GridTemplatePart::Repeat(GridRepeat::Count(3),
tracks)`, `AutoFit`, `AutoFill`; shortcuts
`columns_auto_fit(min_px)` / `columns_auto_fill(min_px)` for
`repeat(auto-fit, minmax(min, 1fr))`.

### Named template areas

GPUI exposes no template-areas field, so PlainUI validates the
area map (uniform columns, valid names, every name a complete
rectangle; `.` = empty cell) and translates it to explicit grid
lines. Resolution happens at layout time against the *effective*
config, so responsive area overrides work and
`child_in_area` may be called before `.areas(..)`:

```text
Grid::new()
    .areas(&["header header", "nav main"])
    .child_in_area(header, "header")
    .child_in_area(nav, "nav")
    .child_in_area(main, "main")
```

An unresolved/invalid name auto-places (documented behaviour,
not a silent error): check definitions with
`GridConfig::areas_valid()` / `area_bounds(name)` in Rust. In
TOML, invalid area maps are load errors:

```toml
[grids.app-shell]
areas = ["header header", "nav main"]
```

When no explicit templates/counts are set, a valid area map also
implies the row/column counts.

## Containers & queries

`Container` scopes theme/config to children built afterwards and,
with `.query_container(name)` (+ `.id(..)`), publishes its
measured size for descendants:

```text
Container::new().query_container("sidebar").child(...)
Flex::new().container_query("sidebar", ContainerCondition::new().min_width(320.0), LayoutConfig::new().row())
```

Measurements are previous-frame, bucketed, and
oscillation-frozen (see `responsive` module docs) — query results
can never feed back into the measurement they were computed from
within the same frame.

## Observers

`Observed` wraps any child and reports size/visibility changes
(1px deadband, first-frame initial fire, viewport-intersection
visibility only):

```text
Observed::new(content)
    .id("panel")
    .on_resize(|entry, _window, _cx| { /* entry.size */ })
    .on_visibility(|entry, _window, _cx| { /* entry.visible */ })
```

Handlers run during prepaint; update entity state and
`cx.notify()` from them rather than mutating shared state
directly. See `.dev/docs/research/CSS_COVERAGE.md` for limits (no thresholds, no
occlusion detection).

## Units: viewport & container relative

`StyleLength` also accepts viewport units (`ViewportWidth` —
`w_vw(50)` = 50vw) and container units (`ContainerWidth` —
`w_cqw(50)` = 50cqw of the nearest `query_container` ancestor,
previous-frame measured border-box size, viewport fallback when
no container is active). Resolution happens inside the vendored
GPUI layout conversion against the owning window's logical
viewport (per-window when several windows are open) — no
per-frame re-measurement, no allocation. TOML: `width = "100vw"`,
`max_width = "90cqw"`, `padding = "2cqmin"`.

Circular sizes are safe: container sizes come from the previous
frame (the same deadband + oscillation-freeze model as container
queries), so a `cqw` child can never feedback-loop its own
container's measurement within a frame.

First-frame resolution: `ContainerMeasure` now layout-measures
its child, so a definite size imposed by the parent (flex
stretch/grow, grid track, parent min/max) is known before the
child lays out and descendant units resolve exactly on frame
one; px `width` + `height` styles, equal px `min == max`
clamps, and explicit `.known_size(w, h)` behave the same.
Only genuinely indefinite axes (auto/intrinsic sizing where
the container's size depends on the child being measured —
a true circular dependency) fall back to the previous frame's
measurement, then the viewport; the deadband +
oscillation-freeze model still prevents feedback loops, and
normal resizes are never frozen (measurements re-publish
whenever the laid-out size changes). `Inline` mixed-content layout
shapes each word/space token once per line computation with a
bounded 256-entry shaped-line cache (token + run style key),
so repeated separators/words are not re-shaped every frame.

## Direction (logical properties)

`Container::direction(Rtl)` / `Flex::direction(..)` /
`Grid::direction(..)` / `Box::direction(..)` scope a writing
direction over children built afterwards; logical properties
(`ms/me`, `padding_inline/block`, `border_inline_*`,
`radius_ss/se/es/ee`, `inset_inline_*`, `items_inline_start`…)
resolve against it when the child converts. Physical properties
win over logical ones on the same edge. Under RTL a flex `row`
mirrors to `row-reverse` (justify follows automatically);
grid placement lines stay physical. This is layout-level
direction only — full bidi text shaping is a later phase
(`.dev/docs/research/CSS_COVERAGE.md`).

## Fixed & sticky

See `POSITIONING.md`. Short forms: `Box::new().fixed().bottom(24.0)`,
`Box::new().sticky().top(0.0).z_index(10)`,
`Flex::child_fixed(..)` / `child_sticky(..)` /
`Grid::child_fixed(..)`.

## Grid alignment, RTL, and logical container units

- `Grid::justify_items(align)` (and `Style::justify_self` per
  item) — inline-axis item alignment, distinct from flex
  `justify_content`.
- `Grid::direction(Rtl)`: column tracks are reversed in the
  vendored conversion, so explicit placements, named areas,
  spans, and auto/dense placement all mirror through the same
  Taffy algorithm (no transform fakery; hit-testing and
  accessibility bounds follow the real layout). Structural
  source order is unchanged.
- Container units include `cqi`/`cqb` (inline/block; width/height
  in horizontal writing): `w_cqi(80)`, `h_cqb(40)`, TOML
  `"80cqi"`. First-frame resolution: a container with a definite
  px size in its style resolves exact sizes immediately; auto
  containers use the previous-frame measurement (viewport
  fallback only before the first measurement exists).

## Dense grid flow

`auto_flow(GridFlow::RowDense | ColumnDense)` uses Taffy's real
dense placement (later auto items backfill earlier holes left by
explicit placements); it is not a re-sort. Visual order may
therefore differ from source order, while focus/accessibility
order and component identity remain in source order — dense
placement never reorders the child list.

## Intrinsic sizing

`Intrinsic::new(child).w_min_content()…` measures the child once
per frame as a GPUI root under min/max-content available space
(text shaping reused, no offscreen rendering) and sizes the
wrapper to the result; `Box` with `Style::w_min_content()` /
`w_fit_content(limit)` gets the same treatment automatically.
Grid *tracks* additionally support min/max-content directly via
`GridTrackSize` (Taffy-native).
