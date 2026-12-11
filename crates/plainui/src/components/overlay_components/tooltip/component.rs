//! component (split from `tooltip.rs`; see the parent module docs).

use crate::overlay::{OverlayConfig, OverlayMode, OverlayPlacement};
use crate::styling::TokenStyleExt;
use crate::text_engine::ParagraphDirection;
use crate::theme::Theme;
use gpui::{
    AnyElement, Element, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Pixels, Point, Styled, div, point,
};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use super::spec::*;
use super::state::*;

/// Hover/focus tooltip wrapping a trigger element, or attached to a
/// component via `.tooltip(..)`.
///
/// Minimal:
///
/// ```rust
/// use plainui::prelude::*;
/// let tip = Tooltip::text("Save changes");
/// let save = Button::new("Save").tooltip(tip);
/// ```
///
/// Full builder (advanced/custom content):
///
/// ```rust
/// use plainui::prelude::*;
/// use plainui::gpui::{div, px, ParentElement};
/// let tip = Tooltip::new("export-tip", "Export")
///     .fixed(OverlayPlacement::Bottom)
///     .gap(px(12.0))
///     .hover_delay(250)
///     .content(div().child("Export report"));
/// let export = Button::new("Export").tooltip(tip);
/// ```
pub struct Tooltip {
    pub(super) id: Option<ElementId>,
    pub(super) theme: Option<Theme>,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) content: TooltipContent,
    pub(super) config: OverlayConfig,
    pub(super) direction: ParagraphDirection,
    pub(super) trigger: AnyElement,
    pub(super) hovered: Rc<Cell<bool>>,
}

impl std::fmt::Debug for Tooltip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Tooltip")
            .field("config", &self.config)
            .finish_non_exhaustive()
    }
}

