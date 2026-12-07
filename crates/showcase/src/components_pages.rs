//! Component pages for the showcase. Every preview renders the real
//! component with the current theme; interactions update showcase
//! state (and the page's event line) through weak-entity handlers.

use super::{Showcase, glyph};
use plainui::components::{
    Avatar, AvatarSize, Badge, BadgeSize, BadgeVariant, Button, ButtonGroup, ButtonSize,
    ButtonStyleOverride, ButtonVariant, Card, Checkbox, IconButton, Label, Orientation,
    ProgressBar, RadioButton, RadioGroup, Select, Separator, Skeleton, SkeletonShape, Slider,
    Spinner, SplitButton, Switch, Tabs, TabsVariant, ToggleButton, Tooltip, TooltipPlacement,
};
use plainui::gpui::{
    Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, prelude::*, px,
};
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::Theme;
use plainui::tokens::{IconSize, LineHeight, Radius, TextSize, Weight};

fn row(theme: &Theme) -> Div {
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(theme.tokens.spacing(3.0))
}

fn col(theme: &Theme) -> Div {
    div().flex().flex_col().gap(theme.tokens.spacing(3.0))
}

impl Showcase {
    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn button_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let mut variants = Vec::new();
        for (label, variant) in [
            ("Solid", ButtonVariant::Solid),
            ("Secondary", ButtonVariant::Secondary),
            ("Soft", ButtonVariant::Soft),
            ("Outline", ButtonVariant::Outline),
            ("Ghost", ButtonVariant::Ghost),
            ("Link", ButtonVariant::Link),
            ("Destructive", ButtonVariant::Destructive),
            ("Elevated", ButtonVariant::Elevated),
            ("Gradient", ButtonVariant::Gradient),
        ] {
            variants.push(
                Button::new(label, label)
                    .theme(theme.clone())
                    .variant(variant)
                    .on_click(Self::click_log(cx, "Button clicked")),
            );
        }
        let mut sizes = Vec::new();
        for (label, size) in [
            ("XS", ButtonSize::Xs),
            ("SM", ButtonSize::Sm),
            ("MD", ButtonSize::Md),
            ("LG", ButtonSize::Lg),
            ("XL", ButtonSize::Xl),
        ] {
            sizes.push(
                Button::new(label, label)
                    .theme(theme.clone())
                    .size(size)
                    .on_click(Self::click_log(cx, "Button clicked")),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(self.section(
                "Visual variants",
                self.preview(col(theme).children(variants)),
            ))
            .child(self.section("Sizes", self.preview(row(theme).children(sizes))))
            .child(
                self.section(
                    "Icons, loading, and states",
                    self.preview(
                        col(theme)
                            .child(
                                row(theme).child(
                                    Button::new("btn-leading", "Leading")
                                        .theme(theme.clone())
                                        .leading_icon(glyph(theme, "★", IconSize::Sm))
                                        .on_click(Self::click_log(cx, "Leading icon button")),
                                ),
                            )
                            .child(
                                row(theme).child(
                                    Button::new("btn-trailing", "Trailing")
                                        .theme(theme.clone())
                                        .trailing_icon(glyph(theme, "→", IconSize::Sm))
                                        .on_click(Self::click_log(cx, "Trailing icon button")),
                                ),
                            )
                            .child(
                                row(theme).child(
                                    Button::new("btn-dual", "Dual")
                                        .theme(theme.clone())
                                        .leading_icon(glyph(theme, "★", IconSize::Sm))
                                        .trailing_icon(glyph(theme, "→", IconSize::Sm))
                                        .on_click(Self::click_log(cx, "Dual icon button")),
                                ),
                            )
                            .child(
                                row(theme)
                                    .child(
                                        Button::new("btn-loading", "Saving…")
                                            .theme(theme.clone())
                                            .loading(true),
                                    )
                                    .child(
                                        Button::new("btn-disabled", "Disabled")
                                            .theme(theme.clone())
                                            .disabled(true),
                                    ),
                            )
                            .child(
                                Button::new("btn-full", "Full width")
                                    .theme(theme.clone())
                                    .full_width(true)
                                    .variant(ButtonVariant::Secondary)
                                    .on_click(Self::click_log(cx, "Full width button")),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Custom content and style override",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("btn-custom", "ignored")
                                    .theme(theme.clone())
                                    .variant(ButtonVariant::Outline)
                                    .content(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(theme.tokens.spacing(2.0))
                                            .child(glyph(theme, "◆", IconSize::Sm))
                                            .child("Custom content"),
                                    )
                                    .on_click(Self::click_log(cx, "Custom content button")),
                            )
                            .child(
                                Button::new("btn-override", "Berry override")
                                    .theme(theme.clone())
                                    .style_override(ButtonStyleOverride {
                                        background: Some(
                                            plainui::colors::palette::BERRY
                                                .get(plainui::colors::Shade::S600)
                                                .into(),
                                        ),
                                        foreground: Some(plainui::colors::WHITE.into()),
                                        ..Default::default()
                                    })
                                    .on_click(Self::click_log(cx, "Style override button")),
                            ),
                    ),
                ),
            )
    }

    pub(crate) fn icon_button_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let mut rows = Vec::new();
        for (label, variant) in [
            ("star", ButtonVariant::Ghost),
            ("plus", ButtonVariant::Soft),
            ("check", ButtonVariant::Solid),
        ] {
            rows.push(
                IconButton::new(
                    label,
                    glyph(
                        theme,
                        match label {
                            "star" => "★",
                            "plus" => "＋",
                            _ => "✓",
                        },
                        IconSize::Md,
                    ),
                )
                .theme(theme.clone())
                .variant(variant)
                .label(label)
                .on_click(Self::click_log(cx, "Icon button clicked")),
            );
        }
        let mut sizes = Vec::new();
        for (label, size) in [
            ("xs", ButtonSize::Xs),
            ("sm", ButtonSize::Sm),
            ("md", ButtonSize::Md),
            ("lg", ButtonSize::Lg),
            ("xl", ButtonSize::Xl),
        ] {
            sizes.push(
                IconButton::new(label, glyph(theme, "★", IconSize::Sm))
                    .theme(theme.clone())
                    .size(size)
                    .variant(ButtonVariant::Soft)
                    .label(label)
                    .on_click(Self::click_log(cx, "Icon button clicked")),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(self.section("Variants", self.preview(row(theme).children(rows))))
            .child(self.section("Sizes", self.preview(row(theme).children(sizes))))
            .child(
                self.section(
                    "States",
                    self.preview(
                        row(theme)
                            .child(
                                IconButton::new("icon-loading", glyph(theme, "★", IconSize::Md))
                                    .theme(theme.clone())
                                    .loading(true),
                            )
                            .child(
                                IconButton::new("icon-disabled", glyph(theme, "★", IconSize::Md))
                                    .theme(theme.clone())
                                    .disabled(true),
                            ),
                    ),
                ),
            )
    }

    pub(crate) fn button_group_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(self.section(
                "Text group",
                self.preview(row(theme).child(ButtonGroup::new(vec![
                            Button::new("grp-bold", "Bold")
                                .theme(theme.clone())
                                .variant(ButtonVariant::Secondary)
                                .on_click(Self::click_log(cx, "Group: Bold")),
                            Button::new("grp-italic", "Italic")
                                .theme(theme.clone())
                                .variant(ButtonVariant::Secondary)
                                .on_click(Self::click_log(cx, "Group: Italic")),
                            Button::new("grp-under", "Underline")
                                .theme(theme.clone())
                                .variant(ButtonVariant::Secondary)
                                .on_click(Self::click_log(cx, "Group: Underline")),
                        ]))),
            ))
            .child(self.section(
                "Icon group",
                self.preview(row(theme).child(ButtonGroup::new(vec![
                            Button::new("grp-left", "←")
                                .theme(theme.clone())
                                .variant(ButtonVariant::Outline)
                                .on_click(Self::click_log(cx, "Group: Back")),
                            Button::new("grp-center", "•")
                                .theme(theme.clone())
                                .variant(ButtonVariant::Outline)
                                .on_click(Self::click_log(cx, "Group: Center")),
                            Button::new("grp-right", "→")
                                .theme(theme.clone())
                                .variant(ButtonVariant::Outline)
                                .on_click(Self::click_log(cx, "Group: Forward")),
                        ]))),
            ))
            .child(
                self.section(
                    "Vertical",
                    self.preview(
                        div().child(
                            ButtonGroup::new(vec![
                                Button::new("grp-top", "Top")
                                    .theme(theme.clone())
                                    .variant(ButtonVariant::Soft)
                                    .on_click(Self::click_log(cx, "Group: Top")),
                                Button::new("grp-bottom", "Bottom")
                                    .theme(theme.clone())
                                    .variant(ButtonVariant::Soft)
                                    .on_click(Self::click_log(cx, "Group: Bottom")),
                            ])
                            .vertical(true),
                        ),
                    ),
                ),
            )
    }

    pub(crate) fn split_button_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let weak_close = Self::weak(cx);
        let menu = div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(0.5))
            .child(self.menu_item(cx, "Download", "Menu: Download"))
            .child(self.menu_item(cx, "Share", "Menu: Share"))
            .child(self.menu_item(cx, "Delete", "Menu: Delete"));
        let _ = weak_close;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Split button",
                    self.preview(
                        row(&theme).child(
                            SplitButton::new(
                                Button::new("split-main", "Save")
                                    .theme(theme.clone())
                                    .on_click(Self::click_log(cx, "Split main action"))
                                    .focus_handle(self.split_focus.clone()),
                                self.split_open,
                            )
                            .menu(menu)
                            .on_open_change(
                                move |open, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.split_open = open;
                                        this.last_event = if open {
                                            "Split menu opened".into()
                                        } else {
                                            "Split menu closed".into()
                                        };
                                        cx.notify();
                                    });
                                },
                            ),
                        ),
                    ),
                ),
            )
    }

    fn menu_item(
        &self,
        cx: &mut Context<Self>,
        label: &'static str,
        message: &'static str,
    ) -> Stateful<Div> {
        let theme = &self.theme;
        let weak = Self::weak(cx);
        div()
            .id(label)
            .px(theme.tokens.spacing(2.5))
            .py(theme.tokens.spacing(1.5))
            .rounded_token(&theme.tokens, Radius::Sm)
            .typography_token(
                &theme.tokens,
                TextSize::Sm,
                Weight::Normal,
                LineHeight::Snug,
            )
            .text_theme(theme, SemanticColor::SurfaceElevatedForeground)
            .cursor_pointer()
            .hover(|style| style.bg(theme.colors.get(SemanticColor::Muted)))
            .child(label.to_string())
            .on_click(move |_event, _window, app| {
                let _ = weak.update(app, |this, cx| {
                    this.clicks += 1;
                    this.last_event = message.to_string();
                    this.split_open = false;
                    cx.notify();
                });
            })
    }

    pub(crate) fn toggle_button_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Toggle",
                    self.preview(
                        row(&theme).child(
                            ToggleButton::new("toggle-main", "Bold", self.toggle_on)
                                .theme(theme.clone())
                                .focus_handle(self.toggle_focus.clone())
                                .on_change(move |value, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.toggle_on = value;
                                        this.last_event = format!("Toggle: {value}").to_string();
                                        cx.notify();
                                    });
                                }),
                        ),
                    ),
                ),
            )
    }

    pub(crate) fn input_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let value_len_note = self.name_input.read(cx).value().len();
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(self.section("Default", self.preview(col(theme)
                .child(self.name_input.clone())
                .child(div().typography_token(&theme.tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug).text_theme(theme, SemanticColor::MutedForeground).child(format!("{value_len_note} characters — type, select all (Cmd/Ctrl+A), copy/paste, undo (Cmd/Ctrl+Z)"))))))
            .child(self.section("Password", self.preview(self.password_input.clone())))
            .child(self.section("Read-only and disabled", self.preview(col(theme).child(self.readonly_input.clone()).child(self.disabled_input.clone()))))
            .child(self.section("Keyboard", self.preview(div().typography_token(&theme.tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal).text_theme(theme, SemanticColor::MutedForeground).child("Left/Right · Ctrl/Alt+Left/Right word jumps · Shift selection · Home/End · Backspace/Delete · Cmd/Ctrl+C/X/V · Cmd/Ctrl+Z · Enter submits."))))
    }

    pub(crate) fn textarea_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section("Multi-line", self.preview(col(theme).child(self.textarea_input.clone()))))
            .child(self.section("Notes", self.preview(div().typography_token(&theme.tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal).text_theme(theme, SemanticColor::MutedForeground).child("Enter inserts a new line. The field shows its first four lines; very long content overflows without scrolling in this phase (documented limitation)."))))
    }

    pub(crate) fn label_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(
                self.section(
                    "Form labels",
                    self.preview(
                        col(theme)
                            .child(Label::new("Display name").theme(theme.clone()))
                            .child(
                                Label::new("Email address (required)")
                                    .theme(theme.clone())
                                    .required(true),
                            )
                            .child(
                                Label::new("Muted caption")
                                    .theme(theme.clone())
                                    .size(TextSize::Xs)
                                    .weight(Weight::Normal),
                            ),
                    ),
                ),
            )
            .child(self.section(
                "Selectable text",
                self.preview(col(theme).child(self.selectable_para.clone())),
            ))
            .child(
                self.section(
                    "Unselectable text",
                    self.preview(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Base,
                                Weight::Normal,
                                LineHeight::Normal,
                            )
                            .text_theme(theme, SemanticColor::Foreground)
                            .child(
                                "This sentence is plain text: dragging over it does not select.",
                            ),
                    ),
                ),
            )
    }

    pub(crate) fn checkbox_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak_terms = Self::weak(cx);
        let weak_updates = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Controlled checkboxes",
                    self.preview(
                        col(&theme)
                            .child(
                                Checkbox::new("cb-terms", self.agree.checked)
                                    .theme(theme.clone())
                                    .label("Accept the terms")
                                    .focus_handle(self.checkbox_focus.clone())
                                    .on_change(move |value, _w, app| {
                                        let _ = weak_terms.update(app, |this, cx| {
                                            this.agree.checked = value;
                                            this.last_event = format!("Terms: {value}");
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Checkbox::new("cb-updates", self.updates)
                                    .theme(theme.clone())
                                    .label("Receive product updates")
                                    .on_change(move |value, _w, app| {
                                        let _ = weak_updates.update(app, |this, cx| {
                                            this.updates = value;
                                            this.last_event = format!("Updates: {value}");
                                            cx.notify();
                                        });
                                    }),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Indeterminate",
                    self.preview(
                        Checkbox::new("cb-mixed", false)
                            .theme(theme.clone())
                            .indeterminate(true)
                            .label("Partially selected"),
                    ),
                ),
            )
            .child(
                self.section(
                    "Disabled",
                    self.preview(
                        col(&theme)
                            .child(
                                Checkbox::new("cb-dis-off", false)
                                    .theme(theme.clone())
                                    .label("Disabled unchecked")
                                    .disabled(true),
                            )
                            .child(
                                Checkbox::new("cb-dis-on", true)
                                    .theme(theme.clone())
                                    .label("Disabled checked")
                                    .disabled(true),
                            ),
                    ),
                ),
            )
    }

    pub(crate) fn radio_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let weak_a = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Radio group",
                    self.preview(
                        RadioGroup::new(self.radio_value)
                            .theme(theme.clone())
                            .option("radio-a", "a", "Alpha")
                            .option("radio-b", "b", "Beta")
                            .option("radio-c", "c", "Gamma")
                            .on_change(move |value: &'static str, _w, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.radio_value = value;
                                    this.last_event = format!("Radio: {value}");
                                    cx.notify();
                                });
                            }),
                    ),
                ),
            )
            .child(
                self.section(
                    "Standalone radio",
                    self.preview(
                        RadioButton::new("radio-standalone", "x", true)
                            .theme(theme.clone())
                            .label("Standalone selected")
                            .on_select(move |value: &'static str, _w, app| {
                                let _ = weak_a.update(app, |this, cx| {
                                    this.last_event = format!("RadioButton: {value}");
                                    this.clicks += 1;
                                    cx.notify();
                                });
                            }),
                    ),
                ),
            )
    }

    pub(crate) fn switch_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Switch",
                    self.preview(
                        col(&theme)
                            .child(
                                Switch::new("switch-main", self.switch_on)
                                    .theme(theme.clone())
                                    .label("Notifications")
                                    .focus_handle(self.switch_focus.clone())
                                    .on_change(move |value, _w, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.switch_on = value;
                                            this.last_event = format!("Switch: {value}");
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Switch::new("switch-disabled", true)
                                    .theme(theme.clone())
                                    .label("Disabled")
                                    .disabled(true),
                            ),
                    ),
                ),
            )
    }

    pub(crate) fn slider_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let weak_step = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Value slider",
                    self.preview(
                        col(&theme)
                            .child(
                                Slider::new("slider-main", 0.0, 100.0, self.slider_value)
                                    .theme(theme.clone())
                                    .focus_handle(self.slider_focus.clone())
                                    .on_change(move |value, _w, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.slider_value = value;
                                            this.last_event = format!("Slider: {value:.0}");
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                div()
                                    .typography_token(
                                        &theme.tokens,
                                        TextSize::Sm,
                                        Weight::Normal,
                                        LineHeight::Snug,
                                    )
                                    .text_theme(&theme, SemanticColor::MutedForeground)
                                    .child(format!(
                                        "{:.0} / 100 — drag, or focus and use arrow keys",
                                        self.slider_value
                                    )),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Snapped slider (step 10)",
                    self.preview(
                        Slider::new("slider-step", 0.0, 100.0, self.slider_snapped)
                            .theme(theme.clone())
                            .step(10.0)
                            .on_change(move |value, _w, app| {
                                let _ = weak_step.update(app, |this, cx| {
                                    this.slider_snapped = value;
                                    this.last_event = format!("Snapped slider: {value:.0}");
                                    cx.notify();
                                });
                            }),
                    ),
                ),
            )
            .child(
                self.section(
                    "Disabled",
                    self.preview(
                        Slider::new("slider-disabled", 0.0, 100.0, 50.0)
                            .theme(theme.clone())
                            .disabled(true),
                    ),
                ),
            )
    }

    pub(crate) fn select_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let weak_open = Self::weak(cx);
        let weak_highlight = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(self.section("Fruit select", self.preview(col(&theme)
                .child(div().w(px(320.0)).child(
                    Select::new("fruit-select", self.select_value)
                        .theme(theme.clone())
                        .placeholder("Choose a fruit…")
                        .option("apple", "Apple")
                        .option("pear", "Pear")
                        .option("plum", "Plum")
                        .open(self.select_open)
                        .highlighted(Some(self.select_highlight))
                        .focus_handle(self.select_focus.clone())
                        .on_change(move |value: &'static str, _w, app| {
                            let _ = weak.update(app, |this, cx| { this.select_value = Some(value); this.last_event = format!("Selected: {value}"); cx.notify(); });
                        })
                        .on_open_change(move |open, _w, app| {
                            let _ = weak_open.update(app, |this, cx| { this.select_open = open; cx.notify(); });
                        })
                        .on_highlight_change(move |index, _w, app| {
                            let _ = weak_highlight.update(app, |this, cx| { this.select_highlight = index; cx.notify(); });
                        }),
                ))
                .child(div().typography_token(&theme.tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug).text_theme(&theme, SemanticColor::MutedForeground).child("Click to open; arrow keys move, Enter selects, Escape closes.")))))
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
            variants.push(Badge::new(label).theme(theme.clone()).variant(variant));
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section("Variants", self.preview(row(theme).children(variants))))
            .child(
                self.section(
                    "Dot, icon, and sizes",
                    self.preview(
                        row(theme)
                            .child(
                                Badge::new("Online")
                                    .theme(theme.clone())
                                    .variant(BadgeVariant::Success)
                                    .dot(true),
                            )
                            .child(
                                Badge::new("★ Featured")
                                    .theme(theme.clone())
                                    .variant(BadgeVariant::Soft),
                            )
                            .child(
                                Badge::new("Small")
                                    .theme(theme.clone())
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
            .gap(theme.tokens.spacing(8.0))
            .child(
                self.section(
                    "Sizes",
                    self.preview(
                        row(theme)
                            .child(
                                Avatar::new("Ada Lovelace")
                                    .theme(theme.clone())
                                    .size(AvatarSize::Xs),
                            )
                            .child(
                                Avatar::new("Ada Lovelace")
                                    .theme(theme.clone())
                                    .size(AvatarSize::Sm),
                            )
                            .child(
                                Avatar::new("Ada Lovelace")
                                    .theme(theme.clone())
                                    .size(AvatarSize::Md),
                            )
                            .child(
                                Avatar::new("Grace Hopper")
                                    .theme(theme.clone())
                                    .size(AvatarSize::Lg),
                            )
                            .child(
                                Avatar::new("Alan Turing")
                                    .theme(theme.clone())
                                    .size(AvatarSize::Xl),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Deterministic colours",
                    self.preview(
                        row(theme)
                            .child(Avatar::new("Marie Curie").theme(theme.clone()))
                            .child(Avatar::new("Katherine Johnson").theme(theme.clone()))
                            .child(Avatar::new("Edsger Dijkstra").theme(theme.clone()))
                            .child(Avatar::new("Barbara Liskov").theme(theme.clone())),
                    ),
                ),
            )
            .child(self.section(
                "Custom content",
                self.preview(Avatar::new("").theme(theme.clone()).content(glyph(
                    theme,
                    "★",
                    IconSize::Md,
                ))),
            ))
    }

    pub(crate) fn card_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Default card",
                    self.preview(
                        Card::new()
                            .theme(theme.clone())
                            .title("Project update")
                            .description("Phase 2 components are live in the showcase.")
                            .child(
                                div()
                                    .typography_token(
                                        &theme.tokens,
                                        TextSize::Base,
                                        Weight::Normal,
                                        LineHeight::Normal,
                                    )
                                    .text_theme(&theme, SemanticColor::Foreground)
                                    .child("Card body content rendered through the child slot."),
                            )
                            .footer(
                                Button::new("card-action", "View report")
                                    .theme(theme.clone())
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
                        Card::new()
                            .theme(theme.clone())
                            .elevated(true)
                            .title("Elevated surface")
                            .child(
                                div()
                                    .typography_token(
                                        &theme.tokens,
                                        TextSize::Base,
                                        Weight::Normal,
                                        LineHeight::Normal,
                                    )
                                    .text_theme(&theme, SemanticColor::Foreground)
                                    .child("Shadow from the token scale (md)."),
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
            .gap(theme.tokens.spacing(8.0))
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
                            .child(Separator::new().theme(theme.clone()))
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
                            .child(
                                Separator::new()
                                    .theme(theme.clone())
                                    .orientation(Orientation::Vertical),
                            )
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
            .gap(theme.tokens.spacing(8.0))
            .child(
                self.section(
                    "Determinate",
                    self.preview(
                        col(&theme)
                            .child(
                                ProgressBar::percent("progress-demo", self.progress_percent)
                                    .theme(theme.clone())
                                    .show_label(true),
                            )
                            .child(
                                row(&theme)
                                    .child(
                                        Button::new("progress-dec", "−10")
                                            .theme(theme.clone())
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
                                        Button::new("progress-inc", "+10")
                                            .theme(theme.clone())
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
                self.preview(ProgressBar::indeterminate("progress-ind").theme(theme.clone())),
            ))
    }

    pub(crate) fn spinner_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(
                self.section(
                    "Default rotation",
                    self.preview(
                        row(theme)
                            .child(Spinner::new("spinner-default").theme(theme.clone()))
                            .child(
                                Spinner::new("spinner-lg")
                                    .theme(theme.clone())
                                    .size(theme.tokens.icon_size(IconSize::Xl)),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Static (zero duration)",
                    self.preview(
                        Spinner::new("spinner-static")
                            .theme(theme.clone())
                            .duration(std::time::Duration::ZERO),
                    ),
                ),
            )
    }

    pub(crate) fn skeleton_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(
                self.section(
                    "Block and circle",
                    self.preview(
                        row(theme)
                            .child(Skeleton::new("sk-block").theme(theme.clone()))
                            .child(
                                Skeleton::new("sk-circle")
                                    .theme(theme.clone())
                                    .shape(SkeletonShape::Circle),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Text lines",
                    self.preview(
                        Skeleton::new("sk-text")
                            .theme(theme.clone())
                            .shape(SkeletonShape::Text)
                            .lines(4),
                    ),
                ),
            )
    }

    pub(crate) fn tabs_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let (title, body) = match self.tabs_selected {
            0 => ("Overview", "The first tab panel."),
            1 => (
                "Usage",
                "The second tab panel, switched by the controlled Tabs component.",
            ),
            _ => (
                "Settings",
                "The third tab panel. Keyboard: focus the tab list and use Left/Right/Home/End.",
            ),
        };
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Underline tabs",
                    self.preview(
                        Tabs::new(self.tabs_selected)
                            .theme(theme.clone())
                            .tab("tab-overview", "Overview")
                            .tab("tab-usage", "Usage")
                            .tab("tab-settings", "Settings")
                            .focus_handle(self.tabs_focus.clone())
                            .on_change(move |index, _w, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.tabs_selected = index;
                                    this.last_event = format!("Tab: {index}");
                                    cx.notify();
                                });
                            })
                            .panel(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(theme.tokens.spacing(2.0))
                                    .child(
                                        div()
                                            .typography_token(
                                                &theme.tokens,
                                                TextSize::Md,
                                                Weight::SemiBold,
                                                LineHeight::Snug,
                                            )
                                            .text_theme(&theme, SemanticColor::Foreground)
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .typography_token(
                                                &theme.tokens,
                                                TextSize::Base,
                                                Weight::Normal,
                                                LineHeight::Normal,
                                            )
                                            .text_theme(&theme, SemanticColor::MutedForeground)
                                            .child(body),
                                    ),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Segmented tabs",
                    self.preview(
                        Tabs::new(self.tabs_selected)
                            .theme(theme.clone())
                            .variant(TabsVariant::Segmented)
                            .tab("seg-overview", "Overview")
                            .tab("seg-usage", "Usage")
                            .tab("seg-settings", "Settings")
                            .on_change({
                                let weak_seg = Self::weak(cx);
                                move |index, _window, app| {
                                    let _ = weak_seg.update(app, |this, cx| {
                                        this.tabs_selected = index;
                                        this.clicks += 1;
                                        this.last_event = format!("Segmented tab: {index}");
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                ),
            )
    }

    pub(crate) fn tooltip_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section("Top placement", self.preview(row(theme)
                .child(Tooltip::new("tip-top", "Saved to favourites").theme(theme.clone()).child(Button::new("tip-btn-top", "Hover me").theme(theme.clone()).variant(ButtonVariant::Secondary))))))
            .child(self.section("Bottom placement", self.preview(row(theme)
                .child(Tooltip::new("tip-bottom", "More information").theme(theme.clone()).placement(TooltipPlacement::Bottom).child(Button::new("tip-btn-bottom", "Hover me").theme(theme.clone()).variant(ButtonVariant::Secondary))))))
            .child(self.section("Notes", self.preview(div().typography_token(&theme.tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal).text_theme(theme, SemanticColor::MutedForeground).child("Tooltips appear immediately on hover (GPUI 0.2.2 group-hover has no delay or focus trigger in this phase)."))))
    }
}
