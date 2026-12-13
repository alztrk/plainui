//! Behaviour tests for the virtualized `Select` / `Combobox` /
//! `MultiSelect` panels. A recording `item_renderer` observes which
//! option rows a frame actually builds.

use super::combobox::Combobox;
use super::multi_select::MultiSelect;
use super::select::Select;
use super::text_input::TextInputState;
use gpui::{
    AnyElement, AppContext, Context, Entity, FocusHandle, Focusable, IntoElement, ParentElement,
    Render, ScrollDelta, ScrollEvent, Styled, TestAppContext, VisualTestContext, Window, div,
    point, px,
};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

/// Upper bound on rows a `spacing(64)` panel can show, far below the
/// list sizes used here.
const VIEWPORT_BOUND: usize = 16;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Select,
    Combobox,
    Multi,
}

struct State {
    open: bool,
    highlight: usize,
    /// Whether the combobox receives `highlight` as its prop.
    owner_highlight: bool,
    value: Option<usize>,
    values: Vec<usize>,
    built: BTreeSet<usize>,
}

struct Root {
    kind: Kind,
    count: usize,
    state: Rc<RefCell<State>>,
    focus: FocusHandle,
    input: Entity<TextInputState>,
}

fn recorder(
    state: Rc<RefCell<State>>,
) -> impl Fn(&usize, &str, usize, bool, bool) -> AnyElement + 'static {
    move |_value, label, index, _selected, _highlighted| {
        state.borrow_mut().built.insert(index);
        div().child(label.to_string()).into_any_element()
    }
}

impl Render for Root {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (open, highlight, owner_highlight, value, values) = {
            let state = self.state.borrow();
            (
                state.open,
                state.highlight,
                state.owner_highlight,
                state.value,
                state.values.clone(),
            )
        };
        let state = self.state.clone();
        let entity = cx.entity().downgrade();
        let notify = move |cx: &mut gpui::App| {
            let _ = entity.update(cx, |_root, cx| cx.notify());
        };
        let on_open = {
            let (state, notify) = (state.clone(), notify.clone());
            move |open, _window: &mut Window, cx: &mut gpui::App| {
                state.borrow_mut().open = open;
                notify(cx);
            }
        };
        let on_highlight = {
            let (state, notify) = (state.clone(), notify.clone());
            move |index, _window: &mut Window, cx: &mut gpui::App| {
                state.borrow_mut().highlight = index;
                notify(cx);
            }
        };
        let on_change = {
            let (state, notify) = (state.clone(), notify.clone());
            move |value, _window: &mut Window, cx: &mut gpui::App| {
                state.borrow_mut().value = Some(value);
                notify(cx);
            }
        };
        let labels = (0..self.count).map(|i| (i, gpui::SharedString::from(format!("City {i:04}"))));
        let child = match self.kind {
            Kind::Select => {
                let mut select = Select::new("select", value)
                    .open(open)
                    .highlighted(Some(highlight))
                    .focus_handle(self.focus.clone())
                    .item_renderer(recorder(state.clone()))
                    .on_open_change(on_open)
                    .on_highlight_change(on_highlight)
                    .on_change(on_change);
                for (value, label) in labels {
                    select = select.option(value, label);
                }
                select.into_any_element()
            }
            Kind::Combobox => Combobox::new("combo", value, self.input.clone())
                .options(labels)
                .open(open)
                .highlighted(owner_highlight.then_some(highlight))
                .item_renderer(recorder(state.clone()))
                .on_open_change(on_open)
                .on_highlight_change(on_highlight)
                .on_change(on_change)
                .into_any_element(),
            Kind::Multi => {
                let (state_multi, notify) = (state.clone(), notify.clone());
                MultiSelect::new("multi", values)
                    .options(labels)
                    .open(open)
                    .highlighted(Some(highlight))
                    .focus_handle(self.focus.clone())
                    .item_renderer(recorder(state.clone()))
                    .on_open_change(on_open)
                    .on_highlight_change(on_highlight)
                    .on_change(move |values, _window, cx| {
                        state_multi.borrow_mut().values = values;
                        notify(cx);
                    })
                    .into_any_element()
            }
        };
        div().size_full().child(div().w(px(240.0)).child(child))
    }
}

struct Harness<'a> {
    root: Entity<Root>,
    state: Rc<RefCell<State>>,
    cx: &'a mut VisualTestContext,
}

