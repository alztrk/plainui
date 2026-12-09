# Recipe: Floating Dock

A glass pill with icon buttons floating over a gradient backdrop —
the composition behind macOS-style docks, built from public API.

```rust
use plainui::gpui::{div, prelude::*, px};
use plainui::prelude::*;
use plainui::icons::{Icon, IconKind};

fn dock(theme: &Theme, on_pick: impl Fn(&'static str) + 'static) -> impl IntoElement {
    let on_pick = std::rc::Rc::new(on_pick);
    let button = |id: &'static str, kind: IconKind, label: &'static str| {
        let on_pick = on_pick.clone();
        IconButton::new(id, Icon::new(kind)).on_click(move |_, _, _| on_pick(label))
    };
    div().flex().flex_row().gap(px(8.0))
        .px(px(12.0)).py(px(8.0))
        .rounded(px(18.0))
        .glass("dock", GlassMaterial::frosted().blur(18.0), theme)
        .child(button("dock-home", IconKind::Home, "Home"))
        .child(button("dock-search", IconKind::Search, "Search"))
        .child(button("dock-settings", IconKind::Settings, "Settings"))
        .into_any_element()
}
```

Place the pill in an absolutely-positioned bottom-center container
over your content (the gallery floats it over a gradient). Icon
kinds come from the enabled icon packs (`ICONS.md`); hover/focus
behavior is the standard `IconButton` behavior. Live reference:
Showcase Recipes page.
