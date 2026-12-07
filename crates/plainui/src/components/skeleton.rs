//! Skeleton: shimmering placeholder blocks while content loads.

use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{DurationToken, Radius};
use gpui::{Animation, AnimationExt, Div, Hsla, IntoElement, ParentElement, Styled, div};

/// Placeholder shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkeletonShape {
    /// Rounded rectangle block.
    Block,
    /// Circle.
    Circle,
    /// A stack of text lines (widths taper on the last line).
    Text,
}

/// Shimmering skeleton placeholder.
#[derive(Clone, Debug)]
pub struct Skeleton {
    theme: Option<Theme>,
    shape: SkeletonShape,
    lines: usize,
    id: gpui::ElementId,
    width_steps: f32,
}

impl Skeleton {
    /// New block skeleton.
    #[must_use]
    pub fn new(id: impl Into<gpui::ElementId>) -> Skeleton {
        Skeleton {
            theme: None,
            shape: SkeletonShape::Block,
            lines: 3,
            id: id.into(),
            width_steps: 40.0,
        }
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Skeleton {
        self.theme = Some(theme);
        self
    }

    /// Shape.
    #[must_use]
    pub fn shape(mut self, shape: SkeletonShape) -> Skeleton {
        self.shape = shape;
        self
    }

    /// Number of text lines for `SkeletonShape::Text`.
    #[must_use]
    pub fn lines(mut self, lines: usize) -> Skeleton {
        self.lines = lines.max(1);
        self
    }

    /// Block width in spacing steps.
    #[must_use]
    pub fn width_steps(mut self, steps: f32) -> Skeleton {
        self.width_steps = steps.max(1.0);
        self
    }
}

fn shimmer_block(
    theme: &Theme,
    id: impl Into<gpui::ElementId>,
    radius: Radius,
    make: impl FnOnce(Div) -> Div,
) -> Div {
    // A muted base with a translucent shimmer overlay whose opacity
    // oscillates via GPUI's repeating animation (period from tokens).
    let overlay = div()
        .size_full()
        .rounded_token(&theme.tokens, radius)
        .bg(Hsla {
            h: 0.0,
            s: 0.0,
            l: 1.0,
            a: 0.35,
        })
        .with_animation(
            id.into(),
            Animation::new(theme.tokens.duration(DurationToken::Slower)).repeat(),
            |element, delta| {
                let wave = if delta < 0.5 {
                    delta * 2.0
                } else {
                    2.0 - delta * 2.0
                };
                element.opacity(0.15 + 0.85 * wave)
            },
        );
    make(
        div()
            .relative()
            .child(div().absolute().inset_0().child(overlay)),
    )
}

impl IntoElement for Skeleton {
    type Element = Div;

    fn into_element(self) -> Div {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let base: Hsla = theme.colors.get(SemanticColor::Muted);
        let row_h = tokens.spacing(4.0);
        match self.shape {
            SkeletonShape::Block => {
                shimmer_block(&theme, (self.id.clone(), "block"), Radius::Lg, |root| {
                    root.w(tokens.spacing(self.width_steps))
                        .h(tokens.spacing(16.0))
                        .rounded_token(tokens, Radius::Lg)
                        .bg(base)
                })
            }
            SkeletonShape::Circle => {
                let d = tokens.control_height(crate::tokens::ControlSize::Lg);
                shimmer_block(&theme, (self.id.clone(), "circle"), Radius::Full, |root| {
                    root.size(d).rounded_token(tokens, Radius::Full).bg(base)
                })
            }
            SkeletonShape::Text => {
                let mut column = div().flex().flex_col().gap(tokens.spacing(2.0)).w_full();
                for index in 0..self.lines {
                    let width = if index + 1 == self.lines && self.lines > 1 {
                        tokens.spacing(self.width_steps * 0.6)
                    } else {
                        tokens.spacing(self.width_steps)
                    };
                    let line_id: gpui::ElementId =
                        (self.id.clone(), format!("line-{index}")).into();
                    column = column.child(shimmer_block(&theme, line_id, Radius::Sm, |root| {
                        root.w(width)
                            .h(row_h)
                            .rounded_token(tokens, Radius::Sm)
                            .bg(base)
                    }));
                }
                column
            }
        }
    }
}
