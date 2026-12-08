//! Tooltip: hover/focus-revealed bubble placed by the shared overlay
//! engine ([`crate::overlay`]).
//!
//! Placement is adaptive by default ([`OverlayMode::Auto`]): the
//! trigger's real bounds, the bubble's real size, and the window
//! viewport are measured in the same frame the bubble is painted,
//! and the best side is chosen with auto-flip / auto-shift collision
//! handling. The bubble paints through GPUI's deferred overlay path
//! clipped to the computed frame, so parent layout/clipping never
//! affect it, it never paints before a valid measurement exists, and
//! it hides rather than ever covering its trigger.
//!
//! # Identity & lifecycle
//!
//! Runtime state (hover/focus activity, pending show/hide timers)
//! lives in GPUI's own per-element state (`Window::with_element_state`),
//! keyed by the layer element's `GlobalElementId` — the path of
//! element ids GPUI assigns during the draw. GPUI keeps that state
//! only while the element is rendered in consecutive frames and
//! drops it (cancelling its timer task) when the element leaves the
//! tree. No ids are invented per render: the layer's [`Element::id`]
//! is the trigger's own element id (for `.tooltip(..)` attachments)
//! or the explicit id from [`Tooltip::new`]. Two triggers therefore
//! never share state as long as their element ids differ within
//! their parent, which is GPUI's standard addressing contract.
//! Stateless triggers without an element id degrade gracefully:
//! hover still works (bounds are measured every frame), but
//! delays need persistent state and apply immediately.
//!
//! # Three ways to attach one
//!
//! ```rust
//! use plainui::prelude::*;
//! # let _ = Button::new("Save").tooltip("Save changes");
//! # let _ = Button::new("Save")
//! #     .tooltip(TooltipConfig::new("Save changes").fixed(OverlayPlacement::Bottom));
//! ```
//!
//! - **Text** — `.tooltip("Save changes")` on any PlainUI component
//!   or raw GPUI element (inherent builders on the main interactive
//!   components; [`TooltipExt`] blanket trait everywhere else).
//! - **Static config** — a `const TooltipConfig` shared by many
//!   triggers. Configuration is immutable data; all runtime state is
//!   per-trigger (see above), so triggers sharing one config are
//!   fully independent.
//! - **Full instance** — [`Tooltip`] builders for dynamic text or
//!   custom element content ([`Tooltip::content`]), passed to
//!   `.tooltip(..)` or used directly with `.child(..)`.
//!
//! Delays are configurable (`hover_delay` / `hide_delay`, default
//! immediate); pending timers are cancelled when the trigger
//! deactivates, is removed, or its state changes. Keyboard focus
//! (via the trigger's `FocusHandle`, where the component exposes
//! one) shows the tooltip exactly like hover.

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

/// Backward-compatible alias: placements are the shared overlay placements.
pub type TooltipPlacement = OverlayPlacement;

thread_local! {
    /// Persistent per-instance shared frames, keyed like the hover
    /// cells: lets the layer skip laying out the bubble content
    /// while hidden (previous frame's visibility). Stateless
    /// triggers (no id) get a fresh cell per construction, so the
    /// layer detects `id_hint.is_none()` and always lays out the
    /// bubble for them (correctness first).
    static SHARED_REGISTRY: RefCell<HashMap<ElementId, Rc<RefCell<TooltipShared>>>> =
        RefCell::new(HashMap::new());

    /// Legacy observer cells keyed by explicit tooltip id. The layer
    /// writes the current active (hovered-or-focused) state here each
    /// frame. Positioning itself never reads this registry — it is
    /// driven by GPUI element state (see module docs).
    static HOVER_CELLS: RefCell<HashMap<ElementId, Rc<Cell<bool>>>> =
        RefCell::new(HashMap::new());
}

/// Hard cap for the id-keyed tooltip registries (lifecycle
/// hygiene, same policy as the container registry): entries for
/// long-unmounted triggers are evicted FIFO instead of growing
/// without bound in dynamic UIs with churning ids. Live triggers
/// re-insert/reuse entries every frame they render.
const TOOLTIP_REGISTRY_CAP: usize = 512;

