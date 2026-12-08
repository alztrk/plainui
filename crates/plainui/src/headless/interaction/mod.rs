//! Unified interaction handlers: one reusable config for pointer,
//! keyboard, and focus callbacks, applied to any element through
//! [`InteractionExt::interaction`].
//!
//! Only handlers explicitly set are registered (unset slots cost
//! nothing), and handlers compose: the wrapper div sits around the
//! element, GPUI's capture/bubble dispatch still applies, and
//! `cx.stop_propagation()` from any handler behaves exactly as in
//! raw GPUI. Component-native builders (`.on_click(..)` on Button,
//! etc.) remain the preferred path where a component owns the
//! event semantically; this config is for cross-cutting wrappers
//! (overlay triggers, custom composites).

use gpui::{
    App, ClickEvent, Div, InteractiveElement, IntoElement, KeyDownEvent, KeyUpEvent,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, StatefulInteractiveElement,
    Window, div,
};
use std::rc::Rc;

mod behaviors;
mod editable;
mod handlers;
mod preset;
mod states;
pub use behaviors::{
    ExpandableBehavior, OverlayTriggerBehavior, PressableBehavior, RangeBehavior,
    SelectionBehavior, ToggleBehavior, ToggleBehaviorConfig,
};
pub use editable::{EditableConfig, tri_state_from_name};
pub use handlers::{
    ClickHandler, DoubleClickHandler, InteractionHandlers, KeyDownHandler, KeyUpHandler,
    MouseDownHandler, MouseMoveHandler, MouseUpHandler, SimpleHandler,
};
pub use preset::{BehaviorPreset, InteractionExt};
pub(crate) use preset::{apply_interaction, apply_interaction_stateful};
pub use states::{PressableState, SelectableState, ToggleableState, TriState};
