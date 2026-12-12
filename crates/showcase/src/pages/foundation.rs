//! Showcase foundation pages (grouped by category; see `pages/mod.rs`).

use crate::app::Showcase;
use plainui::colors::{Shade, manipulate, palette, to_hex_string};
use plainui::components::Button;
use plainui::gpui::{ClipboardItem, Context, Hsla, ParentElement, Styled, div, prelude::*, px};
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::{Density, Theme};
use plainui::tokens::{
    BorderWidth, ContainerSize, ControlSize, DelayToken, DurationToken, IconSize, LetterSpacing,
    LineHeight, Radius, ShadowLevel, TextSize, Weight,
};

/// Swatch label colour from the theme's own foreground/background
/// roles (whichever contrasts more), never pure black/white literals.
fn text_on(theme: &Theme, colour: plainui::gpui::Rgba) -> Hsla {
    let foreground: plainui::gpui::Rgba = theme.colors.get(SemanticColor::Foreground).into();
    let background: plainui::gpui::Rgba = theme.colors.get(SemanticColor::Background).into();
    if manipulate::contrast_ratio(colour, foreground)
        >= manipulate::contrast_ratio(colour, background)
    {
        theme.colors.get(SemanticColor::Foreground)
    } else {
        theme.colors.get(SemanticColor::Background)
    }
}

