//! PlainUI Design System Showcase.
//!
//! A permanent native GPUI development application for inspecting and
//! exercising the PlainUI design system (Phase 1: colours, semantic
//! colours, typography, spacing, radius, shadows, themes, tokens).
//! Built directly with GPUI elements plus PlainUI tokens/themes — the
//! small visual helpers here are showcase-local and are **not** PlainUI
//! public components. No HTML/CSS/JS, no WebView, no third-party
//! component library.

use plainui::colors::{ColorFamily, Shade, manipulate, palette, to_hex_string};
use plainui::gpui::{
    App, AppContext, Application, Bounds, ClipboardItem, Context, CursorStyle, Div, Hsla,
    InteractiveElement, ParentElement, Render, Stateful, StatefulInteractiveElement, Styled,
    TitlebarOptions, Window, WindowBounds, WindowOptions, div, px, size,
};
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::{Density, Theme};
use plainui::tokens::{
    BorderWidth, ContainerSize, ControlSize, DelayToken, DurationToken, IconSize, Layer,
    LetterSpacing, LineHeight, Radius, ShadowLevel, TextSize, Weight,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Page {
    Colors,
    SemanticColors,
    Typography,
    Spacing,
    Radius,
    Shadows,
    Themes,
    Tokens,
}

impl Page {
    const ALL: [Page; 8] = [
        Page::Colors,
        Page::SemanticColors,
        Page::Typography,
        Page::Spacing,
        Page::Radius,
        Page::Shadows,
        Page::Themes,
        Page::Tokens,
    ];

    const fn label(self) -> &'static str {
        match self {
            Page::Colors => "Colors",
            Page::SemanticColors => "Semantic",
            Page::Typography => "Typography",
            Page::Spacing => "Spacing",
            Page::Radius => "Radius",
            Page::Shadows => "Shadows",
            Page::Themes => "Themes",
            Page::Tokens => "Tokens",
        }
    }
}

struct Showcase {
    page: Page,
    theme: Theme,
}

fn text_on(colour: plainui::gpui::Rgba) -> Hsla {
    let on_black = manipulate::contrast_ratio(colour, plainui::colors::BLACK);
    let on_white = manipulate::contrast_ratio(colour, plainui::colors::WHITE);
    if on_black >= on_white {
        plainui::colors::BLACK.into()
    } else {
        plainui::colors::WHITE.into()
    }
}

fn heading(theme: &Theme, text: &str) -> Div {
    div()
        .typography_token(
            &theme.tokens,
            TextSize::Xl,
            Weight::SemiBold,
            LineHeight::Snug,
        )
        .text_theme(theme, SemanticColor::Foreground)
        .child(text.to_string())
}

fn body_text(theme: &Theme, text: impl Into<String>) -> Div {
    div()
        .typography_token(
            &theme.tokens,
            TextSize::Base,
            Weight::Normal,
            LineHeight::Normal,
        )
        .text_theme(theme, SemanticColor::MutedForeground)
        .child(text.into())
}

