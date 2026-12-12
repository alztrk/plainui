//! area (split from `scrollbar.rs`; see the parent module docs).

use crate::theme::Theme;
use gpui::{AnyElement, ElementId, IntoElement, Pixels, ScrollHandle, px};

use super::core::*;

/// How a [`ScrollArea`] presents its scrollbars.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ScrollbarStyle {
    /// Classic: scrollbars occupy layout space beside/below the viewport.
    #[default]
    Classic,
    /// Overlay: scrollbars float over the viewport edges (absolute,
    /// no layout space consumed).
    Overlay,
}

/// Insets (logical px) kept clear at the scrollport edges for
/// scroll-into-view and snap alignment — distinct from content
/// padding.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollPadding {
    /// Top inset.
    pub top: f32,
    /// Right inset.
    pub right: f32,
    /// Bottom inset.
    pub bottom: f32,
    /// Left inset.
    pub left: f32,
}

impl ScrollPadding {
    /// Uniform padding on all sides.
    #[must_use]
    pub const fn all(value: f32) -> ScrollPadding {
        ScrollPadding {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Top inset builder.
    #[must_use]
    pub const fn top(mut self, value: f32) -> ScrollPadding {
        self.top = value.max(0.0);
        self
    }

    /// Bottom inset builder.
    #[must_use]
    pub const fn bottom(mut self, value: f32) -> ScrollPadding {
        self.bottom = value.max(0.0);
        self
    }

    /// Left inset builder.
    #[must_use]
    pub const fn left(mut self, value: f32) -> ScrollPadding {
        self.left = value.max(0.0);
        self
    }

    /// Right inset builder.
    #[must_use]
    pub const fn right(mut self, value: f32) -> ScrollPadding {
        self.right = value.max(0.0);
        self
    }
}

/// Per-target scroll margin (consumed by scroll-into-view
/// helpers; does not affect layout margins).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollMargin {
    /// Top margin.
    pub top: f32,
    /// Right margin.
    pub right: f32,
    /// Bottom margin.
    pub bottom: f32,
    /// Left margin.
    pub left: f32,
}

impl ScrollMargin {
    /// Uniform margin on all sides.
    #[must_use]
    pub const fn all(value: f32) -> ScrollMargin {
        ScrollMargin {
            top: value,
            right: value,
            bottom: value,
            left: value,
        }
    }

    /// Resolve from a [`Style`](crate::style::Style)'s scroll-margin
    /// fields (px values; percentages/units resolve to 0 — use px
    /// margins for programmatic reveal).
    #[must_use]
    pub fn from_style(style: &crate::style::Style) -> ScrollMargin {
        fn px_of(value: Option<crate::style::StyleLength>) -> f32 {
            match value {
                Some(crate::style::StyleLength::Px(p)) => f32::from(p),
                _ => 0.0,
            }
        }
        let ltr = crate::style::current_direction() == crate::style::StyleDirection::Ltr;
        let inline_start = if ltr {
            style.scroll_margin_inline_start
        } else {
            style.scroll_margin_inline_end
        };
        let inline_end = if ltr {
            style.scroll_margin_inline_end
        } else {
            style.scroll_margin_inline_start
        };
        ScrollMargin {
            top: px_of(style.scroll_margin_top.or(style.scroll_margin_block_start)),
            right: px_of(style.scroll_margin_right.or(inline_end)),
            bottom: px_of(style.scroll_margin_bottom.or(style.scroll_margin_block_end)),
            left: px_of(style.scroll_margin_left.or(inline_start)),
        }
    }
}

/// Scroll the item at `item_index` into view (minimal movement),
/// expanded by `margin`. No-op for unknown indices.
pub fn scroll_item_into_view(handle: &ScrollHandle, item_index: usize, margin: ScrollMargin) {
    let Some(bounds) = handle.bounds_for_item(item_index) else {
        return;
    };
    let viewport = handle.bounds();
    let offset = handle.offset();
    let max_offset = handle.max_offset();
    let mut ox = -f32::from(offset.x);
    let mut oy = -f32::from(offset.y);
    let content_left = f32::from(bounds.origin.x - viewport.origin.x) + ox;
    let content_top = f32::from(bounds.origin.y - viewport.origin.y) + oy;
    let content_right = content_left + f32::from(bounds.size.width);
    let content_bottom = content_top + f32::from(bounds.size.height);
    let view_w = f32::from(viewport.size.width);
    let view_h = f32::from(viewport.size.height);
    if content_left - margin.left < ox {
        ox = content_left - margin.left;
    } else if content_right + margin.right > ox + view_w {
        ox = content_right + margin.right - view_w;
    }
    if content_top - margin.top < oy {
        oy = content_top - margin.top;
    } else if content_bottom + margin.bottom > oy + view_h {
        oy = content_bottom + margin.bottom - view_h;
    }
    ox = ox.clamp(0.0, f32::from(max_offset.x));
    oy = oy.clamp(0.0, f32::from(max_offset.y));
    handle.set_offset(gpui::point(px(-ox), px(-oy)));
}

/// Overscroll/chaining policy at scroll boundaries.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum OverscrollBehavior {
    /// GPUI default: chaining follows platform behaviour.
    #[default]
    Auto,
    /// Stop propagation at the boundary in the scroll direction.
    Contain,
    /// Never propagate scroll gestures past this area.
    None,
}

