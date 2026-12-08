//! Responsive engine and container queries.
//!
//! Two complementary mechanisms, both evaluated in GPUI's layout
//! phase (`request_layout`, where the real window size, scale
//! factor, and measured container sizes are available):
//!
//! - **Viewport rules** ([`ResponsiveCondition`]) match against the
//!   window's logical size/scale at layout time — no polling, no
//!   timers, no per-frame allocation beyond the matched styles.
//! - **Container rules** ([`ContainerCondition`]) match against the
//!   nearest ancestor container (by name) measured in the previous
//!   frame. Using last-frame measurements keeps evaluation
//!   loop-free: a query result can never change the measurement it
//!   was computed from within the same frame, and sizes are
//!   published bucketed to 4px steps so sub-pixel oscillation
//!   cannot flap styles back and forth.
//!
//! The universal entry point is [`Responsive`], a wrapper element
//! usable around any component:
//!
//! ```text
//! Responsive::new(card)
//!     .viewport(ResponsiveCondition::new().min_width(768.0), Style::new().p(24.0))
//!     .container("content", ContainerCondition::new().max_width(600.0), Style::new().p(8.0))
//! ```
//!
//! (Shown as text, not a doctest.) Flex and Container integrate the
//! same machinery for layout-level changes (direction, gaps).

use crate::style::Style;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, Bounds, Element, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Refineable, Size,
    StatefulInteractiveElement, Style as GpuiStyle, Window,
};
use std::cell::RefCell;
use std::collections::HashMap;

mod conditions;
mod observed;
mod registry;
mod scope_peer;
mod wrapper;
pub use conditions::{ContainerCondition, ResponsiveCondition, ResponsiveOrientation};
pub(crate) use observed::sweep_observers;
pub use observed::{
    Observed, ObservedEntry, ObservedHandler, ObservedVisibility, ResizeObserver,
    VisibilityObserver,
};
pub(crate) use registry::{
    ResponsiveRule, lookup_container_size, lookup_exact_container_size, sweep_containers,
};
pub(crate) use scope_peer::sweep_peers;
pub use scope_peer::{
    PeerSnapshot, PeerState, ScopeCondition, ScopeSnapshot, StyleScope, clear_peer_state,
    peer_state, publish_peer_state, query_container_div, update_peer_state,
};
pub use wrapper::{ContainerMeasure, Responsive, ResponsiveView, ResponsiveViewState};