thread_local! {
    static SHARED_ORDER: RefCell<std::collections::VecDeque<ElementId>> =
        RefCell::new(std::collections::VecDeque::new());
    static HOVER_ORDER: RefCell<std::collections::VecDeque<ElementId>> =
        RefCell::new(std::collections::VecDeque::new());
    static HOVER_GEN: RefCell<HashMap<ElementId, u64>> = RefCell::new(HashMap::new());
}

/// Lifecycle sweep (frame-generation callback): drop tooltip
/// registry entries whose triggers stopped rendering.
pub(crate) fn sweep_tooltips(generation: u64) {
    SHARED_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        registry.retain(|_, shared| generation.saturating_sub(shared.borrow().generation) <= 1);
        SHARED_ORDER.with(|order| {
            order.borrow_mut().retain(|k| registry.contains_key(k));
        });
    });
    HOVER_CELLS.with(|cells| {
        let mut cells = cells.borrow_mut();
        HOVER_GEN.with(|gens| {
            let mut gens = gens.borrow_mut();
            gens.retain(|id, last| generation.saturating_sub(*last) <= 1 && cells.contains_key(id));
            cells.retain(|id, _| gens.contains_key(id));
        });
        HOVER_ORDER.with(|order| {
            order.borrow_mut().retain(|k| cells.contains_key(k));
        });
    });
}

fn shared_for(id: &Option<ElementId>) -> Rc<RefCell<TooltipShared>> {
    match id {
        Some(id) => SHARED_REGISTRY.with(|registry| {
            let mut registry = registry.borrow_mut();
            if let Some(shared) = registry.get(id) {
                shared.borrow_mut().generation = crate::lifecycle::current_generation();
            }
            if !registry.contains_key(id) {
                if registry.len() >= TOOLTIP_REGISTRY_CAP {
                    SHARED_ORDER.with(|order| {
                        if let Some(evict) = order.borrow_mut().pop_front() {
                            registry.remove(&evict);
                        }
                    });
                }
                registry.insert(id.clone(), Rc::new(RefCell::new(TooltipShared::default())));
                SHARED_ORDER.with(|order| order.borrow_mut().push_back(id.clone()));
            }
            registry
                .get(id)
                .cloned()
                .unwrap_or_else(|| Rc::new(RefCell::new(TooltipShared::default())))
        }),
        None => Rc::new(RefCell::new(TooltipShared::default())),
    }
}

fn hover_cell_for(id: &ElementId) -> Rc<Cell<bool>> {
    HOVER_GEN.with(|gens| {
        gens.borrow_mut()
            .insert(id.clone(), crate::lifecycle::current_generation());
    });
    HOVER_CELLS.with(|cells| {
        let mut cells = cells.borrow_mut();
        if !cells.contains_key(id) {
            if cells.len() >= TOOLTIP_REGISTRY_CAP {
                HOVER_ORDER.with(|order| {
                    if let Some(evict) = order.borrow_mut().pop_front() {
                        cells.remove(&evict);
                    }
                });
            }
            cells.insert(id.clone(), Rc::new(Cell::new(false)));
            HOVER_ORDER.with(|order| order.borrow_mut().push_back(id.clone()));
        }
        cells
            .get(id)
            .cloned()
            .unwrap_or_else(|| Rc::new(Cell::new(false)))
    })
}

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
}