/// Scrollable viewport with optional side scrollbars.
pub struct ScrollArea {
    pub(super) id: ElementId,
    pub(super) theme: Option<Theme>,
    pub(super) orientation: ScrollOrientation,
    pub(super) handle: std::cell::OnceCell<ScrollHandle>,
    pub(super) content: Option<AnyElement>,
    pub(super) items: Vec<AnyElement>,
    pub(super) max_width: Option<Pixels>,
    pub(super) max_height: Option<Pixels>,
    pub(super) thickness: Option<Pixels>,
    pub(super) visibility: ScrollbarVisibility,
    pub(super) style: ScrollbarStyle,
    pub(super) behavior: ScrollBehaviorConfig,
    pub(super) scroll_padding: ScrollPadding,
    pub(super) overscroll_x: OverscrollBehavior,
    pub(super) overscroll_y: OverscrollBehavior,
    pub(super) focus_handle: Option<gpui::FocusHandle>,
    pub(super) tab_focus: bool,
    pub(super) accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for ScrollArea {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScrollArea")
            .field("orientation", &self.orientation)
            .field("visibility", &self.visibility)
            .finish_non_exhaustive()
    }
}

impl ScrollArea {
    /// New vertical scroll area with its own [`ScrollHandle`].
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> ScrollArea {
        ScrollArea {
            id: id.into(),
            theme: None,
            orientation: ScrollOrientation::Vertical,
            handle: std::cell::OnceCell::new(),
            content: None,
            items: Vec::new(),
            max_width: None,
            max_height: None,
            thickness: None,
            visibility: ScrollbarVisibility::Auto,
            style: ScrollbarStyle::Classic,
            behavior: ScrollBehaviorConfig::default(),
            scroll_padding: ScrollPadding::default(),
            overscroll_x: OverscrollBehavior::Auto,
            overscroll_y: OverscrollBehavior::Auto,
            focus_handle: None,
            tab_focus: false,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        }
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ScrollArea {
        self.theme = Some(theme);
        self
    }

    /// Focus handle: makes the viewport keyboard-focusable.
    /// Arrow keys scroll by line, PageUp/PageDown by viewport,
    /// Home/End jump to the start/end (per orientation).
    #[must_use]
    pub fn focus_handle(mut self, handle: gpui::FocusHandle) -> ScrollArea {
        self.focus_handle = Some(handle);
        self
    }

    /// Opt-in tab focus without a caller-supplied handle: the
    /// viewport becomes a tab stop via an internal handle GPUI
    /// derives/persists from the viewport element id
    /// (`.focusable()`), with the same arrow/Page/Home/End
    /// keyboard scrolling as [`ScrollArea::focus_handle`].
    /// An explicit `.focus_handle(..)` (if also set) wins and
    /// additionally enables semantic `Focus` dispatch. Default
    /// `false`: no tab stop, exactly as before.
    #[must_use]
    pub fn tab_focus(mut self, focus: bool) -> ScrollArea {
        self.tab_focus = focus;
        self
    }

    /// Scroll vertically (default).
    #[must_use]
    pub fn vertical(mut self) -> ScrollArea {
        self.orientation = ScrollOrientation::Vertical;
        self
    }

    /// Scroll horizontally.
    #[must_use]
    pub fn horizontal(mut self) -> ScrollArea {
        self.orientation = ScrollOrientation::Horizontal;
        self
    }

    /// Scroll on both axes.
    #[must_use]
    pub fn both(mut self) -> ScrollArea {
        self.orientation = ScrollOrientation::Both;
        self
    }

    /// Use an existing scroll handle (shared control/scrolling).
    #[must_use]
    pub fn scroll_handle(mut self, handle: ScrollHandle) -> ScrollArea {
        self.handle = handle.into();
        self
    }

    /// The scroll handle backing this area (for programmatic control).
    #[must_use]
    pub fn handle(&self) -> ScrollHandle {
        self.handle.get_or_init(ScrollHandle::new).clone()
    }

    /// Content element.
    #[must_use]
    pub fn child(mut self, content: impl IntoElement) -> ScrollArea {
        self.content = Some(content.into_any_element());
        self
    }

    /// Multiple direct scroll children (preserves child indices for
    /// [`ScrollHandle::scroll_to_top_of_item`]).
    #[must_use]
    pub fn children<I, E>(mut self, items: I) -> ScrollArea
    where
        I: IntoIterator<Item = E>,
        E: IntoElement,
    {
        self.items
            .extend(items.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// Maximum width (defaults to filling the parent).
    #[must_use]
    pub fn max_width(mut self, width: Pixels) -> ScrollArea {
        self.max_width = Some(width);
        self
    }

    /// Maximum height (defaults to filling the parent).
    #[must_use]
    pub fn max_height(mut self, height: Pixels) -> ScrollArea {
        self.max_height = Some(height);
        self
    }

    /// Scrollbar thickness override.
    #[must_use]
    pub fn thickness(mut self, thickness: Pixels) -> ScrollArea {
        self.thickness = Some(thickness);
        self
    }

    /// Scrollbar presentation: classic (layout space) or overlay
    /// (floating over the viewport edges).
    #[must_use]
    pub fn scrollbar_style(mut self, style: ScrollbarStyle) -> ScrollArea {
        self.style = style;
        self
    }

    /// Scrollbar visibility (`Auto` default: only when overflowing).
    #[must_use]
    pub fn scrollbar_visibility(mut self, visibility: ScrollbarVisibility) -> ScrollArea {
        self.visibility = visibility;
        self
    }

    /// Scroll behaviour (smooth programmatic scrolling + snapping).
    #[must_use]
    pub fn scroll_behavior(mut self, behavior: ScrollBehaviorConfig) -> ScrollArea {
        self.behavior = behavior;
        self
    }

    /// Animate programmatic scrolls instead of jumping instantly.
    #[must_use]
    pub fn smooth_scroll(mut self, smooth: bool) -> ScrollArea {
        self.behavior.smooth = smooth;
        self
    }

    /// Snap the resting scroll offset to periodic points after
    /// scrolling activity (wheel, drag, or programmatic).
    #[must_use]
    pub fn scroll_snap(mut self, snap: ScrollSnapConfig) -> ScrollArea {
        self.behavior.snap = Some(snap);
        self
    }

    /// Scrollport insets kept clear for scroll-into-view and
    /// snap alignment (distinct from content padding).
    #[must_use]
    pub fn scroll_padding(mut self, padding: ScrollPadding) -> ScrollArea {
        self.scroll_padding = padding;
        self
    }

    /// Overscroll policy for both axes.
    #[must_use]
    pub fn overscroll(mut self, behavior: OverscrollBehavior) -> ScrollArea {
        self.overscroll_x = behavior;
        self.overscroll_y = behavior;
        self
    }

    /// Overscroll policy for the horizontal axis.
    #[must_use]
    pub fn overscroll_x(mut self, behavior: OverscrollBehavior) -> ScrollArea {
        self.overscroll_x = behavior;
        self
    }

    /// Overscroll policy for the vertical axis.
    #[must_use]
    pub fn overscroll_y(mut self, behavior: OverscrollBehavior) -> ScrollArea {
        self.overscroll_y = behavior;
        self
    }

    /// Accessibility semantics (the container registers scroll
    /// state for UIA Scroll/ScrollItem patterns).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> ScrollArea {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name for the scroll container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> ScrollArea {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Apply a reusable [`ScrollbarConfig`] (set fields win;
    /// `style` maps to [`ScrollbarStyle`]).
    #[must_use]
    pub fn config(mut self, config: ScrollbarConfig) -> ScrollArea {
        if let Some(thickness) = config.thickness {
            self.thickness = Some(thickness);
        }
        if let Some(visibility) = config.visibility {
            self.visibility = visibility;
        }
        if let Some(style) = config.style {
            self.style = style;
        }
        if let Some(snap) = config.snap {
            self.behavior.snap = Some(snap);
        }
        if let Some(smooth_scroll) = config.smooth_scroll {
            self.behavior.smooth = smooth_scroll;
        }
        if let Some(tab_focus) = config.tab_focus {
            self.tab_focus = tab_focus;
        }
        self
    }
}
