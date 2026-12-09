# Recipe: Color Picker

HSL sliders driving a live swatch + hex readout. Editor state lives
in uncontrolled `SliderHandle`s owned by your view; sliders notify
on change and the view re-renders from the handles.

```rust
use plainui::gpui::{div, prelude::*, px};
use plainui::prelude::*;

struct Picker {
    hue: SliderHandle,   // SliderHandle::new(210.0)
    sat: SliderHandle,   // SliderHandle::new(0.7)
    light: SliderHandle, // SliderHandle::new(0.5)
}

impl Picker {
    fn slider_row(&self, id: &'static str, label: &'static str,
                  handle: SliderHandle, min: f32, max: f32) -> impl IntoElement {
        div().flex().flex_col()
            .child(div().flex().flex_row().justify_between()
                .child(div().child(label.to_string()))
                .child(div().child(format!("{:.2}", handle.get()))))
            .child(Slider::uncontrolled(id, min, max, handle)
                .on_change(|_value, _window, _cx| { /* notify your view */ }))
    }

    fn view(&self) -> impl IntoElement {
        let picked = plainui::gpui::Hsla {
            h: self.hue.get(), s: self.sat.get(), l: self.light.get(), a: 1.0,
        };
        let rgba: plainui::gpui::Rgba = picked.into();
        let hex = format!("#{:02X}{:02X}{:02X}",
            (rgba.r * 255.0) as u8, (rgba.g * 255.0) as u8, (rgba.b * 255.0) as u8);
        div().flex().flex_col()
            .child(div().w(px(220.0)).h(px(64.0)).rounded(px(8.0)).bg(picked))
            .child(div().child(hex))
            .child(self.slider_row("hue", "Hue", self.hue.clone(), 0.0, 360.0))
            .child(self.slider_row("sat", "Saturation", self.sat.clone(), 0.0, 1.0))
            .child(self.slider_row("light", "Lightness", self.light.clone(), 0.0, 1.0))
    }
}
```

Accessibility: always pair the swatch with a text readout (hex), so
the value is never color-only. Wire `.focus_handle(..)` per slider
for keyboard operation. Live reference: Showcase Recipes page.