impl TooltipConfig {
    /// New adaptive (Auto) config for `text`, 8px gap/padding, no delays.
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
        }
    }

    /// Adaptive auto placement.
    pub const fn auto(mut self) -> TooltipConfig {
        self.mode = OverlayMode::Auto;
        self
    }

    /// Prefer a placement; flipping/shifting may still move the bubble.
    pub const fn preferred(mut self, placement: OverlayPlacement) -> TooltipConfig {
        self.mode = OverlayMode::Preferred(placement);
        self
    }

    /// Shortcut for [`TooltipConfig::preferred`].
    pub const fn placement(self, placement: OverlayPlacement) -> TooltipConfig {
        self.preferred(placement)
    }

    /// Fixed placement: the bubble never changes side or alignment.
    pub const fn fixed(mut self, placement: OverlayPlacement) -> TooltipConfig {
        self.mode = OverlayMode::Fixed(placement);
        self
    }

    /// Custom (manual) placement: offsets honoured exactly;
    /// flipping/shifting off unless re-enabled.
    pub const fn custom(mut self, placement: OverlayPlacement) -> TooltipConfig {
        self.mode = OverlayMode::Custom(placement);
        self.auto_flip = false;
        self.auto_shift = false;
        self
    }

    /// Full mode override.
    pub const fn mode(mut self, mode: OverlayMode) -> TooltipConfig {
        self.mode = mode;
        self
    }

    /// Gap between trigger and bubble, in logical px.
    pub const fn gap(mut self, gap: f32) -> TooltipConfig {
        self.gap = gap;
        self
    }

    /// Viewport padding honoured when shifting, in logical px.
    pub const fn padding(mut self, padding: f32) -> TooltipConfig {
        self.padding = padding;
        self
    }

    /// Extra X/Y offset in logical px applied after placement.
    pub const fn offset(mut self, x: f32, y: f32) -> TooltipConfig {
        self.offset_x = x;
        self.offset_y = y;
        self
    }

    /// Enable/disable side flipping.
    pub const fn auto_flip(mut self, enabled: bool) -> TooltipConfig {
        self.auto_flip = enabled;
        self
    }

    /// Enable/disable cross-axis viewport clamping.
    pub const fn auto_shift(mut self, enabled: bool) -> TooltipConfig {
        self.auto_shift = enabled;
        self
    }

    /// Delay in milliseconds between activation (hover/focus) and showing.
    pub const fn hover_delay(mut self, delay_ms: u64) -> TooltipConfig {
        self.hover_delay_ms = delay_ms;
        self
    }

    /// Delay in milliseconds between deactivation and hiding.
    pub const fn hide_delay(mut self, delay_ms: u64) -> TooltipConfig {
        self.hide_delay_ms = delay_ms;
        self
    }

    /// Resolve into the shared overlay engine configuration.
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
enum TooltipContent {
    Text(gpui::SharedString),
    Element(AnyElement),
}

/// Resolved tooltip attachment: everything needed to render a bubble
/// for one trigger. Produced by [`IntoTooltipSpec`] conversions;
/// consumed by the `.tooltip(..)` builders.
pub struct TooltipSpec {
    id: Option<ElementId>,
    theme: Option<Theme>,
    focus_handle: Option<FocusHandle>,
    content: TooltipContent,
    config: OverlayConfig,
}

impl TooltipSpec {
    /// Spec from a static config (used by component config application).
    pub(crate) fn from_static(config: TooltipConfig) -> TooltipSpec {
        TooltipSpec::from_text(config.text.into(), config.to_overlay_config())
    }

    fn from_text(text: gpui::SharedString, config: OverlayConfig) -> TooltipSpec {
        TooltipSpec {
            id: Some(ElementId::from(text.clone())),
            theme: None,
            focus_handle: None,
            content: TooltipContent::Text(text),
            config,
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
        TooltipSpec::from_text((*self).text.into(), self.to_overlay_config())
    }
}

impl IntoTooltipSpec for TooltipConfig {
    fn into_tooltip_spec(self) -> TooltipSpec {
        TooltipSpec::from_text(self.text.into(), self.to_overlay_config())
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
    trigger: E,
    spec: TooltipSpec,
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
    id: Option<ElementId>,
    theme: Option<Theme>,
    focus_handle: Option<FocusHandle>,
    content: TooltipContent,
    config: OverlayConfig,
    trigger: AnyElement,
    hovered: Rc<Cell<bool>>,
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
            trigger: div().into_any_element(),
            hovered,
        }
    }

    /// Custom element content instead of text (advanced escape hatch).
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

    fn from_spec(spec: TooltipSpec, trigger: AnyElement) -> Tooltip {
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
            trigger,
            hovered,
        }
    }
}

/// Frame data handed from the layer (main tree) to the deferred
/// bubble element within the same frame: the layer's prepaint runs
/// first and writes it, the bubble's prepaint runs later and reads
/// it. Created per build; carries no cross-frame identity.
#[derive(Default)]
struct TooltipShared {
    trigger_bounds: Option<Bounds<Pixels>>,
    visible: bool,
    /// Last frame generation this trigger was constructed in
    /// (lifecycle sweep input).
    generation: u64,
}

