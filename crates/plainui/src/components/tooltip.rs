//! Tooltip: hover-revealed bubble anchored above/below its trigger.
//!
//! Implemented with GPUI's group-hover style mechanism (the bubble is
//! `invisible` until any member of its group is hovered), so no
//! per-tooltip state or timers are needed. GPUI 0.2.2 has no
//! focus-triggered group style (`group_focus` is main-only) and no
//! hover *delay* — tooltips appear immediately on hover in this phase.

use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::Theme;
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, Corner, Div, ElementId, InteractiveElement, IntoElement, ParentElement, Styled,
    div, point, px,
};

/// Tooltip placement relative to the trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum TooltipPlacement {
    /// Bubble above the trigger.
    #[default]
    Top,
    /// Bubble below the trigger.
    Bottom,
}

/// Hover tooltip wrapping a trigger element.
pub struct Tooltip {
    id: ElementId,
    theme: Theme,
    text: gpui::SharedString,
    placement: TooltipPlacement,
    trigger: AnyElement,
}

impl std::fmt::Debug for Tooltip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tooltip")
            .field("text", &self.text)
            .field("placement", &self.placement)
            .finish_non_exhaustive()
    }
}

impl Tooltip {
    /// New tooltip with the given `id` (unique among siblings) and text.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, text: impl Into<gpui::SharedString>) -> Tooltip {
        Tooltip {
            id: id.into(),
            theme: Theme::light(),
            text: text.into(),
            placement: TooltipPlacement::Top,
            trigger: div().into_any_element(),
        }
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Tooltip {
        self.theme = theme;
        self
    }

    /// Placement (`Top` default, `Bottom` supported).
    #[must_use]
    pub fn placement(mut self, placement: TooltipPlacement) -> Tooltip {
        self.placement = placement;
        self
    }

    /// Trigger element wrapped by the tooltip.
    #[must_use]
    pub fn child(mut self, trigger: impl IntoElement) -> Tooltip {
        self.trigger = trigger.into_any_element();
        self
    }
}

impl IntoElement for Tooltip {
    type Element = Div;

    fn into_element(self) -> Div {
        let theme = self.theme.clone();
        let tokens = &theme.tokens;
        let group_name: gpui::SharedString = format!("plainui-tooltip-{id:?}", id = self.id).into();
        let bubble = div()
            .flex()
            .max_w(tokens.spacing(64.0))
            .px(tokens.spacing(2.0))
            .py(tokens.spacing(1.0))
            .rounded_token(tokens, Radius::Sm)
            .bg(theme.colors.get(SemanticColor::Foreground))
            .text_color(theme.colors.get(SemanticColor::Background))
            .shadow_theme(&theme, crate::tokens::ShadowLevel::Md)
            .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
            .invisible()
            .group_hover(group_name.clone(), gpui::Styled::visible)
            .child(self.text.clone());
        let gap = tokens.spacing(1.5);
        let anchored = match self.placement {
            TooltipPlacement::Top => gpui::anchored()
                .anchor(Corner::BottomLeft)
                .offset(point(px(0.0), -gap)),
            TooltipPlacement::Bottom => gpui::anchored().anchor(Corner::TopLeft).offset(point(
                px(0.0),
                theme.tokens.control_height(crate::tokens::ControlSize::Md) + gap,
            )),
        };
        div()
            .relative()
            .group(group_name)
            .child(self.trigger)
            .child(gpui::deferred(anchored.child(bubble)).with_priority(2))
    }
}
