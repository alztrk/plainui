//! element (split from `tooltip.rs`; see the parent module docs).

use crate::accessibility::{AccessibilityInfo, SemanticRole};
use crate::overlay::OverlayMode;
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::resolve_theme;
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{AnyElement, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use std::time::Duration;

use super::bubble::*;
use super::component::*;
use super::layer::*;
use super::spec::*;
use super::state::*;

impl IntoElement for Tooltip {
    type Element = TooltipLayer;

    #[allow(clippy::too_many_lines)] // bubble sizing + layer assembly in one pass
    fn into_element(self) -> TooltipLayer {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        // Config defaults fill in anything the builder left at its
        // built-in default (explicit builder values win).
        let mut config = self.config;
        {
            let defaults = crate::config::current().tooltip;
            if config.mode == OverlayMode::Auto
                && let Some(placement) = defaults.placement
            {
                config.mode = OverlayMode::Preferred(placement);
            }
            if f32::from(config.gap) == crate::overlay::DEFAULT_OVERLAY_GAP
                && let Some(gap) = defaults.gap
            {
                config.gap = px(gap);
            }
            if f32::from(config.padding) == crate::overlay::DEFAULT_OVERLAY_PADDING
                && let Some(padding) = defaults.padding
            {
                config.padding = px(padding);
            }
            if config.hover_delay.is_zero()
                && let Some(ms) = defaults.hover_delay_ms
            {
                config.hover_delay = Duration::from_millis(ms);
            }
            if config.hide_delay.is_zero()
                && let Some(ms) = defaults.hide_delay_ms
            {
                config.hide_delay = Duration::from_millis(ms);
            }
            if config.auto_flip && defaults.auto_flip == Some(false) {
                config.auto_flip = false;
            }
            if config.auto_shift && defaults.auto_shift == Some(false) {
                config.auto_shift = false;
            }
        }
        let shared = shared_for(self.id.as_ref());

        // Accessibility (see module docs): text bubbles get a
        // `SemanticRole::Tooltip` node named with the tooltip text.
        // Element content that is already accessibility-wrapped at
        // its root (e.g. `RichText`, or an explicit
        // `wrap_accessible`) keeps its own node — wrapping again
        // would double-register — while other element content gets
        // a role-only Tooltip node with no name (`hidden = false`):
        // `AnyElement` carries no readable plain text and there is
        // no plain-text extraction helper for rich/element content,
        // so no name can be derived here.
        let (bubble, accessible_name, content_already_accessible): (
            AnyElement,
            Option<gpui::SharedString>,
            bool,
        ) = match self.content {
            TooltipContent::Text(text) => {
                let name = (!text.as_str().is_empty()).then(|| text.clone());
                (
                    div()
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
                    name,
                    false,
                )
            }
            TooltipContent::Element(mut content) => {
                // Root-level detection only: an accessible node
                // nested inside a plain container cannot be seen
                // through `AnyElement`, so such content gets the
                // Tooltip node as a parent of its own node.
                let already = content
                    .downcast_mut::<crate::accessibility::AccessibleElement>()
                    .is_some();
                (
                    // Element content gets the same bubble chrome
                    // as the text path (bg/border-less pill,
                    // padding, shadow, max width), preserving
                    // the inner markup.
                    div()
                        .debug_selector(|| "plainui-tooltip-bubble".to_string())
                        .flex()
                        .flex_col()
                        .max_w(tokens.spacing(64.0))
                        .px(tokens.spacing(2.0))
                        .py(tokens.spacing(1.0))
                        .rounded_token(tokens, Radius::Sm)
                        .bg(theme.colors.get(SemanticColor::Foreground))
                        .text_color(theme.colors.get(SemanticColor::Background))
                        .shadow_theme(&theme, crate::tokens::ShadowLevel::Md)
                        .child(content)
                        .into_any_element(),
                    None,
                    already,
                )
            }
        };
        let bubble = if content_already_accessible {
            bubble
        } else {
            let info = AccessibilityInfo::for_role(SemanticRole::Tooltip);
            let info = match accessible_name {
                Some(name) => info.name(name),
                None => info,
            };
            crate::accessibility::wrap_accessible(bubble, info, None)
        };
        let bubble = gpui::deferred(OverlayBubble {
            content: bubble,
            config,
            direction: self.direction,
            shared: shared.clone(),
            arrow_color: theme.colors.get(SemanticColor::Foreground),
        })
        // Topmost: above dialogs/menus hosting the trigger.
        .with_priority(9)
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
