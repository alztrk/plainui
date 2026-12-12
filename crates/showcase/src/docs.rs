//! Shared documentation shell. The original gallery pages own their demo state.

use crate::app::{
    Page, Showcase, normalize_search, page_aliases, page_matches_query, showcase_theme,
};
use crate::docs_catalog::groups;
use crate::pages::helpers::{copied, note, snippet};
use plainui::gpui::{
    AppContext, ClipboardItem, Context, Div, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, point, prelude::*, px,
};
use plainui::prelude::*;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{Density, IconSize};

const IMPORT: &str = "use plainui::prelude::*;";
const SIDEBAR_WIDTH: f32 = 252.0;
const SECTIONS: [&str; 4] = [
    "Preview",
    "Usage",
    "Related examples",
    "API quick reference",
];

pub(crate) struct Docs {
    pub filter: Entity<SearchFieldState>,
    pub(crate) example_scroll: gpui::ScrollHandle,
    directory_filter: Entity<SearchFieldState>,
    scope: usize,
    columns: u16,
    code_visible: bool,
    palette_open: bool,
    palette_focus: FocusHandle,
    tabs_focus: FocusHandle,
    tile_focus: std::collections::HashMap<Page, FocusHandle>,
    previous_focus: FocusHandle,
    next_focus: FocusHandle,
    active_section: usize,
    mode: Option<ThemeMode>,
    accent: Option<gpui::Hsla>,
    _shortcut: gpui::Subscription,
}

impl Docs {
    pub fn new(cx: &mut Context<Showcase>) -> Self {
        let filter = search_field(cx, false);
        let directory_filter = search_field(cx, true);
        cx.observe(&filter, |this, _, cx| {
            this.nav_scroll.set_offset(point(px(0.0), px(0.0)));
            cx.notify();
        })
        .detach();
        cx.observe(&directory_filter, |_, _, cx| cx.notify())
            .detach();
        let weak = cx.weak_entity();
        let shortcut = cx.intercept_keystrokes(move |event, window, app| {
            if event.keystroke.modifiers.control && event.keystroke.key == "k" {
                let _ = weak.update(app, |this, cx| {
                    if this.window_id_cached == Some(window.window_handle().window_id()) {
                        this.open_search(window, cx);
                        cx.stop_propagation();
                    }
                });
            }
        });
        Self {
            filter,
            example_scroll: gpui::ScrollHandle::new(),
            directory_filter,
            scope: 0,
            columns: 1,
            code_visible: true,
            palette_open: false,
            palette_focus: cx.focus_handle(),
            tabs_focus: cx.focus_handle(),
            tile_focus: Page::all().map(|page| (page, cx.focus_handle())).collect(),
            previous_focus: cx.focus_handle(),
            next_focus: cx.focus_handle(),
            active_section: 0,
            mode: Some(ThemeMode::Dark),
            accent: None,
            _shortcut: shortcut,
        }
    }
}

fn search_field(cx: &mut Context<Showcase>, directory: bool) -> Entity<SearchFieldState> {
    let weak = cx.weak_entity();
    cx.new(|cx| {
        SearchFieldState::new(cx)
            .placeholder(if directory {
                "Find a component or category…"
            } else {
                "Filter docs…"
            })
            .on_submit(move |value, _, app| {
                let query = normalize_search(value);
                if query.is_empty() {
                    return;
                }
                let _ = weak.update(app, |this, cx| {
                    let candidates = || {
                        Page::all().filter(|page| !directory || in_scope(*page, this.docs.scope))
                    };
                    let target = candidates()
                        .find(|page| normalize_search(page.label()) == query)
                        .or_else(|| candidates().find(|&page| page_matches_query(page, &query)));
                    if let Some(page) = target {
                        this.navigate(page, cx);
                    }
                });
            })
    })
}

fn in_scope(page: Page, scope: usize) -> bool {
    match scope {
        1 => Page::GUIDE.contains(&page),
        2 => Page::FOUNDATION.contains(&page),
        _ => Page::COMPONENTS.contains(&page),
    }
}

fn heading(text: &'static str) -> Label {
    Label::new(text).size(TextSize::Lg).weight(Weight::SemiBold)
}

fn badge(text: impl Into<gpui::SharedString>) -> Badge {
    Badge::new(text).variant(BadgeVariant::Soft)
}

