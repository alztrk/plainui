// Exact float/hex-colour literals are the point of these wiring assertions.
#![allow(clippy::float_cmp, clippy::unreadable_literal)]
//! Phase 0 dependency-wiring tests.
//!
//! These tests do not cover any PlainUI component or styling behaviour
//! (none exists yet). They verify that the pinned GPUI version resolves,
//! compiles, links, and is reachable through the single `plainui`
//! dependency — the foundation every later phase builds on.

use plainui::gpui::{CursorStyle, px, rgb, size};

#[test]
fn gpui_value_constructors_are_usable_through_plainui() {
    assert_eq!(size(px(12.0), px(24.0)).width, px(12.0));
    assert_eq!(size(px(12.0), px(24.0)).height, px(24.0));
}

#[test]
fn gpui_color_alpha_defaults_to_opaque() {
    let red = rgb(0xff0000);
    assert_eq!(red.a, 1.0);
    assert_eq!(red.blend(rgb(0x00ff00)), rgb(0x00ff00));
}

#[test]
fn gpui_cursor_styles_include_the_planned_plainui_set() {
    // Phase 0 research finding (.dev/docs/research/GPUI_CAPABILITIES.md): GPUI 0.2.2
    // already provides every cursor kind PlainUI plans to expose.
    let planned = [
        CursorStyle::Arrow,
        CursorStyle::PointingHand,
        CursorStyle::IBeam,
        CursorStyle::OpenHand,
        CursorStyle::ClosedHand,
        CursorStyle::Crosshair,
        CursorStyle::OperationNotAllowed,
        CursorStyle::ResizeLeftRight,
        CursorStyle::ResizeUpDown,
    ];
    assert_eq!(CursorStyle::default(), CursorStyle::Arrow);
    assert!(planned.windows(2).all(|pair| pair[0] != pair[1]));
}
