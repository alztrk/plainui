//! Showcase components_display pages (grouped by category; see `pages/mod.rs`).

use super::helpers::{col, glyph, row, snippet_on_copy};
use crate::app::Showcase;
use plainui::gpui::{Context, Div, ParentElement, Styled, div, px};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{Density, IconSize, LineHeight, TextSize, Weight};

impl Showcase {
    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn textcontent_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak_link = Self::weak(cx);
        let weak_copy = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Rich text (styled spans in one paragraph)",
                    self.preview(
                        div().w_full().max_w(px(520.0)).child(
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
                        div().w_full().max_w(px(520.0)).child(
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
            .child(self.section(
                "Code block (line numbers, copy button)",
                self.preview(div().w_full().max_w(px(520.0)).child(snippet_on_copy(
                    &theme,
                    "fn greet(name: &str) -> String {\n    format!(\"Hello, {name}!\")\n}",
                    move |window, app| {
                        super::helpers::copied(window, app);
                        let _ = weak_copy.update(app, |this, cx| {
                            this.last_event = "Code copied to clipboard".to_string();
                            cx.notify();
                        });
                    },
                ))),
            ))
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
                                    .child(
                                        div()
                                            .child("Styled spans share one paragraph.".to_string()),
                                    ),
                            )
                            .child(
                                Callout::new(CalloutVariant::Success)
                                    .theme(theme.clone())
                                    .title("Saved")
                                    .child(div().child("Operation completed.".to_string())),
                            )
                            .child(
                                Callout::new(CalloutVariant::Warning)
                                    .theme(theme.clone())
                                    .title("Check the range")
                                    .child(div().child("Review this value.".to_string())),
                            )
                            .child(
                                Callout::new(CalloutVariant::Destructive)
                                    .theme(theme.clone())
                                    .title("Delete failed")
                                    .child(div().child("Operation failed.".to_string())),
                            ),
                    ),
                ),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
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
            .child(
                self.section(
                    "Rating",
                    self.preview(
                        col(theme).child(
                            Rating::uncontrolled("rating-main", self.rating_handle.clone())
                                .show_value(true),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Alerts and banners",
                    self.preview(
                        col(theme)
                            .child(
                                Alert::new(AlertVariant::Info)
                                    .title("Heads up")
                                    .description("A new version is available."),
                            )
                            .child(
                                Alert::new(AlertVariant::Success)
                                    .title("Saved")
                                    .description("Your changes are live."),
                            )
                            .child(
                                Banner::new(AlertVariant::Warning)
                                    .title("Maintenance window")
                                    .description("The service is read-only tonight."),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Chips and keyboard hints",
                    self.preview(
                        row(theme)
                            .child(Chip::new("Design"))
                            .child(Chip::new("Docs").icon(Label::new("★")))
                            .child(Kbd::new("Ctrl"))
                            .child(Kbd::new("K")),
                    ),
                ),
            )
            .child(
                self.section(
                    "Empty state",
                    self.preview(
                        EmptyState::new()
                            .title("No items yet")
                            .description("Create your first item to get started."),
                    ),
                ),
            )
            .child(
                self.section(
                    "Timeline",
                    self.preview(
                        Timeline::new()
                            .event(TimelineEvent::new("Order placed"))
                            .event(TimelineEvent::new("Shipped"))
                            .event(TimelineEvent::new("Delivered")),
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
                            .child(Avatar::new("UX").size(AvatarSize::Xs))
                            .child(Avatar::new("AM").size(AvatarSize::Sm))
                            .child(Avatar::new("KW").size(AvatarSize::Md))
                            .child(Avatar::new("HD").size(AvatarSize::Lg))
                            .child(Avatar::new("PD").size(AvatarSize::Xl)),
                    ),
                ),
            )
            .child(
                self.section(
                    "Group and overflow",
                    self.preview(
                        row(theme)
                            .child(
                                AvatarGroup::new()
                                    .avatar(Avatar::new("UX"))
                                    .avatar(Avatar::new("AM"))
                                    .avatar(Avatar::new("KW")),
                            )
                            .child(
                                AvatarGroup::new()
                                    .max_visible(3)
                                    .avatar(Avatar::new("UX"))
                                    .avatar(Avatar::new("AM"))
                                    .avatar(Avatar::new("KW"))
                                    .avatar(Avatar::new("HD"))
                                    .avatar(Avatar::new("PD")),
                            ),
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
            .child(
                self.section(
                    "Default card",
                    // No preview() wrapper: the Card under demo is
                    // itself the frame (avoids a card-in-card double border).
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
            )
            .child(
                self.section(
                    "Elevated card",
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
            )
            .child(
                self.section(
                    "Aspect ratio",
                    self.preview(
                        div().w(px(320.0)).child(
                            AspectRatio::new(16.0 / 9.0).child(
                                div()
                                    .w_full()
                                    .h_full()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(theme.colors.get(SemanticColor::Muted))
                                    .child(Label::new("16 : 9")),
                            ),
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
                        div().w(px(340.0)).child(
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
                                                        this.progress_percent =
                                                            (this.progress_percent - 10.0)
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
                                                        this.progress_percent =
                                                            (this.progress_percent + 10.0)
                                                                .clamp(0.0, 100.0);
                                                        cx.notify();
                                                    });
                                                }),
                                        ),
                                ),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Indeterminate",
                    self.preview(
                        div()
                            .w(px(340.0))
                            .child(ProgressBar::indeterminate("progress-ind")),
                    ),
                ),
            )
    }

    fn loading_speed(&self, cx: &Context<Self>) -> Div {
        let mut controls = row(&self.theme);
        for (label, ms) in [("Off", 0), ("Slow", 2000), ("Normal", 1200), ("Fast", 600)] {
            let variant = if self.loading_period_ms == ms {
                ButtonVariant::Solid
            } else {
                ButtonVariant::Outline
            };
            controls = controls.child(
                Button::with_id(("loading-period", ms), label)
                    .size(ButtonSize::Sm)
                    .variant(variant)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.loading_period_ms = ms;
                        cx.notify();
                    })),
            );
        }
        self.section("Animation speed", self.preview(controls))
    }

    pub(crate) fn spinner_page(&self, cx: &Context<Self>) -> Div {
        let theme = &self.theme;
        let duration = std::time::Duration::from_millis(self.loading_period_ms);
        let mut page = div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.loading_speed(cx));
        for (label, variant) in [
            ("Spokes", SpinnerVariant::Spokes),
            ("Dots", SpinnerVariant::Dots),
            ("Bars", SpinnerVariant::Bars),
        ] {
            let mut sizes = row(theme);
            for (index, size) in [IconSize::Md, IconSize::Xl].into_iter().enumerate() {
                sizes = sizes.child(
                    Spinner::new((label, index))
                        .variant(variant)
                        .size(theme.tokens.icon_size(size))
                        .duration(duration),
                );
            }
            page = page.child(self.section(label, self.preview(sizes)));
        }
        page
    }

    pub(crate) fn skeleton_page(&self, cx: &Context<Self>) -> Div {
        let theme = &self.theme;
        let duration = std::time::Duration::from_millis(self.loading_period_ms);
        let block = |id| Skeleton::new(id).duration(duration);
        let mut list = col(theme);
        for index in 0..3_usize {
            list = list.child(
                row(theme)
                    .child(
                        Skeleton::new(("profile-avatar", index))
                            .duration(duration)
                            .shape(SkeletonShape::Circle),
                    )
                    .child(
                        Skeleton::new(("profile-text", index))
                            .duration(duration)
                            .shape(SkeletonShape::Text)
                            .lines(2)
                            .width_steps(48.0),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.loading_speed(cx))
            .child(self.section("Profile list", self.preview(list)))
            .child(
                self.section(
                    "Media preview",
                    self.preview(
                        col(theme)
                            .child(block("media-image").width_steps(62.0))
                            .child(
                                block("media-text")
                                    .shape(SkeletonShape::Text)
                                    .width_steps(62.0)
                                    .lines(2),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Paragraph",
                    self.preview(
                        block("paragraph")
                            .shape(SkeletonShape::Text)
                            .width_steps(62.0)
                            .lines(4),
                    ),
                ),
            )
    }

    /// Muted helper text line reusing theme typography tokens.
    fn settings_note(&self, text: &str) -> Div {
        let theme = &self.theme;
        div()
            .typography_token(
                &theme.tokens,
                TextSize::Xs,
                Weight::Normal,
                LineHeight::Normal,
            )
            .text_theme(theme, SemanticColor::MutedForeground)
            .child(text.to_string())
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn settings_surface_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let bounded = |body: SectionCard| div().w_full().max_w(px(560.0)).child(body);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "SectionCard with setting rows (switch, select, button)",
                    bounded(
                        SectionCard::new()
                            .theme(theme.clone())
                            .title("Behaviour")
                            .description("How the taskbar reacts on this device.")
                            .header_action(
                                Button::with_id("settings-reset", "Reset")
                                    .size(ButtonSize::Sm)
                                    .on_click(Self::click_log(cx, "Section reset")),
                            )
                            .row(
                                SettingRow::new("settings-autostart", "Start with Windows")
                                    .description("Launch the app at sign-in.")
                                    .icon(Icon::new(IconKind::Settings))
                                    .control(Switch::uncontrolled(
                                        "settings-autostart-switch",
                                        self.settings_autostart.clone(),
                                    )),
                            )
                            .row(
                                SettingRow::new("settings-position", "Bar position")
                                    .description("Edge the bar sticks to.")
                                    .control(
                                        Select::uncontrolled(
                                            "settings-position-select",
                                            self.settings_position.clone(),
                                        )
                                        .option("pos-bottom", "Bottom")
                                        .option("pos-top", "Top")
                                        .option("pos-left", "Left"),
                                    ),
                            )
                            .row(
                                SettingRow::new("settings-clear", "Clear recent files")
                                    .description("Remove the history shown in the jump list.")
                                    .badge(Badge::new("New"))
                                    .control(
                                        Button::with_id("settings-clear-button", "Clear")
                                            .size(ButtonSize::Sm)
                                            .on_click(Self::click_log(cx, "Cleared recent files")),
                                    ),
                            )
                            .footer(self.settings_note(
                                "Dividers, paddings and row height come from the theme tokens.",
                            )),
                    ),
                ),
            )
            .child(
                self.section(
                    "Expandable detail, footer and disabled row",
                    bounded(
                        SectionCard::new()
                            .theme(theme.clone())
                            .title("Advanced")
                            .row(
                                SettingRow::new("settings-displays", "Multiple displays")
                                    .description("Configure per-screen behaviour.")
                                    .expanded_handle(self.settings_detail.clone())
                                    .detail(col(&theme).child(self.settings_note(
                                        "Detail content is inset to line up with the row title; \
                                     the disclosure button is keyboard reachable.",
                                    ))),
                            )
                            .row(
                                SettingRow::new("settings-language", "Override language")
                                    .description("Falls back to the system language.")
                                    .control(Switch::new("settings-language-switch", false))
                                    .footer(self.settings_note(
                                        "Footers stay visible under the control, \
                                     aligned with the title.",
                                    )),
                            )
                            .row(
                                SettingRow::new("settings-locked", "Managed by policy")
                                    .description("This preference is locked by your organisation.")
                                    .disabled(true)
                                    .control(
                                        Switch::new("settings-locked-switch", true).disabled(true),
                                    ),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "SettingGroup (titled stack of section cards)",
                    div().w_full().max_w(px(560.0)).child(
                        SettingGroup::new()
                            .theme(theme.clone())
                            .title("Appearance")
                            .description("Colours and elevation for this area.")
                            .header_action(
                                Button::with_id("settings-restore", "Restore defaults")
                                    .size(ButtonSize::Sm)
                                    .on_click(Self::click_log(cx, "Restored defaults")),
                            )
                            .section(
                                SectionCard::new().title("Surfaces").row(
                                    SettingRow::new("group-shadows", "Window shadows")
                                        .description("Soft shadow under floating panels.")
                                        .control(Switch::uncontrolled(
                                            "group-shadows-switch",
                                            self.settings_autohide.clone(),
                                        )),
                                ),
                            )
                            .section(
                                SectionCard::new().elevated(true).dividers(false).row(
                                    SettingRow::new("group-blur", "Backdrop blur").control(
                                        Button::with_id("group-blur-button", "Customize")
                                            .size(ButtonSize::Sm)
                                            .on_click(Self::click_log(cx, "Opened blur editor")),
                                    ),
                                ),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Density (compact, comfortable, spacious)",
                    self.preview(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(
                                div().flex_1().min_w(px(200.0)).child(
                                    SectionCard::new()
                                        .density(Density::Compact)
                                        .title("Compact")
                                        .row(
                                            SettingRow::new("density-compact", "Auto-hide")
                                                .control(Switch::new(
                                                    "density-compact-switch",
                                                    true,
                                                )),
                                        ),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(200.0)).child(
                                    SectionCard::new()
                                        .density(Density::Comfortable)
                                        .title("Comfortable")
                                        .row(
                                            SettingRow::new("density-comfortable", "Auto-hide")
                                                .control(Switch::new(
                                                    "density-comfortable-switch",
                                                    true,
                                                )),
                                        ),
                                ),
                            )
                            .child(
                                div().flex_1().min_w(px(200.0)).child(
                                    SectionCard::new()
                                        .density(Density::Spacious)
                                        .title("Spacious")
                                        .row(
                                            SettingRow::new("density-spacious", "Auto-hide")
                                                .control(Switch::new(
                                                    "density-spacious-switch",
                                                    true,
                                                )),
                                        ),
                                ),
                            ),
                    ),
                ),
            )
    }
}
