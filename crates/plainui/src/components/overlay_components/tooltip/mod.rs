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
//!
//! # Accessibility
//!
//! The bubble content is wrapped in exactly one accessibility node
//! with role `SemanticRole::Tooltip` (UIA ToolTip control type
//! 50022) via the shared `wrap_accessible` helper, so screen
//! readers can announce it while the bubble is shown; when the
//! bubble is not laid out/painted no node is registered.
//!
//! - **Text tooltips** (plain text, [`TooltipConfig`], static
//!   configs): the node's name is the tooltip text (empty text
//!   yields an unnamed node rather than an empty name).
//! - **Element content** ([`Tooltip::content`]): if the content
//!   root is already accessibility-wrapped (detected via
//!   `AnyElement::downcast_mut` at the root only), its existing
//!   node — with its own role/name — is kept and no second node is
//!   added. Otherwise the bubble gets a role-only Tooltip node
//!   with no name (`hidden = false`). There is no plain-text
//!   extraction for arbitrary element/rich content (no such helper
//!   exists in the text engine, and `AnyElement` is opaque), so a
//!   name cannot be derived for this case; wrap the content
//!   yourself (e.g. with `wrap_accessible` or a self-describing
//!   element such as `RichText`) to provide one. An accessible
//!   node nested inside a plain container is not root-detectable
//!   and remains a child of the Tooltip node.
//!
//! No trigger `described_by` association is set: accessibility
//! nodes have no self-id field to reference (nodes are keyed by
//! their GPUI element path), the tooltip's own `ElementId` is a
//! layer-internal state key rather than an accessibility identity,
//! and the trigger's info is built outside this module. Inventing
//! a cross-layer id scheme for this was explicitly out of scope.

use crate::overlay::OverlayPlacement;
use crate::styling::TokenStyleExt;
use gpui::{Element, ElementId, InteractiveElement, IntoElement, ParentElement, Styled};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

/// Backward-compatible alias: placements are the shared overlay placements.
pub type TooltipPlacement = OverlayPlacement;

use layer::TooltipShared;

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

mod bubble;
mod component;
mod element;
mod layer;
mod spec;
mod state;
mod tests;
mod wrap;
pub use component::Tooltip;
pub use layer::{TooltipLayer, TooltipLayerState};
pub use spec::{IntoTooltipSpec, TooltipConfig, TooltipExt, TooltipSpec, WithTooltip};
pub(crate) use state::sweep_tooltips;
pub(crate) use wrap::{wrap_trigger, wrap_trigger_div};