fn chip_button(
    theme: &Theme,
    id: impl Into<plainui::gpui::ElementId>,
    label: &str,
    active: bool,
    on_click: impl Fn(&plainui::gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (bg, fg) = if active {
        (
            theme.colors.get(SemanticColor::Primary),
            theme.colors.get(SemanticColor::PrimaryForeground),
        )
    } else {
        (
            theme.colors.get(SemanticColor::Muted),
            theme.colors.get(SemanticColor::MutedForeground),
        )
    };
    div()
        .id(id)
        .flex()
        .items_center()
        .px(theme.tokens.spacing(3.0))
        .py(theme.tokens.spacing(1.5))
        .rounded_token(&theme.tokens, Radius::Md)
        .bg(bg)
        .text_color(fg)
        .typography_token(
            &theme.tokens,
            TextSize::Sm,
            Weight::Medium,
            LineHeight::Snug,
        )
        .cursor_pointer()
        .on_click(on_click)
        .child(label.to_string())
}

impl Showcase {
    fn new(theme: Theme) -> Showcase {
        Showcase {
            page: Page::Colors,
            theme,
        }
    }

    fn colors_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let mut families = Vec::new();
        for family in palette::ALL {
            let mut swatches = Vec::new();
            for shade in Shade::ALL {
                let colour = family.get(shade);
                let hex = to_hex_string(colour);
                let id = (family.name, shade.index());
                let clipboard = hex.clone();
                swatches.push(
                    div()
                        .id(id)
                        .flex_1()
                        .h(px(64.0))
                        .flex()
                        .flex_col()
                        .justify_end()
                        .p(theme.tokens.spacing(1.0))
                        .bg(colour)
                        .cursor_pointer()
                        .on_click(cx.listener(move |_this, _event, _window, cx| {
                            cx.write_to_clipboard(ClipboardItem::from(clipboard.clone()));
                        }))
                        .child(
                            div()
                                .text_size(px(10.0))
                                .font_weight(Weight::SemiBold.to_gpui())
                                .text_color(text_on(colour))
                                .child(shade.step().to_string()),
                        )
                        .child(
                            div()
                                .text_size(px(9.0))
                                .text_color(text_on(colour))
                                .child(hex),
                        ),
                );
            }
            families.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(1.5))
                    .child(
                        div()
                            .flex()
                            .gap(theme.tokens.spacing(2.0))
                            .items_baseline()
                            .child(
                                div()
                                    .typography_token(
                                        &theme.tokens,
                                        TextSize::Md,
                                        Weight::SemiBold,
                                        LineHeight::Snug,
                                    )
                                    .text_theme(theme, SemanticColor::Foreground)
                                    .child(family.name.to_string()),
                            )
                            .child(body_text(
                                theme,
                                format!("hue {:.0}° · chroma {:.3}", family.hue, family.chroma),
                            )),
                    )
                    .child(div().flex().gap(px(2.0)).children(swatches)),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(heading(theme, "Colour families"))
            .child(body_text(
                theme,
                "PlainUI's original OKLCH palette: perceptual lightness ladder \
                 (50–950), per-family hue/chroma, gamut-mapped to sRGB. \
                 Click any swatch to copy its hex value.",
            ))
            .children(families)
    }

    fn semantic_page(&self) -> Div {
        let theme = &self.theme;
        let pairs: [(SemanticColor, SemanticColor); 9] = [
            (SemanticColor::Primary, SemanticColor::PrimaryForeground),
            (SemanticColor::Secondary, SemanticColor::SecondaryForeground),
            (SemanticColor::Accent, SemanticColor::AccentForeground),
            (
                SemanticColor::Destructive,
                SemanticColor::DestructiveForeground,
            ),
            (SemanticColor::Success, SemanticColor::SuccessForeground),
            (SemanticColor::Warning, SemanticColor::WarningForeground),
            (SemanticColor::Info, SemanticColor::InfoForeground),
            (SemanticColor::Muted, SemanticColor::MutedForeground),
            (SemanticColor::Selection, SemanticColor::SelectionForeground),
        ];
        let mut chips = Vec::new();
        for (bg_role, fg_role) in pairs {
            chips.push(
                div()
                    .flex()
                    .items_center()
                    .gap(theme.tokens.spacing(2.0))
                    .px(theme.tokens.spacing(3.0))
                    .py(theme.tokens.spacing(2.0))
                    .rounded_token(&theme.tokens, Radius::Md)
                    .bg(theme.colors.get(bg_role))
                    .text_color(theme.colors.get(fg_role))
                    .typography_token(
                        &theme.tokens,
                        TextSize::Sm,
                        Weight::SemiBold,
                        LineHeight::Snug,
                    )
                    .child(format!("{} · Aa", bg_role.name())),
            );
        }

        let mut rows = Vec::new();
        for role in SemanticColor::ALL {
            let colour = theme.colors.get(role);
            rows.push(
                div()
                    .flex()
                    .items_center()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .w(px(56.0))
                            .h(theme.tokens.spacing(7.0))
                            .rounded_token(&theme.tokens, Radius::Sm)
                            .border_1()
                            .border_theme(theme, SemanticColor::Border)
                            .bg(colour),
                    )
                    .child(
                        div()
                            .w(px(220.0))
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Medium,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::Foreground)
                            .child(role.name().to_string()),
                    )
                    .child(body_text(theme, to_hex_string(colour.into()))),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(heading(theme, "Semantic roles"))
            .child(body_text(
                theme,
                "Components consume these roles, never raw shades. Hover/pressed \
                 are translucent overlays composited over a base colour.",
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(theme.tokens.spacing(2.0))
                    .children(chips),
            )
            .child(heading(theme, "All roles"))
            .children(rows)
    }

    // Declarative UI composition; splitting further would obscure the page.
    #[allow(clippy::too_many_lines)]
    fn typography_page(&self) -> Div {
        let theme = &self.theme;
        let mut rows = Vec::new();
        for size in [
            TextSize::Xs,
            TextSize::Sm,
            TextSize::Base,
            TextSize::Md,
            TextSize::Lg,
            TextSize::Xl,
            TextSize::TwoXl,
            TextSize::ThreeXl,
        ] {
            rows.push(
                div()
                    .flex()
                    .items_baseline()
                    .gap(theme.tokens.spacing(4.0))
                    .child(
                        div()
                            .w(px(140.0))
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(format!(
                                "{:?} · {:.0}px",
                                size,
                                f32::from(theme.tokens.font_size(size))
                            )),
                    )
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                size,
                                Weight::Normal,
                                LineHeight::Normal,
                            )
                            .text_theme(theme, SemanticColor::Foreground)
                            .child("PlainUI typography, mapped to GPUI text styles"),
                    ),
            );
        }

        let mut weight_rows = Vec::new();
        for weight in Weight::ALL {
            weight_rows.push(
                div()
                    .flex()
                    .items_baseline()
                    .gap(theme.tokens.spacing(4.0))
                    .child(
                        div()
                            .w(px(140.0))
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(format!("{:?} · {}", weight, weight.numeric())),
                    )
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Md,
                                weight,
                                LineHeight::Normal,
                            )
                            .text_theme(theme, SemanticColor::Foreground)
                            .child("The quick brown fox jumps over the lazy dog"),
                    ),
            );
        }

        let mut leading_rows = Vec::new();
        for leading in [
            LineHeight::Tight,
            LineHeight::Snug,
            LineHeight::Normal,
            LineHeight::Relaxed,
            LineHeight::Loose,
        ] {
            leading_rows.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(1.0))
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::SemiBold,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::Foreground)
                            .child(format!("{leading:?} leading")),
                    )
                    .child(
                        div()
                            .w(px(560.0))
                            .typography_token(
                                &theme.tokens,
                                TextSize::Base,
                                Weight::Normal,
                                leading,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(
                                "Native GPUI text shaping with PlainUI line-height \
                                 tokens: tight for display sizes, relaxed for \
                                 long-form reading.",
                            ),
                    ),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(8.0))
            .child(heading(theme, "Font sizes"))
            .children(rows)
            .child(heading(theme, "Font weights"))
            .children(weight_rows)
            .child(heading(theme, "Line heights"))
            .children(leading_rows)
    }

    fn spacing_page(&self) -> Div {
        let theme = &self.theme;
        let mut rows = Vec::new();
        for steps in [
            0.0_f32, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 24.0,
        ] {
            let value = theme.tokens.spacing(steps);
            rows.push(
                div()
                    .flex()
                    .items_center()
                    .gap(theme.tokens.spacing(4.0))
                    .child(
                        div()
                            .w(px(170.0))
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(format!("spacing({steps}) = {:.0}px", f32::from(value))),
                    )
                    .child(
                        div()
                            .w(value)
                            .h(theme.tokens.spacing(4.0))
                            .rounded_token(&theme.tokens, Radius::Xs)
                            .bg(theme.colors.get(SemanticColor::Primary)),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(heading(theme, "Spacing scale"))
            .child(body_text(
                theme,
                format!(
                    "Unit {:.0}px × density factor {:.2}, current density {:?}.",
                    theme.tokens.spacing_unit,
                    theme.tokens.density.factor(),
                    theme.tokens.density
                ),
            ))
            .children(rows)
    }

    fn radius_page(&self) -> Div {
        let theme = &self.theme;
        let mut boxes = Vec::new();
        for radius in [
            Radius::None,
            Radius::Xs,
            Radius::Sm,
            Radius::Md,
            Radius::Lg,
            Radius::Xl,
            Radius::TwoXl,
            Radius::Full,
        ] {
            boxes.push(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(theme.tokens.spacing(2.0))
                    .child(
                        div()
                            .size(px(72.0))
                            .rounded_token(&theme.tokens, radius)
                            .bg(theme.colors.get(SemanticColor::Accent)),
                    )
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Medium,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(format!(
                                "{:?} · {:.0}px",
                                radius,
                                f32::from(theme.tokens.radius(radius)).min(999.0)
                            )),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(heading(theme, "Corner radii"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(theme.tokens.spacing(5.0))
                    .children(boxes),
            )
    }

    fn shadows_page(&self) -> Div {
        let theme = &self.theme;
        let mut boxes = Vec::new();
        for level in ShadowLevel::ALL {
            boxes.push(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        div()
                            .size(px(96.0))
                            .rounded_token(&theme.tokens, Radius::Lg)
                            .bg(theme.colors.get(SemanticColor::SurfaceElevated))
                            .border_1()
                            .border_theme(theme, SemanticColor::Border)
                            .shadow_theme(theme, level),
                    )
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Medium,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(format!("{level:?}")),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(heading(theme, "Shadows"))
            .child(body_text(
                theme,
                "Tokenised geometry from Tokens::shadow, coloured by the \
                 theme's shadow role.",
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(theme.tokens.spacing(6.0))
                    .p(theme.tokens.spacing(2.0))
                    .children(boxes),
            )
    }

    fn theme_card(cx: &mut Context<Self>, label: &'static str, theme: &Theme) -> Div {
        let apply_theme = theme.clone();
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(3.0))
            .p(theme.tokens.spacing(4.0))
            .rounded_token(&theme.tokens, Radius::Lg)
            .bg(theme.colors.get(SemanticColor::Background))
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .child(
                div()
                    .typography_token(
                        &theme.tokens,
                        TextSize::Md,
                        Weight::SemiBold,
                        LineHeight::Snug,
                    )
                    .text_color(theme.colors.get(SemanticColor::Foreground))
                    .child(label.to_string()),
            )
            .child(
                div()
                    .p(theme.tokens.spacing(3.0))
                    .rounded_token(&theme.tokens, Radius::Md)
                    .bg(theme.colors.get(SemanticColor::Surface))
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Normal,
                            )
                            .text_color(theme.colors.get(SemanticColor::SurfaceForeground))
                            .child("Surface preview with body text"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .gap(theme.tokens.spacing(2.0))
                    .child(
                        div()
                            .px(theme.tokens.spacing(3.0))
                            .py(theme.tokens.spacing(1.5))
                            .rounded_token(&theme.tokens, Radius::Md)
                            .bg(theme.colors.get(SemanticColor::Primary))
                            .text_color(theme.colors.get(SemanticColor::PrimaryForeground))
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::SemiBold,
                                LineHeight::Snug,
                            )
                            .child("Primary"),
                    )
                    .child(
                        div()
                            .px(theme.tokens.spacing(3.0))
                            .py(theme.tokens.spacing(1.5))
                            .rounded_token(&theme.tokens, Radius::Md)
                            .bg(theme.colors.get(SemanticColor::Destructive))
                            .text_color(theme.colors.get(SemanticColor::DestructiveForeground))
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::SemiBold,
                                LineHeight::Snug,
                            )
                            .child("Destructive"),
                    ),
            )
            .child(
                div()
                    .id((label, 0_usize))
                    .px(theme.tokens.spacing(3.0))
                    .py(theme.tokens.spacing(1.5))
                    .rounded_token(&theme.tokens, Radius::Md)
                    .border_1()
                    .border_color(theme.colors.get(SemanticColor::Border))
                    .text_color(theme.colors.get(SemanticColor::Foreground))
                    .typography_token(
                        &theme.tokens,
                        TextSize::Sm,
                        Weight::Medium,
                        LineHeight::Snug,
                    )
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _event, _window, cx| {
                        this.theme = apply_theme.clone();
                        cx.notify();
                    }))
                    .child("Apply this theme"),
            )
    }

    fn themes_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let custom = Theme::custom(
            "Custom · Berry compact",
            plainui::theme::ThemeMode::Dark,
            |theme| {
                theme.tokens.density = Density::Compact;
            },
        )
        .with_accent(palette::BERRY.get(Shade::S400).into());

        let mut accent_swatches: Vec<Stateful<Div>> = Vec::new();
        for family in palette::ALL {
            if family.name == "Mist" || family.name == "Ink" || family.name == "Stone" {
                continue;
            }
            let colour = family.get(Shade::S600);
            let fam: ColorFamily = family;
            accent_swatches.push(
                div()
                    .id((family.name, Shade::S600.index()))
                    .size(px(36.0))
                    .rounded_token(&theme.tokens, Radius::Md)
                    .bg(colour)
                    .cursor(CursorStyle::PointingHand)
                    .on_click(cx.listener(move |this, _event, _window, cx| {
                        this.theme = this.theme.clone().with_primary_family(&fam);
                        cx.notify();
                    })),
            );
        }

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(heading(theme, "Themes"))
            .child(body_text(
                theme,
                "Built-in light/dark (WCAG AA text pairs), a custom dark theme \
                 with a Berry accent at compact density, and live accent \
                 switching. Applying a theme re-renders this showcase only.",
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(theme.tokens.spacing(4.0))
                    .child(Self::theme_card(cx, "Light", &Theme::light()))
                    .child(Self::theme_card(cx, "Dark", &Theme::dark()))
                    .child(Self::theme_card(cx, "Custom", &custom)),
            )
            .child(heading(theme, "Accent"))
            .child(body_text(
                theme,
                "Click a family to make it the primary colour.",
            ))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(theme.tokens.spacing(2.0))
                    .children(accent_swatches),
            )
    }

    fn token_row(theme: &Theme, label: &str, value: String) -> Div {
        div()
            .flex()
            .gap(theme.tokens.spacing(4.0))
            .items_baseline()
            .child(
                div()
                    .w(px(280.0))
                    .typography_token(
                        &theme.tokens,
                        TextSize::Sm,
                        Weight::Medium,
                        LineHeight::Snug,
                    )
                    .text_theme(theme, SemanticColor::Foreground)
                    .child(label.to_string()),
            )
            .child(body_text(theme, value))
    }

    #[allow(clippy::too_many_lines)]
    fn tokens_page(&self, cx: &mut Context<Self>) -> Div {
        let theme = &self.theme;
        let tokens = &theme.tokens;
        let mut rows = vec![
            Self::token_row(theme, "density", format!("{:?}", tokens.density)),
            Self::token_row(
                theme,
                "spacing unit",
                format!("{:.1}px", tokens.spacing_unit),
            ),
            Self::token_row(
                theme,
                "font family",
                match &tokens.typography.font_family {
                    Some(family) => family.to_string(),
                    None => "(GPUI platform default)".to_string(),
                },
            ),
            Self::token_row(
                theme,
                "font size base",
                format!("{:.0}px", f32::from(tokens.font_size(TextSize::Base))),
            ),
            Self::token_row(
                theme,
                "line-height normal",
                format!("{:.2}×", tokens.line_height_ratio(LineHeight::Normal)),
            ),
            Self::token_row(
                theme,
                "letter-spacing wide",
                format!("{:.3}em", tokens.letter_spacing_em(LetterSpacing::Wide)),
            ),
            Self::token_row(
                theme,
                "radius md / lg / xl",
                format!(
                    "{:.0} / {:.0} / {:.0}px",
                    f32::from(tokens.radius(Radius::Md)),
                    f32::from(tokens.radius(Radius::Lg)),
                    f32::from(tokens.radius(Radius::Xl))
                ),
            ),
            Self::token_row(
                theme,
                "border thin / medium",
                format!(
                    "{:.1} / {:.1}px",
                    f32::from(tokens.border_width(BorderWidth::Thin)),
                    f32::from(tokens.border_width(BorderWidth::Medium))
                ),
            ),
            Self::token_row(
                theme,
                "shadow md blur",
                format!("{:.0}px", tokens.shadows.md.blur_radius),
            ),
            Self::token_row(
                theme,
                "icon md / lg",
                format!(
                    "{:.0} / {:.0}px",
                    f32::from(tokens.icon_size(IconSize::Md)),
                    f32::from(tokens.icon_size(IconSize::Lg))
                ),
            ),
            Self::token_row(
                theme,
                "control md height",
                format!("{:.0}px", f32::from(tokens.control_height(ControlSize::Md))),
            ),
            Self::token_row(
                theme,
                "opacity disabled",
                format!("{:.2}", tokens.opacity_disabled),
            ),
            Self::token_row(
                theme,
                "duration fast / normal / slow",
                format!(
                    "{:?} / {:?} / {:?}",
                    tokens.duration(DurationToken::Fast),
                    tokens.duration(DurationToken::Normal),
                    tokens.duration(DurationToken::Slow)
                ),
            ),
            Self::token_row(
                theme,
                "delay short / long",
                format!(
                    "{:?} / {:?}",
                    tokens.delay(DelayToken::Short),
                    tokens.delay(DelayToken::Long)
                ),
            ),
            Self::token_row(
                theme,
                "default easing",
                format!("{:?}", tokens.default_easing),
            ),
            Self::token_row(
                theme,
                "breakpoints sm/md/lg/xl/2xl",
                format!(
                    "{:.0}/{:.0}/{:.0}/{:.0}/{:.0}px",
                    tokens.breakpoints.sm,
                    tokens.breakpoints.md,
                    tokens.breakpoints.lg,
                    tokens.breakpoints.xl,
                    tokens.breakpoints.two_xl
                ),
            ),
            Self::token_row(
                theme,
                "container md / lg",
                format!(
                    "{:.0} / {:.0}px",
                    f32::from(tokens.container_width(ContainerSize::Md)),
                    f32::from(tokens.container_width(ContainerSize::Lg))
                ),
            ),
            Self::token_row(
                theme,
                "cursor pointer",
                format!("{:?}", plainui::tokens::CursorToken::Pointer.to_gpui()),
            ),
            Self::token_row(
                theme,
                "layer modal (convention)",
                format!("{}", Layer::Modal.value()),
            ),
        ];
        let _ = &mut rows;

        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(heading(theme, "Design tokens"))
            .child(body_text(
                theme,
                "Current token values. Density and spacing below are live: \
                 change them and watch spacing, controls, and this page update.",
            ))
            .child(
                div()
                    .flex()
                    .gap(theme.tokens.spacing(2.0))
                    .child(chip_button(
                        theme,
                        "density-compact",
                        "Compact",
                        matches!(tokens.density, Density::Compact),
                        cx.listener(|this, _event, _window, cx| {
                            this.theme = this.theme.clone().with_density(Density::Compact);
                            cx.notify();
                        }),
                    ))
                    .child(chip_button(
                        theme,
                        "density-comfortable",
                        "Comfortable",
                        matches!(tokens.density, Density::Comfortable),
                        cx.listener(|this, _event, _window, cx| {
                            this.theme = this.theme.clone().with_density(Density::Comfortable);
                            cx.notify();
                        }),
                    ))
                    .child(chip_button(
                        theme,
                        "spacing-dec",
                        "Spacing −",
                        false,
                        cx.listener(|this, _event, _window, cx| {
                            this.theme.tokens.spacing_unit =
                                (this.theme.tokens.spacing_unit - 0.5).clamp(2.0, 10.0);
                            cx.notify();
                        }),
                    ))
                    .child(chip_button(
                        theme,
                        "spacing-inc",
                        "Spacing +",
                        false,
                        cx.listener(|this, _event, _window, cx| {
                            this.theme.tokens.spacing_unit =
                                (this.theme.tokens.spacing_unit + 0.5).clamp(2.0, 10.0);
                            cx.notify();
                        }),
                    )),
            )
            .children(rows)
    }

    fn page_content(&self, cx: &mut Context<Self>) -> Div {
        match self.page {
            Page::Colors => self.colors_page(cx),
            Page::SemanticColors => self.semantic_page(),
            Page::Typography => self.typography_page(),
            Page::Spacing => self.spacing_page(),
            Page::Radius => self.radius_page(),
            Page::Shadows => self.shadows_page(),
            Page::Themes => self.themes_page(cx),
            Page::Tokens => self.tokens_page(cx),
        }
    }
}

impl Render for Showcase {
    #[allow(clippy::too_many_lines)]
    fn render(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl plainui::gpui::IntoElement {
        let theme = self.theme.clone();
        let mut nav = Vec::new();
        for (index, page) in Page::ALL.iter().enumerate() {
            let page = *page;
            let target = page;
            nav.push(chip_button(
                &theme,
                (page.label(), index),
                page.label(),
                self.page == page,
                cx.listener(move |this, _event, _window, cx| {
                    this.page = target;
                    cx.notify();
                }),
            ));
        }

        div()
            .id("showcase-root")
            .size_full()
            .flex()
            .flex_col()
            .bg_theme(&theme, SemanticColor::Background)
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(theme.tokens.spacing(4.0))
                    .p(theme.tokens.spacing(4.0))
                    .border_b_1()
                    .border_theme(&theme, SemanticColor::Border)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(1.0))
                            .child(
                                div()
                                    .typography_token(
                                        &theme.tokens,
                                        TextSize::Xl,
                                        Weight::SemiBold,
                                        LineHeight::Snug,
                                    )
                                    .text_theme(&theme, SemanticColor::Foreground)
                                    .child("PlainUI Design System Showcase"),
                            )
                            .child(body_text(
                                &theme,
                                "Phase 1 foundation · native GPUI · live theme: \
                                 Light / Dark / System below",
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .gap(theme.tokens.spacing(2.0))
                            .child(chip_button(
                                &theme,
                                "theme-light",
                                "Light",
                                theme.mode == plainui::theme::ThemeMode::Light,
                                cx.listener(|this, _event, _window, cx| {
                                    this.theme =
                                        Theme::light().with_density(this.theme.tokens.density);
                                    cx.notify();
                                }),
                            ))
                            .child(chip_button(
                                &theme,
                                "theme-dark",
                                "Dark",
                                theme.mode == plainui::theme::ThemeMode::Dark,
                                cx.listener(|this, _event, _window, cx| {
                                    this.theme =
                                        Theme::dark().with_density(this.theme.tokens.density);
                                    cx.notify();
                                }),
                            ))
                            .child(chip_button(
                                &theme,
                                "theme-system",
                                "System",
                                false,
                                cx.listener(|this, _event, _window, cx| {
                                    let density = this.theme.tokens.density;
                                    this.theme = Theme::system(cx).with_density(density);
                                    cx.notify();
                                }),
                            )),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(theme.tokens.spacing(2.0))
                    .px(theme.tokens.spacing(4.0))
                    .py(theme.tokens.spacing(3.0))
                    .children(nav),
            )
            .child(
                div()
                    .id("showcase-content")
                    .flex_1()
                    .overflow_y_scroll()
                    .px(theme.tokens.spacing(6.0))
                    .pb(theme.tokens.spacing(8.0))
                    .child(self.page_content(cx)),
            )
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1180.0), px(800.0)), cx);
        let result = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                titlebar: Some(TitlebarOptions {
                    title: Some("PlainUI Design System Showcase".into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            |_, cx| cx.new(|_| Showcase::new(Theme::light())),
        );
        match result {
            Ok(_) => cx.activate(true),
            Err(error) => {
                eprintln!("failed to open PlainUI showcase window: {error}");
                std::process::exit(1);
            }
        }
    });
}
