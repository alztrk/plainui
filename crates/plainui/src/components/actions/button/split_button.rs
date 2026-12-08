//! split_button (split from `button.rs`; see the parent module docs).

use crate::components::spinner::Spinner;
use crate::components::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::connected::{ConnectedGeometry, GroupOrientation, GroupPosition};
use crate::effects::{EffectConfig, EffectView};
use crate::motion::{AnimatedView, AnimationConfig, AnimationTrigger};
use crate::style::{Style, StyleColor, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, IconSize, Radius, TextSize};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, FocusHandle, Hsla,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement,
    Rgba, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;

use super::button::*;
use super::button_config::*;
use super::core_render::*;
use super::core_types::*;
use super::group::*;
use super::icon_button::*;
use super::interaction_config::*;
use super::tests::*;
use super::toggle::*;
use super::*;

/// Main-action + dropdown split button (controlled `open` state).
pub struct SplitButton {
    pub(super) main: Button,
    pub(super) open: bool,
    pub(super) menu: Option<AnyElement>,
    pub(super) on_open_change: Option<ToggleHandler>,
    pub(super) peer_id: Option<String>,
    pub(super) tooltip: Option<TooltipSpec>,
    pub(super) styles: StyleProps,
    pub(super) on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
}

impl std::fmt::Debug for SplitButton {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplitButton")
            .field("open", &self.open)
            .field("main_label", &self.main.label)
            .finish_non_exhaustive()
    }
}

impl SplitButton {
    /// Split button whose primary action is `main` (a configured
    /// [`Button`]); the chevron toggles the `menu` panel.
    #[must_use]
    pub fn new(main: Button, open: bool) -> SplitButton {
        SplitButton {
            main,
            open,
            menu: None,
            on_open_change: None,
            peer_id: None,
            tooltip: None,
            styles: StyleProps::default(),
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
        }
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> SplitButton {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> SplitButton {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> SplitButton {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> SplitButton {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> SplitButton {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> SplitButton {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> SplitButton {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> SplitButton {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> SplitButton {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> SplitButton {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> SplitButton {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-leave handler (suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> SplitButton {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Dropdown panel content (rendered deferred, anchored below the
    /// button, when `open`).
    #[must_use]
    pub fn menu(mut self, menu: impl IntoElement) -> SplitButton {
        self.menu = Some(menu.into_any_element());
        self
    }

    /// Open-state change handler receiving the new value.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> SplitButton {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Automatic peer-state publishing id (open/disabled
    /// published from the chevron toggle path).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> SplitButton {
        self.peer_id = Some(id.into());
        self
    }

    /// Hover/focus tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> SplitButton {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }
}

impl IntoElement for SplitButton {
    type Element = Div;

    fn into_element(self) -> Div {
        let theme = resolve_theme(self.main.theme.clone());
        let main_id = self.main.id.clone();
        let tooltip_focus_handle = self.main.focus_handle.clone();
        let open = self.open;
        let on_open_change = self.on_open_change.clone();
        let main_button = self.main.joined(Join::First);
        let main_size = main_button.size;
        let split_disabled = main_button.disabled;
        let split_disabled_peer = split_disabled;
        let chevron_id: ElementId = (main_id.clone(), "chevron").into();
        // Chevron segment: a real joined button-core segment
        // (Join::Last) sharing the main segment's height, variant,
        // and outer geometry — NOT a standalone rounded IconButton
        // (its full radius + own border produced the junction
        // notches and double seam). The glyph comes from the shared
        // Icon Engine at the button's icon token size; padding is
        // compact so the segment reads as a dropdown trigger.
        let chevron_icon_px = button_icon_px(main_button.size, &theme.tokens);
        let mut chevron = Button::with_id(chevron_id, "")
            .theme(theme.clone())
            .variant(self_main_variant(&main_button))
            .size(main_button.size)
            .disabled(main_button.disabled)
            .content(
                crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronDown)
                    .size(f32::from(chevron_icon_px)),
            )
            .padding_steps(2.0)
            .joined(Join::Last);
        {
            // Shared overlay-trigger behaviour owns the
            // chevron toggle contract (controlled `open`).
            let trigger = crate::interaction::OverlayTriggerBehavior::controlled(open)
                .disabled(split_disabled);
            let peer = self.peer_id.clone();
            if let Some(handler) = on_open_change {
                chevron = chevron.on_click(move |_event, window, cx| {
                    let mut trigger = trigger;
                    if let Some(next) = trigger.toggle() {
                        if let Some(peer) = &peer {
                            crate::responsive::update_peer_state(window, peer, |peer| {
                                peer.open = next;
                                peer.disabled = split_disabled_peer;
                            });
                        }
                        handler(next, window, cx);
                    }
                });
            }
        }

        let mut root = div()
            .relative()
            .flex()
            .flex_row()
            .child(main_button)
            .child(chevron);
        if open && let Some(menu) = self.menu {
            let panel = div()
                .min_w(theme.tokens.control_height(main_size.control_size()) * 4.0)
                .rounded_token(&theme.tokens, Radius::Md)
                .bg(theme
                    .colors
                    .get(crate::semantic::SemanticColor::SurfaceElevated))
                .border_1()
                .border_theme(&theme, crate::semantic::SemanticColor::Border)
                .shadow_theme(&theme, crate::tokens::ShadowLevel::Lg)
                .p(theme.tokens.spacing(1.0))
                .child(menu);
            root = root.child(
                gpui::deferred(
                    gpui::anchored()
                        .anchor(gpui::Corner::TopLeft)
                        .offset(gpui::point(
                            px(0.0),
                            theme.tokens.control_height(main_size.control_size())
                                + theme.tokens.spacing(1.5),
                        ))
                        .child(panel),
                )
                .with_priority(1),
            );
        }
        let root = self.styles.apply_all(root, &theme, split_disabled);
        let mut root = root;
        if (self.on_mouse_enter.is_some() || self.on_mouse_leave.is_some()) && !split_disabled {
            root = crate::components::focus_watcher::wrap_hover_div(
                root.into_any_element(),
                Some((main_id.clone(), "hover").into()),
                self.on_mouse_enter.clone(),
                self.on_mouse_leave.clone(),
            );
        }
        if let Some(handle) = &tooltip_focus_handle {
            if self.on_focus.is_some() || self.on_blur.is_some() {
                root = crate::components::focus_watcher::wrap_focus_div(
                    root.into_any_element(),
                    Some((main_id.clone(), "focus").into()),
                    handle.clone(),
                    self.on_focus.clone(),
                    self.on_blur.clone(),
                );
            }
        }
        match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger_div(
                (main_id.clone(), "tooltip").into(),
                Some(theme.clone()),
                tooltip_focus_handle,
                spec,
                root.into_any_element(),
            ),
            None => root,
        }
    }
}

pub(super) fn self_main_variant(button: &Button) -> ButtonVariant {
    button.variant
}
