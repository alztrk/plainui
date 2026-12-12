//! paint (split from `text_input.rs`; see the parent module docs).

use crate::semantic::SemanticColor;
use crate::theme::resolve_theme;
use crate::tokens::LineHeight;
use gpui::{
    App, Bounds, ElementId, ElementInputHandler, Entity, GlobalElementId, Hsla, InspectorElementId,
    LayoutId, PaintQuad, Pixels, Style, TextRun, UnderlineStyle, Window, point, px, relative, size,
};

use super::state::*;
use super::validation::*;

/// Custom painting element for the input's text/caret/selection.
pub(super) struct TextPaintElement {
    pub(super) input: Entity<TextInputState>,
}

pub(super) struct PaintState {
    pub(super) lines: Vec<PaintLine>,
    pub(super) selection_quads: Vec<PaintQuad>,
    pub(super) cursor_quad: Option<PaintQuad>,
}

impl gpui::Element for TextPaintElement {
    type RequestLayoutState = ();
    type PrepaintState = PaintState;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let state = self.input.read(cx);
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = if state.multiline {
            // Content height (last frame's wrapped line count) so the
            // scroll container knows the scrollable extent.
            let est_lines = state.last_lines.len().max(state.rows.max(1));
            (resolve_theme(state.theme.clone())
                .tokens
                .line_height(LineHeight::Normal, state.font_size)
                * est_lines)
                .into()
        } else {
            resolve_theme(state.theme.clone())
                .tokens
                .line_height(LineHeight::Normal, state.font_size)
                .into()
        };
        (window.request_layout(style, [], cx), ())
    }

    #[allow(clippy::too_many_lines)] // shaping + selection/caret geometry in one pass
    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> PaintState {
        let paint_transform = {
            let current = window.current_transform();
            crate::rendering::Transform2D {
                a: current.rotation_scale[0][0],
                c: current.rotation_scale[0][1],
                b: current.rotation_scale[1][0],
                d: current.rotation_scale[1][1],
                e: current.translation[0],
                f: current.translation[1],
            }
        };
        self.input.update(cx, |state, _cx| {
            state.paint_transform = Some(paint_transform);
        });
        let state = self.input.read(cx);
        let theme = resolve_theme(state.theme.clone());
        let display_text: String = if state.engine.content.is_empty() {
            state.placeholder.clone()
        } else if state.password {
            "•".repeat(state.engine.content.chars().count())
        } else if let Some(transform) = state.styles.style.text_transform {
            transform.apply(&state.engine.content)
        } else {
            state.engine.content.clone()
        };
        let is_placeholder = state.engine.content.is_empty();
        let text_colour: Hsla = if is_placeholder {
            theme.colors.get(SemanticColor::MutedForeground)
        } else if state.disabled {
            theme.colors.get(SemanticColor::DisabledForeground)
        } else {
            theme.colors.get(SemanticColor::InputForeground)
        };
        let base_font = {
            let mut font = window.text_style().font();
            if let Some(family) = &theme.tokens.typography.font_family {
                font.family = family.clone();
            }
            font.weight = state.font_weight.to_gpui();
            font
        };
        let font_size = theme.tokens.font_size(state.font_size);
        let line_height_px = theme
            .tokens
            .line_height(LineHeight::Normal, state.font_size);
        let marked = state
            .engine
            .marked_range
            .clone()
            .filter(|_| !state.password && !is_placeholder);

        let shaped = wrap_lines(
            window,
            &display_text,
            bounds.size.width,
            state.multiline,
            font_size,
            |_text, range| {
                let base = TextRun {
                    len: range.end - range.start,
                    font: base_font.clone(),
                    color: text_colour,
                    background_color: None,
                    underline: None,
                    strikethrough: None,
                    letter_spacing: state.styles.style.letter_spacing.unwrap_or_default(),
                    word_spacing: state.styles.style.word_spacing.unwrap_or_default(),
                    overline: None,
                    text_shadow: None,
                };
                match &marked {
                    Some(marked_range) if !is_placeholder => {
                        let seg_start = range.start;
                        let seg_end = range.end;
                        let overlap_start = marked_range.start.max(seg_start);
                        let overlap_end = marked_range.end.min(seg_end);
                        if overlap_start >= overlap_end {
                            return vec![base];
                        }
                        let mut runs = Vec::new();
                        if overlap_start > seg_start {
                            runs.push(TextRun {
                                len: overlap_start - seg_start,
                                ..base.clone()
                            });
                        }
                        runs.push(TextRun {
                            len: overlap_end - overlap_start,
                            underline: Some(UnderlineStyle {
                                color: Some(text_colour),
                                thickness: px(1.0),
                                wavy: false,
                                line_style: gpui::DecorationLineStyle::default(),
                            }),
                            ..base.clone()
                        });
                        if overlap_end < seg_end {
                            runs.push(TextRun {
                                len: seg_end - overlap_end,
                                ..base
                            });
                        }
                        runs
                    }
                    _ => vec![base],
                }
            },
        );

        let mut lines = Vec::with_capacity(shaped.len());
        let mut selection_quads = Vec::new();
        let mut cursor_quad = None;
        let mut cursor_target: Option<(usize, f32, Bounds<Pixels>)> = None;
        let selection_colour = theme.colors.get(SemanticColor::Selection);
        let cursor_colour = theme.colors.get(SemanticColor::Primary);
        // Direction-aware block alignment (CSS `start`): an
        // RTL paragraph anchors its lines to the right edge
        // of the content box. Per-line paragraph direction
        // resolves through the display->source index map
        // (password/transform aware); glyph order itself is
        // content-derived (GPUI shapes bidi runs natively,
        // no base-direction override — see
        // `crate::text_engine::first_strong_direction`).
        let index_map = state.index_map();
        for (index, (range, line)) in shaped.into_iter().enumerate() {
            let top = bounds.top() + line_height_px * index;
            let content_start = index_map.rendered_to_source(range.start);
            let align_offset = if state.engine.resolved_direction_at(content_start).is_rtl() {
                (f32::from(bounds.size.width) - f32::from(line.width())).max(0.0)
            } else {
                0.0
            };
            let line_bounds = Bounds::new(
                point(bounds.left() + px(align_offset), top),
                size(bounds.size.width, line_height_px),
            );
            // Selection intersection (content byte space; skipped for placeholder/password display mapping handled via display_offset on the state side for bounds_for_range, painting uses local indices on the display line).
            if !is_placeholder {
                let sel_start = state.engine.selected_range.start.max(range.start);
                let sel_end = state.engine.selected_range.end.min(range.end);
                if sel_start < sel_end {
                    let local_start =
                        state.display_offset(sel_start) - state.display_offset(range.start);
                    let local_end =
                        state.display_offset(sel_end) - state.display_offset(range.start);
                    selection_quads.push(gpui::fill(
                        Bounds::from_corners(
                            point(
                                line_bounds.left() + line.x_for_index(local_start),
                                line_bounds.top(),
                            ),
                            point(
                                line_bounds.left() + line.x_for_index(local_end),
                                line_bounds.bottom(),
                            ),
                        ),
                        selection_colour,
                    ));
                }
            }
            // The caret must render independently of content: an empty
            // (placeholder-showing) input still has a caret at offset 0.
            // Record the target; the smoothed quad is built after the
            // loop (same-line moves interpolate over ~120 ms).
            if state.engine.selected_range.is_empty() {
                let cursor = state.cursor_offset();
                if cursor >= range.start && cursor <= range.end {
                    let local = state.display_offset(cursor) - state.display_offset(range.start);
                    cursor_target = Some((index, f32::from(line.x_for_index(local)), line_bounds));
                }
            }
            lines.push(PaintLine {
                range: range.clone(),
                line,
                bounds: line_bounds,
                align_offset,
            });
        }
        // Smooth caret: interpolate same-line moves over ~120 ms.
        // Content edits (typing/paste/IME/set) snap instantly: with
        // fast typing, restarting the ease on every keystroke left
        // the caret permanently trailing behind the text.
        let text_changed = state.last_paint_text.as_deref() != Some(display_text.as_str());
        let paint_text_snapshot = display_text.clone();
        if let Some((line_ix, target_x, line_bounds)) = cursor_target {
            let (shown_x, animating) = self.input.update(cx, |state, _cx| {
                const ANIM_MS: f32 = 120.0;
                let now = std::time::Instant::now();
                state.last_paint_text = Some(paint_text_snapshot);
                let ease_out_cubic = |t: f32| 1.0 - (1.0 - t).powi(3);
                let shown = if text_changed {
                    state.caret_smooth = Some((line_ix, target_x, target_x, now));
                    target_x
                } else {
                    match state.caret_smooth {
                        Some((l, from, to, started)) if l == line_ix => {
                            let t = ((now.duration_since(started).as_secs_f32() * 1000.0)
                                / ANIM_MS)
                                .clamp(0.0, 1.0);
                            let cur = from + (to - from) * ease_out_cubic(t);
                            if (to - target_x).abs() > 0.01 {
                                state.caret_smooth = Some((line_ix, cur, target_x, now));
                                cur
                            } else if t >= 1.0 {
                                state.caret_smooth = Some((line_ix, target_x, target_x, now));
                                target_x
                            } else {
                                cur
                            }
                        }
                        _ => {
                            state.caret_smooth = Some((line_ix, target_x, target_x, now));
                            target_x
                        }
                    }
                };
                #[allow(clippy::float_cmp)]
                // exact caret endpoints: any difference means the glide is still running
                let animating = (shown - target_x).abs() > 0.01
                    || state.caret_smooth.is_some_and(|(_, from, to, started)| {
                        from != to && now.duration_since(started).as_secs_f32() * 1000.0 < ANIM_MS
                    });
                (shown, animating)
            });
            if animating {
                crate::motion::request_frame_coalesced(window);
            }
            cursor_quad = Some(gpui::fill(
                Bounds::new(
                    point(line_bounds.left() + px(shown_x), line_bounds.top()),
                    size(px(2.0), line_bounds.size.height),
                ),
                cursor_colour,
            ));
        }
        // If content ends with '\n', wrap_lines yields no trailing empty
        // line; the cursor then sits after the last line (acceptable v1).
        PaintState {
            lines,
            selection_quads,
            cursor_quad,
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        prepaint: &mut PaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (focus_handle, disabled) = {
            let state = self.input.read(cx);
            (state.focus_handle.clone(), state.disabled)
        };
        if !disabled {
            window.handle_input(
                &focus_handle,
                ElementInputHandler::new(bounds, self.input.clone()),
                cx,
            );
        }
        // Paint selection, then text, then caret.
        let selections: Vec<PaintQuad> = std::mem::take(&mut prepaint.selection_quads);
        for quad in &selections {
            window.paint_quad(quad.clone());
        }
        let focused = self.input.read(cx).focused;
        let blink_visible = self.input.read(cx).blink_visible;
        for line in &prepaint.lines {
            let _ = line.line.paint(
                line.bounds.origin,
                window.line_height(),
                gpui::TextAlign::Left,
                None,
                window,
                cx,
            );
        }
        if focused
            && blink_visible
            && let Some(cursor) = &prepaint.cursor_quad
        {
            window.paint_quad(cursor.clone());
        }
        self.input.update(cx, |state, _cx| {
            // Wrapped lines determine the following layout's scroll extent and caret position.
            if state.multiline
                && (state.last_lines.len() != prepaint.lines.len()
                    || state
                        .last_bounds
                        .is_some_and(|last| last.size.width != bounds.size.width))
            {
                crate::motion::request_frame_coalesced(window);
            }
            state.last_lines.clone_from(&prepaint.lines);
            state.last_bounds = Some(bounds);
        });
    }
}
