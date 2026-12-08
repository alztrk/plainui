//! PlainUI Showcase — a sade, docs-style native GPUI component gallery.
//!
//! Layout: fixed header (brand, version, theme switch), a scrollable
//! left navigation with live search (Foundation + Components), and a
//! wide scrolling preview area with one page per component/foundation
//! topic. Every preview is a real PlainUI component driven by the
//! current theme; helper views here are showcase-local scaffolding, not
//! library components. No HTML/CSS/JS, no WebView, no third-party UI
//! library.
// This is a binary crate; its internal page enum needs no rustdoc.

mod app;
mod custom_editor;
mod pages;

use plainui::gpui::{
    App, AppContext, Application, Bounds, TitlebarOptions, WindowBounds, WindowOptions, prelude::*,
    px, size,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::theme::Theme;

use app::Showcase;

fn main() {
    Application::new()
        .with_assets(plainui::icons::PlainUiAssets::new())
        .run(|cx: &mut App| {
            // Demo presets for the Motion/Effects pages (merged
            // over plainui.toml discovery; same names as the
            // example [animations.*]/[effects.*] tables).
            let demo_overrides = plainui::config::PlainUIConfig::default()
                .animation_preset(
                    "demo-enter",
                    AnimationConfig::new()
                        .duration(500)
                        .translate_y(-8.0)
                        .fill_forwards(),
                )
                .effect_preset(
                    "demo-glow",
                    EffectConfig::glow(StyleColor::Custom(
                        Theme::light().colors.get(SemanticColor::Primary),
                    )),
                );
            if let Err(error) = plainui::config::PlainUI::builder()
                .overrides(demo_overrides)
                .init()
            {
                eprintln!("PlainUI configuration: {error}");
            }
            plainui::components::bind_text_input_keys(cx);
            let bounds = Bounds::centered(None, size(px(1280.0), px(840.0)), cx);
            let result = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(TitlebarOptions {
                        title: Some("PlainUI Showcase".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                |_window, cx| cx.new(Showcase::new),
            );
            match result {
                Ok(_) => cx.activate(true),
                Err(error) => {
                    eprintln!("failed to open PlainUI Showcase window: {error}");
                    std::process::exit(1);
                }
            }
        });
}
