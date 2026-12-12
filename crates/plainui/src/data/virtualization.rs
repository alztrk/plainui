//! Virtualization & Data Engine foundations: headless
//! windowing math plus list components wrapping GPUI's own
//! virtualized primitives (`uniform_list` for fixed heights,
//! `list` for variable heights).
//!
//! Rendering reuses GPUI's lazy lists — only visible rows are
//! built per frame. The headless [`FixedWindow`] /
//! [`VariableWindow`] structs expose the same range math for
//! custom engines (grids, canvases) and for scroll positioning
//! without a GPUI list underneath.

use gpui::{
    AnyElement, App, ElementId, InteractiveElement, IntoElement, ListAlignment, ListState,
    ParentElement, ScrollStrategy, Styled, UniformListScrollHandle, Window, div, list, px,
    uniform_list,
};
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;
use std::sync::Arc;

/// Scroll placement for index-targeted scrolling.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VirtualAlign {
    /// Index at the scroll start (top).
    #[default]
    Start,
    /// Index centered in the viewport.
    Center,
    /// Index at the scroll end (bottom).
    End,
}

fn sanitize(value: f32) -> f32 {
    crate::motion::sanitize(value)
}

/// Fixed-height windowing math (headless).
#[derive(Clone, Debug, PartialEq)]
pub struct FixedWindow {
    /// Uniform item length in logical px (> 0 clamped at use).
    pub item_len: f32,
    /// Item count.
    pub count: usize,
    /// Extra items rendered beyond each viewport edge.
    pub overdraw: usize,
}

impl FixedWindow {
    /// New fixed window.
    #[must_use]
    pub fn new(item_len: f32, count: usize) -> FixedWindow {
        FixedWindow {
            item_len: sanitize(item_len).max(0.0),
            count,
            overdraw: 2,
        }
    }

    /// With overdraw items per edge.
    #[must_use]
    pub fn overdraw(mut self, overdraw: usize) -> FixedWindow {
        self.overdraw = overdraw;
        self
    }

    /// Total content length in logical px.
    #[must_use]
    pub fn total_len(&self) -> f32 {
        self.item_len * self.count as f32
    }

    /// Maximum scroll offset for `viewport` length.
    #[must_use]
    pub fn max_offset(&self, viewport: f32) -> f32 {
        (self.total_len() - sanitize(viewport).max(0.0)).max(0.0)
    }

    /// Offset that places `index` per `align`.
    #[must_use]
    pub fn offset_for_index(&self, index: usize, viewport: f32, align: VirtualAlign) -> f32 {
        let viewport = sanitize(viewport).max(0.0);
        let start = self.item_len * index.min(self.count) as f32;
        let raw = match align {
            VirtualAlign::Start => start,
            VirtualAlign::Center => start - (viewport - self.item_len) * 0.5,
            VirtualAlign::End => start - (viewport - self.item_len),
        };
        raw.clamp(0.0, self.max_offset(viewport))
    }

    /// Visible index range for `offset`/`viewport` (with overdraw).
    #[must_use]
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // offset/viewport are sanitized to >= 0 and the result is clamped to count below
    pub fn visible_range(&self, offset: f32, viewport: f32) -> Range<usize> {
        if self.count == 0 || self.item_len <= 0.0 {
            return 0..0;
        }
        let offset = sanitize(offset).max(0.0);
        let viewport = sanitize(viewport).max(0.0);
        let first = (offset / self.item_len).floor() as usize;
        let last_exclusive = ((offset + viewport) / self.item_len).ceil() as usize;
        let start = first.saturating_sub(self.overdraw).min(self.count);
        let end = last_exclusive
            .saturating_add(self.overdraw)
            .min(self.count)
            .max(start);
        start..end
    }
}

/// Variable-height windowing math with a measured-height cache.
/// Unmeasured items use the estimated height; prefix sums are
/// rebuilt lazily after any measurement/count change.
pub struct VariableWindow {
    heights: RefCell<Vec<f32>>,
    prefix: RefCell<Vec<f32>>,
    dirty: Cell<bool>,
    estimate: f32,
}

// Debug summarises the window (count/estimate) instead of its caches.
#[allow(clippy::missing_fields_in_debug)]
impl std::fmt::Debug for VariableWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VariableWindow")
            .field("count", &self.heights.borrow().len())
            .field("estimate", &self.estimate)
            .finish()
    }
}

impl VariableWindow {
    /// New window with `count` items at `estimated_height`.
    #[must_use]
    pub fn new(count: usize, estimated_height: f32) -> VariableWindow {
        let estimate = sanitize(estimated_height).max(0.0);
        VariableWindow {
            heights: RefCell::new(vec![estimate; count]),
            prefix: RefCell::new(Vec::new()),
            dirty: Cell::new(true),
            estimate,
        }
    }

