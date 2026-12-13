//! Advanced overlay components on the shared anchored layer:
//! Popover, Dialog, AlertDialog, Drawer/Sheet, and HoverCard.
//! All of them reuse the one layer machinery in
//! [`super::overlay_layer`] (stack, dismissal, focus trap,
//! deferred painting) — no per-component overlay engines.

mod alert_dialog;
mod dialog;
mod drawer;
mod glass_flyout;
mod helpers;
mod hover_card;
mod popover;
mod sheet;
pub use alert_dialog::{AlertDialog, AlertDialogHandle};
pub use dialog::{Dialog, DialogConfig, DialogHandle};
pub use drawer::{Drawer, DrawerConfig, DrawerHandle};
pub use glass_flyout::{
    FlyoutCollision, FlyoutMaterial, FlyoutPhase, GlassFlyout, GlassFlyoutConfig, GlassFlyoutHandle,
};
pub use helpers::{OverlayOpenHandle, PopoverConfig};
pub use hover_card::{HoverCard, HoverCardConfig, HoverCardHandle};
pub use popover::{Popover, PopoverHandle};
pub use sheet::{
    DEFAULT_SHEET_SNAP_POINTS, Sheet, SheetConfig, SheetHandle, SheetOpenChangeHandler,
};
