//! DockablePanel: panel chrome — a title bar (title, pin and
//! close actions), a content slot, and an optional right-edge
//! resize drag.
//!
//! Docking *placement* (which edge/area a panel docks into, and
//! the resulting size/position) stays app-owned: this component
//! renders chrome and reports intents (`on_close`,
//! `on_pinned_change`, `on_resize_delta`) through callbacks.
//! The resize drag mirrors the slider/resizable-panel pattern
//! (GPUI drag session + `crate::pointer_capture` ownership);
//! the app owns the resulting width and clamps it (the drawer's
//! `DragSpec` min/max live in overlay-land and are not reused
//! here, since a docked panel's size is the caller's layout
//! decision).
//!
//! Icons: close defaults to the core `X` icon and pin to the
//! core `Star` icon (no pin glyph exists in the core set yet);
//! both can be overridden with `.close_icon(..)` / `.pin_icon(..)`.

use crate::components::actions::button::IconButton;
use crate::icons::Icon;
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, AppContext, CursorStyle, DragMoveEvent, ElementId, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// Close handler (no payload; the app removes the panel).
pub type DockCloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
/// Pin-state handler receiving the new pinned value.
pub type DockPinHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Resize handler receiving the width delta in logical px
/// (current pointer x minus drag-start x; app-owned sizing).
pub type DockResizeHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// Reusable dockable panel configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DockablePanelConfig {
    /// Pinned state.
    pub pinned: Option<bool>,
    /// Show the close button (when `on_close` is set).
    pub closable: Option<bool>,
    /// Show the pin button (when `on_pinned_change` is set).
    pub pinnable: Option<bool>,
    /// Enable the right-edge resize drag.
    pub resizable_edge: Option<bool>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl DockablePanelConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> DockablePanelConfig {
        DockablePanelConfig {
            pinned: None,
            closable: None,
            pinnable: None,
            resizable_edge: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set pinned.
    #[must_use]
    pub const fn pinned(mut self, value: bool) -> DockablePanelConfig {
        self.pinned = Some(value);
        self
    }

    /// Set closable.
    #[must_use]
    pub const fn closable(mut self, value: bool) -> DockablePanelConfig {
        self.closable = Some(value);
        self
    }

    /// Set pinnable.
    #[must_use]
    pub const fn pinnable(mut self, value: bool) -> DockablePanelConfig {
        self.pinnable = Some(value);
        self
    }

    /// Set resizable edge.
    #[must_use]
    pub const fn resizable_edge(mut self, value: bool) -> DockablePanelConfig {
        self.resizable_edge = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> DockablePanelConfig {
        self.custom_variant = Some(value);
        self
    }
}

struct DockEdgeDrag;
struct DockEdgeDragGhost;

impl Render for DockEdgeDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Dockable panel chrome (title bar + content + optional resize edge).
pub struct DockablePanel {
    id: ElementId,
    theme: Option<Theme>,
    title: Option<gpui::SharedString>,
    pinned: bool,
    closable: bool,
    pinnable: bool,
    resizable_edge: bool,
    leading_slot: Option<AnyElement>,
    actions_slot: Option<AnyElement>,
    content: Option<AnyElement>,
    close_icon: Option<AnyElement>,
    pin_icon: Option<AnyElement>,
    on_close: Option<DockCloseHandler>,
    on_pinned_change: Option<DockPinHandler>,
    on_resize_delta: Option<DockResizeHandler>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for DockablePanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DockablePanel")
            .field("title", &self.title)
            .field("pinned", &self.pinned)
            .field("resizable_edge", &self.resizable_edge)
            .finish_non_exhaustive()
    }
}

impl DockablePanel {
    /// New dockable panel (empty content; set `.content(..)`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> DockablePanel {
        DockablePanel {
            id: id.into(),
            theme: None,
            title: None,
            pinned: false,
            closable: true,
            pinnable: true,
            resizable_edge: false,
            leading_slot: None,
            actions_slot: None,
            content: None,
            close_icon: None,
            pin_icon: None,
            on_close: None,
            on_pinned_change: None,
            on_resize_delta: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        }
    }

    /// Apply a reusable [`DockablePanelConfig`]: only set fields apply.
    #[must_use]
    pub fn config(mut self, config: DockablePanelConfig) -> DockablePanel {
        if let Some(v) = config.pinned {
            self.pinned = v;
        }
        if let Some(v) = config.closable {
            self.closable = v;
        }
        if let Some(v) = config.pinnable {
            self.pinnable = v;
        }
        if let Some(v) = config.resizable_edge {
            self.resizable_edge = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> DockablePanel {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> DockablePanel {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> DockablePanel {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> DockablePanel {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> DockablePanel {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> DockablePanel {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Panel title (in the chrome title bar).
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> DockablePanel {
        self.title = Some(title.into());
        self
    }

    /// Pinned state (visual only; toggle via `on_pinned_change`).
    #[must_use]
    pub fn pinned(mut self, pinned: bool) -> DockablePanel {
        self.pinned = pinned;
        self
    }

    /// Whether the close button is shown (when `on_close` is set).
    #[must_use]
    pub fn closable(mut self, closable: bool) -> DockablePanel {
        self.closable = closable;
        self
    }

    /// Whether the pin button is shown (when `on_pinned_change` is set).
    #[must_use]
    pub fn pinnable(mut self, pinnable: bool) -> DockablePanel {
        self.pinnable = pinnable;
        self
    }

    /// Enable the right-edge resize drag (see module docs).
    #[must_use]
    pub fn resizable_edge(mut self, resizable: bool) -> DockablePanel {
        self.resizable_edge = resizable;
        self
    }

    /// Leading slot in the title bar (before the title).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> DockablePanel {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Extra actions slot in the title bar (before pin/close).
    #[must_use]
    pub fn actions(mut self, element: impl IntoElement) -> DockablePanel {
        self.actions_slot = Some(element.into_any_element());
        self
    }

    /// Content slot (below the title bar, fills the panel).
    #[must_use]
    pub fn content(mut self, element: impl IntoElement) -> DockablePanel {
        self.content = Some(element.into_any_element());
        self
    }

    /// Override the close-button icon (default core `X`).
    #[must_use]
    pub fn close_icon(mut self, element: impl IntoElement) -> DockablePanel {
        self.close_icon = Some(element.into_any_element());
        self
    }

    /// Override the pin-button icon (default core `Star`).
    #[must_use]
    pub fn pin_icon(mut self, element: impl IntoElement) -> DockablePanel {
        self.pin_icon = Some(element.into_any_element());
        self
    }

    /// Close handler; its presence (with `closable`) shows the
    /// close button.
    #[must_use]
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> DockablePanel {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Pin-toggle handler receiving the new pinned value; its
    /// presence (with `pinnable`) shows the pin button.
    #[must_use]
    pub fn on_pinned_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> DockablePanel {
        self.on_pinned_change = Some(Rc::new(handler));
        self
    }

    /// Resize handler receiving the width delta in logical px
    /// during a right-edge drag (app-owned sizing/clamping).
    #[must_use]
    pub fn on_resize_delta(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> DockablePanel {
        self.on_resize_delta = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for DockablePanel {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let comp_theme = self.theme.clone();
        let comp_id = self.id.clone();
        let icon_px = tokens.control_height(ControlSize::Sm);

        let mut title_bar = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .px(tokens.spacing(2.0))
            .py(tokens.spacing(1.0))
            .border_b_1()
            .border_color(colors.get(SemanticColor::Border))
            .bg(if self.pinned {
                colors.get(SemanticColor::Muted)
            } else {
                colors.get(SemanticColor::Surface)
            });
        if let Some(leading) = self.leading_slot.take() {
            title_bar = title_bar.child(div().flex().items_center().child(leading));
        }
        if let Some(title) = &self.title {
            title_bar = title_bar.child(
                div()
                    .flex_1()
                    .typography_token(tokens, TextSize::Sm, Weight::SemiBold, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::Foreground)
                    .child(title.clone()),
            );
        } else {
            title_bar = title_bar.child(div().flex_1());
        }
        if let Some(actions) = self.actions_slot.take() {
            title_bar = title_bar.child(div().flex().items_center().child(actions));
        }
        if self.pinnable
            && let Some(pin_handler) = self.on_pinned_change.clone()
        {
            let next_pinned = !self.pinned;
            let pin_element = match self.pin_icon.take() {
                Some(icon) => icon,
                None => Icon::Star.size(f32::from(icon_px) * 0.6).into_any_element(),
            };
            title_bar = title_bar.child(
                IconButton::new((comp_id.clone(), "pin"), pin_element)
                    .theme(resolve_theme(comp_theme.clone()))
                    .accessible_label("Toggle pin")
                    .on_click(move |_event, window, cx| {
                        pin_handler(next_pinned, window, cx);
                    }),
            );
        }
        if self.closable
            && let Some(close_handler) = self.on_close.clone()
        {
            let close_element = match self.close_icon.take() {
                Some(icon) => icon,
                None => Icon::X.size(f32::from(icon_px) * 0.6).into_any_element(),
            };
            title_bar = title_bar.child(
                IconButton::new((comp_id.clone(), "close"), close_element)
                    .theme(resolve_theme(comp_theme.clone()))
                    .accessible_label("Close panel")
                    .on_click(move |_event, window, cx| {
                        close_handler(window, cx);
                    }),
            );
        }

        let mut body = div().flex().flex_row().flex_1().min_h(px(0.0));
        let mut column = div().flex().flex_col().flex_1().min_w(px(0.0));
        column = column.child(title_bar);
        if let Some(content) = self.content.take() {
            column = column.child(div().flex_1().min_h(px(0.0)).child(content));
        }
        body = body.child(column);

        let capture_owner = format!("dockable-panel:{comp_id:?}");
        let drag_start: Rc<Cell<Option<f32>>> = Rc::new(Cell::new(None));
        if self.resizable_edge && self.on_resize_delta.is_some() {
            let down_owner = capture_owner.clone();
            let start_for_down = drag_start.clone();
            let mut edge = div()
                .id((comp_id.clone(), "resize-edge"))
                .w(px(6.0))
                .h_full()
                .cursor(CursorStyle::ResizeLeftRight)
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, _cx| {
                        start_for_down.set(Some(f32::from(event.position.x)));
                        crate::pointer_capture::acquire(window, down_owner.clone(), |_w, _cx| {});
                    },
                )
                .on_drag(DockEdgeDrag, |_value, _offset, _window, cx| {
                    cx.new(|_cx| DockEdgeDragGhost)
                })
                .on_mouse_up(MouseButton::Left, {
                    let up_owner = capture_owner.clone();
                    let start_for_up = drag_start.clone();
                    move |_event: &MouseUpEvent, window, _cx| {
                        start_for_up.set(None);
                        crate::pointer_capture::release(window, &up_owner);
                    }
                });
            edge = edge.rounded_token(tokens, Radius::Sm);
            body = body.child(edge);
        }

        let mut root = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .size_full()
            .bg(colors.get(SemanticColor::Surface))
            .border_1()
            .border_color(colors.get(SemanticColor::Border))
            .child(body);

        if self.resizable_edge
            && let Some(resize_handler) = self.on_resize_delta.clone()
        {
            let drag_owner = capture_owner.clone();
            let start_for_move = drag_start.clone();
            root = root
                .on_drag_move::<DockEdgeDrag>({
                    move |event: &DragMoveEvent<DockEdgeDrag>, window, cx| {
                        if let Some(start_x) = start_for_move.get() {
                            let delta = f32::from(event.event.position.x) - start_x;
                            resize_handler(delta, window, cx);
                        }
                    }
                })
                .on_mouse_up(
                    MouseButton::Left,
                    move |_event: &MouseUpEvent, window, _cx| {
                        crate::pointer_capture::release(window, &drag_owner);
                    },
                );
        }

        let a11y_info = self.accessibility.clone();
        let styled = self.styles.apply_all(root, &theme, false);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, None)
    }
}
