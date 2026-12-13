//! toggle (split from `button.rs`; see the parent module docs).

use crate::components::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::connected::GroupOrientation;
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{AnyElement, App, ClickEvent, ElementId, FocusHandle, IntoElement, Window};
use std::rc::Rc;

use super::core_render::*;
use super::core_types::*;
use super::group::*;
use super::*;

/// Pressable toggle button (controlled `selected` state).
pub struct ToggleButton {
    pub(super) id: ElementId,
    pub(super) theme: Option<Theme>,
    pub(super) variant: ButtonVariant,
    pub(super) size: ButtonSize,
    pub(super) label: Option<gpui::SharedString>,
    pub(super) leading: Option<AnyElement>,
    pub(super) trailing: Option<AnyElement>,
    pub(super) selected: bool,
    pub(super) disabled: bool,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) on_change: Option<ToggleHandler>,
    pub(super) on_click: Option<ClickHandler>,
    pub(super) tooltip: Option<TooltipSpec>,
    pub(super) styles: StyleProps,
    pub(super) loading_indicator: Option<AnyElement>,
    pub(super) loading: bool,
    pub(super) on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_key_down: Option<KeyDownHandler>,
    pub(super) on_key_up: Option<KeyUpHandler>,
    pub(super) on_mouse_move: Option<MouseMoveHandler>,
    pub(super) handle: Option<ToggleHandle>,
    pub(super) peer_id: Option<String>,
    pub(super) structure: ButtonStructure,
    pub(super) behavior: ButtonBehavior,
    pub(super) accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for ToggleButton {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToggleButton")
            .field("selected", &self.selected)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl ToggleButton {
    /// Controlled toggle button; update `selected` from `on_change`.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<gpui::SharedString>,
        selected: bool,
    ) -> ToggleButton {
        ToggleButton {
            id: id.into(),
            theme: None,
            variant: ButtonVariant::Soft,
            size: ButtonSize::Md,
            label: Some(label.into()),
            leading: None,
            trailing: None,
            selected,
            disabled: false,
            focus_handle: None,
            on_change: None,
            on_click: None,
            handle: None,
            tooltip: None,
            styles: StyleProps::default(),
            peer_id: None,
            structure: ButtonStructure::new(),
            behavior: ButtonBehavior::new(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::ToggleButton,
            ),
            loading_indicator: None,
            loading: false,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_key_down: None,
            on_key_up: None,
            on_mouse_move: None,
        }
    }

    /// Loading state (spinner replaces the leading slot;
    /// activation gating follows the behavioral variant).
    #[must_use]
    pub fn loading(mut self, loading: bool) -> ToggleButton {
        self.loading = loading;
        self
    }

    /// Uncontrolled toggle backed by a shared [`ToggleHandle`].
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        label: impl Into<gpui::SharedString>,
        handle: ToggleHandle,
    ) -> ToggleButton {
        ToggleButton {
            handle: Some(handle),
            ..ToggleButton::new(id, label, false)
        }
    }

    /// Apply a reusable [`ButtonConfig`] (the shared button-family
    /// config): only set fields are applied; later builders override
    /// the config. Honest subset — this struct has button-core slots
    /// for `variant`/`size`/`styles`/`disabled`/`loading`/`tooltip`/
    /// `accessibility`, applied exactly as [`Button::config`] applies
    /// them (there is no shared applier to call: `Button::config` is
    /// inline on `Button` and its fields differ). Skipped, with no
    /// slot to apply to: `cursor` (render hardcodes `cursor: None` and
    /// there is no cursor builder), `custom_variant`/`radius` (render
    /// hardcodes `radius_override: None`; the plain style is
    /// `styles.effective(..)`), `full_width` (render hardcodes
    /// `full_width: false`), and `motion`/`effect` (no wrap fields or
    /// render wrap on this component).
    ///
    /// Constructor note: [`ToggleButton::new`] deliberately does NOT
    /// auto-apply the global `[components.button]` defaults
    /// (`ButtonDefaults`): it does not delegate to `Button::with_id`/
    /// `apply_config_defaults`, its built-in variant is `Soft`
    /// (selected state renders primary; not `Solid`), and there is
    /// no shared applier for a non-`Button` struct — so no mapping
    /// is invented here.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // builder consumes config by value by design (config-builder pattern)
    pub fn config(mut self, config: ButtonConfig) -> ToggleButton {
        if let Some(variant) = config.variant {
            self.variant = variant;
        }
        if let Some(size) = config.size {
            self.size = size;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(disabled) = config.disabled {
            self.disabled = disabled;
        }
        if let Some(loading) = config.loading {
            self.loading = loading;
        }
        if let Some(tooltip) = config.tooltip {
            self = self.tooltip(tooltip);
        }
        self
    }

    /// Hover tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> ToggleButton {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }

    /// Reusable style overrides (merged over the component variant; see
    /// `plainui::style::Style`). May be called repeatedly; later calls win.
    #[must_use]
    pub fn style(mut self, style: Style) -> ToggleButton {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> ToggleButton {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> ToggleButton {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> ToggleButton {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> ToggleButton {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> ToggleButton {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> ToggleButton {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`]
    /// (merged over the base style while disabled).
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> ToggleButton {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Loading indicator slot (replaces the built-in spinner while loading).
    #[must_use]
    pub fn loading_indicator(mut self, element: impl IntoElement) -> ToggleButton {
        self.loading_indicator = Some(element.into_any_element());
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> ToggleButton {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> ToggleButton {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (pointer entered the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Automatic peer-state publishing id (hover/focus/loading/
    /// disabled published from the shared behaviour).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> ToggleButton {
        self.peer_id = Some(id.into());
        self
    }

    /// Mouse-leave handler (pointer left the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Key-down handler (fires only while this component holds focus,
    /// and only when a focus handle is set).
    #[must_use]
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_key_down = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-move handler (fires while the pointer moves over the
    /// component; suppressed while disabled/loading via core gating).
    #[must_use]
    pub fn on_mouse_move(
        mut self,
        handler: impl Fn(&gpui::MouseMoveEvent, &mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_mouse_move = Some(std::rc::Rc::new(handler));
        self
    }

    /// Key-up handler (fires while focused).
    #[must_use]
    pub fn on_key_up(
        mut self,
        handler: impl Fn(&gpui::KeyUpEvent, &mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_key_up = Some(std::rc::Rc::new(handler));
        self
    }

    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ToggleButton {
        self.theme = Some(theme);
        self
    }

    /// Visual variant (selected state always renders primary).
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> ToggleButton {
        self.variant = variant;
        self
    }

    /// Structural variant (icon placement + content alignment).
    #[must_use]
    pub fn structure(mut self, structure: ButtonStructure) -> Self {
        self.structure = structure;
        self
    }

    /// Icon placement (leading/trailing/above/below the label).
    #[must_use]
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.structure.icon_position = position;
        self
    }

    /// Content alignment within the button surface.
    #[must_use]
    pub fn content_alignment(mut self, alignment: ContentAlignment) -> Self {
        self.structure.content_alignment = alignment;
        self
    }

    /// Behavioral variant (loading activation policy).
    #[must_use]
    pub fn behavior(mut self, behavior: ButtonBehavior) -> Self {
        self.behavior = behavior;
        self
    }

    /// Whether activation is blocked while loading (default
    /// true). When false, clicks/semantic invokes run during
    /// loading (visual loading state unchanged).
    #[must_use]
    pub fn loading_blocks_activation(mut self, blocks: bool) -> Self {
        self.behavior.loading_blocks_activation = blocks;
        self
    }

    /// Named structural variant from the active config
    /// (`[variants.button.<name>.structure]`); unknown names
    /// leave the structure unchanged.
    #[must_use]
    pub fn structure_variant(mut self, name: &str) -> Self {
        if let Some(structure) = crate::config::current().button_structure_named(name) {
            self.structure = structure;
        }
        self
    }

    /// Named behavioral variant from the active config
    /// (`[variants.button.<name>.behavior]`); unknown names
    /// leave the behaviour unchanged.
    #[must_use]
    pub fn behavior_variant(mut self, name: &str) -> Self {
        if let Some(behavior) = crate::config::current().button_behavior_named(name) {
            self.behavior = behavior;
        }
        self
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`): its disabled /
    /// loading flags seed this button's state (later builders
    /// override). Unknown names leave the button unchanged.
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> Self {
        if let Some(preset) = crate::config::current().behavior_preset_named(name) {
            if let Some(disabled) = preset.disabled {
                self.disabled = disabled;
            }
            if let Some(loading) = preset.loading {
                self.loading = loading;
            }
        }
        self
    }

    /// Dimensional size.
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> ToggleButton {
        self.size = size;
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> ToggleButton {
        self.disabled = disabled;
        self
    }

    /// Icon/content before the label.
    #[must_use]
    pub fn leading_icon(mut self, icon: impl IntoElement) -> ToggleButton {
        self.leading = Some(icon.into_any_element());
        self
    }

    /// Leading icon (alias for `leading_icon`).
    #[must_use]
    pub fn icon(self, icon: impl IntoElement) -> ToggleButton {
        self.leading_icon(icon)
    }

    /// Focus handle for keyboard activation.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> ToggleButton {
        self.focus_handle = Some(handle);
        self
    }

    /// Toggle handler receiving the new value (controlled state).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Raw click handler (in addition to `on_change`).
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for ToggleButton {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // toggle assembly + press/keyboard wiring in one pass
    fn into_element(self) -> AnyElement {
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name.clone_from(&self.label);
        }
        let selected = self
            .handle
            .as_ref()
            .map_or(self.selected, ToggleHandle::get);
        a11y_info.checked = Some(selected);
        a11y_info.selected = Some(selected);
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let handle = self.handle.clone();
        let on_change = self.on_change.clone();
        let on_click = self.on_click.clone();
        let tooltip_focus_handle = self.focus_handle.clone();
        let behavior = {
            let tri = if selected {
                crate::interaction::TriState::Checked
            } else {
                crate::interaction::TriState::Unchecked
            };
            crate::interaction::ToggleBehavior::new(crate::interaction::ToggleBehaviorConfig {
                checked: if self.handle.is_none() {
                    Some(tri)
                } else {
                    None
                },
                default_checked: Some(tri),
                disabled: self.disabled,
                read_only: false,
                allow_indeterminate: false,
            })
        };
        let toggle_peer = self.peer_id.clone();
        let wrapped: Option<ClickHandler> = if self.disabled {
            None
        } else {
            Some(Rc::new(
                move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                    let mut behavior = behavior;
                    if let Some(next) = behavior.toggle() {
                        if let Some(handle) = &handle {
                            handle.set(next.is_checked());
                        }
                        if let Some(peer) = &toggle_peer {
                            crate::responsive::update_peer_state(window, peer, |peer| {
                                peer.checked = next.is_checked();
                                peer.selected = next.is_checked();
                            });
                        }
                        if let Some(handler) = &on_change {
                            handler(next.is_checked(), window, cx);
                        }
                    }
                },
            ))
        };
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let wrapped_click = wrapped.clone();
            let disabled = self.disabled;
            std::rc::Rc::new(move |action, bounds, window, cx| {
                use crate::semantic_actions::{ActionError, SemanticAction};
                if disabled {
                    return Err(ActionError::Disabled);
                }
                match action {
                    SemanticAction::Invoke | SemanticAction::Toggle => match &wrapped_click {
                        Some(handler) => {
                            handler(
                                &gpui::ClickEvent::Keyboard(gpui::KeyboardClickEvent {
                                    button: gpui::KeyboardButton::Enter,
                                    bounds,
                                }),
                                window,
                                cx,
                            );
                            Ok(())
                        }
                        None => Err(ActionError::Unsupported),
                    },
                    _ => Err(ActionError::Unsupported),
                }
            })
        };
        let core = render_button_core(CoreParams {
            id: self.id.clone(),
            theme: resolve_theme(self.theme.clone()),
            variant: self.variant,
            size: self.size,
            disabled: self.disabled,
            loading: self.loading,
            loading_indicator: self.loading_indicator,
            full_width: false,
            join: Join::None,
            group_orientation: GroupOrientation::Horizontal,
            padding_steps_override: None,
            selected,
            leading: self.leading,
            main: label_element(
                &resolve_theme(self.theme.clone()),
                self.label.clone().unwrap_or_default(),
                self.variant,
            ),
            trailing: self.trailing,
            focus_handle: self.focus_handle,
            cursor: None,
            style_override: ButtonStyleOverride::default(),
            customize: None,
            on_click: wrapped,
            on_double_click: None,
            on_mouse_down: None,
            on_mouse_up: None,
            on_mouse_up_out: None,
            on_hover: None,
            peer_id: self.peer_id.clone(),
            structure: self.structure,
            behavior: self.behavior,
            plain_style: self.styles.effective(self.disabled),
            radius_override: None,
            on_focus: self.on_focus.clone(),
            on_blur: self.on_blur.clone(),
            on_mouse_enter: self.on_mouse_enter.clone(),
            on_mouse_leave: self.on_mouse_leave.clone(),
            on_key_down: self.on_key_down.clone(),
            on_key_up: self.on_key_up.clone(),
            on_mouse_move: self.on_mouse_move.clone(),
            hover_plain_style: self.styles.hover,
            focus_plain_style: self.styles.focus,
            active_plain_style: self.styles.active,
        });
        let wrapped = match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger(
                (self.id.clone(), "tooltip").into(),
                self.theme.clone(),
                tooltip_focus_handle,
                spec,
                core.into_any_element(),
            )
            .into_any_element(),
            None => core.into_any_element(),
        };
        crate::accessibility::wrap_accessible_with_actions(
            wrapped,
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}
