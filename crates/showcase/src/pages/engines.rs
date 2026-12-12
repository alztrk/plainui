//! Showcase engines pages (grouped by category; see `pages/mod.rs`).

use super::helpers::{note, readout, snippet};
use crate::app::Showcase;
use plainui::gpui::{
    Context, Div, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{Radius, Weight};

impl Showcase {
    pub(crate) fn interaction_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak = Self::weak(cx);
        let weak_enter = Self::weak(cx);
        let weak_leave = Self::weak(cx);
        let weak_focus = Self::weak(cx);
        let weak_blur = Self::weak(cx);
        let weak_key = Self::weak(cx);
        let weak_slider = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.section_framed(
                "Button events (click / enter / leave / focus / blur / keys)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "Hover, click, Tab to the named button, then press keys — every handler logs to the event line above."))
                    .child(
                        Button::new("Interactive")
                            .focus_handle(self.tooltip_focus.clone())
                            .on_click(move |_e, _w, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.clicks += 1;
                                    this.last_event = "Click".to_string();
                                    cx.notify();
                                });
                            })
                            .on_mouse_enter(move |_w, app| {
                                let _ = weak_enter.update(app, |this, cx| {
                                    this.last_event = "Mouse entered".to_string();
                                    cx.notify();
                                });
                            })
                            .on_mouse_leave(move |_w, app| {
                                let _ = weak_leave.update(app, |this, cx| {
                                    this.last_event = "Mouse left".to_string();
                                    cx.notify();
                                });
                            })
                            .on_focus(move |_w, app| {
                                let _ = weak_focus.update(app, |this, cx| {
                                    this.last_event = "Focus gained".to_string();
                                    cx.notify();
                                });
                            })
                            .on_blur(move |_w, app| {
                                let _ = weak_blur.update(app, |this, cx| {
                                    this.last_event = "Focus lost".to_string();
                                    cx.notify();
                                });
                            })
                            .on_key_down(move |event, _w, app| {
                                let key = event.keystroke.key.clone();
                                let _ = weak_key.update(app, |this, cx| {
                                    this.last_event = format!("Key down: {key}");
                                    cx.notify();
                                });
                            }),
                    ),
            ))
            .child(self.section_framed(
                "Uncontrolled slider (shared handle)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(2.0))
                    .child(
                        Slider::uncontrolled(
                            "interaction-slider",
                            0.0,
                            100.0,
                            self.slider_handle.clone(),
                        )
                        .on_change(move |value, _w, app| {
                            let _ = weak_slider.update(app, |this, cx| {
                                this.last_event = format!("Slider: {value:.0}");
                                cx.notify();
                            });
                        }),
                    )
                    .child(note(theme, "Drag it, then read the shared handle value in code — no state mirroring needed.")),
            ))
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn utilities_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_observed = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.section_framed(
                "Lengths (rem / auto) & logical properties",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "w_rem/h_rem sizes from the root font scale; ms/ps are logical inline-start margin/padding (left under LTR)."))
                    .child(
                        PlainBox::new()
                            .style(
                                Style::new()
                                    .w_rem(10.0)
                                    .h_rem(3.0)
                                    .ms(16.0)
                                    .ps(12.0)
                                    .bg_semantic(SemanticColor::Muted)
                                    .rounded(f32::from(theme.tokens.radius(Radius::Lg))),
                            )
                            .child(div().child("rem + logical box")),
                    ),
            ))
            .child(self.section(
                "Visibility: hidden (space kept) vs none",
                div()
                    .flex()
                    .flex_row()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        PlainBox::new()
                            .style(Style::new().visibility(plainui::style::StyleVisibility::Hidden).bg_semantic(SemanticColor::Primary).p(12.0).rounded(f32::from(theme.tokens.radius(Radius::Lg))))
                            .child(div().child("hidden")),
                    )
                    .child(
                        PlainBox::new()
                            .style(Style::new().p(12.0).bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))))
                            .child(div().child("visible")),
                    ),
            ))
            .child(self.section(
                "Positioning (relative parent, absolute badge)",
                PlainBox::new()
                    .style(Style::new().relative().w(180.0).h(72.0).bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))))
                    .child(
                        div()
                            .absolute()
                            .top(px(8.0))
                            .right(px(8.0))
                            .px(px(6.0))
                            .rounded_token(&theme.tokens, Radius::Full)
                            .bg(theme.colors.get(SemanticColor::Primary))
                            .text_theme(theme, SemanticColor::PrimaryForeground)
                            .child("+1"),
                    ),
            ))
            .child(self.section_framed(
                "Typography utilities (transform, clamp, nowrap)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        Label::new("uppercase utility label")
                            .style(Style::new().text_transform(plainui::style::TextTransform::Uppercase)),
                    )
                    .child(
                        PlainBox::new()
                            .style(Style::new().w(200.0))
                            .child(
                                Label::new("A long label that clamps to a single line with an ellipsis instead of wrapping onto the next line")
                                    .style(
                                        Style::new()
                                            .white_space(plainui::style::StyleWhiteSpace::NoWrap)
                                            .line_clamp(1)
                                            .text_overflow(plainui::style::StyleTextOverflow::Ellipsis),
                                    ),
                            ),
                    ),
            ))
            .child(self.section(
                "Grid named areas",
                Grid::new()
                    .areas(&["header header", "nav main"])
                    .gap(8.0)
                    .child_in_area(
                        PlainBox::new().style(Style::new().bg_semantic(SemanticColor::Primary).p(12.0).rounded(f32::from(theme.tokens.radius(Radius::Lg)))).child(div().child("header")),
                        "header",
                    )
                    .child_in_area(
                        PlainBox::new().style(Style::new().bg_semantic(SemanticColor::Muted).p(12.0).rounded(f32::from(theme.tokens.radius(Radius::Lg)))).child(div().child("nav")),
                        "nav",
                    )
                    .child_in_area(
                        PlainBox::new().style(Style::new().bg_semantic(SemanticColor::Background).p(12.0).rounded(f32::from(theme.tokens.radius(Radius::Lg)))).child(div().child("main")),
                        "main",
                    ),
            ))
            .child(self.section_framed(
                "Flex child ordering",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "child_ordered sorts layout order (stable): C (0), A (1), B (2)."))
                    .child(
                        Flex::new()
                            .row()
                            .gap(8.0)
                            .child_ordered(2, Button::new("B").variant(ButtonVariant::Secondary))
                            .child_ordered(1, Button::new("A").variant(ButtonVariant::Secondary))
                            .child(Button::new("C").variant(ButtonVariant::Secondary)),
                    ),
            ))
            .child(self.section(
                "Group conditions (StyleScope hover)",
                StyleScope::new("util-scope")
                    .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(12.0))
                    .hover_style(Style::new().bg_semantic(SemanticColor::Primary))
                    .child(div().child("Hover this scope")),
            ))
            .child(self.section(
                "Observers (resize writes to the event line)",
                Observed::new(
                    PlainBox::new()
                        .style(Style::new().bg_semantic(SemanticColor::Muted).p(12.0).rounded(f32::from(theme.tokens.radius(Radius::Lg))))
                        .child(div().child("Resize the window")),
                )
                .id("util-observed")
                .on_resize(move |entry, _window, app| {
                    let _ = weak_observed.update(app, |this, cx| {
                        this.last_event = format!(
                            "Observed: {}×{} visible={}",
                            f32::from(entry.size.width),
                            f32::from(entry.size.height),
                            entry.visible
                        );
                        cx.notify();
                    });
                }),
            ))
            .child(self.section(
                "Scroll snapping + smooth scrolling",
                ScrollArea::new("util-snap")
                    .max_height(px(160.0))
                    .scroll_snap(ScrollSnapConfig::new(px(120.0)))
                    .smooth_scroll(true)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .children(
                                (0..8)
                                    .map(|index| {
                                        div()
                                            .h(px(120.0))
                                            .flex()
                                            .items_center()
                                            .child(format!("Snap item {index}"))
                                            .into_any_element()
                                    })
                                    .collect::<Vec<_>>(),
                            ),
                    ),
            ))
            .child(self.section(
                "Fixed positioning (window corner badge)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "The small badge at the window's bottom-right corner is viewport-fixed: scroll this page — it stays. It is the Fixed element rendered from this section."))
                    .child(
                        Fixed::wrapped(
                            PlainBox::new()
                                .style(Style::new().bg_semantic(SemanticColor::Primary).text_semantic(SemanticColor::PrimaryForeground).rounded(f32::from(theme.tokens.radius(Radius::Full))).px(12.0).py(6.0))
                                .child(div().child("fixed")),
                        )
                        .right(24.0)
                        .bottom(24.0)
                        .z_index(50),
                    ),
            ))
            .child(self.section(
                "Sticky positioning (scroll the box)",
                ScrollArea::new("util-sticky")
                    .max_height(px(200.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(Sticky::wrapped(div().p(px(8.0)).bg(theme.colors.get(SemanticColor::Primary)).text_theme(theme, SemanticColor::PrimaryForeground).child("Sticky header A")).top(0.0))
                                    .children((0..5).map(|i| div().h(px(70.0)).flex().items_center().child(format!("Section A item {i}")).into_any_element()).collect::<Vec<_>>()),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .child(Sticky::wrapped(div().p(px(8.0)).bg(theme.colors.get(SemanticColor::Muted)).child("Sticky header B")).top(0.0))
                                    .children((0..5).map(|i| div().h(px(70.0)).flex().items_center().child(format!("Section B item {i}")).into_any_element()).collect::<Vec<_>>()),
                            ),
                    ),
            ))
            .child(self.section(
                "Stacking (z-index overlap; click the top box)",
                div()
                    .relative()
                    .w(px(320.0))
                    .h(px(110.0))
                    .child(
                        Button::new("z=-1")
                            .style(Style::new().absolute().top(8.0).left(8.0).z_index(-1))
                            .on_click({
                                let weak = Self::weak(cx);
                                move |_e, _w, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.last_event = "Stacking: z=-1".to_string();
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new("z=0")
                            .style(Style::new().absolute().top(40.0).left(90.0))
                            .on_click({
                                let weak = Self::weak(cx);
                                move |_e, _w, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.last_event = "Stacking: z=0".to_string();
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        Button::new("z=10")
                            .style(Style::new().absolute().top(72.0).left(170.0).layer(StackingLayer::Raised))
                            .on_click({
                                let weak = Self::weak(cx);
                                move |_e, _w, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.last_event = "Stacking: z=10 (top)".to_string();
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
            ))
            .child(self.section_framed(
                "Viewport + container units",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        PlainBox::new()
                            .style(Style::new().w_vw(18.0).h_vh(6.0).bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0))
                            .child(div().child("18vw × 6vh")),
                    )
                    .child(note(theme, "50cqw of the named container below (resize the window):"))
                    .child(
                        Container::new()
                            .query_container("util-units")
                            .id("util-units-box")
                            .style(Style::new().w(320.0).bg_semantic(SemanticColor::Background).rounded(f32::from(theme.tokens.radius(Radius::Lg))))
                            .child(
                                PlainBox::new()
                                    .style(Style::new().w_cqw(50.0).h_cqh(100.0).bg_semantic(SemanticColor::Primary).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0))
                                    .child(div().child("50cqw")),
                            ),
                    ),
            ))
            .child(self.section(
                "Intrinsic sizing",
                div()
                    .flex()
                    .flex_row()
                    .gap(theme.tokens.spacing(3.0))
                    .items_start()
                    .child(
                        Intrinsic::new(div().child("max-content"))
                            .w_max_content()
                            .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0)),
                    )
                    .child(
                        Intrinsic::new(div().child("min-content wraps"))
                            .w_min_content()
                            .h_max_content()
                            .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0)),
                    )
                    .child(
                        PlainBox::new()
                            .style(Style::new().w_fit_content(120.0).bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0))
                            .child(div().child("fit-content(120px) box text wraps here")),
                    ),
            ))
            .child(self.section(
                "Logical properties (RTL scope)",
                Container::new()
                    .direction(StyleDirection::Rtl)
                    .child(
                        Flex::new()
                            .row()
                            .gap(8.0)
                            .child(Button::new("First").variant(ButtonVariant::Secondary))
                            .child(Button::new("Second").variant(ButtonVariant::Secondary))
                            .child(
                                PlainBox::new()
                                    .style(Style::new().ms(16.0).ps(12.0).bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))))
                                    .child(div().child("ms/ps (inline-start = right under RTL)")),
                            ),
                    ),
            ))
            .child(self.section(
                "Grid dense flow (hole backfilled only in dense)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(4.0))
                    .child(note(theme, "X at (1,1), Y at (1,3); auto items A/B: normal row flow continues at row 2, row-dense backfills the (1,2) hole with A."))
                    .child(
                        Grid::new()
                            .cols(3)
                            .gap(8.0)
                            .child_at(div().flex().items_center().justify_center().h(px(36.0)).child("X"), 1, 1, 1, 1)
                            .child_at(div().flex().items_center().justify_center().h(px(36.0)).child("Y"), 1, 3, 1, 1)
                            .child(div().flex().items_center().justify_center().h(px(36.0)).child("A"))
                            .child(div().flex().items_center().justify_center().h(px(36.0)).child("B")),
                    )
                    .child(
                        Grid::new()
                            .cols(3)
                            .auto_flow(GridFlow::RowDense)
                            .gap(8.0)
                            .child_at(div().flex().items_center().justify_center().h(px(36.0)).child("X"), 1, 1, 1, 1)
                            .child_at(div().flex().items_center().justify_center().h(px(36.0)).child("Y"), 1, 3, 1, 1)
                            .child(div().flex().items_center().justify_center().h(px(36.0)).child("A"))
                            .child(div().flex().items_center().justify_center().h(px(36.0)).child("B")),
                    ),
            ))
            .child(self.section_framed(
                "Typography (spacing, shadow, whitespace)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        Label::new("Letter spaced")
                            .style(Style::new().letter_spacing(2.0)),
                    )
                    .child(
                        Label::new("Shadowed text")
                            .style(Style::new().text_shadow(
                                StyleTextShadow::new(2.0, 2.0)
                                    .blur(3.0)
                                    .color(StyleColor::Semantic(SemanticColor::MutedForeground)),
                            )),
                    )
                    .child(
                        PlainBox::new()
                            .style(Style::new().w(220.0).bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0))
                            .child(
                                div()
                                    .plain_style(
                                        &Style::new().white_space(StyleWhiteSpace::Pre),
                                        theme,
                                    )
                                    .child("a  b\n  c (pre)"),
                            ),
                    ),
            ))
            .child(self.section(
                "Pointer events (overlay passes clicks through)",
                div()
                    .relative()
                    .w(px(320.0))
                    .h(px(72.0))
                    .child(
                        Button::new("Underneath — click me")
                            .style(Style::new().absolute().top(16.0).left(16.0))
                            .on_click({
                                let weak = Self::weak(cx);
                                move |_e, _w, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.last_event = "PointerEvents: click reached button".to_string();
                                        cx.notify();
                                    });
                                }
                            }),
                    )
                    .child(
                        PlainBox::new()
                            .style(
                                Style::new()
                                    .absolute()
                                    .inset(0.0)
                                    .pointer_events(StylePointerEvents::None)
                                    .bg_semantic(SemanticColor::Muted)
                                    .opacity(0.7)
                                    .rounded(f32::from(theme.tokens.radius(Radius::Lg)))
                                    .p(8.0),
                            )
                            .child(div().child("overlay — pointer-events: none")),
                    ),
            ))
            .child(self.section_framed(
                "Peer state + structural selectors + focus-within",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(3.0))
                            .child(
                                StyleScope::new("peer-src")
                                    .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0))
                                    .hover_style(Style::new().bg_semantic(SemanticColor::Primary))
                                    .child(div().child("Hover source")),
                            )
                            .child(
                                StyleScope::new("peer-target")
                                    .style(Style::new().bg_semantic(SemanticColor::Background).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0))
                                    .when_peer(
                                        "peer-src",
                                        PeerState::Hover,
                                        Style::new().bg_semantic(SemanticColor::Primary),
                                    )
                                    .child(div().child("Peer target")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(2.0))
                            .children(
                                (0..5)
                                    .map(|i| {
                                        StyleScope::new(format!("struct-{i}"))
                                            .at(i, 5)
                                            .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0))
                                            .when(ScopeCondition::FirstChild, Style::new().bg_semantic(SemanticColor::Primary))
                                            .when(ScopeCondition::LastChild, Style::new().bg_semantic(SemanticColor::Destructive))
                                            .when(ScopeCondition::OddChild, Style::new().opacity(0.65))
                                            .child(div().child(format!("Item {i}")))
                                            .into_any_element()
                                    })
                                    .collect::<Vec<_>>(),
                            ),
                    )
                    .child(
                        StyleScope::new("fw-scope")
                            .focus_handle(self.tooltip_focus.clone())
                            .style(Style::new().rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0))
                            .when(ScopeCondition::FocusWithin, Style::new().bg_semantic(SemanticColor::Primary))
                            .child(Button::new("Focus me (Tab here)").focus_handle(self.tooltip_focus.clone())),
                    ),
            ))
            .child(self.section(
                "Scroll-linked motion (scroll the box)",
                ScrollArea::new("util-linked")
                    .max_height(px(150.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(
                                ScrollLinked::wrapped(
                                    PlainBox::new()
                                        .style(Style::new().bg_semantic(SemanticColor::Primary).text_semantic(SemanticColor::PrimaryForeground).rounded(f32::from(theme.tokens.radius(Radius::Lg))).p(8.0))
                                        .child(div().child("Fades as you scroll")),
                                )
                                .range(0.0, 120.0)
                                .opacity(1.0, 0.15),
                            )
                            .child(div().h(px(420.0)).child("Tall content…")),
                    ),
            ))
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn compositions_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_save = Self::weak(cx);
        let weak_reset = Self::weak(cx);
        let weak_connect = Self::weak(cx);
        let weak_cancel = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Settings card (real components, uncontrolled handles)",
                    PlainBox::new()
                        .style(
                            Style::new()
                                .bg_semantic(SemanticColor::Muted)
                                .rounded(f32::from(theme.tokens.radius(Radius::Xl)))
                                .p(16.0)
                                .w(420.0),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(theme.tokens.spacing(3.0))
                                .child(Label::new("Notifications").weight(Weight::SemiBold))
                                .child(
                                    Checkbox::uncontrolled(
                                        "comp-updates",
                                        self.updates_handle.clone(),
                                    )
                                    .peer_id("demo-updates")
                                    .label("Product updates"),
                                )
                                .child(
                                    Switch::uncontrolled("comp-notify", self.switch_handle.clone())
                                        .peer_id("demo-notify")
                                        .label("Push notifications"),
                                )
                                .child(Separator::new())
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap(theme.tokens.spacing(2.0))
                                        .child(
                                            Button::new("Vazgeç")
                                                .variant(ButtonVariant::Secondary)
                                                .on_click(move |_event, _window, app| {
                                                    let _ = weak_reset.update(app, |this, cx| {
                                                        this.last_event = "Vazgeç".to_string();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .child(Button::new("Kaydet").on_click(
                                            move |_event, _window, app| {
                                                let _ = weak_save.update(app, |this, cx| {
                                                    this.last_event = "Kaydet".to_string();
                                                    cx.notify();
                                                });
                                            },
                                        )),
                                ),
                        ),
                ),
            )
            .child(
                self.section(
                    "Connect card (password + actions)",
                    PlainBox::new()
                        .style(
                            Style::new()
                                .bg_semantic(SemanticColor::Muted)
                                .rounded(f32::from(theme.tokens.radius(Radius::Xl)))
                                .p(16.0)
                                .w(420.0),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(theme.tokens.spacing(3.0))
                                .child(Label::new("Connect").weight(Weight::SemiBold))
                                .child(self.password_input.clone())
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap(theme.tokens.spacing(2.0))
                                        .child(
                                            Button::new("Vazgeç")
                                                .variant(ButtonVariant::Secondary)
                                                .on_click(move |_event, _window, app| {
                                                    let _ = weak_cancel.update(app, |this, cx| {
                                                        this.password_input.update(
                                                            cx,
                                                            |state, _cx| {
                                                                state.set_value("");
                                                            },
                                                        );
                                                        this.last_event = "Vazgeç".to_string();
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .child(Button::new("Bağlan").on_click(
                                            move |_event, _window, app| {
                                                let _ = weak_connect.update(app, |this, cx| {
                                                    this.last_event = "Bağlan".to_string();
                                                    cx.notify();
                                                });
                                            },
                                        )),
                                ),
                        ),
                ),
            )
            .child(
                self.section_framed(
                    "Custom toggle (ToggleBehavior + custom rendering)",
                    div()
                        .flex()
                        .flex_row()
                        .gap(theme.tokens.spacing(3.0))
                        .items_center()
                        .child(
                            div()
                                .id("custom-toggle")
                                .w(px(56.0))
                                .h(px(28.0))
                                .rounded_token(&theme.tokens, Radius::Full)
                                .bg(if self.custom_toggle.state() == TriState::Checked {
                                    theme.colors.get(SemanticColor::Primary)
                                } else {
                                    theme.colors.get(SemanticColor::Muted)
                                })
                                .tab_stop(false)
                                .on_click({
                                    let weak = Self::weak(cx);
                                    move |_event, _window, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            let next = this.custom_toggle.toggle();
                                            this.last_event = format!("Toggle: {next:?}");
                                            cx.notify();
                                        });
                                    }
                                })
                                .child(
                                    div()
                                        .w(px(22.0))
                                        .h(px(22.0))
                                        .mt(px(3.0))
                                        .ml(if self.custom_toggle.state() == TriState::Checked {
                                            px(31.0)
                                        } else {
                                            px(3.0)
                                        })
                                        .rounded_token(&theme.tokens, Radius::Full)
                                        .bg(theme.colors.get(SemanticColor::Background)),
                                ),
                        )
                        .child(Label::new("Click the switch")),
                ),
            )
            .child(
                self.section_framed(
                    "Custom selection group (SelectionBehavior)",
                    div()
                        .flex()
                        .flex_row()
                        .gap(theme.tokens.spacing(2.0))
                        .children(
                            ["Alpha", "Beta", "Gamma"]
                                .into_iter()
                                .enumerate()
                                .map(|(ix, label)| {
                                    let weak = Self::weak(cx);
                                    let selected = self.selection_behavior.is_selected(ix);
                                    PlainBox::new()
                                        .style(
                                            Style::new().rounded(f32::from(theme.tokens.radius(Radius::Lg))).px(12.0).py(8.0).bg_semantic(
                                                if selected {
                                                    SemanticColor::Primary
                                                } else {
                                                    SemanticColor::Muted
                                                },
                                            ),
                                        )
                                        .child(
                                            Button::new(label)
                                                .style(Style::new().bg_semantic(if selected {
                                                    SemanticColor::Primary
                                                } else {
                                                    SemanticColor::Muted
                                                }))
                                                .on_click(move |_event, _window, app| {
                                                    let _ = weak.update(app, |this, cx| {
                                                        this.selection_behavior.select(ix);
                                                        this.last_event =
                                                            format!("Selected: {label}");
                                                        cx.notify();
                                                    });
                                                }),
                                        )
                                        .into_any_element()
                                })
                                .collect::<Vec<_>>(),
                        ),
                ),
            )
            .child(
                self.section_framed(
                    "Expandable panel (ExpandableBehavior)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(2.0))
                        .child(
                            Button::new(if self.expandable_behavior.is_open() {
                                "Collapse"
                            } else {
                                "Expand"
                            })
                            .on_click({
                                let weak = Self::weak(cx);
                                move |_event, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        let open = this.expandable_behavior.toggle_open();
                                        this.last_event = format!("Expandable: {open:?}");
                                        cx.notify();
                                    });
                                }
                            }),
                        )
                        .child(if self.expandable_behavior.is_open() {
                            PlainBox::new()
                                .style(
                                    Style::new()
                                        .bg_semantic(SemanticColor::Muted)
                                        .rounded(f32::from(theme.tokens.radius(Radius::Lg)))
                                        .p(12.0),
                                )
                                .child(div().child("Expanded content"))
                                .into_any_element()
                        } else {
                            div().into_any_element()
                        }),
                ),
            )
            .child(
                self.section_framed(
                    "Custom range (RangeBehavior + Slider)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(2.0))
                        .child(
                            Slider::new("comp-range", 0.0, 100.0, self.range_behavior.value())
                                .on_change({
                                    let weak = Self::weak(cx);
                                    move |value, _window, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            this.range_behavior.request_set(value);
                                            this.last_event = format!(
                                                "Range: {:.0}",
                                                this.range_behavior.value()
                                            );
                                            cx.notify();
                                        });
                                    }
                                }),
                        )
                        .child(note(
                            theme,
                            "Slider reports through RangeBehavior (step 5, clamped).",
                        )),
                ),
            )
            .child(
                self.section(
                    "Peer styling (standard components publish, StyleScope reacts)",
                    StyleScope::new("peer-demo")
                        .style(
                            Style::new()
                                .bg_semantic(SemanticColor::Muted)
                                .rounded(f32::from(theme.tokens.radius(Radius::Lg)))
                                .p(12.0),
                        )
                        .when_peer(
                            "demo-notify",
                            PeerState::Checked,
                            Style::new().bg_semantic(SemanticColor::Primary),
                        )
                        .when_peer(
                            "demo-updates",
                            PeerState::Checked,
                            Style::new().border_semantic(SemanticColor::Primary),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(theme.tokens.spacing(1.0))
                                .child(Label::new("Peer-reactive surface").weight(Weight::SemiBold))
                                .child(note(
                                    theme,
                                    "Highlights while the Push notifications switch in the settings card above is on (automatic peer publishing).",
                                )),
                        ),
                ),
            )
            .child(
                self.section_framed(
                    "BehaviorPreset-driven toggle (preset -> ToggleBehavior)",
                    div()
                        .flex()
                        .flex_row()
                        .gap(theme.tokens.spacing(3.0))
                        .items_center()
                        .child(
                            div()
                                .id("preset-toggle")
                                .w(px(56.0))
                                .h(px(28.0))
                                .rounded_token(&theme.tokens, Radius::Full)
                                .bg(
                                    if self.preset_toggle.state() == TriState::Checked {
                                        theme.colors.get(SemanticColor::Primary)
                                    } else {
                                        theme.colors.get(SemanticColor::Muted)
                                    },
                                )
                                .on_click({
                                    let weak = Self::weak(cx);
                                    move |_event, _window, app| {
                                        let _ = weak.update(app, |this, cx| {
                                            let next = this.preset_toggle.toggle();
                                            this.last_event =
                                                format!("Preset toggle: {next:?}");
                                            cx.notify();
                                        });
                                    }
                                })
                                .child(
                                    div()
                                        .w(px(22.0))
                                        .h(px(22.0))
                                        .mt(px(3.0))
                                        .ml(
                                            if self.preset_toggle.state() == TriState::Checked {
                                                px(31.0)
                                            } else {
                                                px(3.0)
                                            },
                                        )
                                        .rounded_token(&theme.tokens, Radius::Full)
                                        .bg(theme.colors.get(SemanticColor::Background)),
                                ),
                        )
                        .child(Label::new(format!(
                            "State: {:?} (three-state cycle from BehaviorPreset)",
                            self.preset_toggle.state()
                        ))),
                ),
            )
            .child(
                self.section_framed(
                    "Custom editable (TextEditingEngine + public IME, no TextInput inside)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(2.0))
                        .child(self.custom_editor.clone())
                        .child(note(
                            theme,
                            "Showcase-local entity on the public TextEditingEngine: typing, caret/selection, clipboard, undo/redo, IME, and mouse placement all run on the shared engine with a fully custom presentation.",
                        )),
                ),
            )
            .child(
                self.section_framed(
                    "Same behaviour, different presentations",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(theme.tokens.spacing(3.0))
                                .items_center()
                                .child(Switch::uncontrolled(
                                    "comp-notify-alt",
                                    self.switch_handle.clone(),
                                ))
                                .child(Label::new("Standard Switch (shared ToggleBehavior)")),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(theme.tokens.spacing(3.0))
                                .items_center()
                                .child(
                                    div()
                                        .id("alt-toggle")
                                        .w(px(56.0))
                                        .h(px(28.0))
                                        .rounded_token(&theme.tokens, Radius::Full)
                                        .bg(if self.custom_toggle.state() == TriState::Checked {
                                            theme.colors.get(SemanticColor::Primary)
                                        } else {
                                            theme.colors.get(SemanticColor::Muted)
                                        })
                                        .on_click({
                                            let weak = Self::weak(cx);
                                            move |_event, _window, app| {
                                                let _ = weak.update(app, |this, cx| {
                                                    let next = this.custom_toggle.toggle();
                                                    this.last_event =
                                                        format!("Toggle: {next:?}");
                                                    cx.notify();
                                                });
                                            }
                                        })
                                        .child(
                                            div()
                                                .w(px(22.0))
                                                .h(px(22.0))
                                                .mt(px(3.0))
                                                .ml(
                                                    if self.custom_toggle.state()
                                                        == TriState::Checked
                                                    {
                                                        px(31.0)
                                                    } else {
                                                        px(3.0)
                                                    },
                                                )
                                                .rounded_token(&theme.tokens, Radius::Full)
                                                .bg(theme.colors.get(SemanticColor::Background)),
                                        ),
                                )
                                .child(Label::new(
                                    "Custom surface (same ToggleBehavior, own rendering)",
                                )),
                        ),
                ),
            )
    }

    /// Advanced GPU graphics playground (public API only):
    /// blend modes, isolation, masks, mesh gradients, typed
    /// shader materials, and capability/diagnostic reporting.
    /// Static demos schedule no frames; nothing here is a
    /// glass material demo.
    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn reactive_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_inc = Self::weak(cx);
        let weak_dec = Self::weak(cx);
        let weak_batch = Self::weak(cx);
        let weak_submit = Self::weak(cx);
        let weak_reset = Self::weak(cx);
        let counter = self.counter_signal.clone();
        let counter_inc = counter.clone();
        let counter_dec = counter.clone();
        let counter_batch = counter.clone();
        let form = self.form.clone();
        let form_submit = self.form.clone();
        let form_reset = self.form.clone();
        let form_name = self.form_name.clone();
        let form_age = self.form_age.clone();
        let errors = self.form.errors();
        let mut error_lines = div().flex().flex_col().gap(theme.tokens.spacing(1.0));
        if errors.is_empty() {
            error_lines = error_lines.child(note(theme, "No errors."));
        } else {
            for (field, message) in &errors {
                error_lines = error_lines.child(
                    div()
                        .text_color(theme.colors.get(SemanticColor::Destructive))
                        .child(format!("{field}: {message}")),
                );
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section_framed(
                    "Signal + derived signal",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(readout(theme, &format!("count = {} · doubled (derived) = {} — buttons set the signal; the derived value recomputes through its subscription.", self.counter_signal.get(), self.doubled_signal.get())))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(theme.tokens.spacing(2.0))
                                .child(
                                    Button::new("Increment").on_click(move |_event, _window, app| {
                                        counter_inc.set(counter_inc.get() + 1, app);
                                        let _ = weak_inc.update(app, |this, cx| {
                                            this.last_event = "Signal incremented".to_string();
                                            cx.notify();
                                        });
                                    }),
                                )
                                .child(
                                    Button::new("Decrement").on_click(move |_event, _window, app| {
                                        counter_dec.set(counter_dec.get() - 1, app);
                                        let _ = weak_dec.update(app, |this, cx| {
                                            this.last_event = "Signal decremented".to_string();
                                            cx.notify();
                                        });
                                    }),
                                )
                                .child(
                                    Button::new("Batch +2").on_click(move |_event, _window, app| {
                                        plainui::reactive::batch(app, |app| {
                                            counter_batch.set(counter_batch.get() + 1, app);
                                            counter_batch.set(counter_batch.get() + 1, app);
                                        });
                                        let _ = weak_batch.update(app, |this, cx| {
                                            this.last_event = "Batch: +2 with one notification".to_string();
                                            cx.notify();
                                        });
                                    }),
                                ),
                        ),
                ),
            )
            .child(
                self.section_framed(
                    "Form (validated fields bound to text inputs)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(note(theme, "Name is required; age must parse as a number in 0..=150. Type into the fields — errors update live; submit marks everything touched."))
                        .child(div().w(px(300.0)).child(self.form_name_input.clone()))
                        .child(div().w(px(300.0)).child(self.form_age_input.clone()))
                        .child(error_lines)
                        .child(readout(theme, &format!("values: name={:?} age={} valid={}", form_name.value(), form_age.value(), form.is_valid())))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(theme.tokens.spacing(2.0))
                                .child(
                                    Button::new("Submit form").on_click(move |_event, window, app| {
                                        let ok = form_submit.submit(window, app, |_window, _cx| {});
                                        let message = if ok {
                                            format!(
                                                "Submitted: name={:?} age={}",
                                                form_name.value(),
                                                form_age.value()
                                            )
                                        } else {
                                            format!(
                                                "Submit blocked: {} error(s)",
                                                form_submit.errors().len()
                                            )
                                        };
                                        let _ = weak_submit.update(app, |this, cx| {
                                            this.last_event = message;
                                            cx.notify();
                                        });
                                    }),
                                )
                                .child(
                                    Button::new("Reset form").on_click(move |_event, _window, app| {
                                        form_reset.reset(app);
                                        let _ = weak_reset.update(app, |this, cx| {
                                            this.last_event = "Form reset".to_string();
                                            cx.notify();
                                        });
                                    }),
                                ),
                        ),
                ),
            )
    }

    pub(crate) fn command_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let registry = global_registry();
        let query_text = self.command_search_input.read(cx).value().to_string();
        let mut results = div().flex().flex_col().gap(theme.tokens.spacing(2.0));
        let matches = registry.query(&query_text);
        if matches.is_empty() {
            results = results.child(note(theme, "No commands match."));
        } else {
            for command in &matches {
                let element_id = plainui::gpui::ElementId::NamedChild(
                    std::sync::Arc::new(plainui::gpui::ElementId::Name("palette".into())),
                    command.id.into(),
                );
                results = results.child(command_button(&registry, command.id, element_id));
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section_framed(
                    "Command buttons (click, semantic Invoke, or keys Ctrl+I / Ctrl+D / Ctrl+0)",
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .gap(theme.tokens.spacing(2.0))
                        .child(command_button(&registry, "demo.increment", "cmd-inc"))
                        .child(command_button(&registry, "demo.decrement", "cmd-dec"))
                        .child(command_button(&registry, "demo.reset", "cmd-reset"))
                        .child(command_button(&registry, "demo.disabled", "cmd-disabled")),
                ),
            )
            .child(
                self.section_framed(
                    "Fuzzy palette (registry.query over title/id/category)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(div().w(px(320.0)).child(self.command_search_input.clone()))
                        .child(readout(theme, &format!("{} command(s) registered · counter = {}", registry.len(), self.counter_signal.get())))
                        .child(results),
                ),
            )
            .child(
                self.section(
                    "Code",
                    snippet(
                        theme,
                        "register_command(\n    Command::new(\"demo.increment\", \"Increment counter\")\n        .category(\"Demo\")\n        .keybinding(\"ctrl-i\"),\n    |_window, _cx| { /* ... */ },\n);\ninstall_global_listener(cx);\nglobal_registry().bind_keys(cx);",
                    ),
                ),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn routing_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_nav = Self::weak(cx);
        let router = self.router.clone();
        let current = router.current();
        let user_match = router.match_current("/users/:id");
        let user_line = match &user_match {
            Some(m) => format!(
                "match /users/:id → id={} query={:?}",
                m.param("id").unwrap_or("-"),
                m.query
            ),
            None => "no /users/:id match".to_string(),
        };
        let nav_button = |label: &'static str,
                          weak_nav: plainui::gpui::WeakEntity<Showcase>,
                          router: Router,
                          target: &'static str| {
            Button::with_id(
                plainui::gpui::ElementId::NamedChild(
                    std::sync::Arc::new(plainui::gpui::ElementId::Name("nav".into())),
                    label.into(),
                ),
                label,
            )
            .on_click(move |_event, _window, app| {
                let message = match router.navigate(target, app) {
                    Ok(()) => format!("Navigated to {target}"),
                    Err(error) => format!("Navigation blocked: {error}"),
                };
                let _ = weak_nav.update(app, |this, cx| {
                    this.last_event = message;
                    cx.notify();
                });
            })
        };
        let weak_back = Self::weak(cx);
        let weak_fwd = Self::weak(cx);
        let weak_toggle = Self::weak(cx);
        let router_back = router.clone();
        let router_fwd = router.clone();
        let admin_allowed = self.admin_allowed.clone();
        let store_snapshot = self
            .persist_store
            .keys()
            .iter()
            .map(|key| {
                format!(
                    "{key} = {:?}",
                    self.persist_store.load(key).unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join(" · ");
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section_framed(
                    "Router state",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(readout(theme, &format!("current: {current} · history index {}/{:?} · {user_line}", router.index(), router.entries())))
                        .child(readout(theme, &format!("persisted (MemoryStore): {}", if store_snapshot.is_empty() { "(empty)".to_string() } else { store_snapshot })))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap(theme.tokens.spacing(2.0))
                                .child(nav_button("Home", weak_nav.clone(), router.clone(), "/"))
                                .child(nav_button("User 42", weak_nav.clone(), router.clone(), "/users/42?tab=posts"))
                                .child(nav_button("User 7", weak_nav.clone(), router.clone(), "/users/7"))
                                .child(nav_button("Admin", weak_nav.clone(), router.clone(), "/admin"))
                                .child(
                                    Button::with_id("nav-back", "Back").disabled(!router.can_back()).on_click(move |_event, _window, app| {
                                        router_back.back(app);
                                        let _ = weak_back.update(app, |this, cx| {
                                            this.last_event = format!("Back → {}", router_back.current());
                                            cx.notify();
                                        });
                                    }),
                                )
                                .child(
                                    Button::with_id("nav-fwd", "Forward").disabled(!router.can_forward()).on_click(move |_event, _window, app| {
                                        router_fwd.forward(app);
                                        let _ = weak_fwd.update(app, |this, cx| {
                                            this.last_event = format!("Forward → {}", router_fwd.current());
                                            cx.notify();
                                        });
                                    }),
                                ),
                        ),
                ),
            )
            .child(
                self.section_framed(
                    "Guard (/admin blocked unless allowed)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(readout(theme, &format!("admin allowed: {}", admin_allowed.get())))
                        .child(
                            Button::with_id(
                                "admin-toggle",
                                if admin_allowed.get() { "Block admin" } else { "Allow admin" },
                            )
                            .on_click(move |_event, _window, app| {
                                admin_allowed.set(!admin_allowed.get());
                                let _ = weak_toggle.update(app, |this, cx| {
                                    this.last_event = format!("Admin guard: allowed = {}", admin_allowed.get());
                                    cx.notify();
                                });
                            }),
                        ),
                ),
            )
            .child(
                self.section(
                    "Code",
                    snippet(
                        theme,
                        "let router = Router::new(\"/\");\nrouter.add_guard(|_from, to| to != \"/admin\");\nlet _binding = persist_router(&router, store, \"demo.route\", cx);\nrouter.navigate(\"/users/42?tab=posts\", cx)?;\nlet m = router.match_current(\"/users/:id\"); // id=42, tab=posts",
                    ),
                ),
            )
    }

    pub(crate) fn shell_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_about = Self::weak(cx);
        let info = PlatformInfo::current();
        let mut info_lines = div().flex().flex_col().gap(theme.tokens.spacing(1.0));
        for line in info.about_lines() {
            info_lines = info_lines.child(readout(theme, &line));
        }
        let menu_bar = MenuBar::new("shell-menubar", global_registry())
            .theme(theme.clone())
            .menu(
                MenuDef::new("menu-file", "File")
                    .item(MenuItemDef::new("Increment").command("demo.increment"))
                    .item(MenuItemDef::separator())
                    .item(MenuItemDef::new("Reset counter").command("demo.reset"))
                    .item(MenuItemDef::new("Always disabled").command("demo.disabled")),
            )
            .menu(
                MenuDef::new("menu-counter", "Counter")
                    .item(MenuItemDef::new("Increment").command("demo.increment"))
                    .item(MenuItemDef::new("Decrement").command("demo.decrement")),
            )
            .menu(MenuDef::new("menu-help", "Help").item(
                MenuItemDef::new("About PlainUI").on_select(move |_window, app| {
                    let text = PlatformInfo::current().about_lines().join(" · ");
                    let _ = weak_about.update(app, |this, cx| {
                        this.last_event = format!("About: {text}");
                        cx.notify();
                    });
                }),
            ));
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Menu bar (items dispatch registry commands; hints + enablement are live)",
                    self.preview(menu_bar),
                ),
            )
            .child(self.section("Platform capabilities (this process)", info_lines))
            .child(
                self.section(
                    "Window config (ShellConfig → WindowOptions) + open helper",
                    snippet(
                        theme,
                        "let config = ShellConfig::new()\n    .title(\"My App\")\n    .size(1100.0, 760.0)\n    .min_size(640.0, 480.0)\n    .app_id(\"com.example.myapp\");\nopen_shell_window(cx, &config, |_window, cx| {\n    cx.new(|_cx| RootView::default())\n})?;",
                    ),
                ),
            )
    }

    pub(crate) fn assets_page(&self, cx: &mut Context<Self>) -> Div {
        use plainui::gpui::AssetSource as _;
        let theme = &self.theme;
        let weak_locale = Self::weak(cx);
        let embedded = EmbeddedAssets::new(vec![(
            "demo/hello.txt",
            b"Hello from embedded assets\n" as &[u8],
        )]);
        let memory = MemoryAssets::new();
        memory.insert("demo/note.txt", b"Memory asset");
        let chain = ChainedAssets::new(vec![
            std::sync::Arc::new(embedded),
            std::sync::Arc::new(memory),
        ]);
        let loaded = chain.load("demo/hello.txt").ok().flatten().map_or_else(
            || "(missing)".to_string(),
            |bytes| String::from_utf8_lossy(&bytes).trim().to_string(),
        );
        let listed = chain.list("demo/").map_or_default(|entries| {
            entries
                .iter()
                .map(std::convert::AsRef::as_ref)
                .collect::<Vec<_>>()
                .join(", ")
        });
        let locale = self.translator.locale();
        let locale_button = |label: &'static str, tag: &'static str| {
            let weak_locale = weak_locale.clone();
            let translator = self.translator.clone();
            Button::with_id(
                plainui::gpui::ElementId::NamedChild(
                    std::sync::Arc::new(plainui::gpui::ElementId::Name("locale".into())),
                    tag.into(),
                ),
                label,
            )
            .on_click(move |_event, _window, app| {
                if let Some(parsed) = Locale::parse(tag) {
                    translator.set_locale(&parsed, app);
                }
                let _ = weak_locale.update(app, |this, cx| {
                    this.last_event = format!("Locale switched to {tag}");
                    cx.notify();
                });
            })
        };
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section_framed(
                    "Asset chain (embedded → memory, first hit wins)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(2.0))
                        .child(readout(theme, &format!("load(\"demo/hello.txt\") = {loaded:?}")))
                        .child(readout(theme, &format!("list(\"demo/\") = [{listed}]")))
                        .child(note(theme, "DirectoryAssets guards traversal (relative Normal components only, canonical-root check) — see ASSETS.md.")),
                ),
            )
            .child(
                self.section(
                    "Fonts (register bytes at app init; stacks apply to text styles)",
                    snippet(
                        theme,
                        "register_font_bytes(window, include_bytes!(\"Inter-Regular.otf\"))?;\nlet mut style = theme.tokens.to_text_style();\nFontStack::from_typography(&theme.tokens.typography).apply(&mut style);",
                    ),
                ),
            )
            .child(
                self.section_framed(
                    "i18n (string-table fallback, plurals, grouped numbers)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .gap(theme.tokens.spacing(2.0))
                                .child(locale_button("English", "en"))
                                .child(locale_button("Türkçe", "tr"))
                                .child(locale_button("Deutsch", "de")),
                        )
                        .child(readout(theme, &format!("locale: {locale} · hello: {}", self.translator.t("hello"))))
                        .child(note(theme, &self.translator.tf("welcome", &[("name", "Ada".to_string())])))
                        .child(readout(theme, &format!("one: {} · many: {}", self.translator.tp("items", 1, &[("count", "1".to_string())]), self.translator.tp("items", 5, &[("count", "5".to_string())]))))
                        .child(readout(theme, &format!("1234567.89 formats as {}", format_number(&locale, 1_234_567.89)))),
                ),
            )
    }

    pub(crate) fn devtools_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_measure = Self::weak(cx);
        let mut diagnostics = DiagnosticsPanel::new().theme(theme.clone());
        let mut tree_view = AccessibilityTreeView::new()
            .theme(theme.clone())
            .max_nodes(80);
        if let Some(window_id) = self.window_id_cached {
            diagnostics = diagnostics.window_id(window_id);
            tree_view = tree_view.window_id(window_id);
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Diagnostics (live registry + renderer facts)",
                    self.preview(diagnostics),
                ),
            )
            .child(
                self.section_framed(
                    "Perf sampling (bounded ring, explicit measure)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(note(theme, "measure(name, || ...) records wall-clock durations into a 128-sample ring — per-call numbers on this machine, never FPS/memory claims."))
                        .child(
                            Button::with_id("measure-sort", "Measure sort of 10k values")
                                .on_click(move |_event, _window, app| {
                                    let mut data: Vec<u64> = (0..10_000u64)
                                        .map(|i| i.wrapping_mul(2_654_435_761) % 10007)
                                        .collect();
                                    plainui::devtools::measure("showcase.sort10k", || {
                                        data.sort_unstable();
                                    });
                                    let _ = weak_measure.update(app, |this, cx| {
                                        this.last_event = "Measured showcase.sort10k (see Diagnostics)".to_string();
                                        cx.notify();
                                    });
                                }),
                        ),
                ),
            )
            .child(
                self.section(
                    "Accessibility tree inspector (this window)",
                    self.preview(
                        div()
                            .id("devtools-tree-scroll")
                            .w(px(520.0))
                            .h(px(260.0))
                            .overflow_y_scroll()
                            .child(tree_view),
                    ),
                ),
            )
            .child(
                self.section(
                    "Metadata registry",
                    note(
                        theme,
                        &format!(
                            "{} components registered (name/role/docs/headless) — see metadata_lines() for the full browser snapshot.",
                            plainui::metadata::metadata_count()
                        ),
                    ),
                ),
            )
    }

    pub(crate) fn design_systems_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let mut systems = div().flex().flex_col().gap(theme.tokens.spacing(6.0));
        for system in DesignSystem::all_presets() {
            let kind_name = system.name.clone();
            let preview = system.with_scoped(|| {
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(theme.tokens.spacing(2.0))
                    .child(Button::new("Primary action"))
                    .child(Button::new("Secondary").variant(ButtonVariant::Secondary))
                    .child(Badge::new("Badge"))
                    .child(div().child("Scoped preview text".to_string()))
            });
            systems = systems.child(
                self.section(
                    &kind_name,
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(2.0))
                        .child(self.preview(preview))
                        .child(note(
                            theme,
                            "Scoped via DesignSystem::with_scoped (theme + bundled config). Behaviours, semantics and keyboard contracts are identical across systems.",
                        )),
                ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(note(theme, "Dark bases: DesignSystem::preset_dark(kind). Lookup: DesignSystem::preset_named(\"material\"). Headless: Plain Modern tokens with the no-visual-opinion contract — restyle via StyleProps/custom variants."))
            .child(systems)
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn recipes_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_recipe = Self::weak(cx);
        let slider_row = |id: &'static str,
                          label: &'static str,
                          handle: SliderHandle,
                          min: f32,
                          max: f32,
                          step: Option<f32>| {
            let weak = weak_recipe.clone();
            let mut slider = Slider::uncontrolled(id, min, max, handle.clone());
            if let Some(step) = step {
                slider = slider.step(step);
            }
            div()
                .flex()
                .flex_col()
                .gap(theme.tokens.spacing(1.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_between()
                        .child(div().child(label.to_string()))
                        .child(div().child(format!("{:.2}", handle.get()))),
                )
                .child(slider.on_change(move |value, _window, app| {
                    let _ = weak.update(app, |this, cx| {
                        this.last_event = format!("{label}: {value:.2}");
                        cx.notify();
                    });
                }))
        };
        let hue = self.recipe_color_h.get();
        let sat = self.recipe_color_s.get();
        let light = self.recipe_color_l.get();
        let picked = plainui::gpui::Hsla {
            h: hue,
            s: sat,
            l: light,
            a: 1.0,
        };
        let picked_rgba: plainui::gpui::Rgba = picked.into();
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        // Rgba channels are 0..=1, scaled by 255
        let hex = format!(
            "#{:02X}{:02X}{:02X}",
            (picked_rgba.r * 255.0) as u8,
            (picked_rgba.g * 255.0) as u8,
            (picked_rgba.b * 255.0) as u8
        );
        let grad_angle = self.recipe_grad_angle.get();
        let grad_mid = self.recipe_grad_mid.get().clamp(0.05, 0.95);
        let ease = plainui::motion::Easing::cubic_bezier(
            self.recipe_ease_x1.get(),
            self.recipe_ease_y1.get(),
            self.recipe_ease_x2.get(),
            self.recipe_ease_y2.get(),
        );
        let ease_primary = theme.colors.primary;
        let ease_muted = theme.colors.get(SemanticColor::MutedForeground);
        let theme_hue = self.recipe_theme_hue.get();
        let theme_radius_factor = self.recipe_theme_radius.get();
        // Density slider drives `Density::Custom` (clamped to
        // 0.5..=2.0 when applied); 1.0 is the Comfortable
        // rhythm.
        let theme_density = plainui::tokens::Density::Custom(self.recipe_theme_density.get());
        // Start from the CURRENT showcase theme (mode, colours and
        // density included) so the preview tracks dark/light switches
        // instead of always building on the light preset.
        let mut theme_system = DesignSystem::new(theme.clone())
            .with_accent(plainui::gpui::Hsla {
                h: theme_hue,
                s: 0.7,
                l: 0.5,
                a: 1.0,
            })
            .with_density(theme_density);
        {
            let tokens = &mut theme_system.theme.tokens;
            tokens.radius_xs *= theme_radius_factor;
            tokens.radius_sm *= theme_radius_factor;
            tokens.radius_md *= theme_radius_factor;
            tokens.radius_lg *= theme_radius_factor;
            tokens.radius_xl *= theme_radius_factor;
            tokens.radius_2xl *= theme_radius_factor;
        }
        let preview_fg = theme_system.theme.colors.get(SemanticColor::Foreground);
        let theme_preview = theme_system.with_scoped(|| {
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(theme.tokens.spacing(2.0))
                .child(Button::new("Theme preview primary"))
                .child(Badge::new("Badge"))
                .child(
                    div()
                        .text_color(preview_fg)
                        .child("Scoped theme preview".to_string()),
                )
        });
        let weak_dock = Self::weak(cx);
        let dock_button =
            |id: &'static str, kind: plainui::icons::IconKind, label: &'static str| {
                let weak = weak_dock.clone();
                IconButton::new(id, Icon::new(kind)).on_click(move |_event, _window, app| {
                    let _ = weak.update(app, |this, cx| {
                        this.last_event = format!("Dock: {label}");
                        cx.notify();
                    });
                })
            };
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(note(theme, "Recipes are complete specialized designs built only from public PlainUI API — copyable patterns, not core components. Sliders below are mouse-draggable; previews update live."))
            .child(
                self.section_framed(
                    "Recipe: Color Picker (HSL sliders + swatch + hex)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(div().w(px(220.0)).h(px(64.0)).rounded_token(&theme.tokens, Radius::Lg).bg(picked))
                        .child(readout(theme, &format!("HSL({hue:.0}, {:.0}%, {:.0}%) · HEX {hex}", sat * 100.0, light * 100.0)))
                        .child(slider_row("recipe-hue", "Hue", self.recipe_color_h.clone(), 0.0, 360.0, None))
                        .child(slider_row("recipe-sat", "Saturation", self.recipe_color_s.clone(), 0.0, 1.0, Some(0.01)))
                        .child(slider_row("recipe-light", "Lightness", self.recipe_color_l.clone(), 0.0, 1.0, Some(0.01))),
                ),
            )
            .child(
                self.section_framed(
                    "Recipe: Gradient Editor (angle + midpoint)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(
                            PlainBox::new()
                                .style(Style::new().w(420.0).h(80.0).rounded(f32::from(theme.tokens.radius(Radius::Lg))))
                                .effect(
                                    "recipe-gradient",
                                    EffectConfig::new().advanced_gradient(
                                        AdvancedGradientConfig::new(GradientShape::Linear {
                                            angle_deg: grad_angle,
                                        })
                                        .stop(StyleColor::Semantic(SemanticColor::Primary), 0.0)
                                        .stop(StyleColor::Semantic(SemanticColor::Accent), grad_mid)
                                        .stop(StyleColor::Semantic(SemanticColor::Info), 1.0),
                                    ),
                                ),
                        )
                        .child(slider_row("recipe-grad-angle", "Angle (deg)", self.recipe_grad_angle.clone(), 0.0, 360.0, None))
                        .child(slider_row("recipe-grad-mid", "Midpoint stop", self.recipe_grad_mid.clone(), 0.05, 0.95, Some(0.01))),
                ),
            )
            .child(
                self.section_framed(
                    "Recipe: Glass Material Editor (live optical preview)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(
                            div()
                                .relative()
                                .w(px(420.0))
                                .h(px(120.0))
                                .child(
                                    PlainBox::new()
                                        .style(Style::new().w(420.0).h(120.0).rounded(10.0))
                                        .effect(
                                            "recipe-glass-bg",
                                            EffectConfig::new().advanced_gradient(
                                                AdvancedGradientConfig::linear(
                                                    35.0,
                                                    StyleColor::Semantic(SemanticColor::Primary),
                                                    StyleColor::Semantic(SemanticColor::Accent),
                                                ),
                                            ),
                                        ),
                                )
                                .child(
                                    div()
                                        .absolute()
                                        .inset_0()
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child(
                                            div()
                                                .px(px(16.0))
                                                .py(px(10.0))
                                                .child("Glass panel".to_string())
                                                .glass(
                                                    "recipe-glass-panel",
                                                    GlassMaterial::frosted()
                                                        .blur(self.recipe_glass_blur.get())
                                                        .refraction(self.recipe_glass_refr.get())
                                                        .thickness(self.recipe_glass_thick.get())
                                                        .chromatic(self.recipe_glass_chroma.get())
                                                        .fresnel(self.recipe_glass_fres.get()),
                                                    theme,
                                                )
                                                .into_any_element(),
                                        ),
                                ),
                        )
                        .child(slider_row("recipe-glass-blur", "Blur radius", self.recipe_glass_blur.clone(), 0.0, 40.0, None))
                        .child(slider_row("recipe-glass-refr", "Refraction", self.recipe_glass_refr.clone(), 0.0, 30.0, None))
                        .child(slider_row("recipe-glass-thick", "Thickness", self.recipe_glass_thick.clone(), 0.0, 40.0, None))
                        .child(slider_row("recipe-glass-chroma", "Chromatic aberration", self.recipe_glass_chroma.clone(), 0.0, 6.0, Some(0.1)))
                        .child(slider_row("recipe-glass-fres", "Fresnel", self.recipe_glass_fres.clone(), 0.0, 1.0, Some(0.05))),
                ),
            )
            .child(
                self.section_framed(
                    "Recipe: Easing Editor (cubic Bézier curve)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(readout(theme, &format!("Easing::cubic_bezier({:.2}, {:.2}, {:.2}, {:.2})", self.recipe_ease_x1.get(), self.recipe_ease_y1.get(), self.recipe_ease_x2.get(), self.recipe_ease_y2.get())))
                        .child(
                            div().w(px(320.0)).child(
                                CanvasView::new()
                                    .theme(theme.clone())
                                    .height(150.0)
                                    .accessible_label("Easing curve")
                                    .paint(move |painter, bounds, _cx| {
                                        let w = f32::from(bounds.size.width);
                                        let h = f32::from(bounds.size.height);
                                        let pad = 12.0;
                                        let plot_w = (w - pad * 2.0).max(1.0);
                                        let plot_h = (h - pad * 2.0).max(1.0);
                                        // Diagonal reference.
                                        painter.line(
                                            Vec2::new(pad, pad + plot_h),
                                            Vec2::new(pad + plot_w, pad),
                                            1.0,
                                            ease_muted,
                                        );
                                        let mut points = Vec::new();
                                        for step in 0..=40 {
                                            #[allow(clippy::cast_precision_loss)] // step is 0..=40, exact in f32
                                            let t = step as f32 / 40.0;
                                            let y = ease.eval(t).clamp(-0.25, 1.25);
                                            points.push(Vec2::new(
                                                pad + t * plot_w,
                                                pad + (1.0 - y) * plot_h,
                                            ));
                                        }
                                        painter.polyline(&points, 2.5, ease_primary);
                                    }),
                            ),
                        )
                        .child(slider_row("recipe-ease-x1", "x1", self.recipe_ease_x1.clone(), 0.0, 1.0, Some(0.01)))
                        .child(slider_row("recipe-ease-y1", "y1", self.recipe_ease_y1.clone(), -0.5, 1.5, Some(0.01)))
                        .child(slider_row("recipe-ease-x2", "x2", self.recipe_ease_x2.clone(), 0.0, 1.0, Some(0.01)))
                        .child(slider_row("recipe-ease-y2", "y2", self.recipe_ease_y2.clone(), -0.5, 1.5, Some(0.01))),
                ),
            )
            .child(
                self.section_framed(
                    "Recipe: Shadow Editor (offset / blur / spread / opacity)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child({
                            let mut shadow = plainui::effects::ShadowConfig::new()
                                .color(StyleColor::Custom(plainui::gpui::Hsla {
                                    h: 0.0,
                                    s: 0.0,
                                    l: 0.0,
                                    a: self.recipe_shadow_opacity.get(),
                                }))
                                .offset(0.0, self.recipe_shadow_off.get())
                                .blur(self.recipe_shadow_blur.get());
                            shadow.spread = self.recipe_shadow_spread.get();
                            div()
                                .flex()
                                .justify_center()
                                .py(px(24.0))
                                .child(
                                    EffectView::new(
                                        "recipe-shadow-card",
                                        div()
                                            .w(px(240.0))
                                            .h(px(90.0))
                                            .rounded(px(10.0))
                                            .bg(theme.colors.get(SemanticColor::Surface))
                                            .flex()
                                            .items_center()
                                            .justify_center()
                                            .child("Shadow preview".to_string())
                                            .into_any_element(),
                                        EffectConfig::new().shadow(shadow),
                                    ),
                                )
                        })
                        .child(slider_row("recipe-shadow-off", "Offset Y", self.recipe_shadow_off.clone(), -10.0, 40.0, None))
                        .child(slider_row("recipe-shadow-blur", "Blur", self.recipe_shadow_blur.clone(), 0.0, 60.0, None))
                        .child(slider_row("recipe-shadow-spread", "Spread", self.recipe_shadow_spread.clone(), -10.0, 30.0, None))
                        .child(slider_row("recipe-shadow-opacity", "Opacity", self.recipe_shadow_opacity.clone(), 0.0, 1.0, Some(0.01))),
                ),
            )
            .child(
                self.section_framed(
                    "Recipe: Theme Builder (accent hue + radius scale + density, scoped)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(theme_preview)
                        .child(slider_row("recipe-theme-hue", "Accent hue", self.recipe_theme_hue.clone(), 0.0, 360.0, None))
                        .child(slider_row("recipe-theme-radius", "Radius scale", self.recipe_theme_radius.clone(), 0.0, 2.0, Some(0.05)))
                        .child(slider_row("recipe-theme-density", "Density scale", self.recipe_theme_density.clone(), 0.5, 2.0, Some(0.05))),
                ),
            )
            .child(
                self.section(
                    "Recipe: Floating Dock (glass pill + icon buttons)",
                    div()
                        .relative()
                        .w(px(520.0))
                        .h(px(150.0))
                        .child(
                            PlainBox::new()
                                .style(Style::new().w(520.0).h(150.0).rounded(10.0))
                                .effect(
                                    "recipe-dock-bg",
                                    EffectConfig::new().advanced_gradient(
                                        AdvancedGradientConfig::linear(
                                            20.0,
                                            StyleColor::Semantic(SemanticColor::Accent),
                                            StyleColor::Semantic(SemanticColor::Primary),
                                        ),
                                    ),
                                ),
                        )
                        .child(
                            div()
                                .absolute()
                                .inset_0()
                                .flex()
                                .items_end()
                                .justify_center()
                                .pb(px(14.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .gap(px(6.0))
                                        .p(px(8.0))
                                        .rounded(px(24.0))
                                        .child(dock_button("dock-home", plainui::icons::IconKind::Home, "Home"))
                                        .child(dock_button("dock-search", plainui::icons::IconKind::Search, "Search"))
                                        .child(dock_button("dock-heart", plainui::icons::IconKind::Heart, "Favorites"))
                                        .child(dock_button("dock-star", plainui::icons::IconKind::Star, "Starred"))
                                        .child(dock_button("dock-settings", plainui::icons::IconKind::Settings, "Settings"))
                                        .into_any_element()
                                        .glass("recipe-dock", GlassMaterial::frosted(), theme)
                                        .into_any_element(),
                                ),
                        ),
                ),
            )
            .child(
                self.section_framed(
                    "Recipe: Radial Menu (center trigger + satellites on a circle)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(note(theme, "Click the center trigger to open/close; satellites are plain IconButtons (Tab into them, Enter/Space activates), and Escape closes while the trigger is focused."))
                        .child({
                            // Geometry: satellites sit on a circle of
                            // `radius` around the stage center, one per
                            // index at angle -90deg + i * 360deg / n.
                            const CENTER: f32 = 140.0;
                            const RADIUS: f32 = 84.0;
                            const SATELLITE: f32 = 40.0;
                            const TRIGGER: f32 = 48.0;
                            let open = self.recipe_radial_open;
                            let mut stage = div()
                                .relative()
                                .w(px(CENTER * 2.0))
                                .h(px(CENTER * 2.0))
                                .child(
                                    PlainBox::new()
                                        .style(Style::new().w(CENTER * 2.0).h(CENTER * 2.0).rounded(10.0))
                                        .effect(
                                            "recipe-radial-bg",
                                            EffectConfig::new().advanced_gradient(
                                                AdvancedGradientConfig::linear(
                                                    20.0,
                                                    StyleColor::Semantic(SemanticColor::Accent),
                                                    StyleColor::Semantic(SemanticColor::Primary),
                                                ),
                                            ),
                                        ),
                                );
                            if open {
                                let satellites = [
                                    ("radial-home", "radial-home-glass", plainui::icons::IconKind::Home, "Home"),
                                    ("radial-search", "radial-search-glass", plainui::icons::IconKind::Search, "Search"),
                                    ("radial-heart", "radial-heart-glass", plainui::icons::IconKind::Heart, "Favorites"),
                                    ("radial-star", "radial-star-glass", plainui::icons::IconKind::Star, "Starred"),
                                    ("radial-bell", "radial-bell-glass", plainui::icons::IconKind::Bell, "Alerts"),
                                    ("radial-settings", "radial-settings-glass", plainui::icons::IconKind::Settings, "Settings"),
                                ];
                                #[allow(clippy::cast_precision_loss)] // 6 satellites, exact in f32
                                let count = satellites.len() as f32;
                                for (index, (id, glass_id, kind, label)) in satellites.into_iter().enumerate() {
                                    let weak = weak_recipe.clone();
                                    #[allow(clippy::cast_precision_loss)] // index < 6 satellites, exact in f32
                                    let angle = -std::f32::consts::FRAC_PI_2
                                        + index as f32 * std::f32::consts::TAU / count;
                                    let x = CENTER + RADIUS * angle.cos() - SATELLITE / 2.0;
                                    let y = CENTER + RADIUS * angle.sin() - SATELLITE / 2.0;
                                    stage = stage.child(
                                        div()
                                            .absolute()
                                            .top(px(y))
                                            .left(px(x))
                                            .child(
                                                IconButton::new(id, Icon::new(kind))
                                                    .label(label)
                                                    .accessible_label(label)
                                                    .on_click(move |_event, _window, app| {
                                                        let _ = weak.update(app, |this, cx| {
                                                            this.recipe_radial_open = false;
                                                            this.last_event = format!("Radial menu: {label}");
                                                            cx.notify();
                                                        });
                                                    }),
                                            )
                                            .into_any_element()
                                            .glass(glass_id, GlassMaterial::frosted(), theme)
                                            .into_any_element(),
                                    );
                                }
                            }
                            let weak = weak_recipe.clone();
                            let weak_escape = weak_recipe.clone();
                            stage.child(
                                div()
                                    .absolute()
                                    .top(px(CENTER - TRIGGER / 2.0))
                                    .left(px(CENTER - TRIGGER / 2.0))
                                    .child(
                                        IconButton::new(
                                            "radial-trigger",
                                            Icon::new(if open {
                                                plainui::icons::IconKind::X
                                            } else {
                                                plainui::icons::IconKind::Plus
                                            }),
                                        )
                                        .label(if open { "Close radial menu" } else { "Open radial menu" })
                                        .accessible_label(if open { "Close radial menu" } else { "Open radial menu" })
                                        .focus_handle(self.tooltip_focus.clone())
                                        .on_click(move |_event, _window, app| {
                                            let _ = weak.update(app, |this, cx| {
                                                this.recipe_radial_open = !this.recipe_radial_open;
                                                this.last_event = format!(
                                                    "Radial menu: {}",
                                                    if this.recipe_radial_open { "opened" } else { "closed" }
                                                );
                                                cx.notify();
                                            });
                                        })
                                        .on_key_down(move |event, _window, app| {
                                            if event.keystroke.key == "escape" {
                                                let _ = weak_escape.update(app, |this, cx| {
                                                    this.recipe_radial_open = false;
                                                    this.last_event = "Radial menu: closed (Escape)".to_string();
                                                    cx.notify();
                                                });
                                            }
                                        }),
                                    )
                                    .into_any_element()
                                    .glass("radial-trigger-glass", GlassMaterial::frosted(), theme)
                                    .into_any_element(),
                            )
                        }),
                ),
            )
            .child(self.section(
                "Recipe: Node Editor (draggable nodes + canvas edges)",
                {
                    let nodes_snapshot: Vec<(f32, f32, String)> =
                        self.recipe_nodes.borrow().clone();
                    let weak_drag = Self::weak(cx);
                    let weak_move = weak_recipe.clone();
                    let weak_up = weak_recipe.clone();
                    let node_drag = self.recipe_node_drag.clone();
                    let edge_color = theme.colors.get(SemanticColor::MutedForeground);
                    let mut stage = div()
                        .relative()
                        .w(px(560.0)).max_w_full()
                        .h(px(300.0))
                        .rounded_token(&theme.tokens, Radius::Xl)
                        .bg(theme.colors.get(SemanticColor::Muted))
                        .on_mouse_move(move |event, _window, app| {
                            let drag = node_drag.borrow_mut();
                            if let Some((ix, dx, dy)) = *drag {
                                let pos = event.position;
                                let _ = weak_move.update(app, |this, cx| {
                                    let mut nodes = this.recipe_nodes.borrow_mut();
                                    if let Some(node) = nodes.get_mut(ix) {
                                        node.0 = (f32::from(pos.x) - dx).clamp(0.0, 450.0);
                                        node.1 = (f32::from(pos.y) - dy).clamp(0.0, 256.0);
                                    }
                                    cx.notify();
                                });
                            }
                        })
                        .on_mouse_up(
                            MouseButton::Left,
                            move |_event, _window, app| {
                                let _ = weak_up.update(app, |this, cx| {
                                    *this.recipe_node_drag.borrow_mut() = None;
                                    cx.notify();
                                });
                            },
                        );
                    // Edges underlay (canvas, same coordinate space).
                    let edges: Vec<((f32, f32), (f32, f32))> = [(0usize, 1usize), (1, 2)]
                        .iter()
                        .filter_map(|&(a, b)| {
                            let pa = nodes_snapshot.get(a)?;
                            let pb = nodes_snapshot.get(b)?;
                            Some((
                                (pa.0 + 55.0, pa.1 + 22.0),
                                (pb.0 + 55.0, pb.1 + 22.0),
                            ))
                        })
                        .collect();
                    stage = stage.child(
                        div().absolute().inset_0().child(
                            CanvasView::new()
                                .theme(theme.clone())
                                .height(300.0)
                                .paint(move |painter, _bounds, _cx| {
                                    for (a, b) in &edges {
                                        painter.line(
                                            Vec2::new(a.0, a.1),
                                            Vec2::new(b.0, b.1),
                                            2.0,
                                            edge_color,
                                        );
                                    }
                                }),
                        ),
                    );
                    for (ix, (x, y, label)) in nodes_snapshot.iter().enumerate() {
                        let label = label.clone();
                        let weak_down = weak_drag.clone();
                        let drag_cell = self.recipe_node_drag.clone();
                        let node_x = *x;
                        let node_y = *y;
                        stage = stage.child(
                            div()
                                .id(plainui::gpui::ElementId::Name(
                                    format!("recipe-node-{label}").into(),
                                ))
                                .absolute()
                                .left(px(*x))
                                .top(px(*y))
                                .w(px(110.0))
                                .h(px(44.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded(px(10.0))
                                .border_1()
                                .border_color(theme.colors.get(SemanticColor::Border))
                                .bg(theme.colors.get(SemanticColor::SurfaceElevated))
                                .text_color(
                                    theme.colors.get(SemanticColor::SurfaceElevatedForeground),
                                )
                                .child(label.clone())
                                .on_mouse_down(
                                    MouseButton::Left,
                                    move |event, _window, app| {
                                        let pos = event.position;
                                        *drag_cell.borrow_mut() = Some((
                                            ix,
                                            f32::from(pos.x) - node_x,
                                            f32::from(pos.y) - node_y,
                                        ));
                                        let _ = weak_down.update(app, |this, cx| {
                                            this.last_event =
                                                format!("Node editor: drag {label}");
                                            cx.notify();
                                        });
                                    },
                                ),
                        );
                    }
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(stage)
                        .child(note(
                            theme,
                            "Drag any node: edges repaint from node centers (CanvasView underlay). Pointer Capture multi-target sessions remain future work — this recipe uses stage-level mouse tracking over public events only.",
                        ))
                },
            ))
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn connected_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak = Self::weak(cx);
        let log_open = |label: &'static str| {
            let weak = weak.clone();
            move |open: bool, _window: &mut plainui::gpui::Window, app: &mut plainui::gpui::App| {
                let _ = weak.update(app, |this, cx| {
                    this.last_event =
                        format!("{label}: menu {}", if open { "opened" } else { "closed" });
                    cx.notify();
                });
            }
        };

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(self.section_framed(
                "SplitButton: one outer shape, square junction",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(
                        theme,
                        "// Main segment Join::First + chevron segment Join::Last,
// both from the shared button core (ConnectedGeometry):
// outer corners rounded, junction corners exactly 0,
// borders overlap by exactly 1px (shared border).",
                    ))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(
                                SplitButton::new(
                                    Button::with_id("conn-split-sm", "Small")
                                        .size(ButtonSize::Sm)
                                        .variant(ButtonVariant::Secondary),
                                    false,
                                )
                                .on_open_change(log_open("Small split")),
                            )
                            .child(
                                SplitButton::new(
                                    Button::with_id("conn-split-md", "Save as"),
                                    false,
                                )
                                .on_open_change(log_open("Save-as split")),
                            )
                            .child(
                                SplitButton::new(
                                    Button::with_id("conn-split-lg", "Deploy")
                                        .size(ButtonSize::Lg)
                                        .variant(ButtonVariant::Destructive),
                                    false,
                                )
                                .on_open_change(log_open("Deploy split")),
                            )
                            .child(
                                SplitButton::new(
                                    Button::with_id("conn-split-off", "Disabled")
                                        .disabled(true),
                                    false,
                                ),
                            ),
                    )
                    .child(note(
                        theme,
                        "The chevron is a joined button-core segment with an Icon Engine glyph — not a standalone rounded icon button. No notches, no double border at the junction; hover/active stay per-segment.",
                    )),
            ))
            .child(self.section_framed(
                "ButtonGroup: horizontal and vertical",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(6.0))
                            .child(ButtonGroup::new(vec![
                                Button::with_id("conn-grp-a", "Left").variant(ButtonVariant::Outline),
                                Button::with_id("conn-grp-b", "Center").variant(ButtonVariant::Outline),
                                Button::with_id("conn-grp-c", "Right").variant(ButtonVariant::Outline),
                            ]))
                            .child(
                                ButtonGroup::new(vec![
                                    Button::with_id("conn-grp-t", "Top").variant(ButtonVariant::Soft),
                                    Button::with_id("conn-grp-m", "Middle").variant(ButtonVariant::Soft),
                                    Button::with_id("conn-grp-b2", "Bottom").variant(ButtonVariant::Soft),
                                ])
                                .vertical(true),
                            ),
                    )
                    .child(note(
                        theme,
                        "Vertical groups square top/bottom junction corners and overlap on the top margin — orientation is part of the geometry, not an afterthought.",
                    )),
            ))
            .child(self.section_framed(
                "Radius tokens flow through the junction",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(ButtonGroup::new(vec![
                                Button::with_id("conn-r-none-a", "None").radius_token(Radius::None),
                                Button::with_id("conn-r-none-b", "radius").radius_token(Radius::None),
                            ]))
                            .child(ButtonGroup::new(vec![
                                Button::with_id("conn-r-xl-a", "2XL").radius_token(Radius::TwoXl),
                                Button::with_id("conn-r-xl-b", "radius").radius_token(Radius::TwoXl),
                            ])),
                    )
                    .child(note(
                        theme,
                        "Outer radius comes from the size/radius token (and plainui.toml [radius] overrides); junction corners stay exactly zero regardless. ConnectedGeometry is public (plainui::connected) for custom grouped controls.",
                    )),
            ))
    }
}
