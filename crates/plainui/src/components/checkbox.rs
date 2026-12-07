//! Checkbox (controlled, with an uncontrolled state helper).

use super::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, FocusHandle, Hsla,
    InteractiveElement, IntoElement, ParentElement, Stateful, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use std::rc::Rc;

/// Change handler receiving the new checked value.
pub type CheckedHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Plain uncontrolled state helper: store it in the owning view and
/// pass `state.checked` into [`Checkbox::checked`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
/// Checkbox with optional label text.
///
/// Minimal (controlled):
///
/// ```rust
/// use plainui::prelude::*;
/// let remember = Checkbox::new("remember", true).label("Remember me");
/// ```
///
/// Uncontrolled (state lives in a shared handle):
///
/// ```rust
/// use plainui::prelude::*;
/// let handle = CheckboxHandle::new(false);
/// let remember = Checkbox::uncontrolled("remember", handle.clone()).label("Remember me");
/// assert!(!handle.checked());
/// ```
pub struct CheckboxState {
    /// Whether the box is checked.
    pub checked: bool,
    /// Whether the box shows the indeterminate dash.
    pub indeterminate: bool,
}

impl CheckboxState {
    /// New state.
    #[must_use]
    pub const fn new(checked: bool) -> CheckboxState {
        CheckboxState {
            checked,
            indeterminate: false,
        }
    }

    /// Toggle following native click semantics
    /// (indeterminate → checked → unchecked → checked…).
    pub fn toggle(&mut self) {
        if self.indeterminate {
            self.indeterminate = false;
            self.checked = true;
        } else {
            self.checked = !self.checked;
        }
    }
}

/// Shared uncontrolled state for [`Checkbox::uncontrolled`]. Clone the
/// handle into the component each render; toggles mutate the cell.
#[derive(Clone, Debug)]
pub struct CheckboxHandle(pub std::rc::Rc<std::cell::RefCell<CheckboxState>>);

impl CheckboxHandle {
    /// New handle with initial state.
    #[must_use]
    pub fn new(checked: bool) -> CheckboxHandle {
        CheckboxHandle(std::rc::Rc::new(std::cell::RefCell::new(
            CheckboxState::new(checked),
        )))
    }

    /// Current checked value.
    #[must_use]
    pub fn checked(&self) -> bool {
        self.0.borrow().checked
    }

    /// Current indeterminate flag.
    #[must_use]
    pub fn indeterminate(&self) -> bool {
        self.0.borrow().indeterminate
    }

    /// Set checked (clears indeterminate).
    pub fn set_checked(&self, checked: bool) {
        let mut state = self.0.borrow_mut();
        state.checked = checked;
        state.indeterminate = false;
    }

    /// Toggle with native semantics; returns the new checked value.
    #[must_use]
    pub fn toggle(&self) -> bool {
        let mut state = self.0.borrow_mut();
        state.toggle();
        state.checked
    }
}

/// Reusable checkbox configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CheckboxConfig {
    /// Initial checked state.
    pub checked: Option<bool>,
    /// Indeterminate state.
    pub indeterminate: Option<bool>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Base + conditional styles.
    pub styles: StyleProps,
}

impl CheckboxConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> CheckboxConfig {
        CheckboxConfig {
            checked: None,
            indeterminate: None,
            disabled: None,
            styles: StyleProps::new(),
        }
    }

    /// Set checked.
    #[must_use]
    pub const fn checked(mut self, value: bool) -> CheckboxConfig {
        self.checked = Some(value);
        self
    }

    /// Set indeterminate.
    #[must_use]
    pub const fn indeterminate(mut self, value: bool) -> CheckboxConfig {
        self.indeterminate = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> CheckboxConfig {
        self.disabled = Some(value);
        self
    }
}
/// Checkbox with optional label text.
pub struct Checkbox {
    id: ElementId,
    theme: Option<Theme>,
    checked: bool,
    indeterminate: bool,
    label: Option<gpui::SharedString>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<CheckedHandler>,
    handle: Option<CheckboxHandle>,
    tooltip: Option<TooltipSpec>,
    styles: StyleProps,
    leading_slot: Option<AnyElement>,
    trailing_slot: Option<AnyElement>,
    on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
}

