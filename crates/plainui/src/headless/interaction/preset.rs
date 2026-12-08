//! preset (split from `interaction.rs`; see the parent module docs).

use gpui::{
    App, ClickEvent, Div, InteractiveElement, IntoElement, KeyDownEvent, KeyUpEvent,
    MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, StatefulInteractiveElement,
    Window, div,
};
use std::rc::Rc;

use super::behaviors::*;
use super::editable::*;
use super::handlers::*;
use super::states::*;
use super::*;

/// Named headless behaviour preset (static data only;
/// registered from `[behaviors.<name>]` TOML tables or built
/// programmatically). Each field is optional and feeds the
/// matching `*_behavior()` constructor below; `kind` names
/// the intended behaviour (`toggle`, `range`, `selection`,
/// `expandable`, `overlay`, `editable`, `pressable`) for
/// validation/documentation -- constructors read the fields
/// they need regardless.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BehaviorPreset {
    /// Intended behaviour kind name.
    pub kind: Option<&'static str>,
    /// Toggle initial/controlled state.
    pub checked: Option<TriState>,
    /// Toggle cycle includes indeterminate.
    pub allow_indeterminate: Option<bool>,
    /// Disabled flag (toggle/range/expandable/overlay/editable/pressable).
    pub disabled: Option<bool>,
    /// Read-only flag (toggle/range/editable).
    pub read_only: Option<bool>,
    /// Selection requires a selection.
    pub required: Option<bool>,
    /// Selection allows multiple items.
    pub multiple: Option<bool>,
    /// Selection navigation wraps at the ends.
    pub wrap: Option<bool>,
    /// Range minimum.
    pub min: Option<f32>,
    /// Range maximum.
    pub max: Option<f32>,
    /// Range initial value.
    pub value: Option<f32>,
    /// Range step.
    pub step: Option<f32>,
    /// Open state (expandable/overlay).
    pub open: Option<bool>,
    /// Pressable loading flag.
    pub loading: Option<bool>,
    /// Editable password masking.
    pub password: Option<bool>,
    /// Editable invalid state.
    pub invalid: Option<bool>,
}

impl BehaviorPreset {
    /// Empty preset (all constructors fall back to defaults).
    #[must_use]
    pub const fn new() -> BehaviorPreset {
        BehaviorPreset {
            kind: None,
            checked: None,
            allow_indeterminate: None,
            disabled: None,
            read_only: None,
            required: None,
            multiple: None,
            wrap: None,
            min: None,
            max: None,
            value: None,
            step: None,
            open: None,
            loading: None,
            password: None,
            invalid: None,
        }
    }

    /// Toggle behaviour from this preset.
    #[must_use]
    pub fn toggle_behavior(&self) -> ToggleBehavior {
        ToggleBehavior::new(ToggleBehaviorConfig {
            checked: self.checked,
            default_checked: self.checked,
            disabled: self.disabled.unwrap_or(false),
            read_only: self.read_only.unwrap_or(false),
            allow_indeterminate: self.allow_indeterminate.unwrap_or(false),
        })
    }

    /// Range behaviour from this preset (`0..=100` defaults).
    #[must_use]
    pub fn range_behavior(&self) -> RangeBehavior {
        let min = self.min.unwrap_or(0.0);
        let max = self.max.unwrap_or(100.0);
        let mut behavior = RangeBehavior::new(min, max, self.value.unwrap_or(min));
        if let Some(step) = self.step {
            behavior = behavior.with_step(step);
        }
        behavior
            .disabled(self.disabled.unwrap_or(false))
            .read_only(self.read_only.unwrap_or(false))
    }

    /// Selection behaviour over `count` items from this preset.
    #[must_use]
    pub fn selection_behavior(&self, count: usize) -> SelectionBehavior {
        SelectionBehavior::new(count)
            .required(self.required.unwrap_or(false))
            .multiple(self.multiple.unwrap_or(false))
            .wrap(self.wrap.unwrap_or(true))
    }

    /// Expandable behaviour from this preset.
    #[must_use]
    pub fn expandable_behavior(&self) -> ExpandableBehavior {
        let mut behavior = match self.open {
            Some(open) => ExpandableBehavior::controlled(open),
            None => ExpandableBehavior::new(),
        };
        behavior.set_disabled(self.disabled.unwrap_or(false));
        behavior
    }

    /// Overlay-trigger behaviour from this preset.
    #[must_use]
    pub fn overlay_trigger_behavior(&self) -> OverlayTriggerBehavior {
        OverlayTriggerBehavior::controlled(self.open.unwrap_or(false))
            .disabled(self.disabled.unwrap_or(false))
    }

    /// Editable policy config from this preset.
    #[must_use]
    pub fn editable_config(&self) -> EditableConfig {
        EditableConfig {
            read_only: self.read_only.unwrap_or(false),
            disabled: self.disabled.unwrap_or(false),
            password: self.password.unwrap_or(false),
            invalid: self.invalid.unwrap_or(false),
            required: self.required.unwrap_or(false),
        }
    }

