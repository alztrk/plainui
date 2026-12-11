# Virtualization & Data Engine

Large lists and tables without paying per-row build costs
(`plainui::virtualization`, `plainui::components::datagrid`).
Runtime behaviour is owner-verified in the Showcase
**Virtualization & Data** page.

## Rendering: reuse GPUI's lazy lists

- **`VirtualList`** wraps `gpui::uniform_list` (fixed item
  height): only the visible range (+ GPUI's measurement row)
  is built per frame. The parent bounds the height;
  `item_height` must match the rows exactly because GPUI
  measures the first rendered item. Scroll programmatically
  with an external `UniformListScrollHandle` +
  `scroll_virtual_list_to(handle, ix, VirtualAlign::*)`.
- **`VariableVirtualList`** wraps `gpui::list` (variable
  heights): the caller owns the `ListState` in their view
  (`variable_list_state(count, alignment, overdraw_px)`),
  splices it when the count changes, and renders rows by
  index. GPUI's contract applies: off-screen items must not
  change height.

## Headless windowing math

For custom engines (canvas grids, paged reports) the same
range math is available without GPUI lists:

- `FixedWindow { item_len, count, overdraw }`:
  `visible_range(offset, viewport)`, `max_offset(viewport)`,
  `offset_for_index(ix, viewport, align)`.
- `VariableWindow`: measured-height cache with an estimate
  for unmeasured rows and lazily rebuilt prefix sums:
  `measure(ix, height)`, `set_count(n)`,
  `index_at_offset(offset)` (binary search),
  `offset_for_index(ix)`, `visible_range(..)`, `total_len()`.

Values are logical px `f32`; inputs are sanitized (non-finite
→ 0) and ranges clamp to the item count.

## DataGrid

```rust
DataGrid::new("people", columns, rows)
    .row_height(36.0)
    .scroll_handle(handle)
    .sort(Some(SortState { column: Some(0), direction: SortDirection::Ascending }))
    .selected(Some(2))
    .on_sort(|column, direction, _w, _cx| { /* sort_rows(..) + store */ })
    .on_select(|row, _w, _cx| { /* persist selection */ })
    .focus_handle(focus)
```

- Body rows render through `uniform_list` (fixed row height);
  headers are individual header cells (sortable headers report
  the next direction; the active column shows ↑/↓).
- Rows are string cells by default; `cell_renderer(text, row,
  col, window, cx)` replaces any cell. Missing cells render empty.
- Selection: mouse click, keyboard (↑/↓/Home/End with a focus
  handle, selection follows focus), or semantic `Select` per row.
- Keyboard sort cursor: with a focus handle and a sort sink
  (`on_sort`/`on_multi_sort`/uncontrolled handle), Left/Right
  move a sort cursor over the sortable columns in display
  order (wrapping) and Enter/Space sorts by the focused column
  with header-click semantics; the focused header shows an
  inset focus ring.
- Accessibility: `Grid` container, `GridRow` per row
  (selected state, `grid_row` index), `GridCell` per cell
  (`grid_row`/`grid_column`; header row is -1). UIA control
  types map Grid→50029, row/cell→50028 (DataItem); the vendored
  provider implements the full UIA Grid *pattern* —
  `IGridProvider` (row/column counts) and `IGridItemProvider`
  (row/column/span per cell).
- Horizontal overflow scrolls (`overflow_x_scroll` wrapper);
  column widths are fixed px summing to the content width.
- `sort_rows(rows, column, direction)` is the default stable
  lexicographic sorter for `Vec<Vec<String>>` models.
