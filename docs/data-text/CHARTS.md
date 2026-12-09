# Charts & Visualization

Bar/line/area/pie charts (`plainui::charts`) painted on GPUI's
canvas with `paint_path`/`paint_quad`, plus the pure scale math
behind them for custom renderers. Runtime visuals are
owner-verified in the Showcase **Charts** page.

## Usage

```rust
Chart::new("downloads", ChartKind::Bars)
    .title("Weekly downloads")
    .categories(vec!["Mon".into(), "Tue".into(), "Wed".into()])
    .add_series("Stable", vec![42.0, 55.0, 48.0])
    .add_series("Beta", vec![18.0, 24.0, 31.0])
    .theme(theme)
```

- **Bars**: grouped per category, zero baseline included in the
  domain, 2px corner radii.
- **Lines / Area**: polylines with point markers; Area fills
  under the line at 30% alpha (in series order).
- **Pie**: first series values are slices (negatives/non-finite
  count as 0); legend lists category + value per slice.
- Axis tick labels (nice 1/2/5×10^k ticks via `nice_ticks`),
  category labels, zero baseline and an optional legend are
  ordinary divs around the canvas plot — the canvas itself is
  sized by `.height(..)` (default 220px) and flexes wide.
- Colors: explicit `ChartSeries::colored(..)` wins; otherwise
  the theme semantic cycle
  Primary/Accent/Success/Warning/Info/Destructive repeats.
- Empty/invalid data renders a muted "No data" panel (never a
  fake zero chart). Non-finite values are skipped per-point.

## Scale math (reuse)

```rust
let ticks = nice_ticks(0.0, 97.0, 5); // [0, 20, 40, 60, 80, 100]
let scale = LinearScale::new(0.0, 100.0, 220.0, 0.0); // inverted for y-axes
let y = scale.map(42.0);
```

## Accessibility & limits

Charts register as images with the title as name and a
generated description (`name: N points, min X, max Y` per
series). Pair with a DataGrid (recipes/tests) for full tabular
access to the underlying numbers — chart hover/tooltips and
keyboard series navigation are not built in v1 (documented
limitation, not faked).
