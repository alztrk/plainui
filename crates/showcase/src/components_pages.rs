//! Component pages for the showcase. Every preview renders the real
//! component with the current theme; interactions update showcase
//! state (and the page's event line) through weak-entity handlers.

use super::{Showcase, glyph};
use plainui::gpui::{
    Context, Div, InteractiveElement, ParentElement, Stateful, Styled, div, prelude::*, px,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::Theme;
use plainui::tokens::{IconSize, LineHeight, Radius, TextSize, Weight};

/// Reusable static tooltip configuration, shared by several triggers
/// below. Runtime state stays per-trigger; this is pure data.
const SAVE_TOOLTIP: TooltipConfig = TooltipConfig::new("Save changes");
/// Preferred bottom-end placement (may flip/shift near edges).
const BOTTOM_END_TOOLTIP: TooltipConfig =
    TooltipConfig::new("Preferred: bottom-end").placement(OverlayPlacement::BottomEnd);
/// Fixed right placement: the side never changes.
const FIXED_RIGHT_TOOLTIP: TooltipConfig =
    TooltipConfig::new("Fixed right — never flips").fixed(OverlayPlacement::Right);
/// Custom placement with a wider gap and explicit offsets.
const CUSTOM_TOOLTIP: TooltipConfig = TooltipConfig::new("Custom: right-start, 16px gap")
    .custom(OverlayPlacement::RightStart)
    .gap(16.0)
    .offset(6.0, -4.0);
/// Delayed show/hide demonstration (600ms in, 300ms out).
const DELAYED_TOOLTIP: TooltipConfig =
    TooltipConfig::new("Shows after 600ms; hides 300ms after leaving")
        .hover_delay(600)
        .hide_delay(300);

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
                                    .child(Button::with_id("btn-loading", "Saving…").loading(true))
                                    .child(
                                        Button::with_id("btn-disabled", "Disabled").disabled(true),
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
        for (label, size) in [
            ("xs", ButtonSize::Xs),
            ("sm", ButtonSize::Sm),
            ("md", ButtonSize::Md),
            ("lg", ButtonSize::Lg),
            ("xl", ButtonSize::Xl),
        ] {
            sizes.push(
                IconButton::new(label, glyph(theme, "★", IconSize::Sm))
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
                                    .loading(true),
                            )
                            .child(
                                IconButton::new("icon-disabled", glyph(theme, "★", IconSize::Md))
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
                        div().child(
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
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
    }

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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(self.section(
                "Default",
                self.preview(col(&theme).child(self.name_input.clone())),
            ))
            .child(self.section(
                "Slots (leading/trailing views)",
                self.preview(col(&theme).child(self.slot_input.clone())),
            ))
            .child(self.section("Password", self.preview(password_area)))
            .child(
                self.section(
                    "Read-only and disabled",
                    self.preview(
                        col(&theme)
                            .child(self.readonly_input.clone())
                            .child(self.disabled_input.clone()),
                    ),
                ),
            )
    }

    pub(crate) fn textarea_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section("Multi-line", self.preview(col(theme).child(self.textarea_input.clone()))))
            .child(self.section("Notes", self.preview(div().typography_token(&theme.tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal).text_theme(theme, SemanticColor::MutedForeground).child("Enter inserts a new line. The field shows its first four lines; longer content scrolls with the wheel and tracks the caret line."))))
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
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

    pub(crate) fn slider_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let weak_step = Self::weak(cx);
        let weak_v = Self::weak(cx);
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
                    "Vertical slider (syncs with the value slider above)",
                    self.preview(
                        div().h(px(180.0)).child(
                            Slider::new("slider-vertical", 0.0, 100.0, self.slider_value)
                                .orientation(Orientation::Vertical)
                                .focus_handle(self.slider_focus.clone())
                                .on_change(move |value, _w, app| {
                                    let _ = weak_v.update(app, |this, cx| {
                                        this.slider_value = value;
                                        this.last_event = format!("Vertical slider: {value:.0}");
                                        cx.notify();
                                    });
                                }),
                        ),
                    ),
                ),
            )
            .child(self.section(
                "Disabled",
                self.preview(Slider::new("slider-disabled", 0.0, 100.0, 50.0).disabled(true)),
            ))
    }

    pub(crate) fn accordion_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let weak_col = Self::weak(cx);
        let body = |text: &'static str| {
            div()
                .typography_token(
                    &theme.tokens,
                    TextSize::Sm,
                    Weight::Normal,
                    LineHeight::Snug,
                )
                .text_theme(&theme, SemanticColor::MutedForeground)
                .child(text.to_string())
        };
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Accordion (single-open, uncontrolled)",
                    self.preview(
                        Accordion::uncontrolled("acc-main", self.accordion_handle.clone())
                            .theme(theme.clone())
                            .on_change(move |indices, _w, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.last_event = format!("Accordion open indices: {indices:?}");
                                    cx.notify();
                                });
                            })
                            .item(AccordionItem::new(
                                "acc-shipping",
                                "Shipping",
                                body("Orders ship within two business days. Tracking is emailed once the parcel leaves the warehouse."),
                            ))
                            .item(AccordionItem::new(
                                "acc-returns",
                                "Returns",
                                body("Items can be returned within 30 days. Start a return from your order page; refunds land within five business days."),
                            ))
                            .item(
                                AccordionItem::new(
                                    "acc-warranty",
                                    "Warranty (disabled item)",
                                    body("This section is disabled in the demo."),
                                )
                                .disabled(true),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Accordion (multiple-open, controlled first item)",
                    self.preview(
                        Accordion::new("acc-multi")
                            .theme(theme.clone())
                            .mode(AccordionMode::Multiple)
                            .open_indices(&[0])
                            .item(AccordionItem::new(
                                "acc-multi-a",
                                "First (starts open)",
                                body("Multiple mode: this item stays open while others toggle independently."),
                            ))
                            .item(AccordionItem::new(
                                "acc-multi-b",
                                "Second",
                                body("Open both sections at once — controlled state is owned by this page's rebuild."),
                            )),
                    ),
                ),
            )
            .child(
                self.section(
                    "Collapsible (uncontrolled handle)",
                    self.preview(
                        Collapsible::uncontrolled(
                            "collapsible-demo",
                            "Delivery details",
                            self.collapsible_handle.clone(),
                        )
                        .theme(theme.clone())
                        .child(body("Delivered by courier with appointment tracking. The header is a ghost Button: focus it and press Enter/Space, or use the Expand/Collapse semantic actions."))
                        .on_toggle(move |open, _w, app| {
                            let _ = weak_col.update(app, |this, cx| {
                                this.last_event =
                                    format!("Collapsible: {}", if open { "expanded" } else { "collapsed" });
                                cx.notify();
                            });
                        }),
                    ),
                ),
            )
    }

    pub(crate) fn listbox_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let weak_multi = Self::weak(cx);
        let fruit = [
            ListBoxItem::new("lb-apple", "Apple"),
            ListBoxItem::new("lb-banana", "Banana"),
            ListBoxItem::new("lb-cherry", "Cherry").disabled(true),
            ListBoxItem::new("lb-date", "Date"),
            ListBoxItem::new("lb-elderberry", "Elderberry"),
        ];
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Single selection (focus + arrows; selection follows focus)",
                    self.preview(
                        div().w(px(280.0)).child(
                            ListBox::uncontrolled(
                                "listbox-single",
                                fruit.to_vec(),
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
                    "Multiple selection (arrows move, Space toggles)",
                    self.preview(
                        div().w(px(280.0)).child(
                            ListBox::uncontrolled(
                                "listbox-multi",
                                fruit.to_vec(),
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Number input (step 5, range 0–100)",
                    self.preview(
                        col(&theme)
                            .child(div().w(px(280.0)).child(self.number_input.clone()))
                            .child(
                                div()
                                    .typography_token(
                                        &theme.tokens,
                                        TextSize::Sm,
                                        Weight::Normal,
                                        LineHeight::Snug,
                                    )
                                    .text_theme(&theme, SemanticColor::MutedForeground)
                                    .child("Type a value and press arrows/steppers. Out-of-range or non-numeric text is marked invalid and never commits; steppers clamp by 5.".to_string()),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Code",
                    super::guide_pages::snippet(
                        &theme,
                        "cx.new(|cx| NumberInputState::new(cx, 0.0, 100.0, 25.0)\n    .step(5.0)\n    .placeholder(\"0–100\")\n    .on_change(|value, _w, _cx| { /* committed */ }));",
                    ),
                ),
            )
    }

    pub(crate) fn dragdrop_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak_basket = Self::weak(cx);
        let weak_fav = Self::weak(cx);
        let session = self.dnd_session.clone();
        let mut sources = div().flex().flex_col().gap(theme.tokens.spacing(2.0));
        for (id, label) in [
            ("dnd-apple", "Apple"),
            ("dnd-banana", "Banana"),
            ("dnd-cherry", "Cherry"),
            ("dnd-coconut", "Coconut"),
            ("dnd-date", "Date"),
        ] {
            let chip = div()
                .px(theme.tokens.spacing(4.0))
                .py(theme.tokens.spacing(2.0))
                .rounded(px(6.0))
                .bg(theme.colors.get(SemanticColor::Muted))
                .text_color(theme.colors.get(SemanticColor::Foreground))
                .child(label.to_string());
            sources = sources.child(
                DragSource::new(id, label.to_string())
                    .session(session.clone())
                    .ghost_text()
                    .child(chip),
            );
        }
        let target_body =
            |title: &'static str, items: &std::rc::Rc<std::cell::RefCell<Vec<String>>>| {
                let mut body = div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(1.0))
                    .p(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Base,
                                Weight::Medium,
                                LineHeight::Snug,
                            )
                            .child(title.to_string()),
                    );
                let borrowed = items.borrow();
                if borrowed.is_empty() {
                    body = body.child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(&theme, SemanticColor::MutedForeground)
                            .child("(empty — drop here)".to_string()),
                    );
                } else {
                    for item in borrowed.iter() {
                        body = body.child(
                            div()
                                .typography_token(
                                    &theme.tokens,
                                    TextSize::Sm,
                                    Weight::Normal,
                                    LineHeight::Snug,
                                )
                                .child(item.clone()),
                        );
                    }
                }
                body
            };
        let basket_items = self.dnd_basket.clone();
        let basket = DropTarget::new("dnd-basket", "basket", session.clone())
            .theme(theme.clone())
            .child(target_body("Basket (accepts all)", &self.dnd_basket))
            .on_drop(move |payload, _window, app| {
                basket_items.borrow_mut().push(payload.clone());
                let _ = weak_basket.update(app, |this, cx| {
                    this.last_event = format!("Dropped {payload} into Basket");
                    cx.notify();
                });
            });
        let fav_items = self.dnd_favorites.clone();
        let favorites = DropTarget::new("dnd-favorites", "favorites", session.clone())
            .theme(theme.clone())
            .accept(|name: &String| name.starts_with('C'))
            .child(target_body("Favorites (C-names only)", &self.dnd_favorites))
            .on_drop(move |payload, _window, app| {
                fav_items.borrow_mut().push(payload.clone());
                let _ = weak_fav.update(app, |this, cx| {
                    this.last_event = format!("Dropped {payload} into Favorites");
                    cx.notify();
                });
            });
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Drag chips onto the targets (hover highlights via the session signal)",
                    self.preview(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(6.0))
                            .items_start()
                            .child(sources)
                            .child(div().w(px(200.0)).child(basket))
                            .child(div().w(px(200.0)).child(favorites)),
                    ),
                ),
            )
            .child(super::guide_pages::note(
                &theme,
                "Payloads are typed Strings carried by GPUI's drag session (downcast by type); the session payload/hover signals drive highlighting. Sources copy on drag — drag the same chip repeatedly.",
            ))
    }

    pub(crate) fn virtualization_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak_sort = Self::weak(cx);
        let weak_select = Self::weak(cx);
        let scroll_jump = self.virtual_scroll.clone();
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Fixed virtual list (10,000 rows, only visible built)",
                    self.preview(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(2.0))
                            .child(
                                div().w(px(340.0)).h(px(220.0)).child(
                                    VirtualList::new("virt-fixed", 10_000, 36.0)
                                        .scroll_handle(self.virtual_scroll.clone())
                                        .accessible_label("Virtual rows")
                                        .item(|ix, _window, _cx| {
                                            div()
                                                .h(px(36.0))
                                                .flex()
                                                .items_center()
                                                .px(px(12.0))
                                                .child(format!("Row {ix}"))
                                                .into_any_element()
                                        }),
                                ),
                            )
                            .child(
                                Button::with_id("virt-jump", "Scroll to row 5000 (centered)")
                                    .on_click(move |_event, _window, _cx| {
                                        scroll_virtual_list_to(&scroll_jump, 5_000, VirtualAlign::Center);
                                    }),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Variable-height list (GPUI list)",
                    self.preview(
                        div().w(px(340.0)).h(px(220.0)).child(
                            VariableVirtualList::new(self.variable_state.clone())
                                .accessible_label("Variable rows")
                                .item(|ix, _window, _cx| {
                                    let height = match ix % 3 {
                                        0 => 56.0,
                                        1 => 28.0,
                                        _ => 42.0,
                                    };
                                    div()
                                        .h(px(height))
                                        .flex()
                                        .items_center()
                                        .px(px(12.0))
                                        .child(format!("Variable row {ix} ({height:.0}px)"))
                                        .into_any_element()
                                }),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "DataGrid (sortable headers, click + keyboard selection)",
                    self.preview(
                        div().w(px(480.0)).h(px(240.0)).child(
                            DataGrid::new(
                                "grid-demo",
                                vec![
                                    DataColumn::new("Name", 170.0).sortable(true),
                                    DataColumn::new("Role", 190.0).sortable(true),
                                    DataColumn::new("Score", 100.0)
                                        .sortable(true)
                                        .align(GridAlign::End),
                                ],
                                self.grid_rows.clone(),
                            )
                            .theme(theme.clone())
                            .scroll_handle(self.grid_scroll.clone())
                            .focus_handle(self.grid_focus.clone())
                            .sort(self.grid_sort)
                            .selected(self.grid_selected)
                            .on_sort(move |column, direction, _window, app| {
                                let _ = weak_sort.update(app, |this, cx| {
                                    this.grid_sort = Some(SortState {
                                        column: Some(column),
                                        direction,
                                    });
                                    sort_rows(&mut this.grid_rows, column, direction);
                                    this.last_event =
                                        format!("Sorted by column {column} ({direction:?})");
                                    cx.notify();
                                });
                            })
                            .on_select(move |row, _window, app| {
                                let _ = weak_select.update(app, |this, cx| {
                                    this.grid_selected = Some(row);
                                    this.last_event = format!("Grid row {row} selected");
                                    cx.notify();
                                });
                            }),
                        ),
                    ),
                ),
            )
            .child(super::guide_pages::note(
                &theme,
                "Headless windowing math (FixedWindow/VariableWindow in plainui::virtualization) mirrors the ranges GPUI renders; scroll handles are stored in this view and passed in per rebuild.",
            ))
    }

    pub(crate) fn charts_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let days: Vec<String> = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        let months: Vec<String> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Grouped bars (zero baseline, nice ticks)",
                    self.preview(
                        div().w(px(520.0)).child(
                            Chart::new("chart-bars", ChartKind::Bars)
                                .theme(theme.clone())
                                .title("Weekly downloads")
                                .categories(days)
                                .add_series(
                                    "Stable",
                                    vec![42.0, 55.0, 48.0, 61.0, 74.0, 39.0, 52.0],
                                )
                                .add_series("Beta", vec![18.0, 24.0, 31.0, 27.0, 36.0, 22.0, 29.0]),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Lines + area",
                    self.preview(
                        div().w(px(520.0)).child(
                            Chart::new("chart-lines", ChartKind::Lines)
                                .theme(theme.clone())
                                .title("Monthly active users (k)")
                                .categories(months.clone())
                                .add_series("2025", vec![10.0, 14.0, 13.0, 19.0, 24.0, 22.0])
                                .add_series("2026", vec![16.0, 18.0, 23.0, 27.0, 33.0, 31.0]),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Area (filled)",
                    self.preview(
                        div().w(px(520.0)).child(
                            Chart::new("chart-area", ChartKind::Area)
                                .theme(theme.clone())
                                .title("Storage used (GB)")
                                .categories(months.clone())
                                .add_series("Used", vec![4.0, 7.0, 6.0, 11.0, 15.0, 19.0]),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Pie (first series values are slices)",
                    self.preview(
                        div().w(px(360.0)).child(
                            Chart::new("chart-pie", ChartKind::Pie)
                                .theme(theme.clone())
                                .title("Traffic share")
                                .height(200.0)
                                .categories(vec![
                                    "Direct".into(),
                                    "Search".into(),
                                    "Social".into(),
                                    "Referral".into(),
                                ])
                                .add_series("Share", vec![42.0, 31.0, 17.0, 10.0]),
                        ),
                    ),
                ),
            )
    }

    pub(crate) fn textcontent_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak_link = Self::weak(cx);
        let weak_copy = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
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

    pub(crate) fn canvas_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let primary = theme.colors.primary;
        let accent = theme.colors.get(SemanticColor::Accent);
        let muted = theme.colors.get(SemanticColor::MutedForeground);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Star polygon + ring (VectorPath polyline, painter helpers)",
                    self.preview(
                        div().w(px(420.0)).child(
                            CanvasView::new()
                                .theme(theme.clone())
                                .height(180.0)
                                .accessible_label("Star polygon drawing")
                                .paint(move |painter, bounds, _cx| {
                                    let center = Vec2::new(
                                        f32::from(bounds.size.width) * 0.5,
                                        f32::from(bounds.size.height) * 0.5,
                                    );
                                    let mut points = Vec::new();
                                    for step in 0..10 {
                                        let angle = -std::f32::consts::FRAC_PI_2
                                            + (step as f32) * std::f32::consts::PI / 5.0;
                                        let radius = if step % 2 == 0 { 64.0 } else { 28.0 };
                                        points.push(Vec2::new(
                                            center.x + angle.cos() * radius,
                                            center.y + angle.sin() * radius,
                                        ));
                                    }
                                    painter.polygon(&points, primary);
                                    painter.stroke_circle(center, 78.0, 2.0, accent);
                                }),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Cubic Bézier wave (control points dotted)",
                    self.preview(
                        div().w(px(520.0)).child(
                            CanvasView::new()
                                .theme(theme.clone())
                                .height(160.0)
                                .accessible_label("Bezier wave drawing")
                                .paint(move |painter, bounds, _cx| {
                                    let w = f32::from(bounds.size.width);
                                    let h = f32::from(bounds.size.height);
                                    let path = VectorPath::new().move_to(10.0, h * 0.5).cubic_to(
                                        w * 0.3,
                                        10.0,
                                        w * 0.6,
                                        h - 10.0,
                                        w - 10.0,
                                        h * 0.5,
                                    );
                                    painter.stroke_path(&path, 3.0, primary);
                                    painter.dot(Vec2::new(10.0, h * 0.5), 4.0, accent);
                                    painter.dot(Vec2::new(w * 0.3, 10.0), 4.0, muted);
                                    painter.dot(Vec2::new(w * 0.6, h - 10.0), 4.0, muted);
                                    painter.dot(Vec2::new(w - 10.0, h * 0.5), 4.0, accent);
                                }),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Arc gauge (arc_stroke + ticks)",
                    self.preview(
                        div().w(px(420.0)).child(
                            CanvasView::new()
                                .theme(theme.clone())
                                .height(170.0)
                                .accessible_label("Arc gauge drawing")
                                .paint(move |painter, bounds, _cx| {
                                    let center = Vec2::new(
                                        f32::from(bounds.size.width) * 0.5,
                                        f32::from(bounds.size.height) * 0.62,
                                    );
                                    painter.arc_stroke(center, 84.0, 180.0, 360.0, 10.0, muted);
                                    painter.arc_stroke(center, 84.0, 180.0, 288.0, 10.0, primary);
                                    for tick in 0..=4 {
                                        let angle = (180.0 + tick as f32 * 45.0).to_radians();
                                        let inner = Vec2::new(
                                            center.x + angle.cos() * 68.0,
                                            center.y + angle.sin() * 68.0,
                                        );
                                        let outer = Vec2::new(
                                            center.x + angle.cos() * 76.0,
                                            center.y + angle.sin() * 76.0,
                                        );
                                        painter.line(inner, outer, 2.0, accent);
                                    }
                                    painter.dot(center, 6.0, accent);
                                }),
                        ),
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
            variants.push(Badge::new(label).variant(variant));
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
            .gap(theme.tokens.spacing(8.0))
            .child(
                self.section(
                    "Sizes",
                    self.preview(
                        row(theme)
                            .child(Avatar::new("Ada Lovelace").size(AvatarSize::Xs))
                            .child(Avatar::new("Ada Lovelace").size(AvatarSize::Sm))
                            .child(Avatar::new("Ada Lovelace").size(AvatarSize::Md))
                            .child(Avatar::new("Grace Hopper").size(AvatarSize::Lg))
                            .child(Avatar::new("Alan Turing").size(AvatarSize::Xl)),
                    ),
                ),
            )
            .child(
                self.section(
                    "Deterministic colours",
                    self.preview(
                        row(theme)
                            .child(Avatar::new("Marie Curie"))
                            .child(Avatar::new("Katherine Johnson"))
                            .child(Avatar::new("Edsger Dijkstra"))
                            .child(Avatar::new("Barbara Liskov")),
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Default card",
                    self.preview(
                        Card::new()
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
                                Button::with_id("card-action", "View report")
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
            .gap(theme.tokens.spacing(8.0))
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
            .gap(theme.tokens.spacing(8.0))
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
            .gap(theme.tokens.spacing(8.0))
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
            .child(
                self.section(
                    "Adaptive Auto placement (default)",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Save changes")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip("Save changes"),
                            )
                            .child(
                                Button::new("Hover me — scroll me to the top edge")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip("Auto flips/shifts to stay in the viewport"),
                            )
                            .child(
                                Badge::new("Badge")
                                    .tooltip("Any component can carry a tooltip"),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Preferred placement (may flip/shift)",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Bottom-end")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(BOTTOM_END_TOOLTIP),
                            )
                            .child(
                                Button::new("Left")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Preferred left")
                                            .placement(OverlayPlacement::Left),
                                    ),
                            )
                            .child(
                                Button::new("Top-start")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Preferred top-start")
                                            .placement(OverlayPlacement::TopStart),
                                    ),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Fixed placement (never changes side)",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Fixed right")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(FIXED_RIGHT_TOOLTIP),
                            )
                            .child(
                                Button::new("Fixed top")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Fixed top")
                                            .fixed(OverlayPlacement::Top),
                                    ),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Custom placement, gap and offsets",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Custom")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(CUSTOM_TOOLTIP),
                            )
                            .child(
                                Button::new("Wide gap")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Gap: 24px")
                                            .placement(OverlayPlacement::Bottom)
                                            .gap(24.0),
                                    ),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Hover & hide delays",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Delayed tooltip")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(DELAYED_TOOLTIP),
                            )
                            .child(
                                Button::new("Instant")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip("No delay (default)"),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Keyboard focus trigger",
                    self.preview(
                        row(theme).child(
                            Button::new("Tab to me")
                                .variant(ButtonVariant::Secondary)
                                .focus_handle(self.tooltip_focus.clone())
                                .tooltip("Shown on hover or keyboard focus"),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Reusable const config on many triggers",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("First")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(SAVE_TOOLTIP),
                            )
                            .child(
                                Button::new("Second")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(SAVE_TOOLTIP),
                            )
                            .child(
                                Button::new("Third")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(SAVE_TOOLTIP),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Custom content and raw GPUI elements",
                    self.preview(
                        row(theme)
                            .child(
                                Button::new("Rich tooltip")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        Tooltip::text("Exported")
                                            .content(
                                                div().flex().flex_col().child("Exported report")
                                                    .child("12 MB · just now"),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .p(theme.tokens.spacing(2.0))
                                    .rounded_token(&theme.tokens, Radius::Sm)
                                    .bg(theme.colors.get(SemanticColor::Muted))
                                    .child("Raw GPUI div")
                                    .tooltip("Raw GPUI elements work too"),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Window-edge triggers",
                    self.preview(
                        div()
                            .flex()
                            .flex_row()
                            .justify_between()
                            .w_full()
                            .child(
                                Button::new("Top-left corner")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Auto near the left edge")
                                            .placement(OverlayPlacement::TopStart),
                                    ),
                            )
                            .child(
                                Button::new("Top-right corner")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip(
                                        TooltipConfig::new("Auto near the right edge")
                                            .placement(OverlayPlacement::TopEnd),
                                    ),
                            ),
                    ),
                ),
            )
            .child(self.section("Notes", self.preview(div().typography_token(&theme.tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal).text_theme(theme, SemanticColor::MutedForeground).child("Default is Adaptive Auto: the side is chosen from real trigger bounds, bubble size, and viewport space, with an 8px gap. Fixed placements never change side; when no side has usable room the bubble shrinks or hides — it never covers its trigger. Tooltips appear on hover or keyboard focus; show/hide delays are configurable (default immediate) and pending timers cancel when the pointer leaves or focus moves away. GPUI 0.2.2 has no focus-visible distinction, so focus shows the tooltip just like hover."))))
    }
}
