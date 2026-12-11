//! Stepper: an ordered sequence of steps (title + optional
//! description) with a connector line, horizontal or vertical.
//!
//! Controlled via a current index, or uncontrolled via a shared
//! [`StepperHandle`]. A step's effective state is `Disabled` when
//! the step is disabled, otherwise an explicit `.state(..)` when
//! set, otherwise derived from the current index
//! (`Complete`/`Current`/`Upcoming`). Steps are clickable only
//! when `.clickable(true)` is set; selection decisions go through
//! the shared `SelectionBehavior` (required, no wrapping).

use crate::icons::{Icon, IconKind};
use crate::responsive::{
    ResponsiveCondition, TextLayoutDirection, resolve_layout_direction_for_texts,
    wrap_responsive_rules,
};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::text_engine::ParagraphDirection;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, ElementId, FocusHandle, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, SharedString, StatefulInteractiveElement, Styled,
    Window, div, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// Step change handler receiving the new current index.
pub type StepChangeHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Stepper::uncontrolled`]:
/// stores the 0-based current step index.
#[derive(Clone, Debug)]
pub struct StepperHandle(pub Rc<Cell<usize>>);

impl StepperHandle {
    /// New handle at `current` (0-based, clamped when rendered).
    #[must_use]
    pub fn new(current: usize) -> StepperHandle {
        StepperHandle(Rc::new(Cell::new(current)))
    }

    /// Current 0-based step index.
    #[must_use]
    pub fn get(&self) -> usize {
        self.0.get()
    }

    /// Set current 0-based step index.
    pub fn set(&self, current: usize) {
        self.0.set(current);
    }
}

/// Structural variant: stepper orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum StepperOrientation {
    /// Steps across the top (default).
    #[default]
    Horizontal,
    /// Steps down the side.
    Vertical,
}

/// Visual state of one step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StepState {
    /// Finished step (check indicator).
    Complete,
    /// The current step.
    Current,
    /// Not yet reached.
    Upcoming,
    /// Disabled step.
    Disabled,
}

/// One stepper step: title, optional description, optional
/// disabled flag and optional explicit state override.
#[derive(Clone, Debug)]
pub struct Step {
    title: SharedString,
    description: Option<SharedString>,
    disabled: bool,
    state: Option<StepState>,
}

impl Step {
    /// New step with a title.
    #[must_use]
    pub fn new(title: impl Into<SharedString>) -> Step {
        Step {
            title: title.into(),
            description: None,
            disabled: false,
            state: None,
        }
    }

    /// Optional description shown under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<SharedString>) -> Step {
        self.description = Some(description.into());
        self
    }

    /// Disabled step (never clickable, wins over `.state(..)`).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Step {
        self.disabled = disabled;
        self
    }

    /// Explicit state override (otherwise derived from the
    /// stepper's current index).
    #[must_use]
    pub fn state(mut self, state: StepState) -> Step {
        self.state = Some(state);
        self
    }

    /// Step title.
    #[must_use]
    pub fn title(&self) -> &SharedString {
        &self.title
    }

    /// Whether the step is disabled.
    #[must_use]
    pub const fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Effective state for step `index` given the stepper's
    /// current index.
    #[must_use]
    pub const fn effective_state(&self, index: usize, current: usize) -> StepState {
        if self.disabled {
            StepState::Disabled
        } else if let Some(state) = self.state {
            state
        } else if index < current {
            StepState::Complete
        } else if index == current {
            StepState::Current
        } else {
            StepState::Upcoming
        }
    }
}

/// Reusable stepper configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct StepperConfig {
    /// Structural variant: orientation.
    pub orientation: Option<StepperOrientation>,
    /// Whether steps are clickable.
    pub clickable: Option<bool>,
    /// Disabled state (whole control).
    pub disabled: Option<bool>,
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
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
    /// Requested writing direction (`None` keeps the builder's).
    pub direction: Option<ParagraphDirection>,
}

impl StepperConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> StepperConfig {
        StepperConfig {
            orientation: None,
            clickable: None,
            disabled: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
            direction: None,
        }
    }

    /// Set requested writing direction.
    #[must_use]
    pub const fn direction(mut self, value: ParagraphDirection) -> StepperConfig {
        self.direction = Some(value);
        self
    }

    /// Set orientation.
    #[must_use]
    pub const fn orientation(mut self, value: StepperOrientation) -> StepperConfig {
        self.orientation = Some(value);
        self
    }

    /// Set clickable.
    #[must_use]
    pub const fn clickable(mut self, value: bool) -> StepperConfig {
        self.clickable = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> StepperConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> StepperConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> StepperConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> StepperConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> StepperConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config.
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> StepperConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config.
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> StepperConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> StepperConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for StepperConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for StepperConfig {
    fn merged(self, other: StepperConfig) -> StepperConfig {
        StepperConfig {
            orientation: other.orientation.or(self.orientation),
            clickable: other.clickable.or(self.clickable),
            disabled: other.disabled.or(self.disabled),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
            direction: other.direction.or(self.direction),
        }
    }
}

/// Ordered stepper.
pub struct Stepper {
    theme: Option<Theme>,
    steps: Vec<Step>,
    current: usize,
    handle: Option<StepperHandle>,
    orientation: StepperOrientation,
    clickable: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<StepChangeHandler>,
    styles: StyleProps,
    custom_variant_style: Option<Style>,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
    direction: ParagraphDirection,
    responsive_rules: Vec<(ResponsiveCondition, Style)>,
}

impl std::fmt::Debug for Stepper {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Stepper")
            .field("steps", &self.steps.len())
            .field("current", &self.effective_current())
            .field("uncontrolled", &self.handle.is_some())
            .field("clickable", &self.clickable)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Stepper {
    /// New controlled stepper at current index `current` (0-based,
    /// clamped when rendered).
    #[must_use]
    pub fn new(current: usize) -> Stepper {
        Stepper {
            theme: None,
            steps: Vec::new(),
            current,
            handle: None,
            orientation: StepperOrientation::Horizontal,
            clickable: false,
            disabled: false,
            focus_handle: None,
            on_change: None,
            styles: StyleProps::default(),
            custom_variant_style: None,
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::List,
            ),
            direction: ParagraphDirection::Auto,
            responsive_rules: Vec::new(),
        }
    }

    /// Requested writing direction (default `Auto`).
    ///
    /// Resolution samples the step titles in logical order
    /// under `Auto`. Under a resolved RTL direction a
    /// *horizontal* stepper row is visually reversed (step 0
    /// and its connector at the right, progress flowing
    /// right-to-left) and physical Left/Right keys swap:
    /// Right is logical previous, Left is logical next. The
    /// check/number indicators are direction-symmetric and
    /// unchanged, connector fill still follows logical
    /// progress (`index < current`), and Up/Down/Home/End are
    /// unchanged; LTR is unchanged. A *vertical* stepper under
    /// RTL mirrors each step row (indicator at the inline-start
    /// right edge, texts to its left) and the connector's
    /// alignment padding flips from left to right accordingly.
    #[must_use]
    pub fn direction(mut self, direction: ParagraphDirection) -> Stepper {
        self.direction = direction;
        self
    }

    /// Resolved writing direction for the current steps.
    #[must_use]
    pub fn resolved_direction(&self) -> TextLayoutDirection {
        let samples: Vec<&str> = self.steps.iter().map(|step| &**step.title).collect();
        resolve_layout_direction_for_texts(self.direction, &samples)
    }

    /// Viewport responsive rule applied to the whole component
    /// via the shared `Responsive` wrapper (rules apply in
    /// registration order).
    #[must_use]
    pub fn responsive(mut self, condition: ResponsiveCondition, style: Style) -> Stepper {
        self.responsive_rules.push((condition, style));
        self
    }

    /// Uncontrolled stepper backed by a shared [`StepperHandle`].
    #[must_use]
    pub fn uncontrolled(handle: StepperHandle) -> Stepper {
        Stepper {
            handle: Some(handle),
            ..Stepper::new(0)
        }
    }

    /// Append a step.
    #[must_use]
    pub fn step(mut self, step: Step) -> Stepper {
        self.steps.push(step);
        self
    }

    /// Append every step from an iterator, in order.
    #[must_use]
    pub fn steps(mut self, steps: impl IntoIterator<Item = Step>) -> Stepper {
        self.steps.extend(steps);
        self
    }

    /// Controlled current step index (0-based; ignored when
    /// uncontrolled).
    #[must_use]
    pub fn current(mut self, current: usize) -> Stepper {
        self.current = current;
        self
    }

    /// Structural variant: horizontal (default) or vertical.
    #[must_use]
    pub fn orientation(mut self, orientation: StepperOrientation) -> Stepper {
        self.orientation = orientation;
        self
    }

    /// Whether steps respond to clicks/semantic activation
    /// (default false: purely presentational).
    #[must_use]
    pub fn clickable(mut self, clickable: bool) -> Stepper {
        self.clickable = clickable;
        self
    }

    /// Disabled state (whole control inert).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Stepper {
        self.disabled = disabled;
        self
    }

    /// Focus handle enabling arrow/Home/End keys to move the
    /// current step (only effective when clickable).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Stepper {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler receiving the new 0-based current index.
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Stepper {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Stepper {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides (merged over component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Stepper {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Stepper {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Stepper {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Stepper {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Stepper {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`StepperConfig`]: only set fields are
    /// applied; later builders override the config.
    #[must_use]
    pub fn config(mut self, config: StepperConfig) -> Stepper {
        if let Some(v) = config.orientation {
            self.orientation = v;
        }
        if let Some(v) = config.clickable {
            self.clickable = v;
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.custom_variant_style = Some(custom);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        if let Some(direction) = config.direction {
            self.direction = direction;
        }
        self
    }

    /// Custom variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Stepper {
        self.custom_variant_style = Some(style);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Stepper {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> Stepper {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<SharedString>) -> Stepper {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(mut self, build: impl FnOnce(Style) -> Style) -> Stepper {
        self.accessibility.focus_visible_style = Some(build(Style::new()));
        self
    }

    /// Explicit element identity (step element ids derive from it;
    /// set this when several steppers share a page).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Stepper {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Stepper {
        self.identity = Some(key.into());
        self
    }

    fn effective_current(&self) -> usize {
        let raw = self
            .handle
            .as_ref()
            .map_or(self.current, StepperHandle::get);
        if self.steps.is_empty() {
            0
        } else {
            raw.min(self.steps.len() - 1)
        }
    }
}

impl IntoElement for Stepper {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // step/connector assembly + keyboard wiring
    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let base_id = comp_id
            .clone()
            .unwrap_or_else(|| ElementId::Name(SharedString::from("stepper")));
        let a11y_focus = self.focus_handle.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let count = self.steps.len();
        let current = self.effective_current();
        let vertical = self.orientation == StepperOrientation::Vertical;
        let interactive = self.clickable && !self.disabled;

        // Shared selection behaviour: required single selection,
        // no wrapping; disabled steps are never selectable.
        let mut selection = crate::interaction::SelectionBehavior::new(count)
            .required(count > 0)
            .wrap(false);
        if count > 0 {
            selection.sync_selected(Some(current));
        }
        for (index, step) in self.steps.iter().enumerate() {
            if self.disabled || step.disabled {
                selection.set_disabled(index, true);
            }
        }

        let handler = self.on_change.clone();
        let handle = self.handle.clone();
        let apply: Rc<dyn Fn(usize, &mut Window, &mut App)> = {
            let handler = handler.clone();
            let handle = handle.clone();
            let selection = selection.clone();
            Rc::new(move |index: usize, window: &mut Window, cx: &mut App| {
                let mut selection = selection.clone();
                if matches!(
                    selection.handle_select(index, crate::semantic_actions::SemanticAction::Select),
                    Ok(true)
                ) {
                    if let Some(handle) = &handle {
                        handle.set(index);
                    }
                    if let Some(handler) = &handler {
                        handler(index, window, cx);
                    }
                }
            })
        };

        let layout_direction = self.resolved_direction();
        let rtl = layout_direction.is_rtl();
        let circle = tokens.spacing(8.0);
        let mut root = if vertical {
            div().flex().flex_col()
        } else {
            div().flex().flex_row().items_start()
        };
        if rtl && !vertical {
            // Visual order only: steps/connectors keep logical
            // DOM order; progress fill (`index < current`) and
            // step states are unaffected.
            root = root.flex_row_reverse();
        }

        for (index, step) in self.steps.iter().enumerate() {
            let state = step.effective_state(index, current);
            let step_disabled = self.disabled || step.disabled;
            let (bg, fg): (Hsla, Hsla) = match state {
                StepState::Complete => (
                    colors.get(SemanticColor::Primary),
                    colors.get(SemanticColor::PrimaryForeground),
                ),
                StepState::Current => (
                    colors.get(SemanticColor::Primary),
                    colors.get(SemanticColor::PrimaryForeground),
                ),
                StepState::Upcoming => (
                    colors.get(SemanticColor::Muted),
                    colors.get(SemanticColor::MutedForeground),
                ),
                StepState::Disabled => (
                    colors.get(SemanticColor::Disabled),
                    colors.get(SemanticColor::DisabledForeground),
                ),
            };
            let indicator: AnyElement = if state == StepState::Complete {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(circle)
                    .rounded_full()
                    .bg(bg)
                    .text_color(fg)
                    .child(Icon::new(IconKind::Check).size_px(tokens.spacing(4.0)))
                    .into_any_element()
            } else {
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size(circle)
                    .rounded_token(tokens, Radius::Full)
                    .bg(bg)
                    .text_color(fg)
                    .typography_token(tokens, TextSize::Sm, Weight::Medium, LineHeight::Snug)
                    .child(SharedString::from((index + 1).to_string()))
                    .into_any_element()
            };
            // No dedicated Step role exists; ListItem + selected
            // state is the closest supported mapping.
            let mut info = crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::ListItem,
            );
            info.name = Some(step.title.clone().into());
            if !step_disabled {
                info.description = match state {
                    StepState::Complete => Some(SharedString::from("completed")),
                    StepState::Current => Some(SharedString::from("current step")),
                    StepState::Upcoming => Some(SharedString::from("upcoming")),
                    StepState::Disabled => None,
                };
            }
            info.selected = Some(state == StepState::Current);
            info.disabled = step_disabled;
            let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
                let apply = apply.clone();
                Rc::new(move |action, _bounds, window, cx| {
                    use crate::semantic_actions::{ActionError, SemanticAction};
                    if !interactive || step_disabled {
                        return Err(ActionError::Unsupported);
                    }
                    match action {
                        SemanticAction::Invoke | SemanticAction::Select => {
                            apply(index, window, cx);
                            Ok(())
                        }
                        _ => Err(ActionError::Unsupported),
                    }
                })
            };

            let mut cell = div()
                .id((base_id.clone(), index.to_string()))
                .flex()
                .gap(tokens.spacing(2.0))
                .cursor(if interactive && !step_disabled {
                    CursorStyle::PointingHand
                } else {
                    CursorStyle::Arrow
                });
            if interactive && !step_disabled {
                let apply = apply.clone();
                cell = cell.on_click(move |_event: &ClickEvent, window, cx| {
                    apply(index, window, cx);
                });
            }
            let text_color = if step_disabled {
                colors.get(SemanticColor::DisabledForeground)
            } else if state == StepState::Current {
                colors.get(SemanticColor::Foreground)
            } else {
                colors.get(SemanticColor::MutedForeground)
            };
            let mut texts = div().flex().flex_col().gap(tokens.spacing(0.5)).child(
                div()
                    .typography_token(tokens, TextSize::Base, Weight::Medium, LineHeight::Snug)
                    .text_color(text_color)
                    .child(step.title.clone()),
            );
            if let Some(description) = &step.description {
                texts = texts.child(
                    div()
                        .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                        .text_color(colors.get(SemanticColor::MutedForeground))
                        .child(description.clone()),
                );
            }
            cell = if vertical {
                let cell = cell.flex_row().items_start();
                let cell = if rtl {
                    // Indicator at the inline-start (right) edge.
                    cell.flex_row_reverse()
                } else {
                    cell
                };
                cell.child(indicator).child(texts)
            } else {
                cell.flex_col().items_center().child(indicator).child(texts)
            };
            let cell = crate::accessibility::wrap_accessible_with_actions(
                cell.into_any_element(),
                info,
                None,
                semantic_handler,
            );

            if vertical {
                root = root.child(cell);
                if index + 1 < count {
                    let filled = index < current;
                    // Connector aligns under the indicator centre:
                    // pad from the inline-start edge (left in LTR,
                    // right under RTL, matching the reversed row).
                    let connector_pad = if rtl {
                        div().flex().pr(tokens.spacing(4.0))
                    } else {
                        div().flex().pl(tokens.spacing(4.0))
                    };
                    root = root.child(connector_pad.child(
                        div().w(px(2.0)).h(tokens.spacing(8.0)).bg(if filled {
                            colors.get(SemanticColor::Primary)
                        } else {
                            colors.get(SemanticColor::Border)
                        }),
                    ));
                }
            } else {
                root = root.child(div().flex().flex_col().items_center().child(cell));
                if index + 1 < count {
                    let filled = index < current;
                    root = root.child(div().flex_1().h(px(2.0)).mt(tokens.spacing(4.0)).bg(
                        if filled {
                            colors.get(SemanticColor::Primary)
                        } else {
                            colors.get(SemanticColor::Border)
                        },
                    ));
                }
            }
        }

        if interactive && let Some(focus) = &self.focus_handle {
            root = root.track_focus(focus).tab_stop(true);
            let apply = apply.clone();
            let key_selection = selection.clone();
            let key_rtl = rtl;
            root = root.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let mut key_selection = key_selection.clone();
                // Horizontal Left/Right follow the visual row
                // (reversed under RTL); vertical Up/Down and
                // Home/End stay logical.
                let next = match event.keystroke.key.as_str() {
                    "down" if vertical => key_selection.move_next(),
                    "right" if !vertical && !key_rtl => key_selection.move_next(),
                    "right" if !vertical && key_rtl => key_selection.move_previous(),
                    "up" if vertical => key_selection.move_previous(),
                    "left" if !vertical && !key_rtl => key_selection.move_previous(),
                    "left" if !vertical && key_rtl => key_selection.move_next(),
                    "home" => key_selection.move_first(),
                    "end" => key_selection.move_last(),
                    _ => None,
                };
                if let Some(next) = next {
                    apply(next, window, cx);
                }
            });
        }

        let styled = StyleProps {
            style: self
                .custom_variant_style
                .unwrap_or_default()
                .merge(self.styles.style),
            ..self.styles
        }
        .apply_all(root, &theme, self.disabled);
        let mut a11y_info = self.accessibility.clone();
        a11y_info.disabled = self.disabled;
        wrap_responsive_rules(
            crate::accessibility::wrap_accessible(
                crate::motion::wrap_config_motion_effect(
                    styled.into_any_element(),
                    comp_id.as_ref(),
                    motion_cfg,
                    effect_cfg,
                    comp_theme.clone(),
                ),
                a11y_info,
                a11y_focus,
            ),
            comp_theme,
            self.responsive_rules.clone(),
        )
    }
}
