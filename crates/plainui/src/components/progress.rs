//! Progress bar: determinate fill, or an indeterminate pulsing fill.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{Animation, AnimationExt, Div, Hsla, IntoElement, ParentElement, Styled, div, relative};

/// Linear progress bar (`0.0..=1.0` fraction, or indeterminate pulse).
#[derive(Clone, Debug)]
pub struct ProgressBar {
    theme: Option<Theme>,
    fraction: f32,
    indeterminate: bool,
    show_label: bool,
    height_steps: f32,
    id: gpui::ElementId,
    styles: StyleProps,
}

impl ProgressBar {
    /// Determinate progress at `percent` (`0..=100`, clamped).
    #[must_use]
    pub fn percent(id: impl Into<gpui::ElementId>, percent: f32) -> ProgressBar {
        ProgressBar {
            styles: StyleProps::default(),
            theme: None,
            fraction: (percent / 100.0).clamp(0.0, 1.0),
            indeterminate: false,
            show_label: false,
            height_steps: 2.0,
            id: id.into(),
        }
    }

    /// Indeterminate progress (pulsing fill; schedules frames only
    /// while rendered).
    #[must_use]
    pub fn indeterminate(id: impl Into<gpui::ElementId>) -> ProgressBar {
        ProgressBar {
            styles: StyleProps::default(),
            theme: None,
            fraction: 0.4,
            indeterminate: true,
            show_label: false,
            height_steps: 2.0,
            id: id.into(),
        }
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> ProgressBar {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> ProgressBar {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> ProgressBar {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> ProgressBar {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> ProgressBar {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> ProgressBar {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> ProgressBar {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> ProgressBar {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ProgressBar {
        self.theme = Some(theme);
        self
    }

    /// Show the percentage label beside the bar.
    #[must_use]
    pub fn show_label(mut self, show_label: bool) -> ProgressBar {
        self.show_label = show_label;
        self
    }

    /// Bar height in spacing steps (default 2 → 8px).
    #[must_use]
    pub fn height_steps(mut self, steps: f32) -> ProgressBar {
        self.height_steps = steps.max(0.5);
        self
    }
}

impl IntoElement for ProgressBar {
    type Element = Div;

    fn into_element(self) -> Div {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let track_h = tokens.spacing(self.height_steps);
        let fill_bg: Hsla = theme.colors.primary;
        let fill = div()
            .h_full()
            .rounded_token(tokens, Radius::Full)
            .bg(fill_bg);
        let fill: gpui::AnyElement = if self.indeterminate {
            fill.w(relative(0.4))
                .with_animation(
                    (self.id.clone(), "pulse"),
                    Animation::new(tokens.duration(crate::tokens::DurationToken::Slower)).repeat(),
                    |element, delta| {
                        let wave = if delta < 0.5 {
                            delta * 2.0
                        } else {
                            2.0 - delta * 2.0
                        };
                        element.opacity(0.35 + 0.65 * wave)
                    },
                )
                .into_any_element()
        } else {
            fill.w(relative(self.fraction)).into_any_element()
        };
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(3.0));
        row = row.child(
            div()
                .flex_1()
                .h(track_h)
                .rounded_token(tokens, Radius::Full)
                .bg(theme.colors.get(SemanticColor::Muted))
                .child(fill),
        );
        if self.show_label && !self.indeterminate {
            let percent = (self.fraction * 100.0).round();
            row = row.child(
                div()
                    .typography_token(tokens, TextSize::Sm, Weight::Medium, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::MutedForeground)
                    .child(format!("{percent:.0}%")),
            );
        }
        self.styles.apply_all(row, &theme, false)
    }
}
