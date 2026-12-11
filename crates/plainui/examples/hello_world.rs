// Mirrors GPUI's own hello_world example idiom (window-open unwrap, hex colours).
#![allow(clippy::unwrap_used, clippy::unreadable_literal)]
//! Smoke example: proves that GPUI is reachable, compiles, links,
//! and runs through the single `plainui` dependency
//! (`plainui::gpui` re-export).
//!
//! This is a plain GPUI "Hello, World!" (adapted from GPUI 0.2.2's own
//! `hello_world` example). It deliberately uses raw GPUI instead of a
//! PlainUI component; the component set lives in `plainui::components`
//! (see `COMPONENTS.md`).

use plainui::gpui::{
    App, Bounds, Context, SharedString, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    rgb, size,
};

struct HelloWorld {
    text: SharedString,
}

impl Render for HelloWorld {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .bg(rgb(0x505050))
            .size(px(500.0))
            .justify_center()
            .items_center()
            .shadow_lg()
            .border_1()
            .border_color(rgb(0x0000ff))
            .text_xl()
            .text_color(rgb(0xffffff))
            .child(format!("Hello, {}!", &self.text))
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| {
                cx.new(|_| HelloWorld {
                    text: "World".into(),
                })
            },
        )
        .detach_and_log_err(cx);
        cx.activate(true);
    });
}
