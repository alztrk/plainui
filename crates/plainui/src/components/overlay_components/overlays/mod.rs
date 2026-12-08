//! Advanced overlay components on the shared anchored layer:
//! Popover, Dialog, AlertDialog, Drawer/Sheet, and HoverCard.
//! All of them reuse the one layer machinery in
//! [`super::overlay_layer`] (stack, dismissal, focus trap,
//! deferred painting) — no per-component overlay engines.

use super::overlay_layer::{
    AnchoredLayer, BackdropSpec, DragSpec, EdgeSide, LayerContext, OpenChangeHandler,
    OverlayContentBuilder, TriggerMode,
};
use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::effects::EffectConfig;
use crate::motion::{AnimationConfig, AnimationTrigger};
use crate::overlay::{DismissConfig, DismissReason, OverlayConfig, OverlayKind, OverlayPlacement};
use crate::semantic::SemanticColor;
use crate::slots::Slot;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, IntoElement, ParentElement, Styled, Window, div,
    px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

mod alert_dialog;
mod dialog;
mod drawer;
mod helpers;
mod hover_card;
mod popover;
pub use alert_dialog::AlertDialog;
pub use dialog::{Dialog, DialogConfig};
pub use drawer::{Drawer, DrawerConfig, Sheet, SheetConfig};
pub use helpers::PopoverConfig;
pub use hover_card::{HoverCard, HoverCardConfig};
pub use popover::Popover;