/// Count badge in a fixed-width, centred slot so single- and
/// double-digit counts align optically in a column.
fn count_badge(text: impl Into<gpui::SharedString>) -> Div {
    div()
        .min_w(px(28.0))
        .flex()
        .justify_center()
        .flex_none()
        .child(badge(text))
}

impl Showcase {
    fn navigate(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.nav_open = false;
        self.docs.palette_open = false;
        self.docs.code_visible = true;
        self.last_event.clear();
        self.content_scroll.set_offset(point(px(0.0), px(0.0)));
        cx.notify();
    }

    fn open_search(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.nav_open = false;
        if let Some(focused) = window.focused(cx) {
            self.docs.previous_focus = focused;
        }
        self.docs.palette_open = true;
        window.focus(&self.docs.palette_focus, cx);
        cx.notify();
    }

    fn quick_search(&self, window: &mut Window, cx: &mut Context<Self>) -> CommandPalette {
        let weak = Self::weak(cx);
        let select = weak.clone();
        let items = Page::all()
            .map(|page| {
                CommandPaletteItem::new(page.label(), page.label())
                    .hint(page.category())
                    .keywords(format!(
                        "{} {} {}",
                        normalize_search(page.label()),
                        page.category(),
                        page_aliases(page).join(" ")
                    ))
            })
            .collect();
        CommandPalette::new()
            .id("docs-commands")
            .open(true)
            .items(items)
            .scrollable_results(
                "docs-matches",
                window.viewport_size().height * 0.48,
                window,
                cx,
            )
            .focus_handle(self.docs.palette_focus.clone())
            .placeholder("Search components, guides and foundations…")
            .on_select(move |id, _, app| {
                if let Some(page) = Page::all().find(|p| p.label() == id) {
                    let _ = select.update(app, |this, cx| this.navigate(page, cx));
                }
            })
            .on_open_change(move |open, _reason, window, app| {
                let _ = weak.update(app, |this, cx| {
                    this.docs.palette_open = open;
                    if !open {
                        let previous = this.docs.previous_focus.clone();
                        window.focus(&previous, cx);
                    }
                    cx.notify();
                });
            })
    }

