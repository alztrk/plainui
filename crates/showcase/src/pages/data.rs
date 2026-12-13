//! Showcase data pages (grouped by category; see `pages/mod.rs`).

use super::helpers::caption;
use crate::app::Showcase;
use plainui::gpui::{
    Context, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{LineHeight, Radius, TextSize, Weight};

impl Showcase {
    pub(crate) fn scrollbar_example(&self) -> Div {
        let scroll = &self.docs.example_scroll;
        let rows = (1..=24).map(|n| div().py_2().child(format!("Item {n}")));
        self.preview(
            div()
                .flex()
                .h(px(180.0))
                .child(
                    div()
                        .id("scroll-example")
                        .flex_1()
                        .overflow_y_scroll()
                        .track_scroll(scroll)
                        .children(rows),
                )
                .child(
                    Scrollbar::vertical("scroll-example-bar", scroll.clone())
                        .visibility(ScrollbarVisibility::Always),
                ),
        )
    }
    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn dragdrop_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let target_border = theme.colors.get(SemanticColor::Border);
        let target_surface = theme.colors.get(SemanticColor::Surface);
        let weak_basket = Self::weak(cx);
        let weak_fav = Self::weak(cx);
        let session = self.dnd_session.clone();
        let mut sources = div().flex().flex_col().gap(theme.tokens.spacing(2.0));
        for (id, label) in [
            ("dnd-item-a", "A item"),
            ("dnd-item-b", "B item"),
            ("dnd-item-c", "C item"),
            ("dnd-item-d", "D item"),
            ("dnd-item-e", "E item"),
        ] {
            let chip = div()
                .px(theme.tokens.spacing(4.0))
                .py(theme.tokens.spacing(2.0))
                .rounded_token(&theme.tokens, Radius::Md)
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
                    .w_full()
                    .min_h(px(148.0))
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(1.0))
                    .p(theme.tokens.spacing(3.0))
                    .border_1()
                    .border_color(target_border)
                    .rounded_token(&theme.tokens, Radius::Md)
                    .bg(target_surface)
                    .text_theme(&theme, SemanticColor::Foreground)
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
                            .child("No items".to_string()),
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
            .child(target_body("All items", &self.dnd_basket))
            .on_drop(move |payload, _window, app| {
                basket_items.borrow_mut().push(payload.clone());
                let _ = weak_basket.update(app, |this, cx| {
                    this.last_event = format!("Dropped {payload} into All items");
                    cx.notify();
                });
            });
        let fav_items = self.dnd_favorites.clone();
        let favorites = DropTarget::new("dnd-favorites", "favorites", session.clone())
            .theme(theme.clone())
            .accept(|name: &String| name.starts_with('C'))
            .child(target_body("C items", &self.dnd_favorites))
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
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Drag chips to a target",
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
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn virtualization_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let row_foreground = theme.colors.get(SemanticColor::Foreground);
        let row_border = theme.colors.get(SemanticColor::Border);
        let weak_sort = Self::weak(cx);
        let weak_select = Self::weak(cx);
        let scroll_jump = self.virtual_scroll.clone();
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Fixed virtual list",
                    self.preview(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(2.0))
                            .child(
                                div()
                                    .w(px(340.0))
                                    .h(px(220.0))
                                    .flex()
                                    .gap(theme.tokens.spacing(2.0))
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w(px(0.0))
                                            .h_full()
                                            .flex()
                                            .flex_col()
                                            .child(
                                                VirtualList::new("virt-fixed", 10_000, 36.0)
                                                    .scroll_handle(self.virtual_scroll.clone())
                                                    .accessible_label("Virtual rows")
                                                    .item(move |ix, _window, _cx| {
                                                        div()
                                                            .w_full()
                                                            .h(px(36.0))
                                                            .flex()
                                                            .items_center()
                                                            .px(px(12.0))
                                                            .border_b_1()
                                                            .border_color(row_border)
                                                            .text_color(row_foreground)
                                                            .child(format!("Row {ix}"))
                                                            .into_any_element()
                                                    }),
                                            ),
                                    )
                                    .child(
                                        Scrollbar::vertical_uniform(
                                            "fixed-list-bar",
                                            &self.virtual_scroll,
                                        )
                                        .tab_focus(true),
                                    ),
                            )
                            .child(Button::with_id("virt-jump", "Go to row 5000").on_click(
                                move |_event, window, _cx| {
                                    scroll_virtual_list_to(
                                        &scroll_jump,
                                        5_000,
                                        VirtualAlign::Center,
                                    );
                                    window.refresh();
                                },
                            )),
                    ),
                ),
            )
            .child(
                self.section(
                    "Variable-height list",
                    self.preview(
                        div()
                            .w(px(340.0))
                            .h(px(220.0))
                            .flex()
                            .gap(theme.tokens.spacing(2.0))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .h_full()
                                    .flex()
                                    .flex_col()
                                    .child(
                                        VariableVirtualList::new(self.variable_state.clone())
                                            .accessible_label("Variable rows")
                                            .item(move |ix, _window, _cx| {
                                                let height = match ix % 3 {
                                                    0 => 56.0,
                                                    1 => 28.0,
                                                    _ => 42.0,
                                                };
                                                div()
                                                    .w_full()
                                                    .h(px(height))
                                                    .flex()
                                                    .items_center()
                                                    .px(px(12.0))
                                                    .border_b_1()
                                                    .border_color(row_border)
                                                    .text_color(row_foreground)
                                                    .child(format!(
                                                        "Variable row {ix} ({height:.0}px)"
                                                    ))
                                                    .into_any_element()
                                            }),
                                    ),
                            )
                            .child(
                                Scrollbar::vertical_list(
                                    "variable-list-bar",
                                    self.variable_state.clone(),
                                )
                                .tab_focus(true),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Sortable data grid",
                    self.preview(
                        div()
                            .w_full()
                            .max_w(px(480.0))
                            .h(px(280.0))
                            .flex()
                            .flex_col()
                            .child(
                                DataGrid::new(
                                    "grid-demo",
                                    vec![
                                        DataColumn::new("Item", 170.0).sortable(true),
                                        DataColumn::new("Type", 190.0).sortable(true),
                                        DataColumn::new("Value", 100.0)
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
                                .on_select(
                                    move |row, _window, app| {
                                        let _ = weak_select.update(app, |this, cx| {
                                            this.grid_selected = Some(row);
                                            this.last_event = format!("Grid row {row} selected");
                                            cx.notify();
                                        });
                                    },
                                ),
                            ),
                    ),
                ),
            )
            .child(self.section(
                "List view",
                self.preview(div().w(px(320.0)).h(px(180.0)).flex().flex_col().child(
                    ListView::uncontrolled(
                        "listview-demo",
                        vec![
                            "Alpha".to_string(),
                            "Beta".to_string(),
                            "Gamma".to_string(),
                            "Delta".to_string(),
                        ],
                        self.listview_handle.clone(),
                    ),
                )),
            ))
            .child(self.section(
                "Tree view",
                self.preview(div().w(px(320.0)).h(px(180.0)).flex().flex_col().child(
                    TreeView::uncontrolled(
                        "tree-demo",
                        self.treeview_handle.clone(),
                        vec![
                            TreeItem::new("alpha", "Alpha"),
                            TreeItem::new("beta", "Beta"),
                            TreeItem::new("gamma", "Gamma"),
                        ],
                    ),
                )),
            ))
            .child(self.section(
                "Property grid",
                self.preview(div().w_full().max_w(px(360.0)).child(PropertyGrid::new(
                    "props-demo",
                    vec![
                        PropertyRow::new("Name", PropertyValue::text("Ada")),
                        PropertyRow::new("Active", PropertyValue::bool(true)),
                        PropertyRow::new(
                            "Volume",
                            PropertyValue::Number {
                                value: 40.0,
                                min: 0.0,
                                max: 100.0,
                                step: Some(5.0),
                            },
                        ),
                    ],
                ))),
            ))
            .child(
                self.section(
                    "Kanban board",
                    self.preview(
                        div()
                            .w_full()
                            .max_w(px(560.0))
                            .h(px(240.0))
                            .flex()
                            .flex_col()
                            .child(Kanban::new(
                                "kanban-demo",
                                vec![
                                    KanbanColumn::new("todo", "To do").cards(vec![
                                        KanbanCard::new("c1", "Write docs"),
                                        KanbanCard::new("c2", "Ship it"),
                                    ]),
                                    KanbanColumn::new("done", "Done")
                                        .cards(vec![KanbanCard::new("c3", "Plan the release")]),
                                ],
                            )),
                    ),
                ),
            )
            .child(self.section(
                "Data table (paged)",
                self.preview(div().w_full().max_w(px(480.0)).child(DataTable::new(
                    "datatable-demo",
                    vec![DataTableColumn::new("Item"), DataTableColumn::new("Type")],
                    vec![
                        vec!["Row 1".to_string(), "Text".to_string()],
                        vec!["Row 2".to_string(), "Number".to_string()],
                        vec!["Row 3".to_string(), "Boolean".to_string()],
                    ],
                ))),
            ))
            .child(self.section(
                "Table",
                self.preview(div().w_full().max_w(px(480.0)).child(Table::new(
                    "table-demo",
                    vec![TableColumn::new("Item"), TableColumn::new("Type")],
                    vec![
                        vec!["Row 1".to_string(), "Text".to_string()],
                        vec!["Row 2".to_string(), "Number".to_string()],
                        vec!["Row 3".to_string(), "Boolean".to_string()],
                    ],
                ))),
            ))
    }

    pub(crate) fn charts_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let days: Vec<String> = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
            .iter()
            .map(std::string::ToString::to_string)
            .collect();
        let months: Vec<String> = ["Jan", "Feb", "Mar", "Apr", "May", "Jun"]
            .iter()
            .map(std::string::ToString::to_string)
            .collect();
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Bars",
                    self.preview(
                        div().w_full().max_w(px(520.0)).child(
                            Chart::new("chart-bars", ChartKind::Bars)
                                .theme(theme.clone())
                                .title("Grouped bars")
                                .categories(days)
                                .add_series(
                                    "Series A",
                                    vec![42.0, 55.0, 48.0, 61.0, 74.0, 39.0, 52.0],
                                )
                                .add_series(
                                    "Series B",
                                    vec![18.0, 24.0, 31.0, 27.0, 36.0, 22.0, 29.0],
                                ),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Lines",
                    self.preview(
                        div().w_full().max_w(px(520.0)).child(
                            Chart::new("chart-lines", ChartKind::Lines)
                                .theme(theme.clone())
                                .title("Line series")
                                .categories(months.clone())
                                .add_series("Series A", vec![10.0, 14.0, 13.0, 19.0, 24.0, 22.0])
                                .add_series("Series B", vec![16.0, 18.0, 23.0, 27.0, 33.0, 31.0]),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Area",
                    self.preview(
                        div().w_full().max_w(px(520.0)).child(
                            Chart::new("chart-area", ChartKind::Area)
                                .theme(theme.clone())
                                .title("Area series")
                                .categories(months.clone())
                                .add_series("Used", vec![4.0, 7.0, 6.0, 11.0, 15.0, 19.0]),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Pie",
                    self.preview(
                        div().w_full().max_w(px(360.0)).child(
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

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn sparkline_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let rising = [12.0, 16.0, 14.0, 21.0, 19.0, 28.0, 34.0];
        let falling = [36.0, 31.0, 33.0, 25.0, 22.0, 17.0, 11.0];
        let flat = [24.0, 24.0, 24.0, 24.0, 24.0];
        let mixed_bars = [-8.0, 4.0, 12.0, -3.0, 18.0, 9.0, -5.0, 15.0];
        let non_finite = [
            10.0,
            f64::NAN,
            18.0,
            f64::INFINITY,
            14.0,
            f64::NEG_INFINITY,
            26.0,
        ];

        let tile = |label: &'static str, spark: Sparkline| {
            let summary = spark.accessible_summary();
            div()
                .flex()
                .flex_col()
                .gap(theme.tokens.spacing(1.5))
                .p(theme.tokens.spacing(3.0))
                .rounded_token(&theme.tokens, Radius::Md)
                .border_1()
                .border_color(theme.colors.get(SemanticColor::Border))
                .bg(theme.colors.get(SemanticColor::Surface))
                .child(caption(&theme, label))
                .child(spark)
                .child(
                    div()
                        .max_w(px(210.0))
                        .typography_token(
                            &theme.tokens,
                            TextSize::Xs,
                            Weight::Normal,
                            LineHeight::Snug,
                        )
                        .text_theme(&theme, SemanticColor::MutedForeground)
                        .child(summary),
                )
        };

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Styles (Line, Area, Bar)",
                    self.preview(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(tile(
                                "Line",
                                Sparkline::from_slice(&rising)
                                    .theme(theme.clone())
                                    .line()
                                    .size(140.0, 36.0)
                                    .accessible_label("Requests line"),
                            ))
                            .child(tile(
                                "Area",
                                Sparkline::from_slice(&rising)
                                    .theme(theme.clone())
                                    .area()
                                    .size(140.0, 36.0)
                                    .accessible_label("Requests area"),
                            ))
                            .child(tile(
                                "Bar",
                                Sparkline::from_slice(&rising)
                                    .theme(theme.clone())
                                    .bar()
                                    .size(140.0, 36.0)
                                    .accessible_label("Requests bar"),
                            )),
                    ),
                ),
            )
            .child(
                self.section(
                    "Semantic trend colours",
                    self.preview(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(tile(
                                "Rising (Success)",
                                Sparkline::from_slice(&rising)
                                    .theme(theme.clone())
                                    .area()
                                    .trend_colored(true)
                                    .show_last_marker(true)
                                    .size(140.0, 36.0)
                                    .accessible_label("Throughput"),
                            ))
                            .child(tile(
                                "Falling (Destructive)",
                                Sparkline::from_slice(&falling)
                                    .theme(theme.clone())
                                    .area()
                                    .trend_colored(true)
                                    .show_last_marker(true)
                                    .size(140.0, 36.0)
                                    .accessible_label("Queue depth"),
                            ))
                            .child(tile(
                                "Flat (Muted)",
                                Sparkline::from_slice(&flat)
                                    .theme(theme.clone())
                                    .line()
                                    .trend_colored(true)
                                    .show_last_marker(true)
                                    .size(140.0, 36.0)
                                    .accessible_label("Baseline load"),
                            )),
                    ),
                ),
            )
            .child(
                self.section(
                    "Markers & reference baselines",
                    self.preview(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(tile(
                                "Min / Max / Last + Mean",
                                Sparkline::from_slice(&[18.0, 9.0, 24.0, 38.0, 21.0, 31.0, 27.0])
                                    .theme(theme.clone())
                                    .line()
                                    .markers(SparklineMarkers::all())
                                    .baseline(SparklineBaseline::Mean)
                                    .size(150.0, 40.0)
                                    .accessible_label("CPU usage"),
                            ))
                            .child(tile(
                                "Area + Median baseline",
                                Sparkline::from_slice(&[14.0, 29.0, 22.0, 19.0, 41.0, 35.0])
                                    .theme(theme.clone())
                                    .area()
                                    .semantic_color(SemanticColor::Accent)
                                    .markers(SparklineMarkers::extrema())
                                    .baseline(SparklineBaseline::Median)
                                    .size(150.0, 40.0)
                                    .accessible_label("Memory"),
                            ))
                            .child(tile(
                                "Signed bars + Zero line",
                                Sparkline::from_slice(&mixed_bars)
                                    .theme(theme.clone())
                                    .bar()
                                    .trend_colored(true)
                                    .baseline(SparklineBaseline::Zero)
                                    .size(150.0, 40.0)
                                    .accessible_label("Net delta"),
                            )),
                    ),
                ),
            )
            .child(
                self.section(
                    "Density tokens",
                    self.preview(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_end()
                            .gap(theme.tokens.spacing(4.0))
                            .child(tile(
                                "Compact",
                                Sparkline::from_slice(&rising)
                                    .theme(theme.clone())
                                    .density(plainui::theme::Density::Compact)
                                    .area()
                                    .show_last_marker(true)
                                    .accessible_label("Compact density"),
                            ))
                            .child(tile(
                                "Comfortable",
                                Sparkline::from_slice(&rising)
                                    .theme(theme.clone())
                                    .density(plainui::theme::Density::Comfortable)
                                    .area()
                                    .show_last_marker(true)
                                    .accessible_label("Comfortable density"),
                            ))
                            .child(tile(
                                "Spacious",
                                Sparkline::from_slice(&rising)
                                    .theme(theme.clone())
                                    .density(plainui::theme::Density::Spacious)
                                    .area()
                                    .show_last_marker(true)
                                    .accessible_label("Spacious density"),
                            )),
                    ),
                ),
            )
            .child(
                self.section(
                    "Edge cases (empty, single point, flat, non-finite)",
                    self.preview(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(tile(
                                "Empty series",
                                Sparkline::from_slice(&[])
                                    .theme(theme.clone())
                                    .size(130.0, 34.0)
                                    .accessible_label("Empty"),
                            ))
                            .child(tile(
                                "Single point (Line)",
                                Sparkline::from_slice(&[42.0])
                                    .theme(theme.clone())
                                    .line()
                                    .size(130.0, 34.0)
                                    .accessible_label("Single line"),
                            ))
                            .child(tile(
                                "Single point (Bar)",
                                Sparkline::from_slice(&[42.0])
                                    .theme(theme.clone())
                                    .bar()
                                    .size(130.0, 34.0)
                                    .accessible_label("Single bar"),
                            ))
                            .child(tile(
                                "Flat series (Area)",
                                Sparkline::from_slice(&flat)
                                    .theme(theme.clone())
                                    .area()
                                    .size(130.0, 34.0)
                                    .accessible_label("Flat area"),
                            ))
                            .child(tile(
                                "Non-finite sanitized",
                                Sparkline::from_slice(&non_finite)
                                    .theme(theme.clone())
                                    .line()
                                    .markers(SparklineMarkers::all())
                                    .reduced_motion(true)
                                    .size(130.0, 34.0)
                                    .accessible_label("Sanitized"),
                            )),
                    ),
                ),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn canvas_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let primary = theme.colors.primary;
        let accent = theme.colors.get(SemanticColor::Accent);
        let muted = theme.colors.get(SemanticColor::MutedForeground);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Polygon and ring",
                    self.preview(
                        div().w_full().max_w(px(420.0)).child(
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
                                        #[allow(clippy::cast_precision_loss)]
                                        // step is 0..10, exact in f32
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
                    "Bezier wave",
                    self.preview(
                        div().w_full().max_w(px(520.0)).child(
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
                    "Arc gauge",
                    self.preview(
                        div().w_full().max_w(px(420.0)).child(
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
                                        #[allow(clippy::cast_precision_loss)]
                                        // tick is 0..=4, exact in f32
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

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn scroll_area_page(&self) -> Div {
        let theme = &self.theme;
        let make_tall = || {
            let tall_rows: Vec<Div> = (0..24)
                .map(|i| {
                    div()
                        .typography_token(
                            &theme.tokens,
                            TextSize::Sm,
                            Weight::Normal,
                            LineHeight::Normal,
                        )
                        .text_theme(theme, SemanticColor::Foreground)
                        .child(format!("Row {i}"))
                })
                .collect();
            div()
                .flex()
                .flex_col()
                .gap(theme.tokens.spacing(1.0))
                .p(theme.tokens.spacing(3.0))
                .children(tall_rows)
        };
        let make_wide = || {
            div()
                .w(px(640.0))
                .h(px(120.0))
                .flex()
                .items_center()
                .justify_center()
                .child("Wide content (640px) — horizontal scrolling")
        };

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Automatic",
                    self.preview(
                        div().w_full().max_w(px(360.0)).h(px(180.0)).child(
                            ScrollArea::new("showcase-scroll-classic")
                                .theme(theme.clone())
                                .max_width(px(360.0))
                                .max_height(px(180.0))
                                .child(make_tall()),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Overlay scrollbar",
                    self.preview(
                        div().w_full().max_w(px(360.0)).h(px(180.0)).child(
                            ScrollArea::new("showcase-scroll-overlay")
                                .theme(theme.clone())
                                .max_width(px(360.0))
                                .max_height(px(180.0))
                                .scrollbar_style(ScrollbarStyle::Overlay)
                                .child(make_tall()),
                        ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Visibility",
                    self.preview(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(
                                div()
                                    .w(px(280.0))
                                    .flex()
                                    .flex_col()
                                    .gap(theme.tokens.spacing(2.0))
                                    .child(caption(theme, "Always"))
                                    .child(
                                        div().w(px(280.0)).h(px(140.0)).child(
                                            ScrollArea::new("showcase-scroll-always")
                                                .theme(theme.clone())
                                                .max_width(px(280.0))
                                                .max_height(px(140.0))
                                                .scrollbar_visibility(ScrollbarVisibility::Always)
                                                .child(
                                                    div()
                                                        .p(theme.tokens.spacing(3.0))
                                                        .child("Short content"),
                                                ),
                                        ),
                                    ),
                            )
                            .child(
                                div()
                                    .w(px(280.0))
                                    .flex()
                                    .flex_col()
                                    .gap(theme.tokens.spacing(2.0))
                                    .child(caption(theme, "Auto-hide"))
                                    .child(
                                        div().w(px(280.0)).h(px(140.0)).child(
                                            ScrollArea::new("showcase-scroll-autohide")
                                                .theme(theme.clone())
                                                .max_width(px(280.0))
                                                .max_height(px(140.0))
                                                .scrollbar_visibility(ScrollbarVisibility::AutoHide)
                                                .child(make_tall()),
                                        ),
                                    ),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Direction",
                    self.preview(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(4.0))
                            .child(
                                div().w_full().max_w(px(360.0)).h(px(140.0)).child(
                                    ScrollArea::new("showcase-scroll-horizontal")
                                        .theme(theme.clone())
                                        .horizontal()
                                        .max_width(px(360.0))
                                        .max_height(px(140.0))
                                        .child(make_wide()),
                                ),
                            )
                            .child(
                                div().w_full().max_w(px(360.0)).h(px(160.0)).child(
                                    ScrollArea::new("showcase-scroll-both")
                                        .theme(theme.clone())
                                        .both()
                                        .max_width(px(360.0))
                                        .max_height(px(160.0))
                                        .child(
                                            div()
                                                .w(px(640.0))
                                                .h(px(400.0))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .child("Wide and tall content"),
                                        ),
                                ),
                            ),
                    ),
                ),
            )
    }
}
