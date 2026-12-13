//! render (split from `select.rs`; see the parent module docs).

use crate::components::forms::virtual_panel::{
    PanelEntry, PanelList, empty_row, header_row, list_box, list_max_height, panel_entries,
    row_label, scroll_target,
};
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::resolve_theme;
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, CursorStyle, Hsla, InteractiveElement, IntoElement, KeyDownEvent,
    ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

use super::builder::*;
use super::config::*;

impl<V> IntoElement for Select<V>
where
    V: PartialEq + Clone + 'static,
{
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // trigger + panel assembly in one pass
    fn into_element(mut self) -> AnyElement {
        // Disabled groups merge into the disabled set so every
        // consumer (highlight init, keyboard, rows, semantics)
        // sees one uniform disabled list.
        for group in &self.groups {
            if group.disabled {
                self.disabled_values.extend(group.values.iter().cloned());
            }
        }
        // Group headers: flat option index -> header label for
        // the first row of each group (in option order).
        let group_headers: Vec<(usize, gpui::SharedString)> = self
            .groups
            .iter()
            .filter_map(|group| {
                self.options
                    .iter()
                    .position(|(value, _label)| group.values.contains(value))
                    .map(|index| (index, group.label.clone()))
            })
            .collect();
        // Uncontrolled: effective value reads from the handle and
        // selections write through it (before the user handler).
        if let Some(handle) = &self.handle {
            self.value = handle.get();
            let original = self.on_change.take();
            let handle = handle.clone();
            self.on_change = Some(std::rc::Rc::new(move |value, window, cx| {
                handle.set(Some(value.clone()));
                if let Some(handler) = &original {
                    handler(value, window, cx);
                }
            }));
        }
        let comp_id = self.id.clone();
        let mut a11y_info = self.accessibility.clone();
        a11y_info.expanded = Some(self.open);
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let leading_el = self
            .leading_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());
        let trailing_el = self
            .trailing_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let selected_label = self
            .options
            .iter()
            .find(|value| Some(&value.0) == self.value.as_ref())
            .map_or_else(|| self.placeholder.clone(), |(_value, label)| label.clone());
        if self.value.is_some() {
            a11y_info.value_text = Some(selected_label.clone());
        }
        let custom_trigger = self
            .trigger_renderer
            .as_ref()
            .map(|renderer| renderer(&selected_label, self.open, self.disabled));
        let sel_idx = self
            .options
            .iter()
            .position(|(value, _label)| Some(value) == self.value.as_ref())
            .unwrap_or(0);
        let mut hi_idx = self.highlighted.unwrap_or(sel_idx);
        if !self.options.is_empty()
            && self
                .disabled_values
                .contains(&self.options[hi_idx.min(self.options.len() - 1)].0)
            && let Some(first_enabled) = self
                .options
                .iter()
                .position(|(value, _label)| !self.disabled_values.contains(value))
        {
            hi_idx = first_enabled;
        }

        // Shared selection behaviour: controlled value +
        // disabled options synced in; keyboard roving,
        // typeahead, option clicks and semantic selects all
        // decide through it (no parallel index state).
        let selected_position = self
            .options
            .iter()
            .position(|(value, _label)| Some(value) == self.value.as_ref());
        let mut selection = crate::interaction::SelectionBehavior::new(self.options.len())
            .wrap(self.wrap_navigation);
        for (index, (value, _label)) in self.options.iter().enumerate() {
            if self.disabled_values.contains(value) {
                selection.set_disabled(index, true);
            }
        }
        selection.sync_selected(selected_position);
        if !self.options.is_empty() {
            selection.set_active(hi_idx);
        }

        let background: Hsla = if self.disabled {
            colors.get(SemanticColor::Disabled)
        } else {
            colors.get(SemanticColor::Input)
        };
        let foreground: Hsla = if self.disabled {
            colors.get(SemanticColor::DisabledForeground)
        } else if self.value.is_none() {
            colors.get(SemanticColor::MutedForeground)
        } else {
            colors.get(SemanticColor::InputForeground)
        };
        let open = self.open;
        let on_open_change = self.on_open_change.clone();

        let trigger = div()
            .id(self.id.clone())
            .w_full()
            .min_w(tokens.control_height(crate::tokens::ControlSize::Md) * 4.0)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .h(tokens.control_height(crate::tokens::ControlSize::Md))
            .px(tokens.spacing(3.0))
            .rounded_token(tokens, Radius::Md)
            .border_1()
            .border_color(colors.input_border)
            .bg(background)
            .text_color(foreground)
            .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
            .cursor(if self.disabled {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::PointingHand
            });
        let mut trigger = match custom_trigger {
            Some(custom) => trigger.child(div().flex().flex_row().flex_1().child(custom)),
            None => trigger
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(tokens.spacing(2.0))
                        .children(leading_el)
                        .child(div().child(selected_label)),
                )
                .children(trailing_el)
                .child(
                    div()
                        .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                        .child(if open {
                            crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronUp)
                                .size(f32::from(tokens.icon_size(crate::tokens::IconSize::Sm)))
                                .into_any_element()
                        } else {
                            crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronDown)
                                .size(f32::from(tokens.icon_size(crate::tokens::IconSize::Sm)))
                                .into_any_element()
                        }),
                ),
        };

        if !self.disabled {
            let hover_bg = colors.hover_over(background);
            let hover_border = colors.hover_over(colors.input_border);
            trigger = trigger.hover(move |style| style.bg(hover_bg).border_color(hover_border));
        }
        if !self.disabled
            && let Some(handle) = &self.focus_handle
        {
            trigger = trigger.track_focus(handle).tab_stop(true);
            let ring = colors.focus_ring;
            trigger = trigger.focus(move |style| style.border_color(ring));
            // Keyboard navigation on the focused trigger.
            let options_snapshot: Vec<V> = self
                .options
                .iter()
                .map(|(value, _)| value.clone())
                .collect();
            let labels_snapshot: Vec<String> = self
                .options
                .iter()
                .map(|(_value, label)| label.to_lowercase())
                .collect();
            let disabled_snapshot: Vec<V> = self.disabled_values.clone();
            let highlight_key = hi_idx;
            let key_disabled = self.disabled;
            let key_typeahead = self.typeahead_enabled;
            let key_peer = self.peer_id.clone();
            let selection_key = selection.clone();
            let on_highlight_key = self.on_highlight_change.clone();
            let on_change_key = self.on_change.clone();
            let on_open_key = self.on_open_change.clone();
            trigger = trigger.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let count = options_snapshot.len();
                if count == 0 {
                    if event.keystroke.key.as_str() == "escape"
                        && let Some(handler) = &on_open_key
                    {
                        handler(false, window, cx);
                    }
                    return;
                }
                let enabled: Vec<usize> = (0..count)
                    .filter(|&i| !disabled_snapshot.contains(&options_snapshot[i]))
                    .collect();
                if enabled.is_empty() {
                    return;
                }
                let current = if enabled.contains(&highlight_key) {
                    highlight_key
                } else {
                    enabled[0]
                };
                let mut selection = selection_key.clone();
                selection.set_active(current);
                let label_refs: Vec<&str> = labels_snapshot.iter().map(String::as_str).collect();
                let trigger_behavior = crate::interaction::OverlayTriggerBehavior::controlled(open)
                    .disabled(key_disabled);
                let highlight = |next: usize, window: &mut Window, cx: &mut App| {
                    if let Some(handler) = &on_highlight_key {
                        handler(next, window, cx);
                    }
                    if let Some(handler) = &on_open_key {
                        handler(true, window, cx);
                    }
                    if let Some(peer) = &key_peer {
                        crate::responsive::update_peer_state(window, peer, |peer| {
                            peer.open = true;
                            peer.disabled = key_disabled;
                        });
                    }
                };
                match event.keystroke.key.as_str() {
                    "down" => {
                        if let Some(next) = selection.move_next() {
                            highlight(next, window, cx);
                        }
                    }
                    "up" => {
                        if let Some(next) = selection.move_previous() {
                            highlight(next, window, cx);
                        }
                    }
                    "home" => {
                        if let Some(next) = selection.move_first() {
                            highlight(next, window, cx);
                        }
                    }
                    "end" => {
                        if let Some(next) = selection.move_last() {
                            highlight(next, window, cx);
                        }
                    }
                    "enter" if open => {
                        let _ = selection.select(current);
                        if let Some(peer) = &key_peer {
                            crate::responsive::update_peer_state(window, peer, |peer| {
                                peer.selected = true;
                                peer.open = false;
                            });
                        }
                        if let Some(handler) = &on_change_key {
                            handler(options_snapshot[current].clone(), window, cx);
                        }
                        if let Some(handler) = &on_open_key {
                            let mut behavior = trigger_behavior;
                            if let Some(next) = behavior.close() {
                                handler(next, window, cx);
                            }
                        }
                    }
                    "space" => {
                        if open {
                            let _ = selection.select(current);
                            if let Some(peer) = &key_peer {
                                crate::responsive::update_peer_state(window, peer, |peer| {
                                    peer.selected = true;
                                    peer.open = false;
                                });
                            }
                            if let Some(handler) = &on_change_key {
                                handler(options_snapshot[current].clone(), window, cx);
                            }
                            if let Some(handler) = &on_open_key {
                                let mut behavior = trigger_behavior;
                                if let Some(next) = behavior.close() {
                                    handler(next, window, cx);
                                }
                            }
                        } else if let Some(handler) = &on_open_key {
                            let mut behavior = trigger_behavior;
                            if let Some(next) = behavior.open() {
                                handler(next, window, cx);
                            }
                        }
                    }
                    "escape" => {
                        if let Some(handler) = &on_open_key {
                            let mut behavior = trigger_behavior;
                            if let Some(next) = behavior.close() {
                                handler(next, window, cx);
                            }
                        }
                    }
                    key if key_typeahead && key.chars().count() == 1 => {
                        if let Some(idx) = selection.typeahead(&label_refs, key) {
                            highlight(idx, window, cx);
                        }
                    }
                    _ => {}
                }
            });
        }

        let trigger = self.styles.apply_all(trigger, &theme, self.disabled);
        let options = Rc::new(std::mem::take(&mut self.options));
        let entries = Rc::new(panel_entries(options.len(), &group_headers));
        let disabled_values = Rc::new(self.disabled_values.clone());
        let value_now = self.value.clone();
        let highlight_now = hi_idx;
        let select_id = self.id.clone();
        let empty_text = self.empty_text.clone();
        let on_change_row = self.on_change.clone();
        let item_renderer = self.item_renderer.clone();
        let selection_rows = selection.clone();
        let row_peer = self.peer_id.clone();
        let builder: crate::components::overlay_layer::OverlayContentBuilder = Rc::new(
            move |ctx: &crate::components::overlay_layer::LayerContext| {
                let theme = &ctx.theme;
                let tokens = &theme.tokens;
                let colors = &theme.colors;
                let content = if options.is_empty() {
                    empty_row(theme, empty_text.clone())
                } else {
                    let row_theme = theme.clone();
                    let options = options.clone();
                    let disabled_values = disabled_values.clone();
                    let value_now = value_now.clone();
                    let select_id_row = select_id.clone();
                    let on_change_row = on_change_row.clone();
                    let item_renderer = item_renderer.clone();
                    let selection_rows = selection_rows.clone();
                    let row_peer = row_peer.clone();
                    let actions = ctx.actions.clone();
                    let render_entry = move |entry: &PanelEntry| -> AnyElement {
                        let theme = &row_theme;
                        let index = match entry {
                            PanelEntry::Header(label) => return header_row(theme, label.clone()),
                            PanelEntry::Option(index) => *index,
                        };
                        let tokens = &theme.tokens;
                        let colors = &theme.colors;
                        let (value, label) = &options[index];
                        let is_selected = Some(value) == value_now.as_ref();
                        let is_disabled = disabled_values.contains(value);
                        let is_highlighted = index == highlight_now && !is_disabled;
                        let mut row = div()
                            .id((select_id_row.clone(), index.to_string()))
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(tokens.spacing(2.0))
                            .px(tokens.spacing(2.0))
                            .py(tokens.spacing(1.5))
                            .rounded_token(tokens, Radius::Sm)
                            .typography_token(
                                tokens,
                                TextSize::Base,
                                Weight::Normal,
                                LineHeight::Snug,
                            )
                            .text_theme(
                                theme,
                                if is_disabled {
                                    SemanticColor::MutedForeground
                                } else if is_selected {
                                    SemanticColor::Primary
                                } else {
                                    SemanticColor::SurfaceElevatedForeground
                                },
                            )
                            .cursor(if is_disabled {
                                CursorStyle::OperationNotAllowed
                            } else {
                                CursorStyle::PointingHand
                            });
                        row = match &item_renderer {
                            Some(renderer) => row.child(div().flex_1().child(renderer(
                                value,
                                label,
                                index,
                                is_selected,
                                is_highlighted,
                            ))),
                            None => row
                                .child(row_label(label.clone()))
                                .child(div().child(if is_selected { "✓" } else { "" })),
                        };
                        if is_highlighted {
                            row = row.bg(colors.get(SemanticColor::Muted));
                        }
                        if !is_disabled {
                            let row_peer = row_peer.clone();
                            if let Some(handler) = &on_change_row {
                                let option_value = value.clone();
                                let handler = handler.clone();
                                let actions = actions.clone();
                                let row_selection = selection_rows.clone();
                                row = row.on_click(move |_event, window, cx| {
                                    let mut row_selection = row_selection.clone();
                                    if matches!(
                                        row_selection.handle_select(
                                            index,
                                            crate::semantic_actions::SemanticAction::Select,
                                        ),
                                        Ok(true)
                                    ) {
                                        handler(option_value.clone(), window, cx);
                                    }
                                    if let Some(peer) = &row_peer {
                                        crate::responsive::update_peer_state(
                                            window,
                                            peer,
                                            |peer| {
                                                peer.selected = true;
                                                peer.open = false;
                                                peer.disabled = false;
                                            },
                                        );
                                    }
                                    actions.close(
                                        window,
                                        cx,
                                        crate::overlay::DismissReason::ActionSelected,
                                    );
                                });
                            }
                            let hover_bg = colors.get(SemanticColor::Muted);
                            row = row.hover(move |style| style.bg(hover_bg));
                        }
                        let mut option_info = crate::accessibility::AccessibilityInfo::for_role(
                            crate::accessibility::SemanticRole::Option,
                        );
                        option_info.name = Some(label.clone());
                        option_info.selected = Some(is_selected);
                        option_info.disabled = is_disabled;
                        let option_handler: crate::semantic_actions::SemanticActionHandler = {
                            let row_peer = row_peer.clone();
                            let handler = on_change_row.clone();
                            let semantic_value = value.clone();
                            let actions = actions.clone();
                            let option_selection = selection_rows.clone();
                            Rc::new(move |action, _bounds, window, cx| {
                                use crate::semantic_actions::SemanticAction;
                                let action = match action {
                                    SemanticAction::Invoke => SemanticAction::Select,
                                    other => other,
                                };
                                let mut option_selection = option_selection.clone();
                                option_selection.handle_select(index, action)?;
                                if let Some(peer) = &row_peer {
                                    crate::responsive::update_peer_state(window, peer, |peer| {
                                        peer.selected = true;
                                        peer.open = false;
                                    });
                                }
                                let Some(handler) = &handler else {
                                    return Err(crate::semantic_actions::ActionError::Unsupported);
                                };
                                handler(semantic_value.clone(), window, cx);
                                actions.close(
                                    window,
                                    cx,
                                    crate::overlay::DismissReason::ActionSelected,
                                );
                                Ok(())
                            })
                        };
                        crate::accessibility::wrap_accessible_with_actions(
                            row.into_any_element(),
                            option_info,
                            None,
                            option_handler,
                        )
                    };
                    let measure = entries
                        .iter()
                        .position(|entry| matches!(entry, PanelEntry::Option(_)))
                        .unwrap_or(0);
                    let rows = entries.clone();
                    PanelList::new(
                        (select_id.clone(), "list"),
                        entries.len(),
                        measure,
                        list_max_height(theme),
                        move |range, _window, _cx| rows[range].iter().map(&render_entry).collect(),
                    )
                    .scroll_to(scroll_target(&entries, highlight_now))
                    .into_any_element()
                };
                let panel = div()
                    .id((select_id.clone(), "panel"))
                    .flex()
                    .flex_col()
                    .w(ctx.trigger_width.unwrap_or_else(|| {
                        tokens.control_height(crate::tokens::ControlSize::Md) * 4.0
                    }))
                    .max_h(tokens.spacing(64.0))
                    .rounded_token(tokens, Radius::Md)
                    .border_1()
                    .border_color(colors.get(SemanticColor::Border))
                    .bg(colors.get(SemanticColor::SurfaceElevated))
                    .shadow_theme(theme, crate::tokens::ShadowLevel::Lg)
                    .p(tokens.spacing(1.0))
                    .child(content);
                let mut element = list_box(panel.into_any_element(), options.len(), false);
                if ctx.opacity < 0.999 {
                    element = div().opacity(ctx.opacity).child(element).into_any_element();
                }
                element
            },
        );
        let mut overlay_cfg = self.overlay;
        let mut dismiss_cfg = self.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut overlay_cfg, &mut dismiss_cfg);
        let on_open_layer: crate::components::overlay_layer::OpenChangeHandler =
            std::rc::Rc::new(move |open_now, _reason, window, cx| {
                if let Some(handler) = &on_open_change {
                    handler(open_now, window, cx);
                }
            });
        let exit_duration = motion_cfg
            .and_then(|(config, _trigger)| config.total_duration())
            .unwrap_or(std::time::Duration::from_millis(100));
        let layer = crate::components::overlay_layer::AnchoredLayer::new(
            trigger.into_any_element(),
            builder,
            overlay_cfg,
            dismiss_cfg,
            crate::overlay::OverlayKind::Menu,
            crate::components::overlay_layer::LayerMode::Anchored,
        )
        .controlled(Some(open), Some(on_open_layer))
        .trigger_mode(crate::components::overlay_layer::TriggerMode::Click)
        .trigger_focus(self.focus_handle.clone())
        .id_hint(Some(self.id.clone()))
        .theme(self.theme.clone())
        .stack_name("select")
        .exit_duration(exit_duration);
        let mut root = layer.into_any_element();
        if (self.on_mouse_enter.is_some() || self.on_mouse_leave.is_some()) && !self.disabled {
            root = crate::components::focus_watcher::wrap_hover_div(
                root.into_any_element(),
                Some((self.id.clone(), "hover").into()),
                self.on_mouse_enter.clone(),
                self.on_mouse_leave.clone(),
            )
            .into_any_element();
        }
        if let Some(handle) = &self.focus_handle
            && (self.on_focus.is_some() || self.on_blur.is_some())
        {
            root = crate::components::focus_watcher::wrap_focus_div(
                root.into_any_element(),
                Some((self.id.clone(), "focus").into()),
                handle.clone(),
                self.on_focus.clone(),
                self.on_blur.clone(),
            )
            .into_any_element();
        }
        let wrapped = match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger_div(
                (self.id.clone(), "tooltip").into(),
                self.theme.clone(),
                self.focus_handle.clone(),
                spec,
                root.into_any_element(),
            )
            .into_any_element(),
            None => root.into_any_element(),
        };
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = self.on_open_change.clone();
            let trigger_behavior =
                crate::interaction::OverlayTriggerBehavior::controlled(self.open)
                    .disabled(self.disabled);
            let trigger_peer = self.peer_id.clone();
            std::rc::Rc::new(move |action, _bounds, window, cx| {
                let Some(handler) = &handler else {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                };
                let mut behavior = trigger_behavior;
                let next = behavior.handle_action(action)?;
                if let Some(peer) = &trigger_peer {
                    crate::responsive::update_peer_state(window, peer, |peer| {
                        peer.open = next;
                    });
                }
                handler(next, window, cx);
                Ok(())
            })
        };
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                wrapped,
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}

