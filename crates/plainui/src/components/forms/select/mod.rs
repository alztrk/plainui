//! Select: controlled dropdown over a typed option list.
//!
//! The open/closed state is controlled (`open` + `on_open_change`);
//! selection is controlled (`value` + `on_change`). The panel is a
//! GPUI deferred + anchored element below the trigger. Keyboard:
//! with a focus handle, ArrowUp/Down move the highlight, Enter
//! selects, Escape closes.

use gpui::{App, Window};
use std::rc::Rc;

/// Select change handler receiving the newly selected value.
pub type SelectHandler<V> = Rc<dyn Fn(V, &mut Window, &mut App) + 'static>;
/// Open-state handler receiving the new open value.
pub type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Highlight-change handler receiving the new highlight index.
pub type HighlightHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

mod builder;
mod config;
mod render;
pub use builder::{Select, SelectHandle};
pub use config::SelectConfig;