impl Harness<'_> {
    /// Open the panel on `highlight` with keyboard focus in place.
    fn new(cx: &mut TestAppContext, kind: Kind, count: usize, highlight: usize) -> Harness<'_> {
        let state = Rc::new(RefCell::new(State {
            open: false,
            highlight,
            owner_highlight: true,
            value: None,
            values: Vec::new(),
            built: BTreeSet::new(),
        }));
        let shared = state.clone();
        let (root, cx) = cx.add_window_view(move |_window, cx| Root {
            kind,
            count,
            state: shared,
            focus: cx.focus_handle(),
            input: cx.new(TextInputState::new),
        });
        let mut harness = Harness { root, state, cx };
        harness.cx.run_until_parked();
        harness.state.borrow_mut().open = true;
        harness.redraw();
        harness.focus();
        harness
    }

    fn focus(&mut self) {
        let root = self.root.clone();
        self.cx.update(|window, cx| {
            let root = root.read(cx);
            let handle = match root.kind {
                Kind::Combobox => root.input.read(cx).focus_handle(cx),
                Kind::Select | Kind::Multi => root.focus.clone(),
            };
            handle.focus(window, cx);
        });
        self.cx.run_until_parked();
    }

    /// Render one fresh frame and return the option rows it built.
    fn redraw(&mut self) -> BTreeSet<usize> {
        self.state.borrow_mut().built.clear();
        self.root.update(self.cx, |_root, cx| cx.notify());
        self.cx.run_until_parked();
        self.state.borrow().built.clone()
    }

    fn keys(&mut self, key: &str, times: usize) {
        for _ in 0..times {
            self.cx.simulate_keystrokes(key);
        }
        self.cx.run_until_parked();
    }
}

/// Rows built excluding the row `uniform_list` measures (row 0).
fn visible(built: &BTreeSet<usize>) -> BTreeSet<usize> {
    built.iter().copied().filter(|&index| index != 0).collect()
}

#[gpui::test]
fn small_list_builds_every_row(cx: &mut TestAppContext) {
    for kind in [Kind::Select, Kind::Combobox, Kind::Multi] {
        let mut harness = Harness::new(cx, kind, 3, 0);
        assert_eq!(harness.redraw(), BTreeSet::from([0, 1, 2]));
    }
}

#[gpui::test]
fn medium_and_large_lists_build_only_the_viewport(cx: &mut TestAppContext) {
    for kind in [Kind::Select, Kind::Combobox, Kind::Multi] {
        for count in [100, 5000] {
            let mut harness = Harness::new(cx, kind, count, 0);
            let built = harness.redraw();
            assert!(built.contains(&0));
            assert!(
                built.len() > 1 && built.len() <= VIEWPORT_BOUND,
                "{count}: {}",
                built.len()
            );
            assert_eq!(built.last(), Some(&(built.len() - 1)), "contiguous");
        }
    }
}

#[gpui::test]
fn opening_scrolls_to_a_highlight_at_either_boundary(cx: &mut TestAppContext) {
    for kind in [Kind::Select, Kind::Combobox, Kind::Multi] {
        for highlight in [2500, 4999] {
            let mut harness = Harness::new(cx, kind, 5000, highlight);
            let built = harness.redraw();
            assert!(built.contains(&highlight), "missing {highlight}");
            assert!(built.len() <= VIEWPORT_BOUND + 1);
            assert!(!built.contains(&1));
        }
    }
}

#[gpui::test]
fn arrow_keys_scroll_the_highlight_into_view(cx: &mut TestAppContext) {
    for kind in [Kind::Select, Kind::Combobox, Kind::Multi] {
        let mut harness = Harness::new(cx, kind, 100, 0);
        harness.keys("down", 30);
        assert_eq!(harness.state.borrow().highlight, 30);
        let built = harness.redraw();
        assert!(built.contains(&30), "down");
        assert!(!built.contains(&1), "scrolled away from the start");
        harness.keys("up", 29);
        assert_eq!(harness.state.borrow().highlight, 1);
        assert!(harness.redraw().contains(&1), "up");
        // Wrapping from the first row to the last one.
        harness.keys("up", 2);
        assert_eq!(harness.state.borrow().highlight, 99);
        assert!(harness.redraw().contains(&99), "wrap");
    }
}

