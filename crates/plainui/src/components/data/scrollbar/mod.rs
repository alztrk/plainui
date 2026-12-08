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

use crate::lifecycle::path_key;
use crate::semantic::SemanticColor;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, Bounds, Div, Element as GpuiElement, ElementId, GlobalElementId,
    Hsla, InspectorElementId, InteractiveElement, IntoElement, LayoutId, MouseButton,
    MouseDownEvent, ParentElement, Pixels, Point, Render, ScrollHandle, Size, Stateful,
    StatefulInteractiveElement, Style, Styled, Window, div, point, px, relative, size,
};
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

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
pub(crate) use driver::{ScrollPublish, lookup_scroll_for_path};
