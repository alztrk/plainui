//! Scrollbar: a customisable track/thumb bound to a GPUI
//! [`ScrollHandle`], plus [`ScrollArea`], which pairs a scrollable
//! viewport with one or two scrollbars.
//!
//! ```rust
//! use plainui::components::ScrollArea;
//! use plainui::gpui::{div, prelude::*, px};
//!
//! let area = ScrollArea::new("demo-scroll")
//!     .max_height(plainui::gpui::px(240.0))
//!     .child(div().h(px(600.0)).child("Tall content"));
//! ```
//!
//! Keyboard scrolling is opt-in: `ScrollArea::focus_handle(..)`
//! (explicit handle) or `.tab_focus(true)` (GPUI-derived internal
//! handle) makes the viewport a tab stop (arrows/Page/Home/End
//! per orientation). A standalone [`Scrollbar`] likewise accepts
//! `.focus_handle(..)` / `.tab_focus(true)` and always registers
//! a `Scrollbar`-role accessibility node with `ScrollTo` /
//! `SetValue` / `Increment` / `Decrement` semantic actions.

mod area;
mod area_render;
mod core;
mod driver;
pub use area::{
    OverscrollBehavior, ScrollArea, ScrollMargin, ScrollPadding, ScrollbarStyle,
    scroll_item_into_view,
};
pub use core::{
    AUTO_HIDE_QUIET, ScrollBehaviorConfig, ScrollOrientation, ScrollSnapAlign, ScrollSnapConfig,
    ScrollSnapStrictness, Scrollbar, ScrollbarConfig, ScrollbarVisibility,
};
pub(crate) use driver::lookup_scroll_for_path;
