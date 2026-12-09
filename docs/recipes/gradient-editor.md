# Recipe: Gradient Editor

Angle + midpoint sliders over a live advanced gradient. Built from
`PlainBox` + `EffectConfig::advanced_gradient` (public API only).

```rust
use plainui::gpui::{div, prelude::*};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::style::{Style, StyleColor};

fn preview(angle_deg: f32, mid: f32) -> impl IntoElement {
    PlainBox::new()
        .style(Style::new().w(420.0).h(80.0).rounded(8.0))
        .effect(
            "gradient-preview",
            EffectConfig::new().advanced_gradient(
                AdvancedGradientConfig::new(GradientShape::Linear { angle_deg })
                    .stop(StyleColor::Semantic(SemanticColor::Primary), 0.0)
                    .stop(StyleColor::Semantic(SemanticColor::Accent), mid.clamp(0.05, 0.95))
                    .stop(StyleColor::Semantic(SemanticColor::Info), 1.0),
            ),
        )
}
```

Pair with two uncontrolled `SliderHandle`s (angle 0–360°, midpoint
0.05–0.95) following the Color Picker pattern. Non-default
interpolation modes route to the CPU rasterizer per `GLASS.md`/
effects docs; the default OKLCH path is the GPU shader. Live
reference: Showcase Recipes page.
