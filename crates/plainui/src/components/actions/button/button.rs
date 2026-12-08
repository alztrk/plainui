//! button (split from `button.rs`; see the parent module docs).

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

use super::button_config::*;
use super::core_render::*;
use super::core_types::*;
use super::group::*;
use super::icon_button::*;
use super::interaction_config::*;
use super::split_button::*;
use super::tests::*;
use super::toggle::*;
use super::*;

/// A push button: text, icon combinations, custom content, loading and
/// disabled states, on top of GPUI mouse/keyboard click handling.
///
/// Minimal (id derived from the label):
///
/// ```rust
/// use plainui::prelude::*;
/// let save = Button::new("Save");
/// ```
///
/// Standard (variant/size/disabled chain):
///
/// ```rust
/// use plainui::prelude::*;
/// let button = Button::new("Save")
///     .variant(ButtonVariant::Secondary)
///     .size(ButtonSize::Lg)
///     .disabled(false);
/// ```
///
/// Advanced (semantic colour role + click handler):
///
/// ```rust
/// use plainui::prelude::*;
/// let button = Button::new("Delete")
///     .color_role(SemanticColor::Destructive)
///     .on_click(|_event, _window, _cx| {});
/// ```
#[allow(clippy::struct_excessive_bools)] // disabled/loading/full-width are independent UI states
pub struct Button {
    pub(super) id: ElementId,
    pub(super) theme: Option<Theme>,
    pub(super) variant: ButtonVariant,
    pub(super) size: ButtonSize,
    pub(super) label: Option<gpui::SharedString>,
    pub(super) content: Option<AnyElement>,
    pub(super) leading: Option<AnyElement>,
    pub(super) trailing: Option<AnyElement>,
    pub(super) disabled: bool,
    pub(super) loading: bool,
    pub(super) full_width: bool,
    pub(super) join: Join,
    pub(super) join_orientation: GroupOrientation,
    pub(super) padding_steps_override: Option<f32>,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) cursor: Option<CursorStyle>,
    pub(super) style_override: ButtonStyleOverride,
    pub(super) customize: Option<CustomizeHandler>,
    pub(super) on_click: Option<ClickHandler>,
    pub(super) on_double_click: Option<ClickHandler>,
    pub(super) on_mouse_down: Option<MouseDownHandler>,
    pub(super) on_mouse_up: Option<MouseUpHandler>,
    pub(super) on_hover: Option<HoverHandler>,
    pub(super) color_role: Option<crate::semantic::SemanticColor>,
    pub(super) tooltip: Option<TooltipSpec>,
    pub(super) styles: StyleProps,
    pub(super) on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_key_down: Option<KeyDownHandler>,
    pub(super) on_key_up: Option<KeyUpHandler>,
    pub(super) on_mouse_move: Option<MouseMoveHandler>,
    pub(super) custom_variant_style: Option<Style>,
    pub(super) radius_override: Option<crate::tokens::Radius>,
    pub(super) loading_indicator: Option<AnyElement>,
    pub(super) motion: Option<(AnimationConfig, AnimationTrigger)>,
    pub(super) effect: Option<EffectConfig>,
    pub(super) peer_id: Option<String>,
    pub(super) structure: ButtonStructure,
    pub(super) behavior: ButtonBehavior,
    pub(super) accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Button")
            .field("variant", &self.variant)
            .field("size", &self.size)
            .field("label", &self.label)
            .field("disabled", &self.disabled)
            .field("loading", &self.loading)
            .finish_non_exhaustive()
    }
}

impl Button {
    /// Button with a text label. The element id is derived from the
    /// label (stable across frames, unique per distinct label on the
    /// page). For duplicate labels use [`Button::with_id`].
    #[must_use]
    pub fn new(label: impl Into<gpui::SharedString>) -> Button {
        let label: gpui::SharedString = label.into();
        Button::with_id(ElementId::from(label.clone()), label)
    }

