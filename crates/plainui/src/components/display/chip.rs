//! Chip: a small pill with label, optional icon, optional remove
//! button and a selected state.

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

/// Remove-button click handler (same signature as `Button::on_click`).
pub type ChipRemoveHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Chip size step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChipSize {
    /// Small.
    Sm,
    /// Default.
    Md,
    /// Large.
    Lg,
}

/// Reusable chip configuration (static data only; the remove handler
/// stays on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChipConfig {
    /// Size.
    pub size: Option<ChipSize>,
    /// Selected state.
    pub selected: Option<bool>,
    /// Show the remove (×) button.
    pub removable: Option<bool>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
}

impl ChipConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> ChipConfig {
        ChipConfig {
            size: None,
            selected: None,
            removable: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set size.
    #[must_use]
    pub const fn size(mut self, value: ChipSize) -> ChipConfig {
        self.size = Some(value);
        self
    }

    /// Set selected.
    #[must_use]
    pub const fn selected(mut self, value: bool) -> ChipConfig {
        self.selected = Some(value);
        self
    }

    /// Set removable.
    #[must_use]
    pub const fn removable(mut self, value: bool) -> ChipConfig {
        self.removable = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> ChipConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> ChipConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> ChipConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> ChipConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> ChipConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> ChipConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Pill-shaped label/value tag with optional icon and remove button.
pub struct Chip {
    theme: Option<Theme>,
    label: gpui::SharedString,
    icon: Option<AnyElement>,
    size: ChipSize,
    selected: bool,
    disabled: bool,
    removable: bool,
    on_remove: Option<ChipRemoveHandler>,
    remove_focus_handle: Option<FocusHandle>,
    remove_accessible_label: Option<gpui::SharedString>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Chip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Chip")
            .field("label", &self.label)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

impl Chip {
    /// New chip with `label`.
    #[must_use]
    pub fn new(label: impl Into<gpui::SharedString>) -> Chip {
        let chip = Chip {
            theme: None,
            label: label.into(),
            icon: None,
            size: ChipSize::Md,
            selected: false,
            disabled: false,
            removable: false,
            on_remove: None,
            remove_focus_handle: None,
            remove_accessible_label: None,
            styles: StyleProps::default(),
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        };
        chip.config((*crate::config::current().chip).clone())
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Chip {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Chip {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Chip {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Chip {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Chip {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Chip {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Chip {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Chip {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`ChipConfig`]: only set fields are applied;
    /// later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: ChipConfig) -> Chip {
        if let Some(v) = config.size {
            self.size = v;
        }
        if let Some(v) = config.selected {
            self.selected = v;
        }
        if let Some(v) = config.removable {
            self.removable = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Chip {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Chip {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Chip {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Chip {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Chip {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect state.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Chip {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Chip {
        self.identity = Some(key.into());
        self
    }

    /// Leading icon slot.
    #[must_use]
    pub fn icon(mut self, icon: impl IntoElement) -> Chip {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Size step.
    #[must_use]
    pub fn size(mut self, size: ChipSize) -> Chip {
        self.size = size;
        self
    }

    /// Selected state (primary fill; exposed as the accessible
    /// `selected` state when true).
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Chip {
        self.selected = selected;
        self
    }

    /// Disabled state: semantic disabled colors, disabled style
    /// slot, and an inert remove (×) control.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Chip {
        self.disabled = disabled;
        self
    }

    /// Show the remove (×) button.
    #[must_use]
    pub fn removable(mut self, removable: bool) -> Chip {
        self.removable = removable;
        self
    }

    /// Explicit focus handle for the remove (×) control. When set,
    /// the control tracks this handle (tab stop, programmatic and
    /// semantic `Focus`); when unset, GPUI derives an internal
    /// handle from the element id (`.focusable()`), which is still
    /// tabbable and Enter/Space-activatable. Ignored without an
    /// `.on_remove(..)` handler (the glyph then renders inert).
    #[must_use]
    pub fn remove_focus_handle(mut self, handle: FocusHandle) -> Chip {
        self.remove_focus_handle = Some(handle);
        self
    }

    /// Accessible name for the remove (×) control
    /// (default: `"Remove <label>"`).
    #[must_use]
    pub fn remove_accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Chip {
        self.remove_accessible_label = Some(label.into());
        self
    }

    /// Remove-button click handler (implies `.removable(true)`).
    /// Removal itself is the caller's job. Fired by mouse click,
    /// Enter/Space while the remove control is focused, and the
    /// semantic `Invoke` action — all through the same path.
    #[must_use]
    pub fn on_remove(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Chip {
        self.on_remove = Some(Rc::new(handler));
        self.removable = true;
        self
    }
}

/// The remove (×) control. With an `on_remove` handler it is a
/// real button: a stateful div (id derived from the chip
/// identity, or from the label like `Button::new`) that is a
/// tab stop, activates on Enter/Space via GPUI's focused-click
/// handling (the same `on_click` the mouse uses), shows the
/// theme focus ring while focused, and registers a `Button`
/// accessibility node whose semantic `Invoke` runs the same
/// handler with a keyboard click event (the `Button` pattern).
/// Without a handler it renders as the same inert glyph.
fn render_chip_remove(
    disabled: bool,
    on_remove: Option<&ChipRemoveHandler>,
    focus_handle: Option<FocusHandle>,
    label: &gpui::SharedString,
    accessible_label: Option<gpui::SharedString>,
    identity: Option<&ElementId>,
    theme: &Theme,
) -> AnyElement {
    let tokens = &theme.tokens;
    let base_id: ElementId = match identity {
        Some(id) => id.clone(),
        None => ElementId::from(label.clone()),
    };
    let remove_id: ElementId = (base_id, "remove").into();
    let glyph = div()
        .flex()
        .items_center()
        .justify_center()
        .size(tokens.spacing(5.0))
        .rounded_token(tokens, Radius::Full)
        .child("✕");
    let Some(handler) = on_remove.cloned().filter(|_| !disabled) else {
        return glyph.into_any_element();
    };
    let ring = theme.colors.focus_ring;
    let hover_bg = theme
        .colors
        .hover_over(theme.colors.get(SemanticColor::Muted));
    let mut remove = glyph
        .id(remove_id)
        .cursor(gpui::CursorStyle::PointingHand)
        .border_1()
        .border_color(gpui::transparent_black())
        .hover(move |style| style.bg(hover_bg));
    if let Some(handle) = &focus_handle {
        remove = remove.track_focus(handle).tab_stop(true);
    } else {
        // GPUI derives/persists an internal focus handle in the
        // element state for `.focusable()` stateful divs, keyed
        // by this element id — no caller handle required.
        remove = remove.focusable().tab_stop(true);
    }
    remove = remove
        .focus(move |style| style.border_color(ring))
        .on_click(move |event: &ClickEvent, window, cx| {
            handler(event, window, cx);
        });
    let name =
        accessible_label.unwrap_or_else(|| gpui::SharedString::from(format!("Remove {label}")));
    let mut info = crate::accessibility::AccessibilityInfo::for_role(
        crate::accessibility::SemanticRole::Button,
    );
    info.name = Some(name);
    let semantic_handler = on_remove.cloned();
    crate::accessibility::wrap_accessible_with_actions(
        remove.into_any_element(),
        info,
        focus_handle,
        std::rc::Rc::new(move |action, bounds, window, cx| {
            use crate::semantic_actions::{ActionError, SemanticAction};
            match action {
                SemanticAction::Invoke => match &semantic_handler {
                    Some(handler) => {
                        handler(
                            &ClickEvent::Keyboard(gpui::KeyboardClickEvent {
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
        }),
    )
}

impl IntoElement for Chip {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        // Captured before fields are moved out below.
        let remove_handler = self.on_remove.clone();
        let remove_focus_handle = self.remove_focus_handle.clone();
        let remove_accessible_label = self.remove_accessible_label.clone();
        let chip_label = self.label.clone();
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name = Some(self.label.clone());
        }
        if self.selected {
            a11y_info.selected = Some(true);
        }
        a11y_info.disabled = self.disabled;
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let (height_steps, font) = match self.size {
            ChipSize::Sm => (6.0, TextSize::Xs),
            ChipSize::Md => (7.0, TextSize::Sm),
            ChipSize::Lg => (8.0, TextSize::Base),
        };
        let (bg, fg) = if self.disabled {
            (
                theme.colors.get(SemanticColor::Disabled),
                theme.colors.get(SemanticColor::DisabledForeground),
            )
        } else if self.selected {
            (
                theme.colors.get(SemanticColor::Primary),
                theme.colors.get(SemanticColor::PrimaryForeground),
            )
        } else {
            (
                theme.colors.get(SemanticColor::Muted),
                theme.colors.get(SemanticColor::SurfaceForeground),
            )
        };
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(1.5))
            .h(tokens.spacing(height_steps))
            .pl(tokens.spacing(2.5))
            .rounded_token(tokens, Radius::Full)
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .bg(bg)
            .text_color(fg)
            .typography_token(tokens, font, Weight::Medium, LineHeight::Snug);
        if self.removable {
            row = row.pr(tokens.spacing(1.0));
        } else {
            row = row.pr(tokens.spacing(2.5));
        }
        if let Some(icon) = self.icon {
            row = row.child(
                div()
                    .size(tokens.icon_size(crate::tokens::IconSize::Xs))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon),
            );
        }
        row = row.child(div().child(self.label.clone()));
        if self.removable {
            row = row.child(render_chip_remove(
                self.disabled,
                remove_handler.as_ref(),
                remove_focus_handle,
                &chip_label,
                remove_accessible_label,
                comp_id.as_ref(),
                &theme,
            ));
        }
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                self.styles
                    .apply_all(row, &theme, self.disabled)
                    .into_any_element(),
                comp_id.as_ref(),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            None,
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for ChipConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for ChipConfig {
    fn merged(self, other: ChipConfig) -> ChipConfig {
        ChipConfig {
            size: other.size.or(self.size),
            selected: other.selected.or(self.selected),
            removable: other.removable.or(self.removable),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}