#[gpui::test]
fn wheel_scrolling_is_not_undone_by_the_highlight(cx: &mut TestAppContext) {
    let mut harness = Harness::new(cx, Kind::Select, 100, 0);
    let before = harness.redraw();
    harness.cx.simulate_event(ScrollEvent {
        position: point(px(60.0), px(120.0)),
        delta: ScrollDelta::Pixels(point(px(0.0), px(-1000.0))),
        ..ScrollEvent::default()
    });
    harness.cx.run_until_parked();
    let scrolled = harness.redraw();
    assert_ne!(visible(&scrolled), visible(&before));
    assert!(!scrolled.contains(&1));
    assert_eq!(harness.redraw(), scrolled, "stays scrolled");
}

#[gpui::test]
fn enter_selects_the_highlighted_row_and_closes(cx: &mut TestAppContext) {
    for kind in [Kind::Select, Kind::Combobox] {
        let mut harness = Harness::new(cx, kind, 100, 0);
        harness.keys("down", 20);
        harness.keys("enter", 1);
        assert_eq!(harness.state.borrow().value, Some(20));
        assert!(!harness.state.borrow().open);
    }
}

#[gpui::test]
fn multi_select_toggles_several_rows_and_stays_open(cx: &mut TestAppContext) {
    let mut harness = Harness::new(cx, Kind::Multi, 100, 0);
    harness.keys("down", 20);
    harness.keys("enter", 1);
    harness.keys("up", 18);
    harness.keys("space", 1);
    assert_eq!(harness.state.borrow().values, vec![2, 20], "option order");
    assert!(harness.state.borrow().open);
    harness.keys("enter", 1);
    assert_eq!(harness.state.borrow().values, vec![20]);
}

#[gpui::test]
fn escape_closes_each_panel(cx: &mut TestAppContext) {
    for kind in [Kind::Select, Kind::Combobox, Kind::Multi] {
        let mut harness = Harness::new(cx, kind, 100, 0);
        assert!(harness.state.borrow().open);
        harness.keys("escape", 1);
        assert!(!harness.state.borrow().open);
    }
}

#[gpui::test]
fn empty_list_builds_no_rows_and_still_closes(cx: &mut TestAppContext) {
    for kind in [Kind::Select, Kind::Combobox, Kind::Multi] {
        let mut harness = Harness::new(cx, kind, 0, 0);
        assert!(harness.redraw().is_empty());
        harness.keys("down", 1);
        harness.keys("enter", 1);
        assert_eq!(harness.state.borrow().value, None);
        assert_eq!(harness.state.borrow().values.len(), 0);
        harness.state.borrow_mut().open = true;
        harness.redraw();
        harness.keys("escape", 1);
        assert!(!harness.state.borrow().open);
    }
}

/// Without an owner-provided highlight the panel highlights the
/// selected option, and the arrow keys move from there.
#[gpui::test]
fn combobox_arrows_start_from_the_selected_option(cx: &mut TestAppContext) {
    let mut harness = Harness::new(cx, Kind::Combobox, 100, 0);
    {
        let mut state = harness.state.borrow_mut();
        state.value = Some(50);
        state.owner_highlight = false;
    }
    assert!(harness.redraw().contains(&50), "opens on the selection");
    harness.keys("down", 1);
    assert_eq!(harness.state.borrow().highlight, 51);
}

#[gpui::test]
fn combobox_filter_narrows_the_virtual_list(cx: &mut TestAppContext) {
    let mut harness = Harness::new(cx, Kind::Combobox, 5000, 0);
    let input = harness
        .root
        .read_with(harness.cx, |root, _cx| root.input.clone());
    input.update(harness.cx, |input, cx| {
        input.set_value("City 123".to_string());
        cx.notify();
    });
    // Only matches ("City 1230" through "City 1239") are built.
    let built = harness.redraw();
    assert_eq!(built.first(), Some(&1230));
    assert!(built.iter().all(|index| (1230..1240).contains(index)));
    harness.keys("down", 2);
    harness.keys("enter", 1);
    assert_eq!(harness.state.borrow().value, Some(1232));
    input.update(harness.cx, |input, cx| {
        input.set_value("nowhere".to_string());
        cx.notify();
    });
    harness.state.borrow_mut().open = true;
    assert!(harness.redraw().is_empty());
}
