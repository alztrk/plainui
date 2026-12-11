//! Shared showcase page helpers: code snippets, notes, glyphs,
//! and layout rows/columns used across page categories.

use plainui::gpui::{Div, ParentElement, Styled, div, px};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::Theme;
use plainui::tokens::{LineHeight, Radius, TextSize, Weight};

pub(crate) fn snippet(theme: &Theme, code: &str) -> Div {
    div()
        .p(theme.tokens.spacing(3.0))
        .rounded_token(&theme.tokens, Radius::Md)
        .bg(theme.colors.get(SemanticColor::Muted))
        .font_family("Consolas")
        .text_size(px(12.0))
        .text_theme(theme, SemanticColor::Foreground)
        .plain_style(&Style::new().white_space(StyleWhiteSpace::PreWrap), theme)
        .child(code.to_string())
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

pub(crate) fn glyph(theme: &Theme, text: &str, size: plainui::tokens::IconSize) -> Div {
    let _ = theme;
    div()
        .text_size(px(match size {
            plainui::tokens::IconSize::Xs => 12.0,
            plainui::tokens::IconSize::Sm => 14.0,
            plainui::tokens::IconSize::Md => 16.0,
            plainui::tokens::IconSize::Lg => 20.0,
            plainui::tokens::IconSize::Xl => 24.0,
        }))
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
        .h(px(64.0))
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
            Weight::Normal,
            LineHeight::Normal,
        )
        .text_theme(theme, SemanticColor::MutedForeground)
        .child(text.to_string())
}

pub(crate) fn plain_box(theme: &Theme, label: &str) -> Div {
    div()
        .flex()
        .items_center()
        .justify_center()
        .w(px(180.0))
        .h(px(64.0))
        .p(theme.tokens.spacing(3.0))
        .text_color(plainui::gpui::hsla(0.0, 0.0, 1.0, 1.0))
        .child(label.to_string())
}