    /// Item count.
    #[must_use]
    pub fn count(&self) -> usize {
        self.heights.borrow().len()
    }

    /// Resize (new items take the estimate; dropped items free memory).
    pub fn set_count(&self, count: usize) {
        let mut heights = self.heights.borrow_mut();
        heights.resize(count, self.estimate);
        self.dirty.set(true);
    }

    /// Record a measured height for `index`.
    #[allow(clippy::float_cmp)] // exact change detection: only a different measured height dirties the list
    pub fn measure(&self, index: usize, height: f32) {
        let height = sanitize(height).max(0.0);
        let mut heights = self.heights.borrow_mut();
        if index < heights.len() && heights[index] != height {
            heights[index] = height;
            self.dirty.set(true);
        }
    }

    fn rebuild(&self) {
        if !self.dirty.get() {
            return;
        }
        let heights = self.heights.borrow();
        let mut prefix = Vec::with_capacity(heights.len() + 1);
        prefix.push(0.0);
        let mut total = 0.0f32;
        for height in heights.iter() {
            total += *height;
            prefix.push(total);
        }
        *self.prefix.borrow_mut() = prefix;
        self.dirty.set(false);
    }

    /// Total content height in logical px.
    #[must_use]
    pub fn total_len(&self) -> f32 {
        self.rebuild();
        self.prefix.borrow().last().copied().unwrap_or(0.0)
    }

    /// Maximum scroll offset for `viewport` length.
    #[must_use]
    pub fn max_offset(&self, viewport: f32) -> f32 {
        (self.total_len() - sanitize(viewport).max(0.0)).max(0.0)
    }

    /// Offset of `index`'s start edge.
    #[must_use]
    pub fn offset_for_index(&self, index: usize) -> f32 {
        self.rebuild();
        let prefix = self.prefix.borrow();
        let ix = index.min(prefix.len().saturating_sub(1));
        prefix.get(ix).copied().unwrap_or(0.0)
    }

    /// Index whose span contains `offset` (clamped to range).
    #[must_use]
    pub fn index_at_offset(&self, offset: f32) -> usize {
        self.rebuild();
        let offset = sanitize(offset).max(0.0);
        let prefix = self.prefix.borrow();
        if prefix.len() <= 1 {
            return 0;
        }
        match prefix.binary_search_by(|probe| {
            probe
                .partial_cmp(&offset)
                .unwrap_or(std::cmp::Ordering::Equal)
        }) {
            Ok(exact) => (exact.saturating_sub(1)).min(prefix.len() - 2),
            Err(insert) => (insert.saturating_sub(1)).min(prefix.len() - 2),
        }
    }

    /// Visible range for `offset`/`viewport` grown by `overdraw_px`.
    #[must_use]
    pub fn visible_range(&self, offset: f32, viewport: f32, overdraw_px: f32) -> Range<usize> {
        let count = self.count();
        if count == 0 {
            return 0..0;
        }
        let offset = sanitize(offset).max(0.0);
        let viewport = sanitize(viewport).max(0.0);
        let overdraw = sanitize(overdraw_px).max(0.0);
        let start = self.index_at_offset((offset - overdraw).max(0.0));
        let end_offset = offset + viewport + overdraw;
        let mut end = self.index_at_offset(end_offset);
        if end_offset > self.offset_for_index(end) {
            end += 1;
        }
        start..end.min(count).max(start)
    }
}

/// Item renderer for virtual lists.
pub type VirtualItemRenderer = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement + 'static>;

fn empty_item() -> AnyElement {
    div().into_any_element()
}

/// GPUI `uniform_list`-backed virtual list (fixed item height).
///
/// The parent must bound the height (flex/grid sizing); the
/// list itself scrolls. `item_height` is used to size the
/// measurement row — GPUI measures the first rendered item, so
/// rows should be exactly this tall (or use `sizing_behavior`
/// via GPUI directly for exotics).
pub struct VirtualList {
    id: ElementId,
    count: usize,
    #[allow(dead_code)] // documented/measurement contract for callers
    item_height: f32,
    scroll_handle: Option<UniformListScrollHandle>,
    render_item: Option<VirtualItemRenderer>,
    theme: Option<crate::theme::Theme>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for VirtualList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VirtualList")
            .field("count", &self.count)
            .field("item_height", &self.item_height)
            .finish_non_exhaustive()
    }
}

