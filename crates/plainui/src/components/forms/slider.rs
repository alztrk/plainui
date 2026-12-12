//! Slider: a draggable (and keyboard-adjustable) value track,
//! horizontal (default) or vertical.
//!
//! The track/fill/thumb are painted by a small custom element; pointer
//! handling reads the element bounds the paint step recorded, so drag
//! fractions are exact. Vertical sliders fill upward (minimum at the
//! bottom) and use the same keyboard contract (Up/Right increase,
//! Down/Left decrease). Controlled `value` in `[min, max]` with
//! optional step snapping.
//!
//! Automation clients may write the value two ways, both funnelled
//! through the shared [`crate::interaction::RangeBehavior`] commit
//! path (clamp + step snap, then handle + `on_change`):
//! `SetValue(f64)` (UIA RangeValue pattern) and `SetText(String)`
//! (UIA Value pattern, which this node also exposes because it
//! carries a `value_text`; the text is parsed as one finite
//! number). Non-finite or unparseable payloads are `InvalidValue`;
//! out-of-range finite values clamp (and step-snap) instead of
//! erroring. Disabled/read-only sliders reject writes with
//! `Disabled`/`ReadOnly` from the behaviour.

use crate::components::separator::Orientation;
use crate::components::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::semantic::SemanticColor;
use crate::style::{Style as PlainStyle, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, Bounds, Context, DragMoveEvent, Edges, Element as GpuiElement,
    ElementId, FocusHandle, GlobalElementId, Hsla, InspectorElementId, InteractiveElement,
    IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, ParentElement, Pixels,
    Render, StatefulInteractiveElement, Style, Styled, Window, div, point, px, relative, size,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Slider change handler receiving the new value.
pub type SliderHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Slider::uncontrolled`].
#[derive(Clone, Debug)]
/// Draggable slider.
pub struct SliderHandle(pub std::rc::Rc<std::cell::Cell<f32>>);

impl SliderHandle {
    /// New handle with initial value.
    #[must_use]
    pub fn new(value: f32) -> SliderHandle {
        SliderHandle(std::rc::Rc::new(std::cell::Cell::new(value)))
    }

    /// Current value (unclamped; sliders clamp to their range).
    #[must_use]
    pub fn get(&self) -> f32 {
        self.0.get()
    }

    /// Set value.
    pub fn set(&self, value: f32) {
        self.0.set(value);
    }
}

/// Reusable slider configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SliderConfig {
    /// Track orientation (default horizontal).
    pub orientation: Option<Orientation>,
    /// Disabled state.
    pub disabled: Option<bool>,
    /// Step snapping (must be > 0).
    pub step: Option<f32>,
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
    pub custom_variant: Option<crate::style::Style>,
}

impl SliderConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> SliderConfig {
        SliderConfig {
            orientation: None,
            disabled: None,
            step: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set track orientation.
    #[must_use]
    pub const fn orientation(mut self, value: Orientation) -> SliderConfig {
        self.orientation = Some(value);
        self
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> SliderConfig {
        self.disabled = Some(value);
        self
    }

    /// Set step.
    #[must_use]
    pub const fn step(mut self, value: f32) -> SliderConfig {
        self.step = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> SliderConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> SliderConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> SliderConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> SliderConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> SliderConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> SliderConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}
/// Behavioral variant: where a pointer press may start a drag.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SliderDragPolicy {
    /// Pressing anywhere on the track jumps the value there
    /// and drags (default).
    #[default]
    JumpToPosition,
    /// Only presses on/near the thumb start a drag.
    ThumbOnly,
}

/// Draggable slider.
pub struct Slider {
    id: ElementId,
    theme: Option<Theme>,
    min: f32,
    max: f32,
    value: f32,
    step: Option<f32>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    cursor: Option<gpui::CursorStyle>,
    on_change: Option<SliderHandler>,
    on_change_end: Option<SliderHandler>,
    handle: Option<SliderHandle>,
    tooltip: Option<TooltipSpec>,
    styles: StyleProps,
    on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    peer_id: Option<String>,
    read_only: bool,
    orientation: Orientation,
    drag_policy: SliderDragPolicy,
    marks: Vec<(f32, String)>,
    inverted: bool,
    value_format: Option<std::rc::Rc<dyn Fn(f32) -> String + 'static>>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Slider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Slider")
            .field("min", &self.min)
            .field("max", &self.max)
            .field("value", &self.value)
            .field("step", &self.step)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl Slider {
    /// New slider over `[min, max]` at `value` (clamped/sanitised).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, min: f32, max: f32, value: f32) -> Slider {
        let (min, max) = if max > min {
            (min, max)
        } else {
            (min, min + 1.0)
        };
        let mut slider = Slider {
            id: id.into(),
            theme: None,
            min,
            max,
            value: value.clamp(min, max),
            step: None,
            disabled: false,
            focus_handle: None,
            cursor: None,
            on_change: None,
            on_change_end: None,
            handle: None,
            tooltip: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Slider,
            ),
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            motion: None,
            effect: None,
            peer_id: None,
            read_only: false,
            orientation: Orientation::Horizontal,
            drag_policy: SliderDragPolicy::JumpToPosition,
            marks: Vec::new(),
            inverted: false,
            value_format: None,
        };
        let defaults = crate::config::current().slider.clone();
        if let Some(v) = defaults.orientation {
            slider.orientation = v;
        }
        if let Some(v) = defaults.disabled {
            slider.disabled = v;
        }
        if let Some(v) = defaults.step {
            slider.step = Some(v).filter(|step| *step > 0.0);
        }
        if let Some(motion) = defaults.motion {
            slider.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            slider.effect = Some(*effect);
        }
        slider.config((*crate::config::current().slider).clone())
    }

    /// Hover tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> Slider {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }

    /// Uncontrolled slider backed by a shared [`SliderHandle`]:
    /// drags/keyboard update the handle (and still fire `on_change`).
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        min: f32,
        max: f32,
        handle: SliderHandle,
    ) -> Slider {
        Slider {
            handle: Some(handle),
            ..Slider::new(id, min, max, 0.0)
        }
    }

    /// Synced shared range behaviour (authoritative clamp/step
    /// normalization for every input path).
    fn behavior(&self) -> crate::interaction::RangeBehavior {
        let mut behavior = if self.handle.is_some() {
            crate::interaction::RangeBehavior::new(self.min, self.max, self.effective_value())
        } else {
            crate::interaction::RangeBehavior::controlled(
                self.min,
                self.max,
                self.effective_value(),
            )
        };
        if let Some(step) = self.step {
            behavior = behavior.with_step(step);
        }
        behavior.disabled(self.disabled).read_only(self.read_only)
    }

    /// Track orientation (vertical fills upward; keyboard and
    /// semantic actions are orientation-independent).
    #[must_use]
    pub fn orientation(mut self, orientation: Orientation) -> Slider {
        self.orientation = orientation;
        self
    }

    /// Behavioral variant: read-only (drag/keyboard/semantic
    /// value changes blocked; focus preserved).
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> Slider {
        self.read_only = read_only;
        self
    }

    /// Behavioral variant: pointer press policy on the track.
    #[must_use]
    pub fn drag_policy(mut self, policy: SliderDragPolicy) -> Slider {
        self.drag_policy = policy;
        self
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`): range bounds /
    /// value / step / disabled / read-only seed this slider
    /// (later builders override; the shared `RangeBehavior`
    /// normalization applies on every path regardless).
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> Slider {
        if let Some(preset) = crate::config::current().behavior_preset_named(name) {
            if let Some(min) = preset.min {
                self.min = min;
            }
            if let Some(max) = preset.max {
                self.max = max;
            }
            if let Some(value) = preset.value {
                self.value = value;
                if let Some(handle) = &self.handle {
                    handle.set(value);
                }
            }
            if let Some(step) = preset.step.filter(|step| *step > 0.0) {
                self.step = Some(step);
            }
            if let Some(disabled) = preset.disabled {
                self.disabled = disabled;
            }
            if let Some(read_only) = preset.read_only {
                self.read_only = read_only;
            }
        }
        self
    }

    /// Automatic peer-state publishing id.
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> Slider {
        self.peer_id = Some(id.into());
        self
    }

    fn effective_value(&self) -> f32 {
        self.handle
            .as_ref()
            .map_or(self.value, SliderHandle::get)
            .clamp(self.min, self.max)
    }

    /// Reusable style overrides (merged over the component variant; see
    /// `plainui::style::Style`). May be called repeatedly; later calls win.
    #[must_use]
    pub fn style(mut self, style: PlainStyle) -> Slider {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: PlainStyle) -> Slider {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: PlainStyle) -> Slider {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: PlainStyle) -> Slider {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> Slider {
        self.styles.hover = build(PlainStyle::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> Slider {
        self.styles.focus = build(PlainStyle::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> Slider {
        self.styles.active = build(PlainStyle::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`]
    /// (merged over the base style while disabled).
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> Slider {
        self.styles.disabled = build(PlainStyle::new());
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Slider {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Slider {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (pointer entered the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Slider {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-leave handler (pointer left the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Slider {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Apply a reusable [`SliderConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply the
    /// active global/scoped config (precedence: built-in defaults →
    /// global/scoped config → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: SliderConfig) -> Slider {
        if let Some(v) = config.orientation {
            self.orientation = v;
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.step {
            self.step = Some(v).filter(|step| *step > 0.0);
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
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
    pub fn theme(mut self, theme: Theme) -> Slider {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Slider {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Slider {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Slider {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Slider {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> Slider {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Snap values to multiples of `step` from `min` (must be > 0).
    #[must_use]
    pub fn step(mut self, step: f32) -> Slider {
        self.step = Some(step).filter(|step| *step > 0.0);
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Slider {
        self.disabled = disabled;
        self
    }

    /// Focus handle: enables keyboard arrows/Home/End adjustment.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Slider {
        self.focus_handle = Some(handle);
        self
    }

    /// Cursor override.
    #[must_use]
    pub fn cursor(mut self, cursor: gpui::CursorStyle) -> Slider {
        self.cursor = Some(cursor);
        self
    }

    /// Change handler (pointer drags and keyboard adjustments).
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Slider {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Tick marks at `(value, label)` positions: a tick is
    /// painted on the track at each value (clamped into range);
    /// non-empty labels render under a horizontal track at their
    /// fraction. Marks do not snap the thumb.
    #[must_use]
    pub fn marks(mut self, marks: Vec<(f32, String)>) -> Slider {
        self.marks = marks;
        self
    }

    /// Invert the visual direction: maximum at the left/bottom,
    /// fill grows from that side, pointer and arrow-key mapping
    /// mirror accordingly. Semantic values are unaffected.
    #[must_use]
    pub fn inverted(mut self, inverted: bool) -> Slider {
        self.inverted = inverted;
        self
    }

    /// Custom formatter for the accessible value text (defaults
    /// to the plain number).
    #[must_use]
    pub fn value_format(mut self, format: impl Fn(f32) -> String + 'static) -> Slider {
        self.value_format = Some(std::rc::Rc::new(format));
        self
    }

    /// Completion handler: fires once per completed interaction —
    /// on pointer release after a drag/click, and immediately
    /// after each keyboard adjustment (discrete commits).
    #[must_use]
    pub fn on_change_end(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> Slider {
        self.on_change_end = Some(Rc::new(handler));
        self
    }

    fn fraction(&self) -> f32 {
        self.behavior().normalized()
    }

    /// Value at a normalised `0.0..=1.0` track fraction (step-snapped).
    #[must_use]
    pub fn value_at_fraction(&self, fraction: f32) -> f32 {
        let fraction = if self.inverted {
            1.0 - fraction.clamp(0.0, 1.0)
        } else {
            fraction
        };
        snap_value(self.min, self.max, self.step, fraction)
    }
}

/// Normalize a semantic write payload to the numeric action the
/// shared `RangeBehavior` consumes: `SetText` (UIA Value pattern)
/// is parsed as one finite number, non-finite `SetValue` payloads
/// are rejected. Finite out-of-range values pass through and are
/// clamped/stepped by the behaviour.
/// Normalize a semantic action for numeric range-like controls:
/// UIA ValuePattern `SetValue(text)` arrives as
/// `SemanticAction::SetText` (GPUI maps it); parse it to
/// `SetValue(f64)`, rejecting non-finite payloads. Shared by
/// Slider/RangeSlider/Rating (one activation contract).
pub(crate) fn as_numeric_action(
    action: crate::semantic_actions::SemanticAction,
) -> Result<crate::semantic_actions::SemanticAction, crate::semantic_actions::ActionError> {
    use crate::semantic_actions::{ActionError, SemanticAction};
    match action {
        SemanticAction::SetText(text) => match text.trim().parse::<f64>() {
            Ok(value) if value.is_finite() => Ok(SemanticAction::SetValue(value)),
            _ => Err(ActionError::InvalidValue),
        },
        SemanticAction::SetValue(value) if !value.is_finite() => Err(ActionError::InvalidValue),
        other => Ok(other),
    }
}

fn snap_value(min: f32, max: f32, step: Option<f32>, fraction: f32) -> f32 {
    // Shared range behaviour owns clamp+step normalization.
    let raw = min + fraction.clamp(0.0, 1.0) * (max - min);
    let mut behavior = crate::interaction::RangeBehavior::new(min, max, raw);
    if let Some(step) = step {
        behavior = behavior.with_step(step);
    }
    behavior
        .request_set(raw)
        .unwrap_or_else(|| behavior.value())
}

#[derive(Clone)]
struct SliderValueAt {
    sink: Rc<RefCell<Option<Bounds<Pixels>>>>,
    min: f32,
    max: f32,
    step: Option<f32>,
    orientation: Orientation,
    inverted: bool,
}

impl SliderValueAt {
    fn compute(&self, position: gpui::Point<Pixels>) -> Option<f32> {
        let bounds = (*self.sink.borrow())?;
        let fraction = match self.orientation {
            Orientation::Horizontal => {
                if bounds.size.width <= px(0.0) {
                    return None;
                }
                (f32::from(position.x - bounds.left()) / f32::from(bounds.size.width))
                    .clamp(0.0, 1.0)
            }
            Orientation::Vertical => {
                if bounds.size.height <= px(0.0) {
                    return None;
                }
                // Minimum at the bottom, maximum at the top.
                1.0 - (f32::from(position.y - bounds.top()) / f32::from(bounds.size.height))
                    .clamp(0.0, 1.0)
            }
        };
        let fraction = if self.inverted {
            1.0 - fraction
        } else {
            fraction
        };
        Some(snap_value(self.min, self.max, self.step, fraction))
    }
}

/// Drag payload for GPUI's drag session (enables pointer capture:
/// drag-move events keep flowing to this element even when the cursor
/// leaves the slider's thin hit area — the previous manual
/// mouse-move tracking stalled outside the element and never reset).
struct SliderDrag;

/// Invisible drag ghost rendered at the cursor during a slider drag.
struct SliderDragGhost;

impl Render for SliderDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct SliderPaint {
    theme: Theme,
    fraction: f32,
    disabled: bool,
    orientation: Orientation,
    marks: Vec<f32>,
    bounds_sink: Rc<RefCell<Option<Bounds<Pixels>>>>,
    /// Minimal hover tracking (set from the root's `on_hover`),
    /// read fresh each paint so thumb/fill react to hover.
    hovered: Rc<Cell<bool>>,
}

impl GpuiElement for SliderPaint {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        style.size.height = relative(1.0).into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    #[allow(clippy::too_many_lines)] // quad assembly for track/fill/thumb in one pass
    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        *self.bounds_sink.borrow_mut() = Some(bounds);
        let colors = &self.theme.colors;
        let track_colour: Hsla = if self.disabled {
            colors.get(SemanticColor::Disabled)
        } else {
            colors.get(SemanticColor::Muted)
        };
        let fill_colour: Hsla = if self.disabled {
            colors.get(SemanticColor::DisabledForeground)
        } else {
            colors.primary
        };
        let thumb_bg: Hsla = colors.get(SemanticColor::Surface);
        let thumb_border: Hsla = if self.disabled {
            colors.get(SemanticColor::Border)
        } else {
            colors.primary
        };
        let (fill_colour, thumb_border) = if self.hovered.get() && !self.disabled {
            (
                colors.hover_over(fill_colour),
                colors.hover_over(thumb_border),
            )
        } else {
            (fill_colour, thumb_border)
        };
        let thumb_d = px(16.0);
        let (track_bounds, fill_bounds, thumb_bounds) = match self.orientation {
            Orientation::Horizontal => {
                let centre_y = bounds.top() + bounds.size.height * 0.5;
                let track_h = px(4.0);
                let track_bounds = Bounds::new(
                    point(bounds.left(), centre_y - track_h * 0.5),
                    size(bounds.size.width, track_h),
                );
                let fill_bounds = Bounds::new(
                    track_bounds.origin,
                    size(track_bounds.size.width * self.fraction, track_h),
                );
                let thumb_x =
                    bounds.left() + track_bounds.size.width * self.fraction - thumb_d * 0.5;
                let thumb_bounds = Bounds::new(
                    point(
                        thumb_x.clamp(bounds.left(), (bounds.right() - thumb_d).max(bounds.left())),
                        centre_y - thumb_d * 0.5,
                    ),
                    size(thumb_d, thumb_d),
                );
                (track_bounds, fill_bounds, thumb_bounds)
            }
            Orientation::Vertical => {
                let centre_x = bounds.left() + bounds.size.width * 0.5;
                let track_w = px(4.0);
                let track_bounds = Bounds::new(
                    point(centre_x - track_w * 0.5, bounds.top()),
                    size(track_w, bounds.size.height),
                );
                // Fill grows upward from the bottom edge.
                let fill_h = track_bounds.size.height * self.fraction;
                let fill_bounds = Bounds::new(
                    point(track_bounds.origin.x, bounds.bottom() - fill_h),
                    size(track_w, fill_h),
                );
                let thumb_cy = bounds.bottom() - track_bounds.size.height * self.fraction;
                let thumb_bounds = Bounds::new(
                    point(
                        centre_x - thumb_d * 0.5,
                        (thumb_cy - thumb_d * 0.5)
                            .clamp(bounds.top(), (bounds.bottom() - thumb_d).max(bounds.top())),
                    ),
                    size(thumb_d, thumb_d),
                );
                (track_bounds, fill_bounds, thumb_bounds)
            }
        };
        window.paint_quad(gpui::fill(track_bounds, track_colour).corner_radii(px(2.0)));
        // Tick marks under/beside the track at exact fractions.
        for mark_fraction in &self.marks {
            let tick = match self.orientation {
                Orientation::Horizontal => Bounds::new(
                    point(
                        track_bounds.left() + track_bounds.size.width * *mark_fraction - px(0.5),
                        track_bounds.bottom() + px(2.0),
                    ),
                    size(px(1.0), px(6.0)),
                ),
                Orientation::Vertical => Bounds::new(
                    point(
                        track_bounds.right() + px(2.0),
                        track_bounds.bottom() - track_bounds.size.height * *mark_fraction - px(3.0),
                    ),
                    size(px(6.0), px(1.0)),
                ),
            };
            window.paint_quad(gpui::fill(tick, track_colour));
        }
        let fill_nonempty = fill_bounds.size.width > px(0.0) && fill_bounds.size.height > px(0.0);
        if fill_nonempty {
            window.paint_quad(gpui::fill(fill_bounds, fill_colour).corner_radii(px(2.0)));
        }
        let mut quad = gpui::fill(thumb_bounds, thumb_bg).corner_radii(px(8.0));
        quad.border_widths = Edges::all(px(2.0));
        quad.border_color = thumb_border;
        window.paint_quad(quad);
    }
}

impl IntoElement for Slider {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // paint wiring + pointer/keyboard handlers
    fn into_element(self) -> AnyElement {
        let comp_id = self.id.clone();
        let mut a11y_info = self.accessibility.clone();
        a11y_info.value_min = Some(f64::from(self.min));
        a11y_info.value_max = Some(f64::from(self.max));
        a11y_info.value_now = Some(f64::from(self.effective_value()));
        a11y_info.value_text = Some(match &self.value_format {
            Some(format) => format(self.effective_value()).into(),
            None => format!("{}", self.effective_value()).into(),
        });
        a11y_info.disabled = self.disabled;
        a11y_info.read_only = self.read_only;
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = self.on_change.clone();
            let semantic_handle = self.handle.clone();
            let behavior = self.behavior();
            let disabled = self.disabled;
            let peer_id = self.peer_id.clone();
            std::rc::Rc::new(move |action, _bounds, window, cx| {
                if handler.is_none() && semantic_handle.is_none() {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                }
                let action = as_numeric_action(action)?;
                let mut behavior = behavior;
                let next = behavior.handle_action(action)?;
                if let Some(handle) = &semantic_handle {
                    handle.set(next);
                }
                if let Some(peer) = &peer_id {
                    crate::responsive::update_peer_state(window, peer, |peer| {
                        peer.disabled = disabled;
                    });
                }
                if let Some(handler) = &handler {
                    handler(next, window, cx);
                }
                Ok(())
            })
        };
        let a11y_focus = self.focus_handle.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let bounds_sink: Rc<RefCell<Option<Bounds<Pixels>>>> = Rc::new(RefCell::new(None));
        let hit_height = resolve_theme(self.theme.clone())
            .tokens
            .control_height(crate::tokens::ControlSize::Sm);
        let hovered_cell: Rc<Cell<bool>> = Rc::new(Cell::new(false));
        let paint = SliderPaint {
            theme: resolve_theme(self.theme.clone()),
            fraction: if self.inverted {
                1.0 - self.fraction()
            } else {
                self.fraction()
            },
            disabled: self.disabled,
            orientation: self.orientation,
            marks: self
                .marks
                .iter()
                .map(|(value, _label)| {
                    let f = if self.max > self.min {
                        ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    if self.inverted { 1.0 - f } else { f }
                })
                .collect(),
            bounds_sink: bounds_sink.clone(),
            hovered: hovered_cell.clone(),
        };
        let mut element = match self.orientation {
            Orientation::Horizontal => div().id(self.id.clone()).relative().w_full().h(hit_height),
            Orientation::Vertical => div().id(self.id.clone()).relative().w(hit_height).h_full(),
        };
        element = element
            .cursor(match self.cursor {
                Some(cursor) if !self.disabled => cursor,
                _ if self.disabled => gpui::CursorStyle::OperationNotAllowed,
                _ => gpui::CursorStyle::PointingHand,
            })
            .child(paint)
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded_token(
                &resolve_theme(self.theme.clone()).tokens,
                crate::tokens::Radius::Sm,
            );
        if let Some(handle) = &self.focus_handle {
            element = element.track_focus(handle).tab_stop(true);
            let ring = resolve_theme(self.theme.clone()).colors.focus_ring;
            element = element.focus(move |style| style.border_color(ring));
            let keyboard_handle = self.handle.clone();
            let inverted = self.inverted;
            let behavior = self.behavior();
            let handler = self.on_change.clone();
            let end_handler = self.on_change_end.clone();
            let key_peer = self.peer_id.clone();
            if !self.disabled
                && (self.on_change.is_some()
                    || self.handle.is_some()
                    || self.on_change_end.is_some())
            {
                element = element.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let mut behavior = behavior;
                    let next = match event.keystroke.key.as_str() {
                        "left" | "down" => {
                            if inverted {
                                behavior.increment()
                            } else {
                                behavior.decrement()
                            }
                        }
                        "right" | "up" => {
                            if inverted {
                                behavior.decrement()
                            } else {
                                behavior.increment()
                            }
                        }
                        "pageup" => {
                            if inverted {
                                behavior.page_decrement()
                            } else {
                                behavior.page_increment()
                            }
                        }
                        "pagedown" => {
                            if inverted {
                                behavior.page_increment()
                            } else {
                                behavior.page_decrement()
                            }
                        }
                        "home" => behavior.home(),
                        "end" => behavior.end(),
                        _ => None,
                    };
                    if let Some(next) = next {
                        if let Some(handle) = &keyboard_handle {
                            handle.set(next);
                        }
                        if let Some(peer) = &key_peer {
                            crate::responsive::update_peer_state(window, peer, |peer| {
                                peer.disabled = false;
                            });
                        }
                        if let Some(handler) = &handler {
                            handler(next, window, cx);
                        }
                        if let Some(end_handler) = &end_handler {
                            end_handler(next, window, cx);
                        }
                    }
                });
            }
        }
        if !self.disabled
            && !self.read_only
            && (self.on_change.is_some() || self.handle.is_some() || self.on_change_end.is_some())
        {
            let handler = self.on_change.clone();
            let end_handler = self.on_change_end.clone();
            let sink = bounds_sink.clone();
            let (min, max, step) = (self.min, self.max, self.step);
            let slider_handle = self.handle.clone();
            let value_at = SliderValueAt {
                sink: sink.clone(),
                min,
                max,
                step,
                orientation: self.orientation,
                inverted: self.inverted,
            };
            let value_at_up = value_at.clone();
            let capture_owner = format!("slider:{comp_id:?}");
            let drag_policy = self.drag_policy;
            let orientation = self.orientation;
            let thumb_fraction = if self.inverted {
                1.0 - self.fraction()
            } else {
                self.fraction()
            };
            element = element
                .on_mouse_down(MouseButton::Left, {
                    let handler = handler.clone();
                    let slider_handle = slider_handle.clone();
                    let value_at = value_at.clone();
                    let capture_owner = capture_owner.clone();
                    move |event: &MouseDownEvent, window, cx| {
                        // GPUI's drag session owns move routing;
                        // the capture engine tracks ownership so
                        // unexpected capture loss cleans up here too
                        // (the session itself is ended by GPUI).
                        if drag_policy == SliderDragPolicy::ThumbOnly {
                            let in_thumb =
                                value_at
                                    .sink
                                    .borrow()
                                    .is_some_and(|bounds| match orientation {
                                        Orientation::Horizontal => {
                                            if bounds.size.width <= px(0.0) {
                                                return false;
                                            }
                                            let thumb_cx =
                                                bounds.left() + bounds.size.width * thumb_fraction;
                                            (event.position.x - thumb_cx).abs() <= px(12.0)
                                        }
                                        Orientation::Vertical => {
                                            if bounds.size.height <= px(0.0) {
                                                return false;
                                            }
                                            let thumb_cy = bounds.bottom()
                                                - bounds.size.height * thumb_fraction;
                                            (event.position.y - thumb_cy).abs() <= px(12.0)
                                        }
                                    });
                            if !in_thumb {
                                return;
                            }
                        }
                        if !crate::pointer_capture::acquire(
                            window,
                            capture_owner.clone(),
                            |_window, _cx| {},
                        ) {
                            return;
                        }
                        if let Some(value) = value_at.compute(event.position) {
                            if let Some(handle) = &slider_handle {
                                handle.set(value);
                            }
                            if let Some(handler) = &handler {
                                handler(value, window, cx);
                            }
                        }
                    }
                })
                .on_drag(SliderDrag, |_value, _offset, _window, cx| {
                    cx.new(|_cx| SliderDragGhost)
                })
                .on_drag_move::<SliderDrag>({
                    let handler = handler.clone();
                    let slider_handle = slider_handle.clone();
                    let owner = capture_owner.clone();
                    move |event: &DragMoveEvent<SliderDrag>, window, cx| {
                        if !crate::pointer_capture::is_owner(window, &owner) {
                            return;
                        }
                        let Some(value) = value_at.compute(event.event.position) else {
                            return;
                        };
                        if let Some(handle) = &slider_handle {
                            handle.set(value);
                        }
                        if let Some(handler) = &handler {
                            handler(value, window, cx);
                        }
                    }
                })
                .on_mouse_up(MouseButton::Left, {
                    let capture_owner = capture_owner.clone();
                    let end_handler = end_handler.clone();
                    let slider_handle = slider_handle.clone();
                    let value_at = value_at_up.clone();
                    move |event: &gpui::MouseUpEvent, window, cx| {
                        if crate::pointer_capture::release(window, &capture_owner)
                            && let Some(end_handler) = &end_handler
                        {
                            let value = match &slider_handle {
                                Some(handle) => Some(handle.get()),
                                None => value_at.compute(event.position),
                            };
                            if let Some(value) = value {
                                end_handler(value, window, cx);
                            }
                        }
                    }
                })
                .on_mouse_up_out(MouseButton::Left, {
                    let capture_owner = capture_owner.clone();
                    let end_handler = end_handler.clone();
                    let slider_handle = slider_handle.clone();
                    let value_at = value_at_up.clone();
                    move |event: &gpui::MouseUpEvent, window, cx| {
                        if crate::pointer_capture::release(window, &capture_owner)
                            && let Some(end_handler) = &end_handler
                        {
                            let value = match &slider_handle {
                                Some(handle) => Some(handle.get()),
                                None => value_at.compute(event.position),
                            };
                            if let Some(value) = value {
                                end_handler(value, window, cx);
                            }
                        }
                    }
                });
        }
        let element =
            self.styles
                .apply_all(element, &resolve_theme(self.theme.clone()), self.disabled);
        let mut element =
            self.styles
                .apply_active(element, &resolve_theme(self.theme.clone()), self.disabled);
        {
            // Single on_hover (GPUI allows one per element):
            // paint hover cell + peer state + enter/leave.
            let hovered_cell = hovered_cell.clone();
            let hover_peer = self.peer_id.clone();
            let hover_disabled = self.disabled;
            let enter_handler = if self.disabled {
                None
            } else {
                self.on_mouse_enter.clone()
            };
            let leave_handler = if self.disabled {
                None
            } else {
                self.on_mouse_leave.clone()
            };
            element = element.on_hover(move |hovered, window, cx| {
                hovered_cell.set(*hovered);
                if let Some(peer) = &hover_peer {
                    crate::responsive::update_peer_state(window, peer, |peer| {
                        peer.hovered = *hovered;
                        peer.disabled = hover_disabled;
                    });
                }
                if *hovered {
                    if let Some(handler) = &enter_handler {
                        handler(window, cx);
                    }
                } else if let Some(handler) = &leave_handler {
                    handler(window, cx);
                }
            });
        }
        if let Some(handle) = &self.focus_handle
            && (self.on_focus.is_some() || self.on_blur.is_some())
        {
            element = crate::components::focus_watcher::wrap_focus(
                element.into_any_element(),
                (self.id.clone(), "focus").into(),
                handle.clone(),
                self.on_focus.clone(),
                self.on_blur.clone(),
            );
        }
        let wrapped = match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger(
                (self.id.clone(), "tooltip").into(),
                self.theme.clone(),
                self.focus_handle.clone(),
                spec,
                element.into_any_element(),
            )
            .into_any_element(),
            None => element.into_any_element(),
        };
        // Mark labels under a horizontal track, positioned at
        // their exact fractions (ticks are painted on the track
        // itself for both orientations).
        let wrapped = if self.orientation == Orientation::Horizontal
            && self.marks.iter().any(|(_value, label)| !label.is_empty())
        {
            use crate::styling::TokenStyleExt as _;
            let label_theme = resolve_theme(self.theme.clone());
            let label_tokens = label_theme.tokens.clone();
            let mut labels = div().relative().w_full().h(px(16.0)).flex_none();
            for (value, label) in &self.marks {
                if label.is_empty() {
                    continue;
                }
                let fraction = if self.max > self.min {
                    ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let fraction = if self.inverted {
                    1.0 - fraction
                } else {
                    fraction
                };
                labels = labels.child(
                    div()
                        .absolute()
                        .left(gpui::relative(fraction))
                        .typography_token(
                            &label_tokens,
                            crate::tokens::TextSize::Sm,
                            crate::tokens::Weight::Normal,
                            crate::tokens::LineHeight::Snug,
                        )
                        .text_theme(&label_theme, SemanticColor::MutedForeground)
                        .child(label.clone()),
                );
            }
            div()
                .flex()
                .flex_col()
                .child(wrapped)
                .child(labels)
                .into_any_element()
        } else {
            wrapped
        };
        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                wrapped,
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}

impl SliderConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> SliderConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SliderConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for SliderConfig {
    fn merged(self, other: SliderConfig) -> SliderConfig {
        SliderConfig {
            orientation: other.orientation.or(self.orientation),
            disabled: other.disabled.or(self.disabled),
            step: other.step.or(self.step),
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
        }
    }
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::float_cmp)]
mod tests {
    use super::*;
    use gpui::{Context, ParentElement, Render, TestAppContext, point};
    use std::cell::Cell;
    use std::rc::Rc;

    struct Root {
        seen: Rc<Cell<Option<f32>>>,
    }

    impl Render for Root {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let seen = self.seen.clone();
            div().size_full().child(div().w(px(200.0)).child(
                Slider::new("vol", 0.0, 100.0, 25.0).on_change(move |value, _w, _cx| {
                    seen.set(Some(value));
                }),
            ))
        }
    }

    #[gpui::test]
    fn drag_reports_value_at_position(cx: &mut TestAppContext) {
        let seen = Rc::new(Cell::new(None));
        let (_root, cx) = cx.add_window_view(|_window, _cx| Root { seen: seen.clone() });
        cx.simulate_mouse_down(
            point(px(150.0), px(12.0)),
            gpui::MouseButton::Left,
            gpui::Modifiers::default(),
        );
        let value = seen.get().expect("slider should report a value");
        assert!((70.0..=80.0).contains(&value), "value {value} near 75");
    }

    #[gpui::test]
    fn drag_outside_element_bounds_continues(cx: &mut TestAppContext) {
        let seen = Rc::new(Cell::new(None));
        let (_root, cx) = cx.add_window_view(|_window, _cx| Root { seen: seen.clone() });
        cx.simulate_mouse_down(
            point(px(50.0), px(14.0)),
            gpui::MouseButton::Left,
            gpui::Modifiers::default(),
        );
        // First move inside the element (starts the GPUI drag), then
        // far below the slider's 28px hit area while pressed: with
        // pointer capture (GPUI drag) the value must still track.
        cx.simulate_mouse_move(
            point(px(70.0), px(14.0)),
            Some(gpui::MouseButton::Left),
            gpui::Modifiers::default(),
        );
        cx.simulate_mouse_move(
            point(px(150.0), px(120.0)),
            Some(gpui::MouseButton::Left),
            gpui::Modifiers::default(),
        );
        let dragged = seen.get().expect("drag should report a value");
        assert!(
            (65.0..=85.0).contains(&dragged),
            "drag outside bounds should track to ~75, got {dragged}"
        );
        cx.simulate_mouse_up(
            point(px(150.0), px(120.0)),
            gpui::MouseButton::Left,
            gpui::Modifiers::default(),
        );
        cx.simulate_mouse_move(
            point(px(20.0), px(14.0)),
            None::<gpui::MouseButton>,
            gpui::Modifiers::default(),
        );
        assert_eq!(
            seen.get(),
            Some(dragged),
            "value must not change after drag ends"
        );
    }

    #[test]
    fn fraction_and_snapping() {
        let slider = Slider::new("s", 0.0, 100.0, 25.0).step(10.0);
        assert_eq!(slider.fraction(), 0.25);
        assert_eq!(slider.value_at_fraction(0.74), 70.0);
        assert_eq!(slider.value_at_fraction(0.76), 80.0);
        assert_eq!(slider.value_at_fraction(2.0), 100.0);
    }
}
