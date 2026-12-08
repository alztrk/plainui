//! Button family: [`Button`], [`IconButton`], [`ButtonGroup`],
//! [`SplitButton`], and [`ToggleButton`].
//!
//! All five share one rendering core ([`render_button_core`]): visual
//! variant, size, state colours, and behaviour are independent inputs to
//! that core, so no variant family duplicates another's implementation.
//! Colours come from the Phase 1 theme/tokens; hover/pressed colours are
//! derived by compositing the theme's state overlays over the base
//! colour (no per-variant hover colour tables).
//!
//! Keyboard activation follows GPUI's native model: pass a
//! [`FocusHandle`] (created in the owning view via `cx.focus_handle()`)
//! with [`Button::focus_handle`]; the button then tracks focus, joins
//! the tab order, shows the theme focus ring, and GPUI delivers keyboard
//! clicks (Space/Enter) through the same click handler as the mouse.
//! Focus-visible (keyboard-only ring) is GPUI-`main`-only; on the pinned
//! GPUI the ring follows GPUI focus styling — see `.dev/docs/GPUI_CAPABILITIES.md`.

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

/// Click/press handler shared by the button family.
/// Key-down handler for focused buttons.
/// Mouse-move handler.
pub type MouseMoveHandler = Rc<dyn Fn(&gpui::MouseMoveEvent, &mut Window, &mut App) + 'static>;
/// Key-up handler.
pub type KeyUpHandler = Rc<dyn Fn(&gpui::KeyUpEvent, &mut Window, &mut App) + 'static>;

/// Key-down handler.
pub type KeyDownHandler = Rc<dyn Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static>;

/// Click handler receiving the GPUI click event.
pub type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Mouse-down handler (left button).
pub type MouseDownHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>;

/// Mouse-up handler (left button).
pub type MouseUpHandler = Rc<dyn Fn(&MouseUpEvent, &mut Window, &mut App) + 'static>;

/// Hover handler receiving `true` on enter, `false` on leave.
pub type HoverHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// Escape-hatch transform applied to the fully-styled button element.
pub type CustomizeHandler = Rc<dyn Fn(Stateful<Div>) -> Stateful<Div>>;

mod button;
mod button_config;
mod core_render;
mod core_types;
mod group;
mod icon_button;
mod interaction_config;
mod split_button;
mod tests;
mod toggle;
pub use button::Button;
pub use button_config::ButtonConfig;
pub(crate) use core_types::Join;
pub use core_types::{
    ButtonBehavior, ButtonSize, ButtonStructure, ButtonStyleOverride, ButtonVariant,
    ContentAlignment, IconPosition,
};
pub use group::{ButtonGroup, ToggleHandle, ToggleHandler};
pub use icon_button::IconButton;
pub use interaction_config::InteractionConfig;
pub use split_button::SplitButton;
pub use toggle::ToggleButton;
