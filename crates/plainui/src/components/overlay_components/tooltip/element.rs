//! element (split from `tooltip.rs`; see the parent module docs).

use crate::overlay::{
    DEFAULT_OVERLAY_GAP, OverlayConfig, OverlayFrame, OverlayMode, OverlayPlacement,
    compute_overlay,
};
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, Bounds, ContentMask, Display, Div, Element, ElementId, FocusHandle,
    GlobalElementId, InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement,
    Pixels, Point, Position, Stateful, Style, Styled, Task, Window, div, point, px,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::bubble::*;
use super::component::*;
use super::layer::*;
use super::spec::*;
use super::state::*;
use super::tests::*;
use super::wrap::*;
use super::*;

impl IntoElement for Tooltip {
    type Element = TooltipLayer;

    fn into_element(self) -> TooltipLayer {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        // Config defaults fill in anything the builder left at its
        // built-in default (explicit builder values win).
        let mut config = self.config;
        {
            let defaults = crate::config::current().tooltip;
            if config.mode == OverlayMode::Auto {
                if let Some(placement) = defaults.placement {
                    config.mode = OverlayMode::Preferred(placement);
                }
            }
            if f32::from(config.gap) == crate::overlay::DEFAULT_OVERLAY_GAP {
                if let Some(gap) = defaults.gap {
                    config.gap = px(gap);
                }
            }
            if f32::from(config.padding) == crate::overlay::DEFAULT_OVERLAY_PADDING {
                if let Some(padding) = defaults.padding {
                    config.padding = px(padding);
                }
            }
            if config.hover_delay.is_zero() {
                if let Some(ms) = defaults.hover_delay_ms {
                    config.hover_delay = Duration::from_millis(ms);
                }
            }
            if config.hide_delay.is_zero() {
                if let Some(ms) = defaults.hide_delay_ms {
                    config.hide_delay = Duration::from_millis(ms);
                }
            }
            if config.auto_flip && defaults.auto_flip == Some(false) {
                config.auto_flip = false;
            }
            if config.auto_shift && defaults.auto_shift == Some(false) {
                config.auto_shift = false;
            }
        }
        let shared = shared_for(&self.id);

        let bubble: AnyElement = match self.content {
            TooltipContent::Text(text) => div()
                .debug_selector(|| "plainui-tooltip-bubble".to_string())
                .flex()
                .max_w(tokens.spacing(64.0))
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(1.0))
                .rounded_token(tokens, Radius::Sm)
                .bg(theme.colors.get(SemanticColor::Foreground))
                .text_color(theme.colors.get(SemanticColor::Background))
                .shadow_theme(&theme, crate::tokens::ShadowLevel::Md)
                .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                .child(text)
                .into_any_element(),
            TooltipContent::Element(content) => div()
                .debug_selector(|| "plainui-tooltip-bubble".to_string())
                .child(content)
                .into_any_element(),
        };
        let bubble = gpui::deferred(OverlayBubble {
            content: bubble,
            config,
            shared: shared.clone(),
        })
        .with_priority(2)
        .into_any_element();

        TooltipLayer {
            trigger: self.trigger,
            bubble,
            config,
            shared,
            hovered_cell: self.hovered.clone(),
            focus_handle: self.focus_handle,
            id_hint: self.id,
        }
    }
}
