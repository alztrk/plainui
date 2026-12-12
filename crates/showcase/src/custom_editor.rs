//! Showcase-local composed text-editor proof (public API only):
//! an entity editor element used by the Compositions page.

use plainui::gpui::{
    App, Bounds, Context, Entity, FocusHandle, InteractiveElement, ParentElement, Render, Styled,
    Window, div, prelude::*, px,
};
use plainui::prelude::*;
use plainui::semantic::SemanticColor;
use plainui::styling::TokenStyleExt;
use plainui::theme::Theme;
use plainui::tokens::{IconSize, LineHeight, Radius, TextSize};

/// The showcase (and any host app using the global theme) publishes
/// its current theme via [`set_global_theme`](plainui::theme::set_global_theme);
/// the editor resolves that ambient theme so it follows the active
/// light/dark preset and density instead of a frozen light preset.
fn current_theme() -> Theme {
    plainui::theme::global_theme().unwrap_or_default()
}

/// Small showcase-local view used as a text-input slot (slots are
/// entity views; see `TextInputState::leading`).
pub struct IconGlyphView {
    pub(crate) icon: plainui::icons::IconKind,
}

/// Custom editable composition proof (Compositions page):
/// a showcase-local editor entity built **only** on public
/// PlainUI API — `TextEditingEngine` owns buffer/caret/
/// selection/undo, `TextIndexMap` helpers serve IME UTF-16
/// conversion, and `wrap_lines` shapes the display. No
/// `TextInputState` is embedded; presentation (border,
/// padding, caret) is entirely custom.
pub struct CustomEditor {
    engine: TextEditingEngine,
    focus: FocusHandle,
    lines: Vec<plainui::components::text_input::PaintLine>,
    config: EditableConfig,
}

impl CustomEditor {
    pub(crate) fn new(cx: &mut Context<Self>) -> CustomEditor {
        CustomEditor {
            engine: TextEditingEngine::with_content("Type here (custom editor)"),
            focus: cx.focus_handle(),
            lines: Vec::new(),
            config: EditableConfig::new(),
        }
    }

    fn editable(&self) -> bool {
        !self.config.read_only && !self.config.disabled
    }

    fn replace(&mut self, range: std::ops::Range<usize>, text: &str, cx: &mut Context<Self>) {
        if !self.editable() {
            return;
        }
        self.engine.replace_range(range, text, true);
        cx.notify();
    }

    fn act_backspace(
        &mut self,
        _a: &plainui::components::text_input::Backspace,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cursor = self.engine.cursor_offset();
        let range = if self.engine.selected_range().is_empty() {
            self.engine.previous_boundary(cursor)..cursor
        } else {
            self.engine.selected_range()
        };
        self.replace(range, "", cx);
    }

    fn act_delete(
        &mut self,
        _a: &plainui::components::text_input::Delete,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let cursor = self.engine.cursor_offset();
        let range = if self.engine.selected_range().is_empty() {
            cursor..self.engine.next_boundary(cursor)
        } else {
            self.engine.selected_range()
        };
        self.replace(range, "", cx);
    }

    fn act_left(
        &mut self,
        _a: &plainui::components::text_input::Left,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = if self.engine.selected_range().is_empty() {
            self.engine.previous_boundary(self.engine.cursor_offset())
        } else {
            self.engine.selected_range().start
        };
        self.engine.move_to(target);
        cx.notify();
    }

    fn act_right(
        &mut self,
        _a: &plainui::components::text_input::Right,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let target = if self.engine.selected_range().is_empty() {
            self.engine.next_boundary(self.engine.cursor_offset())
        } else {
            self.engine.selected_range().end
        };
        self.engine.move_to(target);
        cx.notify();
    }

    fn act_home(
        &mut self,
        _a: &plainui::components::text_input::Home,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.engine.move_to(0);
        cx.notify();
    }

    fn act_end(
        &mut self,
        _a: &plainui::components::text_input::End,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.engine.move_to(self.engine.content().len());
        cx.notify();
    }

    fn act_select_all(
        &mut self,
        _a: &plainui::components::text_input::SelectAll,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.engine.select_all();
        cx.notify();
    }