impl SelectConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> SelectConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SelectConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for SelectConfig {
    fn merged(self, other: SelectConfig) -> SelectConfig {
        SelectConfig {
            placeholder: other.placeholder.or(self.placeholder),
            disabled: other.disabled.or(self.disabled),
            tooltip: other.tooltip.or(self.tooltip),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            overlay: other.overlay,
            dismiss: other.dismiss,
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

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{ParentElement, TestAppContext};
    use std::cell::RefCell;
    use std::rc::Rc;

    struct Root {
        pub(super) state: Rc<RefCell<(Option<&'static str>, bool)>>,
    }

    impl gpui::Render for Root {
        fn render(
            &mut self,
            _window: &mut Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let (value, open) = *self.state.borrow();
            let state = self.state.clone();
            let state_open = self.state.clone();
            let weak_change = cx.entity().downgrade();
            let weak_open = cx.entity().downgrade();
            div().size_full().child(
                Select::new("fruit", value)
                    .option("apple", "Apple")
                    .option("pear", "Pear")
                    .open(open)
                    .on_change(move |value, _window, cx| {
                        state.borrow_mut().0 = Some(value);
                        let _ = weak_change.update(cx, |_root, cx| cx.notify());
                    })
                    .on_open_change(move |open, _window, cx| {
                        state_open.borrow_mut().1 = open;
                        let _ = weak_open.update(cx, |_root, cx| cx.notify());
                    }),
            )
        }
    }

    #[gpui::test]
    fn trigger_opens_and_option_selects(cx: &mut TestAppContext) {
        let state = Rc::new(RefCell::new((None, false)));
        let (_root, cx) = cx.add_window_view(|_window, _cx| Root {
            state: state.clone(),
        });
        // Open the dropdown via its trigger.
        cx.simulate_click(
            gpui::point(gpui::px(30.0), gpui::px(18.0)),
            gpui::Modifiers::default(),
        );
        assert!(state.borrow().1, "trigger should request open");
        // Force open state through the controlled value, then click the
        // second option row (below the trigger).
        state.borrow_mut().1 = true;
        cx.run_until_parked();
        cx.simulate_click(
            gpui::point(gpui::px(30.0), gpui::px(90.0)),
            gpui::Modifiers::default(),
        );
        assert_eq!(state.borrow().0, Some("pear"));
        assert!(!state.borrow().1, "selection should close the panel");
    }
}
