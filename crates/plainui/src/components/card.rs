//! Card: a composited surface container with optional header/footer.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{AnyElement, Div, Hsla, IntoElement, ParentElement, Styled, div};

/// Surface card container.
pub struct Card {
    theme: Option<Theme>,
    title: Option<gpui::SharedString>,
    description: Option<gpui::SharedString>,
    header: Option<AnyElement>,
    footer: Option<AnyElement>,
    children: Vec<AnyElement>,
    elevated: bool,
    padding_steps: f32,
    background: Option<Hsla>,
    styles: StyleProps,
}

impl std::fmt::Debug for Card {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Card")
            .field("title", &self.title)
            .field("elevated", &self.elevated)
            .field("children", &self.children.len())
            .finish_non_exhaustive()
    }
}

impl Card {
    /// New empty card.
    #[must_use]
    pub fn new() -> Card {
        Card {
            theme: None,
            title: None,
            description: None,
            header: None,
            footer: None,
            children: Vec::new(),
            elevated: false,
            padding_steps: 4.0,
            background: None,
            styles: StyleProps::default(),
        }
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> Card {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Card {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Card {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Card {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Card {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Card {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Card {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Card {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Card {
        self.theme = Some(theme);
        self
    }

    /// Title text in the header area.
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> Card {
        self.title = Some(title.into());
        self
    }

    /// Description text under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<gpui::SharedString>) -> Card {
        self.description = Some(description.into());
        self
    }

    /// Custom header content (overrides title/description rendering
    /// when set; title/description are ignored then).
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Card {
        self.header = Some(header.into_any_element());
        self
    }

    /// Footer content pinned at the card bottom.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Card {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Append a body child.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Card {
        self.children.push(child.into_any_element());
        self
    }

    /// Elevate with a medium shadow (defaults to flat bordered surface).
    #[must_use]
    pub fn elevated(mut self, elevated: bool) -> Card {
        self.elevated = elevated;
        self
    }

    /// Inner padding in spacing steps (default 4).
    #[must_use]
    pub fn padding_steps(mut self, steps: f32) -> Card {
        self.padding_steps = steps.max(0.0);
        self
    }

    /// Background override.
    #[must_use]
    pub fn background(mut self, background: Hsla) -> Card {
        self.background = Some(background);
        self
    }
}

impl Default for Card {
    fn default() -> Card {
        Card::new()
    }
}

impl IntoElement for Card {
    type Element = Div;

    fn into_element(self) -> Div {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let bg = self
            .background
            .unwrap_or_else(|| theme.colors.get(SemanticColor::Surface));
        let mut card = div()
            .flex()
            .flex_col()
            .gap(tokens.spacing(3.0))
            .p(tokens.spacing(self.padding_steps))
            .rounded_token(tokens, Radius::Lg)
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .bg(bg);
        if self.elevated {
            card = card.shadow_theme(&theme, ShadowLevel::Md);
        }
        match self.header {
            Some(header) => {
                card = card.child(header);
            }
            None => {
                if self.title.is_some() || self.description.is_some() {
                    let mut header = div().flex().flex_col().gap(tokens.spacing(1.0));
                    if let Some(title) = &self.title {
                        header = header.child(
                            div()
                                .typography_token(
                                    tokens,
                                    TextSize::Md,
                                    Weight::SemiBold,
                                    LineHeight::Snug,
                                )
                                .text_theme(&theme, SemanticColor::SurfaceForeground)
                                .child(title.clone()),
                        );
                    }
                    if let Some(description) = &self.description {
                        header = header.child(
                            div()
                                .typography_token(
                                    tokens,
                                    TextSize::Sm,
                                    Weight::Normal,
                                    LineHeight::Normal,
                                )
                                .text_theme(&theme, SemanticColor::MutedForeground)
                                .child(description.clone()),
                        );
                    }
                    card = card.child(header);
                }
            }
        }
        for child in self.children {
            card = card.child(child);
        }
        if let Some(footer) = self.footer {
            card = card.child(footer);
        }
        self.styles.apply_all(card, &theme, false)
    }
}
