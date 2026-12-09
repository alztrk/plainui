# Recipe: Easing Editor

Four cubic-Bézier control sliders with the live curve drawn on a
canvas plus a text readout of the tuple.

```rust
use plainui::gpui::{div, prelude::*, px};
use plainui::prelude::*;

// Easing::cubic_bezier(x1, y1, x2, y2) from plainui::motion.
// Draw with CanvasView + CanvasPainter (see CANVAS.md): sample the
// easing at N points and stroke a polyline, plus control handles
// at (x1, y1) / (x2, y2) scaled into the canvas box.
let ease = plainui::motion::Easing::cubic_bezier(x1, y1, x2, y2);
let readout = format!("Easing::cubic_bezier({x1:.2}, {y1:.2}, {x2:.2}, {y2:.2})");
```

Sliders are uncontrolled `SliderHandle`s (x1/x2 clamped 0–1 by the
curve solver's input domain in your UI). The same `Easing` value
drives any `AnimationConfig::easing(...)` in your app. Live
reference: Showcase Recipes page.
