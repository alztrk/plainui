//! Text input: a GPUI entity view with real editing, selection,
//! clipboard, IME, caret blink, undo/redo, and validation styling.
//!
//! Construct it as an entity in the owning view
//! (`cx.new(|cx| TextInputState::new(cx)…)`) and embed the entity as a
//! child element. Call [`bind_keys`] once from the application
//! (`cx.bind_keys(...)` at startup) to register the keyboard bindings
//! for the `"PlainUiTextInput"` key context.
//!
//! Navigation works on **grapheme cluster boundaries** via the
//! `unicode-segmentation` crate (full UAX #29: CRLF pairs, combining
//! marks, variation selectors, emoji modifiers/ZWJ sequences,
//! regional-indicator pairs, Hangul Jamo). Word navigation uses
//! whitespace/punctuation classes, and UTF-16 IME ranges are
//! handled correctly for ordinary text.
// GPUI's `actions!` macro generates undocumented action structs.
#![allow(missing_docs)]

use crate::semantic::SemanticColor;
use crate::style::{Style as PlainStyle, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};
use gpui::{
    AnyView, App, Bounds, ClipboardItem, Context, ElementId, ElementInputHandler, Entity,
    EntityInputHandler, FocusHandle, Focusable, GlobalElementId, Hsla, InspectorElementId,
    InteractiveElement, IntoElement, KeyBinding, LayoutId, MouseButton, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, PaintQuad, ParentElement, Pixels, Point, Render, ScrollHandle,
    ShapedLine, SharedString, StatefulInteractiveElement, Style, Styled, Task, TextRun,
    UTF16Selection, UnderlineStyle, Window, actions, div, point, px, relative, size,
};
use std::ops::Range;
use std::rc::Rc;
use std::time::Duration;

mod config;
mod focus_ime;
mod paint;
mod render;
mod state;
mod tests;
mod validation;
pub use config::TextInputConfig;
pub use state::{Input, TextInputState, Textarea};
pub(crate) use state::{next_word_boundary, prev_word_boundary};
pub(crate) use validation::{
    Backspace, Copy, Cut, Delete, End, Enter, Home, Left, LineDown, LineUp, Paste, Redo, Right,
    SelectAll, SelectLeft, SelectRight, SelectWordLeft, SelectWordRight, Undo, WordLeft, WordRight,
};
pub use validation::{PaintLine, ValidationState, ValueHandler, bind_keys, wrap_lines};
