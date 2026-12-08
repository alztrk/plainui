# Native Canvas & Vector Graphics

A paint-callback canvas with a small vector vocabulary
(`plainui::canvas`) on GPUI's native canvas/path APIs.
Runtime visuals are owner-verified in the Showcase
**Canvas & Vector** page.

## CanvasView

```rust
CanvasView::new()
    .theme(theme)
    .height(180.0)
    .paint(|painter, bounds, _cx| {
        let center = Vec2::new(f32::from(bounds.size.width) * 0.5, f32::from(bounds.size.height) * 0.5);
        painter.fill_circle(center, 42.0, color);
        painter.stroke_path(&wave, 3.0, accent);
    })
```

- The closure runs in GPUI's paint phase with the real canvas
  bounds; geometry derives from `bounds` (responsive by
  construction).
- `CanvasPainter` works in local coordinates (origin at the
  canvas corner): `fill_rect`, `fill_rounded_rect`,
  `fill_circle`, `stroke_circle`, `arc_stroke`, `line`,
  `polyline`, `polygon`, `dot`, `fill_path`, `stroke_path`.
  `painter.window()` is the raw-window escape hatch.
- The canvas paints only (no hitboxes): overlay interactive
  divs for hit-testing, the standard GPUI composition.
  Complex custom elements remain available via the
  `plainui::gpui` re-export.

## VectorPath

Builder in local coordinates:
`move_to` / `line_to` / `quad_to(control, end)` /
`cubic_to(c1, c2, end)` / `arc_to(radii, rotation°, large-arc,
sweep, end)` / `close()`, plus `rect(..)`, `polyline(..)` and
`circle(center, radius, segments)` constructors. Paths are
plain data (`commands()`) — compute once, stroke/fill many
times at any size.

## Related

- `Chart` (CHARTS.md) is the batteries-included sibling built
  on the same canvas/path primitives.
- Effects' gradients/masks/shaders (EFFECTS.md, SHADERS.md)
  compose with canvas content through the fx capture path.
