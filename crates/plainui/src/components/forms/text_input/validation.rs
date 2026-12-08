//! validation (split from `text_input.rs`; see the parent module docs).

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

use super::config::*;
use super::focus_ime::*;
use super::paint::*;
use super::render::*;
use super::state::*;
use super::tests::*;
use super::*;

/// Validation state affecting the input border colour.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ValidationState {
    /// Neutral styling.
    #[default]
    None,
    /// Invalid value (destructive border).
    Invalid,
    /// Valid value (success border).
    Valid,
}

actions!(
    plainui_text_input,
    [
        Backspace,
        Delete,
        Left,
        Right,
        WordLeft,
        WordRight,
        SelectLeft,
        SelectRight,
        SelectWordLeft,
        SelectWordRight,
        SelectAll,
        Home,
        End,
        LineUp,
        LineDown,
        Enter,
        Undo,
        Redo,
        Paste,
        Cut,
        Copy,
    ]
);

/// Register keyboard bindings for [`TextInputState`] (call once at app
/// startup from an `App` context). Both the text-input and the
/// selectable-text key contexts are bound.
pub fn bind_keys(cx: &mut App) {
    const CONTEXT: Option<&str> = Some("PlainUiTextInput");
    const SELECTABLE_CONTEXT: Option<&str> = Some("PlainUiSelectableText");
    macro_rules! bind {
        ($keystrokes:expr, $action:expr) => {
            cx.bind_keys([
                KeyBinding::new($keystrokes, $action, CONTEXT),
                KeyBinding::new($keystrokes, $action, SELECTABLE_CONTEXT),
            ]);
        };
    }
    bind!("backspace", Backspace);
    bind!("delete", Delete);
    bind!("left", Left);
    bind!("right", Right);
    bind!("ctrl-left", WordLeft);
    bind!("alt-left", WordLeft);
    bind!("ctrl-right", WordRight);
    bind!("alt-right", WordRight);
    bind!("shift-left", SelectLeft);
    bind!("shift-right", SelectRight);
    bind!("ctrl-shift-left", SelectWordLeft);
    bind!("alt-shift-left", SelectWordLeft);
    bind!("ctrl-shift-right", SelectWordRight);
    bind!("alt-shift-right", SelectWordRight);
    bind!("cmd-a", SelectAll);
    bind!("ctrl-a", SelectAll);
    bind!("home", Home);
    bind!("end", End);
    bind!("up", LineUp);
    bind!("down", LineDown);
    bind!("enter", Enter);
    bind!("cmd-z", Undo);
    bind!("ctrl-z", Undo);
    bind!("cmd-shift-z", Redo);
    bind!("ctrl-shift-z", Redo);
    bind!("ctrl-y", Redo);
    bind!("cmd-c", Copy);
    bind!("ctrl-c", Copy);
    bind!("cmd-x", Cut);
    bind!("ctrl-x", Cut);
    bind!("cmd-v", Paste);
    bind!("ctrl-v", Paste);
}

/// One shaped line together with its content byte-range and bounds.
/// Public so custom editable compositions can reuse the same
/// wrapping/shaping path as `TextInputState`.
#[derive(Clone)]
pub struct PaintLine {
    /// Byte range of this line in the shaped text.
    pub range: Range<usize>,
    /// The shaped line.
    pub line: ShapedLine,
    /// Painted bounds (updated per frame).
    pub bounds: Bounds<Pixels>,
}

/// Wrap `text` into shaped lines of at most `max_width` (word-aware),
/// or one line when `multiline` is false. `runs_for` builds the text
/// runs for a byte range of the display text. Public for custom
/// editable compositions.
pub fn wrap_lines<F>(
    window: &mut Window,
    text: &str,
    max_width: Pixels,
    multiline: bool,
    font_size: Pixels,
    mut runs_for: F,
) -> Vec<(Range<usize>, ShapedLine)>
where
    F: FnMut(&str, Range<usize>) -> Vec<TextRun>,
{
    if !multiline {
        let runs = runs_for(text, 0..text.len());
        let line = window.text_system().shape_line(
            SharedString::from(text.to_string()),
            font_size,
            &runs,
            None,
        );
        return vec![(0..text.len(), line)];
    }
    let mut out = Vec::new();
    let mut start = 0_usize;
    let bytes = text.as_bytes();
    loop {
        let logical_end = (start..text.len())
            .find(|&i| bytes[i] == b'\n')
            .unwrap_or(text.len());
        let mut seg_start = start;
        loop {
            let rest = &text[seg_start..logical_end];
            let runs = runs_for(text, seg_start..logical_end);
            let line = window.text_system().shape_line(
                SharedString::from(rest.to_string()),
                font_size,
                &runs,
                None,
            );
            if line.width <= max_width || rest.is_empty() {
                out.push((seg_start..logical_end, line));
                break;
            }
            let fit = line.closest_index_for_x(max_width);
            let mut break_at = seg_start + fit.min(rest.len());
            // Prefer a word boundary at or before the fit point.
            if let Some(space) = text[seg_start..break_at].rfind(char::is_whitespace)
                && space > 0
            {
                break_at = seg_start + space;
            }
            if break_at <= seg_start {
                break_at = seg_start + rest.chars().next().map_or(0, char::len_utf8);
            }
            let runs = runs_for(text, seg_start..break_at);
            let piece = window.text_system().shape_line(
                SharedString::from(text[seg_start..break_at].to_string()),
                font_size,
                &runs,
                None,
            );
            out.push((seg_start..break_at, piece));
            seg_start = break_at;
            // Skip the separating whitespace at the wrap point.
            while seg_start < logical_end && bytes[seg_start] == b' ' {
                seg_start += 1;
            }
            if seg_start >= logical_end {
                break;
            }
        }
        if logical_end >= text.len() {
            break;
        }
        start = logical_end + 1;
    }
    if out.is_empty() {
        let runs = runs_for(text, 0..text.len());
        let line = window.text_system().shape_line(
            SharedString::from(text.to_string()),
            font_size,
            &runs,
            None,
        );
        out.push((0..text.len(), line));
    }
    out
}

/// Value callback receiving the new text after an edit (or on submit).
pub type ValueHandler = Rc<dyn Fn(&str, &mut Window, &mut App)>;