    fn header(&self, cx: &mut Context<Self>, width: f32) -> Div {
        let narrow = width < 760.0;
        let theme = &self.theme;
        let icon_md = f32::from(theme.tokens.icon_size(IconSize::Md));
        let mut search = Button::with_id(
            "docs-search",
            if narrow {
                "Search"
            } else {
                "Search documentation"
            },
        )
        .variant(ButtonVariant::Outline)
        .size(ButtonSize::Sm)
        .tooltip("Search documentation (Ctrl+K)")
        .focus_visible(|style| style.border_semantic(SemanticColor::FocusRing))
        .on_click(cx.listener(|this, _, window, cx| this.open_search(window, cx)));
        if narrow {
            search = search.leading(Icon::Search.size(icon_md));
        }
        let brand = Button::with_id("docs-home", "PlainUI")
            .variant(ButtonVariant::Ghost)
            .content(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        Icon::from(plainui::icons::lucide::Layers)
                            .size(f32::from(theme.tokens.icon_size(IconSize::Lg))),
                    )
                    .child(heading("PlainUI")),
            )
            .focus_visible(|style| style.border_semantic(SemanticColor::FocusRing))
            .on_click(cx.listener(|this, _, _, cx| this.navigate(Page::ComponentsOverview, cx)));
        div()
            .flex()
            .items_center()
            .flex_none()
            .gap_3()
            .h(theme.tokens.spacing(16.0))
            .px(theme.tokens.spacing(if narrow { 2.5 } else { 5.5 }))
            .border_b_1()
            .border_theme(theme, SemanticColor::Border)
            .bg(theme.colors.get(SemanticColor::Surface))
            .when(narrow, |row| {
                row.child(
                    IconButton::new("docs-menu", Icon::Menu)
                        .variant(ButtonVariant::Ghost)
                        .accessible_label("Open navigation")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.nav_open = true;
                            cx.notify();
                        })),
                )
            })
            .child(brand)
            .when(width >= 540.0, |row| row.child(badge("Docs")))
            .child(div().flex_1())
            .when_else(
                width < 450.0,
                |row| {
                    row.child(
                        IconButton::new("docs-find", Icon::Search)
                            .variant(ButtonVariant::Ghost)
                            .accessible_label("Search docs")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.open_search(window, cx)),
                            ),
                    )
                },
                |row| {
                    row.child(if narrow {
                        search
                    } else {
                        search.content(
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(Icon::Search.size(icon_md))
                                .child(Label::new("Search documentation…").size(TextSize::Sm))
                                .child(Kbd::combo(&["Ctrl", "K"])),
                        )
                    })
                },
            )
            .when(!narrow, |row| {
                row.child(badge(concat!("v", env!("CARGO_PKG_VERSION"))))
            })
            .child(self.appearance(cx))
    }

    fn set_mode(&mut self, mode: Option<ThemeMode>, cx: &mut Context<Self>) {
        self.docs.mode = mode;
        let mut next = showcase_theme(mode.unwrap_or_else(|| Theme::system(cx).mode))
            .with_density(self.theme.tokens.density);
        if let Some(accent) = self.docs.accent {
            next = next.with_accent(accent);
        }
        self.apply_theme(&next, cx);
    }

    fn appearance(&self, cx: &mut Context<Self>) -> Popover {
        let theme = &self.theme;
        let choice = |selected| {
            if selected {
                ButtonVariant::Solid
            } else {
                ButtonVariant::Ghost
            }
        };
        let mut modes = div().flex().gap_1();
        for (label, mode) in [
            ("Light", Some(ThemeMode::Light)),
            ("Dark", Some(ThemeMode::Dark)),
            ("System", None),
        ] {
            modes = modes.child(
                Button::with_id(label, label)
                    .variant(choice(self.docs.mode == mode))
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_mode(mode, cx))),
            );
        }
        let mut densities = div().flex().gap_1();
        for (label, density) in [
            ("Compact", Density::Compact),
            ("Default", Density::Comfortable),
            ("Spacious", Density::Spacious),
        ] {
            densities = densities.child(
                Button::with_id(label, label)
                    .variant(choice(theme.tokens.density == density))
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let next = this.theme.clone().with_density(density);
                        this.apply_theme(&next, cx);
                    })),
            );
        }
        let accents = ColorPalette::new(
            [0.58, 0.72, 0.78, 0.38, 0.07, 0.96]
                .map(|h| gpui::Hsla {
                    h,
                    s: 0.65,
                    l: 0.55,
                    a: 1.0,
                })
                .to_vec(),
        )
        .selected(theme.colors.primary)
        .on_select({
            let weak = Self::weak(cx);
            move |color, _, app| {
                let _ = weak.update(app, |this, cx| {
                    this.docs.accent = Some(color);
                    let next = this.theme.clone().with_accent(color);
                    this.apply_theme(&next, cx);
                });
            }
        });
        Popover::new()
            .id("docs-appearance")
            .trigger(
                IconButton::new("appearance-toggle", Icon::Settings)
                    .variant(ButtonVariant::Ghost)
                    .accessible_label("Appearance")
                    .tooltip("Appearance"),
            )
            .header(heading("Appearance"))
            .content(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .w(px(274.0))
                    .child(Label::new("Mode"))
                    .child(modes)
                    .child(Label::new("Density"))
                    .child(densities)
                    .child(Label::new("Accent"))
                    .child(accents),
            )
            .footer(
                Button::with_id("appearance-reset", "Reset")
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.docs.mode = Some(ThemeMode::Dark);
                        this.docs.accent = None;
                        this.apply_theme(&showcase_theme(ThemeMode::Dark), cx);
                    })),
            )
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let query = normalize_search(self.search_input.read(cx).value());
        let mut nav = div().flex().flex_col().pb_4();
        let mut total = 0;
        for (category, pages) in groups() {
            let visible: Vec<_> = pages
                .iter()
                .copied()
                .filter(|&page| page_matches_query(page, &query))
                .collect();
            if visible.is_empty() {
                continue;
            }
            total += visible.len();
            let mut section = SidebarSection::new();
            for page in &visible {
                section = section.item(SidebarItem::new(page.label(), page.label()));
            }
            let active = visible.iter().position(|&page| page == self.page);
            let weak = Self::weak(cx);
            let group = Sidebar::new(category, active)
                .width(SIDEBAR_WIDTH)
                .style(Style::new().h_auto().border_width(0.0))
                .header_slot(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .px_2()
                        .pt_2()
                        .child(Label::new(category).size(TextSize::Sm).weight(Weight::Bold))
                        .child(count_badge(visible.len().to_string())),
                )
                .section(section)
                .on_select(move |index, _, app| {
                    if let Some(&page) = visible.get(index) {
                        let _ = weak.update(app, |this, cx| this.navigate(page, cx));
                    }
                });
            nav = nav.child(group);
        }
        if total == 0 {
            nav = nav.child(
                EmptyState::new()
                    .title("No matching pages")
                    .description("Try a name or category."),
            );
        }
        div()
            .w(px(SIDEBAR_WIDTH))
            .h_full()
            .min_w_0()
            .flex_none()
            .flex()
            .flex_col()
            .border_r_1()
            .border_theme(&self.theme, SemanticColor::Border)
            .bg(self.theme.colors.get(SemanticColor::Surface))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(self.theme.tokens.spacing(1.0))
                    .p(self.theme.tokens.spacing(3.0))
                    .child(
                        Label::new("Filter pages")
                            .size(TextSize::Xs)
                            .weight(Weight::SemiBold),
                    )
                    .child(self.docs.filter.clone()),
            )
            .child(
                div().flex_1().min_w_0().min_h_0().child(
                    ScrollArea::new("docs-navigation")
                        .vertical()
                        .scrollbar_style(ScrollbarStyle::Overlay)
                        .scrollbar_visibility(ScrollbarVisibility::Always)
                        .scroll_handle(self.nav_scroll.clone())
                        .child(nav),
                ),
            )
    }

    fn page_header(&self, cx: &mut Context<Self>) -> Div {
        let page = self.page;
        let weak = Self::weak(cx);
        let trail = Breadcrumb::new()
            .separator_text("/")
            .item(
                BreadcrumbItem::new(page.category()).on_click(move |_, app| {
                    let _ = weak.update(app, |this, cx| {
                        this.docs.scope = if Page::GUIDE.contains(&page) {
                            1
                        } else if Page::FOUNDATION.contains(&page) {
                            2
                        } else {
                            0
                        };
                        this.docs.directory_filter.update(cx, |filter, cx| {
                            let category = if Page::COMPONENTS.contains(&page) {
                                page.category()
                            } else {
                                ""
                            };
                            filter.set_value(category, cx);
                        });
                        this.navigate(Page::ComponentsOverview, cx);
                    });
                }),
            )
            .item(BreadcrumbItem::current(page.label()));
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(trail)
            .child(
                Label::new(page.label())
                    .size(TextSize::TwoXl)
                    .weight(Weight::Bold),
            )
            .child(note(&self.theme, page.description()))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .child(
                        Button::with_id("copy-prelude", IMPORT)
                            .size(ButtonSize::Sm)
                            .variant(ButtonVariant::Outline)
                            .trailing(
                                Icon::Copy
                                    .size(f32::from(self.theme.tokens.icon_size(IconSize::Sm))),
                            )
                            .tooltip("Copy import")
                            .on_click(|_, window, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(IMPORT.into()));
                                copied(window, cx);
                            }),
                    )
                    .when(page != Page::ComponentsOverview, |row| {
                        row.child(
                            Button::with_id("view-code", "View code")
                                .size(ButtonSize::Sm)
                                .variant(ButtonVariant::Ghost)
                                .trailing(
                                    Icon::ChevronDown
                                        .size(f32::from(self.theme.tokens.icon_size(IconSize::Sm))),
                                )
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.docs.code_visible = true;
                                    this.content_scroll.scroll_to_top_of_item(2);
                                    cx.notify();
                                })),
                        )
                    }),
            )
    }

    fn page_link(
        &self,
        cx: &mut Context<Self>,
        page: Page,
        direction: Option<&'static str>,
    ) -> impl IntoElement {
        let (caption, icon) = match direction {
            Some("Previous") => ("Previous", Icon::ArrowLeft),
            Some(_) => ("Next", Icon::ArrowRight),
            None => (page.category(), Icon::ChevronRight),
        };
        let chevron = div()
            .flex_none()
            .text_color(self.theme.colors.get(SemanticColor::Foreground))
            .child(icon.size(f32::from(self.theme.tokens.icon_size(IconSize::Md))));
        // Directory tiles render inside their category group, whose
        // heading already names the category — repeating it as a
        // per-card pill would duplicate the label. Prev/next cards
        // stand alone, so they keep the caption badge.
        let header = if direction.is_none() {
            div().flex().items_center().justify_end().child(chevron)
        } else {
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(badge(caption))
                .child(chevron)
        };
        // Title (+ description on directory tiles) in one tightly
        // gapped column, so the card's own gap only separates the
        // header row from the text block.
        let mut body = div()
            .flex()
            .flex_col()
            .gap_1()
            .min_w_0()
            .child(Label::new(page.label()).weight(Weight::SemiBold));
        if direction.is_none() {
            body = body.child(note(&self.theme, page.description()));
        }
        let card = Card::new()
            .padding_steps(3.0)
            .style(Style::new().size_full())
            .header(header)
            .child(body);
        // A full-size semantic button overlays the card. Keeping the card out
        // of the button's icon row lets descriptions wrap at the grid width.
        let focus = match direction {
            Some("Previous") => Some(&self.docs.previous_focus),
            Some(_) => Some(&self.docs.next_focus),
            None => self.docs.tile_focus.get(&page),
        };
        let mut link = Button::with_id(
            (direction.unwrap_or("docs-link"), page as usize),
            page.label(),
        )
        .variant(ButtonVariant::Ghost)
        .content(div())
        .style(Style::new().size_full().p(0.0))
        // Transparent hover/pressed/focus backgrounds: the Ghost
        // variant's translucent hover fill would wash the whole
        // card (and its text) out. Hover is communicated by the
        // primary border alone; focus mirrors it.
        .hover(|style| {
            style
                .border_semantic(SemanticColor::Primary)
                .bg(StyleColor::Custom(gpui::Hsla {
                    h: 0.0,
                    s: 0.0,
                    l: 0.0,
                    a: 0.0,
                }))
        })
        .active(|style| {
            style.bg(StyleColor::Custom(gpui::Hsla {
                h: 0.0,
                s: 0.0,
                l: 0.0,
                a: 0.0,
            }))
        })
        .focus(|style| style.border_semantic(SemanticColor::Primary))
        .focus_visible(|style| style.border_semantic(SemanticColor::FocusRing))
        .on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx)));
        if let Some(focus) = focus {
            link = link.focus_handle(focus.clone());
        }
        div()
            .relative()
            .min_w_0()
            .child(card)
            .child(div().absolute().inset_0().child(link))
    }

    pub(crate) fn directory(&self, cx: &mut Context<Self>) -> Div {
        let query = normalize_search(&self.docs.directory_filter.read(cx).value());
        let weak = Self::weak(cx);
        // Inactive segmented tabs render MutedForeground on the
        // Muted track, which reads as disabled at a glance. Scope
        // the fix to this control: inactive text uses the stronger
        // secondary-foreground role (selected tabs keep Foreground).
        let mut tabs_theme = self.theme.clone();
        tabs_theme.colors.set(
            SemanticColor::MutedForeground,
            self.theme.colors.get(SemanticColor::SecondaryForeground),
        );
        let tabs = Tabs::new(self.docs.scope)
            .theme(tabs_theme)
            .id("directory-scope")
            .focus_handle(self.docs.tabs_focus.clone())
            .variant(TabsVariant::Segmented)
            .tab("components", "Components")
            .tab("guides", "Guide")
            .tab("foundation", "Foundation")
            .on_change(move |scope, _, app| {
                let _ = weak.update(app, |this, cx| {
                    this.docs.scope = scope;
                    this.docs
                        .directory_filter
                        .update(cx, SearchFieldState::clear);
                    cx.notify();
                });
            });
        let mut directory = div()
            .flex()
            .flex_col()
            .gap_5()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        Label::new("Search this directory")
                            .size(TextSize::Xs)
                            .weight(Weight::SemiBold),
                    )
                    .child(self.docs.directory_filter.clone()),
            )
            .child(tabs);
        let mut count = 0;
        for (category, pages) in groups() {
            let mut grid = div().grid().grid_cols(self.docs.columns).gap_3();
            let mut matches = 0;
            for &page in pages {
                if in_scope(page, self.docs.scope) && page_matches_query(page, &query) {
                    grid = grid.child(self.page_link(cx, page, None));
                    matches += 1;
                }
            }
            if matches > 0 {
                count += matches;
                directory = directory
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .items_center()
                            .child(heading(category))
                            .child(count_badge(matches.to_string())),
                    )
                    .child(grid);
            }
        }
        if count == 0 {
            directory = directory.child(
                EmptyState::new()
                    .title("No matching pages")
                    .description("Try a different category or clear the search."),
            );
        }
        directory
    }

    fn usage(&self, cx: &mut Context<Self>) -> Div {
        let example = self.page.example();
        let toggle = Button::with_id(
            "toggle-usage",
            if self.docs.code_visible {
                "Hide code"
            } else {
                "Show code"
            },
        )
        .size(ButtonSize::Sm)
        .variant(ButtonVariant::Ghost)
        .on_click(cx.listener(|this, _, _, cx| {
            this.docs.code_visible = !this.docs.code_visible;
            cx.notify();
        }));
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(heading("Usage"))
                    .child(toggle),
            )
            .when(self.docs.code_visible, |col| {
                // min_w_0 + clipping: a long code line must never
                // force the article wider than the window.
                col.child(
                    div()
                        .min_w_0()
                        .overflow_hidden()
                        .child(snippet(&self.theme, example.code)),
                )
            })
    }

    fn related(&self, cx: &mut Context<Self>) -> Div {
        let mut links = div().flex().flex_wrap().gap_2();
        let peers = groups()
            .find(|(name, _)| *name == self.page.category())
            .map_or(&[][..], |(_, pages)| pages);
        let pages = peers.iter().copied().filter(|&p| p != self.page);
        for page in pages
            .chain([Page::GettingStarted, Page::Button, Page::Icons])
            .take(3)
        {
            links = links.child(
                Button::with_id(("related", page as usize), page.label())
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Outline)
                    .trailing(
                        Icon::ArrowRight.size(f32::from(self.theme.tokens.icon_size(IconSize::Sm))),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx))),
            );
        }
        self.section("Related examples", links)
    }

    fn footer(&self, cx: &mut Context<Self>) -> Div {
        let (prev, next) = self.page.neighbors();
        let mut links = div().grid().grid_cols(self.docs.columns.min(2)).gap_3();
        if let Some(page) = prev {
            links = links.child(self.page_link(cx, page, Some("Previous")));
        }
        if let Some(page) = next {
            links = links.child(self.page_link(cx, page, Some("Next")));
        }
        div()
            .flex()
            .flex_col()
            .gap_5()
            .pb_8()
            .child(Separator::new())
            .child(links)
    }

    fn outline(&self, cx: &mut Context<Self>) -> Div {
        let mut list = div()
            .flex_none()
            .w(px(190.0))
            .flex()
            .flex_col()
            .border_l_1()
            .border_theme(&self.theme, SemanticColor::Border)
            .px(self.theme.tokens.spacing(3.0))
            .pt(self.theme.tokens.spacing(6.0))
            .child(
                div().w_full().pb(self.theme.tokens.spacing(2.0)).child(
                    Label::new("On this page")
                        .size(TextSize::Base)
                        .weight(Weight::SemiBold),
                ),
            );
        for (index, title) in SECTIONS.iter().copied().enumerate() {
            let title = if index == 0 && self.page == Page::ComponentsOverview {
                "Directory"
            } else {
                title
            };
            let active = self.docs.active_section == index;
            let mut outline_button = Button::with_id(("outline", index), title)
                .size(ButtonSize::Sm)
                .full_width(true)
                .variant(if active {
                    ButtonVariant::Soft
                } else {
                    ButtonVariant::Ghost
                })
                .focus_visible(|style| style.border_semantic(SemanticColor::FocusRing))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if title == "Usage" {
                        this.docs.code_visible = true;
                    }
                    this.docs.active_section = index;
                    this.content_scroll.scroll_to_top_of_item(index + 1);
                    cx.notify();
                }));
            if active {
                outline_button = outline_button.style_override(ButtonStyleOverride {
                    foreground: Some(self.theme.colors.get(SemanticColor::Primary)),
                    ..Default::default()
                });
            }
            list = list.child(
                div()
                    .w_full()
                    .min_w_0()
                    .overflow_hidden()
                    .child(outline_button),
            );
        }
        list
    }

    fn article(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let example = self.page.example();
        let api = self.section(
            "API quick reference",
            Card::new()
                .child(Label::new(example.methods).weight(Weight::SemiBold))
                .child(note(&self.theme, example.note)),
        );
        let body = self.page_content(cx);
        let preview = if self.page == Page::ComponentsOverview {
            body
        } else {
            div()
                .flex()
                .flex_col()
                .gap_4()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(heading("Preview"))
                        .child(badge("Live")),
                )
                .child(body)
        };
        // Scroll-driven "On this page" highlight: article children
        // are [header, preview, usage, related, api, footer], so
        // the top visible child maps to outline indices 0..=3.
        self.docs.active_section = match self.content_scroll.top_item() {
            0 | 1 => 0,
            2 => 1,
            3 => 2,
            _ => 3,
        };
        // Keep the sections as direct scroll children for precise outline
        // navigation, including after a resize or a demo changing height.
        let mut article = div()
            .id("docs-article")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .track_scroll(&self.content_scroll);
        for section in [
            self.page_header(cx),
            preview,
            self.usage(cx),
            self.related(cx),
            api,
            self.footer(cx),
        ] {
            article = article.child(
                div()
                    .w_full()
                    .min_w_0()
                    .max_w(px(920.0))
                    .mx_auto()
                    // One token padding at every width: the old
                    // 16px/32px jump at the sidebar breakpoint made
                    // content shrink inward exactly when the
                    // sidebar appeared.
                    .px(self.theme.tokens.spacing(6.0))
                    .pt(self.theme.tokens.spacing(6.0))
                    .child(section),
            );
        }
        // Visible, persistent scrollbar tracking the same handle
        // (the bare scroll div alone showed no affordance).
        div().flex_1().min_w_0().flex().child(article).child(
            Scrollbar::vertical("docs-article-bar", self.content_scroll.clone())
                .visibility(ScrollbarVisibility::Always),
        )
    }
}

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.window_id_cached.is_none() {
            self.window_id_cached = Some(window.window_handle().window_id());
            cx.observe_window_appearance(window, |this, _, cx| {
                if this.docs.mode.is_none() {
                    this.set_mode(None, cx);
                }
            })
            .detach();
        }
        let width = f32::from(window.viewport_size().width);
        let narrow = width < 760.0;
        let wide = width >= 1200.0;
        // Columns keyed to total window width, never to the
        // space left after sidebar/outline: deriving them from
        // "available" made the grid lose a column exactly when a
        // panel appeared (growing the window shrank the grid).
        // Thresholds are monotonic in width, and 1150px puts the
        // default 1280px window in 3 columns with the outline
        // (visible from 1200px) already on screen.
        self.docs.columns = if width >= 1150.0 {
            3
        } else if width >= 700.0 {
            2
        } else {
            1
        };
        let mut row = div().flex_1().min_h_0().flex();
        if !narrow {
            self.nav_open = false;
            row = row.child(self.sidebar(cx));
        }
        row = row.child(self.article(cx));
        if wide {
            row = row.child(self.outline(cx));
        }
        let mut shell = div()
            .size_full()
            .flex()
            .flex_col()
            .bg(self.theme.colors.get(SemanticColor::Background))
            .text_color(self.theme.colors.get(SemanticColor::Foreground))
            .child(self.header(cx, width))
            .child(row);
        if narrow && self.nav_open {
            let weak = Self::weak(cx);
            shell = shell.child(
                Drawer::new()
                    .id("docs-drawer")
                    .config(
                        DrawerConfig::new()
                            .side(EdgeSide::Left)
                            .width(SIDEBAR_WIDTH),
                    )
                    .open(true)
                    .header(heading("Documentation"))
                    .content(div().h_full().min_h_0().child(self.sidebar(cx)))
                    .on_open_change(move |open, _, _, app| {
                        let _ = weak.update(app, |this, cx| {
                            this.nav_open = open;
                            cx.notify();
                        });
                    }),
            );
        }
        if self.docs.palette_open {
            shell = shell.child(self.quick_search(window, cx));
        }
        shell.child(ToastHost::new())
    }
}
