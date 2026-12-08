//! button_config (split from `button.rs`; see the parent module docs).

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
use super::core_render::*;
use super::core_types::*;
use super::group::*;
use super::icon_button::*;
use super::interaction_config::*;
use super::split_button::*;
use super::tests::*;
use super::toggle::*;
use super::*;

/// Reusable, const-friendly button configuration (static data only;
/// callbacks/state stay on the builder). Apply with [`Button::config`]:
///
/// ```text
/// const SAVE_BUTTON: ButtonConfig = ButtonConfig::new()
///     .variant(ButtonVariant::PRIMARY)
///     .size(ButtonSize::Lg)
///     .style(PRIMARY_STYLE)
///     .tooltip(SAVE_TOOLTIP);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ButtonConfig {
    /// Visual variant.
    pub variant: Option<ButtonVariant>,
    /// Dimensional size.
    pub size: Option<ButtonSize>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Custom variant style payload.
    pub custom_variant: Option<Style>,
    /// Radius token override.
    pub radius: Option<crate::tokens::Radius>,
    /// Static tooltip definition.
    pub tooltip: Option<crate::components::tooltip::TooltipConfig>,
    /// Initial disabled state.
    pub disabled: Option<bool>,
    /// Initial loading state.
    pub loading: Option<bool>,
    /// Full-width flag.
    pub full_width: Option<bool>,
    /// Cursor override.
    pub cursor: Option<CursorStyle>,
    /// Mount/trigger animation applied to the whole button
    /// (suppressed while disabled; see `MOTION.md`).
    pub motion: Option<AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: AnimationTrigger,
    /// Surface effect stack (gradient/shadows/border/radius/
    /// opacity/translate; see `EFFECTS.md`).
    pub effect: Option<EffectConfig>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
}

impl crate::accessibility::ComponentAccessibilityConfig for ButtonConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl ButtonConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> ButtonConfig {
        ButtonConfig {
            variant: None,
            size: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            radius: None,
            tooltip: None,
            disabled: None,
            loading: None,
            full_width: None,
            cursor: None,
            motion: None,
            motion_trigger: AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Visual variant.
    #[must_use]
    pub const fn variant(mut self, variant: ButtonVariant) -> ButtonConfig {
        self.variant = Some(variant);
        self
    }

    /// Dimensional size.
    #[must_use]
    pub const fn size(mut self, size: ButtonSize) -> ButtonConfig {
        self.size = Some(size);
        self
    }

    /// Base style (merged into the base slot).
    #[must_use]
    pub const fn style(mut self, style: Style) -> ButtonConfig {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Full conditional style set.
    #[must_use]
    pub const fn styles(mut self, styles: StyleProps) -> ButtonConfig {
        self.styles = styles;
        self
    }

    /// Custom variant style payload.
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> ButtonConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Radius token override.
    #[must_use]
    pub const fn radius(mut self, radius: crate::tokens::Radius) -> ButtonConfig {
        self.radius = Some(radius);
        self
    }

    /// Static tooltip definition.
    #[must_use]
    pub const fn tooltip(
        mut self,
        tooltip: crate::components::tooltip::TooltipConfig,
    ) -> ButtonConfig {
        self.tooltip = Some(tooltip);
        self
    }

    /// Initial disabled state.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> ButtonConfig {
        self.disabled = Some(disabled);
        self
    }

    /// Initial loading state.
    #[must_use]
    pub const fn loading(mut self, loading: bool) -> ButtonConfig {
        self.loading = Some(loading);
        self
    }

    /// Full-width flag.
    #[must_use]
    pub const fn full_width(mut self, full_width: bool) -> ButtonConfig {
        self.full_width = Some(full_width);
        self
    }

    /// Cursor override.
    #[must_use]
    pub const fn cursor(mut self, cursor: CursorStyle) -> ButtonConfig {
        self.cursor = Some(cursor);
        self
    }

    /// Animation applied to the whole button with an explicit
    /// trigger (suppressed while disabled).
    #[must_use]
    pub const fn motion(
        mut self,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> ButtonConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) animation shortcut.
    #[must_use]
    pub const fn enter_animation(mut self, config: AnimationConfig) -> ButtonConfig {
        self.motion = Some(config);
        self.motion_trigger = AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed animation shortcut.
    #[must_use]
    pub const fn hover_animation(mut self, config: AnimationConfig) -> ButtonConfig {
        self.motion = Some(config);
        self.motion_trigger = AnimationTrigger::Hover;
        self
    }

    /// Named animation from the active config
    /// (`[animations.<name>]`, resolved at call time; unknown
    /// names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> ButtonConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = AnimationTrigger::Mount;
        }
        self
    }

    /// Surface effect stack.
    #[must_use]
    pub const fn effect(mut self, effect: EffectConfig) -> ButtonConfig {
        self.effect = Some(effect);
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> ButtonConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(effect);
        }
        self
    }
}
