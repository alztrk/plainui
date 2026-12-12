//! Showcase components_navigation pages (grouped by category; see `pages/mod.rs`).

use crate::app::Showcase;
use plainui::gpui::{Context, Div, ParentElement, Styled, div};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{LineHeight, TextSize, Weight};

impl Showcase {
    #[allow(clippy::too_many_lines)] // declarative page composition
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
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Single-open",
                    self.preview(
                        Accordion::uncontrolled("acc-main", self.accordion_handle.clone())
                            .theme(theme.clone())
                            .on_change(move |indices, _w, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.last_event =
                                        format!("Accordion open indices: {indices:?}");
                                    cx.notify();
                                });
                            })
                            .item(AccordionItem::new(
                                "acc-shipping",
                                "First item",
                                body("Content for the first accordion item."),
                            ))
                            .item(AccordionItem::new(
                                "acc-returns",
                                "Second item",
                                body("Content for the second accordion item."),
                            ))
                            .item(
                                AccordionItem::new(
                                    "acc-warranty",
                                    "Disabled item",
                                    body("This section is disabled in the demo."),
                                )
                                .disabled(true),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Multi-open",
                    self.preview(
                        Accordion::uncontrolled("acc-multi", self.multi_accordion.clone())
                            .theme(theme.clone())
                            .mode(AccordionMode::Multiple)
                            .on_change({
                                let weak_multi = Self::weak(cx);
                                move |indices, _window, app| {
                                    let _ = weak_multi.update(app, |this, cx| {
                                        this.last_event =
                                            format!("Multi accordion open: {indices:?}");
                                        cx.notify();
                                    });
                                }
                            })
                            .item(AccordionItem::new(
                                "acc-multi-a",
                                "First item",
                                body("Other items can stay open."),
                            ))
                            .item(AccordionItem::new(
                                "acc-multi-b",
                                "Second item",
                                body("Second section."),
                            )),
                    ),
                ),
            )
            .child(
                self.section(
                    "Collapsible",
                    self.preview(
                        Collapsible::uncontrolled(
                            "collapsible-demo",
                            "Details",
                            self.collapsible_handle.clone(),
                        )
                        .theme(theme.clone())
                        .child(body("Collapsible content."))
                        .on_toggle(move |open, _w, app| {
                            let _ = weak_col.update(app, |this, cx| {
                                this.last_event = format!(
                                    "Collapsible: {}",
                                    if open { "expanded" } else { "collapsed" }
                                );
                                cx.notify();
                            });
                        }),
                    ),
                ),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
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
            .gap(theme.tokens.spacing(6.0))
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
            .child(
                self.section(
                    "Breadcrumb",
                    self.preview(
                        Breadcrumb::new()
                            .item(BreadcrumbItem::new("Home"))
                            .item(BreadcrumbItem::new("Library"))
                            .item(BreadcrumbItem::current("PlainUI")),
                    ),
                ),
            )
            .child(self.section(
                "Pagination",
                self.preview(Pagination::new(10, self.pagination_current).on_change({
                    let weak_page = Self::weak(cx);
                    move |page, _w, app| {
                        let _ = weak_page.update(app, |this, cx| {
                            this.pagination_current = page;
                            cx.notify();
                        });
                    }
                })),
            ))
            .child(
                self.section(
                    "Stepper",
                    self.preview(
                        Stepper::new(1)
                            .step(Step::new("Cart"))
                            .step(Step::new("Shipping"))
                            .step(Step::new("Payment")),
                    ),
                ),
            )
    }
}
