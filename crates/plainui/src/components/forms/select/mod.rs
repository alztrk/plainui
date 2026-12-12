//! Select: controlled dropdown over a typed option list.
//!
//! The open/closed state is controlled (`open` + `on_open_change`);
//! selection is controlled (`value` + `on_change`). The panel is a
//! GPUI deferred + anchored element below the trigger. Keyboard:
//! with a focus handle, ArrowUp/Down move the highlight, Enter
//! selects, Escape closes.

use gpui::{AnyElement, App, Window};
use std::rc::Rc;

/// Select change handler receiving the newly selected value.
pub type SelectHandler<V> = Rc<dyn Fn(V, &mut Window, &mut App) + 'static>;
/// Open-state handler receiving the new open value.
pub type OpenHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Highlight-change handler receiving the new highlight index.
pub type HighlightHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;
/// Custom trigger-content renderer: `(selected_label_or_placeholder,
/// open, disabled)`. Cx-less because `IntoElement::into_element` has
/// no `Window`/`App` (unlike `ListView`'s `uniform_list` callback).
/// Replaces the leading/label/trailing/chevron content *inside* the
/// trigger chrome (id, focus, keyboard and layer anchoring stay).
pub type SelectTriggerRenderer = Rc<dyn Fn(&str, bool, bool) -> AnyElement + 'static>;
/// Custom option-row content renderer: `(value, label, index,
/// selected, highlighted)`. Cx-less for the same reason; the panel
/// builder only receives a `LayerContext`. Replaces the row's
/// label+checkmark content; the row chrome, click handling and
/// accessibility `Option` node (name = label) stay.
pub type SelectOptionRenderer<V> = Rc<dyn Fn(&V, &str, usize, bool, bool) -> AnyElement + 'static>;

mod builder;
mod config;
mod render;
pub use builder::{Select, SelectGroup, SelectHandle};
pub use config::SelectConfig;
