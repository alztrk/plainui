//! Showcase components_display pages (grouped by category; see `pages/mod.rs`).

use super::helpers::{col, glyph, row};
use crate::app::Showcase;
use plainui::gpui::{Context, Div, ParentElement, Styled, div, px};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{IconSize, LineHeight, TextSize, Weight};

impl Showcase {
    pub(crate) fn textcontent_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak_link = Self::weak(cx);
        let weak_copy = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Rich text (styled spans in one paragraph)",
                    self.preview(
                        div().w(px(520.0)).child(
                            RichText::new()
                                .theme(theme.clone())
                                .span("Plain text with ")
                                .push(TextSpan::strong("strong"))
                                .span(", ")
                                .push(TextSpan::emphasis("emphasis"))
                                .span(", ")
                                .push(TextSpan::styled("code", SpanStyle::new().code()))
                                .span(", a ")
                                .span_styled(
                                    "colored link look",
                                    SpanStyle::new()
                                        .color(StyleColor::Semantic(SemanticColor::Primary))
                                        .underline(true),
                                )
                                .span(" and a strikethrough ")
                                .span_styled("gone", SpanStyle::new().strikethrough(true))
                                .span("."),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Rich text, RTL (explicit base direction, right-anchored start alignment)",
                    self.preview(
                        div().w(px(520.0)).child(
                            RichText::new()
                                .theme(theme.clone())
                                .direction(ParagraphDirection::Rtl)
                                .span("טקסט בעברית ")
                                .push(TextSpan::strong("חזק"))
                                .span(" and a Latin run 123."),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Text link (click or semantic Invoke)",
                    self.preview(
                        TextLink::new("demo-link", "Activate the demo link")
                            .theme(theme.clone())
                            .on_click(move |_window, app| {
                                let _ = weak_link.update(app, |this, cx| {
                                    this.last_event = "TextLink activated".to_string();
                                    cx.notify();
                                });
                            }),
                    ),
                ),
            )
            .child(
                self.section(
                    "Code block (line numbers, copy button)",
                    self.preview(
                        div().w(px(520.0)).child(
                            CodeBlock::new(
                                "demo-code",
                                "fn greet(name: &str) -> String {\n    format!(\"Hello, {name}!\")\n}",
                            )
                            .theme(theme.clone())
                            .language("rust")
                            .show_line_numbers(true)
                            .on_copy(move |_window, app| {
                                let _ = weak_copy.update(app, |this, cx| {
                                    this.last_event = "Code copied to clipboard".to_string();
                                    cx.notify();
                                });
                            }),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Callouts",
                    self.preview(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(3.0))
                            .child(
                                Callout::new(CalloutVariant::Info)
                                    .theme(theme.clone())
                                    .title("Did you know?")
                                    .child(div().child("RichText spans share one paragraph layout — wrapping is GPUI's text engine, not manual line breaks.".to_string())),
                            )
                            .child(
                                Callout::new(CalloutVariant::Success)
                                    .theme(theme.clone())
                                    .title("Saved")
                                    .child(div().child("Changes were written to the store.".to_string())),
                            )
                            .child(
                                Callout::new(CalloutVariant::Warning)
                                    .theme(theme.clone())
                                    .title("Check the range")
                                    .child(div().child("Values outside 0–100 are clamped by the range behaviour.".to_string())),
                            )
                            .child(
                                Callout::new(CalloutVariant::Destructive)
                                    .theme(theme.clone())
                                    .title("Delete failed")
                                    .child(div().child("The item is locked by another window.".to_string())),
                            ),
                    ),
                ),
            )
    }

    pub(crate) fn badge_page(&self) -> Div {
        let theme = &self.theme;
        let mut variants = Vec::new();
        for (label, variant) in [
            ("Solid", BadgeVariant::Solid),
            ("Secondary", BadgeVariant::Secondary),
            ("Soft", BadgeVariant::Soft),
            ("Outline", BadgeVariant::Outline),
            ("Destructive", BadgeVariant::Destructive),
            ("Success", BadgeVariant::Success),
            ("Warning", BadgeVariant::Warning),
            ("Info", BadgeVariant::Info),
        ] {
            variants.push(Badge::new(label).variant(variant));
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.section("Variants", self.preview(row(theme).children(variants))))
            .child(
                self.section(
                    "Dot, icon, and sizes",
                    self.preview(
                        row(theme)
                            .child(
                                Badge::new("Online")
                                    .variant(BadgeVariant::Success)
                                    .dot(true),
                            )
                            .child(Badge::new("★ Featured").variant(BadgeVariant::Soft))
                            .child(
                                Badge::new("Small")
                                    .size(BadgeSize::Sm)
                                    .variant(BadgeVariant::Outline),
                            ),
                    ),
                ),
            )
    }

    pub(crate) fn avatar_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Sizes",
                    self.preview(
                        row(theme)
                            .child(Avatar::new("AB").size(AvatarSize::Xs))
                            .child(Avatar::new("CD").size(AvatarSize::Sm))
                            .child(Avatar::new("EF").size(AvatarSize::Md))
                            .child(Avatar::new("GH").size(AvatarSize::Lg))
                            .child(Avatar::new("JK").size(AvatarSize::Xl)),
                    ),
                ),
            )
            .child(
                self.section(
                    "Deterministic colours",
                    self.preview(
                        row(theme)
                            .child(Avatar::new("AB"))
                            .child(Avatar::new("CD"))
                            .child(Avatar::new("EF"))
                            .child(Avatar::new("GH")),
                    ),
                ),
            )
            .child(self.section(
                "Custom content",
                self.preview(Avatar::new("").content(glyph(theme, "★", IconSize::Md))),
            ))
    }

    pub(crate) fn card_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Default card",
                    self.preview(
                        Card::new()
                            .title("Card title")
                            .description("Optional supporting text.")
                            .child(
                                div()
                                    .typography_token(
                                        &theme.tokens,
                                        TextSize::Base,
                                        Weight::Normal,
                                        LineHeight::Normal,
                                    )
                                    .text_theme(&theme, SemanticColor::Foreground)
                                    .child("Content slot"),
                            )
                            .footer(
                                Button::with_id("card-action", "Action")
                                    .size(ButtonSize::Sm)
                                    .on_click(Self::click_log(cx, "Card action")),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Elevated card",
                    self.preview(
                        Card::new().elevated(true).title("Elevated surface").child(
                            div()
                                .typography_token(
                                    &theme.tokens,
                                    TextSize::Base,
                                    Weight::Normal,
                                    LineHeight::Normal,
                                )
                                .text_theme(&theme, SemanticColor::Foreground)
                                .child("Content slot"),
                        ),
                    ),
                ),
            )
    }

    pub(crate) fn separator_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Horizontal",
                    self.preview(
                        col(theme)
                            .child(
                                div()
                                    .typography_token(
                                        &theme.tokens,
                                        TextSize::Base,
                                        Weight::Normal,
                                        LineHeight::Normal,
                                    )
                                    .text_theme(theme, SemanticColor::Foreground)
                                    .child("Above the divider."),
                            )
                            .child(Separator::new())
                            .child(
                                div()
                                    .typography_token(
                                        &theme.tokens,
                                        TextSize::Base,
                                        Weight::Normal,
                                        LineHeight::Normal,
                                    )
                                    .text_theme(theme, SemanticColor::Foreground)
                                    .child("Below the divider."),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Vertical",
                    self.preview(
                        row(theme)
                            .child(div().child("Left"))
                            .child(Separator::new().orientation(Orientation::Vertical))
                            .child(div().child("Right")),
                    ),
                ),
            )
    }

    pub(crate) fn progress_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak_dec = Self::weak(cx);
        let weak_inc = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Determinate",
                    self.preview(
                        col(&theme)
                            .child(
                                ProgressBar::percent("progress-demo", self.progress_percent)
                                    .show_label(true),
                            )
                            .child(
                                row(&theme)
                                    .child(
                                        Button::with_id("progress-dec", "−10")
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Soft)
                                            .on_click(move |_e, _w, app| {
                                                let _ = weak_dec.update(app, |this, cx| {
                                                    this.progress_percent = (this.progress_percent
                                                        - 10.0)
                                                        .clamp(0.0, 100.0);
                                                    cx.notify();
                                                });
                                            }),
                                    )
                                    .child(
                                        Button::with_id("progress-inc", "+10")
                                            .size(ButtonSize::Sm)
                                            .variant(ButtonVariant::Soft)
                                            .on_click(move |_e, _w, app| {
                                                let _ = weak_inc.update(app, |this, cx| {
                                                    this.progress_percent = (this.progress_percent
                                                        + 10.0)
                                                        .clamp(0.0, 100.0);
                                                    cx.notify();
                                                });
                                            }),
                                    ),
                            ),
                    ),
                ),
            )
            .child(self.section(
                "Indeterminate",
                self.preview(ProgressBar::indeterminate("progress-ind")),
            ))
    }

    pub(crate) fn spinner_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.section(
                "Default rotation",
                self.preview(
                    row(theme).child(Spinner::new("spinner-default")).child(
                        Spinner::new("spinner-lg").size(theme.tokens.icon_size(IconSize::Xl)),
                    ),
                ),
            ))
            .child(self.section(
                "Static (zero duration)",
                self.preview(Spinner::new("spinner-static").duration(std::time::Duration::ZERO)),
            ))
    }

    pub(crate) fn skeleton_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Block and circle",
                    self.preview(
                        row(theme)
                            .child(Skeleton::new("sk-block"))
                            .child(Skeleton::new("sk-circle").shape(SkeletonShape::Circle)),
                    ),
                ),
            )
            .child(self.section(
                "Text lines",
                self.preview(Skeleton::new("sk-text").shape(SkeletonShape::Text).lines(4)),
            ))
    }
}
