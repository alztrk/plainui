# Recipe: Radial Menu

A center trigger that fans icon actions out on a circle — the
composition behind pie/radial launchers, built from public API.
Satellite positions are plain trigonometry: satellite `i` of `n`
sits at `center + radius * (cos, sin)` for
`angle = -90° + i * 360° / n` (start at the top, clockwise).

Built from: `IconButton` (+ `Icon`/`IconKind`), `GlassMaterial::frosted()`
via the `glass(..)` extension (same treatment as the Floating Dock),
`PlainBox` + `EffectConfig::advanced_gradient` for the backdrop, and
absolute positioning (`Style` / GPUI `div().absolute().top(..).left(..)`).
Open state is one `bool` in your view; nothing here schedules frames.

```rust
use plainui::gpui::{div, prelude::*, px, FocusHandle};
use plainui::prelude::*;
use plainui::icons::{Icon, IconKind};

fn radial_menu(
    theme: &Theme,
    open: bool,
    focus: FocusHandle,
    on_toggle: impl Fn() + 'static,
    on_close: impl Fn() + 'static,
    on_pick: impl Fn(&'static str) + 'static,
) -> impl IntoElement {
    const CENTER: f32 = 140.0;
    const RADIUS: f32 = 84.0;
    const SATELLITE: f32 = 40.0;
    const TRIGGER: f32 = 48.0;
    let on_toggle = std::rc::Rc::new(on_toggle);
    let on_close = std::rc::Rc::new(on_close);
    let on_pick = std::rc::Rc::new(on_pick);

    let satellites = [
        ("radial-home", "radial-home-glass", IconKind::Home, "Home"),
        ("radial-search", "radial-search-glass", IconKind::Search, "Search"),
        ("radial-heart", "radial-heart-glass", IconKind::Heart, "Favorites"),
        ("radial-star", "radial-star-glass", IconKind::Star, "Starred"),
        ("radial-bell", "radial-bell-glass", IconKind::Bell, "Alerts"),
        ("radial-settings", "radial-settings-glass", IconKind::Settings, "Settings"),
    ];

    let mut stage = div().relative().w(px(CENTER * 2.0)).h(px(CENTER * 2.0));
    if open {
        let count = satellites.len() as f32;
        for (index, (id, glass_id, kind, label)) in satellites.into_iter().enumerate() {
            let angle = -std::f32::consts::FRAC_PI_2
                + index as f32 * std::f32::consts::TAU / count;
            let x = CENTER + RADIUS * angle.cos() - SATELLITE / 2.0;
            let y = CENTER + RADIUS * angle.sin() - SATELLITE / 2.0;
            let on_pick = on_pick.clone();
            stage = stage.child(
                div().absolute().top(px(y)).left(px(x))
                    .child(
                        IconButton::new(id, Icon::new(kind))
                            .label(label)
                            .accessible_label(label)
                            .on_click(move |_, _, _| on_pick(label)),
                    )
                    .into_any_element()
                    .glass(glass_id, GlassMaterial::frosted(), theme)
                    .into_any_element(),
            );
        }
    }
    let on_toggle = on_toggle.clone();
    let on_close = on_close.clone();
    stage.child(
        div().absolute()
            .top(px(CENTER - TRIGGER / 2.0)).left(px(CENTER - TRIGGER / 2.0))
            .child(
                IconButton::new(
                    "radial-trigger",
                    Icon::new(if open { IconKind::X } else { IconKind::Plus }),
                )
                .label(if open { "Close radial menu" } else { "Open radial menu" })
                .accessible_label(if open { "Close radial menu" } else { "Open radial menu" })
                .focus_handle(focus)
                .on_click(move |_, _, _| on_toggle())
                .on_key_down(move |event, _, _| {
                    if event.keystroke.key == "escape" { on_close() }
                }),
            )
            .into_any_element()
            .glass("radial-trigger-glass", GlassMaterial::frosted(), theme)
            .into_any_element(),
    )
}
```

Wire `on_toggle` to flip your `open: bool` (and re-render), `on_close`
to set it `false`, and `on_pick` to run the chosen action (usually also
closing). Place the stage in normal flow sized `2 * (radius + satellite/2)`
— the showcase uses a 280×280 stage over the dock's gradient backdrop.

## Accessibility

- Satellites are ordinary `IconButton`s: they stay in the normal Tab
  order while open (they are not rendered while closed, so they never
  trap focus invisibly), and Enter/Space activation goes through the
  standard button activation contract (mouse, keyboard, and semantic
  invoke all reach the same handler).
- Give every satellite `.label(..)`/`accessible_label(..)` — an
  icon-only button with no name is announced as an unnamed button.
- Escape closes via the trigger's key handler (the trigger owns a
  `FocusHandle`); when a satellite has focus, Tab back to the trigger
  or activate a satellite (which closes in the showcase wiring) to exit.

## Platform notes

- Icon kinds come from the enabled icon packs (`ICONS.md`); a missing
  pack makes the glyph unresolved, not the layout wrong — positions are
  computed, never font-dependent.
- The frosted glass uses the Effects engine: on Windows it renders
  through the native GPU path; on Linux/macOS the overlay/effects
  stack is metadata-only today (see `GPU_RENDERER.md`), so expect the
  same layout with a flatter surface until those bridges land. Check
  `PlatformInfo` capabilities before promising blur elsewhere.

Live reference: Showcase Recipes page ("Recipe: Radial Menu").
