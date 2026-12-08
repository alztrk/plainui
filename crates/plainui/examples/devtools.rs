//! DevTools example: prints the diagnostics snapshot at
//! startup and shows a live diagnostics panel.
//!
//! Run with: cargo run --example devtools -p plainui

use plainui::devtools::{DiagnosticsPanel, measure};
use plainui::gpui::{
    App, Application, Bounds, Context, IntoElement, ParentElement, Render, SharedString, Styled,
    Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use plainui::prelude::*;

struct DevToolsView {
    theme: Theme,
}

impl Render for DevToolsView {
    fn render(&mut self, window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let lines = plainui::devtools::diagnostics_lines(window);
        for line in &lines {
            println!("{line}");
        }
        div()
            .flex()
            .flex_col()
            .gap(px(12.0))
            .p(px(16.0))
            .size_full()
            .bg(self.theme.colors.get(SemanticColor::Background))
            .child(div().child("PlainUI DevTools"))
            .child(
                DiagnosticsPanel::new()
                    .theme(self.theme.clone())
                    .window_id(window.window_handle().window_id()),
            )
            .child(div().child(format!(
                "{} components in metadata",
                plainui::metadata::metadata_count()
            )))
    }
}

fn main() {
    let measured: u64 = measure("example.setup", || 21 * 2);
    println!("measured example.setup = {measured} (see DevTools page for samples)");
    Application::new()
        .with_assets(PlainUiAssets::new())
        .run(|cx: &mut App| {
            let _ = PlainUI::init(cx);
            let bounds = Bounds::centered(None, size(px(640.0), px(480.0)), cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    titlebar: Some(plainui::gpui::TitlebarOptions {
                        title: Some(SharedString::from("PlainUI DevTools")),
                        appears_transparent: false,
                        traffic_light_position: None,
                    }),
                    ..Default::default()
                },
                |_window, cx| {
                    cx.new(|_cx| DevToolsView {
                        theme: Theme::default(),
                    })
                },
            )
            .expect("devtools example window");
            cx.activate(true);
        });
}