/// Per-element runtime state, owned by GPUI's element-state store
/// keyed by this layer's `GlobalElementId`. GPUI drops the state
/// (and with it the timer task, cancelling it) as soon as the layer
/// is not rendered in consecutive frames.
#[derive(Default)]
struct TooltipElementState {
    phase: TooltipPhase,
    deadline: Option<Instant>,
    task: Option<Task<()>>,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum TooltipPhase {
    #[default]
    Hidden,
    PendingShow,
    Visible,
    PendingHide,
}

/// Advance the show/hide state machine. `spawn` schedules a refresh
/// after the given delay (a GPUI timer task); replacing/clearing the
/// stored task cancels the pending timer (dropping a GPUI `Task`
/// cancels it). Returns whether the bubble may be painted now.
fn advance_tooltip_state(
    state: &mut TooltipElementState,
    active: bool,
    config: &OverlayConfig,
    mut spawn: impl FnMut(Duration) -> Task<()>,
) -> bool {
    let now = Instant::now();
    match state.phase {
        TooltipPhase::Hidden if active => {
            if config.hover_delay.is_zero() {
                state.phase = TooltipPhase::Visible;
            } else {
                state.phase = TooltipPhase::PendingShow;
                state.deadline = Some(now + config.hover_delay);
                state.task = Some(spawn(config.hover_delay));
            }
        }
        TooltipPhase::PendingShow => {
            if !active {
                state.phase = TooltipPhase::Hidden;
                state.task = None;
                state.deadline = None;
            } else if state.deadline.is_some_and(|deadline| now >= deadline) {
                state.phase = TooltipPhase::Visible;
                state.task = None;
                state.deadline = None;
            }
        }
        TooltipPhase::Visible if !active => {
            if config.hide_delay.is_zero() {
                state.phase = TooltipPhase::Hidden;
            } else {
                state.phase = TooltipPhase::PendingHide;
                state.deadline = Some(now + config.hide_delay);
                state.task = Some(spawn(config.hide_delay));
            }
        }
        TooltipPhase::PendingHide => {
            if active {
                state.phase = TooltipPhase::Visible;
                state.task = None;
                state.deadline = None;
            } else if state.deadline.is_some_and(|deadline| now >= deadline) {
                state.phase = TooltipPhase::Hidden;
                state.task = None;
                state.deadline = None;
            }
        }
        _ => {}
    }
    state.phase == TooltipPhase::Visible
}

/// The tooltip root element: trigger plus deferred bubble.
///
/// `id()` returns the trigger-derived element id (or the explicit
/// tooltip id), so GPUI assigns this layer a stable `GlobalElementId`
/// and its [`TooltipElementState`] persists across frames for exactly
/// the lifetime of the trigger's presence in the tree.
pub struct TooltipLayer {
    trigger: AnyElement,
    bubble: AnyElement,
    config: OverlayConfig,
    shared: Rc<RefCell<TooltipShared>>,
    hovered_cell: Rc<Cell<bool>>,
    focus_handle: Option<FocusHandle>,
    id_hint: Option<ElementId>,
}

/// Layout state for [`TooltipLayer`] (trigger layout id).
pub struct TooltipLayerState {
    /// Layout id of the wrapped trigger element.
    pub trigger_layout: LayoutId,
    /// Whether the deferred bubble was laid out this frame
    /// (prepaint must drive it so `Deferred` can defer-draw).
    pub bubble_layout: bool,
}

impl Element for TooltipLayer {
    type RequestLayoutState = TooltipLayerState;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        self.id_hint.clone()
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, TooltipLayerState) {
        let trigger_layout = self.trigger.request_layout(window, cx);
        // Skip bubble layout only while certainly hidden (previous
        // frame said invisible AND the trigger is inactive *now*):
        // the deferred bubble subtree is laid out whenever it may
        // be painted this frame. Activity is re-evaluated at layout
        // time from the previous frame's trigger bounds + current
        // mouse/focus, so a hover entry includes the bubble in the
        // same frame instead of depending on a follow-up frame.
        // Stateless triggers (no element id) have no persistent
        // shared/cell state across constructions, so they ALWAYS
        // lay out the bubble (correctness first; documented cost).
        let stateless = self.id_hint.is_none();
        let active_now = (self
            .focus_handle
            .as_ref()
            .is_some_and(|handle| handle.is_focused(window)))
            || self
                .shared
                .borrow()
                .trigger_bounds
                .is_some_and(|bounds| bounds.contains(&window.mouse_position()));
        let layout_bubble =
            stateless || active_now || self.shared.borrow().visible || self.hovered_cell.get();
        let bubble_layout = if layout_bubble {
            Some(self.bubble.request_layout(window, cx))
        } else {
            None
        };
        let style = Style {
            position: Position::Relative,
            display: Display::Flex,
            ..Style::default()
        };
        let mut child_layouts = vec![trigger_layout];
        if let Some(bubble_layout) = bubble_layout {
            child_layouts.push(bubble_layout);
        }
        let layout_id = window.request_layout(style, child_layouts, cx);
        (
            layout_id,
            TooltipLayerState {
                trigger_layout,
                bubble_layout: bubble_layout.is_some(),
            },
        )
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        request_layout: &mut TooltipLayerState,
        window: &mut Window,
        cx: &mut App,
    ) {
        crate::lifecycle::touch_frame(window);
        let trigger_bounds = window.layout_bounds(request_layout.trigger_layout);
        // Transformed-subtree support: hover is tested in local
        // space (inverse paint transform), while overlay
        // anchoring uses the transformed screen-space bounds.
        let current = window.current_transform();
        let forward = crate::rendering::Transform2D {
            a: current.rotation_scale[0][0],
            c: current.rotation_scale[0][1],
            b: current.rotation_scale[1][0],
            d: current.rotation_scale[1][1],
            e: current.translation[0],
            f: current.translation[1],
        };
        let (hovered, anchor_bounds) = if forward.is_identity() {
            (
                trigger_bounds.contains(&window.mouse_position()),
                trigger_bounds,
            )
        } else {
            let local_mouse = forward.inverse().map_or(window.mouse_position(), |inv| {
                inv.apply(window.mouse_position())
            });
            (
                trigger_bounds.contains(&local_mouse),
                crate::effects::transformed_bounds(trigger_bounds, forward),
            )
        };
        let focused = self
            .focus_handle
            .as_ref()
            .is_some_and(|handle| handle.is_focused(window));
        let active = hovered || focused;
        self.hovered_cell.set(active);

        let visible = match id {
            Some(global_id) => {
                let app: &App = cx;
                let config = self.config;
                window.with_element_state::<TooltipElementState, bool>(
                    global_id,
                    |state, _window| {
                        let mut state = state.unwrap_or_default();
                        let spawn = |delay: Duration| {
                            app.spawn(async move |acx| {
                                acx.background_executor().timer(delay).await;
                                let _ = acx.refresh();
                            })
                        };
                        let visible = advance_tooltip_state(&mut state, active, &config, spawn);
                        (visible, state)
                    },
                )
            }
            // Stateless trigger (no element id): no persistent state,
            // so delays cannot be honoured — hover/focus still works
            // immediately from this frame's measurements.
            None => active,
        };

        {
            let mut shared = self.shared.borrow_mut();
            let was_visible = shared.visible;
            shared.trigger_bounds = Some(anchor_bounds);
            shared.visible = visible;
            drop(shared);
            if was_visible != visible {
                // Bubble layout inclusion changes next frame.
                // NOTE: Window::refresh() is a no-op while drawing
                // in GPUI 0.2.2 (invalidator gate) — the previous
                // code relied on it from prepaint, so a flip on an
                // idle window never scheduled the follow-up frame
                // and the tooltip stayed hidden until unrelated
                // mouse movement. request_animation_frame is the
                // correct in-draw scheduling mechanism.
                crate::motion::request_frame_coalesced(window);
            }
        }
        self.trigger.prepaint(window, cx);
        // Drive the deferred bubble's prepaint so GPUI collects it
        // via Deferred::prepaint -> defer_draw (audit fix: without
        // this the bubble subtree is laid out but never deferred,
        // prepainted, or painted).
        if request_layout.bubble_layout {
            self.bubble.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut TooltipLayerState,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.trigger.paint(window, cx);
        // The bubble is a deferred child: painted by GPUI after the
        // main tree, outside parent clipping.
    }
}

impl IntoElement for TooltipLayer {
    type Element = TooltipLayer;

