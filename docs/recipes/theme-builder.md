# Recipe: Theme Builder

Accent hue + radius scale (+ density) derivations scoped over a
live component preview. The scoped subtree keeps the full semantic
tree; siblings outside stay on the app theme.

```rust
use plainui::gpui::{div, prelude::*, px};
use plainui::prelude::*;

fn preview(accent_hue: f32, radius_factor: f32, density: Density) -> impl IntoElement {
    let mut system = DesignSystem::preset(DesignSystemKind::PlainModern)
        .with_accent(plainui::gpui::Hsla { h: accent_hue, s: 0.7, l: 0.5, a: 1.0 })
        .with_density(density);
    {
        let tokens = &mut system.theme.tokens;
        tokens.radius_xs *= radius_factor;
        tokens.radius_sm *= radius_factor;
        tokens.radius_md *= radius_factor;
        tokens.radius_lg *= radius_factor;
        tokens.radius_xl *= radius_factor;
        tokens.radius_2xl *= radius_factor;
    }
    system.with_scoped(|| {
        div().flex().flex_row().flex_wrap().items_center().gap(px(8.0))
            .child(Button::new("Theme preview primary"))
            .child(Badge::new("Badge"))
            .child(div().child("Scoped theme preview".to_string()))
    })
}
```

Density is a `Density` token value (see `TOKENS.md`); expose it as
a segmented control in your app. Live reference: Showcase Recipes
page (density preview uses the scoped value directly).
