# Recipe: Shadow Editor

Offset/blur/spread/opacity sliders over a live card shadow,
composed from `ShadowConfig` on an effect-wrapped box.

```rust
use plainui::gpui::{div, prelude::*, px};
use plainui::prelude::*;

fn preview(offset_y: f32, blur: f32, spread: f32, opacity: f32) -> impl IntoElement {
    // ShadowConfig has no opacity field: bake it into the colour alpha.
    PlainBox::new()
        .style(plainui::style::Style::new().w(220.0).h(96.0).rounded(12.0))
        .effect(
            "shadow-preview",
            EffectConfig::new().shadow(ShadowConfig {
                level: None,
                color: Some(plainui::style::StyleColor::Custom(
                    plainui::gpui::Hsla { h: 0.0, s: 0.0, l: 0.0, a: opacity },
                )),
                offset_x: 0.0,
                offset_y,
                blur,
                spread,
            }),
        )
}
```

Shadow layers are budget-truncated at resolve
time (see `RENDERING.md`). Live reference: Showcase Recipes page.
