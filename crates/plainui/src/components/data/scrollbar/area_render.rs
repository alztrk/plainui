//! area_render (split from `scrollbar.rs`; see the parent module docs).

use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, Div, Element as GpuiElement, ElementId, InteractiveElement, IntoElement,
    ParentElement, Pixels, StatefulInteractiveElement, Styled, div, px,
};

use super::area::*;
use super::core::*;
use super::driver::*;

impl IntoElement for ScrollArea {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        // Accessibility: scroll-state registration (dynamic) +
        // semantic ScrollTo/ScrollIntoView handler on the real
        // ScrollHandle (shared with the visible scrollbars).
        let scroll_info = self.accessibility.clone();
        let dynamic_handle = self.handle.clone();
        let semantic_handle = self.handle.clone();
        // Config defaults fill in behaviour the builder left unset.
        let mut effective_behavior = self.behavior;
        {
            let defaults = crate::config::current().scrollbar;
            if !effective_behavior.smooth {
                if let Some(smooth) = defaults.smooth_scroll {
                    effective_behavior.smooth = smooth;
                }
            }
            if effective_behavior.snap.is_none() {
                if let Some(interval) = defaults.snap_interval {
                    effective_behavior.snap = Some(ScrollSnapConfig {
                        interval: Some(px(interval)),
                        align: defaults.snap_align.unwrap_or_default(),
                        ..ScrollSnapConfig::default()
                    });
                }
            }
            if self.behavior.duration_ms == 240 {
                if let Some(duration) = defaults.scroll_duration_ms {
                    effective_behavior.duration_ms = duration;
                }
            }
        }
        // Config scroll-padding/overscroll defaults fill in
        // builder-unset (zero/auto) fields.
        let mut effective_padding = self.scroll_padding;
        {
            let defaults = crate::config::current().scrollbar;
            if effective_padding.top == 0.0 {
                if let Some(v) = defaults.scroll_padding_top {
                    effective_padding.top = v;
                }
            }
            if effective_padding.right == 0.0 {
                if let Some(v) = defaults.scroll_padding_right {
                    effective_padding.right = v;
                }
            }
            if effective_padding.bottom == 0.0 {
                if let Some(v) = defaults.scroll_padding_bottom {
                    effective_padding.bottom = v;
                }
            }
            if effective_padding.left == 0.0 {
                if let Some(v) = defaults.scroll_padding_left {
                    effective_padding.left = v;
                }
            }
        }
        let effective_overscroll_x = if self.overscroll_x == OverscrollBehavior::Auto {
            crate::config::current()
                .scrollbar
                .overscroll_x
                .unwrap_or(OverscrollBehavior::Auto)
        } else {
            self.overscroll_x
        };
        let effective_overscroll_y = if self.overscroll_y == OverscrollBehavior::Auto {
            crate::config::current()
                .scrollbar
                .overscroll_y
                .unwrap_or(OverscrollBehavior::Auto)
        } else {
            self.overscroll_y
        };
        let scroll_behavior = effective_behavior;
        let scroll_padding = effective_padding;
        let scroll_area_id = self.id.clone();
        let scroll_orientation = self.orientation;
        let wrap_root = move |root: Div| -> AnyElement {
            let dynamic_handle = dynamic_handle.clone();
            crate::accessibility::AccessibleElement::with_dynamic(
                root.into_any_element(),
                scroll_info.clone(),
                None,
                move |info, _window, _cx| {
                    let offset = dynamic_handle.offset();
                    let max_offset = dynamic_handle.max_offset();
                    let viewport = dynamic_handle.bounds();
                    info.scroll_offset_x = Some(f64::from(-f32::from(offset.x)));
                    info.scroll_offset_y = Some(f64::from(-f32::from(offset.y)));
                    info.scroll_viewport_width = Some(f64::from(f32::from(viewport.size.width)));
                    info.scroll_viewport_height = Some(f64::from(f32::from(viewport.size.height)));
                    info.scroll_content_width = Some(
                        f64::from(f32::from(viewport.size.width))
                            + f64::from(f32::from(max_offset.width)),
                    );
                    info.scroll_content_height = Some(
                        f64::from(f32::from(viewport.size.height))
                            + f64::from(f32::from(max_offset.height)),
                    );
                },
            )
            .semantic_action(move |action, container_bounds, window, _cx| {
                use crate::semantic_actions::{ActionError, SemanticAction};
                let handle = &semantic_handle;
                let current = handle.offset();
                let max_offset = handle.max_offset();
                match action {
                    SemanticAction::ScrollTo {
                        horizontal_percent,
                        vertical_percent,
                    } => {
                        let new_x = match horizontal_percent {
                            Some(percent) => px((-(percent.clamp(0.0, 100.0) / 100.0)
                                * f64::from(f32::from(max_offset.width)))
                                as f32),
                            None => current.x,
                        };
                        let new_y = match vertical_percent {
                            Some(percent) => px((-(percent.clamp(0.0, 100.0) / 100.0)
                                * f64::from(f32::from(max_offset.height)))
                                as f32),
                            None => current.y,
                        };
                        apply_scroll_target(
                            window,
                            &scroll_area_id,
                            handle,
                            scroll_behavior,
                            scroll_orientation,
                            gpui::point(new_x, new_y),
                        );
                        Ok(())
                    }
                    SemanticAction::ScrollIntoView {
                        target_automation_id,
                    } => {
                        // Dispatched to the container with the item's
                        // automation id (UIA ScrollItem): reveal the
                        // item's current bounds inside the viewport.
                        let Some(target_id) = target_automation_id else {
                            return Err(ActionError::Unsupported);
                        };
                        let window_id = window.window_handle().window_id();
                        let tree = crate::accessibility::accessibility_tree(window_id);
                        let Some(child) = tree
                            .iter()
                            .find(|node| crate::accessibility::path_key(&node.path) == target_id)
                        else {
                            return Err(ActionError::NotRegistered);
                        };
                        let child_bounds = child.bounds;
                        let viewport = handle.bounds();
                        let mut offset_x = -f32::from(current.x);
                        let mut offset_y = -f32::from(current.y);
                        let child_left =
                            f32::from(child_bounds.origin.x - container_bounds.origin.x) + offset_x;
                        let child_top =
                            f32::from(child_bounds.origin.y - container_bounds.origin.y) + offset_y;
                        let child_right = child_left + f32::from(child_bounds.size.width);
                        let child_bottom = child_top + f32::from(child_bounds.size.height);
                        let view_w = f32::from(viewport.size.width);
                        let view_h = f32::from(viewport.size.height);
                        // Scroll padding shrinks the effective
                        // viewport for reveal purposes.
                        if child_left - scroll_padding.left < offset_x {
                            offset_x = child_left - scroll_padding.left;
                        } else if child_right + scroll_padding.right > offset_x + view_w {
                            offset_x = child_right + scroll_padding.right - view_w;
                        }
                        if child_top - scroll_padding.top < offset_y {
                            offset_y = child_top - scroll_padding.top;
                        } else if child_bottom + scroll_padding.bottom > offset_y + view_h {
                            offset_y = child_bottom + scroll_padding.bottom - view_h;
                        }
                        let new_x = (-offset_x).clamp(-f32::from(max_offset.width), 0.0);
                        let new_y = (-offset_y).clamp(-f32::from(max_offset.height), 0.0);
                        apply_scroll_target(
                            window,
                            &scroll_area_id,
                            handle,
                            scroll_behavior,
                            scroll_orientation,
                            gpui::point(px(new_x), px(new_y)),
                        );
                        Ok(())
                    }
                    _ => Err(ActionError::Unsupported),
                }
            })
            .into_any_element()
        };
        let effective_visibility = if self.visibility == ScrollbarVisibility::Auto {
            crate::config::current()
                .scrollbar
                .visibility
                .unwrap_or(ScrollbarVisibility::Auto)
        } else {
            self.visibility
        };
        let effective_style = if self.style == ScrollbarStyle::Classic {
            crate::config::current()
                .scrollbar
                .style
                .unwrap_or(ScrollbarStyle::Classic)
        } else {
            self.style
        };
        let show_vertical = effective_visibility != ScrollbarVisibility::Hidden;
        let show_horizontal = effective_visibility != ScrollbarVisibility::Hidden;
        let content = self.content.unwrap_or_else(|| div().into_any_element());
        let mut viewport = div()
            .id((self.id.clone(), "viewport"))
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0));
        viewport = match self.orientation {
            ScrollOrientation::Vertical | ScrollOrientation::Both => viewport.overflow_y_scroll(),
            ScrollOrientation::Horizontal => viewport,
        };
        viewport = match self.orientation {
            ScrollOrientation::Horizontal | ScrollOrientation::Both => viewport.overflow_x_scroll(),
            ScrollOrientation::Vertical => viewport,
        };
        viewport = viewport.track_scroll(&self.handle).child(content);
        if let Some(focus_handle) = &self.focus_handle {
            let key_handle = self.handle.clone();
            let key_orientation = self.orientation;
            viewport = viewport
                .track_focus(focus_handle)
                .tab_stop(true)
                .on_key_down(move |event, _window, _cx| {
                    let offset = key_handle.offset();
                    let max_offset = key_handle.max_offset();
                    let bounds = key_handle.bounds();
                    let line = 40.0_f32;
                    let (dx, dy) = match event.keystroke.key.as_str() {
                        "down" => (0.0, -line),
                        "up" => (0.0, line),
                        "right" => (-line, 0.0),
                        "left" => (line, 0.0),
                        "pagedown" => (0.0, -f32::from(bounds.size.height)),
                        "pageup" => (0.0, f32::from(bounds.size.height)),
                        "home" => (0.0, f32::from(-offset.y) /* to 0 below */),
                        "end" => (0.0, -f32::from(max_offset.height) - f32::from(offset.y)),
                        _ => (0.0, 0.0),
                    };
                    let scroll_x = matches!(
                        key_orientation,
                        ScrollOrientation::Horizontal | ScrollOrientation::Both
                    );
                    let scroll_y = matches!(
                        key_orientation,
                        ScrollOrientation::Vertical | ScrollOrientation::Both
                    );
                    let new_x = if scroll_x {
                        (f32::from(offset.x) + dx).clamp(-f32::from(max_offset.width), 0.0)
                    } else {
                        f32::from(offset.x)
                    };
                    let new_y = if scroll_y {
                        (f32::from(offset.y) + dy).clamp(-f32::from(max_offset.height), 0.0)
                    } else {
                        f32::from(offset.y)
                    };
                    if new_x != f32::from(offset.x) || new_y != f32::from(offset.y) {
                        key_handle.set_offset(gpui::point(px(new_x), px(new_y)));
                    }
                });
        }
        if effective_overscroll_x != OverscrollBehavior::Auto
            || effective_overscroll_y != OverscrollBehavior::Auto
        {
            let wheel_handle = self.handle.clone();
            let overscroll_x = effective_overscroll_x;
            let overscroll_y = effective_overscroll_y;
            viewport = viewport.on_scroll_wheel(move |event, window, cx| {
                let delta = event.delta.pixel_delta(window.line_height());
                let offset = wheel_handle.offset();
                let max_offset = wheel_handle.max_offset();
                let mut stop = false;
                if overscroll_y != OverscrollBehavior::Auto {
                    if delta.y < px(0.0)
                        && -f32::from(offset.y) >= f32::from(max_offset.height) - 0.5
                    {
                        stop = true;
                    }
                    if delta.y > px(0.0) && offset.y >= px(0.0) {
                        stop = true;
                    }
                    if overscroll_y == OverscrollBehavior::None
                        && (delta.y < px(0.0) || delta.y > px(0.0))
                    {
                        stop = true;
                    }
                }
                if overscroll_x != OverscrollBehavior::Auto {
                    if delta.x < px(0.0)
                        && -f32::from(offset.x) >= f32::from(max_offset.width) - 0.5
                    {
                        stop = true;
                    }
                    if delta.x > px(0.0) && offset.x >= px(0.0) {
                        stop = true;
                    }
                    if overscroll_x == OverscrollBehavior::None
                        && (delta.x < px(0.0) || delta.x > px(0.0))
                    {
                        stop = true;
                    }
                }
                if stop {
                    cx.stop_propagation();
                }
            });
        }
        // The driver always wraps the viewport: with behaviour
        // defaults it only tracks/publishes scroll state (used by
        // sticky positioning); smooth/snap tick only when enabled.
        let viewport_el: AnyElement = ScrollDriver {
            child: viewport.into_any_element(),
            id: self.id.clone(),
            handle: self.handle.clone(),
            behavior: effective_behavior,
            orientation: self.orientation,
            padding: effective_padding,
        }
        .into_any_element();
        let vbar = |id: ElementId, theme: &Theme, thickness: Option<Pixels>| {
            let mut bar = Scrollbar::vertical(id, self.handle.clone())
                .theme(theme.clone())
                .visibility(effective_visibility);
            if let Some(thickness) = thickness {
                bar = bar.thickness(thickness);
            }
            bar
        };
        let hbar = |id: ElementId, theme: &Theme, thickness: Option<Pixels>| {
            let mut bar = Scrollbar::horizontal(id, self.handle.clone())
                .theme(theme.clone())
                .visibility(effective_visibility);
            if let Some(thickness) = thickness {
                bar = bar.thickness(thickness);
            }
            bar
        };
        if effective_style == ScrollbarStyle::Overlay {
            let thickness = self.thickness.unwrap_or_else(|| theme.tokens.spacing(2.0));
            let mut stack = div()
                .relative()
                .flex_1()
                .min_w(px(0.0))
                .min_h(px(0.0))
                .child(div().absolute().inset_0().child(viewport_el));
            if self.orientation != ScrollOrientation::Horizontal && show_vertical {
                stack = stack.child(
                    div()
                        .absolute()
                        .right_0()
                        .top_0()
                        .bottom_0()
                        .w(thickness)
                        .child(vbar(
                            (self.id.clone(), "vbar").into(),
                            &theme,
                            self.thickness,
                        )),
                );
            }
            if self.orientation != ScrollOrientation::Vertical && show_horizontal {
                stack = stack.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(thickness)
                        .child(hbar(
                            (self.id.clone(), "hbar").into(),
                            &theme,
                            self.thickness,
                        )),
                );
            }
            let mut root = div().relative().flex().flex_col().child(stack);
            if let Some(width) = self.max_width {
                root = root.w(width);
            } else {
                root = root.w_full();
            }
            if let Some(height) = self.max_height {
                root = root.h(height);
            } else {
                // Definite height chain: without this the viewport
                // grows to content height, max_offset stays 0, and
                // Auto/AutoHide bars never appear in bounded parents.
                root = root.h_full().min_h(px(0.0));
            }
            return wrap_root(root);
        }
        let mut root = div().flex().flex_col().min_h(px(0.0));
        if let Some(width) = self.max_width {
            root = root.w(width);
        } else {
            root = root.w_full();
        }
        if let Some(height) = self.max_height {
            root = root.h(height);
        } else {
            // Definite height chain (see overlay branch): bounded
            // parents constrain the viewport so overflow (and thus
            // the scrollbar) can actually occur.
            root = root.h_full();
        }
        let both = self.orientation == ScrollOrientation::Both;
        let vertical_only = self.orientation == ScrollOrientation::Vertical;
        let horizontal_only = self.orientation == ScrollOrientation::Horizontal;
        if horizontal_only {
            root = root.child(viewport_el).child(
                div()
                    .w_full()
                    .h(self.thickness.unwrap_or_else(|| theme.tokens.spacing(2.0)))
                    .child(hbar(
                        (self.id.clone(), "hbar").into(),
                        &theme,
                        self.thickness,
                    )),
            );
        } else if both {
            let mut row = div()
                .flex_1()
                .min_h(px(0.0))
                .flex()
                .flex_row()
                .child(viewport_el);
            if show_vertical {
                row = row.child(
                    div()
                        .w(self.thickness.unwrap_or_else(|| theme.tokens.spacing(2.0)))
                        .h_full()
                        .child(vbar(
                            (self.id.clone(), "vbar").into(),
                            &theme,
                            self.thickness,
                        )),
                );
            }
            root = root.child(row);
            if show_horizontal {
                root = root.child(
                    div()
                        .w_full()
                        .h(self.thickness.unwrap_or_else(|| theme.tokens.spacing(2.0)))
                        .child(hbar(
                            (self.id.clone(), "hbar").into(),
                            &theme,
                            self.thickness,
                        )),
                );
            }
        } else if vertical_only {
            root = root.flex().flex_row().child(viewport_el).child(
                div()
                    .w(self.thickness.unwrap_or_else(|| theme.tokens.spacing(2.0)))
                    .h_full()
                    .child(vbar(
                        (self.id.clone(), "vbar").into(),
                        &theme,
                        self.thickness,
                    )),
            );
        }
        wrap_root(root)
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    fn thumb_geometry_scales_and_clamps() {
        // No overflow: full-track thumb.
        let (pos, len) = thumb_geometry(100.0, 100.0, 0.0, 0.0, 24.0);
        assert_eq!(len, 100.0);
        assert_eq!(pos, 0.0);
        // 100 viewport of 400 content: 25% thumb.
        let (pos, len) = thumb_geometry(100.0, 100.0, 300.0, 0.0, 24.0);
        assert_eq!(len, 25.0);
        assert_eq!(pos, 0.0);
        let (pos, _len) = thumb_geometry(100.0, 100.0, 300.0, 300.0, 24.0);
        assert_eq!(pos, 75.0);
        let (pos, _len) = thumb_geometry(100.0, 100.0, 300.0, 150.0, 24.0);
        assert_eq!(pos, 37.5);
        // Minimum thumb length respected.
        let (_pos, len) = thumb_geometry(100.0, 10.0, 1000.0, 0.0, 30.0);
        assert_eq!(len, 30.0);
    }
}
