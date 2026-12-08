//! Advanced overlay components on the shared anchored layer:
//! Popover, Dialog, AlertDialog, Drawer/Sheet, and HoverCard.
//! All of them reuse the one layer machinery in
//! [`super::overlay_layer`] (stack, dismissal, focus trap,
//! deferred painting) — no per-component overlay engines.

use crate::styling::TokenStyleExt;
use gpui::{IntoElement, ParentElement, Styled};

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
