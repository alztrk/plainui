//! core_render (split from `button.rs`; see the parent module docs).

use crate::components::spinner::Spinner;
use crate::connected::{ConnectedGeometry, GroupPosition};
use crate::styling::TokenStyleExt;
use crate::theme::Theme;
use crate::tokens::TextSize;
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div,
};

use super::core_types::*;

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // shared core for the whole button family
pub(super) fn render_button_core(params: CoreParams) -> Stateful<Div> {
    let theme = &params.theme;
    let tokens = &theme.tokens;
    let colors = &theme.colors;
    let mut resolved = resolve(theme, params.variant);
    if params.selected {
        resolved.background = colors.primary;
        resolved.foreground = colors.primary_foreground;
        resolved.border = transparent();
        resolved.gradient_from = None;
        resolved.hover = colors.hover_over(colors.primary);
        resolved.active = colors.pressed_over(colors.primary);
        resolved.hover_foreground = resolved.foreground;
        resolved.active_foreground = resolved.foreground;
    }
    if params.disabled {
        resolved.background = colors.disabled;
        resolved.foreground = colors.disabled_foreground;
        resolved.border = colors.border;
        resolved.gradient_from = None;
        resolved.hover = colors.disabled;
        resolved.active = colors.disabled;
        resolved.hover_foreground = resolved.foreground;
        resolved.active_foreground = resolved.foreground;
    }
    let ov = params.style_override;
    if let Some(bg) = ov.background {
        resolved.background = bg;
    }
    if let Some(fg) = ov.foreground {
        resolved.foreground = fg;
        // A caller-pinned foreground wins on hover/active too;
        // otherwise a custom fg could be washed by the overlay.
        if ov.hover_background.is_none() {
            resolved.hover_foreground = fg;
        }
        if ov.active_background.is_none() {
            resolved.active_foreground = fg;
        }
    }
    if let Some(border) = ov.border_color {
        resolved.border = border;
    }
    if let Some(hover) = ov.hover_background {
        resolved.hover = hover;
    }
    if let Some(active) = ov.active_background {
        resolved.active = active;
    }

    let height = tokens.control_height(params.size.control_size());
    let radius = params
        .radius_override
        .map_or_else(|| tokens.radius(params.size.radius()), |r| tokens.radius(r));
    let icon_px = button_icon_px(params.size, tokens);

    // Structural variant: icon placement + alignment are
    // real composition changes (row vs column, child order).
    let columnar = matches!(
        params.structure.icon_position,
        IconPosition::Above | IconPosition::Below
    );
    let mut row = div()
        .flex()
        .items_center()
        .justify_center()
        .gap(tokens.spacing(if params.size == ButtonSize::Xs {
            1.0
        } else {
            2.0
        }));
    if columnar {
        row = row.flex_col();
    }
    let icon_slot = |content: AnyElement| {
        div()
            .size(icon_px)
            .flex()
            .items_center()
            .justify_center()
            .child(content)
            .into_any_element()
    };
    let leading_content: Option<AnyElement> = if params.loading {
        Some(match params.loading_indicator {
            Some(indicator) => indicator,
            None => Spinner::with_element_id((params.id.clone(), "loading").into())
                .theme(theme.clone())
                .size(icon_px)
                .color(resolved.foreground)
                .into_any_element(),
        })
    } else {
        params.leading
    };
    let leading_el = leading_content.map(icon_slot);
    let trailing_el = params.trailing.map(icon_slot);
    match params.structure.icon_position {
        IconPosition::Leading | IconPosition::Above => {
            row = row
                .children(leading_el)
                .child(params.main)
                .children(trailing_el);
        }
        IconPosition::Trailing | IconPosition::Below => {
            row = row
                .child(params.main)
                .children(leading_el)
                .children(trailing_el);
        }
    }

    let mut element = div()
        .id(params.id.clone())
        .flex()
        .items_center()
        .px(tokens.spacing(
            params
                .padding_steps_override
                .unwrap_or_else(|| params.size.padding_steps()),
        ))
        .text_size(tokens.font_size(params.size.font_size()))
        .font_weight(crate::tokens::Weight::Medium.to_gpui())
        .text_color(resolved.foreground)
        .border_1()
        .border_color(resolved.border)
        .cursor(match params.cursor {
            Some(cursor) if !params.disabled => cursor,
            _ if params.disabled => CursorStyle::OperationNotAllowed,
            _ => CursorStyle::PointingHand,
        })
        .child(row);
    element = if columnar {
        element.min_h(height)
    } else {
        element.h(height)
    };
    element = match params.structure.content_alignment {
        ContentAlignment::Start => element.justify_start(),
        ContentAlignment::Center => element.justify_center(),
        ContentAlignment::End => element.justify_end(),
    };

    // Background: gradient, solid, or elevation shadow.
    if let Some(to) = resolved.gradient_from {
        element = element.bg(gpui::linear_gradient(
            90.0,
            gpui::linear_color_stop(resolved.background, 0.0),
            gpui::linear_color_stop(to, 1.0),
        ));
    } else {
        element = element.bg(resolved.background);
    }
    if params.variant == ButtonVariant::Elevated && !params.disabled {
        element = element.shadow(tokens.shadow(crate::tokens::ShadowLevel::Md, colors.shadow));
    }

    // Connected-group geometry (shared outer shape): junction
    // corners square, one shared border via a -1px leading
    // overlap. Computed here, applied AFTER plain_style below so
    // user styles/effects cannot round the junction away.
    let connected = ConnectedGeometry::new(
        radius,
        match params.join {
            Join::None => GroupPosition::Single,
            Join::First => GroupPosition::First,
            Join::Middle => GroupPosition::Middle,
            Join::Last => GroupPosition::Last,
        },
        params.group_orientation,
    );

    if params.full_width {
        element = element.w_full();
    }

    let interactive = !params.disabled && !params.loading;
    if interactive {
        let hover_bg = resolved.hover;
        let active_bg = resolved.active;
        let hover_text = resolved.hover_foreground;
        let active_text = resolved.active_foreground;
        let hover_plain = params.hover_plain_style;
        let active_plain = params.active_plain_style;
        let theme_hover = theme.clone();
        let theme_active = theme.clone();
        element = element
            .hover(move |style| {
                let style = style.bg(hover_bg).text_color(hover_text);
                if hover_plain.is_empty() {
                    style
                } else {
                    hover_plain.apply(style, &theme_hover)
                }
            })
            .active(move |style| {
                let style = style.bg(active_bg).text_color(active_text);
                if active_plain.is_empty() {
                    style
                } else {
                    active_plain.apply(style, &theme_active)
                }
            });
    }

    // Focus fallback (Chip-remove/Alert-close precedent): with no
    // explicit handle, GPUI derives/persists an internal handle
    // keyed by the element id for `.focusable()` divs, so every
    // enabled button is a tab stop with a visible ring. Disabled
    // buttons without a handle stay unfocusable.
    let focus_enabled = params.focus_handle.is_some() || !params.disabled;
    if focus_enabled {
        if let Some(handle) = &params.focus_handle {
            element = element.track_focus(handle).tab_stop(true);
        } else {
            element = element.focusable().tab_stop(true);
        }
        let ring = colors.focus_ring;
        if let Some(handler) = &params.on_key_down {
            let handler = handler.clone();
            element = element.on_key_down(move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        if let Some(handler) = &params.on_key_up {
            let handler = handler.clone();
            element = element.on_key_up(move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        let focus_plain = params.focus_plain_style;
        let theme_focus = theme.clone();
        element = element.focus(move |style| {
            // border_2: a flush 1px recolor is too faint on
            // Solid/Ghost transparent borders.
            let style = style.border_color(ring).border_2();
            if focus_plain.is_empty() {
                style
            } else {
                focus_plain.apply(style, &theme_focus)
            }
        });
    }

    element = params.plain_style.apply(element, theme);

    // Re-assert junction geometry last (plain_style may carry a
    // uniform radius): inner corners stay square, shared border
    // stays exactly one border width.
    connected.apply(element.style());

    if let Some(customize) = &params.customize {
        element = customize(element);
    }

    if interactive {
        if let Some(handler) = &params.on_mouse_down {
            let handler = handler.clone();
            element = element.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        if let Some(handler) = &params.on_mouse_up {
            let handler = handler.clone();
            element = element.on_mouse_up(MouseButton::Left, move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        if let Some(handler) = &params.on_mouse_up_out {
            let handler = handler.clone();
            element = element.on_mouse_up_out(MouseButton::Left, move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        if params.on_hover.is_some()
            || params.on_mouse_enter.is_some()
            || params.on_mouse_leave.is_some()
            || params.peer_id.is_some()
        {
            let hover_handler = params.on_hover.clone();
            let enter_handler = params.on_mouse_enter.clone();
            let leave_handler = params.on_mouse_leave.clone();
            let hover_peer = params.peer_id.clone();
            let hover_disabled = params.disabled;
            let hover_loading = params.loading;
            element = element.on_hover(move |hovered, window, cx| {
                if let Some(peer) = &hover_peer {
                    crate::responsive::update_peer_state(window, peer, |peer| {
                        peer.hovered = *hovered;
                        peer.disabled = hover_disabled;
                        peer.loading = hover_loading;
                    });
                }
                if *hovered {
                    if let Some(handler) = &enter_handler {
                        handler(window, cx);
                    }
                    if let Some(handler) = &hover_handler {
                        handler(hovered, window, cx);
                    }
                } else {
                    if let Some(handler) = &leave_handler {
                        handler(window, cx);
                    }
                    if let Some(handler) = &hover_handler {
                        handler(hovered, window, cx);
                    }
                }
            });
        }
        if let Some(handler) = &params.on_mouse_move {
            let handler = handler.clone();
            element = element.on_mouse_move(move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        {
            // Shared pressable gate: disabled/loading block every
            // activation path through one decision.
            let mut pressable = crate::interaction::PressableBehavior::new();
            pressable.set_disabled(params.disabled);
            pressable.set_loading(params.loading && params.behavior.loading_blocks_activation);
            if let (Some(single), Some(double)) = (&params.on_click, &params.on_double_click) {
                let single = single.clone();
                let double = double.clone();
                element = element.on_click(move |event, window, cx| {
                    let mut behavior = pressable;
                    if behavior
                        .handle_action(crate::semantic_actions::SemanticAction::Invoke)
                        .is_ok()
                    {
                        match event {
                            ClickEvent::Mouse(mouse) if mouse.up.click_count >= 2 => {
                                double(event, window, cx);
                            }
                            _ => single(event, window, cx),
                        }
                    }
                });
            } else if let Some(single) = &params.on_click {
                let single = single.clone();
                element = element.on_click(move |event, window, cx| {
                    let mut behavior = pressable;
                    if behavior
                        .handle_action(crate::semantic_actions::SemanticAction::Invoke)
                        .is_ok()
                    {
                        single(event, window, cx);
                    }
                });
            }
        }
    }

    if let Some(handle) = &params.focus_handle
        && (params.on_focus.is_some() || params.on_blur.is_some() || params.peer_id.is_some())
    {
        let focus_peer = params.peer_id.clone();
        let on_focus = match (&params.on_focus, &focus_peer) {
            (Some(handler), Some(peer)) => {
                let handler = handler.clone();
                let peer = peer.clone();
                Some(std::rc::Rc::new(move |window: &mut Window, cx: &mut App| {
                    crate::responsive::update_peer_state(window, &peer, |peer| {
                        peer.focused = true;
                        peer.focus_visible = true;
                    });
                    handler(window, cx);
                })
                    as crate::components::focus_watcher::FocusHandler)
            }
            (Some(handler), None) => Some(handler.clone()),
            (None, Some(peer)) => {
                let peer = peer.clone();
                Some(std::rc::Rc::new(move |window: &mut Window, _cx: &mut App| {
                    crate::responsive::update_peer_state(window, &peer, |peer| {
                        peer.focused = true;
                        peer.focus_visible = true;
                    });
                })
                    as crate::components::focus_watcher::FocusHandler)
            }
            (None, None) => None,
        };
        let blur_peer = params.peer_id.clone();
        let on_blur = match (&params.on_blur, &blur_peer) {
            (Some(handler), Some(peer)) => {
                let handler = handler.clone();
                let peer = peer.clone();
                Some(std::rc::Rc::new(move |window: &mut Window, cx: &mut App| {
                    crate::responsive::update_peer_state(window, &peer, |peer| {
                        peer.focused = false;
                        peer.focus_visible = false;
                    });
                    handler(window, cx);
                })
                    as crate::components::focus_watcher::FocusHandler)
            }
            (Some(handler), None) => Some(handler.clone()),
            (None, Some(peer)) => {
                let peer = peer.clone();
                Some(std::rc::Rc::new(move |window: &mut Window, _cx: &mut App| {
                    crate::responsive::update_peer_state(window, &peer, |peer| {
                        peer.focused = false;
                        peer.focus_visible = false;
                    });
                })
                    as crate::components::focus_watcher::FocusHandler)
            }
            (None, None) => None,
        };
        let watcher = crate::components::focus_watcher::FocusWatcher::new(
            element.into_any_element(),
            handle.clone(),
            Some((params.id.clone(), "focus").into()),
            on_focus,
            on_blur,
        );
        let focus_root_id: ElementId = (params.id.clone(), "focus-root").into();
        element = <Div as gpui::InteractiveElement>::id(div(), focus_root_id).child(watcher);
    }

    element
}

pub(super) fn foreground_role(
    role: crate::semantic::SemanticColor,
) -> crate::semantic::SemanticColor {
    #[allow(clippy::enum_glob_use)]
    use crate::semantic::SemanticColor::*;
    match role {
        Primary => PrimaryForeground,
        Secondary => SecondaryForeground,
        Accent => AccentForeground,
        Destructive => DestructiveForeground,
        Success => SuccessForeground,
        Warning => WarningForeground,
        Info => InfoForeground,
        Muted => MutedForeground,
        Surface => SurfaceForeground,
        SurfaceElevated => SurfaceElevatedForeground,
        Selection => SelectionForeground,
        Input => InputForeground,
        Disabled => DisabledForeground,
        other => {
            let _ = other;
            Foreground
        }
    }
}

pub(super) fn label_element(
    theme: &Theme,
    text: gpui::SharedString,
    variant: ButtonVariant,
) -> AnyElement {
    let mut label = div()
        .typography_token(
            &theme.tokens,
            TextSize::Base,
            crate::tokens::Weight::Medium,
            crate::tokens::LineHeight::Snug,
        )
        .child(text);
    if variant == ButtonVariant::Link {
        label = label.underline();
    }
    label.into_any_element()
}
