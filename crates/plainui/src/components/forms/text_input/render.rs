//! render (split from `text_input.rs`; see the parent module docs).

use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::resolve_theme;
use crate::tokens::LineHeight;
use gpui::{
    Context, EntityInputHandler, InteractiveElement, IntoElement, MouseButton, ParentElement,
    Render, StatefulInteractiveElement, Styled, Window, div, point, px,
};

use super::config::*;
use super::paint::*;
use super::state::*;
use super::validation::*;

impl Render for TextInputState {
    #[allow(clippy::too_many_lines)] // handler wiring for all text actions
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let was_focused = self.focused;
        self.focused = !self.disabled && self.focus_handle.is_focused(window);
        if self.focused {
            if !was_focused {
                self.reset_blink();
            }
            self.ensure_blink_task(cx);
            if !self.focus_registered
                && (self.on_focus.is_some() || self.on_blur.is_some() || self.peer_id.is_some())
            {
                self.focus_registered = true;
                let handle = self.focus_handle.clone();
                let focus_peer = self.peer_id.clone();
                if self.on_focus.is_some() || focus_peer.is_some() {
                    let handler = self.on_focus.clone();
                    let peer = focus_peer.clone();
                    self.focus_subscriptions.push(cx.on_focus(
                        &handle,
                        window,
                        move |_this, window, cx| {
                            if let Some(peer) = &peer {
                                crate::responsive::update_peer_state(window, peer, |peer| {
                                    peer.focused = true;
                                    peer.focus_visible = true;
                                });
                            }
                            if let Some(handler) = &handler {
                                handler(window, cx);
                            }
                        },
                    ));
                }
                if self.on_blur.is_some() || focus_peer.is_some() {
                    let handler = self.on_blur.clone();
                    let peer = focus_peer;
                    self.focus_subscriptions.push(cx.on_blur(
                        &handle,
                        window,
                        move |_this, window, cx| {
                            if let Some(peer) = &peer {
                                crate::responsive::update_peer_state(window, peer, |peer| {
                                    peer.focused = false;
                                    peer.focus_visible = false;
                                });
                            }
                            if let Some(handler) = &handler {
                                handler(window, cx);
                            }
                        },
                    ));
                }
            }
        } else {
            self.blink_task = None;
            self.blink_visible = true;
        }
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let border_colour = match self.validation {
            ValidationState::Invalid => theme.colors.get(SemanticColor::Destructive),
            ValidationState::Valid => theme.colors.get(SemanticColor::Success),
            ValidationState::None => theme.colors.get(SemanticColor::InputBorder),
        };
        let bg = if self.disabled {
            theme.colors.get(SemanticColor::Disabled)
        } else {
            theme.colors.get(SemanticColor::Input)
        };
        let line_height_px = tokens.line_height(LineHeight::Normal, self.font_size);
        if self.multiline && !self.last_lines.is_empty() {
            // Keep the caret inside the viewport on both axes: adjust
            // the scroll offset (positive amount = -offset) when needed.
            let viewport_h = f32::from(line_height_px * self.effective_rows().max(1));
            let viewport_w = f32::from(self.scroll_handle.bounds().size.width);
            let cursor = self.cursor_offset();
            if let Some(index) = self
                .last_lines
                .iter()
                .position(|line| cursor >= line.range.start && cursor <= line.range.end)
            {
                let line_top = f32::from(line_height_px * index);
                let line_h = f32::from(line_height_px);
                let current_y = f32::from(-self.scroll_handle.offset().y);
                let mut desired_y = current_y;
                if line_top < current_y {
                    desired_y = line_top;
                } else if line_top + line_h > current_y + viewport_h {
                    desired_y = line_top + line_h - viewport_h;
                }
                let current_x = f32::from(-self.scroll_handle.offset().x);
                let mut desired_x = current_x;
                if viewport_w > 0.0 {
                    let line = &self.last_lines[index];
                    {
                        // `align_offset` shifts the RTL
                        // start-aligned line block; the
                        // caret x in content space
                        // includes it.
                        let caret_x = line.align_offset
                            + f32::from(line.line.x_for_index(cursor - line.range.start));
                        let pad = 4.0;
                        if caret_x < current_x + pad {
                            desired_x = (caret_x - pad).max(0.0);
                        } else if caret_x > current_x + viewport_w - pad {
                            desired_x = caret_x - viewport_w + pad;
                        }
                    }
                }
                if (desired_y - current_y).abs() > 0.01 || (desired_x - current_x).abs() > 0.01 {
                    self.scroll_handle
                        .set_offset(point(px(-desired_x), px(-desired_y)));
                }
            }
        }
        // items_start (not stretch) so the paint element's full content
        // height counts toward the scroll extent; stretch would pin the
        // wrapper to the viewport height and clamp the offset to zero.
        // The leading/trailing row below overrides with items_center.
        let mut element = div()
            .id(&self.focus_handle)
            .key_context("PlainUiTextInput")
            .flex()
            .items_start()
            .bg(bg)
            .border_1()
            .border_color(border_colour)
            .rounded_token(tokens, crate::tokens::Radius::Md)
            .px(tokens.spacing(3.0))
            .py(tokens.spacing(2.0))
            .cursor(if self.disabled {
                gpui::CursorStyle::OperationNotAllowed
            } else {
                gpui::CursorStyle::IBeam
            })
            .text_size(tokens.font_size(self.font_size))
            .text_color(theme.colors.get(SemanticColor::InputForeground));
        if self.multiline {
            element = element
                .h(line_height_px * self.effective_rows().max(1) + tokens.spacing(4.0))
                .overflow_y_scroll()
                .overflow_x_scroll()
                .track_scroll(&self.scroll_handle);
        }
        if !self.disabled {
            element = element.track_focus(&self.focus_handle.clone());
            let ring = theme.colors.get(SemanticColor::FocusRing);
            let hover_border = theme.colors.hover_over(border_colour);
            element = element
                .hover(move |style| style.border_color(hover_border))
                .focus(move |style| style.border_color(ring));
        }
        element = element
            .on_action(cx.listener(Self::act_backspace))
            .on_action(cx.listener(Self::act_delete))
            .on_action(cx.listener(Self::act_left))
            .on_action(cx.listener(Self::act_right))
            .on_action(cx.listener(Self::act_word_left))
            .on_action(cx.listener(Self::act_word_right))
            .on_action(cx.listener(Self::act_select_left))
            .on_action(cx.listener(Self::act_select_right))
            .on_action(cx.listener(Self::act_select_word_left))
            .on_action(cx.listener(Self::act_select_word_right))
            .on_action(cx.listener(Self::act_select_all))
            .on_action(cx.listener(Self::act_home))
            .on_action(cx.listener(Self::act_end))
            .on_action(cx.listener(Self::act_line_up))
            .on_action(cx.listener(Self::act_line_down))
            .on_action(cx.listener(Self::act_enter))
            .on_action(cx.listener(Self::act_undo))
            .on_action(cx.listener(Self::act_redo))
            .on_action(cx.listener(Self::act_paste))
            .on_action(cx.listener(Self::act_cut))
            .on_action(cx.listener(Self::act_copy))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_mouse_up))
            .on_mouse_move(cx.listener(Self::on_mouse_move));
        let text_element = div()
            .flex_1()
            .min_w(px(0.0))
            .child(TextPaintElement { input: cx.entity() });
        let clear_active =
            self.show_clear && !self.engine.content.is_empty() && !self.disabled && !self.readonly;
        let element = if self.leading.is_some() || self.trailing.is_some() || clear_active {
            let mut row = element.flex_row().items_center().gap(tokens.spacing(2.0));
            if let Some(leading) = self.leading.clone() {
                row = row.child(div().flex().items_center().justify_center().child(leading));
            }
            row = row.child(text_element);
            if let Some(trailing) = self.trailing.clone() {
                row = row.child(div().flex().items_center().justify_center().child(trailing));
            }
            if clear_active {
                let weak_clear = cx.weak_entity();
                row = row.child(
                    div().flex().items_center().justify_center().child(
                        crate::components::actions::button::IconButton::new(
                            gpui::ElementId::NamedChild(
                                std::sync::Arc::new(gpui::ElementId::View(cx.entity_id())),
                                gpui::SharedString::from("clear"),
                            ),
                            crate::icons::Icon::new(crate::icons::IconKind::X),
                        )
                        .theme(theme.clone())
                        .accessible_label("Clear text")
                        .on_click(move |_event, window, app| {
                            let handler = weak_clear.update(app, |this, cx| {
                                let handler = this.on_change.clone();
                                let _ = this.set_value("");
                                cx.notify();
                                handler
                            });
                            if let Ok(Some(handler)) = handler {
                                handler("", window, app);
                            }
                        }),
                    ),
                );
            }
            row
        } else {
            element.child(text_element)
        };
        let field = (*self.styles)
            .apply_all(element, &theme, self.disabled)
            .into_any_element();
        let field = self.resizable_field(field, &theme, line_height_px, cx);
        let field = if self.show_counter {
            let count = self.character_count();
            let remaining = self.characters_remaining();
            let label = match (self.char_limit, remaining) {
                (Some(_limit), Some(left)) if self.counter_remaining_mode => {
                    format!("{left} remaining")
                }
                (Some(limit), _) => format!("{count} / {limit}"),
                _ => format!("{count}"),
            };
            let counter_color = match (remaining, self.counter_warning_threshold) {
                (Some(left), Some(threshold)) if left <= threshold => SemanticColor::Warning,
                _ => SemanticColor::MutedForeground,
            };
            div()
                .flex()
                .flex_col()
                .child(field)
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .justify_end()
                        .pt(tokens.spacing(1.0))
                        .typography_token(
                            tokens,
                            crate::tokens::TextSize::Sm,
                            crate::tokens::Weight::Normal,
                            LineHeight::Snug,
                        )
                        .text_theme(&theme, counter_color)
                        .child(label),
                )
                .into_any_element()
        } else {
            field
        };
        let input_entity = cx.entity();
        let semantic_entity = cx.entity();
        crate::accessibility::AccessibleElement::with_dynamic(
            crate::motion::wrap_config_motion_effect(
                field,
                self.identity.as_ref(),
                self.motion,
                self.effect.as_deref().copied(),
                self.theme.clone(),
            ),
            self.accessibility.clone(),
            Some(self.focus_handle.clone()),
            move |info, _window, cx| {
                let state = input_entity.read(cx);
                if state.password {
                    info.value_text = Some("•".repeat(state.engine.content.chars().count()).into());
                    info.text_value = None;
                    info.selection_start = None;
                    info.selection_end = None;
                } else {
                    info.value_text = Some(state.engine.content.clone().into());
                    info.text_value = Some(state.engine.content.clone().into());
                    info.selection_start = Some(state.engine.selected_range.start);
                    info.selection_end = Some(state.engine.selected_range.end);
                }
                info.read_only = state.readonly;
                info.disabled = state.disabled;
            },
        )
        .semantic_action(move |action, _bounds, window, cx| {
            use crate::semantic_actions::{ActionError, SemanticAction};
            let (disabled, readonly) = {
                let state = semantic_entity.read(cx);
                (state.disabled, state.readonly)
            };
            if disabled {
                return Err(ActionError::Disabled);
            }
            match action {
                SemanticAction::SetText(text) => {
                    if readonly {
                        return Err(ActionError::ReadOnly);
                    }
                    semantic_entity.update(cx, |state, cx| {
                        state.replace_text_in_range(None, &text, window, cx);
                    });
                    Ok(())
                }
                SemanticAction::SetTextSelection { start, end } => {
                    semantic_entity.update(cx, |state, _cx| {
                        let len = state.engine.content.len();
                        let mut start = start.min(len);
                        let mut end = end.min(len).max(start);
                        while start > 0 && !state.engine.content.is_char_boundary(start) {
                            start -= 1;
                        }
                        while end < len && !state.engine.content.is_char_boundary(end) {
                            end += 1;
                        }
                        state.engine.selected_range = start..end;
                        state.engine.marked_range = None;
                    });
                    Ok(())
                }
                _ => Err(ActionError::Unsupported),
            }
        })
        .into_any_element()
    }
}