    /// Button with an explicit element id (for duplicate labels).
    #[must_use]
    pub fn with_id(id: impl Into<ElementId>, label: impl Into<gpui::SharedString>) -> Button {
        Button {
            id: id.into(),
            theme: None,
            variant: ButtonVariant::Solid,
            size: ButtonSize::Md,
            label: Some(label.into()),
            content: None,
            leading: None,
            trailing: None,
            disabled: false,
            loading: false,
            full_width: false,
            join: Join::None,
            join_orientation: GroupOrientation::Horizontal,
            padding_steps_override: None,
            focus_handle: None,
            cursor: None,
            style_override: ButtonStyleOverride::default(),
            customize: None,
            on_click: None,
            on_double_click: None,
            on_mouse_down: None,
            on_mouse_up: None,
            on_hover: None,
            color_role: None,
            tooltip: None,
            styles: StyleProps::default(),
            peer_id: None,
            structure: ButtonStructure::new(),
            behavior: ButtonBehavior::new(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Button,
            ),
            loading_indicator: None,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_key_down: None,
            on_key_up: None,
            on_mouse_move: None,
            custom_variant_style: None,
            radius_override: None,
            motion: None,
            effect: None,
        }
        .apply_config_defaults()
    }

    /// Hover tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> Button {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }

