# Recipe: Glass Material Editor

Live optical preview: a glass panel over a gradient backdrop,
driven by blur/refraction/thickness/chromatic/Fresnel sliders.

```rust
use plainui::gpui::{div, prelude::*, px};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::style::{Style, StyleColor};

fn preview(theme: &Theme, blur: f32, refraction: f32, thickness: f32,
           chromatic: f32, fresnel: f32) -> impl IntoElement {
    div().relative().w(px(420.0)).h(px(120.0))
        .child(
            PlainBox::new()
                .style(Style::new().w(420.0).h(120.0).rounded(10.0))
                .effect(
                    "glass-bg",
                    EffectConfig::new().advanced_gradient(
                        AdvancedGradientConfig::linear(
                            35.0,
                            StyleColor::Semantic(SemanticColor::Primary),
                            StyleColor::Semantic(SemanticColor::Accent),
                        ),
                    ),
                ),
        )
        .child(
            div().absolute().inset_0().flex().items_center().justify_center()
                .child(
                    div().px(px(16.0)).py(px(10.0))
                        .child("Glass panel".to_string())
                        .glass(
                            "glass-panel",
                            GlassMaterial::frosted()
                                .blur(blur)
                                .refraction(refraction)
                                .thickness(thickness)
                                .chromatic(chromatic)
                                .fresnel(fresnel),
                            theme,
                        )
                        .into_any_element(),
                ),
        )
}
```

Real optics need DirectX custom shaders; elsewhere the fx blur/tint
composition renders (capability-reported, never faked). See
`GLASS.md`. Live reference: Showcase Recipes page.