impl std::fmt::Debug for Checkbox {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Checkbox")
            .field("checked", &self.checked)
            .field("indeterminate", &self.indeterminate)
            .field("label", &self.label)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Checkbox {
    /// New checkbox (controlled `checked` value).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, checked: bool) -> Checkbox {
        Checkbox {
            id: id.into(),
            theme: None,
            checked,
            indeterminate: false,
            label: None,
            disabled: false,
            focus_handle: None,
            on_change: None,
            handle: None,
            tooltip: None,
            styles: StyleProps::default(),
            leading_slot: None,
            trailing_slot: None,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
        }
    }

    /// Uncontrolled checkbox backed by a shared [`CheckboxHandle`]:
    /// clicks toggle the handle (and still fire `on_change`).
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: CheckboxHandle) -> Checkbox {
        Checkbox {
            handle: Some(handle),
            ..Checkbox::new(id, false)
        }
    }

    /// Hover tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> Checkbox {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }

    /// Reusable style overrides (merged over the component variant; see
    /// `plainui::style::Style`). May be called repeatedly; later calls win.
    #[must_use]
    pub fn style(mut self, style: Style) -> Checkbox {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Checkbox {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Checkbox {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Checkbox {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Checkbox {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Checkbox {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Checkbox {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`]
    /// (merged over the base style while disabled).
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Checkbox {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Checkbox {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Checkbox {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (pointer entered the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Checkbox {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-leave handler (pointer left the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Checkbox {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Apply a reusable [`CheckboxConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: CheckboxConfig) -> Checkbox {
        if let Some(v) = config.checked {
            self.checked = v;
        }
        if let Some(v) = config.indeterminate {
            self.indeterminate = v;
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        self.styles = self.styles.merge(config.styles);
        self
    }
    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Checkbox {
        self.theme = Some(theme);
        self
    }

    /// Indeterminate (mixed) state — dash glyph, takes visual precedence.
    #[must_use]
    pub fn indeterminate(mut self, indeterminate: bool) -> Checkbox {
        self.indeterminate = indeterminate;
        self
    }

    /// Leading slot element (icon/decoration before the control glyph).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> Checkbox {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Trailing slot element (after the label).
    #[must_use]
    pub fn trailing(mut self, element: impl IntoElement) -> Checkbox {
        self.trailing_slot = Some(element.into_any_element());
        self
    }

    /// Adjacent label text.
    #[must_use]
    pub fn label(mut self, label: impl Into<gpui::SharedString>) -> Checkbox {
        self.label = Some(label.into());
        self
    }

    /// Disabled state (no events, not-allowed cursor).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Checkbox {
        self.disabled = disabled;
        self
    }

    /// Focus handle enabling tab focus + keyboard activation.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Checkbox {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler receiving the new checked value.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Checkbox {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for Checkbox {
    type Element = Stateful<Div>;

    #[allow(clippy::too_many_lines)] // box + label assembly in one pass
    fn into_element(mut self) -> Stateful<Div> {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let (checked, indeterminate) = match &self.handle {
            Some(handle) => {
                let state = handle.0.borrow();
                (state.checked, state.indeterminate)
            }
            None => (self.checked, self.indeterminate),
        };
        let marked = checked || indeterminate;
        let (bg, fg, border): (Hsla, Hsla, Hsla) = if self.disabled && marked {
            (
                colors.get(SemanticColor::Disabled),
                colors.get(SemanticColor::DisabledForeground),
                colors.get(SemanticColor::Border),
            )
        } else if self.disabled {
            (
                colors.get(SemanticColor::Input),
                colors.get(SemanticColor::DisabledForeground),
                colors.get(SemanticColor::Border),
            )
        } else if marked {
            (colors.primary, colors.primary_foreground, colors.primary)
        } else {
            (
                colors.get(SemanticColor::Input),
                colors.primary_foreground,
                colors.input_border,
            )
        };
        let box_px = tokens.icon_size(crate::tokens::IconSize::Lg);
        let glyph = if indeterminate {
            "−"
        } else if checked {
            "✓"
        } else {
            ""
        };
        let on_change = self.on_change.clone();
        let handle = self.handle.clone();

        let leading_el = self
            .leading_slot
            .take()
            .map(|slot| div().flex().items_center().child(slot).into_any_element());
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
            .children(leading_el.into_iter())
            .child(
                div()
                    .size(box_px)
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_token(tokens, Radius::Sm)
                    .border_1()
                    .border_color(border)
                    .bg(bg)
                    .text_color(fg)
                    .text_size(px(14.0))
                    .font_weight(Weight::Bold.to_gpui())
                    .child(glyph),
            );
        if let Some(label) = &self.label {
            element = element.child(
                div()
                    .typography_token(
                        tokens,
                        TextSize::Base,
                        Weight::Normal,
                        crate::tokens::LineHeight::Snug,
                    )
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
        if let Some(trailing) = self.trailing_slot.take() {
            element = element.child(div().flex().items_center().child(trailing));
        }
        if !self.disabled {
            let hover_bg = colors.hover_over(if marked {
                colors.primary
            } else {
                colors.get(SemanticColor::Input)
            });
            element = element.hover(move |style| style.bg(hover_bg));
            if let Some(handle) = &self.focus_handle {
                element = element.track_focus(handle).tab_stop(true);
                let ring = colors.focus_ring;
                element = element.focus(move |style| style.border_color(ring));
            }
            if let Some(handler) = on_change {
                element = element.on_click(move |_event: &ClickEvent, window, cx| {
                    let next = match &handle {
                        Some(handle) => handle.toggle(),
                        None => {
                            if indeterminate {
                                true
                            } else {
                                !checked
                            }
                        }
                    };
                    handler(next, window, cx);
                });
            }
        }
        let element = self.styles.apply_all(element, &theme, self.disabled);
        let mut element = self.styles.apply_active(element, &theme, self.disabled);
        if (self.on_mouse_enter.is_some() || self.on_mouse_leave.is_some()) && !self.disabled {
            let enter_handler = self.on_mouse_enter.clone();
            let leave_handler = self.on_mouse_leave.clone();
            element = element.on_hover(move |hovered, window, cx| {
                if *hovered {
                    if let Some(handler) = &enter_handler {
                        handler(window, cx);
                    }
                } else if let Some(handler) = &leave_handler {
                    handler(window, cx);
                }
            });
        }
        if let Some(handle) = &self.focus_handle {
            if self.on_focus.is_some() || self.on_blur.is_some() {
                element = crate::components::focus_watcher::wrap_focus(
                    element.into_any_element(),
                    (self.id.clone(), "focus").into(),
                    handle.clone(),
                    self.on_focus.clone(),
                    self.on_blur.clone(),
                );
            }
        }
        match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger(
                (self.id.clone(), "tooltip").into(),
                self.theme.clone(),
                self.focus_handle.clone(),
                spec,
                element.into_any_element(),
            ),
            None => element,
        }
    }
}

impl crate::config::ComponentConfigMerge for CheckboxConfig {
    fn merged(self, other: CheckboxConfig) -> CheckboxConfig {
        CheckboxConfig {
            checked: other.checked.or(self.checked),
            indeterminate: other.indeterminate.or(self.indeterminate),
            disabled: other.disabled.or(self.disabled),
            styles: self.styles.merge(other.styles),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{ParentElement, TestAppContext, point};

    #[test]
    fn handle_shares_uncontrolled_state() {
        let handle = CheckboxHandle::new(false);
        let clone = handle.clone();
        assert!(!clone.checked());
        assert!(handle.toggle());
        assert!(clone.checked());
        clone.set_checked(false);
        assert!(!handle.checked());
    }

    #[test]
    fn state_toggle_semantics() {
        let mut state = CheckboxState::default();
        state.toggle();
        assert!(state.checked);
        state.toggle();
        assert!(!state.checked);
        state.indeterminate = true;
        state.toggle();
        assert!(state.checked && !state.indeterminate);
    }

    type TestBoolHandler = std::rc::Rc<dyn Fn(bool, &mut Window, &mut App)>;

    struct ClickRoot(TestBoolHandler);

    impl gpui::Render for ClickRoot {
        fn render(
            &mut self,
            _window: &mut Window,
            _cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            let handler = self.0.clone();
            div()
                .size_full()
                .child(
                    Checkbox::new("cb2", false).on_change(move |value, window, cx| {
                        handler(value, window, cx);
                    }),
                )
        }
    }

    #[gpui::test]
    fn click_toggles_via_handler(cx: &mut TestAppContext) {
        use std::cell::Cell;
        use std::rc::Rc;
        let seen = Rc::new(Cell::new(None::<bool>));
        let captured = seen.clone();
        let handler: TestBoolHandler = Rc::new(move |value, _w, _cx| {
            captured.set(Some(value));
        });
        let (_root, cx) = cx.add_window_view(|_window, _cx| ClickRoot(handler));
        cx.simulate_click(point(px(12.0), px(12.0)), gpui::Modifiers::default());
        assert_eq!(seen.get(), Some(true));
        let _ = CheckboxState::new(true);
    }
}
