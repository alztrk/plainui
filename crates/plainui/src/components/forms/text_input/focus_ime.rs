//! focus_ime (split from `text_input.rs`; see the parent module docs).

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
use super::paint::*;
use super::render::*;
use super::state::*;
use super::tests::*;
use super::validation::*;
use super::*;

impl Focusable for TextInputState {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl EntityInputHandler for TextInputState {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.range_from_utf16(&range_utf16);
        actual_range.replace(self.range_to_utf16(&range));
        Some(self.engine.content[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(&self.engine.selected_range),
            reversed: self.engine.selection_reversed,
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        self.engine
            .marked_range
            .as_ref()
            .map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.engine.set_marked_range(None);
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range| self.range_from_utf16(range))
            .or_else(|| self.engine.marked_range.clone())
            .unwrap_or_else(|| self.engine.selected_range.clone());
        self.replace_range(range, new_text, window, cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range| self.range_from_utf16(range))
            .or_else(|| self.engine.marked_range.clone())
            .unwrap_or_else(|| self.engine.selected_range.clone());
        let start = range.start;
        self.replace_range(range, new_text, window, cx);
        if self.readonly || self.disabled {
            return;
        }
        self.engine.set_marked_range(if new_text.is_empty() {
            None
        } else {
            Some(start..start + new_text.len())
        });
        if let Some(selected) = new_selected_range_utf16 {
            let name_start = start + self.offset_from_utf16(selected.start);
            let name_end = start + self.offset_from_utf16(selected.end);
            self.engine.selected_range = name_start..name_end.max(name_start);
        }
        cx.notify();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _bounds: Bounds<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let range = self.range_from_utf16(&range_utf16);
        let line = self
            .last_lines
            .iter()
            .find(|line| range.start >= line.range.start && range.start <= line.range.end)?;
        let map = self.index_map();
        let line_rendered_start = map.source_to_rendered(line.range.start);
        let local_start = map
            .source_to_rendered(range.start)
            .saturating_sub(line_rendered_start);
        let local_end = map
            .source_to_rendered(range.end.min(line.range.end))
            .saturating_sub(line_rendered_start)
            .max(local_start);
        let local = Bounds::from_corners(
            point(
                line.bounds.left() + line.line.x_for_index(local_start),
                line.bounds.top(),
            ),
            point(
                line.bounds.left() + line.line.x_for_index(local_end),
                line.bounds.bottom(),
            ),
        );
        // IME plumbing reports this range in window (client) space:
        // forward-map through the captured paint transform so the
        // composition/candidate window anchors at the transformed
        // caret even under scale/rotate/skew ancestors.
        Some(match self.paint_transform {
            Some(forward) if !forward.is_identity() => {
                crate::effects::transformed_bounds(local, forward)
            }
            _ => local,
        })
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        // GPUI hands us window-space points here; localize through
        // the paint transform like the component's own mouse path.
        let point = self.localize_point(point);
        let line = self
            .last_lines
            .iter()
            .find(|line| point.y >= line.bounds.top() && point.y <= line.bounds.bottom())?;
        let local = line.line.index_for_x(point.x - line.bounds.left())?;
        // `local` is a rendered (display) byte index within
        // the line; map rendered -> source -> UTF-16 through
        // the shared index map (password bullets included).
        let map = self.index_map();
        let source = map.rendered_to_source(map.source_to_rendered(line.range.start) + local);
        Some(map.source_to_utf16(source))
    }
}
