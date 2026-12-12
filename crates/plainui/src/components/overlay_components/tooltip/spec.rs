//! spec (split from `tooltip.rs`; see the parent module docs).

use crate::overlay::{DEFAULT_OVERLAY_GAP, OverlayConfig, OverlayMode, OverlayPlacement};
use crate::text_engine::ParagraphDirection;
use crate::theme::Theme;
use gpui::{AnyElement, Element, ElementId, FocusHandle, IntoElement, point, px};
use std::time::Duration;

use super::component::*;
use super::layer::*;

/// Static tooltip configuration: plain `Copy` data usable in `const`
/// and `static` items, shared by any number of triggers.
///
/// ```rust
/// use plainui::prelude::*;
///
/// const SAVE_TOOLTIP: TooltipConfig =
///     TooltipConfig::new("Save changes").fixed(OverlayPlacement::Bottom);
///
/// let save = Button::new("Save").tooltip(SAVE_TOOLTIP);
/// let apply = Button::new("Apply").tooltip(SAVE_TOOLTIP);
/// ```
///
/// Dynamic text and custom element content do not belong here — use
/// [`Tooltip`] instances for those. Runtime state (hover, timers,
/// position) is never stored in the config, so triggers sharing one
/// config are fully independent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TooltipConfig {
    /// Bubble text.
    pub text: &'static str,
    /// Placement mode (default adaptive `Auto`).
    pub mode: OverlayMode,
    /// Gap in logical px between trigger and bubble (default 8).
    pub gap: f32,
    /// Viewport padding honoured when shifting, logical px (default 8).
    pub padding: f32,
    /// Extra X offset in logical px applied after placement.
    pub offset_x: f32,
    /// Extra Y offset in logical px applied after placement.
    pub offset_y: f32,
    /// Allow switching sides when the preferred side lacks room.
    pub auto_flip: bool,
    /// Clamp the cross axis into the viewport.
    pub auto_shift: bool,
    /// Show delay in milliseconds once the trigger activates (default 0).
    pub hover_delay_ms: u64,
    /// Hide delay in milliseconds once the trigger deactivates (default 0).
    pub hide_delay_ms: u64,
    /// Requested writing direction (default `Auto` → LTR):
    /// under RTL, Top/Bottom Start/End placements mirror.
    pub direction: ParagraphDirection,
}

impl TooltipConfig {
    /// New adaptive (Auto) config for `text`, 8px gap/padding, no delays.
    #[must_use]
    pub const fn new(text: &'static str) -> Self {
        TooltipConfig {
            text,
            mode: OverlayMode::Auto,
            gap: DEFAULT_OVERLAY_GAP,
            padding: 8.0,
            offset_x: 0.0,
            offset_y: 0.0,
            auto_flip: true,
            auto_shift: true,
            hover_delay_ms: 0,
            hide_delay_ms: 0,
            direction: ParagraphDirection::Auto,
        }
    }

    /// Adaptive auto placement.
    #[must_use]
    pub const fn auto(mut self) -> TooltipConfig {
        self.mode = OverlayMode::Auto;
        self
    }

    /// Prefer a placement; flipping/shifting may still move the bubble.
    #[must_use]
    pub const fn preferred(mut self, placement: OverlayPlacement) -> TooltipConfig {
        self.mode = OverlayMode::Preferred(placement);
        self
    }

    /// Shortcut for [`TooltipConfig::preferred`].
    #[must_use]
    pub const fn placement(self, placement: OverlayPlacement) -> TooltipConfig {
        self.preferred(placement)
    }

    /// Fixed placement: the bubble never changes side or alignment.
    #[must_use]
    pub const fn fixed(mut self, placement: OverlayPlacement) -> TooltipConfig {
        self.mode = OverlayMode::Fixed(placement);
        self
    }

    /// Custom (manual) placement: offsets honoured exactly;
    /// flipping/shifting off unless re-enabled.
    #[must_use]
    pub const fn custom(mut self, placement: OverlayPlacement) -> TooltipConfig {
        self.mode = OverlayMode::Custom(placement);
        self.auto_flip = false;
        self.auto_shift = false;
        self
    }

