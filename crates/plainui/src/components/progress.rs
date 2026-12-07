//! Progress bar: determinate fill, or an indeterminate pulsing fill.

use crate::semantic::SemanticColor;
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
}

impl ProgressBar {
    /// Determinate progress at `percent` (`0..=100`, clamped).
    #[must_use]
    pub fn percent(id: impl Into<gpui::ElementId>, percent: f32) -> ProgressBar {
        ProgressBar {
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
            theme: None,
            fraction: 0.4,
            indeterminate: true,
            show_label: false,
            height_steps: 2.0,
            id: id.into(),
        }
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
        row
    }
}