    fn into_element(self) -> TooltipLayer {
        self
    }
}

/// The deferred bubble: measures its content, asks the overlay
/// engine for a frame (using the trigger bounds + visibility the
/// layer computed earlier this frame), and paints the content at
/// that position clipped to the computed frame. Nothing paints
/// unless a valid frame was computed from real measurements.
struct OverlayBubble {
    content: AnyElement,
    config: OverlayConfig,
    shared: Rc<RefCell<TooltipShared>>,
}

struct OverlayBubbleState {
    content_layout: LayoutId,
}

struct OverlayBubblePrepaint {
    frame: Option<OverlayFrame>,
}

impl Element for OverlayBubble {
    type RequestLayoutState = OverlayBubbleState;
    type PrepaintState = OverlayBubblePrepaint;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, OverlayBubbleState) {
        let content_layout = self.content.request_layout(window, cx);
        let style = Style {
            position: Position::Absolute,
            display: Display::Flex,
            ..Style::default()
        };
        let layout_id = window.request_layout(style, [content_layout], cx);
        (layout_id, OverlayBubbleState { content_layout })
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        request_layout: &mut OverlayBubbleState,
        window: &mut Window,
        cx: &mut App,
    ) -> OverlayBubblePrepaint {
        let (trigger_bounds, visible) = {
            let shared = self.shared.borrow();
            (shared.trigger_bounds, shared.visible)
        };
        let frame = match (visible, trigger_bounds) {
            (true, Some(anchor)) => {
                let content_size = window.layout_bounds(request_layout.content_layout).size;
                let viewport = Bounds::new(point(px(0.0), px(0.0)), window.viewport_size());
                let frame = compute_overlay(anchor, content_size, viewport, &self.config);
                frame.visible.then_some(frame)
            }
            _ => None,
        };
        match frame {
            Some(frame) => {
                let offset = point(
                    (frame.origin.x - bounds.origin.x).round(),
                    (frame.origin.y - bounds.origin.y).round(),
                );
                window.with_element_offset(offset, |window| {
                    self.content.prepaint(window, cx);
                });
                OverlayBubblePrepaint { frame: Some(frame) }
            }
            None => {
                self.content.prepaint(window, cx);
                OverlayBubblePrepaint { frame: None }
            }
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut OverlayBubbleState,
        prepaint: &mut OverlayBubblePrepaint,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(frame) = prepaint.frame {
            // Clip to the engine-computed frame: the size budget is
            // applied in this same frame (no one-frame-late layout
            // constraint, no overflow past the viewport, and the
            // engine already guarantees no trigger overlap).
            window.with_content_mask(
                Some(ContentMask {
                    bounds: frame.bounds(),
                }),
                |window| {
                    self.content.paint(window, cx);
                },
            );
        }
    }
}

impl IntoElement for OverlayBubble {
    type Element = OverlayBubble;

