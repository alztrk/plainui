//! Reusable slot content: one-shot elements, view-based content,
//! and theme-aware factories are distinct citizen kinds in PlainUI.
//!
//! A [`Slot`] is resolved to a fresh `AnyElement` at render time by
//! the owning component, so factory slots produce valid elements on
//! every frame without cloning one-shot elements. Closures and
//! views stay in runtime APIs — never inside const configs.

use crate::components::overlay_layer::LayerContext;
use crate::theme::Theme;
use gpui::{AnyElement, AnyView, Entity, IntoElement, Render};
use std::rc::Rc;

/// Component-state factory: builds a slot element from the
/// owning component's state snapshot plus the theme.
pub type SlotStateFactory = Rc<dyn Fn(&SlotContext, &Theme) -> AnyElement>;

/// A named/unnamed content slot (leading, trailing, header,
/// content, actions, …). Resolve with [`Slot::resolve`] under the
/// owner's theme scope. `Element` slots are one-shot (consumed by
/// resolve, like any `AnyElement`); `Factory`/`View` slots resolve
/// fresh content every frame.
#[derive(Default)]
pub enum Slot {
    /// No content.
    #[default]
    Empty,
    /// One-shot element content (built once by the caller).
    Element(AnyElement),
    /// View-based content (entity rendered fresh each frame).
    View(AnyView),
    /// Theme-aware factory: builds a new element per resolve.
    Factory(Rc<dyn Fn(&Theme) -> AnyElement>),
    /// Overlay-context factory: builds content with layer actions
    /// (close/open/menu) available.
    ContextFactory(Rc<dyn Fn(&LayerContext) -> AnyElement>),
    /// Component-state factory: builds content from the owning
    /// component's state snapshot (see [`SlotContext`]) plus the
    /// theme. Only invoked when the owner resolves the slot.
    StateFactory(SlotStateFactory),
}

/// Component state snapshot passed to state-factory slots.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent interaction-state flags
pub struct SlotContext {
    /// Hovered.
    pub hovered: bool,
    /// Focused.
    pub focused: bool,
    /// Focus-visible.
    pub focus_visible: bool,
    /// Checked.
    pub checked: bool,
    /// Selected.
    pub selected: bool,
    /// Open/expanded.
    pub open: bool,
    /// Disabled.
    pub disabled: bool,
    /// Loading.
    pub loading: bool,
    /// Invalid.
    pub invalid: bool,
}

impl SlotContext {
    /// All-false context.
    #[must_use]
    pub const fn new() -> SlotContext {
        SlotContext {
            hovered: false,
            focused: false,
            focus_visible: false,
            checked: false,
            selected: false,
            open: false,
            disabled: false,
            loading: false,
            invalid: false,
        }
    }

    /// Hovered override.
    #[must_use]
    pub const fn hovered(mut self, value: bool) -> SlotContext {
        self.hovered = value;
        self
    }

    /// Checked override.
    #[must_use]
    pub const fn checked(mut self, value: bool) -> SlotContext {
        self.checked = value;
        self
    }

    /// Selected override.
    #[must_use]
    pub const fn selected(mut self, value: bool) -> SlotContext {
        self.selected = value;
        self
    }

    /// Open override.
    #[must_use]
    pub const fn open(mut self, value: bool) -> SlotContext {
        self.open = value;
        self
    }

    /// Disabled override.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> SlotContext {
        self.disabled = value;
        self
    }

    /// Loading override.
    #[must_use]
    pub const fn loading(mut self, value: bool) -> SlotContext {
        self.loading = value;
        self
    }

    /// Invalid override.
    #[must_use]
    pub const fn invalid(mut self, value: bool) -> SlotContext {
        self.invalid = value;
        self
    }

    /// Focused override.
    #[must_use]
    pub const fn focused(mut self, value: bool) -> SlotContext {
        self.focused = value;
        self
    }
}

impl Slot {
    /// Empty slot.
    #[must_use]
    pub fn empty() -> Slot {
        Slot::Empty
    }

    /// One-shot element content.
    #[must_use]
    pub fn element(element: impl IntoElement) -> Slot {
        Slot::Element(element.into_any_element())
    }

    /// View-based content from an entity.
    #[must_use]
    pub fn view<V>(view: Entity<V>) -> Slot
    where
        V: Render + 'static,
    {
        Slot::View(view.into())
    }

    /// Theme-aware factory content.
    #[must_use]
    pub fn factory(factory: impl Fn(&Theme) -> AnyElement + 'static) -> Slot {
        Slot::Factory(Rc::new(factory))
    }

    /// Overlay-context factory content (receives layer actions).
    #[must_use]
    pub fn context_factory(factory: impl Fn(&LayerContext) -> AnyElement + 'static) -> Slot {
        Slot::ContextFactory(Rc::new(factory))
    }

    /// Component-state factory content (receives the owner's
    /// [`SlotContext`] snapshot plus the theme at resolve time).
    #[must_use]
    pub fn state_factory(factory: impl Fn(&SlotContext, &Theme) -> AnyElement + 'static) -> Slot {
        Slot::StateFactory(Rc::new(factory))
    }

    /// Whether this slot has no content.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        matches!(self, Slot::Empty)
    }

    /// Resolve to an element under `theme`. `Element` slots are
    /// consumed (they become `Empty` afterwards — resolve each
    /// slot at most once per build); `Factory`/`View` slots stay
    /// reusable across frames. `Empty` resolves to an empty
    /// `div` (callers usually skip empty slots via
    /// [`Slot::is_empty`]).
    #[must_use]
    pub fn resolve(&mut self, theme: &Theme) -> AnyElement {
        match self {
            Slot::Empty | Slot::ContextFactory(_) => gpui::div().into_any_element(),
            Slot::View(view) => view.clone().into_any_element(),
            Slot::Factory(factory) => factory(theme),
            Slot::StateFactory(factory) => factory(&SlotContext::new(), theme),
            Slot::Element(_) => match std::mem::replace(self, Slot::Empty) {
                Slot::Element(element) => element,
                _ => gpui::div().into_any_element(),
            },
        }
    }

    /// Resolve with an explicit component-state snapshot
    /// (state factories see it; theme factories see `theme`).
    #[must_use]
    pub fn resolve_with(&mut self, context: &SlotContext, theme: &Theme) -> AnyElement {
        match self {
            Slot::StateFactory(factory) => factory(context, theme),
            _ => self.resolve(theme),
        }
    }

    /// Resolve under an overlay layer context (context factories
    /// receive it; other kinds behave like [`Slot::resolve`]).
    #[must_use]
    pub fn resolve_ctx(&mut self, ctx: &LayerContext) -> AnyElement {
        match self {
            Slot::ContextFactory(factory) => factory(ctx),
            Slot::StateFactory(factory) => factory(&SlotContext::new(), &ctx.theme),
            Slot::Factory(factory) => factory(&ctx.theme),
            Slot::Empty => gpui::div().into_any_element(),
            Slot::View(view) => view.clone().into_any_element(),
            Slot::Element(_) => match std::mem::replace(self, Slot::Empty) {
                Slot::Element(element) => element,
                _ => gpui::div().into_any_element(),
            },
        }
    }
}

impl From<AnyElement> for Slot {
    fn from(element: AnyElement) -> Slot {
        Slot::Element(element)
    }
}

impl<V> From<Entity<V>> for Slot
where
    V: Render + 'static,
{
    fn from(view: Entity<V>) -> Slot {
        Slot::view(view)
    }
}
