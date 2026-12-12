#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Native PlainUI docs, component directory and interactive examples.
mod app;
mod custom_editor;
mod docs;
mod docs_catalog;
#[cfg(feature = "headless-check")]
mod headless_check;
mod pages;

use plainui::gpui::{
    App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, px, size,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::theme::Theme;

use app::Showcase;

/// Write panic reports to `plainui-showcase-panic.log` next to the
/// executable (falling back to the working directory). The showcase
/// is a GUI binary: when launched from Explorer there is no console
/// to copy stderr from, and a panic aborts the process before any
/// manual capture is possible. The hook never panics itself.
fn install_panic_log() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location().map_or_else(
            || "<unknown>".to_string(),
            |loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()),
        );
        let payload = if let Some(text) = info.payload().downcast_ref::<&str>() {
            (*text).to_string()
        } else if let Some(text) = info.payload().downcast_ref::<String>() {
            text.clone()
        } else {
            "<non-string payload>".to_string()
        };
        let backtrace = std::backtrace::Backtrace::force_capture();
        let report = format!("=== panic at {location} ===\n{payload}\n\n{backtrace}\n\n");
        let exe_dir = std::env::current_exe()
            .ok()
            .and_then(|path| path.parent().map(std::path::Path::to_path_buf));
        let mut candidates = Vec::new();
        if let Some(dir) = exe_dir {
            candidates.push(dir.join("plainui-showcase-panic.log"));
        }
        candidates.push(std::path::PathBuf::from("plainui-showcase-panic.log"));
        for path in candidates {
            use std::io::Write as _;
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
            {
                let _ = file.write_all(report.as_bytes());
                break;
            }
        }
        previous(info);
    }));
}

fn main() {
    install_panic_log();
    #[cfg(feature = "headless-check")]
    if std::env::var_os("PLAINUI_HEADLESS_CHECK").is_some() {
        std::process::exit(headless_check::run());
    }
    gpui_platform::application()
        .with_assets(plainui::icons::PlainUiAssets::new())
        .run(|cx: &mut App| {
            cx.set_app_identity("com.alztrk.plainui", "PlainUI Showcase");
            // Demo presets for the Motion/Effects pages (merged
            // over plainui.toml discovery; same names as the
            // example [animations.*]/[effects.*] tables).
            // Boxed: PlainUIConfig is ~390 KiB; constructing and
            // moving it through the builder chain on the stack
            // overflowed the default main-thread stack.
            let demo_overrides = Box::new(
                plainui::config::PlainUIConfig::default()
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
                    ),
            );
            if let Err(error) = plainui::config::PlainUI::builder()
                .overrides_boxed(demo_overrides)
                .init()
            {
                eprintln!("PlainUI configuration: {error}");
            }
            plainui::components::bind_text_input_keys(cx);
            let bounds = Bounds::centered(None, size(px(1280.0), px(840.0)), cx);
            // 0.3.0: window opening is asynchronous (a task).
            // Resolve it on the foreground executor to keep the
            // activate-on-success / exit-on-failure behaviour.
            let opening = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    // Custom titlebar: the docs header IS the titlebar
                    // (single chrome row). Windows draws caption
                    // buttons from window_control_area hitboxes in the
                    // header; macOS draws traffic lights at this
                    // position; Linux keeps native decorations.
                    titlebar: Some(TitlebarOptions {
                        // Not drawn (transparent titlebar) but used as
                        // the taskbar/Alt-Tab window name.
                        title: Some("PlainUI Showcase".into()),
                        appears_transparent: true,
                        traffic_light_position: Some(point(px(18.0), px(26.0))),
                    }),
                    window_min_size: Some(size(px(480.0), px(420.0))),
                    ..Default::default()
                },
                |_window, cx| cx.new(Showcase::new),
            );
            std::mem::drop(cx.spawn(async move |cx| match opening.await {
                Ok(_) => {
                    cx.update(|cx| cx.activate(true));
                }
                Err(error) => {
                    eprintln!("failed to open PlainUI Showcase window: {error}");
                    std::process::exit(1);
                }
            }));
        });
}