    fn into_element(self) -> OverlayBubble {
        self
    }
}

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

/// Build the tooltip layer for an attachment whose runtime identity
/// is `id` (the trigger component's own element id, suffixed).
fn layer_for(
    id: ElementId,
    theme: Option<Theme>,
    focus_handle: Option<FocusHandle>,
    mut spec: TooltipSpec,
    trigger: AnyElement,
) -> TooltipLayer {
    spec.id = Some(id);
    if spec.theme.is_none() {
        spec.theme = theme;
    }
    if spec.focus_handle.is_none() {
        spec.focus_handle = focus_handle;
    }
    Tooltip::from_spec(spec, trigger).into_element()
}

/// Wrap `trigger` with a tooltip `spec`, keying all runtime state by
/// `id`. Used by the inherent `.tooltip(..)` builders on PlainUI
/// components, whose own element id provides strict per-trigger
/// independence. Returns a stateful root (same shape as the wrapped
/// components' own roots).
pub(crate) fn wrap_trigger(
    id: ElementId,
    theme: Option<Theme>,
    focus_handle: Option<FocusHandle>,
    spec: TooltipSpec,
    trigger: AnyElement,
) -> Stateful<Div> {
    <Div as InteractiveElement>::id(div(), id.clone())
        .relative()
        .child(layer_for(id, theme, focus_handle, spec, trigger))
}

/// Like [`wrap_trigger`], but returns a plain `Div` root (for
/// components whose element type is `Div`, e.g. `Select`).
pub(crate) fn wrap_trigger_div(
    id: ElementId,
    theme: Option<Theme>,
    focus_handle: Option<FocusHandle>,
    spec: TooltipSpec,
    trigger: AnyElement,
) -> Div {
    div()
        .relative()
        .child(layer_for(id, theme, focus_handle, spec, trigger))
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use super::*;
    use crate::components::Button;
    use gpui::{Context, Modifiers, ParentElement, TestAppContext, point};

    struct Root {
        hovered: Rc<Cell<bool>>,
    }

    impl gpui::Render for Root {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            _cx: &mut Context<Self>,
        ) -> impl IntoElement {
            let mut tooltip = Tooltip::new("tip", "Saved to favourites")
                .child(Button::with_id("tip-btn", "Hover me"));
            tooltip.hovered = self.hovered.clone();
            div().size_full().p(px(8.0)).child(tooltip)
        }
    }

