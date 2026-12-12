//! Dedicated pages for the floating-UI family and the
//! remaining layout/media/data components (Component Explorer
//! completion). Constructions mirror the long-lived demos on the
//! combined Overlays/Virtualization pages.

use super::helpers::row;
use crate::app::Showcase;
use plainui::gpui::{Context, Div, Hsla, InteractiveElement, ParentElement, Styled, div, px};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::tokens::Radius;

const POPOVER_CFG: PopoverConfig = PopoverConfig::new()
    .placement(OverlayPlacement::BottomStart)
    .gap_px(8.0);

impl Showcase {
    fn shell(&self, body: Div) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(body)
    }

    pub(crate) fn hover_card_page(&self, _cx: &mut Context<Self>) -> Div {
        self.shell(
            self.section(
                "Hover card",
                self.preview(
                    div().flex().flex_col().child(
                        HoverCard::new()
                            .id("hover-page")
                            .trigger(Button::new("Hover me").variant(ButtonVariant::Secondary))
                            .content(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(self.theme.tokens.spacing(2.0))
                                    .child(Label::new("Hover card content"))
                                    .child(Label::new("Stays open while hovered.")),
                            ),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn popover_page(&self, _cx: &mut Context<Self>) -> Div {
        self.shell(
            self.section(
                "Popover",
                self.preview(
                    Popover::new()
                        .config(POPOVER_CFG)
                        .trigger(Button::new("Open popover"))
                        .header(Label::new("Popover header"))
                        .content(Label::new("Header, content, and footer slots."))
                        .footer(Label::new("Footer slot")),
                ),
            ),
        )
    }

    pub(crate) fn dropdown_menu_page(&self, cx: &mut Context<Self>) -> Div {
        let weak = Self::weak(cx);
        self.shell(
            self.section(
                "Dropdown menu (Escape closes submenu, then menu)",
                self.preview(
                    DropdownMenu::new()
                        .id("dropdown-page")
                        .trigger(
                            div()
                                .w(px(224.0))
                                .flex()
                                .flex_col()
                                .child(Button::new("Open menu")),
                        )
                        .item(MenuItem::header("View"))
                        .item(MenuItem::new("zoom-in", "Zoom in").shortcut("Ctrl++"))
                        .item(MenuItem::new("grid", "Grid").checkbox(true))
                        .item(MenuItem::separator())
                        .item(
                            MenuItem::new("sort", "Sort by name").radio(true).submenu(
                                DropdownMenu::new()
                                    .item(MenuItem::new("sort-asc", "Ascending"))
                                    .item(MenuItem::new("sort-desc", "Descending")),
                            ),
                        )
                        .item(MenuItem::new("delete", "Delete").destructive(true))
                        .on_select(move |value, _window, app| {
                            let _ = weak.update(app, |this, cx| {
                                this.last_event = format!("menu selected: {value}");
                                cx.notify();
                            });
                        }),
                ),
            ),
        )
    }

    pub(crate) fn context_menu_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        let weak = Self::weak(cx);
        self.shell(
            self.section(
                "Context menu",
                self.preview(
                    ContextMenu::new()
                        .id("context-page")
                        .trigger_focus(self.context_focus.clone())
                        .trigger(
                            div()
                                .id("context-page-target")
                                .track_focus(&self.context_focus)
                                .tab_stop(true)
                                .focus({
                                    let ring = theme.colors.focus_ring;
                                    move |style| style.border_color(ring)
                                })
                                .w(px(360.0))
                                .h(px(96.0))
                                .flex()
                                .items_center()
                                .justify_center()
                                .rounded_token(&theme.tokens, Radius::Lg)
                                .border_1()
                                .border_color(theme.colors.get(SemanticColor::Border))
                                .bg(theme.colors.get(SemanticColor::Muted))
                                .child("Right-click or press Shift+F10"),
                        )
                        .item(MenuItem::new("copy", "Copy"))
                        .item(MenuItem::new("paste", "Paste"))
                        .item(MenuItem::separator())
                        .item(MenuItem::new("select-all", "Select all"))
                        .on_select(move |value, _window, app| {
                            let _ = weak.update(app, |this, cx| {
                                this.last_event = format!("context menu: {value}");
                                cx.notify();
                            });
                        }),
                ),
            ),
        )
    }

    pub(crate) fn dialog_page(&self, cx: &mut Context<Self>) -> Div {
        let weak = Self::weak(cx);
        self.shell(
            self.section(
                "Dialog (Escape closes)",
                self.preview(
                    div()
                        .flex()
                        .flex_col()
                        .gap(self.theme.tokens.spacing(3.0))
                        .child(row(&self.theme).child(Button::new("Open dialog").on_click({
                            let weak_btn = weak.clone();
                            move |_event, _window, app| {
                                let _ = weak_btn.update(app, |this, cx| {
                                    this.dialog_open = true;
                                    cx.notify();
                                });
                            }
                        })))
                        .child(
                            Dialog::new()
                                .open(self.dialog_open)
                                .on_open_change({
                                    let weak_change = weak.clone();
                                    move |open, _reason, _window, app| {
                                        let _ = weak_change.update(app, |this, cx| {
                                            this.dialog_open = open;
                                            cx.notify();
                                        });
                                    }
                                })
                                .title("Settings")
                                .content(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(self.theme.tokens.spacing(3.0))
                                        .child(Label::new("Dialog body."))
                                        .child(
                                            Popover::new()
                                                .trigger(Button::new("Nested popover"))
                                                .content(Label::new("Nested content")),
                                        ),
                                )
                                .actions(
                                    Button::new("Done").variant(ButtonVariant::Solid).on_click({
                                        let weak_done = weak.clone();
                                        move |_event, _window, app| {
                                            let _ = weak_done.update(app, |this, cx| {
                                                this.dialog_open = false;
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

    pub(crate) fn alert_dialog_page(&self, cx: &mut Context<Self>) -> Div {
        let weak = Self::weak(cx);
        self.shell(
            self.section(
                "Alert dialog",
                self.preview(
                    div()
                        .flex()
                        .flex_col()
                        .gap(self.theme.tokens.spacing(3.0))
                        .child(
                            row(&self.theme).child(
                                Button::new("Delete item")
                                    .variant(ButtonVariant::Destructive)
                                    .on_click({
                                        let weak_btn = weak.clone();
                                        move |_event, _window, app| {
                                            let _ = weak_btn.update(app, |this, cx| {
                                                this.alert_open = true;
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                        )
                        .child(
                            AlertDialog::new()
                                .open(self.alert_open)
                                .on_open_change({
                                    let weak_change = weak.clone();
                                    move |open, _reason, _window, app| {
                                        let _ = weak_change.update(app, |this, cx| {
                                            this.alert_open = open;
                                            cx.notify();
                                        });
                                    }
                                })
                                .title("Delete item?")
                                .description("This cannot be undone.")
                                .destructive(true)
                                .cancel("Cancel", {
                                    let weak_cancel = weak.clone();
                                    move |_window, app| {
                                        let _ = weak_cancel.update(app, |this, cx| {
                                            this.alert_open = false;
                                            cx.notify();
                                        });
                                    }
                                })
                                .confirm("Delete", {
                                    let weak_confirm = weak.clone();
                                    move |_window, app| {
                                        let _ = weak_confirm.update(app, |this, cx| {
                                            this.alert_open = false;
                                            cx.notify();
                                        });
                                    }
                                }),
                        ),
                ),
            ),
        )
    }

    pub(crate) fn drawer_page(&self, cx: &mut Context<Self>) -> Div {
        let weak = Self::weak(cx);
        self.shell(
            self.section(
                "Drawer",
                self.preview(
                    div()
                        .flex()
                        .flex_col()
                        .gap(self.theme.tokens.spacing(3.0))
                        .child(row(&self.theme).child(Button::new("Open drawer").on_click({
                            let weak_btn = weak.clone();
                            move |_event, _window, app| {
                                let _ = weak_btn.update(app, |this, cx| {
                                    this.drawer_open = true;
                                    cx.notify();
                                });
                            }
                        })))
                        .child(
                            Drawer::new()
                                .config(
                                    DrawerConfig::new()
                                        .backdrop_blur(6.0)
                                        .drag_dismiss(true)
                                        .resizable(true),
                                )
                                .open(self.drawer_open)
                                .on_open_change({
                                    let weak_change = weak.clone();
                                    move |open, _reason, _window, app| {
                                        let _ = weak_change.update(app, |this, cx| {
                                            this.drawer_open = open;
                                            cx.notify();
                                        });
                                    }
                                })
                                .header(Label::new("Drawer"))
                                .content(Label::new("Drawer content")),
                        ),
                ),
            ),
        )
    }

    pub(crate) fn sheet_page(&self, cx: &mut Context<Self>) -> Div {
        let weak = Self::weak(cx);
        self.shell(
            self.section(
                "Sheet",
                self.preview(
                    div()
                        .flex()
                        .flex_col()
                        .gap(self.theme.tokens.spacing(3.0))
                        .child(row(&self.theme).child(Button::new("Open sheet").on_click({
                            let weak_btn = weak.clone();
                            move |_event, _window, app| {
                                let _ = weak_btn.update(app, |this, cx| {
                                    this.sheet_open = true;
                                    cx.notify();
                                });
                            }
                        })))
                        .child(
                            Sheet::new()
                                .open(self.sheet_open)
                                .side(EdgeSide::Right)
                                .header(Label::new("Sheet"))
                                .content(Label::new("Sheet content slides from the edge."))
                                .on_open_change({
                                    let weak_change = weak.clone();
                                    move |open, _reason, _window, app| {
                                        let _ = weak_change.update(app, |this, cx| {
                                            this.sheet_open = open;
                                            cx.notify();
                                        });
                                    }
                                }),
                        ),
                ),
            ),
        )
    }

    pub(crate) fn toast_page(&self, cx: &mut Context<Self>) -> Div {
        let weak = Self::weak(cx);
        self.shell(
            self.section(
                "Toast",
                self.preview(
                    div()
                        .flex()
                        .flex_col()
                        .gap(self.theme.tokens.spacing(3.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .gap(self.theme.tokens.spacing(3.0))
                                .child(Button::new("Notify success").on_click({
                                    let weak_btn = weak.clone();
                                    move |_event, _window, app| {
                                        let _ = weak_btn.update(app, |_this, cx| {
                                            let _ = notify_toast(cx, ToastData::success("Success"));
                                            cx.notify();
                                        });
                                    }
                                }))
                                .child(Button::new("Notify persistent").on_click({
                                    let weak_btn = weak.clone();
                                    move |_event, _window, app| {
                                        let _ = weak_btn.update(app, |_this, cx| {
                                            let _ = notify_toast(
                                                cx,
                                                ToastData::info("Information")
                                                    .persistent()
                                                    .action("Action", |_window, _cx| {}),
                                            );
                                            cx.notify();
                                        });
                                    }
                                }))
                                .child(Button::new("Notify loading").on_click({
                                    let weak_btn = weak.clone();
                                    move |_event, _window, app| {
                                        let _ = weak_btn.update(app, |_this, cx| {
                                            let _ =
                                                notify_toast(cx, ToastData::loading("Loading…"));
                                            cx.notify();
                                        });
                                    }
                                })),
                        ),
                ),
            ),
        )
    }

    pub(crate) fn image_page(&self, _cx: &mut Context<Self>) -> Div {
        let logo =
            std::path::PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/src/assets/logo.svg"));
        let theme = self.theme.clone();
        self.shell(
            self.section(
                "Local SVG asset",
                self.preview(
                    Image::new(logo.clone())
                        .fit(ImageFit::Contain)
                        .width(px(120.0))
                        .height(px(120.0))
                        .theme(theme.clone()),
                ),
            )
            .child(
                self.section(
                    "Missing image fallback",
                    self.preview(
                        Image::new(std::path::PathBuf::from("does-not-exist.png"))
                            .width(px(120.0))
                            .height(px(80.0))
                            .fallback(Label::new("Image unavailable").theme(theme.clone()))
                            .theme(theme),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn carousel_page(&self, _cx: &mut Context<Self>) -> Div {
        let slide = |hue: f32, text: &'static str| {
            div()
                .w(px(360.0))
                .h(px(180.0))
                .rounded_token(&self.theme.tokens, Radius::Lg)
                .bg(Hsla {
                    h: hue,
                    s: 0.45,
                    l: 0.55,
                    a: 1.0,
                })
                .flex()
                .items_center()
                .justify_center()
                .child(Label::new(text))
        };
        self.shell(
            self.section(
                "Carousel",
                self.preview(
                    Carousel::uncontrolled("carousel-page", self.carousel_handle.clone())
                        .page(slide(0.58, "First"))
                        .page(slide(0.35, "Second"))
                        .page(slide(0.08, "Third")),
                ),
            ),
        )
    }

    pub(crate) fn toolbar_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.shell(
            self.section(
                "Toolbar",
                self.preview(
                    Toolbar::new("toolbar-page")
                        .theme(theme.clone())
                        .child(Button::new("New").theme(theme.clone()))
                        .child(Button::new("Save").theme(theme.clone()))
                        .separator()
                        .child(
                            Button::new("Delete")
                                .variant(ButtonVariant::Destructive)
                                .theme(theme.clone()),
                        ),
                ),
            ),
        )
    }

    pub(crate) fn split_panel_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.shell(
            self.section(
                "Split panel (drag the divider)",
                self.preview(
                    div().w_full().max_w(px(480.0)).h(px(180.0)).child(
                        SplitPanel::new("split-page")
                            .theme(theme.clone())
                            .first(div().child(Label::new("First pane").theme(theme.clone())))
                            .second(div().child(Label::new("Second pane").theme(theme.clone()))),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn resizable_panel_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.shell(
            self.section(
                "Resizable panel",
                self.preview(
                    div().w_full().max_w(px(480.0)).h(px(180.0)).child(
                        ResizablePanel::new("resizable-page", 0.5)
                            .theme(theme.clone())
                            .min_ratio(0.15)
                            .max_ratio(0.85)
                            .first(div().child(Label::new("Left").theme(theme.clone())))
                            .second(div().child(Label::new("Right").theme(theme.clone()))),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn tree_grid_page(&self, _cx: &mut Context<Self>) -> Div {
        self.shell(self.section(
            "Tree grid",
            self.preview(div().w_full().max_w(px(480.0)).child(TreeGrid::new(
                "treegrid-page",
                vec![
                            TreeItem::with_children(
                                "src",
                                "src",
                                vec![
                                    TreeItem::new("main", "main.rs").values(vec!["12 KB".into()]),
                                    TreeItem::new("lib", "lib.rs").values(vec!["40 KB".into()]),
                                ],
                            )
                            .values(vec!["—".into()])
                            .expanded(true),
                            TreeItem::new("readme", "README.md").values(vec!["3 KB".into()]),
                        ],
                vec![DataColumn::new("Size", 120.0)],
            ))),
        ))
    }

    pub(crate) fn sidebar_page(&self) -> Div {
        let theme = self.theme.clone();
        self.shell(
            self.section(
                "Expanded sidebar",
                self.preview(
                    div().w(px(240.0)).child(
                        Sidebar::new("sidebar-page", Some(0))
                            .theme(theme.clone())
                            .section(
                                SidebarSection::new()
                                    .header("General")
                                    .item(SidebarItem::new("home", "Home"))
                                    .item(SidebarItem::new("settings", "Settings")),
                            ),
                    ),
                ),
            )
            .child(
                self.section(
                    "Collapsed sidebar",
                    self.preview(
                        div().w(px(72.0)).child(
                            Sidebar::new("sidebar-collapsed", Some(0))
                                .collapsed(true)
                                .theme(theme.clone())
                                .section(
                                    SidebarSection::new()
                                        .header("General")
                                        .item(SidebarItem::new("home", "Home"))
                                        .item(SidebarItem::new("settings", "Settings")),
                                ),
                        ),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn menu_bar_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.shell(
            self.section(
                "Menu bar",
                self.preview(
                    MenuBar::new("menubar-page", global_registry())
                        .theme(theme.clone())
                        .menu(
                            MenuDef::new("menu-file", "File")
                                .item(MenuItemDef::new("About").on_select(|_window, _app| {})),
                        )
                        .menu(
                            MenuDef::new("menu-edit", "Edit").item(
                                MenuItemDef::new("Preferences").on_select(|_window, _app| {}),
                            ),
                        ),
                ),
            ),
        )
    }

    pub(crate) fn status_bar_page(&self) -> Div {
        let theme = self.theme.clone();
        self.shell(
            self.section(
                "Status bar",
                self.preview(
                    StatusBar::new("statusbar-page")
                        .theme(theme.clone())
                        .left(Label::new("Ready").theme(theme.clone()))
                        .right(Label::new("Ln 1, Col 1").theme(theme.clone())),
                ),
            ),
        )
    }

    pub(crate) fn title_bar_page(&self) -> Div {
        let theme = self.theme.clone();
        self.shell(
            self.section(
                "Title bar",
                self.preview(
                    div().w_full().max_w(px(480.0)).child(
                        TitleBar::new("titlebar-page")
                            .title("PlainUI Document")
                            .theme(theme.clone()),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn dockable_panel_page(&self) -> Div {
        let theme = self.theme.clone();
        self.shell(
            self.section(
                "Dockable panel",
                self.preview(
                    div().w_full().max_w(px(360.0)).child(
                        DockablePanel::new("dockable-page")
                            .title("Inspector")
                            .theme(theme.clone())
                            .content(div().child(Label::new("Panel body").theme(theme.clone()))),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn file_explorer_page(&self) -> Div {
        let mut entries: Vec<FileEntry> = std::fs::read_dir(".").map_or_default(|read| {
            read.flatten()
                .take(14)
                .map(|entry| {
                    let path = entry.path();
                    let is_dir = path.is_dir();
                    let metadata = entry.metadata().ok();
                    FileEntry::new(
                        entry.file_name().to_string_lossy().into_owned(),
                        path,
                        is_dir,
                        metadata.as_ref().map(std::fs::Metadata::len),
                        metadata.and_then(|m| m.modified().ok()),
                    )
                })
                .collect()
        });
        entries.sort_by(|a, b| b.is_dir.cmp(&a.is_dir).then_with(|| a.name.cmp(&b.name)));
        self.shell(
            self.section(
                "Project files (read-only, current directory)",
                self.preview(
                    div()
                        .w_full()
                        .max_w(px(480.0))
                        .child(FileExplorer::new("file-explorer-page", entries)),
                ),
            ),
        )
    }

    pub(crate) fn navigation_menu_page(&self, _cx: &mut Context<Self>) -> Div {
        self.shell(
            self.section(
                "Navigation menu",
                self.preview(
                    div().w(px(280.0)).child(
                        NavigationMenu::new(Some(0))
                            .item(NavigationMenuItem::new("Overview"))
                            .item(NavigationMenuItem::new("Components"))
                            .item(NavigationMenuItem::new("Settings").disabled(true)),
                    ),
                ),
            ),
        )
    }

    pub(crate) fn data_grid_page(&self, _cx: &mut Context<Self>) -> Div {
        let theme = self.theme.clone();
        self.shell(
            self.section(
                "Data grid",
                self.preview(
                    div()
                        .w_full()
                        .max_w(px(480.0))
                        .h(px(280.0))
                        .flex()
                        .flex_col()
                        .child(
                            DataGrid::new(
                                "datagrid-page",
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
                            .sort(self.grid_sort),
                        ),
                ),
            ),
        )
    }
}