    /// Reusable style overrides (merged over the component variant; see
    /// `plainui::style::Style`). May be called repeatedly; later calls win.
    #[must_use]
    pub fn style(mut self, style: Style) -> Button {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Button {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Button {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Button {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Button {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Button {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Button {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`]
    /// (merged over the base style while disabled).
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Button {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`ButtonConfig`] (only set fields are applied;
    /// later builders override the config).
    #[must_use]
    pub fn config(mut self, config: ButtonConfig) -> Button {
        if let Some(variant) = config.variant {
            self.variant = variant;
        }
        if let Some(size) = config.size {
            self.size = size;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(style) = config.custom_variant {
            self.custom_variant_style = Some(style);
        }
        if let Some(radius) = config.radius {
            self.radius_override = Some(radius);
        }
        if let Some(disabled) = config.disabled {
            self.disabled = disabled;
        }
        if let Some(loading) = config.loading {
            self.loading = loading;
        }
        if let Some(full_width) = config.full_width {
            self.full_width = full_width;
        }
        if let Some(cursor) = config.cursor {
            self.cursor = Some(cursor);
        }
        if let Some(tooltip) = config.tooltip {
            self = self.tooltip(tooltip);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(effect);
        }
        self
    }

    /// Loading indicator slot (replaces the built-in spinner while loading).
    #[must_use]
    pub fn loading_indicator(mut self, element: impl IntoElement) -> Button {
        self.loading_indicator = Some(element.into_any_element());
        self
    }

    /// Leading icon (alias for `leading_icon`); accepts core
    /// `Icon`s, pack icons (`lucide::Save`), and styled configs.
    #[must_use]
    pub fn icon(self, icon: impl IntoElement) -> Button {
        self.leading_icon(icon)
    }

    /// Alias for `leading_icon`.
    #[must_use]
    pub fn leading(self, icon: impl IntoElement) -> Button {
        self.leading_icon(icon)
    }

    /// Alias for `trailing_icon`.
    #[must_use]
    pub fn trailing(self, icon: impl IntoElement) -> Button {
        self.trailing_icon(icon)
    }

    /// Apply `[components.button]` defaults from the active config
    /// (variant/size/radius) when they were not explicitly set builders-side.
    fn apply_config_defaults(mut self) -> Button {
        let config = crate::config::current();
        if let Some(variant) = &config.button.variant {
            match variant.trim().to_lowercase().as_str() {
                "solid" => self.variant = ButtonVariant::Solid,
                "secondary" => self.variant = ButtonVariant::Secondary,
                "soft" => self.variant = ButtonVariant::Soft,
                "outline" => self.variant = ButtonVariant::Outline,
                "ghost" => self.variant = ButtonVariant::Ghost,
                "link" => self.variant = ButtonVariant::Link,
                "destructive" => self.variant = ButtonVariant::Destructive,
                "elevated" => self.variant = ButtonVariant::Elevated,
                "gradient" => self.variant = ButtonVariant::Gradient,
                custom => {
                    if let Some(style) = config.button_variant_named(custom) {
                        self.custom_variant_style = Some(style);
                    }
                }
            }
        }
        if let Some(size) = &config.button.size {
            self.size = match size.trim().to_lowercase().as_str() {
                "xs" => ButtonSize::Xs,
                "sm" => ButtonSize::Sm,
                "lg" => ButtonSize::Lg,
                "xl" => ButtonSize::Xl,
                _ => ButtonSize::Md,
            };
        }
        if let Some(radius) = config.button.radius {
            self.radius_override = Some(radius);
        }
        if let Some(name) = &config.button.motion {
            if let Some(animation) = config.animation_named(name) {
                self.motion = Some((animation, AnimationTrigger::Mount));
            }
        }
        if let Some(name) = &config.button.effect {
            if let Some(effect) = config.effect_named(name) {
                self.effect = Some(effect);
            }
        }
        self
    }

    /// Custom variant style (theme-resolved at render; merged under
    /// `.style(..)` overrides). Pairs with reusable const styles:
    /// `Button::new("Delete").custom_variant(DANGER_STYLE)`.
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Button {
        self.custom_variant_style = Some(style);
        self
    }

    /// Radius token override for this button.
    #[must_use]
    pub fn radius_token(mut self, radius: crate::tokens::Radius) -> Button {
        self.radius_override = Some(radius);
        self
    }

    /// Background colour shortcut (delegates to `.style(..)`).
    #[must_use]
    pub fn bg(mut self, color: impl Into<StyleColor>) -> Button {
        self.styles.style = self.styles.style.merge(Style::new().bg(color.into()));
        self
    }

    /// Text colour shortcut (delegates to `.style(..)`).
    #[must_use]
    pub fn text_color(mut self, color: impl Into<StyleColor>) -> Button {
        self.styles.style = self
            .styles
            .style
            .merge(Style::new().text_color(color.into()));
        self
    }

    /// Corner radius shortcut in logical px (delegates to `.style(..)`).
    #[must_use]
    pub fn rounded_px(self, value: f32) -> Button {
        self.style(Style::new().rounded(value))
    }

    /// Horizontal padding shortcut in logical px (delegates to `.style(..)`).
    #[must_use]
    pub fn px(self, value: f32) -> Button {
        self.style(Style::new().px(value))
    }

    /// Vertical padding shortcut in logical px (delegates to `.style(..)`).
    #[must_use]
    pub fn py(self, value: f32) -> Button {
        self.style(Style::new().py(value))
    }

    /// Semantic colour role for background/foreground (shortcut for a
    /// `ButtonStyleOverride` pair; explicit overrides still win).
    #[must_use]
    pub fn color_role(mut self, role: crate::semantic::SemanticColor) -> Button {
        self.color_role = Some(role);
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Button {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Button {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (pointer entered the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Button {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Automatic peer-state publishing id (hover/focus/loading/
    /// disabled published from the shared behaviour).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> Button {
        self.peer_id = Some(id.into());
        self
    }

    /// Mouse-leave handler (pointer left the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Button {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Key-down handler (fires only while this component holds focus,
    /// and only when a focus handle is set).
    #[must_use]
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_key_down = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-move handler (fires while the pointer moves over the
    /// component; suppressed while disabled/loading via core gating).
    #[must_use]
    pub fn on_mouse_move(
        mut self,
        handler: impl Fn(&gpui::MouseMoveEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_mouse_move = Some(std::rc::Rc::new(handler));
        self
    }

    /// Key-up handler (fires while focused).
    #[must_use]
    pub fn on_key_up(
        mut self,
        handler: impl Fn(&gpui::KeyUpEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_key_up = Some(std::rc::Rc::new(handler));
        self
    }

    /// Theme for colours/tokens (defaults to light; pass the app theme).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Button {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Button {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Button {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Button {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Button {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Visual variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Button {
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
    pub fn size(mut self, size: ButtonSize) -> Button {
        self.size = size;
        self
    }

    /// Disabled buttons render muted, never fire events, and show the
    /// not-allowed cursor.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Button {
        self.disabled = disabled;
        self
    }

    /// Loading buttons show a spinner in the leading slot and do not
    /// fire click events.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> Button {
        self.loading = loading;
        self
    }

    /// Stretch to the container width.
    #[must_use]
    pub fn full_width(mut self, full_width: bool) -> Button {
        self.full_width = full_width;
        self
    }

    /// Icon/content before the label.
    #[must_use]
    pub fn leading_icon(mut self, icon: impl IntoElement) -> Button {
        self.leading = Some(icon.into_any_element());
        self
    }

    /// Icon/content after the label.
    #[must_use]
    pub fn trailing_icon(mut self, icon: impl IntoElement) -> Button {
        self.trailing = Some(icon.into_any_element());
        self
    }

    /// Replace label+icons with fully custom content.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Button {
        self.content = Some(content.into_any_element());
        self
    }

    /// Focus handle enabling tab focus, focus ring, and keyboard clicks.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Button {
        self.focus_handle = Some(handle);
        self
    }

    /// Override the pointer cursor (disabled always wins).
    #[must_use]
    pub fn cursor(mut self, cursor: CursorStyle) -> Button {
        self.cursor = Some(cursor);
        self
    }

    /// Colour overrides (over variant/theme defaults).
    #[must_use]
    pub fn style_override(mut self, style_override: ButtonStyleOverride) -> Button {
        self.style_override = style_override;
        self
    }

    /// Escape hatch: transform the fully-styled GPUI element (any GPUI
    /// style can still be applied or replaced after PlainUI defaults).
    #[must_use]
    pub fn customize(
        mut self,
        customize: impl Fn(Stateful<Div>) -> Stateful<Div> + 'static,
    ) -> Button {
        self.customize = Some(Rc::new(customize));
        self
    }

    /// Click handler (mouse and keyboard clicks, when focused).
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Double-click handler (mouse `click_count >= 2`); falls back to
    /// the single-click handler otherwise.
    #[must_use]
    pub fn on_double_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_double_click = Some(Rc::new(handler));
        self
    }

    /// Mouse-down handler (left button; suppressed when disabled/loading).
    #[must_use]
    pub fn on_mouse_down(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_mouse_down = Some(Rc::new(handler));
        self
    }

    /// Mouse-up handler (left button; suppressed when disabled/loading).
    #[must_use]
    pub fn on_mouse_up(
        mut self,
        handler: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_mouse_up = Some(Rc::new(handler));
        self
    }

    /// Hover handler receiving `true` on enter, `false` on leave.
    #[must_use]
    pub fn on_hover(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Button {
        self.on_hover = Some(Rc::new(handler));
        self
    }

    /// Mark as part of a joined group (internal; set by `ButtonGroup`).
    pub(crate) fn joined(mut self, join: Join) -> Button {
        self.join = join;
        self.join_orientation = GroupOrientation::Horizontal;
        self
    }

    /// Mark as part of a joined group along `orientation`
    /// (internal; set by vertical `ButtonGroup`).
    pub(crate) fn joined_oriented(mut self, join: Join, orientation: GroupOrientation) -> Button {
        self.join = join;
        self.join_orientation = orientation;
        self
    }

    /// Horizontal padding override in spacing steps (replaces the
    /// size's default padding; used by compact segments such as
    /// the SplitButton chevron).
    #[must_use]
    pub fn padding_steps(mut self, steps: f32) -> Button {
        self.padding_steps_override = Some(steps.max(0.0));
        self
    }
}

/// Semantic-action handler for plain buttons: Invoke runs the
/// component's own click handler with a keyboard click event
/// (the same shape GPUI produces for Enter/Space activation).
pub(super) fn button_semantic_handler(
    on_click: Option<ClickHandler>,
    disabled: bool,
    loading: bool,
    loading_blocks_activation: bool,
) -> crate::semantic_actions::SemanticActionHandler {
    std::rc::Rc::new(move |action, bounds, window, cx| {
        use crate::semantic_actions::{ActionError, SemanticAction};
        if disabled {
            return Err(ActionError::Disabled);
        }
        match action {
            SemanticAction::Invoke => {
                // Shared pressable gate (loading blocks like
                // disabled, on every activation path).
                let mut pressable = crate::interaction::PressableBehavior::new();
                pressable.set_disabled(disabled);
                pressable.set_loading(loading && loading_blocks_activation);
                pressable.handle_action(action)?;
                match &on_click {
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
                }
            }
            _ => Err(ActionError::Unsupported),
        }
    })
}

impl IntoElement for Button {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let button_id = self.id.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let is_disabled = self.disabled;
        let motion_focus = self.focus_handle.clone();
        let fx_theme = resolve_theme(self.theme.clone());
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name = self.label.clone();
        }
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let main = match self.content {
            Some(content) => content,
            None => label_element(
                &resolve_theme(self.theme.clone()),
                self.label.clone().unwrap_or_default(),
                self.variant,
            ),
        };
        let tooltip_focus_handle = self.focus_handle.clone();
        let mut style_override = self.style_override;
        if let Some(role) = self.color_role {
            let theme = resolve_theme(self.theme.clone());
            if style_override.background.is_none() {
                style_override.background = Some(theme.colors.get(role));
            }
            if style_override.foreground.is_none() {
                style_override.foreground = Some(theme.colors.get(foreground_role(role)));
            }
        }
        let semantic_handler = button_semantic_handler(
            self.on_click.clone(),
            self.disabled,
            self.loading,
            self.behavior.loading_blocks_activation,
        );
        let core = render_button_core(CoreParams {
            id: self.id.clone(),
            theme: resolve_theme(self.theme.clone()),
            variant: self.variant,
            size: self.size,
            disabled: self.disabled,
            loading: self.loading,
            loading_indicator: self.loading_indicator,
            full_width: self.full_width,
            join: self.join,
            group_orientation: self.join_orientation,
            padding_steps_override: self.padding_steps_override,
            selected: false,
            leading: self.leading,
            main,
            trailing: self.trailing,
            focus_handle: self.focus_handle,
            cursor: self.cursor,
            style_override,
            customize: self.customize,
            on_click: self.on_click,
            on_double_click: self.on_double_click,
            on_mouse_down: self.on_mouse_down,
            on_mouse_up: self.on_mouse_up,
            on_hover: self.on_hover,
            on_focus: self.on_focus.clone(),
            on_blur: self.on_blur.clone(),
            on_mouse_enter: self.on_mouse_enter.clone(),
            on_mouse_leave: self.on_mouse_leave.clone(),
            on_key_down: self.on_key_down.clone(),
            on_key_up: self.on_key_up.clone(),
            on_mouse_move: self.on_mouse_move.clone(),
            peer_id: self.peer_id.clone(),
            structure: self.structure,
            behavior: self.behavior,
            plain_style: self
                .custom_variant_style
                .unwrap_or_default()
                .merge(self.styles.effective(self.disabled)),
            radius_override: self.radius_override,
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
            ),
            None => core,
        };
        let mut element = wrapped.into_any_element();
        if let Some(effect) = effect_cfg {
            element = EffectView::new(
                crate::motion::derived_element_id(&button_id, "effect"),
                element,
                effect,
            )
            .theme(fx_theme)
            .into_any_element();
        }
        if let Some((config, trigger)) = motion_cfg {
            if !is_disabled {
                let mut view = AnimatedView::new(
                    crate::motion::derived_element_id(&button_id, "motion"),
                    element,
                    config,
                    trigger,
                );
                if trigger == AnimationTrigger::Focus {
                    if let Some(handle) = motion_focus {
                        view = view.focus_handle(handle);
                    }
                }
                element = view.into_any_element();
            }
        }
        crate::accessibility::wrap_accessible_with_actions(
            element,
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}
