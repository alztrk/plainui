//! Showcase components_forms pages (grouped by category; see `pages/mod.rs`).

use super::helpers::{caption, col, glyph, row, snippet};
use crate::app::Showcase;
use plainui::gpui::{
    Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, prelude::*, px,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{IconSize, LineHeight, Radius, TextSize, Weight};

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
                Button::with_id(label, label)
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
                Button::with_id(label, label)
                    .size(size)
                    .on_click(Self::click_log(cx, "Button clicked")),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Save action · form footer or dialog",
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(theme.tokens.spacing(4.0))
                        .child(self.preview(
                            div().flex_1().min_w(px(320.0)).child(snippet(
                                theme,
                                "Button::new(\"Save changes\")\n    .tooltip(\"Save the current document\")",
                            )),
                        ))
                        .child(
                            self.preview(
                                div()
                                    .flex_1()
                                    .min_w(px(320.0))
                                    .min_h(px(88.0))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        Button::new("Save changes")
                                            .variant(ButtonVariant::Solid)
                                            .on_click(Self::click_log(
                                                cx,
                                                "Live preview: save changes",
                                            )),
                                    ),
                            ),
                        ),
                ),
            )
            .child(self.section(
                "Visual variants",
                self.preview(row(theme).children(variants)),
            ))
            .child(self.section("Sizes", self.preview(row(theme).children(sizes))))
            .child(
                self.section(
                    "Icons, loading, and states",
                    self.preview(
                        col(theme)
                            .child(
                                row(theme).child(
                                    Button::with_id("btn-leading", "Leading")
                                        .leading_icon(glyph(theme, "★", IconSize::Sm))
                                        .on_click(Self::click_log(cx, "Leading icon button")),
                                ),
                            )
                            .child(
                                row(theme).child(
                                    Button::with_id("btn-trailing", "Trailing")
                                        .trailing_icon(glyph(theme, "→", IconSize::Sm))
                                        .on_click(Self::click_log(cx, "Trailing icon button")),
                                ),
                            )
                            .child(
                                row(theme).child(
                                    Button::with_id("btn-dual", "Dual")
                                        .leading_icon(glyph(theme, "★", IconSize::Sm))
                                        .trailing_icon(glyph(theme, "→", IconSize::Sm))
                                        .on_click(Self::click_log(cx, "Dual icon button")),
                                ),
                            )
                            .child(
                                row(theme)
                                    .child(
                                        col(theme)
                                            .child(
                                                Button::with_id("btn-loading", "Saving…")
                                                    .loading(true),
                                            )
                                            .child(caption(theme, "Loading")),
                                    )
                                    .child(
                                        col(theme)
                                            .child(
                                                Button::with_id("btn-disabled", "Disabled")
                                                    .disabled(true),
                                            )
                                            .child(caption(theme, "Disabled")),
                                    ),
                            )
                            .child(
                                Button::with_id("btn-full", "Full width")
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
                                Button::with_id("btn-custom", "ignored")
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
                                Button::with_id("btn-override", "Berry override")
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
                .variant(variant)
                .label(label)
                .on_click(Self::click_log(cx, "Icon button clicked")),
            );
        }
        let mut sizes = Vec::new();
        for (label, size, icon_size) in [
            ("xs", ButtonSize::Xs, IconSize::Xs),
            ("sm", ButtonSize::Sm, IconSize::Sm),
            ("md", ButtonSize::Md, IconSize::Md),
            ("lg", ButtonSize::Lg, IconSize::Lg),
            ("xl", ButtonSize::Xl, IconSize::Xl),
        ] {
            sizes.push(
                IconButton::new(label, glyph(theme, "★", icon_size))
                    .size(size)
                    .variant(ButtonVariant::Soft)
                    .label(label)
                    .on_click(Self::click_log(cx, "Icon button clicked")),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.section("Variants", self.preview(row(theme).children(rows))))
            .child(self.section("Sizes", self.preview(row(theme).children(sizes))))
            .child(
                self.section(
                    "States",
                    self.preview(
                        row(theme)
                            .child(
                                col(theme)
                                    .child(
                                        IconButton::new(
                                            "icon-loading",
                                            glyph(theme, "★", IconSize::Md),
                                        )
                                        .loading(true),
                                    )
                                    .child(caption(theme, "Loading")),
                            )
                            .child(
                                col(theme)
                                    .child(
                                        IconButton::new(
                                            "icon-disabled",
                                            glyph(theme, "★", IconSize::Md),
                                        )
                                        .disabled(true),
                                    )
                                    .child(caption(theme, "Disabled")),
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
            .gap(theme.tokens.spacing(6.0))
            .child(self.section(
                "Text group",
                self.preview(row(theme).child(ButtonGroup::new(vec![
                            Button::with_id("grp-bold", "Bold")
                                .variant(ButtonVariant::Secondary)
                                .on_click(Self::click_log(cx, "Group: Bold")),
                            Button::with_id("grp-italic", "Italic")
                                .variant(ButtonVariant::Secondary)
                                .on_click(Self::click_log(cx, "Group: Italic")),
                            Button::with_id("grp-under", "Underline")
                                .variant(ButtonVariant::Secondary)
                                .on_click(Self::click_log(cx, "Group: Underline")),
                        ]))),
            ))
            .child(self.section(
                "Icon group",
                self.preview(row(theme).child(ButtonGroup::new(vec![
                            Button::with_id("grp-left", "←")
                                .variant(ButtonVariant::Outline)
                                .on_click(Self::click_log(cx, "Group: Back")),
                            Button::with_id("grp-center", "•")
                                .variant(ButtonVariant::Outline)
                                .on_click(Self::click_log(cx, "Group: Center")),
                            Button::with_id("grp-right", "→")
                                .variant(ButtonVariant::Outline)
                                .on_click(Self::click_log(cx, "Group: Forward")),
                        ]))),
            ))
            .child(
                self.section(
                    "Vertical",
                    self.preview(
                        div().w(px(180.0)).child(
                            ButtonGroup::new(vec![
                                Button::with_id("grp-top", "Top")
                                    .variant(ButtonVariant::Soft)
                                    .on_click(Self::click_log(cx, "Group: Top")),
                                Button::with_id("grp-bottom", "Bottom")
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
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Split button",
                    self.preview(
                        row(&theme).child(
                            SplitButton::new(
                                Button::with_id("split-main", "Save")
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
            .child(
                self.section(
                    "Sizes, variants, radius, disabled",
                    self.preview(
                        row(&theme)
                            .child(
                                SplitButton::new(
                                    Button::with_id("split-sm", "Small")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Secondary),
                                    false,
                                )
                                .on_open_change({
                                    let weak = Self::weak(cx);
                                    move |open, _window, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.last_event =
                                                format!("Split small chevron: menu {open}");
                                            cx.notify();
                                        });
                                    }
                                }),
                            )
                            .child(SplitButton::new(
                                Button::with_id("split-lg", "Large")
                                    .size(ButtonSize::Lg)
                                    .variant(ButtonVariant::Destructive)
                                    .radius_token(Radius::Lg),
                                false,
                            ))
                            .child(SplitButton::new(
                                Button::with_id("split-off", "Disabled").disabled(true),
                                false,
                            )),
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
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Toggle",
                    self.preview(
                        row(&theme).child(
                            ToggleButton::new("toggle-main", "Bold", self.toggle_on)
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
            .child(
                self.section(
                    "Segmented control",
                    self.preview(
                        row(&theme).child(
                            SegmentedControl::new(self.segmented_selected)
                                .option("seg-day", "Day")
                                .option("seg-week", "Week")
                                .option("seg-month", "Month")
                                .on_change({
                                    let weak_seg = Self::weak(cx);
                                    move |index, _window, app| {
                                        let _ = weak_seg.update(app, |this, cx| {
                                            this.segmented_selected = index;
                                            cx.notify();
                                        });
                                    }
                                }),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Toggle group",
                    self.preview(
                        row(&theme).child(
                            ToggleGroup::new(vec![
                                ("tg-left".into(), "Left".into()),
                                ("tg-center".into(), "Center".into()),
                                ("tg-right".into(), "Right".into()),
                            ])
                            .selected(self.toggle_group_selected.clone())
                            .on_change({
                                let weak_tg = Self::weak(cx);
                                move |selected, _window, app| {
                                    let _ = weak_tg.update(app, |this, cx| {
                                        this.toggle_group_selected = selected;
                                        cx.notify();
                                    });
                                }
                            }),
                        ),
                    ),
                ),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn input_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        // Password expands downward in place (no separate area):
        // closed = a single "Şifre" button; open = the password
        // field with Vazgeç (clear + collapse) / Bağlan (collapse).
        let weak_open = Self::weak(cx);
        let weak_cancel = Self::weak(cx);
        let weak_connect = Self::weak(cx);
        let password_area = if self.password_open {
            col(&theme).child(self.password_input.clone()).child(
                row(&theme)
                    .child(
                        Button::new("Vazgeç")
                            .variant(ButtonVariant::Secondary)
                            .on_click(move |_event, _window, app| {
                                let _ = weak_cancel.update(app, |this, cx| {
                                    this.password_open = false;
                                    this.password_input.update(cx, |state, _cx| {
                                        state.set_value("");
                                    });
                                    this.last_event = "Vazgeç".to_string();
                                    cx.notify();
                                });
                            }),
                    )
                    .child(Button::new("Bağlan").on_click(move |_event, _window, app| {
                        let _ = weak_connect.update(app, |this, cx| {
                            this.password_open = false;
                            this.last_event = "Bağlan".to_string();
                            cx.notify();
                        });
                    })),
            )
        } else {
            col(&theme).child(
                Button::new("Şifre")
                    .variant(ButtonVariant::Secondary)
                    .on_click(move |_event, _window, app| {
                        let _ = weak_open.update(app, |this, cx| {
                            this.password_open = true;
                            cx.notify();
                        });
                    }),
            )
        };
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Default",
                    self.preview(
                        div()
                            .w_full()
                            .max_w(px(360.0))
                            .child(col(&theme).child(self.name_input.clone())),
                    ),
                ),
            )
            .child(
                self.section(
                    "Slots (leading/trailing views)",
                    self.preview(
                        div()
                            .w_full()
                            .max_w(px(360.0))
                            .child(col(&theme).child(self.slot_input.clone())),
                    ),
                ),
            )
            .child(self.section(
                "Password",
                self.preview(div().w_full().max_w(px(360.0)).child(password_area)),
            ))
            .child(
                self.section(
                    "Read-only and disabled",
                    self.preview(
                        div().w_full().max_w(px(360.0)).child(
                            col(&theme)
                                .child(self.readonly_input.clone())
                                .child(self.disabled_input.clone()),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "RTL and bidi",
                    self.preview(
                        div().w_full().max_w(px(360.0)).child(
                            col(&theme)
                                .child(self.rtl_input.clone())
                                .child(self.rtl_mixed_input.clone()),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Input group (prefix/suffix)",
                    self.preview(
                        div().w_full().max_w(px(360.0)).child(
                            InputGroup::new()
                                .prefix(Label::new("$"))
                                .child(self.input_group_input.clone())
                                .suffix(Label::new(".00")),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "OTP input",
                    self.preview(
                        col(&theme)
                            .child(
                                OTPInput::uncontrolled("otp-main", self.otp_handle.clone())
                                    .length(4),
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
                                    .child(format!("Code: {}", self.otp_handle.get())),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Dates and times",
                    self.preview(
                        col(&theme)
                            .child(Calendar::uncontrolled(
                                "cal-main",
                                self.calendar_handle.clone(),
                            ))
                            .child(DatePicker::uncontrolled(
                                "date-main",
                                self.date_picker_handle.clone(),
                            ))
                            .child(TimePicker::uncontrolled(
                                "time-main",
                                self.time_picker_handle.clone(),
                            ))
                            .child(DateRangePicker::uncontrolled(
                                "range-main",
                                self.date_range_handle.clone(),
                            )),
                    ),
                ),
            )
    }

    pub(crate) fn textarea_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Resize horizontally and vertically",
                    self.preview(self.textarea_input.clone())
                        .max_w(plainui::gpui::relative(1.0)),
                ),
            )
            .child(
                self.section(
                    "Auto-growing (2–6 rows, 120 char limit)",
                    self.preview(
                        div()
                            .w_full()
                            .max_w(px(420.0))
                            .child(col(theme).child(self.autogrow_input.clone())),
                    ),
                ),
            )
    }

    pub(crate) fn label_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Form labels",
                    self.preview(
                        col(theme)
                            .child(Label::new("Display name"))
                            .child(Label::new("Email address (required)").required(true))
                            .child(
                                Label::new("Muted caption")
                                    .size(TextSize::Xs)
                                    .weight(Weight::Normal),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Selectable text",
                    self.preview(
                        div()
                            .w_full()
                            .max_w(px(420.0))
                            .child(col(theme).child(self.selectable_para.clone())),
                    ),
                ),
            )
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
                            .child("This text cannot be selected."),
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
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Controlled checkboxes",
                    self.preview(
                        col(&theme)
                            .child(
                                Checkbox::new("cb-terms", self.agree.checked)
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
                                Checkbox::uncontrolled("cb-updates", self.updates_handle.clone())
                                    .label("Receive product updates (uncontrolled)")
                                    .on_change(move |value, _w, app| {
                                        let _ = weak_updates.update(app, |this, cx| {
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
                                    .label("Disabled unchecked")
                                    .disabled(true),
                            )
                            .child(
                                Checkbox::new("cb-dis-on", true)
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
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Radio group",
                    self.preview(
                        RadioGroup::new(self.radio_value)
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
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Switch",
                    self.preview(
                        col(&theme)
                            .child(
                                Switch::uncontrolled("switch-main", self.switch_handle.clone())
                                    .label("Notifications (uncontrolled)")
                                    .focus_handle(self.switch_focus.clone())
                                    .on_change(move |value, _w, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.last_event = format!("Switch: {value}");
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Switch::new("switch-disabled", true)
                                    .label("Disabled")
                                    .disabled(true),
                            ),
                    ),
                ),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn slider_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let weak_step = Self::weak(cx);
        let weak_v = Self::weak(cx);
        let weak_range = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Value slider",
                    self.preview(
                        div().w(px(320.0)).child(
                            col(&theme)
                                .child(
                                    Slider::new("slider-main", 0.0, 100.0, self.slider_value)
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
                                        .child(format!("{:.0} / 100", self.slider_value)),
                                ),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Snapped slider (step 10)",
                    self.preview(
                        div().w(px(320.0)).child(
                            Slider::new("slider-step", 0.0, 100.0, self.slider_snapped)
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
                ),
            )
            .child(
                self.section(
                    "Vertical",
                    self.preview(
                        div()
                            .w(px(64.0))
                            .h(px(180.0))
                            .flex()
                            .justify_center()
                            .child(
                                Slider::new("slider-vertical", 0.0, 100.0, self.vertical_value)
                                    .orientation(Orientation::Vertical)
                                    .focus_handle(self.vertical_focus.clone())
                                    .on_change(move |value, _w, app| {
                                        let _ = weak_v.update(app, |this, cx| {
                                            this.vertical_value = value;
                                            this.last_event =
                                                format!("Vertical slider: {value:.0}");
                                            cx.notify();
                                        });
                                    }),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Disabled",
                    self.preview(
                        div()
                            .w(px(320.0))
                            .child(Slider::new("slider-disabled", 0.0, 100.0, 50.0).disabled(true)),
                    ),
                ),
            )
            .child(
                self.section(
                    "Range slider",
                    self.preview(
                        div().w(px(320.0)).child(
                            col(&theme)
                                .child(
                                    RangeSlider::uncontrolled(
                                        "range-main",
                                        0.0,
                                        100.0,
                                        self.range_handle.clone(),
                                    )
                                    .focus_handle(self.range_focus.clone())
                                    .on_change(
                                        move |(low, high), _w, app| {
                                            let _ = weak_range.update(app, |this, cx| {
                                                this.last_event =
                                                    format!("Range: {low:.0}–{high:.0}");
                                                cx.notify();
                                            });
                                        },
                                    ),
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
                                            "{:.0} – {:.0}",
                                            self.range_handle.get().0,
                                            self.range_handle.get().1
                                        )),
                                ),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Marks, formatting and inverted direction",
                    self.preview(
                        col(&theme)
                            .child(
                                div().w(px(320.0)).child(
                                    Slider::new("slider-marks", 0.0, 100.0, 50.0)
                                        .marks(vec![
                                            (0.0, "0".to_string()),
                                            (50.0, "50".to_string()),
                                            (100.0, "100".to_string()),
                                        ])
                                        .value_format(|v| format!("{v:.0} units")),
                                ),
                            )
                            .child(div().w(px(320.0)).child(
                                Slider::new("slider-inverted", 0.0, 100.0, 25.0).inverted(true),
                            )),
                    ),
                ),
            )
    }

    pub(crate) fn listbox_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let weak_multi = Self::weak(cx);
        let options = [
            ListBoxItem::new("lb-option-a", "Option A"),
            ListBoxItem::new("lb-option-b", "Option B"),
            ListBoxItem::new("lb-option-c", "Option C").disabled(true),
            ListBoxItem::new("lb-option-d", "Option D"),
            ListBoxItem::new("lb-option-e", "Option E"),
        ];
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Single selection",
                    self.preview(
                        div().w(px(280.0)).child(
                            ListBox::uncontrolled(
                                "listbox-single",
                                options.to_vec(),
                                self.listbox_handle.clone(),
                            )
                            .theme(theme.clone())
                            .focus_handle(self.listbox_focus.clone())
                            .on_change(move |indices, _w, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.last_event = format!("ListBox selected: {indices:?}");
                                    cx.notify();
                                });
                            }),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Multiple selection",
                    self.preview(
                        div().w(px(280.0)).child(
                            ListBox::uncontrolled(
                                "listbox-multi",
                                options.to_vec(),
                                self.listbox_multi_handle.clone(),
                            )
                            .theme(theme.clone())
                            .multiple(true)
                            .on_change(move |indices, _w, app| {
                                let _ = weak_multi.update(app, |this, cx| {
                                    this.last_event =
                                        format!("ListBox (multiple) selected: {indices:?}");
                                    cx.notify();
                                });
                            }),
                        ),
                    ),
                ),
            )
    }

    pub(crate) fn number_input_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Hold-to-repeat stepping (step 5, range 0–100)",
                    self.preview(
                        col(&theme)
                            .child(div().w(px(280.0)).child(self.number_input.clone()))
                            .child(caption(
                                &theme,
                                "Press and hold either chevron to repeat after 400 ms (60 ms cadence). Arrow keys stay single-step; reduced-motion keeps single-step.",
                            )),
                    ),
                ),
            )
            .child(
                self.section(
                    "Fast cadence & min/max clamping (step 1, range -10–10)",
                    self.preview(
                        col(&theme)
                            .child(div().w(px(280.0)).child(self.number_input_fast.clone()))
                            .child(caption(
                                &theme,
                                "250 ms delay / 40 ms repeat cadence; holding sweeps quickly and stops automatically at -10 or 10.",
                            )),
                    ),
                ),
            )
            .child(
                self.section(
                    "Code",
                    super::helpers::snippet(
                        &theme,
                        "cx.new(|cx| NumberInputState::new(cx, -10.0, 10.0, 0.0)\n    .step(1.0)\n    .repeat_delay(std::time::Duration::from_millis(250))\n    .repeat_interval(std::time::Duration::from_millis(40))\n    .placeholder(\"-10–10\")\n    .on_change(|value, _w, _cx| { /* committed */ }));",
                    ),
                ),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn select_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let weak_open = Self::weak(cx);
        let weak_highlight = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Single selection",
                    self.preview(
                        col(&theme).child(
                            div().w(px(320.0)).child(
                                Select::new("select-main", self.select_value)
                                    .placeholder("Choose an option…")
                                    .option("option-a", "Option A")
                                    .option("option-b", "Option B")
                                    .option("option-c", "Option C")
                                    .open(self.select_open)
                                    .highlighted(Some(self.select_highlight))
                                    .focus_handle(self.select_focus.clone())
                                    .on_change(move |value: &'static str, _w, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.select_value = Some(value);
                                            this.last_event = format!("Selected: {value}");
                                            cx.notify();
                                        });
                                    })
                                    .on_open_change(move |open, _w, app| {
                                        let _ = weak_open.update(app, |this, cx| {
                                            this.select_open = open;
                                            cx.notify();
                                        });
                                    })
                                    .on_highlight_change(move |index, _w, app| {
                                        let _ = weak_highlight.update(app, |this, cx| {
                                            this.select_highlight = index;
                                            cx.notify();
                                        });
                                    }),
                            ),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Combobox",
                    self.preview(
                        col(&theme).child(
                            div().w(px(320.0)).child(
                                Combobox::new(
                                    "combo-main",
                                    self.combo_value,
                                    self.combobox_input.clone(),
                                )
                                .option("pear", "Pear")
                                .option("apple", "Apple")
                                .option("plum", "Plum")
                                .open(self.combo_open)
                                .highlighted(Some(self.combo_highlight))
                                .on_change({
                                    let weak_combo = Self::weak(cx);
                                    move |value: &'static str, _w, app| {
                                        let _ = weak_combo.update(app, |this, cx| {
                                            this.combo_value = Some(value);
                                            cx.notify();
                                        });
                                    }
                                })
                                .on_open_change({
                                    let weak_combo = Self::weak(cx);
                                    move |open, _w, app| {
                                        let _ = weak_combo.update(app, |this, cx| {
                                            this.combo_open = open;
                                            cx.notify();
                                        });
                                    }
                                })
                                .on_highlight_change({
                                    let weak_combo = Self::weak(cx);
                                    move |index, _w, app| {
                                        let _ = weak_combo.update(app, |this, cx| {
                                            this.combo_highlight = index;
                                            cx.notify();
                                        });
                                    }
                                }),
                            ),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Autocomplete",
                    self.preview(
                        col(&theme)
                            .child(
                                div().w(px(320.0)).child(
                                    Autocomplete::uncontrolled(
                                        "auto-main",
                                        self.autocomplete_handle.clone(),
                                        self.autocomplete_input.clone(),
                                    )
                                    .suggestion("Pear")
                                    .suggestion("Peach")
                                    .suggestion("Plum")
                                    .suggestion("Apple"),
                                ),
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
                                    .child(format!("Selected: {}", self.autocomplete_handle.get())),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Multi-select",
                    self.preview(
                        col(&theme)
                            .child(
                                div().w(px(320.0)).child(
                                    MultiSelect::uncontrolled(
                                        "multi-main",
                                        self.multiselect_handle.clone(),
                                    )
                                    .placeholder("Choose fruits…")
                                    .option("pear", "Pear")
                                    .option("apple", "Apple")
                                    .option("plum", "Plum")
                                    .option("kiwi", "Kiwi"),
                                ),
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
                                        "Selected: {}",
                                        self.multiselect_handle.get().clone().join(", ")
                                    )),
                            ),
                    ),
                ),
            )
            .child(self.section(
                "Large lists · virtualized",
                self.preview(self.city_demo_preview(cx)),
            ))
            .child(
                self.section(
                    "Grouped options",
                    self.preview(
                        div().w(px(320.0)).child(
                            Select::uncontrolled(
                                "select-grouped",
                                plainui::prelude::SelectHandle::new(Some("apple")),
                            )
                            .placeholder("Choose a fruit…")
                            .option("apple", "Apple")
                            .option("pear", "Pear")
                            .option("plum", "Plum")
                            .option("carrot", "Carrot")
                            .option("beet", "Beet")
                            .group("Fruit", vec!["apple", "pear", "plum"])
                            .disabled_group("Vegetables (disabled)", vec!["carrot", "beet"]),
                        ),
                    ),
                ),
            )
    }
}
