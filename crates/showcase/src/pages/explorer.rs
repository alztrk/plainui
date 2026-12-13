//! Dedicated component-explorer pages: one focused page per
//! meaningful public component, reusing the shared handles and
//! entities in [`Showcase`]. Dispatch lives in `crate::app`.

use super::helpers::{caption, col, row};
use crate::app::Showcase;
use plainui::gpui::{Context, Div, Hsla, ParentElement, Styled, div, px};
use plainui::prelude::*;

impl Showcase {
    fn explorer_shell(&self, body: Div) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(body)
    }

    pub(crate) fn field_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Field with description and error",
                self.preview(
                    col(&theme).child(
                        Field::new("Email")
                            .required(true)
                            .theme(theme.clone())
                            .description("We never share your address.")
                            .control(self.field_input.clone()),
                    ),
                ),
            )
            .child(
                self.section(
                    "Field group",
                    self.preview(
                        FieldGroup::new()
                            .title("Profile")
                            .description("Basic account details.")
                            .theme(theme.clone())
                            .child(
                                Field::new("Display name")
                                    .theme(theme.clone())
                                    .control(self.name_input.clone()),
                            )
                            .child(
                                Field::new("Email")
                                    .theme(theme.clone())
                                    .error("Enter a valid email address.")
                                    .control(self.field_input.clone()),
                            ),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn search_field_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Search field (type to reveal the clear button)",
                self.preview(col(&theme).w(px(300.0)).child(self.search_field.clone())),
            )
            .child(self.section(
                "Disabled",
                self.preview(div().w(px(300.0)).child(self.search_field_disabled.clone())),
            )),
        )
    }

    pub(crate) fn tags_input_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Tags (Enter adds, Backspace on empty removes)",
            self.preview(self.tags_input.clone()),
        ))
    }

    pub(crate) fn pin_input_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "PIN (masked, 4 boxes)",
                self.preview(
                    PinInput::uncontrolled("pin-main", self.pin_handle.clone())
                        .focus_handle(self.pin_focus.clone())
                        .theme(theme),
                ),
            ),
        )
    }

    pub(crate) fn otp_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "One-time code",
                self.preview(
                    OTPInput::uncontrolled("otp-page", self.otp_handle.clone())
                        .length(6)
                        .theme(theme),
                ),
            ),
        )
    }

    pub(crate) fn file_input_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "File input (native dialog)",
            self.preview(self.file_input.clone()),
        ))
    }

    pub(crate) fn dropzone_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak_file = self.file_input.clone();
        self.explorer_shell(
            self.section(
                "Dropzone",
                self.preview(
                    col(&theme).child(self.file_input.clone()).child(
                        Dropzone::new("dropzone-page", "Drop files here")
                            .description("or use the button — selection stays on this device")
                            .theme(theme.clone())
                            .on_browse({
                                let weak_file_browse = weak_file.clone();
                                move |window, app| {
                                    let (multiple, directories, prompt) = weak_file_browse
                                        .update(app, |this, _cx| this.dialog_options());
                                    FileInputState::browse_via(
                                        weak_file_browse.downgrade(),
                                        window.window_handle(),
                                        multiple,
                                        directories,
                                        prompt,
                                        app,
                                    );
                                }
                            })
                            .on_drop({
                                let weak_file_drop = weak_file.clone();
                                move |paths, _window, app| {
                                    let () = weak_file_drop.update(app, |this, cx| {
                                        this.set_paths(paths.to_vec(), cx);
                                    });
                                }
                            }),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn editable_text_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Click to edit (Enter commits, Escape cancels)",
            self.preview(div().w(px(320.0)).child(self.editable_text.clone())),
        ))
    }

    pub(crate) fn hotkey_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Capture a shortcut (Escape clears)",
            self.preview(div().w(px(260.0)).child(self.hotkey_input.clone())),
        ))
    }

    pub(crate) fn password_input_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Password with visibility toggle",
            self.preview(div().w(px(300.0)).child(self.password_state.clone())),
        ))
    }

    pub(crate) fn masked_input_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Masked serial (0000-00)",
            self.preview(div().w(px(300.0)).child(self.masked_state.clone())),
        ))
    }

    pub(crate) fn input_group_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Input group with addons",
                self.preview(
                    div().w(px(340.0)).child(
                        InputGroup::new()
                            .theme(theme.clone())
                            .leading(Label::new("https://").theme(theme.clone()))
                            .child(self.input_group_input.clone())
                            .trailing(Label::new(".example.com").theme(theme.clone())),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn calendar_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(self.section(
            "Calendar",
            self.preview(
                Calendar::uncontrolled("cal-page", self.calendar_handle.clone()).theme(theme),
            ),
        ))
    }

    pub(crate) fn date_picker_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(self.section(
            "Date picker",
            self.preview(div().w(px(280.0)).child(
                DatePicker::uncontrolled("date-page", self.date_picker_handle.clone()).theme(theme),
            )),
        ))
    }

    pub(crate) fn date_range_picker_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Date range picker",
                self.preview(
                    div().w(px(320.0)).child(
                        DateRangePicker::uncontrolled("range-page", self.date_range_handle.clone())
                            .theme(theme),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn time_picker_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(self.section(
            "Time picker",
            self.preview(div().w(px(300.0)).child(
                TimePicker::uncontrolled("time-page", self.time_picker_handle.clone()).theme(theme),
            )),
        ))
    }

    pub(crate) fn rating_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Rating",
                self.preview(
                    col(&theme).child(
                        Rating::uncontrolled("rating-page", self.rating_handle.clone())
                            .show_value(true)
                            .theme(theme.clone()),
                    ),
                ),
            )
            .child(
                self.section(
                    "Half steps, disabled",
                    self.preview(
                        col(&theme).child(
                            Rating::uncontrolled("rating-half", RatingHandle::new(2.5))
                                .disabled(true)
                                .theme(theme),
                        ),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn segmented_control_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Segmented control",
                self.preview(
                    SegmentedControl::new(self.segmented_selected)
                        .option("seg-day", "Day")
                        .option("seg-week", "Week")
                        .option("seg-month", "Month")
                        .theme(theme)
                        .on_change({
                            let weak = Self::weak(cx);
                            move |index, _window, app| {
                                let _ = weak.update(app, |this, cx| {
                                    this.segmented_selected = index;
                                    cx.notify();
                                });
                            }
                        }),
                ),
            ),
        )
    }

    pub(crate) fn toggle_group_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Toggle group",
                self.preview(
                    ToggleGroup::new(vec![
                        ("tg-left".into(), "Left".into()),
                        ("tg-center".into(), "Center".into()),
                        ("tg-right".into(), "Right".into()),
                    ])
                    .selected(self.toggle_group_selected.clone())
                    .theme(theme)
                    .on_change({
                        let weak = Self::weak(cx);
                        move |selected, _window, app| {
                            let _ = weak.update(app, |this, cx| {
                                this.toggle_group_selected = selected;
                                cx.notify();
                            });
                        }
                    }),
                ),
            ),
        )
    }

    pub(crate) fn breadcrumb_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
            self.section(
                "Breadcrumb",
                self.preview(
                    Breadcrumb::new()
                        .item(BreadcrumbItem::new("Home"))
                        .item(BreadcrumbItem::new("Library"))
                        .item(BreadcrumbItem::current("PlainUI")),
                ),
            )
            .child(
                self.section(
                    "Responsive overflow",
                    self.preview(
                        div().w(px(240.0)).child(
                            Breadcrumb::new()
                                .responsive_overflow(true)
                                .item(BreadcrumbItem::new("Home"))
                                .item(BreadcrumbItem::new("Library"))
                                .item(BreadcrumbItem::new("Components"))
                                .item(BreadcrumbItem::new("Navigation"))
                                .item(BreadcrumbItem::current("Breadcrumb")),
                        ),
                    )
                    .child(caption(
                        &self.theme,
                        "Middle items collapse behind the ellipsis as the \
                     container narrows; the ellipsis opens a menu with the \
                     hidden trail entries.",
                    )),
                ),
            )
            .child(
                self.section(
                    "Count cap",
                    self.preview(
                        Breadcrumb::new()
                            .max_visible(Some(3))
                            .item(BreadcrumbItem::new("Home"))
                            .item(BreadcrumbItem::new("Library"))
                            .item(BreadcrumbItem::new("Components"))
                            .item(BreadcrumbItem::new("Navigation"))
                            .item(BreadcrumbItem::current("Breadcrumb")),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn pagination_page(&self, cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Pagination",
            self.preview(Pagination::new(10, self.pagination_current).on_change({
                let weak = Self::weak(cx);
                move |page, _w, app| {
                    let _ = weak.update(app, |this, cx| {
                        this.pagination_current = page;
                        cx.notify();
                    });
                }
            })),
        ))
    }

    pub(crate) fn stepper_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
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

    pub(crate) fn command_palette_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        self.explorer_shell(
            self.section(
                "Command palette",
                self.preview(col(&theme).child(
                    Button::new("Open palette").theme(theme.clone()).on_click({
                        let weak_btn = weak.clone();
                        move |_event, _window, app| {
                            let _ = weak_btn.update(app, |this, cx| {
                                this.palette_open = true;
                                cx.notify();
                            });
                        }
                    }),
                ))
                .child(
                    CommandPalette::new()
                        .theme(theme)
                        .open(self.palette_open)
                        .item(CommandPaletteItem::new("open-file", "Open file"))
                        .item(CommandPaletteItem::new("new-file", "New file"))
                        .item(CommandPaletteItem::new("save", "Save"))
                        .on_select({
                            let weak_sel = Self::weak(cx);
                            move |_id, _window, app| {
                                let _ = weak_sel.update(app, |this, cx| {
                                    this.palette_open = false;
                                    cx.notify();
                                });
                            }
                        }),
                ),
            ),
        )
    }

    pub(crate) fn tree_view_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Tree view",
                self.preview(
                    div().w(px(320.0)).child(
                        TreeView::uncontrolled(
                            "tree-page",
                            self.treeview_handle.clone(),
                            vec![
                                TreeItem::with_children(
                                    "root",
                                    "Project",
                                    vec![
                                        TreeItem::new("src", "src"),
                                        TreeItem::new("docs", "docs"),
                                    ],
                                )
                                .expanded(true),
                                TreeItem::new("readme", "README.md"),
                            ],
                        )
                        .theme(theme),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn list_view_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "List view",
            self.preview(div().w(px(320.0)).h(px(200.0)).flex().flex_col().child(
                ListView::uncontrolled(
                    "listview-page",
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
    }

    pub(crate) fn property_grid_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Property grid",
            self.preview(div().w_full().max_w(px(360.0)).child(PropertyGrid::new(
                "props-page",
                vec![
                    PropertyRow::new("Name", PropertyValue::text("Ada")),
                    PropertyRow::new("Active", PropertyValue::bool(true)),
                ],
            ))),
        ))
    }

    pub(crate) fn kanban_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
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
                            "kanban-page",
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
    }

    pub(crate) fn data_table_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Data table (paged)",
            self.preview(div().w_full().max_w(px(480.0)).child(DataTable::new(
                "datatable-page",
                vec![DataTableColumn::new("Item"), DataTableColumn::new("Type")],
                vec![
                    vec!["Row 1".to_string(), "Text".to_string()],
                    vec!["Row 2".to_string(), "Number".to_string()],
                ],
            ))),
        ))
    }

    pub(crate) fn table_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Table",
            self.preview(div().w_full().max_w(px(480.0)).child(Table::new(
                "table-page",
                vec![TableColumn::new("Item"), TableColumn::new("Type")],
                vec![
                    vec!["Row 1".to_string(), "Text".to_string()],
                    vec!["Row 2".to_string(), "Number".to_string()],
                ],
            ))),
        ))
    }

    pub(crate) fn tree_select_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Tree select (searchable)",
            self.preview(div().w(px(320.0)).child(self.tree_select.clone())),
        ))
    }

    pub(crate) fn transfer_list_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
            self.section(
                "Transfer list",
                self.preview(
                    div()
                        .w_full()
                        .max_w(px(560.0))
                        .child(self.transfer_list.clone()),
                ),
            ),
        )
    }

    pub(crate) fn color_swatch_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Swatches",
                self.preview(
                    row(&theme)
                        .child(
                            ColorSwatch::new(Hsla {
                                h: 0.58,
                                s: 0.65,
                                l: 0.55,
                                a: 1.0,
                            })
                            .theme(theme.clone()),
                        )
                        .child(
                            ColorSwatch::new(Hsla {
                                h: 0.0,
                                s: 0.0,
                                l: 0.0,
                                a: 0.0,
                            })
                            .theme(theme.clone()),
                        )
                        .child(
                            ColorSwatch::new(Hsla {
                                h: 0.35,
                                s: 0.6,
                                l: 0.5,
                                a: 1.0,
                            })
                            .selected(true)
                            .theme(theme.clone()),
                        )
                        .child(
                            ColorSwatch::new(Hsla {
                                h: 0.08,
                                s: 0.7,
                                l: 0.55,
                                a: 1.0,
                            })
                            .disabled(true)
                            .theme(theme),
                        ),
                ),
            ),
        )
    }

    pub(crate) fn color_palette_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        self.explorer_shell(
            self.section(
                "Palette",
                self.preview(
                    ColorPalette::new(vec![
                        Hsla {
                            h: 0.58,
                            s: 0.65,
                            l: 0.55,
                            a: 1.0,
                        },
                        Hsla {
                            h: 0.35,
                            s: 0.6,
                            l: 0.5,
                            a: 1.0,
                        },
                        Hsla {
                            h: 0.08,
                            s: 0.7,
                            l: 0.55,
                            a: 1.0,
                        },
                        Hsla {
                            h: 0.75,
                            s: 0.55,
                            l: 0.6,
                            a: 1.0,
                        },
                        Hsla {
                            h: 0.5,
                            s: 0.5,
                            l: 0.5,
                            a: 1.0,
                        },
                    ])
                    .selected(self.color_handle.get())
                    .theme(theme)
                    .on_select(move |color, _window, app| {
                        let _ = weak.update(app, |this, cx| {
                            this.color_handle.set(color);
                            cx.notify();
                        });
                    }),
                ),
            ),
        )
    }

    pub(crate) fn color_input_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(self.section(
            "Hex input (Enter commits a valid #RRGGBB)",
            self.preview(div().w(px(300.0)).child(
                ColorInput::new(self.color_handle.get(), self.color_input.clone()).theme(theme),
            )),
        ))
    }

    pub(crate) fn color_picker_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            div()
                .flex()
                .flex_col()
                .gap(theme.tokens.spacing(6.0))
                .child(
                    self.section(
                        "HSLA picker",
                        self.preview(
                            ColorPicker::uncontrolled(
                                "color-picker-page",
                                self.color_handle.clone(),
                            )
                            .show_alpha(true)
                            .theme(theme.clone()),
                        ),
                    ),
                )
                .child(self.section(
                    "Dropdown picker (HEX/RGB/HSLA entry)",
                    self.preview(self.color_dropdown.clone()),
                )),
        )
    }

    pub(crate) fn circular_progress_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Sizes and states",
                self.preview(
                    row(&theme)
                        .child(
                            CircularProgress::new("cp-25", 0.0, 100.0, 25.0)
                                .show_percent(true)
                                .theme(theme.clone()),
                        )
                        .child(
                            CircularProgress::new("cp-72", 0.0, 100.0, 72.0)
                                .size(px(56.0))
                                .stroke_width(px(6.0))
                                .show_percent(true)
                                .theme(theme.clone()),
                        )
                        .child(CircularProgress::indeterminate("cp-ind").theme(theme.clone()))
                        .child(
                            CircularProgress::new("cp-label", 0.0, 1.0, 0.5)
                                .label("½")
                                .theme(theme),
                        ),
                ),
            ),
        )
    }

    pub(crate) fn loading_overlay_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        let loading = self.loading_demo;
        self.explorer_shell(
            self.section(
                "Region loading (toggle)",
                self.preview(
                    col(&theme)
                        .child(
                            Button::new(if loading {
                                "Stop loading"
                            } else {
                                "Start loading"
                            })
                            .theme(theme.clone())
                            .on_click({
                                let weak_btn = weak;
                                move |_event, _window, app| {
                                    let _ = weak_btn.update(app, |this, cx| {
                                        this.loading_demo = !this.loading_demo;
                                        cx.notify();
                                    });
                                }
                            }),
                        )
                        .child(
                            div().w(px(320.0)).child(
                                LoadingOverlay::new(
                                    "loading-region",
                                    div().p(theme.tokens.spacing(4.0)).child(
                                        Label::new("Region content stays mounted underneath.")
                                            .theme(theme.clone()),
                                    ),
                                )
                                .loading(loading)
                                .description("Loading…")
                                .theme(theme.clone()),
                            ),
                        ),
                ),
            ),
        )
    }

    pub(crate) fn empty_state_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
            self.section(
                "Empty state",
                self.preview(
                    EmptyState::new()
                        .title("No items yet")
                        .description("Create your first item to get started."),
                ),
            ),
        )
    }

    pub(crate) fn alert_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
            self.section(
                "Alert variants",
                self.preview(
                    col(&self.theme)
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
                            Alert::new(AlertVariant::Warning)
                                .title("Check this")
                                .description("Storage is almost full."),
                        )
                        .child(
                            Alert::new(AlertVariant::Destructive)
                                .title("Failed")
                                .description("Something went wrong."),
                        ),
                ),
            ),
        )
    }

    pub(crate) fn banner_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
            self.section(
                "Banner",
                self.preview(
                    Banner::new(AlertVariant::Warning)
                        .title("Maintenance window")
                        .description("The service is read-only tonight."),
                ),
            ),
        )
    }

    pub(crate) fn chip_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
            self.section(
                "Chips",
                self.preview(
                    row(&self.theme)
                        .child(Chip::new("Design"))
                        .child(Chip::new("Docs").icon(Label::new("★")))
                        .child(Chip::new("Removable").removable(true)),
                ),
            ),
        )
    }

    pub(crate) fn kbd_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
            self.section(
                "Keyboard hints",
                self.preview(
                    row(&self.theme)
                        .child(Kbd::new("Ctrl"))
                        .child(Kbd::new("K"))
                        .child(Kbd::new("Enter")),
                ),
            ),
        )
    }

    pub(crate) fn timeline_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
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

    pub(crate) fn aspect_ratio_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(self.section(
            "Aspect ratio",
            self.preview(div().w(px(320.0)).child(AspectRatio::new(16.0 / 9.0).child(
                div().w(px(320.0)).h(px(180.0)).bg(plainui::gpui::Hsla {
                    h: 0.58,
                    s: 0.4,
                    l: 0.6,
                    a: 1.0,
                }),
            ))),
        ))
    }

    pub(crate) fn combobox_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Combobox",
                self.preview(
                    div().w(px(300.0)).child(
                        Combobox::new("combo-page", self.combo_value, self.combobox_input.clone())
                            .option("pear", "Pear")
                            .option("apple", "Apple")
                            .option("plum", "Plum")
                            .group("Fruit", vec!["pear", "apple", "plum"])
                            .open(self.combo_open)
                            .highlighted(Some(self.combo_highlight))
                            .theme(theme.clone())
                            .on_change({
                                let weak = Self::weak(cx);
                                move |value: &'static str, _window, app| {
                                    let _ = weak.update(app, |this, cx| {
                                        this.combo_value = Some(value);
                                        cx.notify();
                                    });
                                }
                            }),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn autocomplete_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Autocomplete",
                self.preview(
                    div().w(px(300.0)).child(
                        Autocomplete::uncontrolled(
                            "auto-page",
                            self.autocomplete_handle.clone(),
                            self.autocomplete_input.clone(),
                        )
                        .suggestion("Pear")
                        .suggestion("Peach")
                        .suggestion("Plum")
                        .suggestion("Apple")
                        .theme(theme),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn multi_select_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.explorer_shell(
            self.section(
                "Multi select (max 3)",
                self.preview(
                    div().w(px(340.0)).child(
                        MultiSelect::uncontrolled("multi-page", self.multiselect_handle.clone())
                            .placeholder("Choose fruits.")
                            .max_selections(3)
                            .option("pear", "Pear")
                            .option("apple", "Apple")
                            .option("plum", "Plum")
                            .option("kiwi", "Kiwi")
                            .group("Fruit", vec!["pear", "apple", "plum", "kiwi"])
                            .theme(theme),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn avatar_group_page(&self, _cx: &mut Context<Self>) -> Div {
        self.explorer_shell(
            self.section(
                "Avatar group with overflow",
                self.preview(
                    row(&self.theme).child(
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
    }

    pub(crate) fn range_slider_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        self.explorer_shell(
            self.section(
                "Range slider (10–90 distance)",
                self.preview(
                    col(&theme).child(
                        div().w_full().max_w(px(360.0)).child(
                            RangeSlider::uncontrolled(
                                "range-page",
                                0.0,
                                100.0,
                                self.range_handle.clone(),
                            )
                            .min_distance(10.0)
                            .max_distance(90.0)
                            .focus_handle(self.range_focus.clone())
                            .theme(theme.clone())
                            .on_change({
                                let weak_range = weak;
                                move |(low, high), _window, app| {
                                    let _ = weak_range.update(app, |this, cx| {
                                        this.last_event = format!("Range {low:.0}–{high:.0}");
                                        cx.notify();
                                    });
                                }
                            }),
                        ),
                    ),
                ),
            ),
        )
    }
}