impl TextInputState {
    fn resizable_field(
        &self,
        field: gpui::AnyElement,
        theme: &crate::theme::Theme,
        line_height_px: gpui::Pixels,
        cx: &Context<Self>,
    ) -> gpui::AnyElement {
        if self.resize_width.is_none() && self.resize_limits.is_none() {
            return field;
        }
        let tokens = &theme.tokens;
        let horizontal = self
            .resize_width
            .as_ref()
            .is_some_and(|width| width.min < width.max);
        let vertical = self.resize_limits.is_some();
        let mut container = div().relative();
        if let Some(width) = &self.resize_width {
            container = container
                .w(width.current)
                .max_w(gpui::relative(1.0))
                .min_w(px(0.0));
        }
        if self.disabled || !(horizontal || vertical) {
            return container.child(field).into_any_element();
        }
        let cursor = if horizontal && vertical {
            gpui::CursorStyle::ResizeUpLeftDownRight
        } else if horizontal {
            gpui::CursorStyle::ResizeLeftRight
        } else {
            gpui::CursorStyle::ResizeUpDown
        };
        let owner = format!("textarea-resize:{:?}", cx.entity_id());
        let down_owner = owner.clone();
        let up_owner = owner.clone();
        let release = move |this: &mut Self,
                            _: &gpui::MouseUpEvent,
                            window: &mut Window,
                            _: &mut Context<Self>| {
            crate::pointer_capture::release(window, &up_owner);
            this.resize_origin = None;
        };
        let resize = cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
            this.resize_to(event.position, line_height_px, cx);
        });
        let grip = div()
            .id("textarea-resize")
            .absolute()
            .right_0()
            .bottom_0()
            .size(tokens.spacing(6.0))
            .cursor(cursor)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &gpui::MouseDownEvent, window, cx| {
                    let input = cx.weak_entity();
                    if crate::pointer_capture::acquire(window, down_owner.clone(), move |_, app| {
                        if let Some(input) = input.upgrade() {
                            input.update(app, |state, _| state.resize_origin = None);
                        }
                    }) {
                        // Start from the actual viewport when the parent has narrowed the field.
                        this.resize_origin = Some(ResizeOrigin {
                            pointer: event.position,
                            rows: this.rows,
                            width: this.scroll_handle.bounds().size.width,
                        });
                        cx.stop_propagation();
                    }
                }),
            )
            .on_mouse_up(MouseButton::Left, cx.listener(release.clone()))
            .on_mouse_up_out(MouseButton::Left, cx.listener(release))
            .child(
                gpui::canvas(|_, _, _| (), {
                    let color = theme.colors.get(SemanticColor::MutedForeground);
                    move |bounds, (), window, _| {
                        paint_resize_grip(bounds, horizontal, vertical, color, window);
                        window.on_mouse_event(
                            move |event: &gpui::MouseMoveEvent, phase, window, cx| {
                                if phase == gpui::DispatchPhase::Capture
                                    && crate::pointer_capture::is_owner(window, &owner)
                                {
                                    resize(event, window, cx);
                                }
                            },
                        );
                    }
                })
                .size_full(),
            );
        container.child(field).child(grip).into_any_element()
    }
}

fn paint_resize_grip(
    bounds: gpui::Bounds<gpui::Pixels>,
    horizontal: bool,
    vertical: bool,
    color: gpui::Hsla,
    window: &mut Window,
) {
    for row in 0_u8..3 {
        for col in 0..(3 - row) {
            if (!horizontal && col > 0) || (!vertical && row > 0) {
                continue;
            }
            let start = point(
                bounds.right() - px(6.0 + 4.0 * f32::from(col)),
                bounds.bottom() - px(6.0 + 4.0 * f32::from(row)),
            );
            window.paint_quad(
                gpui::fill(
                    gpui::Bounds::new(start, gpui::size(px(2.0), px(2.0))),
                    color,
                )
                .corner_radii(px(1.0)),
            );
        }
    }
}

impl TextInputConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> TextInputConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for TextInputConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for TextInputConfig {
    fn merged(self, other: TextInputConfig) -> TextInputConfig {
        TextInputConfig {
            placeholder: other.placeholder.or(self.placeholder),
            disabled: other.disabled.or(self.disabled),
            readonly: other.readonly.or(self.readonly),
            password: other.password.or(self.password),
            font_size: other.font_size.or(self.font_size),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}