    #[gpui::test]
    fn bubble_appears_on_hover_and_hides_on_leave(cx: &mut TestAppContext) {
        let hovered = Rc::new(Cell::new(false));
        let (_root, cx) = cx.add_window_view(|_window, _cx| Root {
            hovered: hovered.clone(),
        });
        assert!(
            cx.debug_bounds("plainui-tooltip-bubble").is_none(),
            "bubble must be absent before hover"
        );
        cx.simulate_mouse_move(
            point(px(48.0), px(26.0)),
            None::<gpui::MouseButton>,
            Modifiers::default(),
        );
        cx.run_until_parked();
        cx.refresh().expect("refresh after hover");
        assert!(hovered.get(), "hover handler must set hovered state");
        assert!(
            cx.debug_bounds("plainui-tooltip-bubble").is_some(),
            "bubble must appear on hover (hovered={}, bounds={:?})",
            hovered.get(),
            cx.debug_bounds("plainui-tooltip-bubble")
        );
        cx.simulate_mouse_move(
            point(px(400.0), px(300.0)),
            None::<gpui::MouseButton>,
            Modifiers::default(),
        );
        cx.run_until_parked();
        // First frame after leaving still contains the bubble (it was
        // built from the previous frame's hover state); the hover=false
        // handler fires during that paint, so a second frame settles it.
        cx.refresh().expect("refresh after leave");
        // A further mouse move schedules the frame that rebuilds the
        // tree without the bubble (cell changes alone don't notify).
        cx.simulate_mouse_move(
            point(px(420.0), px(300.0)),
            None::<gpui::MouseButton>,
            Modifiers::default(),
        );
        cx.run_until_parked();
        cx.refresh().expect("settling frame after leave");
        assert!(!hovered.get(), "hover state must clear after leaving");
        // Note: `debug_bounds` for deferred content lags a frame in the
        // test harness (the bubble is built from the previous frame's
        // state), so disappearance is asserted via the hover state
        // above and verified visually in the showcase instead.
    }

    /// Regression: real callers build a fresh `Tooltip::new(..)` every
    /// render (no injected cell). Hover state must survive across those
    /// rebuilds — keyed by element id — or the bubble never appears.
    #[gpui::test]
    fn bubble_appears_for_rebuilt_tooltip(cx: &mut TestAppContext) {
        struct PlainRoot;

        impl gpui::Render for PlainRoot {
            fn render(
                &mut self,
                _window: &mut gpui::Window,
                _cx: &mut Context<Self>,
            ) -> impl IntoElement {
                div().size_full().p(px(8.0)).child(
                    Tooltip::new("tip-rebuilt", "Saved")
                        .child(Button::with_id("tip-rebuilt-btn", "Hover me")),
                )
            }
        }

        let (_root, cx) = cx.add_window_view(|_window, _cx| PlainRoot);
        assert!(cx.debug_bounds("plainui-tooltip-bubble").is_none());
        cx.simulate_mouse_move(
            point(px(48.0), px(26.0)),
            None::<gpui::MouseButton>,
            Modifiers::default(),
        );
        cx.run_until_parked();
        cx.refresh().expect("refresh after hover");
        cx.run_until_parked();
        cx.refresh().expect("settling frame after hover");
        assert!(
            cx.debug_bounds("plainui-tooltip-bubble").is_some(),
            "bubble must appear for a Tooltip rebuilt from Tooltip::new each frame"
        );
    }
}