    /// Pressable behaviour from this preset.
    #[must_use]
    pub fn pressable_behavior(&self) -> PressableBehavior {
        let mut behavior = PressableBehavior::new();
        behavior.set_disabled(self.disabled.unwrap_or(false));
        behavior.set_loading(self.loading.unwrap_or(false));
        behavior
    }
}

/// Apply an [`InteractionHandlers`] to any element.
pub trait InteractionExt: Sized {
    /// Wrap this element in a plain div carrying the configured
    /// pointer/key handlers (mouse down/up/move, key down/up —
    /// the handlers a stateless `Div` supports). For click,
    /// double-click, and mouse enter/leave (stateful-div
    /// handlers), use [`InteractionExt::interaction_id`].
    /// Inactive configs return the element unchanged.
    fn interaction(self, config: InteractionHandlers) -> gpui::AnyElement
    where
        Self: IntoElement;

    /// Like [`InteractionExt::interaction`] but wraps in a
    /// stateful div keyed by `id`, enabling click, double-click,
    /// and mouse enter/leave handlers.
    fn interaction_id(
        self,
        id: impl Into<gpui::ElementId>,
        config: InteractionHandlers,
    ) -> gpui::AnyElement
    where
        Self: IntoElement;
}

impl<E> InteractionExt for E
where
    E: IntoElement,
{
    fn interaction(self, config: InteractionHandlers) -> gpui::AnyElement
    where
        Self: IntoElement,
    {
        if !config.is_active() {
            return self.into_any_element();
        }
        apply_interaction(div().child(self.into_any_element()), &config)
    }

    fn interaction_id(
        self,
        id: impl Into<gpui::ElementId>,
        config: InteractionHandlers,
    ) -> gpui::AnyElement
    where
        Self: IntoElement,
    {
        if !config.is_active() {
            return self.into_any_element();
        }
        apply_interaction_stateful(id, self.into_any_element(), &config)
    }
}

/// Apply the stateless-`Div` handler subset to an existing `Div`.
pub(crate) fn apply_interaction(
    mut element: Div,
    config: &InteractionHandlers,
) -> gpui::AnyElement {
    if !config.enabled {
        return element.into_any_element();
    }
    if let Some(handler) = &config.on_mouse_down {
        let handler = handler.clone();
        element = element.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_up {
        let handler = handler.clone();
        element = element.on_mouse_up(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_move {
        let handler = handler.clone();
        element = element.on_mouse_move(move |event, window, cx| handler(event, window, cx));
    }
    if let Some(handler) = &config.on_key_down {
        let handler = handler.clone();
        element = element.on_key_down(move |event, window, cx| handler(event, window, cx));
    }
    if let Some(handler) = &config.on_key_up {
        let handler = handler.clone();
        element = element.on_key_up(move |event, window, cx| handler(event, window, cx));
    }
    element.into_any_element()
}

/// Apply the full handler set on a stateful wrapper div keyed by
/// `id` (click/double-click/enter/leave included).
pub(crate) fn apply_interaction_stateful(
    id: impl Into<gpui::ElementId>,
    element: gpui::AnyElement,
    config: &InteractionHandlers,
) -> gpui::AnyElement {
    let mut element = <Div as InteractiveElement>::id(div().child(element), id);
    if !config.enabled {
        return element.into_any_element();
    }
    if config.on_click.is_some() || config.on_double_click.is_some() {
        // GPUI 0.2.2 has no on_double_click; ClickEvent.click_count
        // distinguishes single (1) from double (2+) clicks.
        let single = config.on_click.clone();
        let double = config.on_double_click.clone();
        element = element.on_click(move |event, window, cx| {
            if event.click_count() >= 2 {
                if let Some(handler) = &double {
                    handler(event, window, cx);
                }
            } else if let Some(handler) = &single {
                handler(event, window, cx);
            }
        });
    }
    if let Some(handler) = &config.on_mouse_down {
        let handler = handler.clone();
        element = element.on_mouse_down(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_up {
        let handler = handler.clone();
        element = element.on_mouse_up(gpui::MouseButton::Left, move |event, window, cx| {
            handler(event, window, cx)
        });
    }
    if let Some(handler) = &config.on_mouse_move {
        let handler = handler.clone();
        element = element.on_mouse_move(move |event, window, cx| handler(event, window, cx));
    }
    if config.on_mouse_enter.is_some() || config.on_mouse_leave.is_some() {
        // GPUI 0.2.2 Stateful has on_hover (transition-only), which
        // maps exactly onto enter/leave edges.
        let enter = config.on_mouse_enter.clone();
        let leave = config.on_mouse_leave.clone();
        element = element.on_hover(move |hovered, window, cx| {
            if *hovered {
                if let Some(handler) = &enter {
                    handler(window, cx);
                }
            } else if let Some(handler) = &leave {
                handler(window, cx);
            }
        });
    }
    if let Some(handler) = &config.on_key_down {
        let handler = handler.clone();
        element = element.on_key_down(move |event, window, cx| handler(event, window, cx));
    }
    if let Some(handler) = &config.on_key_up {
        let handler = handler.clone();
        element = element.on_key_up(move |event, window, cx| handler(event, window, cx));
    }
    element.into_any_element()
}
