//! Virtualized popup demo: `Select`, `Combobox` and `MultiSelect`
//! over 5,000 synthetic city entries, plus an empty list. Only the
//! rows inside each open panel's viewport are built.

use super::helpers::{caption, col};
use crate::app::Showcase;
use plainui::gpui::{
    AppContext, Context, Div, Entity, FocusHandle, ParentElement, SharedString, Styled, div, px,
};
use plainui::prelude::*;

const CITY_COUNT: usize = 5000;

/// State of the large-list demo.
#[allow(clippy::struct_excessive_bools)] // one independent open flag per popup
pub(crate) struct CityDemo {
    cities: Vec<(usize, SharedString)>,
    value: Option<usize>,
    open: bool,
    highlight: usize,
    focus: FocusHandle,
    combo_input: Entity<TextInputState>,
    combo_value: Option<usize>,
    combo_open: bool,
    combo_highlight: usize,
    multi_values: Vec<usize>,
    multi_open: bool,
    multi_highlight: usize,
    multi_focus: FocusHandle,
    empty_open: bool,
}

impl CityDemo {
    pub(crate) fn new(cx: &mut Context<Showcase>) -> CityDemo {
        CityDemo {
            cities: (0..CITY_COUNT)
                .map(|index| (index, format!("City {:04}", index + 1).into()))
                .collect(),
            value: None,
            open: false,
            highlight: 0,
            focus: cx.focus_handle(),
            combo_input: cx.new(|cx| TextInputState::new(cx).placeholder("Search 5,000 cities…")),
            combo_value: None,
            combo_open: false,
            combo_highlight: 0,
            multi_values: Vec::new(),
            multi_open: false,
            multi_highlight: 0,
            multi_focus: cx.focus_handle(),
            empty_open: false,
        }
    }
}

impl Showcase {
    pub(crate) fn city_demo_preview(&self, cx: &mut Context<Self>) -> Div {
        let demo = &self.city_demo;
        let mut select = Select::new("city-select", demo.value)
            .placeholder("Choose a city…")
            .accessible_label("City")
            .open(demo.open)
            .highlighted(Some(demo.highlight))
            .focus_handle(demo.focus.clone())
            .on_change(Self::city_setter(cx, |demo, value| {
                demo.value = Some(value);
                demo.highlight = value;
            }))
            .on_open_change(Self::city_setter(cx, |demo, open| demo.open = open))
            .on_highlight_change(Self::city_setter(cx, |demo, index| demo.highlight = index));
        for (value, label) in &demo.cities {
            select = select.option(*value, label.clone());
        }
        let combo = Combobox::new("city-combo", demo.combo_value, demo.combo_input.clone())
            .options(demo.cities.iter().cloned())
            .accessible_label("City search")
            .empty_text("No city matches")
            .open(demo.combo_open)
            .highlighted(Some(demo.combo_highlight))
            .on_change(Self::city_setter(cx, |demo, value| {
                demo.combo_value = Some(value);
            }))
            .on_open_change(Self::city_setter(cx, |demo, open| demo.combo_open = open))
            .on_highlight_change(Self::city_setter(cx, |demo, index| {
                demo.combo_highlight = index;
            }));
        let multi = MultiSelect::new("city-multi", demo.multi_values.clone())
            .options(demo.cities.iter().cloned())
            .accessible_label("Cities")
            .placeholder("Choose up to five cities…")
            .max_selections(5)
            .open(demo.multi_open)
            .highlighted(Some(demo.multi_highlight))
            .focus_handle(demo.multi_focus.clone())
            .on_change(Self::city_setter(cx, |demo, values| {
                demo.multi_values = values;
            }))
            .on_open_change(Self::city_setter(cx, |demo, open| demo.multi_open = open))
            .on_highlight_change(Self::city_setter(cx, |demo, index| {
                demo.multi_highlight = index;
            }));
        let empty = Select::new("city-empty", None::<usize>)
            .placeholder("Empty list…")
            .empty_text("No cities loaded")
            .open(demo.empty_open)
            .on_open_change(Self::city_setter(cx, |demo, open| demo.empty_open = open));
        let theme = &self.theme;
        col(theme)
            .child(caption(
                theme,
                "5,000 entries: an open panel builds only the rows in view. \
                 Arrows move the highlight, Enter selects, Escape closes.",
            ))
            .child(div().w(px(320.0)).child(select))
            .child(div().w(px(320.0)).child(combo))
            .child(div().w(px(320.0)).child(multi))
            .child(div().w(px(320.0)).child(empty))
    }

    /// Handler writing one value into the demo state.
    fn city_setter<T: 'static>(
        cx: &mut Context<Self>,
        set: impl Fn(&mut CityDemo, T) + 'static,
    ) -> impl Fn(T, &mut plainui::gpui::Window, &mut plainui::gpui::App) + 'static {
        let weak = Self::weak(cx);
        move |value, _window, app| {
            let _ = weak.update(app, |this, cx| {
                set(&mut this.city_demo, value);
                cx.notify();
            });
        }
    }
}