impl Tooltip {
    /// New tooltip with an explicit id (unique among siblings) and text.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, text: impl Into<gpui::SharedString>) -> Tooltip {
        let id: ElementId = id.into();
        let hovered = hover_cell_for(&id);
        Tooltip {
            id: Some(id),
            theme: None,
            focus_handle: None,
            content: TooltipContent::Text(text.into()),
            config: OverlayConfig::default(),
            direction: ParagraphDirection::Auto,
            trigger: div().into_any_element(),
            hovered,
        }
    }

    /// Tooltip from text alone; the element id derives from the text.
    #[must_use]
    pub fn text(text: impl Into<gpui::SharedString>) -> Tooltip {
        let text: gpui::SharedString = text.into();
        let id = ElementId::from(text.clone());
        let hovered = hover_cell_for(&id);
        Tooltip {
            id: Some(id),
            theme: None,
            focus_handle: None,
            content: TooltipContent::Text(text),
            config: OverlayConfig::default(),
            direction: ParagraphDirection::Auto,
            trigger: div().into_any_element(),
            hovered,
        }
    }

    /// Tooltip from a static [`TooltipConfig`] (often a shared `const`).
    #[must_use]
    pub fn from_config(config: TooltipConfig) -> Tooltip {
        let id = ElementId::from(gpui::SharedString::from(config.text));
        let hovered = hover_cell_for(&id);
        Tooltip {
            id: Some(id),
            theme: None,
            focus_handle: None,
            content: TooltipContent::Text(config.text.into()),
            config: config.to_overlay_config(),
            direction: config.direction,
            trigger: div().into_any_element(),
            hovered,
        }
    }

    /// Custom element content instead of text (advanced escape hatch).
    ///
    /// Accessibility: content already accessibility-wrapped at its
    /// root keeps its own node/name; other content gets an unnamed
    /// role-only `SemanticRole::Tooltip` node (no plain text can be
    /// derived from an opaque element). See the module docs.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Tooltip {
        self.content = TooltipContent::Element(content.into_any_element());
        self
    }

    /// Theme for the bubble.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Tooltip {
        self.theme = Some(theme);
        self
    }

    /// Focus handle whose focus state also shows the tooltip
    /// (keyboard accessibility). Components with inherent
    /// `.tooltip(..)` builders wire their own handle automatically.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Tooltip {
        self.focus_handle = Some(handle);
        self
    }

    /// Placement mode (see [`OverlayMode`]).
    #[must_use]
    pub fn mode(mut self, mode: OverlayMode) -> Tooltip {
        self.config.mode = mode;
        self
    }

    /// Adaptive auto placement.
    #[must_use]
    pub fn auto(mut self) -> Tooltip {
        self.config.mode = OverlayMode::Auto;
        self
    }

    /// Preferred placement (may flip/shift to avoid collisions).
    #[must_use]
    pub fn preferred(mut self, placement: OverlayPlacement) -> Tooltip {
        self.config.mode = OverlayMode::Preferred(placement);
        self
    }

    /// Shortcut for [`Tooltip::preferred`].
    #[must_use]
    pub fn placement(mut self, placement: OverlayPlacement) -> Tooltip {
        self.config.mode = OverlayMode::Preferred(placement);
        self
    }

    /// Fixed placement: never changes side or alignment.
    #[must_use]
    pub fn fixed(mut self, placement: OverlayPlacement) -> Tooltip {
        self.config.mode = OverlayMode::Fixed(placement);
        self
    }

    /// Custom (manual) placement: flipping/shifting off unless
    /// re-enabled via [`Tooltip::auto_flip`] / [`Tooltip::auto_shift`].
    #[must_use]
    pub fn custom(mut self, placement: OverlayPlacement) -> Tooltip {
        self.config.mode = OverlayMode::Custom(placement);
        self.config.auto_flip = false;
        self.config.auto_shift = false;
        self
    }

    /// Requested writing direction (default `Auto` → LTR;
    /// explicit `ParagraphDirection::Rtl` only — bubble text
    /// is not sampled). Under RTL, Top/Bottom `Start`/`End`
    /// placements mirror horizontally via the shared
    /// `mirror_placement` helper (Left/Right placements and
    /// `Auto` are unchanged).
    #[must_use]
    pub fn direction(mut self, direction: ParagraphDirection) -> Tooltip {
        self.direction = direction;
        self
    }

    /// Gap between trigger and bubble.
    #[must_use]
    pub fn gap(mut self, gap: Pixels) -> Tooltip {
        self.config.gap = gap;
        self
    }

    /// Viewport padding honoured when shifting.
    #[must_use]
    pub fn padding(mut self, padding: Pixels) -> Tooltip {
        self.config.padding = padding;
        self
    }

    /// Extra offset applied after placement.
    #[must_use]
    pub fn offset(mut self, offset: Point<Pixels>) -> Tooltip {
        self.config.offset = offset;
        self
    }

    /// Extra X/Y offset applied after placement.
    #[must_use]
    pub fn offset_xy(mut self, x: Pixels, y: Pixels) -> Tooltip {
        self.config.offset = point(x, y);
        self
    }

    /// Enable/disable side flipping.
    #[must_use]
    pub fn auto_flip(mut self, enabled: bool) -> Tooltip {
        self.config.auto_flip = enabled;
        self
    }

    /// Enable/disable cross-axis viewport clamping.
    #[must_use]
    pub fn auto_shift(mut self, enabled: bool) -> Tooltip {
        self.config.auto_shift = enabled;
        self
    }

    /// Delay before showing once the trigger activates (hover or focus).
    #[must_use]
    pub fn hover_delay(mut self, delay: Duration) -> Tooltip {
        self.config.hover_delay = delay;
        self
    }

    /// Delay before hiding once the trigger deactivates.
    #[must_use]
    pub fn hide_delay(mut self, delay: Duration) -> Tooltip {
        self.config.hide_delay = delay;
        self
    }

    /// Trigger element wrapped by the tooltip.
    #[must_use]
    pub fn child(mut self, trigger: impl IntoElement) -> Tooltip {
        self.trigger = trigger.into_any_element();
        self
    }

    pub(crate) fn from_spec(spec: TooltipSpec, trigger: AnyElement) -> Tooltip {
        let hovered = match &spec.id {
            Some(id) => hover_cell_for(id),
            None => Rc::new(Cell::new(false)),
        };
        Tooltip {
            id: spec.id,
            theme: spec.theme,
            focus_handle: spec.focus_handle,
            content: spec.content,
            config: spec.config,
            direction: spec.direction,
            trigger,
            hovered,
        }
    }
}
