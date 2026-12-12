//! Headless component check: renders every showcase page in a
//! GPUI test (headless) window, drives a generic interaction sweep
//! (mouse moves/clicks, right-clicks, keystrokes, typing, resize),
//! runs targeted state probes on the main action components, and
//! reports per-page PASS/FAIL with panic messages. Enabled by
//! building with `--features headless-check` and setting
//! `PLAINUI_HEADLESS_CHECK=1` (optionally `PLAINUI_HEADLESS_ONLY=<Page>`
//! to run a single page); exit code is non-zero on any failure.

use plainui::gpui::{
    Keystroke, Modifiers, MouseButton, TestAppContext, VisualTestContext, point, px,
};

use crate::app::{Page, Showcase};
use std::panic::{AssertUnwindSafe, catch_unwind};

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(text) = payload.downcast_ref::<&str>() {
        (*text).to_string()
    } else if let Some(text) = payload.downcast_ref::<String>() {
        text.clone()
    } else {
        "<non-string panic payload>".to_string()
    }
}

/// Observable showcase state used by the targeted probes.
#[derive(Clone)]
#[allow(clippy::struct_excessive_bools)] // independent probe state flags
struct Snapshot {
    clicks: u32,
    agree: bool,
    switch: bool,
    tabs: usize,
    slider: f32,
    select_open: bool,
    dialog_open: bool,
    search: String,
    name_input: String,
}

fn snapshot(showcase: &plainui::gpui::Entity<Showcase>, cx: &mut VisualTestContext) -> Snapshot {
    showcase.update(cx, |this, cx| Snapshot {
        clicks: this.clicks,
        agree: this.agree.checked,
        switch: this.switch_handle.get(),
        tabs: this.tabs_selected,
        slider: this.slider_value,
        select_open: this.select_open,
        dialog_open: this.dialog_open,
        search: this.search_input.read(cx).value().to_string(),
        name_input: this.name_input.read(cx).value().to_string(),
    })
}

fn probe_changed(page: Page, base: &Snapshot, now: &Snapshot) -> bool {
    match page {
        Page::Button => now.clicks > base.clicks,
        Page::Checkbox => now.agree != base.agree,
        Page::Switch => now.switch != base.switch,
        Page::Tabs => now.tabs != base.tabs,
        Page::Slider => (now.slider - base.slider).abs() > 0.5,
        Page::Select => now.select_open,
        Page::Overlays => now.dialog_open,
        Page::Input => now.search != base.search || now.name_input != base.name_input,
        _ => false,
    }
}