    /// Full mode override.
    #[must_use]
    pub const fn mode(mut self, mode: OverlayMode) -> TooltipConfig {
        self.mode = mode;
        self
    }

    /// Gap between trigger and bubble, in logical px.
    #[must_use]
    pub const fn gap(mut self, gap: f32) -> TooltipConfig {
        self.gap = gap;
        self
    }

    /// Viewport padding honoured when shifting, in logical px.
    #[must_use]
    pub const fn padding(mut self, padding: f32) -> TooltipConfig {
        self.padding = padding;
        self
    }

    /// Extra X/Y offset in logical px applied after placement.
    #[must_use]
    pub const fn offset(mut self, x: f32, y: f32) -> TooltipConfig {
        self.offset_x = x;
        self.offset_y = y;
        self
    }

    /// Enable/disable side flipping.
    #[must_use]
    pub const fn auto_flip(mut self, enabled: bool) -> TooltipConfig {
        self.auto_flip = enabled;
        self
    }

    /// Enable/disable cross-axis viewport clamping.
    #[must_use]
    pub const fn auto_shift(mut self, enabled: bool) -> TooltipConfig {
        self.auto_shift = enabled;
        self
    }

    /// Delay in milliseconds between activation (hover/focus) and showing.
    #[must_use]
    pub const fn hover_delay(mut self, delay_ms: u64) -> TooltipConfig {
        self.hover_delay_ms = delay_ms;
        self
    }

    /// Delay in milliseconds between deactivation and hiding.
    #[must_use]
    pub const fn hide_delay(mut self, delay_ms: u64) -> TooltipConfig {
        self.hide_delay_ms = delay_ms;
        self
    }

    /// Requested writing direction (default `Auto`).
    #[must_use]
    pub const fn direction(mut self, direction: ParagraphDirection) -> TooltipConfig {
        self.direction = direction;
        self
    }

    /// Resolve into the shared overlay engine configuration.
    #[must_use]
    pub const fn to_overlay_config(self) -> OverlayConfig {
        OverlayConfig {
            mode: self.mode,
            gap: px(self.gap),
            padding: px(self.padding),
            offset: point(px(self.offset_x), px(self.offset_y)),
            auto_flip: self.auto_flip,
            auto_shift: self.auto_shift,
            hover_delay: Duration::from_millis(self.hover_delay_ms),
            hide_delay: Duration::from_millis(self.hide_delay_ms),
        }
    }
}

impl Default for TooltipConfig {
    fn default() -> TooltipConfig {
        TooltipConfig::new("")
    }
}

/// Bubble content: plain text (the common case) or a custom element
/// (the escape hatch, for rich/dynamic bubbles).
pub(super) enum TooltipContent {
    Text(gpui::SharedString),
    Element(AnyElement),
}

/// Resolved tooltip attachment: everything needed to render a bubble
/// for one trigger. Produced by [`IntoTooltipSpec`] conversions;
/// consumed by the `.tooltip(..)` builders.
pub struct TooltipSpec {
    pub(super) id: Option<ElementId>,
    pub(super) theme: Option<Theme>,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) content: TooltipContent,
    pub(super) config: OverlayConfig,
    pub(super) direction: ParagraphDirection,
}

impl TooltipSpec {
    /// Spec from a static config (used by component config application).
    pub(crate) fn from_static(config: TooltipConfig) -> TooltipSpec {
        let mut spec = TooltipSpec::from_text(config.text.into(), config.to_overlay_config());
        spec.direction = config.direction;
        spec
    }

    fn from_text(text: gpui::SharedString, config: OverlayConfig) -> TooltipSpec {
        TooltipSpec {
            id: Some(ElementId::from(text.clone())),
            theme: None,
            focus_handle: None,
            content: TooltipContent::Text(text),
            config,
            direction: ParagraphDirection::Auto,
        }
    }
}

/// Anything that can be passed to `.tooltip(..)`: plain text
/// (`&str`, `String`, `SharedString`), a [`TooltipConfig`] (usually a
/// shared `const`), or a full [`Tooltip`] instance.
pub trait IntoTooltipSpec {
    /// Resolve into a runtime spec.
    fn into_tooltip_spec(self) -> TooltipSpec;
}

