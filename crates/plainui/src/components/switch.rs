//! Switch (controlled on/off toggle).

use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::prelude::FluentBuilder;
use gpui::{
    App, ClickEvent, CursorStyle, Div, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

/// Switch change handler receiving the new on/off value.
pub type SwitchHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Toggle switch.
pub struct Switch {
    id: ElementId,
    theme: Option<Theme>,
    checked: bool,
    label: Option<gpui::SharedString>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<SwitchHandler>,
}

impl std::fmt::Debug for Switch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Switch")
            .field("checked", &self.checked)
            .field("label", &self.label)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Switch {
    /// New switch (controlled `checked` value).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Switch {
        Switch {
            id: id.into(),
            theme: None,
            checked,
            label: None,
            disabled: false,
            focus_handle: None,
            on_change: None,
        }
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Switch {
        self.theme = Some(theme);
        self
    }

    /// Adjacent label.
    #[must_use]
    pub fn label(mut self, label: impl Into<gpui::SharedString>) -> Switch {
        self.label = Some(label.into());
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Switch {
        self.disabled = disabled;
        self
    }

    /// Focus handle for keyboard activation.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Switch {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler receiving the new value.
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(bool, &mut Window, &mut App) + 'static) -> Switch {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Switch {
    type Element = Stateful<Div>;

    fn into_element(self) -> Stateful<Div> {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let track_h = tokens.control_height(crate::tokens::ControlSize::Sm);
        let track_w = track_h * 1.75;
        let knob_size = track_h - tokens.spacing(2.0);
        let (track_bg, knob_bg) = if self.disabled {
            (
                colors.get(SemanticColor::Disabled),
                colors.get(SemanticColor::Surface),
            )
        } else if self.checked {
            (colors.primary, colors.primary_foreground)
        } else {
            (colors.input_border, colors.get(SemanticColor::Surface))
        };
        let checked = self.checked;
        let on_change = self.on_change.clone();

        let mut element = div()
            .id(self.id.clone())
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .cursor(if self.disabled {
                CursorStyle::OperationNotAllowed
            } else {
                CursorStyle::PointingHand
            })
            .child(
                div()
                    .w(track_w)
                    .h(track_h)
                    .flex()
                    .items_center()
                    .px(tokens.spacing(1.0))
                    .rounded_token(tokens, Radius::Full)
                    .bg(track_bg)
                    .child(
                        div()
                            .size(knob_size)
                            .rounded_token(tokens, Radius::Full)
                            .bg(knob_bg)
                            .when(self.checked, |this| {
                                this.ml(track_w - knob_size - tokens.spacing(2.0))
                            }),
                    ),
            );
        if let Some(label) = &self.label {
            element = element.child(
                div()
                    .typography_token(tokens, TextSize::Base, Weight::Normal, LineHeight::Snug)
                    .text_theme(
                        &theme,
                        if self.disabled {
                            SemanticColor::DisabledForeground
                        } else {
                            SemanticColor::Foreground
                        },
                    )
                    .child(label.clone()),
            );
        }
        if !self.disabled {
            if let Some(handle) = &self.focus_handle {
                element = element.track_focus(handle).tab_stop(true);
                let ring = colors.focus_ring;
                element = element.focus(move |style| style.border_color(ring));
            }
            if let Some(handler) = on_change {
                element = element.on_click(move |_event: &ClickEvent, window, cx| {
                    handler(!checked, window, cx);
                });
            }
        }
        element
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{ParentElement, TestAppContext, point, px};
    use std::cell::Cell;
    use std::rc::Rc;

    struct Root {
        seen: Rc<Cell<Option<bool>>>,
    }

    impl gpui::Render for Root {
        fn render(
            &mut self,
            _window: &mut Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let seen = self.seen.clone();
            div()
                .size_full()
                .child(Switch::new("sw", false).on_change(move |value, _w, _cx| {
                    seen.set(Some(value));
                }))
        }
    }

    #[gpui::test]
    fn click_toggles_switch(cx: &mut TestAppContext) {
        let seen = Rc::new(Cell::new(None));
        let (_root, cx) = cx.add_window_view(|_window, _cx| Root { seen: seen.clone() });
        cx.simulate_click(point(px(20.0), px(14.0)), gpui::Modifiers::default());
        assert_eq!(seen.get(), Some(true));
    }
}