impl VirtualList {
    /// New virtual list over `count` rows of `item_height` px.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, count: usize, item_height: f32) -> VirtualList {
        VirtualList {
            id: id.into(),
            count,
            item_height: sanitize(item_height).max(0.0),
            scroll_handle: None,
            render_item: None,
            theme: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::List,
            ),
        }
    }

    /// External scroll handle (programmatic scrolling +
    /// persistence across rebuilds; store it in your view).
    #[must_use]
    pub fn scroll_handle(mut self, handle: UniformListScrollHandle) -> VirtualList {
        self.scroll_handle = Some(handle);
        self
    }

    /// Row renderer (index -> element of exactly `item_height`).
    #[must_use]
    pub fn item(
        mut self,
        renderer: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> VirtualList {
        self.render_item = Some(Rc::new(renderer));
        self
    }

    /// Row renderer from a shared closure handle.
    #[must_use]
    pub fn item_renderer(mut self, renderer: VirtualItemRenderer) -> VirtualList {
        self.render_item = Some(renderer);
        self
    }

    /// Theme (accessibility naming context; rows style themselves).
    #[must_use]
    pub fn theme(mut self, theme: crate::theme::Theme) -> VirtualList {
        self.theme = Some(theme);
        self
    }

    /// Accessible name for the list container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> VirtualList {
        self.accessibility.name = Some(label.into());
        self
    }
}

impl IntoElement for VirtualList {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let renderer = self.render_item.clone();
        let mut list = uniform_list(self.id.clone(), self.count, move |range, window, cx| {
            let render = renderer.clone();
            range
                .map(|ix| match &render {
                    Some(render) => render(ix, window, cx),
                    None => empty_item(),
                })
                .collect::<Vec<_>>()
        });
        if let Some(handle) = &self.scroll_handle {
            list = list.track_scroll(handle);
        }
        let list = list.h_full();
        let element = div()
            .id(ElementId::NamedChild(
                Arc::new(self.id.clone()),
                "virtual-list-root".into(),
            ))
            .flex_1()
            .min_h(px(0.0))
            .child(list);
        crate::accessibility::wrap_accessible(
            element.into_any_element(),
            self.accessibility.clone(),
            None,
        )
    }
}

/// Scroll a [`VirtualList`] to `index` (GPUI uniform-list handle).
pub fn scroll_virtual_list_to(handle: &UniformListScrollHandle, index: usize, align: VirtualAlign) {
    let strategy = match align {
        VirtualAlign::Start => ScrollStrategy::Top,
        VirtualAlign::Center => ScrollStrategy::Center,
        VirtualAlign::End => ScrollStrategy::Bottom,
    };
    handle.scroll_to_item(index, strategy);
}

/// GPUI `list`-backed virtual list (variable item heights).
/// The caller owns the [`ListState`] (stored in their view);
/// call `state.splice(.., count)` when the item count changes.
pub struct VariableVirtualList {
    state: ListState,
    render_item: Option<VirtualItemRenderer>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for VariableVirtualList {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("VariableVirtualList")
            .finish_non_exhaustive()
    }
}

impl VariableVirtualList {
    /// New variable list over `state`
    /// (see [`variable_list_state`]).
    #[must_use]
    pub fn new(state: ListState) -> VariableVirtualList {
        VariableVirtualList {
            state,
            render_item: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::List,
            ),
        }
    }

    /// Row renderer (index -> element; heights may vary, but
    /// off-screen items must not change height — GPUI contract).
    #[must_use]
    pub fn item(
        mut self,
        renderer: impl Fn(usize, &mut Window, &mut App) -> AnyElement + 'static,
    ) -> VariableVirtualList {
        self.render_item = Some(Rc::new(renderer));
        self
    }

    /// Accessible name for the list container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> VariableVirtualList {
        self.accessibility.name = Some(label.into());
        self
    }
}

impl IntoElement for VariableVirtualList {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let renderer = self.render_item.clone();
        let element = list(self.state, move |ix, window, cx| match &renderer {
            Some(render) => render(ix, window, cx),
            None => empty_item(),
        })
        .h_full();
        let wrapped = div().flex_1().min_h(px(0.0)).child(element);
        crate::accessibility::wrap_accessible(
            wrapped.into_any_element(),
            self.accessibility.clone(),
            None,
        )
    }
}

/// Create GPUI variable-list state for `count` items
/// (`alignment` from `gpui::ListAlignment`, `overdraw` in px).
#[must_use]
pub fn variable_list_state(count: usize, alignment: ListAlignment, overdraw_px: f32) -> ListState {
    ListState::new(count, alignment, px(sanitize(overdraw_px).max(0.0)))
}

/// Re-exported scroll placement aligning with GPUI strategies.
#[must_use]
pub fn scroll_strategy(align: VirtualAlign) -> ScrollStrategy {
    match align {
        VirtualAlign::Start => ScrollStrategy::Top,
        VirtualAlign::Center => ScrollStrategy::Center,
        VirtualAlign::End => ScrollStrategy::Bottom,
    }
}