/// Dense click scan (with scroll steps) until the page's probed
/// state changes. Returns `None` for pages without a probe.
fn run_probe(
    showcase: &plainui::gpui::Entity<Showcase>,
    cx: &mut VisualTestContext,
    page: Page,
    width: f32,
    height: f32,
) -> Option<bool> {
    if !matches!(
        page,
        Page::Button
            | Page::Checkbox
            | Page::Switch
            | Page::Tabs
            | Page::Slider
            | Page::Select
            | Page::Overlays
            | Page::Input
    ) {
        return None;
    }
    let base = snapshot(showcase, cx);
    // Pages whose controls are small or deep in the scroll
    // surface get a finer scan with more scroll steps.
    let fine = matches!(page, Page::Overlays | Page::Input);
    let step = if fine { 18.0_f32 } else { 36.0 };
    #[allow(clippy::cast_precision_loss)] // scroll offsets are 0..=2400 by 300, exact in f32
    let scroll_steps: Vec<f32> = if fine {
        (0..=2400).step_by(300).map(|v| v as f32).collect()
    } else {
        vec![0.0, 600.0, 1200.0]
    };
    let mut found = false;
    'scroll: for scroll_y in scroll_steps {
        showcase.update(cx, |this, cx| {
            this.content_scroll
                .set_offset(point(px(0.0), px(-scroll_y)));
            cx.notify();
        });
        cx.run_until_parked();
        // Close anything the generic sweep left open (an open
        // overlay eats the next outside click to dismiss itself).
        if page == Page::Overlays
            && let Some(handle) = cx.windows().into_iter().next()
            && let Ok(escape) = Keystroke::parse("escape")
        {
            for _ in 0..3 {
                cx.dispatch_keystroke(handle, escape.clone());
                cx.run_until_parked();
            }
        }
        let mut y = 110.0_f32;
        while y < height && !found {
            let mut x = 285.0_f32;
            while x < width {
                // Check after every click: a repeat click at the
                // same point can undo the first (e.g. outside-click
                // dismissing a dialog the first click just opened).
                for _ in 0..2 {
                    cx.simulate_click(point(px(x), px(y)), Modifiers::default());
                    cx.run_until_parked();
                    if probe_changed(page, &base, &snapshot(showcase, cx)) {
                        found = true;
                        break 'scroll;
                    }
                    if page != Page::Overlays {
                        break;
                    }
                }
                x += step;
            }
            y += step;
            if page == Page::Overlays && !found {
                // Let any exit transition triggered by this row's
                // clicks actually expire (real-clock deadlines):
                // while an overlay is closing it still owns
                // outside-click dismissal and eats clicks.
                std::thread::sleep(std::time::Duration::from_millis(160));
            }
        }
    }
    if page == Page::Input && !found {
        // Sidebar search field is always visible: scan its
        // region, typing after each click, until text lands.
        showcase.update(cx, |this, cx| {
            this.content_scroll.set_offset(point(px(0.0), px(0.0)));
            cx.notify();
        });
        cx.run_until_parked();
        let mut y = 80.0_f32;
        'sidebar: while y < height * 0.6 && !found {
            let mut x = 16.0_f32;
            while x < 280.0 {
                cx.simulate_click(point(px(x), px(y)), Modifiers::default());
                cx.run_until_parked();
                cx.simulate_input("z");
                cx.run_until_parked();
                if probe_changed(page, &base, &snapshot(showcase, cx)) {
                    found = true;
                    break 'sidebar;
                }
                x += 24.0;
            }
            y += 24.0;
        }
    }
    Some(found)
}

/// One page pass: switch to the page, force draws, sweep
/// interactions, then run the targeted probe when the page has
/// one. Returns the probe result (`None` = no probe). Any panic
/// is caught by the caller.
fn exercise_page(
    showcase: &plainui::gpui::Entity<Showcase>,
    cx: &mut VisualTestContext,
    page: Page,
) -> Option<bool> {
    showcase.update(cx, |this, cx| {
        this.page = page;
        // Deterministic starting state per page: no leftover
        // scroll position or search text from the previous page.
        this.content_scroll.set_offset(point(px(0.0), px(0.0)));
        this.search_input
            .update(cx, |state, _cx| state.set_value(""));
        cx.notify();
    });
    cx.run_until_parked();

    let viewport = cx.update(|window, _cx| window.viewport_size());
    let width = f32::from(viewport.width).max(320.0);
    let height = f32::from(viewport.height).max(240.0);

    // Hover sweep (tooltips, hover cards, hover styles, menus).
    for fx in [0.15_f32, 0.35, 0.55, 0.75, 0.92] {
        for fy in [0.12_f32, 0.3, 0.5, 0.7, 0.88] {
            cx.simulate_mouse_move(
                point(px(width * fx), px(height * fy)),
                None,
                Modifiers::default(),
            );
            cx.run_until_parked();
        }
    }

    // Click sweep over likely control locations.
    for fx in [0.2_f32, 0.4, 0.6, 0.8] {
        cx.simulate_click(
            point(px(width * fx), px(height * 0.35)),
            Modifiers::default(),
        );
        cx.run_until_parked();
        cx.simulate_click(
            point(px(width * fx), px(height * 0.6)),
            Modifiers::default(),
        );
        cx.run_until_parked();
    }

    // Right-click (context menus) once near the middle.
    let mid = point(px(width * 0.5), px(height * 0.45));
    cx.simulate_mouse_down(mid, MouseButton::Right, Modifiers::default());
    cx.simulate_mouse_up(mid, MouseButton::Right, Modifiers::default());
    cx.run_until_parked();
    cx.simulate_click(mid, Modifiers::default());
    cx.run_until_parked();

    // Keyboard sweep: tab through, activate, navigate, escape.
    let handle = cx.windows().into_iter().next()?;
    for key in [
        "tab", "tab", "tab", "enter", "space", "down", "right", "up", "left", "home", "end",
        "pagedown", "pageup", "escape",
    ] {
        if let Ok(keystroke) = Keystroke::parse(key) {
            cx.dispatch_keystroke(handle, keystroke);
        }
        cx.run_until_parked();
    }
    // Typing into whatever input holds focus (search boxes, inputs).
    cx.simulate_input("hi");
    cx.run_until_parked();
    cx.simulate_keystrokes("backspace backspace");
    cx.run_until_parked();

    // Targeted probe: click-scan until observable state changes.
    let probe = run_probe(showcase, cx, page, width, height);

    // Resize round-trip (responsive/container paths).
    cx.simulate_resize(plainui::gpui::size(px(640.0), px(420.0)));
    cx.run_until_parked();
    cx.simulate_resize(viewport);
    cx.run_until_parked();
    probe
}

