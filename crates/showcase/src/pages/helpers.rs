//! Shared showcase page helpers: code snippets, notes, glyphs,
//! and layout rows/columns used across page categories.

use plainui::gpui::{
    Div, InteractiveElement, ParentElement, Stateful, StatefulInteractiveElement, Styled, div, px,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::Theme;
use plainui::tokens::{IconSize, LineHeight, Radius, TextSize, Weight};

pub(crate) fn copied(_: &mut plainui::gpui::Window, cx: &mut plainui::gpui::App) {
    let _ = notify_toast(
        cx,
        ToastData::success("Copied!")
            .dedup_key("docs-copy")
            .duration(Some(std::time::Duration::from_millis(1600))),
    );
}

/// TOML when the content opens a table (`[section]`), carries a bare
/// `schema =` assignment, or is a commented table header (`# [section]`).
fn snippet_language(code: &str) -> &'static str {
    let trimmed = code.trim_start();
    let header = trimmed.strip_prefix('#').map_or(trimmed, str::trim_start);
    let is_schema = trimmed
        .strip_prefix("schema")
        .is_some_and(|rest| rest.trim_start().starts_with('='));
    if header.starts_with('[') || is_schema {
        "toml"
    } else {
        "rust"
    }
}

#[track_caller]
pub(crate) fn snippet(theme: &Theme, code: &str) -> Stateful<Div> {
    snippet_inner(theme, code, copied, std::panic::Location::caller())
}

#[track_caller]
pub(crate) fn snippet_on_copy(
    theme: &Theme,
    code: &str,
    on_copy: impl Fn(&mut plainui::gpui::Window, &mut plainui::gpui::App) + 'static,
) -> Stateful<Div> {
    snippet_inner(theme, code, on_copy, std::panic::Location::caller())
}

fn snippet_inner(
    theme: &Theme,
    code: &str,
    on_copy: impl Fn(&mut plainui::gpui::Window, &mut plainui::gpui::App) + 'static,
    location: &'static std::panic::Location<'static>,
) -> Stateful<Div> {
    // Long single-line examples scroll horizontally inside the card
    // instead of overflowing it on narrow windows. The wrapper id is
    // derived from the call site so repeated snippets stay unique.
    // The CodeBlock itself is the card (dark chrome, border,
    // radius, header with language + Copy); this wrapper is only
    // the horizontal scroll container.
    div()
        .id(format!(
            "snippet-scroll-{}-{}",
            location.file(),
            location.line()
        ))
        .min_w_0()
        .w_full()
        .overflow_x_scroll()
        .child(
            CodeBlock::new(location, code)
                .language(snippet_language(code))
                .show_line_numbers(true)
                .on_copy(on_copy)
                .theme(theme.clone())
                .dark_chrome(),
        )
}

pub(crate) fn note(theme: &Theme, text: &str) -> Div {
    div()
        .typography_token(
            &theme.tokens,
            TextSize::Sm,
            Weight::Normal,
            LineHeight::Normal,
        )
        .text_theme(theme, SemanticColor::MutedForeground)
        .child(text.to_string())
}

pub(crate) fn glyph(theme: &Theme, text: &str, size: IconSize) -> Div {
    div()
        .flex()
        .items_center()
        .text_size(theme.tokens.icon_size(size))
        .text_theme(theme, SemanticColor::Foreground)
        .child(text.to_string())
}

pub(crate) fn row(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.tokens.spacing(3.0))
}

pub(crate) fn col(theme: &Theme) -> Div {
    div().flex().flex_col().gap(theme.tokens.spacing(3.0))
}

pub(crate) const ENTER_FRAMES: &[Keyframe] = &[
    Keyframe::new(0.0).opacity(0.0).translate_y(12.0),
    Keyframe::new(1.0).opacity(1.0).translate_y(0.0),
];

pub(crate) const STAGGER: StaggerConfig = StaggerConfig::new()
    .delay(90)
    .order(StaggerOrder::Forward)
    .animation(
        AnimationConfig::new()
            .duration(450)
            .keyframes(ENTER_FRAMES)
            .fill_forwards(),
    );

pub(crate) fn demo_box(theme: &Theme, label: &str) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(180.0))
        .min_h(px(64.0))
        .p(theme.tokens.spacing(3.0))
        .rounded_token(&theme.tokens, Radius::Md)
        .bg(theme.colors.get(SemanticColor::Primary))
        .text_color(theme.colors.get(SemanticColor::PrimaryForeground))
        .child(label.to_string())
}

pub(crate) fn caption(theme: &Theme, text: &str) -> Div {
    div()
        .typography_token(
            &theme.tokens,
            TextSize::Sm,
            Weight::SemiBold,
            LineHeight::Normal,
        )
        .text_theme(theme, SemanticColor::MutedForeground)
        .child(text.to_string())
}

/// Live status reading: same size as a caption, but in the foreground
/// colour so a measured value never reads like a footnote.
pub(crate) fn readout(theme: &Theme, text: &str) -> Div {
    div()
        .typography_token(
            &theme.tokens,
            TextSize::Sm,
            Weight::SemiBold,
            LineHeight::Normal,
        )
        .text_theme(theme, SemanticColor::Foreground)
        .child(text.to_string())
}

pub(crate) fn plain_box(theme: &Theme, label: &str) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(180.0))
        .min_h(px(64.0))
        .p(theme.tokens.spacing(3.0))
        .text_theme(theme, SemanticColor::Foreground)
        .child(label.to_string())
}
