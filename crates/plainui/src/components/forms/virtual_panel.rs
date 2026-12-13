//! Virtualized option list shared by the `Select`, `Combobox` and
//! `MultiSelect` popup panels.
//!
//! Rows are built through GPUI's `uniform_list`, so an open panel
//! only constructs the rows inside its viewport (plus the single
//! row `uniform_list` measures). There is no extra overscan.
//! Every row takes the measured height of the first option row.
//!
//! The list scrolls to the highlighted row only when the highlight
//! (or the filtered content) changes, so wheel scrolling is not
//! undone on the next frame.

use crate::accessibility::{AccessibilityInfo, SemanticRole};
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::Theme;
use crate::tokens::{LineHeight, TextSize, Weight};
use gpui::{
    AnyElement, App, Bounds, Element, ElementId, GlobalElementId, InspectorElementId, IntoElement,
    LayoutId, ListSizingBehavior, ParentElement, Pixels, ScrollStrategy, SharedString, Styled,
    UniformListScrollHandle, Window, div, px, uniform_list,
};
use std::ops::Range;
use std::rc::Rc;

/// One uniform-height entry of a popup panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PanelEntry {
    /// Non-interactive group header.
    Header(SharedString),
    /// Option row, identified by its index into the options.
    Option(usize),
}

/// Flat entry list for `count` options with `(first_option, label)`
/// group headers.
pub(crate) fn panel_entries(count: usize, headers: &[(usize, SharedString)]) -> Vec<PanelEntry> {
    let mut entries = Vec::with_capacity(count + headers.len());
    for index in 0..count {
        if let Some((_index, label)) = headers.iter().find(|(header, _label)| *header == index) {
            entries.push(PanelEntry::Header(label.clone()));
        }
        entries.push(PanelEntry::Option(index));
    }
    entries
}

/// Scroll target for option `index`: `(entry position, offset)`.
/// The offset is 1 when a header sits right above the option, so
/// scrolling upwards keeps that header visible.
pub(crate) fn scroll_target(entries: &[PanelEntry], index: usize) -> Option<(usize, usize)> {
    let position = entries
        .iter()
        .position(|entry| *entry == PanelEntry::Option(index))?;
    let under_header = position > 0 && matches!(entries[position - 1], PanelEntry::Header(_));
    Some((position, usize::from(under_header)))
}

/// Maximum height of the rows viewport inside a `spacing(64)` panel
/// with `spacing(1)` padding and a 1px border.
pub(crate) fn list_max_height(theme: &Theme) -> Pixels {
    let tokens = &theme.tokens;
    (tokens.spacing(64.0) - tokens.spacing(2.0) - px(2.0)).max(px(0.0))
}

/// Group header entry (bottom-aligned inside its uniform slot).
pub(crate) fn header_row(theme: &Theme, label: SharedString) -> AnyElement {
    let tokens = &theme.tokens;
    div()
        .w_full()
        .h_full()
        .flex()
        .flex_col()
        .justify_end()
        .child(
            div()
                .bg(theme.colors.get(SemanticColor::SurfaceElevated))
                .px(tokens.spacing(2.0))
                .pt(tokens.spacing(2.5))
                .pb(tokens.spacing(1.0))
                .typography_token(tokens, TextSize::Sm, Weight::SemiBold, LineHeight::Snug)
                .text_theme(theme, SemanticColor::MutedForeground)
                .child(label),
        )
        .into_any_element()
}

/// Single-line option label: rows are uniform, so long text is
/// ellipsized instead of wrapping.
pub(crate) fn row_label(label: SharedString) -> gpui::Div {
    div().flex_1().min_w(px(0.0)).truncate().child(label)
}

/// "No options" row.
pub(crate) fn empty_row(theme: &Theme, text: SharedString) -> AnyElement {
    let tokens = &theme.tokens;
    div()
        .px(tokens.spacing(2.0))
        .py(tokens.spacing(1.5))
        .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
        .text_theme(theme, SemanticColor::MutedForeground)
        .child(text)
        .into_any_element()
}