impl Showcase {
    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn colors_page(&self, cx: &mut Context<Self>) -> plainui::gpui::Div {
        let theme = &self.theme;
        let mut families = Vec::new();
        for family in palette::ALL {
            let mut swatches = Vec::new();
            for shade in Shade::ALL {
                let colour = family.get(shade);
                let hex = to_hex_string(colour);
                let clipboard = hex.clone();
                swatches.push(
                    div()
                        .id((family.name, shade.index()))
                        .flex_1()
                        .h(px(56.0))
                        .flex()
                        .flex_col()
                        .justify_end()
                        .p(theme.tokens.spacing(1.0))
                        .border_1()
                        .border_theme(theme, SemanticColor::Border)
                        .bg(colour)
                        .cursor_pointer()
                        .on_click(cx.listener(move |_this, _event, _window, cx| {
                            cx.write_to_clipboard(ClipboardItem::from(clipboard.clone()));
                        }))
                        .child(
                            div()
                                .typography_token(
                                    &theme.tokens,
                                    TextSize::Xs,
                                    Weight::SemiBold,
                                    LineHeight::Snug,
                                )
                                .text_color(text_on(theme, colour))
                                .child(shade.step().to_string()),
                        )
                        .child(
                            div()
                                .typography_token(
                                    &theme.tokens,
                                    TextSize::Xs,
                                    Weight::Normal,
                                    LineHeight::Snug,
                                )
                                .text_color(text_on(theme, colour))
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
                            .flex_row()
                            .items_baseline()
                            .gap(theme.tokens.spacing(2.0))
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
                            .child(
                                div()
                                    .typography_token(
                                        &theme.tokens,
                                        TextSize::Sm,
                                        Weight::Normal,
                                        LineHeight::Snug,
                                    )
                                    .text_theme(theme, SemanticColor::MutedForeground)
                                    .child(format!(
                                        "hue {:.0}° · chroma {:.3}",
                                        family.hue, family.chroma
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(0.5))
                            .children(swatches),
                    ),
            );
        }
        self.preview(
            div()
                .flex()
                .flex_col()
                .gap(theme.tokens.spacing(5.0))
                .children(families),
        )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn semantic_page(&self) -> plainui::gpui::Div {
        let theme = &self.theme;
        let pairs: [(SemanticColor, SemanticColor); 16] = [
            (SemanticColor::Background, SemanticColor::Foreground),
            (SemanticColor::Surface, SemanticColor::SurfaceForeground),
            (
                SemanticColor::SurfaceElevated,
                SemanticColor::SurfaceElevatedForeground,
            ),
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
            (SemanticColor::Input, SemanticColor::InputForeground),
            (SemanticColor::Selection, SemanticColor::SelectionForeground),
            (SemanticColor::Disabled, SemanticColor::DisabledForeground),
            // Link/focus-ring have no dedicated foreground role: show
            // them filled with their natural companion text colour.
            (SemanticColor::Link, SemanticColor::Foreground),
            (SemanticColor::FocusRing, SemanticColor::PrimaryForeground),
        ];
        let mut chips = Vec::new();
        for (bg_role, fg_role) in pairs {
            chips.push(
                div()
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
                    .flex_row()
                    .items_center()
                    .gap(theme.tokens.spacing(3.0))
                    .child(
                        // Translucent roles are composited over a light
                        // and a dark chip so their rendered alpha is
                        // legible on either surface.
                        div()
                            .w(px(48.0))
                            .h(theme.tokens.spacing(6.0))
                            .flex()
                            .flex_row()
                            .overflow_hidden()
                            .rounded_token(&theme.tokens, Radius::Sm)
                            .border_1()
                            .border_theme(theme, SemanticColor::Border)
                            .child(
                                div()
                                    .flex_1()
                                    .h_full()
                                    .bg(Theme::light().colors.get(SemanticColor::Background))
                                    .child(div().w_full().h_full().bg(colour)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .h_full()
                                    .bg(Theme::dark().colors.get(SemanticColor::Background))
                                    .child(div().w_full().h_full().bg(colour)),
                            ),
                    )
                    .child(
                        div()
                            .w(theme.tokens.spacing(57.5))
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Medium,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::Foreground)
                            .child(role.name().to_string()),
                    )
                    .child(
                        div()
                            .typography_token(
                                &theme.tokens,
                                TextSize::Sm,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(theme, SemanticColor::MutedForeground)
                            .child(if colour.a < 0.999 {
                                format!(
                                    "{} · alpha {:.0}%",
                                    to_hex_string(colour.into()),
                                    colour.a * 100.0
                                )
                            } else {
                                to_hex_string(colour.into())
                            }),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Semantic colour pairs",
                    self.preview(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(2.0))
                            .children(chips),
                    ),
                ),
            )
            .child(
                self.section(
                    "All roles",
                    self.preview(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(2.0))
                            .children(rows),
                    ),
                ),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn typography_page(&self) -> plainui::gpui::Div {
        let theme = &self.theme;
        let mut size_rows = Vec::new();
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
            size_rows.push(
                div()
                    .flex()
                    .flex_row()
                    .items_baseline()
                    .gap(theme.tokens.spacing(4.0))
                    .child(
                        div()
                            .w(theme.tokens.spacing(30.0))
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
                            .child("PlainUI typography"),
                    ),
            );
        }
        let mut weight_rows = Vec::new();
        for weight in Weight::ALL {
            weight_rows.push(
                div()
                    .flex()
                    .flex_row()
                    .items_baseline()
                    .gap(theme.tokens.spacing(4.0))
                    .child(
                        div()
                            .w(theme.tokens.spacing(30.0))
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
                            .child("The quick brown fox"),
                    ),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Font sizes",
                    self.preview(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(3.0))
                            .children(size_rows),
                    ),
                ),
            )
            .child(
                self.section(
                    "Font weights",
                    self.preview(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(3.0))
                            .children(weight_rows),
                    ),
                ),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn spacing_page(&self) -> plainui::gpui::Div {
        let theme = &self.theme;
        let mut rows = Vec::new();
        for steps in [
            0.0_f32, 0.5, 1.0, 1.5, 2.0, 3.0, 4.0, 5.0, 6.0, 8.0, 10.0, 12.0, 16.0, 20.0, 24.0,
        ] {
            let value = theme.tokens.spacing(steps);
            rows.push(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(theme.tokens.spacing(4.0))
                    .child(
                        div()
                            .w(theme.tokens.spacing(42.5))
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
        self.preview(
            div()
                .flex()
                .flex_col()
                .gap(theme.tokens.spacing(2.0))
                .children(rows),
        )
    }

    pub(crate) fn radius_page(&self) -> plainui::gpui::Div {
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
                            .size(px(match radius {
                                Radius::Xl | Radius::TwoXl | Radius::Full => 96.0,
                                _ => 64.0,
                            }))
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
                            .child(if radius == Radius::Full {
                                "Full · 9999px (full sentinel)".to_string()
                            } else {
                                format!(
                                    "{:?} · {:.0}px",
                                    radius,
                                    f32::from(theme.tokens.radius(radius))
                                )
                            }),
                    ),
            );
        }
        self.preview(
            div()
                .flex()
                .flex_wrap()
                .gap(theme.tokens.spacing(5.0))
                .children(boxes),
        )
    }

    pub(crate) fn shadows_page(&self) -> plainui::gpui::Div {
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
                            .size(px(88.0))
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
        self.preview(
            div()
                .flex()
                .flex_wrap()
                .gap(theme.tokens.spacing(6.0))
                .p(theme.tokens.spacing(2.0))
                .children(boxes),
        )
    }

    pub(crate) fn themes_page(&self, cx: &mut Context<Self>) -> plainui::gpui::Div {
        let theme = &self.theme;
        let custom = Theme::custom(
            "Custom · Berry compact",
            plainui::theme::ThemeMode::Dark,
            |theme| {
                theme.tokens.density = Density::Compact;
            },
        )
        .with_accent(palette::BERRY.get(Shade::S400).into());
        let mut accents = Vec::new();
        for family in palette::ALL {
            if family.name == "Mist" || family.name == "Ink" || family.name == "Stone" {
                continue;
            }
            let fam = family;
            let weak = Self::weak(cx);
            accents.push(
                div()
                    .id((family.name, 0_usize))
                    .size(px(36.0))
                    .rounded_token(&theme.tokens, Radius::Md)
                    .bg(family.get(Shade::S600))
                    .cursor_pointer()
                    .on_click(move |_event, _window, app| {
                        let _ = weak.update(app, |this, cx| {
                            let next = this.theme.clone().with_primary_family(&fam);
                            this.apply_theme(&next, cx);
                        });
                    }),
            );
        }
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(6.0))
            .child(
                self.section(
                    "Built-in and custom themes",
                    self.preview(
                        div()
                            .flex()
                            .flex_wrap()
                            .gap(theme.tokens.spacing(4.0))
                            .child(Self::theme_card(cx, "Light", &Theme::light()))
                            .child(Self::theme_card(cx, "Dark", &Theme::dark()))
                            .child(Self::theme_card(cx, "Custom", &custom)),
                    ),
                ),
            )
            .child(
                self.section(
                    "Accent family",
                    self.preview(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(3.0))
                            .child(div().typography_token(&theme.tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal).text_theme(theme, SemanticColor::MutedForeground).child("Click a family to make it the primary colour of the current theme."))
                            .child(div().flex().flex_wrap().gap(theme.tokens.spacing(2.0)).children(accents)),
                    ),
                ),
            )
    }

    fn theme_card(
        cx: &mut Context<Self>,
        label: &'static str,
        theme: &Theme,
    ) -> plainui::gpui::Div {
        let apply = theme.clone();
        let weak = Self::weak(cx);
        div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(3.0))
            .w(px(280.0))
            .p(theme.tokens.spacing(4.0))
            .rounded_token(&theme.tokens, Radius::Lg)
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .bg(theme.colors.get(SemanticColor::Background))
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
                    .typography_token(
                        &theme.tokens,
                        TextSize::Sm,
                        Weight::Normal,
                        LineHeight::Normal,
                    )
                    .text_color(theme.colors.get(SemanticColor::SurfaceForeground))
                    .child("Surface preview with body text"),
            )
            .child(
                Button::with_id(label, "Apply theme")
                    .theme(theme.clone())
                    .size(plainui::components::ButtonSize::Sm)
                    .on_click(move |_event, _window, app| {
                        let _ = weak.update(app, |this, cx| {
                            this.apply_theme(&apply, cx);
                        });
                    }),
            )
    }

    #[allow(clippy::too_many_lines)] // declarative page composition
    pub(crate) fn tokens_page(&self, cx: &mut Context<Self>) -> plainui::gpui::Div {
        let theme = &self.theme;
        let tokens = &theme.tokens;
        let row = |label: &str, value: String| {
            div()
                .flex()
                .flex_row()
                .gap(theme.tokens.spacing(4.0))
                .items_baseline()
                .child(
                    div()
                        .w(theme.tokens.spacing(65.0))
                        .typography_token(
                            &theme.tokens,
                            TextSize::Sm,
                            Weight::Medium,
                            LineHeight::Snug,
                        )
                        .text_theme(theme, SemanticColor::Foreground)
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .typography_token(
                            &theme.tokens,
                            TextSize::Sm,
                            Weight::Normal,
                            LineHeight::Snug,
                        )
                        .text_theme(theme, SemanticColor::MutedForeground)
                        .child(value),
                )
        };
        let rows = vec![
            row(
                "density",
                format!("{:?} (×{:.2})", tokens.density, tokens.density.factor()),
            ),
            row("spacing unit", format!("{:.1}px", tokens.spacing_unit)),
            row(
                "font family",
                match &tokens.typography.font_family {
                    Some(family) => family.to_string(),
                    None => "(GPUI platform default)".to_string(),
                },
            ),
            row(
                "font size base",
                format!("{:.0}px", f32::from(tokens.font_size(TextSize::Base))),
            ),
            row(
                "line-height normal",
                format!("{:.2}×", tokens.line_height_ratio(LineHeight::Normal)),
            ),
            row(
                "letter-spacing wide (not applied by GPUI styling)",
                format!("{:.3}em", tokens.letter_spacing_em(LetterSpacing::Wide)),
            ),
            row(
                "radius md / lg / xl",
                format!(
                    "{:.0} / {:.0} / {:.0}px",
                    f32::from(tokens.radius(Radius::Md)),
                    f32::from(tokens.radius(Radius::Lg)),
                    f32::from(tokens.radius(Radius::Xl))
                ),
            ),
            row(
                "border thin / medium",
                format!(
                    "{:.1} / {:.1}px",
                    f32::from(tokens.border_width(BorderWidth::Thin)),
                    f32::from(tokens.border_width(BorderWidth::Medium))
                ),
            ),
            row(
                "shadow md blur",
                format!("{:.0}px", tokens.shadows.md.blur_radius),
            ),
            row(
                "icon md / lg",
                format!(
                    "{:.0} / {:.0}px",
                    f32::from(tokens.icon_size(IconSize::Md)),
                    f32::from(tokens.icon_size(IconSize::Lg))
                ),
            ),
            row(
                "control md height",
                format!("{:.0}px", f32::from(tokens.control_height(ControlSize::Md))),
            ),
            row(
                "opacity disabled",
                format!("{:.2}", tokens.opacity_disabled),
            ),
            row(
                "duration fast / normal / slow",
                format!(
                    "{:?} / {:?} / {:?}",
                    tokens.duration(DurationToken::Fast),
                    tokens.duration(DurationToken::Normal),
                    tokens.duration(DurationToken::Slow)
                ),
            ),
            row(
                "delay short / long",
                format!(
                    "{:?} / {:?}",
                    tokens.delay(DelayToken::Short),
                    tokens.delay(DelayToken::Long)
                ),
            ),
            row("default easing", format!("{:?}", tokens.default_easing)),
            row(
                "breakpoints",
                format!(
                    "{:.0}/{:.0}/{:.0}/{:.0}/{:.0}px",
                    tokens.breakpoints.sm,
                    tokens.breakpoints.md,
                    tokens.breakpoints.lg,
                    tokens.breakpoints.xl,
                    tokens.breakpoints.two_xl
                ),
            ),
            row(
                "container md / lg",
                format!(
                    "{:.0} / {:.0}px",
                    f32::from(tokens.container_width(ContainerSize::Md)),
                    f32::from(tokens.container_width(ContainerSize::Lg))
                ),
            ),
            row(
                "cursor pointer (convention, not rendered here)",
                format!("{:?}", plainui::tokens::CursorToken::Pointer.to_gpui()),
            ),
            row(
                "layer modal (convention, not rendered here)",
                format!("{}", plainui::tokens::Layer::Modal.value()),
            ),
        ];
        let weak_first = Self::weak(cx);
        let weak_second = Self::weak(cx);
        let weak_third = Self::weak(cx);
        let weak_fourth = Self::weak(cx);
        self.section(
            "Current token values",
            self.preview(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.tokens.spacing(5.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap(theme.tokens.spacing(2.0))
                            .child(
                                Button::with_id("density-compact", "Compact")
                                    .theme(theme.clone())
                                    .size(plainui::components::ButtonSize::Sm)
                                    .variant(if matches!(tokens.density, Density::Compact) {
                                        plainui::components::ButtonVariant::Solid
                                    } else {
                                        plainui::components::ButtonVariant::Soft
                                    })
                                    .on_click(move |_e, _w, app| {
                                        let _ = weak_first.update(app, |this, cx| {
                                            let next =
                                                this.theme.clone().with_density(Density::Compact);
                                            this.apply_theme(&next, cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::with_id("density-comfortable", "Comfortable")
                                    .theme(theme.clone())
                                    .size(plainui::components::ButtonSize::Sm)
                                    .variant(if matches!(tokens.density, Density::Comfortable) {
                                        plainui::components::ButtonVariant::Solid
                                    } else {
                                        plainui::components::ButtonVariant::Soft
                                    })
                                    .on_click(move |_e, _w, app| {
                                        let _ = weak_second.update(app, |this, cx| {
                                            let next = this
                                                .theme
                                                .clone()
                                                .with_density(Density::Comfortable);
                                            this.apply_theme(&next, cx);
                                        });
                                    }),
                            )
                            .child(
                                Button::with_id("spacing-dec", "Spacing −")
                                    .theme(theme.clone())
                                    .size(plainui::components::ButtonSize::Sm)
                                    .variant(plainui::components::ButtonVariant::Soft)
                                    .on_click(move |_e, _w, app| {
                                        let _ = weak_third.update(app, |this, cx| {
                                            this.theme.tokens.spacing_unit =
                                                (this.theme.tokens.spacing_unit - 0.5)
                                                    .clamp(2.0, 10.0);
                                            this.clicks += 1;
                                            this.last_event = "Spacing unit decreased".to_string();
                                            cx.notify();
                                        });
                                    }),
                            )
                            .child(
                                Button::with_id("spacing-inc", "Spacing +")
                                    .theme(theme.clone())
                                    .size(plainui::components::ButtonSize::Sm)
                                    .variant(plainui::components::ButtonVariant::Soft)
                                    .on_click(move |_e, _w, app| {
                                        let _ = weak_fourth.update(app, |this, cx| {
                                            this.theme.tokens.spacing_unit =
                                                (this.theme.tokens.spacing_unit + 0.5)
                                                    .clamp(2.0, 10.0);
                                            this.clicks += 1;
                                            this.last_event = "Spacing unit increased".to_string();
                                            cx.notify();
                                        });
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(theme.tokens.spacing(2.0))
                            .children(rows),
                    ),
            ),
        )
    }
}