/// Run the full check. Returns the process exit code.
pub fn run() -> i32 {
    // Keep stderr clean: failures are reported by the harness.
    std::panic::set_hook(Box::new(|_| {}));
    let mut cx = TestAppContext::single();
    // Same demo configuration as the GUI entry point.
    // Boxed: see main.rs (390 KiB config on the stack overflows).
    let demo_overrides = Box::new(
        plainui::config::PlainUIConfig::default()
            .animation_preset(
                "demo-enter",
                plainui::motion::AnimationConfig::new()
                    .duration(500)
                    .translate_y(-8.0)
                    .fill_forwards(),
            )
            .effect_preset(
                "demo-glow",
                plainui::effects::EffectConfig::glow(plainui::style::StyleColor::Custom(
                    plainui::theme::Theme::light()
                        .colors
                        .get(plainui::semantic::SemanticColor::Primary),
                )),
            ),
    );
    cx.update(|app| {
        if let Err(error) = plainui::config::PlainUI::builder()
            .overrides_boxed(demo_overrides)
            .init()
        {
            eprintln!("config init: {error}");
        }
        plainui::components::bind_text_input_keys(app);
    });
    let (showcase, cx) = cx.add_window_view(|_window, cx| Showcase::new(cx));

    let only = std::env::var("PLAINUI_HEADLESS_ONLY").ok();
    let pages: Vec<Page> = Page::GUIDE
        .iter()
        .chain(Page::FOUNDATION.iter())
        .chain(Page::COMPONENTS.iter())
        // The old `Page::OVERLAYS` group was replaced by
        // `Page::OVERLAY_COMPONENTS` (which also covers Tooltip,
        // already in COMPONENTS); exercise the same two pages.
        .chain([Page::Accessibility, Page::Overlays].iter())
        .copied()
        .filter(|page| {
            only.as_deref()
                .is_none_or(|name| format!("{page:?}") == name)
        })
        .collect();

    let mut failures: Vec<String> = Vec::new();
    for page in &pages {
        let label = format!("{page:?}");
        let result = catch_unwind(AssertUnwindSafe(|| exercise_page(&showcase, cx, *page)));
        match result {
            Ok(Some(false)) => {
                println!("[FAIL] {label}: probe — observable state never changed");
                failures.push(format!("{label}: probe failed (no state change detected)"));
            }
            Ok(_) => println!("[PASS] {label}"),
            Err(payload) => {
                let message = panic_message(payload.as_ref());
                // Keep only the first line for the report.
                let first = message.lines().next().unwrap_or("").to_string();
                println!("[FAIL] {label}: {first}");
                failures.push(format!("{label}: {message}"));
            }
        }
    }

    println!(
        "headless-check: {} passed, {} failed, {} total",
        pages.len() - failures.len(),
        failures.len(),
        pages.len()
    );
    if failures.is_empty() {
        0
    } else {
        println!("--- failure details ---");
        for failure in &failures {
            println!("{failure}");
        }
        1
    }
}
