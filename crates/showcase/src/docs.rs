//! Shared documentation shell. The original gallery pages own their demo state.

use crate::app::{
    Page, Showcase, normalize_search, page_aliases, page_matches_query, showcase_theme,
};
use crate::docs_catalog::groups;
use crate::pages::helpers::{copied, note, snippet};
use plainui::gpui::{
    AppContext, ClipboardItem, Context, Div, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Render, Stateful, StatefulInteractiveElement, Styled, Window, WindowControlArea,
    div, point, prelude::*, px,
};
use plainui::prelude::*;
use plainui::styling::TokenStyleExt;
use plainui::tokens::{BorderWidth, Density, IconSize, LineHeight, ShadowLevel};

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
    nav_focus: std::collections::HashMap<Page, FocusHandle>,
    outline_focus: [FocusHandle; SECTIONS.len()],
    previous_focus: FocusHandle,
    next_focus: FocusHandle,
    active_section: usize,
    /// Collapsed sidebar group captions (expanded while searching).
    collapsed_groups: std::collections::HashSet<&'static str>,
    mode: Option<ThemeMode>,
    accent: Option<gpui::Hsla>,
    design_system: DesignSystemKind,
    direction: StyleDirection,
    high_contrast: HighContrastPreference,
    high_contrast_policy: HighContrastThemePolicy,
    motion: MotionPreference,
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
            let mods = event.keystroke.modifiers;
            if (mods.control || mods.platform) && event.keystroke.key == "k" {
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
            nav_focus: Page::all().map(|page| (page, cx.focus_handle())).collect(),
            outline_focus: std::array::from_fn(|_| cx.focus_handle()),
            previous_focus: cx.focus_handle(),
            next_focus: cx.focus_handle(),
            active_section: 0,
            collapsed_groups: std::collections::HashSet::new(),
            mode: Some(ThemeMode::Dark),
            accent: None,
            design_system: DesignSystemKind::PlainModern,
            direction: StyleDirection::Ltr,
            high_contrast: HighContrastPreference::System,
            high_contrast_policy: HighContrastThemePolicy::AdaptAllThemes,
            motion: MotionPreference::System,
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

/// Plain token-styled text in a semantic foreground role. Used
/// where a `Label`'s fixed Foreground colour would fight the
/// shell hierarchy (captions, nav rows, descriptions).
fn text_token(
    theme: &Theme,
    size: TextSize,
    weight: Weight,
    line_height: LineHeight,
    role: SemanticColor,
    text: impl Into<gpui::SharedString>,
) -> Div {
    div()
        .typography_token(&theme.tokens, size, weight, line_height)
        .text_theme(theme, role)
        .child(text.into())
}

/// Muted micro-caption ("Filter pages", "On this page", group
/// headers): Xs SemiBold in MutedForeground. Text stays as
/// written (title-case from the catalog); `typography_token`
/// has no letter-spacing hook, so no tracking is applied.
fn micro_caption(theme: &Theme, text: impl Into<gpui::SharedString>) -> Div {
    text_token(
        theme,
        TextSize::Xs,
        Weight::SemiBold,
        LineHeight::Snug,
        SemanticColor::MutedForeground,
        text,
    )
}

/// Section heading inside the article (Preview/Usage/Related/API):
/// Small SemiBold in Foreground.
fn section_heading(theme: &Theme, text: impl Into<gpui::SharedString>) -> Div {
    text_token(
        theme,
        TextSize::Sm,
        Weight::SemiBold,
        LineHeight::Snug,
        SemanticColor::Foreground,
        text,
    )
}

/// Count in a fixed-width, right-aligned slot so single- and
/// double-digit counts align optically in a column: Xs muted
/// text, no pill fill.
fn count_badge(theme: &Theme, text: impl Into<gpui::SharedString>) -> Div {
    div()
        .min_w(px(28.0))
        .flex()
        .justify_end()
        .flex_none()
        .child(text_token(
            theme,
            TextSize::Xs,
            Weight::Normal,
            LineHeight::Snug,
            SemanticColor::MutedForeground,
            text,
        ))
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

    /// Brand lockup: Layers glyph in a primary-tinted rounded
    /// square + Md SemiBold wordmark.
    fn brand_button(&self, cx: &mut Context<Self>) -> Button {
        let theme = &self.theme;
        Button::with_id("docs-home", "PlainUI")
            .variant(ButtonVariant::Ghost)
            .content(
                div()
                    .flex()
                    .items_center()
                    .gap(theme.tokens.spacing(2.5))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .justify_center()
                            .w(theme.tokens.spacing(8.0))
                            .h(theme.tokens.spacing(8.0))
                            .rounded_token(&theme.tokens, Radius::Lg)
                            .bg(gpui::Hsla {
                                a: 0.12,
                                ..theme.colors.get(SemanticColor::Primary)
                            })
                            .child(
                                Icon::from(plainui::icons::lucide::Layers)
                                    .size(f32::from(theme.tokens.icon_size(IconSize::Md)))
                                    .semantic_color(SemanticColor::Primary),
                            ),
                    )
                    .child(text_token(
                        theme,
                        TextSize::Md,
                        Weight::SemiBold,
                        LineHeight::Snug,
                        SemanticColor::Foreground,
                        "PlainUI",
                    )),
            )
            .focus_visible(|style| style.border_semantic(SemanticColor::FocusRing))
            .on_click(cx.listener(|this, _, _, cx| this.navigate(Page::ComponentsOverview, cx)))
    }

    /// Pill-shaped search trigger (SurfaceElevated fill, Border
    /// ring, muted icon/text, Ctrl+K chips at the right edge).
    /// Narrow widths collapse to an icon-led button. Click and
    /// keyboard behaviour are unchanged (`open_search`).
    fn search_trigger(&self, cx: &mut Context<Self>, narrow: bool) -> Div {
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
        .radius_token(Radius::Full)
        .style_override(ButtonStyleOverride {
            background: Some(theme.colors.get(SemanticColor::SurfaceElevated)),
            foreground: Some(theme.colors.get(SemanticColor::MutedForeground)),
            border_color: Some(theme.colors.get(SemanticColor::Border)),
            hover_background: Some(
                theme
                    .colors
                    .hover_over(theme.colors.get(SemanticColor::SurfaceElevated)),
            ),
            ..Default::default()
        })
        .tooltip(if cfg!(target_os = "macos") {
            "Search documentation (⌘K)"
        } else {
            "Search documentation (Ctrl+K)"
        })
        .focus_visible(|style| style.border_semantic(SemanticColor::FocusRing))
        .on_click(cx.listener(|this, _, window, cx| this.open_search(window, cx)));
        if narrow {
            search = search.leading(Icon::Search.size(icon_md));
            div().flex().flex_none().child(search)
        } else {
            div()
                .flex()
                .flex_none()
                .w(theme.tokens.spacing(96.0))
                .child(
                    search.full_width(true).content(
                        div()
                            .flex()
                            .flex_1()
                            .min_w_0()
                            .items_center()
                            .gap(theme.tokens.spacing(3.0))
                            .child(
                                Icon::Search
                                    .size(icon_md)
                                    .semantic_color(SemanticColor::MutedForeground),
                            )
                            .child(div().flex_1().min_w_0().child(text_token(
                                theme,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Snug,
                                SemanticColor::MutedForeground,
                                "Search documentation…",
                            )))
                            .child(if cfg!(target_os = "macos") {
                                Kbd::combo(&["⌘", "K"])
                            } else {
                                Kbd::combo(&["Ctrl", "K"])
                            }),
                    ),
                )
        }
    }

    /// Window caption buttons (minimize/maximize/close) for the
    /// custom transparent titlebar on Windows: GPUI hit-tests these
    /// areas and the platform performs the action (no click handler).
    /// Rendered only on Windows; macOS uses native traffic lights.
    fn caption_buttons(&self) -> Div {
        let theme = &self.theme;
        let fg = theme.colors.get(SemanticColor::Foreground);
        let hover_bg = theme
            .colors
            .hover_over(theme.colors.get(SemanticColor::Surface));
        let destructive = theme.colors.get(SemanticColor::Destructive);
        let primary_fg = theme.colors.get(SemanticColor::PrimaryForeground);
        let caption = |id: &'static str, area: WindowControlArea| {
            div()
                .id(id)
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .w(px(46.0))
                .h_full()
                .window_control_area(area)
        };
        div().flex().flex_none().h_full().items_center().child(
            div()
                .flex()
                .flex_none()
                .h_full()
                .child(
                    caption("caption-min", WindowControlArea::Min)
                        .hover(move |style| style.bg(hover_bg))
                        .child(div().flex_none().w(px(10.0)).h(px(1.0)).bg(fg)),
                )
                .child(
                    caption("caption-max", WindowControlArea::Max)
                        .hover(move |style| style.bg(hover_bg))
                        .child(
                            div()
                                .flex_none()
                                .w(px(10.0))
                                .h(px(10.0))
                                .border_1()
                                .border_color(fg),
                        ),
                )
                .child(
                    caption("caption-close", WindowControlArea::Close)
                        .group("caption-close")
                        .hover(move |style| style.bg(destructive))
                        .child(
                            div()
                                .flex_none()
                                .group_hover("caption-close", move |style| {
                                    style.text_color(primary_fg)
                                })
                                .child(Icon::new(IconKind::X).size(16.0)),
                        ),
                ),
        )
    }

    /// Single-row header that doubles as the custom titlebar:
    /// brand block aligned to the sidebar column, centered pill
    /// search, quiet version pill + divider + appearance at the
    /// right, then (Windows) the caption buttons flush to the edge.
    /// Empty stretches between clusters are window-drag areas.
    fn header(&self, cx: &mut Context<Self>, width: f32) -> Div {
        let narrow = width < 760.0;
        let theme = &self.theme;
        let brand = self.brand_button(cx);
        let search_slot = self.search_trigger(cx, narrow);
        // macOS traffic lights overlay the top-left of the transparent
        // titlebar; pad the brand row past them on that platform.
        let brand_pl = if cfg!(target_os = "macos") {
            px(84.0)
        } else {
            theme.tokens.spacing(5.0)
        };
        // Windows caption buttons sit flush against the right edge.
        let header_pr = if cfg!(target_os = "windows") {
            px(0.0)
        } else {
            theme.tokens.spacing(5.5)
        };
        let drag_spacer = |id: &'static str| {
            let spacer = div().id(id).flex_1().h_full();
            if cfg!(target_os = "windows") {
                spacer.window_control_area(WindowControlArea::Drag)
            } else {
                spacer
            }
        };
        div()
            .flex()
            .items_center()
            .flex_none()
            .h(theme.tokens.spacing(16.0))
            .pl(brand_pl)
            .pr(header_pr)
            .border_b_1()
            .border_theme(theme, SemanticColor::Border)
            .bg(theme.colors.get(SemanticColor::Surface))
            .when(narrow, |row| {
                row.child(
                    IconButton::new("docs-menu", Icon::Menu)
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .accessible_label("Open navigation")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.nav_open = true;
                            cx.notify();
                        })),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_none()
                    .items_center()
                    .when(!narrow, |brand_col| brand_col.w(px(SIDEBAR_WIDTH)))
                    .child(brand),
            )
            .child(drag_spacer("docs-titlebar-drag-left"))
            .when_else(
                width < 450.0,
                |row| {
                    row.child(
                        IconButton::new("docs-find", Icon::Search)
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Sm)
                            .accessible_label("Search docs")
                            .on_click(
                                cx.listener(|this, _, window, cx| this.open_search(window, cx)),
                            ),
                    )
                },
                |row| row.child(search_slot),
            )
            .child(drag_spacer("docs-titlebar-drag-right"))
            .child(self.appearance(cx))
            .when(cfg!(target_os = "windows"), |row| {
                row.child(self.caption_buttons())
            })
    }

    fn sync_appearance(&mut self, density: Option<Density>, cx: &mut Context<Self>) {
        let mode = self.docs.mode.unwrap_or_else(|| Theme::system(cx).mode);
        let mut next = if self.docs.design_system == DesignSystemKind::PlainModern {
            showcase_theme(mode)
        } else {
            match mode {
                ThemeMode::Light => DesignSystem::preset(self.docs.design_system),
                ThemeMode::Dark => DesignSystem::preset_dark(self.docs.design_system),
            }
            .into_theme()
        };
        if let Some(density) = density {
            next = next.with_density(density);
        }
        if let Some(accent) = self.docs.accent {
            next = next.with_accent(accent);
        }
        let reduced = self.docs.motion == MotionPreference::Reduced;
        cx.set_reduce_motion(reduced);
        let mut cfg = Box::new((*plainui::config::current()).clone());
        cfg.theme_default = if self.docs.mode.is_none() {
            Some(ThemeDefault::System)
        } else {
            None
        };
        cfg.accessibility.high_contrast = self.docs.high_contrast;
        cfg.high_contrast_policy = Some(self.docs.high_contrast_policy);
        cfg.motion.preference = self.docs.motion;
        let _ = PlainUI::builder()
            .auto_discover(false)
            .overrides_boxed(cfg)
            .init();
        let _ = apply_high_contrast_if_active(&mut next, self.docs.mode.is_some());
        self.apply_theme(&next, cx);
    }

    fn set_mode(&mut self, mode: Option<ThemeMode>, cx: &mut Context<Self>) {
        self.docs.mode = mode;
        let density = Some(self.theme.tokens.density);
        self.sync_appearance(density, cx);
    }

    fn appearance_high_contrast_controls(&self, cx: &mut Context<Self>) -> Div {
        let choice = |selected| {
            if selected {
                ButtonVariant::Solid
            } else {
                ButtonVariant::Ghost
            }
        };
        let hc_modes = div().flex().flex_wrap().gap_1().children(
            [
                ("hc-system", "HC: System", HighContrastPreference::System),
                ("hc-on", "HC: On", HighContrastPreference::On),
                ("hc-off", "HC: Off", HighContrastPreference::Off),
            ]
            .into_iter()
            .map(|(id, label, pref)| {
                Button::with_id(id, label)
                    .variant(choice(self.docs.high_contrast == pref))
                    .size(ButtonSize::Xs)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.docs.high_contrast = pref;
                        let density = Some(this.theme.tokens.density);
                        this.sync_appearance(density, cx);
                    }))
            }),
        );
        let hc_policies = div().flex().flex_wrap().gap_1().children(
            [
                (
                    "hc-policy-all",
                    "Adapt All",
                    HighContrastThemePolicy::AdaptAllThemes,
                ),
                (
                    "hc-policy-sys",
                    "System Only",
                    HighContrastThemePolicy::SystemThemeOnly,
                ),
            ]
            .into_iter()
            .map(|(id, label, policy)| {
                Button::with_id(id, label)
                    .variant(choice(self.docs.high_contrast_policy == policy))
                    .size(ButtonSize::Xs)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.docs.high_contrast_policy = policy;
                        let density = Some(this.theme.tokens.density);
                        this.sync_appearance(density, cx);
                    }))
            }),
        );
        div()
            .flex()
            .flex_col()
            .gap_1()
            .child(hc_modes)
            .child(hc_policies)
    }

    fn appearance_a11y_controls(&self, cx: &mut Context<Self>) -> Div {
        let choice = |selected| {
            if selected {
                ButtonVariant::Solid
            } else {
                ButtonVariant::Ghost
            }
        };
        let mut systems = div().flex().flex_wrap().gap_1();
        for (index, kind) in DesignSystemKind::all().into_iter().enumerate() {
            systems = systems.child(
                Button::with_id(("ds", index), kind.display_name())
                    .variant(choice(self.docs.design_system == kind))
                    .size(ButtonSize::Xs)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.docs.design_system = kind;
                        this.sync_appearance(None, cx);
                    })),
            );
        }
        let directions = div()
            .flex()
            .gap_1()
            .child(
                Button::with_id("dir-ltr", "LTR")
                    .variant(choice(self.docs.direction == StyleDirection::Ltr))
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.docs.direction = StyleDirection::Ltr;
                        cx.notify();
                    })),
            )
            .child(
                Button::with_id("dir-rtl", "RTL")
                    .variant(choice(self.docs.direction == StyleDirection::Rtl))
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.docs.direction = StyleDirection::Rtl;
                        cx.notify();
                    })),
            );
        let rm_on = self.docs.motion == MotionPreference::Reduced;
        let a11y_toggles = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(self.appearance_high_contrast_controls(cx))
            .child(
                Button::with_id("a11y-reduced-motion", "Reduced Motion")
                    .variant(choice(rm_on))
                    .size(ButtonSize::Sm)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.docs.motion = if this.docs.motion == MotionPreference::Reduced {
                            MotionPreference::System
                        } else {
                            MotionPreference::Reduced
                        };
                        let density = Some(this.theme.tokens.density);
                        this.sync_appearance(density, cx);
                    })),
            );
        div()
            .flex()
            .flex_col()
            .gap_2()
            .child(Label::new("Design system"))
            .child(systems)
            .child(Label::new("Direction"))
            .child(directions)
            .child(Label::new("Accessibility"))
            .child(a11y_toggles)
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
                        this.sync_appearance(Some(density), cx);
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
                    let density = Some(this.theme.tokens.density);
                    this.sync_appearance(density, cx);
                });
            }
        });
        Popover::new()
            .id("docs-appearance")
            .trigger(
                IconButton::new("appearance-toggle", Icon::Settings)
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Sm)
                    .accessible_label("Appearance")
                    .tooltip("Appearance"),
            )
            .header(heading("Appearance"))
            .content(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .w(px(300.0))
                    .child(Label::new("Mode"))
                    .child(modes)
                    .child(Label::new("Density"))
                    .child(densities)
                    .child(Label::new("Accent"))
                    .child(accents)
                    .child(Separator::new())
                    .child(self.appearance_a11y_controls(cx)),
            )
            .footer(
                Button::with_id("appearance-reset", "Reset")
                    .size(ButtonSize::Sm)
                    .variant(ButtonVariant::Ghost)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.docs.mode = Some(ThemeMode::Dark);
                        this.docs.accent = None;
                        this.docs.design_system = DesignSystemKind::PlainModern;
                        this.docs.direction = StyleDirection::Ltr;
                        this.docs.high_contrast = HighContrastPreference::System;
                        this.docs.high_contrast_policy = HighContrastThemePolicy::AdaptAllThemes;
                        this.docs.motion = MotionPreference::System;
                        this.sync_appearance(Some(Density::Comfortable), cx);
                    })),
            )
    }

    /// Sidebar row icon: per-page lucide glyphs where one fits,
    /// category defaults otherwise.
    fn page_icon(page: Page) -> Icon {
        use plainui::icons::lucide::*;
        match page {
            Page::ComponentsOverview => Icon::from(LayoutGrid),
            Page::GettingStarted => Icon::from(Rocket),
            Page::Styling => Icon::from(Paintbrush),
            Page::Layout | Page::MultiSplitPanel => Icon::from(Columns3),
            Page::Responsive => Icon::from(MonitorSmartphone),
            Page::Icons => Icon::from(Shapes),
            Page::Interaction | Page::Button => Icon::from(MousePointerClick),
            Page::Utilities => Icon::from(Wrench),
            Page::Compositions => Icon::from(Component),
            Page::Reactive => Icon::from(RefreshCcw),
            Page::Command | Page::CommandPalette => Icon::from(Command),
            Page::Routing => Icon::from(Network),
            Page::Shell => Icon::from(AppWindow),
            Page::Assets => Icon::from(Package),
            Page::DevTools | Page::Motion => Icon::from(Gauge),
            Page::DesignSystems | Page::SemanticColors | Page::ColorSwatchPage => {
                Icon::from(SwatchBook)
            }
            Page::Recipes => Icon::from(Sparkles),
            Page::Colors => Icon::from(Palette),
            Page::Typography => Icon::from(Type),
            Page::Spacing => Icon::from(Ruler),
            Page::Radius => Icon::from(SquareDashed),
            Page::Shadows => Icon::from(Layers),
            Page::Themes => Icon::from(SunMoon),
            Page::Tokens => Icon::from(Hash),
            Page::Effects => Icon::from(WandSparkles),
            Page::Connected => Icon::from(BetweenHorizontalStart),
            Page::NativeRendering => Icon::from(Box),
            Page::GpuPlayground => Icon::from(Zap),
            Page::Glass => Icon::from(Droplets),
            Page::Accessibility => Icon::from(Eye),
            Page::IconButton => Icon::from(Square),
            Page::Input | Page::Textarea => Icon::from(TextCursorInput),
            Page::SearchField => Icon::from(Search),
            Page::Checkbox => Icon::from(Check),
            Page::Switch => Icon::from(ToggleLeft),
            Page::SettingsSurface => Icon::from(Settings),
            Page::Configuration | Page::Slider | Page::RangeSlider => Icon::from(SlidersHorizontal),
            Page::Calendar | Page::DatePicker | Page::DateRangePicker | Page::TimePicker => {
                Icon::from(Calendar)
            }
            Page::ColorPickerPage => Icon::from(Pipette),
            Page::FileInput => Icon::from(FileUp),
            Page::Dropzone => Icon::from(Upload),
            Page::PinInput | Page::OtpInput => Icon::from(KeyRound),
            Page::PasswordInput => Icon::from(Lock),
            Page::HotkeyInput => Icon::from(Keyboard),
            Page::DataGridPage => Icon::from(Table),
            Page::KanbanPage => Icon::from(Kanban),
            Page::Charts | Page::Sparkline => Icon::from(ChartLine),
            Page::VirtualList => Icon::from(List),
            Page::DialogPage | Page::AlertDialog => Icon::from(MessageSquare),
            Page::Popover => Icon::from(PanelTop),
            Page::TreeSelect => Icon::from(FolderTree),
            _ => match page.category() {
                "Guide" => Icon::from(BookOpen),
                "Foundation" => Icon::from(Shapes),
                "Actions" => Icon::from(MousePointerClick),
                "Inputs" => Icon::from(TextCursorInput),
                "Selection" => Icon::from(ListChecks),
                "Date & Time" => Icon::from(Calendar),
                "Navigation" => Icon::from(Compass),
                "Display" => Icon::from(Image),
                "Feedback" => Icon::from(Bell),
                "Overlays" => Icon::from(Layers),
                "Data" => Icon::from(Database),
                "Application" => Icon::from(AppWindow),
                "Color" => Icon::from(Palette),
                _ => Icon::from(LayoutGrid),
            },
        }
    }

    /// One sidebar nav row: a left-aligned div row (icon + label)
    /// at px3/py1.5 rhythm; active rows carry a primary-tint fill
    /// plus a 2px primary indicator bar on the row edge.
    fn sidebar_row(&self, cx: &mut Context<Self>, page: Page) -> Stateful<Div> {
        let theme = &self.theme;
        let active = page == self.page;
        let primary = theme.colors.get(SemanticColor::Primary);
        let surface = theme.colors.get(SemanticColor::Surface);
        let base_bg = if active {
            gpui::Hsla { a: 0.12, ..primary }
        } else {
            surface
        };
        let hover_bg = if active {
            gpui::Hsla { a: 0.18, ..primary }
        } else {
            theme.colors.hover_over(surface)
        };
        let focus_ring = theme.colors.get(SemanticColor::FocusRing);
        let icon_role = if active {
            SemanticColor::Primary
        } else {
            SemanticColor::MutedForeground
        };
        let mut row = div()
            .id(("docs-nav", page as usize))
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .gap(theme.tokens.spacing(2.5))
            .min_w_0()
            .px(theme.tokens.spacing(3.0))
            .py(theme.tokens.spacing(1.5))
            .rounded_token(&theme.tokens, Radius::Lg)
            .border_1()
            .border_color(gpui::transparent_black())
            .bg(base_bg)
            .text_color(theme.colors.get(if active {
                SemanticColor::Primary
            } else {
                SemanticColor::SecondaryForeground
            }))
            .hover(move |style| style.bg(hover_bg))
            .focus_visible(move |style| style.border_color(focus_ring))
            .track_focus(&self.docs.nav_focus[&page])
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| this.navigate(page, cx)))
            .child(
                div().flex().flex_none().items_center().child(
                    Self::page_icon(page)
                        .size(f32::from(theme.tokens.icon_size(IconSize::Sm)))
                        .semantic_color(icon_role),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_left()
                    .truncate()
                    .typography_token(
                        &theme.tokens,
                        TextSize::Sm,
                        if active {
                            Weight::Medium
                        } else {
                            Weight::Normal
                        },
                        LineHeight::Snug,
                    )
                    .child(page.label()),
            );
        if active {
            row = row.child(
                div()
                    .absolute()
                    .left(px(0.0))
                    .top(theme.tokens.spacing(1.5))
                    .bottom(theme.tokens.spacing(1.5))
                    .w(theme.tokens.border_width(BorderWidth::Thick))
                    .rounded_token(&theme.tokens, Radius::Full)
                    .bg(theme.colors.get(SemanticColor::Primary)),
            );
        }
        row
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let query = normalize_search(self.search_input.read(cx).value());
        let searching = !query.is_empty();
        let mut nav = div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(1.0))
            .px(theme.tokens.spacing(3.0))
            .pb(theme.tokens.spacing(4.0));
        let mut total = 0;
        let mut first = true;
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
            // Rows are built locally (not via the library `Sidebar`,
            // whose row padding/radius/active fill are hard-coded):
            // rounded-Lg rows at px3/py1.5 rhythm, active row in a
            // primary tint at ~12% over Surface with a 2px primary
            // indicator bar that overlays the row edge (no text shift).
            // Group headers toggle collapse; searching always expands.
            let collapsed = !searching && self.docs.collapsed_groups.contains(category);
            let chevron = if collapsed {
                Icon::ChevronRight
            } else {
                Icon::ChevronDown
            };
            let header = div()
                .id(format!("docs-group-{category}"))
                .flex()
                .items_center()
                .justify_between()
                .px(theme.tokens.spacing(3.0))
                .pt(theme.tokens.spacing(if first { 2.0 } else { 5.0 }))
                .pb(theme.tokens.spacing(1.5))
                .cursor_pointer()
                .child(micro_caption(theme, category))
                .child(
                    chevron
                        .size(f32::from(theme.tokens.icon_size(IconSize::Sm)))
                        .semantic_color(SemanticColor::MutedForeground),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.docs.collapsed_groups.contains(category) {
                        this.docs.collapsed_groups.remove(category);
                    } else {
                        this.docs.collapsed_groups.insert(category);
                    }
                    cx.notify();
                }));
            first = false;
            let mut group = div()
                .flex()
                .flex_col()
                .gap(theme.tokens.spacing(0.5))
                .child(header);
            if !collapsed {
                for &page in &visible {
                    group = group.child(self.sidebar_row(cx, page));
                }
            }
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
                    .child(micro_caption(&self.theme, "Filter pages"))
                    .child(self.docs.filter.clone()),
            )
            .child(
                div().flex_1().min_w_0().min_h_0().child(
                    ScrollArea::new("docs-navigation")
                        .vertical()
                        .scrollbar_style(ScrollbarStyle::Overlay)
                        .scrollbar_visibility(ScrollbarVisibility::AutoHide)
                        .scroll_handle(self.nav_scroll.clone())
                        .child(nav),
                ),
            )
    }

    /// Xs breadcrumb trail: Primary category segment, muted
    /// separator, SecondaryForeground current page.
    fn breadcrumb_trail(&self, cx: &mut Context<Self>) -> Div {
        let page = self.page;
        let theme = &self.theme;
        // Xs breadcrumb (the library `Breadcrumb` is fixed at Sm):
        // primary first segment, muted separator, secondary current.
        // Click behaviour is identical to the previous trail.
        div()
            .flex()
            .items_center()
            .gap(theme.tokens.spacing(1.5))
            .child(
                Button::with_id("docs-breadcrumb-category", page.category())
                    .theme(theme.clone())
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Xs)
                    .radius_token(Radius::Sm)
                    .style_override(ButtonStyleOverride {
                        foreground: Some(theme.colors.get(SemanticColor::Primary)),
                        ..Default::default()
                    })
                    .content(text_token(
                        theme,
                        TextSize::Xs,
                        Weight::Medium,
                        LineHeight::Snug,
                        SemanticColor::Primary,
                        page.category(),
                    ))
                    .on_click(cx.listener(move |this, _, _, cx| {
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
                    })),
            )
            .child(text_token(
                theme,
                TextSize::Xs,
                Weight::Normal,
                LineHeight::Snug,
                SemanticColor::MutedForeground,
                "/",
            ))
            .child(text_token(
                theme,
                TextSize::Xs,
                Weight::Medium,
                LineHeight::Snug,
                SemanticColor::SecondaryForeground,
                page.label(),
            ))
    }

    fn page_header(&self, cx: &mut Context<Self>) -> Div {
        let page = self.page;
        let theme = &self.theme;
        let trail = self.breadcrumb_trail(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(3.0))
            .child(trail)
            .child(
                Label::new(page.label())
                    .size(TextSize::TwoXl)
                    .weight(Weight::SemiBold),
            )
            .child(text_token(
                theme,
                TextSize::Base,
                Weight::Normal,
                LineHeight::Normal,
                SemanticColor::SecondaryForeground,
                page.description(),
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(theme.tokens.spacing(2.0))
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

    /// Transparent full-size overlay button for a page-link
    /// card: hover/focus communicate via Primary border and
    /// a small shadow only (no fill over the card text).
    fn page_link_overlay(
        &self,
        cx: &mut Context<Self>,
        page: Page,
        direction: Option<&'static str>,
    ) -> Button {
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
        .radius_token(Radius::Xl)
        .content(div())
        .style(Style::new().size_full().p(0.0))
        // Transparent hover/pressed/focus backgrounds: the Ghost
        // variant's translucent hover fill would wash the whole
        // card (and its text) out. Hover is communicated by the
        // primary border + a small shadow alone (no fill);
        // focus mirrors the border.
        .hover(|style| {
            style
                .border_semantic(SemanticColor::Primary)
                .shadow(ShadowLevel::Sm)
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
        link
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
        let theme = &self.theme;
        let group_name = format!(
            "docs-card-{}-{}",
            direction.unwrap_or("tile"),
            page as usize
        );
        let primary = theme.colors.get(SemanticColor::Primary);
        // Chevron recolors to Primary on card hover (group hover:
        // colour only, no layout change).
        let chevron = div()
            .id(format!(
                "docs-chevron-{}-{}",
                direction.unwrap_or("tile"),
                page as usize
            ))
            .flex_none()
            .text_color(theme.colors.get(SemanticColor::Foreground))
            .group_hover(group_name.clone(), move |style| style.text_color(primary))
            .child(icon.size(f32::from(theme.tokens.icon_size(IconSize::Md))));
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
            .gap(theme.tokens.spacing(1.0))
            .min_w_0()
            .child(text_token(
                theme,
                if direction.is_none() {
                    TextSize::Base
                } else {
                    TextSize::Sm
                },
                Weight::SemiBold,
                LineHeight::Snug,
                SemanticColor::Foreground,
                page.label(),
            ));
        if direction.is_none() {
            body = body.child(text_token(
                theme,
                TextSize::Sm,
                Weight::Normal,
                LineHeight::Normal,
                SemanticColor::SecondaryForeground,
                page.description(),
            ));
        }
        let card = Card::new()
            .theme(theme.clone())
            .padding_steps(if direction.is_none() { 5.0 } else { 4.0 })
            .style(
                Style::new()
                    .size_full()
                    .rounded(f32::from(theme.tokens.radius(Radius::Xl)))
                    .bg_semantic(SemanticColor::Surface)
                    .border_semantic(SemanticColor::Border),
            )
            .header(header)
            .child(body);
        let link = self.page_link_overlay(cx, page, direction);
        div()
            .id(format!(
                "docs-card-head-{}-{}",
                direction.unwrap_or("tile"),
                page as usize
            ))
            .group(group_name)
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
            .gap(self.theme.tokens.spacing(5.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(self.theme.tokens.spacing(2.0))
                    .child(micro_caption(&self.theme, "Search this directory"))
                    .child(self.docs.directory_filter.clone()),
            )
            .child(tabs);
        let mut count = 0;
        for (category, pages) in groups() {
            let mut grid = div()
                .grid()
                .grid_cols(self.docs.columns)
                .gap(self.theme.tokens.spacing(3.0));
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
                            .gap(self.theme.tokens.spacing(2.0))
                            .items_center()
                            .child(text_token(
                                &self.theme,
                                TextSize::Base,
                                Weight::SemiBold,
                                LineHeight::Snug,
                                SemanticColor::Foreground,
                                category,
                            ))
                            .child(count_badge(&self.theme, matches.to_string())),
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
            .gap(self.theme.tokens.spacing(3.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(section_heading(&self.theme, "Usage"))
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
        let mut links = div().flex().flex_wrap().gap(self.theme.tokens.spacing(2.0));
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
        self.shell_section("Related examples", links)
    }

    /// Docs-shell section (Sm heading, spacing(2) rhythm). Local
    /// to the shell because the shared `app::section` is Lg and
    /// used by every gallery page, which must not change here.
    fn shell_section(&self, title: &str, body: impl IntoElement) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(self.theme.tokens.spacing(2.0))
            .child(section_heading(&self.theme, title))
            .child(body)
    }

    fn footer(&self, cx: &mut Context<Self>) -> Div {
        let (prev, next) = self.page.neighbors();
        let mut links = div()
            .grid()
            .grid_cols(self.docs.columns.min(2))
            .gap(self.theme.tokens.spacing(3.0));
        if let Some(page) = prev {
            links = links.child(self.page_link(cx, page, Some("Previous")));
        }
        if let Some(page) = next {
            links = links.child(self.page_link(cx, page, Some("Next")));
        }
        div()
            .flex()
            .flex_col()
            .gap(self.theme.tokens.spacing(5.0))
            .pb(self.theme.tokens.spacing(8.0))
            .child(Separator::new())
            .child(links)
    }

    fn outline(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let mut list = div()
            .flex_none()
            .w(px(208.0))
            .flex()
            .flex_col()
            .border_l_1()
            .border_theme(theme, SemanticColor::Border)
            .px(theme.tokens.spacing(3.0))
            .pt(theme.tokens.spacing(6.0))
            .gap(theme.tokens.spacing(1.0))
            .child(
                div()
                    .w_full()
                    .pb(theme.tokens.spacing(2.0))
                    .child(micro_caption(theme, "On this page")),
            );
        for (index, title) in SECTIONS.iter().copied().enumerate() {
            let title = if index == 0 && self.page == Page::ComponentsOverview {
                "Directory"
            } else {
                title
            };
            let active = self.docs.active_section == index;
            let primary = theme.colors.get(SemanticColor::Primary);
            let focus_ring = theme.colors.get(SemanticColor::FocusRing);
            let hover_bg = theme
                .colors
                .hover_over(theme.colors.get(SemanticColor::Background));
            let mut item = div()
                .id(("outline", index))
                .relative()
                .flex()
                .flex_none()
                .items_center()
                .min_w_0()
                .px(theme.tokens.spacing(3.0))
                .py(theme.tokens.spacing(1.5))
                .rounded_token(&theme.tokens, Radius::Md)
                .border_1()
                .border_color(gpui::transparent_black())
                .when(active, |row| row.bg(gpui::Hsla { a: 0.12, ..primary }))
                .text_color(theme.colors.get(if active {
                    SemanticColor::Primary
                } else {
                    SemanticColor::SecondaryForeground
                }))
                .hover(move |style| style.bg(hover_bg))
                .focus_visible(move |style| style.border_color(focus_ring))
                .track_focus(&self.docs.outline_focus[index])
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    if title == "Usage" {
                        this.docs.code_visible = true;
                    }
                    this.docs.active_section = index;
                    this.content_scroll.scroll_to_top_of_item(index + 1);
                    cx.notify();
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_left()
                        .truncate()
                        .typography_token(
                            &theme.tokens,
                            TextSize::Sm,
                            if active {
                                Weight::SemiBold
                            } else {
                                Weight::Normal
                            },
                            LineHeight::Snug,
                        )
                        .child(title),
                );
            if active {
                // Bar overlaps the container's left border rail:
                // offset by the container px + the 1px rail.
                let rail_offset = -(f32::from(theme.tokens.spacing(3.0))
                    + f32::from(theme.tokens.border_width(BorderWidth::Thin)));
                item = item.child(
                    div()
                        .absolute()
                        .left(px(rail_offset))
                        .top(theme.tokens.spacing(1.0))
                        .bottom(theme.tokens.spacing(1.0))
                        .w(theme.tokens.border_width(BorderWidth::Thick))
                        .rounded_token(&theme.tokens, Radius::Full)
                        .bg(primary),
                );
            }
            list = list.child(item);
        }
        list
    }

    fn article(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let example = self.page.example();
        let api = self.shell_section(
            "API quick reference",
            Card::new()
                .theme(self.theme.clone())
                .style(
                    Style::new()
                        .rounded(f32::from(self.theme.tokens.radius(Radius::Xl)))
                        .bg_semantic(SemanticColor::Surface)
                        .border_semantic(SemanticColor::Border),
                )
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
                .gap(self.theme.tokens.spacing(4.0))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(self.theme.tokens.spacing(2.0))
                        .child(section_heading(&self.theme, "Preview"))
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
        // Scrollbar tracking the same handle: AutoHide appears only
        // while scrolling/hovered (like the sidebar), so no pale
        // track bar sits along the edge at rest.
        div().flex_1().min_w_0().flex().child(article).child(
            Scrollbar::vertical("docs-article-bar", self.content_scroll.clone())
                .visibility(ScrollbarVisibility::AutoHide),
        )
    }
}

impl Render for Showcase {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.window_id_cached.is_none() {
            self.window_id_cached = Some(window.window_handle().window_id());
            cx.observe_window_appearance(window, |this, _, cx| {
                let _ = refresh_system_high_contrast();
                if this.docs.mode.is_none()
                    || (this.docs.high_contrast == HighContrastPreference::System
                        && this.docs.high_contrast_policy
                            == HighContrastThemePolicy::AdaptAllThemes)
                {
                    let density = Some(this.theme.tokens.density);
                    this.sync_appearance(density, cx);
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
        let direction = self.docs.direction;
        plainui::style::with_direction(direction, || {
            let mut row = div().flex_1().min_h_0().flex();
            if direction == StyleDirection::Rtl {
                row = row.flex_row_reverse();
            }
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
                let drawer_side = if direction == StyleDirection::Rtl {
                    EdgeSide::Right
                } else {
                    EdgeSide::Left
                };
                shell = shell.child(
                    Drawer::new()
                        .id("docs-drawer")
                        .config(DrawerConfig::new().side(drawer_side).width(SIDEBAR_WIDTH))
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
        })
    }
}
