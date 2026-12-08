//! Showcase components_navigation pages (grouped by category; see `pages/mod.rs`).

use crate::app::Showcase;
use plainui::gpui::{Context, Div, ParentElement, Styled, div, prelude::*};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{LineHeight, TextSize, Weight};

impl Showcase {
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
}