    fn act_undo(
        &mut self,
        _a: &plainui::components::text_input::Undo,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editable() {
            self.engine.undo();
            cx.notify();
        }
    }

    fn act_redo(
        &mut self,
        _a: &plainui::components::text_input::Redo,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.editable() {
            self.engine.redo();
            cx.notify();
        }
    }

    fn act_copy(
        &mut self,
        _a: &plainui::components::text_input::Copy,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.engine.selected_range().is_empty() {
            cx.write_to_clipboard(plainui::gpui::ClipboardItem::new_string(
                self.engine.selected_text().to_string(),
            ));
        }
    }

    fn act_cut(
        &mut self,
        _a: &plainui::components::text_input::Cut,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.act_copy(&plainui::components::text_input::Copy, w, cx);
        let range = self.engine.selected_range();
        self.replace(range, "", cx);
    }

    fn act_paste(
        &mut self,
        _a: &plainui::components::text_input::Paste,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            let range = self.engine.selected_range();
            self.replace(range, &text, cx);
        }
    }

    fn act_enter(
        &mut self,
        _a: &plainui::components::text_input::Enter,
        _w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.engine.selected_range();
        self.replace(range, "\n", cx);
    }

    fn index_for_point(&self, position: plainui::gpui::Point<plainui::gpui::Pixels>) -> usize {
        for line in &self.lines {
            if position.y <= line.bounds.bottom() {
                let local = line
                    .line
                    .closest_index_for_x(position.x - line.bounds.left());
                return (line.range.start + local).min(self.engine.content().len());
            }
        }
        self.engine.content().len()
    }

    fn on_mouse_down(
        &mut self,
        event: &plainui::gpui::MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus.focus(window, cx);
        let index = self.index_for_point(event.position);
        if event.modifiers.shift {
            self.engine.select_to(index, true);
        } else {
            self.engine.move_to(index);
        }
        cx.notify();
    }
}