impl IntoTooltipSpec for &str {
    fn into_tooltip_spec(self) -> TooltipSpec {
        TooltipSpec::from_text(
            gpui::SharedString::from(self.to_owned()),
            OverlayConfig::default(),
        )
    }
}

impl IntoTooltipSpec for String {
    fn into_tooltip_spec(self) -> TooltipSpec {
        TooltipSpec::from_text(gpui::SharedString::from(self), OverlayConfig::default())
    }
}

impl IntoTooltipSpec for gpui::SharedString {
    fn into_tooltip_spec(self) -> TooltipSpec {
        TooltipSpec::from_text(self, OverlayConfig::default())
    }
}

impl IntoTooltipSpec for &TooltipConfig {
    fn into_tooltip_spec(self) -> TooltipSpec {
        // `from_static` preserves `direction` (round-6 RTL wiring);
        // `from_text` would reset it to `Auto`.
        TooltipSpec::from_static(*self)
    }
}

impl IntoTooltipSpec for TooltipConfig {
    fn into_tooltip_spec(self) -> TooltipSpec {
        TooltipSpec::from_static(self)
    }
}

impl IntoTooltipSpec for Tooltip {
    fn into_tooltip_spec(self) -> TooltipSpec {
        TooltipSpec {
            id: self.id,
            theme: self.theme,
            focus_handle: self.focus_handle,
            content: self.content,
            config: self.config,
            direction: self.direction,
        }
    }
}

/// Attach a tooltip to any element — PlainUI components and raw GPUI
/// elements alike:
///
/// ```rust
/// use plainui::prelude::*;
/// use plainui::gpui::{div, ParentElement};
///
/// let label = div().child("Hover me").tooltip("Shared GPUI tooltip");
/// let save = Button::new("Save").tooltip("Save changes");
/// ```
///
/// Runtime identity comes from the trigger element's own GPUI id
/// (stateful triggers) — never from the tooltip text/config — so
/// independent triggers stay independent even with identical specs.
/// Stateless triggers without an element id still show on hover;
/// give them an `.id(..)` (or use a PlainUI component) to also get
/// delay/focus persistence. The main interactive PlainUI components
/// expose inherent `.tooltip(..)` builders with the same semantics
/// plus focus support.
pub trait TooltipExt: Sized {
    /// Attach `spec` as this element's hover/focus tooltip.
    fn tooltip(self, spec: impl IntoTooltipSpec) -> WithTooltip<Self>;
}

impl<E> TooltipExt for E
where
    E: IntoElement + 'static,
{
    fn tooltip(self, spec: impl IntoTooltipSpec) -> WithTooltip<Self> {
        WithTooltip {
            trigger: self,
            spec: spec.into_tooltip_spec(),
        }
    }
}

/// An element with a tooltip attached (see [`TooltipExt`]).
pub struct WithTooltip<E> {
    pub(super) trigger: E,
    pub(super) spec: TooltipSpec,
}

impl<E> std::fmt::Debug for WithTooltip<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("WithTooltip").finish_non_exhaustive()
    }
}

impl<E> WithTooltip<E>
where
    E: IntoElement + 'static,
{
    /// Theme for the bubble (defaults to the global/default theme).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> WithTooltip<E> {
        self.spec.theme = Some(theme);
        self
    }
}

impl<E> IntoElement for WithTooltip<E>
where
    E: IntoElement + 'static,
{
    type Element = TooltipLayer;

    fn into_element(self) -> TooltipLayer {
        let element = self.trigger.into_element();
        let mut spec = self.spec;
        // Identity follows the trigger's own GPUI element id, never
        // the (possibly shared) spec: two triggers with identical
        // text/config stay fully independent. Stateless triggers
        // (no element id) get `None` and degrade to stateless hover.
        spec.id = element.id().map(|id| (id, "tooltip").into());
        Tooltip::from_spec(spec, element.into_any_element()).into_element()
    }
}