/// Wrap the panel content in a `ListBox` node that reports the total
/// option count: only the visible `Option` nodes exist in the tree.
pub(crate) fn list_box(content: AnyElement, count: usize, multiple: bool) -> AnyElement {
    let mut info = AccessibilityInfo::for_role(SemanticRole::ListBox);
    info.value_text = Some(if count == 1 {
        "1 option".into()
    } else {
        format!("{count} options").into()
    });
    info.can_select_multiple = multiple;
    crate::accessibility::wrap_accessible(content, info, None)
}

/// Persistent per-panel state (dropped once the panel stops rendering,
/// so reopening scrolls to the highlight again).
#[derive(Default)]
struct PanelState {
    handle: UniformListScrollHandle,
    last: Option<ScrollKey>,
}

#[derive(Clone, PartialEq)]
struct ScrollKey {
    target: Option<(usize, usize)>,
    count: usize,
    query: SharedString,
}

type RenderRows = Rc<dyn Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement> + 'static>;

/// Element owning the `uniform_list` of a popup panel.
pub(crate) struct PanelList {
    id: ElementId,
    count: usize,
    measure: usize,
    max_height: Pixels,
    key: ScrollKey,
    render: RenderRows,
}

impl PanelList {
    /// List of `count` entries; `measure` is the entry whose height
    /// all entries take.
    pub(crate) fn new(
        id: impl Into<ElementId>,
        count: usize,
        measure: usize,
        max_height: Pixels,
        render: impl Fn(Range<usize>, &mut Window, &mut App) -> Vec<AnyElement> + 'static,
    ) -> PanelList {
        PanelList {
            id: id.into(),
            count,
            measure,
            max_height,
            key: ScrollKey {
                target: None,
                count,
                query: SharedString::default(),
            },
            render: Rc::new(render),
        }
    }

    /// Entry to keep in view (see [`scroll_target`]).
    pub(crate) fn scroll_to(mut self, target: Option<(usize, usize)>) -> PanelList {
        self.key.target = target;
        self
    }

    /// Filter query: a change re-applies the scroll target.
    pub(crate) fn query(mut self, query: impl Into<SharedString>) -> PanelList {
        self.key.query = query.into();
        self
    }
}

impl Element for PanelList {
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let key = self.key.clone();
        let handle = match id {
            Some(id) => window.with_element_state(id, |state: Option<PanelState>, _window| {
                let mut state = state.unwrap_or_default();
                if state.last.as_ref() != Some(&key) {
                    if let Some((position, offset)) = key.target {
                        state.handle.scroll_to_item_with_offset(
                            position,
                            ScrollStrategy::Nearest,
                            offset,
                        );
                    }
                    state.last = Some(key);
                }
                (state.handle.clone(), state)
            }),
            None => UniformListScrollHandle::new(),
        };
        let render = self.render.clone();
        let mut list = uniform_list(
            (self.id.clone(), "rows"),
            self.count,
            move |range, window, cx| render(range, window, cx),
        )
        .with_sizing_behavior(ListSizingBehavior::Infer)
        .with_width_from_item(Some(self.measure))
        .track_scroll(&handle)
        .w_full()
        .max_h(self.max_height)
        .into_any_element();
        let layout_id = list.request_layout(window, cx);
        (layout_id, list)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        list: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        list.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        list: &mut AnyElement,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        list.paint(window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_without_headers_map_one_to_one() {
        assert_eq!(panel_entries(0, &[]).len(), 0);
        let entries = panel_entries(3, &[]);
        assert_eq!(entries.len(), 3);
        assert_eq!(scroll_target(&entries, 0), Some((0, 0)));
        assert_eq!(scroll_target(&entries, 2), Some((2, 0)));
        assert_eq!(scroll_target(&entries, 3), None);
    }

    #[test]
    fn headers_shift_positions_and_stay_visible() {
        let entries = panel_entries(4, &[(0, "Fruit".into()), (2, "Veg".into())]);
        assert_eq!(entries.len(), 6);
        assert_eq!(entries[0], PanelEntry::Header("Fruit".into()));
        assert_eq!(entries[3], PanelEntry::Header("Veg".into()));
        assert_eq!(scroll_target(&entries, 0), Some((1, 1)));
        assert_eq!(scroll_target(&entries, 1), Some((2, 0)));
        assert_eq!(scroll_target(&entries, 2), Some((4, 1)));
        assert_eq!(scroll_target(&entries, 3), Some((5, 0)));
    }
}