impl plainui::gpui::Focusable for CustomEditor {
    fn focus_handle(&self, _cx: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl plainui::gpui::EntityInputHandler for CustomEditor {
    fn text_for_range(
        &mut self,
        range_utf16: std::ops::Range<usize>,
        actual_range: &mut Option<std::ops::Range<usize>>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<String> {
        let range = plainui::text_mapping::range_from_utf16(self.engine.content(), &range_utf16);
        actual_range.replace(plainui::text_mapping::range_to_utf16(
            self.engine.content(),
            &range,
        ));
        Some(self.engine.content()[range].to_string())
    }

    fn selected_text_range(
        &mut self,
        _ignore_disabled_input: bool,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<plainui::gpui::UTF16Selection> {
        Some(plainui::gpui::UTF16Selection {
            range: plainui::text_mapping::range_to_utf16(
                self.engine.content(),
                &self.engine.selected_range(),
            ),
            reversed: self.engine.selection_reversed(),
        })
    }

    fn marked_text_range(
        &self,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<std::ops::Range<usize>> {
        self.engine
            .marked_range()
            .map(|range| plainui::text_mapping::range_to_utf16(self.engine.content(), &range))
    }

    fn unmark_text(&mut self, _window: &mut Window, _cx: &mut Context<Self>) {
        self.engine.set_marked_range(None);
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<std::ops::Range<usize>>,
        new_text: &str,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range| plainui::text_mapping::range_from_utf16(self.engine.content(), range))
            .or_else(|| self.engine.marked_range())
            .unwrap_or_else(|| self.engine.selected_range());
        let start = range.start;
        self.replace(range, new_text, cx);
        self.engine.set_marked_range(if new_text.is_empty() {
            None
        } else {
            Some(start..start + new_text.len())
        });
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<std::ops::Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<std::ops::Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range_utf16
            .as_ref()
            .map(|range| plainui::text_mapping::range_from_utf16(self.engine.content(), range))
            .or_else(|| self.engine.marked_range())
            .unwrap_or_else(|| self.engine.selected_range());
        let start = range.start;
        self.replace(range, new_text, cx);
        self.engine.set_marked_range(if new_text.is_empty() {
            None
        } else {
            Some(start..start + new_text.len())
        });
        if let Some(selected) = new_selected_range_utf16 {
            let s = start
                + plainui::text_mapping::byte_offset_for_utf16(
                    self.engine.content(),
                    selected.start,
                );
            let e = start
                + plainui::text_mapping::byte_offset_for_utf16(self.engine.content(), selected.end);
            self.engine.set_selection(s..e.max(s), false);
        }
        let _ = window;
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: std::ops::Range<usize>,
        _bounds: plainui::gpui::Bounds<plainui::gpui::Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<plainui::gpui::Bounds<plainui::gpui::Pixels>> {
        let range = plainui::text_mapping::range_from_utf16(self.engine.content(), &range_utf16);
        let line = self
            .lines
            .iter()
            .find(|line| range.start >= line.range.start && range.start <= line.range.end)?;
        let x0 = line.bounds.left() + line.line.x_for_index(range.start - line.range.start);
        let x1 = line.bounds.left()
            + line
                .line
                .x_for_index(range.end.min(line.range.end) - line.range.start);
        Some(Bounds::from_corners(
            plainui::gpui::point(x0, line.bounds.top()),
            plainui::gpui::point(x1, line.bounds.bottom()),
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: plainui::gpui::Point<plainui::gpui::Pixels>,
        _window: &mut Window,
        _cx: &mut Context<Self>,
    ) -> Option<usize> {
        let line = self
            .lines
            .iter()
            .find(|line| point.y >= line.bounds.top() && point.y <= line.bounds.bottom())?;
        let local = line.line.index_for_x(point.x - line.bounds.left())?;
        Some(plainui::text_mapping::utf16_offset_for_byte(
            self.engine.content(),
            line.range.start + local,
        ))
    }
}

/// Painting element for `CustomEditor`: shapes lines through
/// the public `wrap_lines`, draws selection + caret quads.
struct CustomEditorElement {
    editor: Entity<CustomEditor>,
}

impl plainui::gpui::Element for CustomEditorElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<plainui::gpui::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&plainui::gpui::GlobalElementId>,
        _inspector_id: Option<&plainui::gpui::InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (plainui::gpui::LayoutId, ()) {
        let mut style = plainui::gpui::Style::default();
        style.size.width = plainui::gpui::relative(1.0).into();
        style.size.height = current_theme().tokens.spacing(14.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&plainui::gpui::GlobalElementId>,
        _inspector_id: Option<&plainui::gpui::InspectorElementId>,
        bounds: plainui::gpui::Bounds<plainui::gpui::Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let editor = self.editor.clone();
        let content = editor.read(cx).engine.content().to_string();
        let font = window.text_style().font();
        let theme = current_theme();
        let color = theme.colors.get(SemanticColor::Foreground);
        let tokens = &theme.tokens;
        let font_size = tokens.font_size(TextSize::Base);
        let line_h = tokens.line_height(LineHeight::Normal, TextSize::Base);
        let shaped = plainui::components::text_input::wrap_lines(
            window,
            &content,
            bounds.size.width,
            true,
            font_size,
            |_text, range| {
                vec![plainui::gpui::TextRun {
                    len: range.end - range.start,
                    font: font.clone(),
                    color,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                    letter_spacing: px(0.0),
                    word_spacing: px(0.0),
                    overline: None,
                    text_shadow: None,
                }]
            },
        );
        let mut lines = Vec::with_capacity(shaped.len());
        for (index, (range, line)) in shaped.into_iter().enumerate() {
            #[allow(clippy::cast_precision_loss)] // line indexes below 2^24 are exact in f32
            let top = bounds.top() + line_h * index as f32;
            lines.push(plainui::components::text_input::PaintLine {
                range,
                line,
                bounds: Bounds::new(
                    plainui::gpui::point(bounds.left(), top),
                    plainui::gpui::size(bounds.size.width, line_h),
                ),
                // LTR code editor: no start-alignment shift.
                align_offset: 0.0,
            });
        }
        editor.update(cx, |state, _cx| {
            state.lines = lines;
        });
    }

    fn paint(
        &mut self,
        _id: Option<&plainui::gpui::GlobalElementId>,
        _inspector_id: Option<&plainui::gpui::InspectorElementId>,
        _bounds: plainui::gpui::Bounds<plainui::gpui::Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let theme = current_theme();
        let selection_color = theme.colors.get(SemanticColor::Selection);
        let caret_color = theme.colors.get(SemanticColor::Foreground);
        let line_h = theme.tokens.line_height(LineHeight::Normal, TextSize::Base);
        let (lines, selection, caret) = {
            let editor = self.editor.read(cx);
            (
                editor.lines.clone(),
                editor.engine.selected_range(),
                editor.engine.cursor_offset(),
            )
        };
        for line in &lines {
            if !selection.is_empty() {
                let start = selection.start.max(line.range.start);
                let end = selection.end.min(line.range.end);
                if start < end {
                    window.paint_quad(plainui::gpui::fill(
                        Bounds::from_corners(
                            plainui::gpui::point(
                                line.bounds.left()
                                    + line.line.x_for_index(start - line.range.start),
                                line.bounds.top(),
                            ),
                            plainui::gpui::point(
                                line.bounds.left() + line.line.x_for_index(end - line.range.start),
                                line.bounds.bottom(),
                            ),
                        ),
                        selection_color,
                    ));
                }
            }
            let _ = line.line.paint(
                line.bounds.origin,
                line_h,
                plainui::gpui::TextAlign::Left,
                None,
                window,
                cx,
            );
            if caret >= line.range.start && caret <= line.range.end {
                let x = line.bounds.left() + line.line.x_for_index(caret - line.range.start);
                window.paint_quad(plainui::gpui::fill(
                    Bounds::new(
                        plainui::gpui::point(x, line.bounds.top()),
                        plainui::gpui::size(px(2.0), line.bounds.size.height),
                    ),
                    caret_color,
                ));
            }
        }
    }
}

impl Render for CustomEditor {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = current_theme();
        let editor = cx.entity();
        let element = div()
            .id("custom-editor")
            .key_context("ShowcaseCustomEditor")
            .track_focus(&self.focus)
            .tab_stop(true)
            .flex()
            .w_full()
            .max_w(px(420.0))
            .p(theme.tokens.spacing(2.0))
            .rounded_token(&theme.tokens, Radius::Lg)
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .bg(theme.colors.get(SemanticColor::Surface))
            .on_action(cx.listener(Self::act_backspace))
            .on_action(cx.listener(Self::act_delete))
            .on_action(cx.listener(Self::act_left))
            .on_action(cx.listener(Self::act_right))
            .on_action(cx.listener(Self::act_home))
            .on_action(cx.listener(Self::act_end))
            .on_action(cx.listener(Self::act_select_all))
            .on_action(cx.listener(Self::act_undo))
            .on_action(cx.listener(Self::act_redo))
            .on_action(cx.listener(Self::act_copy))
            .on_action(cx.listener(Self::act_cut))
            .on_action(cx.listener(Self::act_paste))
            .on_action(cx.listener(Self::act_enter))
            .on_mouse_down(
                plainui::gpui::MouseButton::Left,
                cx.listener(Self::on_mouse_down),
            )
            .child(CustomEditorElement {
                editor: editor.clone(),
            });
        let mut info = plainui::accessibility::AccessibilityInfo::for_role(
            plainui::accessibility::SemanticRole::TextInput,
        );
        info.name = Some("Custom editor".into());
        let semantic_editor = editor.clone();
        let focus_handle = self.focus.clone();
        plainui::accessibility::wrap_accessible_with_actions(
            element.into_any_element(),
            info,
            Some(focus_handle),
            std::rc::Rc::new(move |action, _bounds, window, cx| {
                use plainui::semantic_actions::{ActionError, SemanticAction};
                match action {
                    SemanticAction::Invoke => {
                        semantic_editor.update(cx, |state, cx| {
                            state.focus.focus(window, cx);
                        });
                        Ok(())
                    }
                    _ => Err(ActionError::Unsupported),
                }
            }),
        )
    }
}

impl Render for IconGlyphView {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let tokens = &current_theme().tokens;
        div()
            .flex()
            .items_center()
            .justify_center()
            .child(Icon::new(self.icon).size(f32::from(tokens.icon_size(IconSize::Md))))
    }
}
