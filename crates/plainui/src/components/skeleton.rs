//! Skeleton: shimmering placeholder blocks while content loads.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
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

/// Reusable skeleton configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
/// Shimmering skeleton placeholder.
pub struct SkeletonConfig {
    /// Shape.
    pub shape: Option<SkeletonShape>,
    /// Text line count.
    pub lines: Option<usize>,
    /// Base + conditional styles.
    pub styles: StyleProps,
}

impl SkeletonConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> SkeletonConfig {
        SkeletonConfig {
            shape: None,
            lines: None,
            styles: StyleProps::new(),
        }
    }

    /// Set shape.
    #[must_use]
    pub const fn shape(mut self, value: SkeletonShape) -> SkeletonConfig {
        self.shape = Some(value);
        self
    }

    /// Set lines.
    #[must_use]
    pub const fn lines(mut self, value: usize) -> SkeletonConfig {
        self.lines = Some(value);
        self
    }
}
/// Shimmering skeleton placeholder.
#[derive(Clone, Debug)]
pub struct Skeleton {
    theme: Option<Theme>,
    shape: SkeletonShape,
    lines: usize,
    id: gpui::ElementId,
    width_steps: f32,
    styles: StyleProps,
}

impl Skeleton {
    /// New block skeleton.
    #[must_use]
    pub fn new(id: impl Into<gpui::ElementId>) -> Skeleton {
        Skeleton {
            styles: StyleProps::default(),
            theme: None,
            shape: SkeletonShape::Block,
            lines: 3,
            id: id.into(),
            width_steps: 40.0,
        }
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Skeleton {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Skeleton {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Skeleton {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Skeleton {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Skeleton {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Skeleton {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Skeleton {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Skeleton {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`SkeletonConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: SkeletonConfig) -> Skeleton {
        if let Some(v) = config.shape {
            self.shape = v;
        }
        if let Some(v) = config.lines {
            self.lines = v;
        }
        self.styles = self.styles.merge(config.styles);
        self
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
        let element = match self.shape {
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
        };
        self.styles.apply_all(element, &theme, false)
    }
}

impl crate::config::ComponentConfigMerge for SkeletonConfig {
    fn merged(self, other: SkeletonConfig) -> SkeletonConfig {
        SkeletonConfig {
            shape: other.shape.or(self.shape),
            lines: other.lines.or(self.lines),
            styles: self.styles.merge(other.styles),
        }
    }
}
