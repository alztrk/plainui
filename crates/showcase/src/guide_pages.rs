//! Guide pages: getting started, configuration, styling, layout,
//! responsive/container queries, icons, and interaction. Every demo
//! renders real PlainUI components; code shown is the exact API in
//! use.

use super::Showcase;
use plainui::gpui::{
    Context, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::Theme;
use plainui::tokens::{LineHeight, Radius, TextSize, Weight};

const PRIMARY_STYLE: Style = Style::new()
    .bg_palette(Color::AZURE_600)
    .text_palette(Color::MIST_50)
    .rounded(8.0)
    .px(16.0)
    .py(8.0);
const LARGE_STYLE: Style = Style::new().py(12.0).font_size(18.0);
const DANGER_STYLE: Style = Style::new()
    .bg_palette(Color::SCARLET_600)
    .text_semantic(SemanticColor::DestructiveForeground);
const SAVE_BUTTON_CONFIG: ButtonConfig = ButtonConfig::new()
    .variant(ButtonVariant::PRIMARY)
    .size(ButtonSize::Lg)
    .style(PRIMARY_STYLE)
    .tooltip(TooltipConfig::new("Save changes"));

pub(crate) fn snippet(theme: &Theme, code: &str) -> Div {
    div()
        .p(theme.tokens.spacing(3.0))
        .rounded_token(&theme.tokens, Radius::Md)
        .bg(theme.colors.get(SemanticColor::Muted))
        .font_family("Consolas")
        .text_size(px(12.0))
        .child(code.to_string())
}

pub(crate) fn note(theme: &Theme, text: &str) -> Div {
    div()
        .typography_token(
            &theme.tokens,
            TextSize::Sm,
            Weight::Normal,
            LineHeight::Normal,
        )
        .text_theme(theme, SemanticColor::MutedForeground)
        .child(text.to_string())
}

impl Showcase {
    pub(crate) fn getting_started_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "Installation",
                snippet(theme, "[dependencies]\nplainui = { path = \"../plainui\" }\n\n# …or from a git repository once published."),
            ))
            .child(self.section(
                "Initialization (zero-config)",
                snippet(theme, "use plainui::prelude::*;\n\nfn main() {\n    Application::new()\n        .with_assets(PlainUiAssets::new())\n        .run(|cx| {\n            let _ = PlainUI::init(cx); // plainui.toml discovery, see Configuration\n            // … open windows as usual\n        });\n}"),
            ))
            .child(self.section(
                "Prelude & minimal usage",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(theme, "use plainui::prelude::*;\n\nButton::new(\"Save\")\n    .tooltip(\"Save changes\")\n    .on_click(save_handler)"))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(3.0))
                            .child(Button::new("Plain Button"))
                            .child(
                                Button::new("With tooltip")
                                    .variant(ButtonVariant::Secondary)
                                    .tooltip("Minimal API: one line, zero config"),
                            ),
                    ),
            ))
            .child(self.section(
                "Standard usage",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(theme, "Button::new(\"Save\")\n    .variant(ButtonVariant::Secondary)\n    .size(ButtonSize::Lg)\n    .disabled(false)\n    .tooltip(SAVE_TOOLTIP)"))
                    .child(
                        Button::new("Standard")
                            .variant(ButtonVariant::Secondary)
                            .size(ButtonSize::Lg)
                            .tooltip("Standard builder chain"),
                    ),
            ))
    }

    pub(crate) fn configuration_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let config = PlainUI::config();
        let weak_reload = Self::weak(cx);
        let weak_override = Self::weak(cx);
        let weak_reset = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(self.section(
                "plainui.toml (schema v1)",
                snippet(theme, "schema = 1\n\n[theme]\ndefault = \"system\"\n\n[colors.light]\nprimary = \"#2563EB\"\n\n[radius]\nmd = 8\n\n[spacing]\nunit = 4\n\n[typography]\nfont_family = \"Segoe UI\"\nfont_size = 14\nline_height = 1.5\n\n[tooltip]\nplacement = \"auto\"\ngap = 8\nhover_delay = 300\n\n[components.button]\nvariant = \"solid\"\nsize = \"md\"\n\n[styles.primary_button]\nbackground = \"#2563EB\"\nforeground = \"#FFFFFF\"\nradius = \"lg\"\npadding_x = 16\npadding_y = 8\n\n[styles.primary_button.hover]\nbackground = \"#1D4ED8\"\n\n[tooltips.save]\ntext = \"Save your changes\"\nplacement = \"auto\"\ngap = 8\nhover_delay = 300"),
            ))
            .child(self.section(
                "Discovery order",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(2.0))
                    .child(note(theme, "1. Explicit path (PlainUI::init_with_config)"))
                    .child(note(theme, "2. $PLAINUI_CONFIG environment variable"))
                    .child(note(theme, "3. ./plainui.toml in the working directory"))
                    .child(note(theme, "4. plainui.toml next to the executable"))
                    .child(note(theme, "5. Built-in defaults (zero-config)"))
                    .child(note(theme, "A found-but-invalid file is an error — discovery never silently falls through. The library never creates or modifies config files.")),
            ))
            .child(self.section(
                "Live config state & reload",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, &format!("theme_default = {:?}; tooltip gap override = {:?}; styles registered = {}; tooltips registered = {}", config.theme_default, config.tooltip.gap, config.styles.len(), config.tooltips.len())))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(2.0))
                            .child(Button::new("Reload config").variant(ButtonVariant::Secondary).on_click(move |_e, _w, app| {
                                let _ = weak_reload.update(app, |this, cx| {
                                    match PlainUI::reload(cx) {
                                        Ok(()) => this.last_event = "Config reloaded".to_string(),
                                        Err(e) => this.last_event = format!("Reload failed: {e}"),
                                    }
                                    this.clicks += 1;
                                    cx.notify();
                                });
                            }))
                            .child(Button::new("Radius md = 14px").variant(ButtonVariant::Secondary).on_click(move |_e, _w, app| {
                                let _ = weak_override.update(app, |this, cx| {
                                    let overrides = PlainUIConfig::default().radius(Radius::Md, 14.0);
                                    let _ = PlainUI::builder().auto_discover(false).overrides(overrides).init();
                                    this.last_event = "Programmatic override: radius Md = 14px".to_string();
                                    this.clicks += 1;
                                    cx.notify();
                                });
                            }))
                            .child(Button::new("Reset to defaults").variant(ButtonVariant::Secondary).on_click(move |_e, _w, app| {
                                let _ = weak_reset.update(app, |this, cx| {
                                    let _ = PlainUI::builder().auto_discover(false).init();
                                    this.last_event = "Config reset to built-in defaults".to_string();
                                    this.clicks += 1;
                                    cx.notify();
                                });
                            })),
                    ),
            ))
    }

    pub(crate) fn styling_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "Direct utility styling",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(theme, "Button::new(\"Save\")\n    .bg(Color::AZURE_600)\n    .text_color(Color::MIST_50)\n    .rounded_px(8.0)\n    .px(16.0)\n    .py(8.0)"))
                    .child(
                        Button::new("Save")
                            .bg(Color::AZURE_600)
                            .text_color(Color::MIST_50)
                            .rounded_px(8.0)
                            .px(16.0)
                            .py(8.0),
                    ),
            ))
            .child(self.section(
                "Reusable const styles & composition",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(theme, "const PRIMARY_STYLE: Style = Style::new()\n    .bg_palette(Color::AZURE_600).text_palette(Color::MIST_50)\n    .rounded(8.0).px(16.0).py(8.0);\n\nButton::new(\"Save\").style(PRIMARY_STYLE).style(LARGE_STYLE)"))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(3.0))
                            .child(Button::new("Primary").style(PRIMARY_STYLE))
                            .child(Button::new("Primary large").style(PRIMARY_STYLE).style(LARGE_STYLE))
                            .child(
                                Button::new("Semantic")
                                    .style(Style::new().bg_semantic(SemanticColor::Success).text_semantic(SemanticColor::SuccessForeground).rounded(6.0).px(12.0).py(6.0)),
                            ),
                    ),
            ))
            .child(self.section(
                "Conditional styles (deterministic: base < focus < hover < active)",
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
                                Button::new("Hover me")
                                    .style(PRIMARY_STYLE)
                                    .hover(|s| s.bg_palette(Color::AZURE_700))
                                    .active(|s| s.bg_palette(Color::AZURE_800)),
                            )
                            .child(
                                Button::new("Disabled")
                                    .style(PRIMARY_STYLE)
                                    .disabled_style(|s| s.opacity(0.5))
                                    .disabled(true),
                            ),
                    ),
            ))
            .child(self.section(
                "Component config & custom variants",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(theme, "const SAVE_BUTTON: ButtonConfig = ButtonConfig::new()\n    .variant(ButtonVariant::PRIMARY).size(ButtonSize::Lg)\n    .style(PRIMARY_STYLE).tooltip(SAVE_TOOLTIP);\n\nButton::new(\"Save\").config(SAVE_BUTTON)"))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(3.0))
                            .child(Button::new("Configured").config(SAVE_BUTTON_CONFIG))
                            .child(Button::new("Danger").custom_variant(DANGER_STYLE)),
                    ),
            ))
            .child(self.section(
                "Slots",
                div()
                    .flex()
                    .flex_row()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        Button::new("Download")
                            .leading_icon(Icon::Download.size(18.0))
                            .trailing_icon(Icon::ChevronDown.size(16.0)),
                    )
                    .child(
                        Button::new("Settings")
                            .leading_icon(Icon::Settings.size(18.0).semantic_color(SemanticColor::Primary)),
                    ),
            ))
    }

    pub(crate) fn layout_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "Flex row / column",
                Flex::new()
                    .row()
                    .gap(12.0)
                    .items_center()
                    .child(Button::new("Cancel").variant(ButtonVariant::Secondary))
                    .child(Button::new("Save"))
                    .child(Spacer::new())
                    .child(Badge::new("spacer ↑ pushes right")),
            ))
            .child(self.section(
                "Flex via LayoutConfig preset",
                Flex::new()
                    .config(
                        LayoutConfig::new()
                            .column()
                            .gap(8.0)
                            .padding(12.0)
                            .items_center(),
                    )
                    .child(Badge::new("Column"))
                    .child(Badge::new("Centered")),
            ))
            .child(self.section(
                "Grid (counts)",
                Grid::new()
                    .cols(3)
                    .gap(8.0)
                    .children(
                        ["One", "Two", "Three", "Four", "Five", "Six"]
                            .into_iter()
                            .map(|label| Button::new(label).variant(ButtonVariant::Secondary).into_any_element())
                            .collect::<Vec<_>>(),
                    ),
            ))
            .child(self.section(
                "Advanced Grid (track templates via vendored GPUI patch)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "Explicit tracks: 120px, 1fr, minmax(80px, 2fr) — resize the window and watch the flexible tracks rebalance:"))
                    .child(
                        Grid::new()
                            .column_tracks([
                                GridTrackSize::Px(120.0),
                                GridTrackSize::Fr(1.0),
                                GridTrackSize::MinMax(
                                    std::boxed::Box::new(GridTrackSize::Px(80.0)),
                                    std::boxed::Box::new(GridTrackSize::Fr(2.0)),
                                ),
                            ])
                            .gap(8.0)
                            .children(
                                ["120px", "1fr", "minmax(80px, 2fr)", "A", "B", "C"]
                                    .into_iter()
                                    .map(|label| Button::new(label).variant(ButtonVariant::Secondary).into_any_element())
                                    .collect::<Vec<_>>(),
                            ),
                    )
                    .child(note(theme, "repeat(auto-fit, minmax(140px, 1fr)) — tracks are created/collapsed to fit the width:"))
                    .child(
                        Grid::new()
                            .columns_auto_fit(140.0)
                            .gap(8.0)
                            .children(
                                ["Auto", "fit", "tracks", "wrap", "to", "width", "here", "now"]
                                    .into_iter()
                                    .map(|label| Button::new(label).variant(ButtonVariant::Secondary).into_any_element())
                                    .collect::<Vec<_>>(),
                            ),
                    ),
            ))
            .child(self.section(
                "Stack, Center, Wrap, Split",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        HStack()
                            .child(Badge::new("HStack 1"))
                            .child(Badge::new("HStack 2")),
                    )
                    .child(
                        Center::new()
                            .style(Style::new().h(64.0).bg_semantic(SemanticColor::Muted))
                            .child(Badge::new("Centered")),
                    )
                    .child(
                        Wrap()
                            .gap(6.0)
                            .children(
                                ["Wrap", "items", "flow", "onto", "new", "lines"]
                                    .into_iter()
                                    .map(|label| Badge::new(label).into_any_element())
                                    .collect::<Vec<_>>(),
                            ),
                    )
                    .child(
                        Split::horizontal()
                            .ratio(0.35)
                            .gap(12.0)
                            .first(Badge::new("First pane (35%)"))
                            .second(Badge::new("Second pane (65%)")),
                    ),
            ))
            .child(self.section(
                "Scoped theme (Container)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "Children built inside the Dark container resolve against the dark theme; siblings outside stay light:"))
                    .child(
                        Container::new()
                            .theme(Theme::dark())
                            .style(Style::new().p(12.0).bg_semantic(SemanticColor::Surface).rounded(8.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .gap(theme.tokens.spacing(2.0))
                                    .child(Button::new("Dark scoped"))
                                    .child(Badge::new("dark inside")),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(2.0))
                            .child(Button::new("Light sibling"))
                            .child(Badge::new("light outside")),
                    ),
            ))
    }

    pub(crate) fn responsive_page(&self) -> Div {
        let theme = &self.theme;
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "Viewport-responsive layout (resize the window)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "Column below the md breakpoint (768px), row at/above it:"))
                    .child(
                        Flex::new()
                            .column()
                            .gap(8.0)
                            .responsive(
                                ResponsiveCondition::breakpoint("md"),
                                LayoutConfig::new().row(),
                            )
                            .child(Badge::new("First"))
                            .child(Badge::new("Second"))
                            .child(Badge::new("Third")),
                    ),
            ))
            .child(self.section(
                "Responsive padding via wrapper",
                Responsive::new(
                    Card::new()
                        .title("Card")
                        .child(div().child("Padding grows at the md breakpoint.")),
                )
                .viewport(
                    ResponsiveCondition::breakpoint("md"),
                    Style::new().p(24.0),
                )
                .theme(theme.clone()),
            ))
            .child(self.section(
                "Container query (resize the window; container is 320px wide)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "Inner flex is a row while the named container is wide, column when narrow (condition evaluated from the measured container, previous frame — no feedback loop):"))
                    .child(
                        Container::new()
                            .query_container("content")
                            .style(Style::new().w(320.0).h(96.0).bg_semantic(SemanticColor::Muted).rounded(8.0))
                            .child(
                                Flex::new()
                                    .row()
                                    .gap(8.0)
                                    .container_query(
                                        "content",
                                        ContainerCondition::new().max_width(400.0),
                                        LayoutConfig::new().column(),
                                    )
                                    .child(Badge::new("A"))
                                    .child(Badge::new("B")),
                            ),
                    ),
            ))
    }

    pub(crate) fn icons_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak = Self::weak(cx);
        let pack = self.icon_pack;
        let meta = pack.meta();
        let styles: &[&str] = meta.map_or(&[], |meta| meta.styles);
        let style = if styles.is_empty() {
            pack.default_style()
        } else {
            styles[self.icon_style_index.min(styles.len() - 1)]
        };
        let query = self.icon_search_input.read(cx).value().to_lowercase();
        let all_names = pack_icon_names(pack);
        let filtered: Vec<&str> = all_names
            .iter()
            .copied()
            .filter(|name| query.is_empty() || name.contains(&query))
            .collect();
        const PAGE_SIZE: usize = 96;
        let page_count = filtered.len().div_ceil(PAGE_SIZE).max(1);
        let page = self.icon_page.min(page_count - 1);
        let page_names = &filtered[page * PAGE_SIZE..((page + 1) * PAGE_SIZE).min(filtered.len())];
        let color_roles = [
            SemanticColor::Foreground,
            SemanticColor::Primary,
            SemanticColor::Destructive,
            SemanticColor::MutedForeground,
        ];
        let color_role = color_roles[self.icon_color_index.min(color_roles.len() - 1)];
        let stroke_supported = supports_stroke(pack, style);
        let pascal = |name: &str| -> String {
            name.split('-')
                .map(|part| {
                    let mut chars = part.chars();
                    match chars.next() {
                        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                        None => String::new(),
                    }
                })
                .collect()
        };
        let cells: Vec<gpui::AnyElement> = page_names
            .iter()
            .map(|name| {
                let icon = PackIcon::new(pack, name, style);
                let snippet_text = format!("Icon::new({}::{})", pack.name(), pascal(name));
                let weak_cell = weak.clone();
                let snippet_cell = snippet_text.clone();
                div()
                    .id((
                        "icon-cell",
                        name.bytes().fold(0usize, |hash, byte| {
                            hash.wrapping_mul(31).wrapping_add(usize::from(byte))
                        }),
                    ))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(theme.tokens.spacing(1.0))
                    .cursor(gpui::CursorStyle::PointingHand)
                    .on_click(move |_event, _window, app| {
                        let _ = weak_cell.update(app, |this, cx| {
                            this.last_event = format!("Copied: {snippet_cell}");
                            cx.notify();
                        });
                        app.write_to_clipboard(plainui::gpui::ClipboardItem::new_string(
                            snippet_cell.clone(),
                        ));
                    })
                    .child(
                        Icon::from_source(IconSource::Pack(icon)).config(
                            IconConfig::new()
                                .size(self.icon_size)
                                .color(StyleColor::Semantic(color_role))
                                .stroke_width(if stroke_supported {
                                    self.icon_stroke
                                } else {
                                    0.0
                                }),
                        ),
                    )
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Xs,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child((*name).to_string()),
                    )
                    .into_any_element()
            })
            .collect();
        let pack_button = |weak: &plainui::gpui::WeakEntity<Self>, target: IconPack| {
            let weak = weak.clone();
            move |_event: &gpui::ClickEvent,
                  _window: &mut gpui::Window,
                  app: &mut plainui::gpui::App| {
                let _ = weak.update(app, |this, cx| {
                    this.icon_pack = target;
                    this.icon_style_index = 0;
                    this.icon_page = 0;
                    cx.notify();
                });
            }
        };
        let stroke_note = if stroke_supported {
            format!("stroke {:.1}", self.icon_stroke)
        } else {
            "stroke: fill-based style (not adjustable)".to_string()
        };
        let meta_line = match meta {
            Some(meta) => format!(
                "{} — {} icons, styles: {} — upstream {}, license {} (see THIRD_PARTY_ICONS.md).",
                pack.name(),
                meta.icon_count,
                meta.styles.join(", "),
                meta.upstream,
                meta.license_id
            ),
            None => "Core set: 38 original stroke icons (always available).".to_string(),
        };
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "Icon packs (offline, lazy, feature-gated)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, &meta_line))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(2.0))
                            .children(
                                IconPack::ALL
                                    .into_iter()
                                    .filter(|candidate| candidate.enabled() || *candidate == IconPack::Core)
                                    .map(|candidate| {
                                        Button::new(candidate.name())
                                            .variant(if candidate == pack {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Ghost
                                            })
                                            .on_click(pack_button(&weak, candidate))
                                            .into_any_element()
                                    })
                                    .collect::<Vec<_>>(),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(theme.tokens.spacing(2.0))
                            .child(self.icon_search_input.clone())
                            .children(
                                styles
                                    .iter()
                                    .enumerate()
                                    .map(|(index, style_name)| {
                                        let weak = weak.clone();
                                        Button::new(*style_name)
                                            .variant(if index == self.icon_style_index.min(styles.len().saturating_sub(1)) {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Ghost
                                            })
                                            .on_click(move |_event: &gpui::ClickEvent, _window, app| {
                                                let _ = weak.update(app, |this, cx| {
                                                    this.icon_style_index = index;
                                                    this.icon_page = 0;
                                                    cx.notify();
                                                });
                                            })
                                            .into_any_element()
                                    })
                                    .collect::<Vec<_>>(),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap(theme.tokens.spacing(3.0))
                            .child(
                                div()
                                    .w(px(160.0))
                                    .child(
                                        Slider::new("icon-size", 12.0, 48.0, self.icon_size)
                                            .on_change({
                                                let weak = weak.clone();
                                                move |value, _window, app| {
                                                    let _ = weak.update(app, |this, cx| {
                                                        this.icon_size = value;
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    ),
                            )
                            .child(note(theme, &format!("size {:.0}px", self.icon_size)))
                            .child(
                                div()
                                    .w(px(120.0))
                                    .child(
                                        Slider::new("icon-stroke", 0.5, 3.0, self.icon_stroke)
                                            .on_change({
                                                let weak = weak.clone();
                                                move |value, _window, app| {
                                                    let _ = weak.update(app, |this, cx| {
                                                        this.icon_stroke = value;
                                                        cx.notify();
                                                    });
                                                }
                                            }),
                                    ),
                            )
                            .child(note(theme, &stroke_note))
                            .children(
                                color_roles
                                    .iter()
                                    .enumerate()
                                    .map(|(index, _role)| {
                                        let weak = weak.clone();
                                        Button::new(format!("color {index}"))
                                            .variant(if index == self.icon_color_index {
                                                ButtonVariant::Secondary
                                            } else {
                                                ButtonVariant::Ghost
                                            })
                                            .on_click(move |_event: &gpui::ClickEvent, _window, app| {
                                                let _ = weak.update(app, |this, cx| {
                                                    this.icon_color_index = index;
                                                    cx.notify();
                                                });
                                            })
                                            .into_any_element()
                                    })
                                    .collect::<Vec<_>>(),
                            ),
                    ),
            ))
            .child(self.section(
                &format!("Icons — page {} of {}, {} matching", page + 1, page_count, filtered.len()),
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(Grid::new().cols(8).gap(12.0).children(cells))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(theme.tokens.spacing(3.0))
                            .child(
                                Button::new("Previous")
                                    .disabled(page == 0)
                                    .on_click({
                                        let weak = weak.clone();
                                        move |_event: &gpui::ClickEvent, _window, app| {
                                            let _ = weak.update(app, |this, cx| {
                                                this.icon_page = this.icon_page.saturating_sub(1);
                                                cx.notify();
                                            });
                                        }
                                    }),
                            )
                            .child(note(theme, "Click an icon to copy its Rust snippet. Only this page of icons is rendered (metadata search over static indexes; no asset parsing)."))
                            .child(
                                Button::new("Next")
                                    .disabled(page + 1 >= page_count)
                                    .on_click({
                                        let weak = weak.clone();
                                        move |_event: &gpui::ClickEvent, _window, app| {
                                            let _ = weak.update(app, |this, cx| {
                                                if this.icon_page + 1 < page_count {
                                                    this.icon_page += 1;
                                                }
                                                cx.notify();
                                            });
                                        }
                                    }),
                            ),
                    ),
            ))
            .child(self.section(
                "Semantic mapping & custom SVG",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(3.0))
                            .children(
                                SemanticIcon::ALL
                                    .into_iter()
                                    .take(14)
                                    .map(|role| {
                                        div()
                                            .flex()
                                            .flex_col()
                                            .items_center()
                                            .gap(theme.tokens.spacing(1.0))
                                            .child(Icon::semantic(role).size(20.0))
                                            .child(
                                                div()
                                                    .typography_token(
                                                        &theme.tokens,
                                                        TextSize::Xs,
                                                        Weight::Normal,
                                                        LineHeight::Snug,
                                                    )
                                                    .text_theme(theme, SemanticColor::MutedForeground)
                                                    .child(role.name().to_string()),
                                            )
                                            .into_any_element()
                                    })
                                    .collect::<Vec<_>>(),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(theme.tokens.spacing(4.0))
                            .child(Icon::from_source(plainui::svg!("assets/logo.svg")).size(32.0))
                            .child(note(theme, "Custom SVG via svg! macro (compile-time embedded). Semantic icons resolve explicit > override > pack mapping > core fallback.")),
                    )
                    .child(snippet(
                        theme,
                        "use plainui::prelude::*;\nuse plainui::icons::lucide::*;\n\nIcon::new(Search)\nButton::new(\"Save\").icon(Save)\nIcon::new(Heart.size(20.0))\nconst FAVORITE: IconConfig = IconConfig::new().size(24.0);\n\nPlainUIConfig::new().icons(IconPack::Lucide)\n// TOML: [icons] pack = \"lucide\"  ·  [icons.semantic] search = \"tabler:search\"",
                    )),
            ))
    }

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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(self.section(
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
            .child(self.section(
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

    pub(crate) fn utilities_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_observed = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(self.section(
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
                                    .rounded(8.0),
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
                            .style(Style::new().visibility(plainui::style::StyleVisibility::Hidden).bg_semantic(SemanticColor::Primary).p(12.0).rounded(8.0))
                            .child(div().child("hidden")),
                    )
                    .child(
                        PlainBox::new()
                            .style(Style::new().p(12.0).bg_semantic(SemanticColor::Muted).rounded(8.0))
                            .child(div().child("visible")),
                    ),
            ))
            .child(self.section(
                "Positioning (relative parent, absolute badge)",
                PlainBox::new()
                    .style(Style::new().relative().w(180.0).h(72.0).bg_semantic(SemanticColor::Muted).rounded(8.0))
                    .child(
                        div()
                            .absolute()
                            .top(px(8.0))
                            .right(px(8.0))
                            .px(px(6.0))
                            .rounded(px(999.0))
                            .bg(theme.colors.get(SemanticColor::Primary))
                            .text_theme(theme, SemanticColor::PrimaryForeground)
                            .child("+1"),
                    ),
            ))
            .child(self.section(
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
                        PlainBox::new().style(Style::new().bg_semantic(SemanticColor::Primary).p(12.0).rounded(8.0)).child(div().child("header")),
                        "header",
                    )
                    .child_in_area(
                        PlainBox::new().style(Style::new().bg_semantic(SemanticColor::Muted).p(12.0).rounded(8.0)).child(div().child("nav")),
                        "nav",
                    )
                    .child_in_area(
                        PlainBox::new().style(Style::new().bg_semantic(SemanticColor::Background).p(12.0).rounded(8.0)).child(div().child("main")),
                        "main",
                    ),
            ))
            .child(self.section(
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
                    .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(8.0).p(12.0))
                    .hover_style(Style::new().bg_semantic(SemanticColor::Primary))
                    .child(div().child("Hover this scope")),
            ))
            .child(self.section(
                "Observers (resize writes to the event line)",
                Observed::new(
                    PlainBox::new()
                        .style(Style::new().bg_semantic(SemanticColor::Muted).p(12.0).rounded(8.0))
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
                                .style(Style::new().bg_semantic(SemanticColor::Primary).text_semantic(SemanticColor::PrimaryForeground).rounded(999.0).px(12.0).py(6.0))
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
            .child(self.section(
                "Viewport + container units",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        PlainBox::new()
                            .style(Style::new().w_vw(18.0).h_vh(6.0).bg_semantic(SemanticColor::Muted).rounded(8.0).p(8.0))
                            .child(div().child("18vw × 6vh")),
                    )
                    .child(note(theme, "50cqw of the named container below (resize the window):"))
                    .child(
                        Container::new()
                            .query_container("util-units")
                            .id("util-units-box")
                            .style(Style::new().w(320.0).bg_semantic(SemanticColor::Background).rounded(8.0))
                            .child(
                                PlainBox::new()
                                    .style(Style::new().w_cqw(50.0).h_cqh(100.0).bg_semantic(SemanticColor::Primary).rounded(8.0).p(8.0))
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
                            .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(8.0).p(8.0)),
                    )
                    .child(
                        Intrinsic::new(div().child("min-content wraps"))
                            .w_min_content()
                            .h_max_content()
                            .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(8.0).p(8.0)),
                    )
                    .child(
                        PlainBox::new()
                            .style(Style::new().w_fit_content(120.0).bg_semantic(SemanticColor::Muted).rounded(8.0).p(8.0))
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
                                    .style(Style::new().ms(16.0).ps(12.0).bg_semantic(SemanticColor::Muted).rounded(8.0))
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
            .child(self.section(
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
                            .style(Style::new().w(220.0).bg_semantic(SemanticColor::Muted).rounded(8.0).p(8.0))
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
                                    .rounded(8.0)
                                    .p(8.0),
                            )
                            .child(div().child("overlay — pointer-events: none")),
                    ),
            ))
            .child(self.section(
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
                                    .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(8.0).p(8.0))
                                    .hover_style(Style::new().bg_semantic(SemanticColor::Primary))
                                    .child(div().child("Hover source")),
                            )
                            .child(
                                StyleScope::new("peer-target")
                                    .style(Style::new().bg_semantic(SemanticColor::Background).rounded(8.0).p(8.0))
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
                                            .style(Style::new().bg_semantic(SemanticColor::Muted).rounded(8.0).p(8.0))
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
                            .style(Style::new().rounded(8.0).p(8.0))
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
                                        .style(Style::new().bg_semantic(SemanticColor::Primary).text_semantic(SemanticColor::PrimaryForeground).rounded(8.0).p(8.0))
                                        .child(div().child("Fades as you scroll")),
                                )
                                .range(0.0, 120.0)
                                .opacity(1.0, 0.15),
                            )
                            .child(div().h(px(420.0)).child("Tall content…")),
                    ),
            ))
    }

    pub(crate) fn compositions_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let weak_save = Self::weak(cx);
        let weak_reset = Self::weak(cx);
        let weak_connect = Self::weak(cx);
        let weak_cancel = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Settings card (real components, uncontrolled handles)",
                    PlainBox::new()
                        .style(
                            Style::new()
                                .bg_semantic(SemanticColor::Muted)
                                .rounded(12.0)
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
                                .rounded(12.0)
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
                self.section(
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
                                .rounded(px(999.0))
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
                                        .rounded(px(999.0))
                                        .bg(theme.colors.get(SemanticColor::Background)),
                                ),
                        )
                        .child(Label::new("Click the switch")),
                ),
            )
            .child(
                self.section(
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
                                            Style::new().rounded(8.0).px(12.0).py(8.0).bg_semantic(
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
                self.section(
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
                                        .rounded(8.0)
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
                self.section(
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
                                .rounded(8.0)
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
                self.section(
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
                                .rounded(px(999.0))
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
                                        .rounded(px(999.0))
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
                self.section(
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
                self.section(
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
                                        .rounded(px(999.0))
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
                                                .rounded(px(999.0))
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Signal + derived signal",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(note(theme, &format!("count = {} · doubled (derived) = {} — buttons set the signal; the derived value recomputes through its subscription.", self.counter_signal.get(), self.doubled_signal.get())))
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
                self.section(
                    "Form (validated fields bound to text inputs)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(note(theme, "Name is required; age must parse as a number in 0..=150. Type into the fields — errors update live; submit marks everything touched."))
                        .child(div().w(px(300.0)).child(self.form_name_input.clone()))
                        .child(div().w(px(300.0)).child(self.form_age_input.clone()))
                        .child(error_lines)
                        .child(note(theme, &format!("values: name={:?} age={} valid={}", form_name.value(), form_age.value(), form.is_valid())))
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
                    Box::new(plainui::gpui::ElementId::Name("palette".into())),
                    command.id.into(),
                );
                results = results.child(command_button(&registry, command.id, element_id));
            }
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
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
                self.section(
                    "Fuzzy palette (registry.query over title/id/category)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(div().w(px(320.0)).child(self.command_search_input.clone()))
                        .child(note(theme, &format!("{} command(s) registered · counter = {}", registry.len(), self.counter_signal.get())))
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
                    Box::new(plainui::gpui::ElementId::Name("nav".into())),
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Router state",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(note(theme, &format!("current: {current} · history index {}/{:?} · {user_line}", router.index(), router.entries())))
                        .child(note(theme, &format!("persisted (MemoryStore): {}", if store_snapshot.is_empty() { "(empty)".to_string() } else { store_snapshot })))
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
                self.section(
                    "Guard (/admin blocked unless allowed)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(note(theme, &format!("admin allowed: {}", admin_allowed.get())))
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
            info_lines = info_lines.child(note(theme, &line));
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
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
        let loaded = chain
            .load("demo/hello.txt")
            .ok()
            .flatten()
            .map(|bytes| String::from_utf8_lossy(&bytes).trim().to_string())
            .unwrap_or_else(|| "(missing)".to_string());
        let listed = chain
            .list("demo/")
            .map(|entries| {
                entries
                    .iter()
                    .map(|entry| entry.as_ref())
                    .collect::<Vec<_>>()
                    .join(", ")
            })
            .unwrap_or_default();
        let locale = self.translator.locale();
        let locale_button = |label: &'static str, tag: &'static str| {
            let weak_locale = weak_locale.clone();
            let translator = self.translator.clone();
            Button::with_id(
                plainui::gpui::ElementId::NamedChild(
                    Box::new(plainui::gpui::ElementId::Name("locale".into())),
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Asset chain (embedded → memory, first hit wins)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(2.0))
                        .child(note(theme, &format!("load(\"demo/hello.txt\") = {loaded:?}")))
                        .child(note(theme, &format!("list(\"demo/\") = [{listed}]")))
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
                self.section(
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
                        .child(note(theme, &format!("locale: {locale} · hello: {}", self.translator.t("hello"))))
                        .child(note(theme, &self.translator.tf("welcome", &[("name", "Ada".to_string())])))
                        .child(note(theme, &format!("one: {} · many: {}", self.translator.tp("items", 1, &[("count", "1".to_string())]), self.translator.tp("items", 5, &[("count", "5".to_string())]))))
                        .child(note(theme, &format!("1234567.89 formats as {}", format_number(&locale, 1_234_567.89)))),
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(
                self.section(
                    "Diagnostics (live registry + renderer facts)",
                    self.preview(diagnostics),
                ),
            )
            .child(
                self.section(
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
                    .gap(px(8.0))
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(note(theme, "Dark bases: DesignSystem::preset_dark(kind). Lookup: DesignSystem::preset_named(\"material\"). Headless: Plain Modern tokens with the no-visual-opinion contract — restyle via StyleProps/custom variants."))
            .child(systems)
    }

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
        let theme_density = self.recipe_theme_density.get();
        let mut theme_system = DesignSystem::preset(DesignSystemKind::PlainModern)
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
        let theme_preview = theme_system.with_scoped(|| {
            div()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .gap(px(8.0))
                .child(Button::new("Theme preview primary"))
                .child(Badge::new("Badge"))
                .child(div().child("Scoped theme preview".to_string()))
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
            .gap(theme.tokens.spacing(8.0))
            .child(self.event_line())
            .child(note(theme, "Recipes are complete specialized designs built only from public PlainUI API — copyable patterns, not core components. Sliders below are mouse-draggable; previews update live."))
            .child(
                self.section(
                    "Recipe: Color Picker (HSL sliders + swatch + hex)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(div().w(px(220.0)).h(px(64.0)).rounded(px(8.0)).bg(picked))
                        .child(note(theme, &format!("HSL({hue:.0}, {:.0}%, {:.0}%) · HEX {hex}", sat * 100.0, light * 100.0)))
                        .child(slider_row("recipe-hue", "Hue", self.recipe_color_h.clone(), 0.0, 360.0, None))
                        .child(slider_row("recipe-sat", "Saturation", self.recipe_color_s.clone(), 0.0, 1.0, Some(0.01)))
                        .child(slider_row("recipe-light", "Lightness", self.recipe_color_l.clone(), 0.0, 1.0, Some(0.01))),
                ),
            )
            .child(
                self.section(
                    "Recipe: Gradient Editor (angle + midpoint)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(
                            PlainBox::new()
                                .style(Style::new().w(420.0).h(80.0).rounded(8.0))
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
                self.section(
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
                self.section(
                    "Recipe: Easing Editor (cubic Bézier curve)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(note(theme, &format!("Easing::cubic_bezier({:.2}, {:.2}, {:.2}, {:.2})", self.recipe_ease_x1.get(), self.recipe_ease_y1.get(), self.recipe_ease_x2.get(), self.recipe_ease_y2.get())))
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
                self.section(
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
                self.section(
                    "Recipe: Theme Builder (accent hue + radius scale + density, scoped)",
                    div()
                        .flex()
                        .flex_col()
                        .gap(theme.tokens.spacing(3.0))
                        .child(theme_preview)
                        .child(slider_row("recipe-theme-hue", "Accent hue", self.recipe_theme_hue.clone(), 0.0, 360.0, None))
                        .child(slider_row("recipe-theme-radius", "Radius scale", self.recipe_theme_radius.clone(), 0.0, 2.0, Some(0.05)))
                        .child(note(theme, "Density: use the Density buttons in the Design Systems page pattern — here the scoped system keeps Comfortable unless changed in code (.with_density).")),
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
    }

    pub(crate) fn gpu_playground_page(&self) -> Div {
        let theme = &self.theme;
        let caps = plainui::rendering::RendererCapabilities::current();
        let swatch = |id: &'static str, color: plainui::gpui::Hsla, mode: BlendMode| {
            EffectView::new(
                id,
                div()
                    .w(px(72.0))
                    .h(px(48.0))
                    .rounded(px(8.0))
                    .bg(color)
                    .into_any_element(),
                EffectConfig::new().blend_mode(mode).isolate(true),
            )
            .into_any_element()
        };
        let grade = AdvancedGradientConfig::linear(
            90.0,
            StyleColor::Semantic(SemanticColor::Primary),
            StyleColor::Semantic(SemanticColor::Accent),
        );
        let mask_linear = MaskConfig {
            source: MaskSource::Linear {
                angle_deg: 90.0,
                from: StyleColor::Custom(plainui::gpui::Hsla {
                    h: 0.0,
                    s: 0.0,
                    l: 1.0,
                    a: 1.0,
                }),
                to: StyleColor::Custom(plainui::gpui::Hsla {
                    h: 0.0,
                    s: 0.0,
                    l: 1.0,
                    a: 0.0,
                }),
            },
            mode: MaskMode::Alpha,
            uv_scale: [1.0, 1.0],
            uv_offset: [0.0, 0.0],
        };
        let mesh = GradientMeshConfig::new(3, 3)
            .point(0, 0, StyleColor::Semantic(SemanticColor::Primary))
            .point(2, 0, StyleColor::Semantic(SemanticColor::Success))
            .point(1, 1, StyleColor::Semantic(SemanticColor::Warning))
            .point(0, 2, StyleColor::Semantic(SemanticColor::Destructive))
            .point(2, 2, StyleColor::Semantic(SemanticColor::Info));
        let material = ShaderMaterial::new(ShaderConfig::new(
            "float4 custom_fragment(float4 position : SV_Position, float2 src : TEXCOORD0, uint quad_id : TEXCOORD1) : SV_Target { CustomQuad q = custom_quads[quad_id]; float2 uv = src / global_viewport_size; float4 col = t_sprite.Sample(s_sprite, uv); float3 tint = q.uniforms[0].rgb; float amt = q.uniforms[1].x; return float4(lerp(col.rgb, tint, amt * col.a), col.a); }",
        ))
        .param("tint", ShaderUniform::Color(plainui::gpui::Hsla { h: 210.0, s: 0.15, l: 0.85, a: 1.0 }))
        .param("amount", ShaderUniform::Scalar(0.85));
        let material_effect = match ShaderMaterialInstance::new(material).resolve() {
            Ok(config) => config,
            Err(_) => EffectConfig::new(),
        };
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "GPU overview (platform capabilities)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(2.0))
                    .child(note(theme, &format!("fx capture/composite: {} | backdrop sampling: {} | content blur: {} | backdrop blur: {} | colour filters: {}", caps.backdrop_sampling, caps.backdrop_sampling, caps.content_blur, caps.backdrop_blur, caps.subtree_color_filter)))
                    .child(note(theme, &format!("custom shaders: {} | blend modes: {} | subtree transforms: {} | gradient cache entries: {}", caps.custom_shader, caps.blend_modes, caps.subtree_transform, plainui::rendering::gradient_cache_len())))
                    .child(note(theme, "Per-window adapter/feature-level/device-generation and estimated resource bytes: RendererCapabilities::current_for(window) + resource_diagnostics(window) in code (estimates, not driver measurements).")),
            ))
            .child(self.section(
                "Blend modes + isolation (over a gradient)",
                div()
                    .relative()
                    .w(px(420.0))
                    .h(px(120.0))
                    .child(
                        PlainBox::new()
                            .style(Style::new().w(420.0).h(120.0).rounded(8.0))
                            .effect("gpu-blend-bg", EffectConfig::new().advanced_gradient(grade)),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(2.0))
                            .items_center()
                            .px(px(12.0))
                            .children([
                                swatch("gpu-blend-multiply", plainui::gpui::Hsla { h: 0.0, s: 0.7, l: 0.55, a: 0.9 }, BlendMode::Multiply),
                                swatch("gpu-blend-screen", plainui::gpui::Hsla { h: 120.0, s: 0.6, l: 0.55, a: 0.9 }, BlendMode::Screen),
                                swatch("gpu-blend-overlay", plainui::gpui::Hsla { h: 240.0, s: 0.7, l: 0.55, a: 0.9 }, BlendMode::Overlay),
                                swatch("gpu-blend-difference", plainui::gpui::Hsla { h: 300.0, s: 0.7, l: 0.55, a: 0.9 }, BlendMode::Difference),
                                swatch("gpu-blend-plus", plainui::gpui::Hsla { h: 45.0, s: 0.85, l: 0.5, a: 0.85 }, BlendMode::Plus),
                            ]),
                    ),
            ))
            .child(self.section(
                "Isolation group (group opacity)",
                EffectView::new(
                    "gpu-isolate",
                    div()
                        .flex()
                        .flex_row()
                        .gap(theme.tokens.spacing(2.0))
                        .child(div().w(px(40.0)).h(px(40.0)).rounded(px(8.0)).bg(theme.colors.get(SemanticColor::Destructive)))
                        .child(div().w(px(40.0)).h(px(40.0)).rounded(px(8.0)).ml(px(-16.0)).bg(theme.colors.get(SemanticColor::Primary)))
                        .into_any_element(),
                    EffectConfig::new().isolate(true).opacity(0.55),
                ),
            ))
            .child(self.section(
                "Gradient mask (alpha fades out)",
                EffectView::new(
                    "gpu-mask",
                    div()
                        .w(px(320.0))
                        .h(px(56.0))
                        .rounded(px(8.0))
                        .bg(theme.colors.get(SemanticColor::Primary))
                        .into_any_element(),
                    EffectConfig::new().mask(mask_linear),
                ),
            ))
            .child(self.section(
                "Gradient mesh foundation (3x3 bilinear)",
                EffectView::new(
                    "gpu-mesh",
                    div().w(px(320.0)).h(px(56.0)).into_any_element(),
                    EffectConfig::new().mesh_gradient(mesh),
                ),
            ))
            .child(self.section(
                "Shader material (typed params, multi-slot uniforms)",
                EffectView::new(
                    "gpu-material",
                    div()
                        .w(px(320.0))
                        .h(px(56.0))
                        .rounded(px(8.0))
                        .bg(theme.colors.get(SemanticColor::Primary))
                        .into_any_element(),
                    material_effect,
                ),
            ))
            .child(self.section(
                "Per-edge borders + interpolation routing",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "border_widths(top, right, bottom, left) overrides the uniform width per edge on both effect paths."))
                    .child(EffectView::new(
                        "gpu-edge-borders",
                        div()
                            .w(px(220.0))
                            .h(px(56.0))
                            .rounded(px(8.0))
                            .bg(theme.colors.get(SemanticColor::Surface))
                            .into_any_element(),
                        EffectConfig::new()
                            .border(StyleColor::Semantic(SemanticColor::Primary), 1.0)
                            .border_widths(1.0, 6.0, 1.0, 6.0),
                    ))
                    .child(note(theme, "Non-default gradient interpolation (here linear RGB) routes to the texture rasterizer that honours the setting; the GPU shader path stays OKLCH (gpu_exact())."))
                    .child(EffectView::new(
                        "gpu-interp-routing",
                        div().w(px(220.0)).h(px(40.0)).rounded(px(8.0)).into_any_element(),
                        EffectConfig::new().advanced_gradient(
                            AdvancedGradientConfig::linear(
                                90.0,
                                StyleColor::Semantic(SemanticColor::Primary),
                                StyleColor::Semantic(SemanticColor::Accent),
                            )
                            .interpolation(plainui::effects::GradientInterpolation::LinearRgb),
                        ),
                    )),
            ))
    }

    pub(crate) fn glass_page(&self) -> Div {
        let theme = &self.theme;
        let renderer_caps = RendererCapabilities::current();
        let caps = plainui::glass::GlassCapabilities {
            custom_optics: renderer_caps.custom_shader,
            backdrop_blur: renderer_caps.backdrop_sampling,
            tint_only: !renderer_caps.backdrop_sampling,
        };
        let chip = |id: &'static str, label: &'static str, material: GlassMaterial| {
            div()
                .px(px(14.0))
                .py(px(10.0))
                .text_theme(theme, SemanticColor::Foreground)
                .child(label.to_string())
                .glass(id, material, theme)
                .into_any_element()
        };
        let grade = AdvancedGradientConfig::linear(
            35.0,
            StyleColor::Semantic(SemanticColor::Primary),
            StyleColor::Semantic(SemanticColor::Accent),
        );
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(self.section(
                "Capability truth (this window)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(2.0))
                    .child(note(theme, &format!("full glass optics (custom shader): {} | backdrop blur composition: {} | tint-only composition: {}", caps.custom_optics, caps.backdrop_blur, caps.tint_only)))
                    .child(note(theme, "On DirectX the built-in glass fragment refracts/blurs the live backdrop per pixel. On Blade the fx backdrop blur composition renders (no optics terms); on Metal only the translucent tint composition renders. Nothing is faked.")),
            ))
            .child(self.section(
                "Materials over a live gradient backdrop",
                div()
                    .relative()
                    .w(px(520.0))
                    .h(px(190.0))
                    .child(
                        PlainBox::new()
                            .style(Style::new().w(520.0).h(190.0).rounded(10.0))
                            .effect("glass-backdrop", EffectConfig::new().advanced_gradient(grade)),
                    )
                    .child(
                        div()
                            .absolute()
                            .inset_0()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(3.0))
                            .items_center()
                            .p(px(16.0))
                            .children([
                                chip("glass-liquid", "Liquid", GlassMaterial::liquid()),
                                chip("glass-frosted", "Frosted", GlassMaterial::frosted()),
                                chip("glass-clear", "Clear", GlassMaterial::clear()),
                                chip("glass-acrylic", "Acrylic", GlassMaterial::acrylic()),
                                chip("glass-smoked", "Smoked", GlassMaterial::smoked()),
                                chip("glass-prismatic", "Prismatic", GlassMaterial::prismatic()),
                            ]),
                    ),
            ))
            .child(self.section(
                "Reduced transparency (opaque surface, no backdrop sampling)",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(note(theme, "resolve(theme, true) / GlassMaterial::reduced_transparency(true): opaque tint + border + radius + shadow only."))
                    .child(
                        div()
                            .px(px(14.0))
                            .py(px(10.0))
                            .child("Frosted, reduced".to_string())
                            .glass_resolved(
                                "glass-reduced",
                                GlassMaterial::frosted(),
                                theme,
                                true,
                            )
                            .into_any_element(),
                    ),
            ))
            .child(self.section(
                "Custom material + named TOML preset",
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(3.0))
                    .child(snippet(theme, "let panel = GlassMaterial::liquid()\n    .tint(StyleColor::Semantic(SemanticColor::Surface))\n    .thickness(22.0)\n    .quality(GlassQuality::High);\nchip.glass(\"panel\", panel, &theme);\n\n// [glass.brand] in plainui.toml, then:\nchip.glass_preset(\"brand-chip\", \"brand\", &theme); // unknown names fall back to frosted"))
                    .child(note(theme, "Animated materials: GlassMaterial::lerp / Interpolate drives fields through the Motion engine; the compiled pipeline never changes. Nested glass composites in paint order (each layer samples the already-painted backdrop).")),
            ))
    }
}
