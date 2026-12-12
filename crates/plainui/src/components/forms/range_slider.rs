//! RangeSlider: a draggable (and keyboard-adjustable) dual-thumb
//! range over `[min, max]`, horizontal.
//!
//! The track, range fill, and both thumbs are painted by a small
//! custom element (mirroring `Slider`'s paint); pointer handling
//! reads the element bounds the paint step recorded, and drags
//! run through GPUI's drag session plus the shared pointer
//! capture engine, so fractions stay exact even outside the
//! track's hit area. Pressing the track jumps the nearer thumb
//! there and drags it; thumbs never cross (the moved thumb
//! clamps against the other).
//!
//! Controlled `value: (low, high)` with optional step snapping,
//! or uncontrolled via a shared [`RangeSliderHandle`]. Keyboard:
//! with `.focus_handle(..)`, Left/Right adjust the active thumb
//! (clicked/dragged last, or `.active_thumb(..)`), Shift+arrows
//! adjust the other thumb, Home/End move the addressed thumb to
//! its reachable bounds; with per-thumb focus handles
//! (`.low_focus_handle(..)`/`.high_focus_handle(..)`) arrows
//! address whichever thumb currently holds focus instead.
//!
//! Accessibility topology: a root `Group` node (carrying the
//! component name/description from `.accessible_label(..)` /
//! `.accessible_description(..)`/`.accessibility(..)`) containing
//! exactly two `Slider` nodes, one per thumb, named "Low" and
//! "High" by default (`.low_accessible_label(..)` /
//! `.high_accessible_label(..)` override). Each thumb node is a
//! single-valued slider: its UIA RangeValue pattern reports the
//! thumb's *reachable* bounds (low: `[min, high]`; high:
//! `[low, max]`), `value_now` = the thumb value, and
//! `value_text` = that same value as a number string, so the
//! Value pattern exposed alongside RangeValue round-trips.
//! Semantic Increment/Decrement/SetValue/SetText(numeric, via
//! the shared `as_numeric_action` from `Slider`) address their
//! own thumb: finite writes clamp/step-snap via the shared
//! `RangeBehavior` and then against the other thumb (the
//! `commit_pair` ordering rule, so `low <= high` always holds);
//! non-finite or unparseable numeric payloads are
//! `InvalidValue`. All writes go through the same `commit_pair`
//! path as pointer/keyboard.

use crate::semantic::SemanticColor;
use crate::style::{Style as PlainStyle, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, Bounds, Context, DragMoveEvent, Edges, Element as GpuiElement,
    ElementId, FocusHandle, GlobalElementId, Hsla, InspectorElementId, InteractiveElement,
    IntoElement, KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, ParentElement, Pixels,
    Render, StatefulInteractiveElement, Style, Styled, Window, div, point, px, relative, size,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

/// Range change handler receiving the new `(low, high)` value.
pub type RangeSliderHandler = Rc<dyn Fn((f32, f32), &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`RangeSlider::uncontrolled`].
#[derive(Clone, Debug)]
pub struct RangeSliderHandle(pub Rc<RefCell<(f32, f32)>>);

impl RangeSliderHandle {
    /// New handle with initial `(low, high)` value.
    #[must_use]
    pub fn new(value: (f32, f32)) -> RangeSliderHandle {
        RangeSliderHandle(Rc::new(RefCell::new(value)))
    }

    /// Current value (unclamped; the slider normalizes to its range).
    #[must_use]
    pub fn get(&self) -> (f32, f32) {
        *self.0.borrow()
    }

    /// Set value.
    pub fn set(&self, value: (f32, f32)) {
        *self.0.borrow_mut() = value;
    }
}

/// Which thumb keyboard arrows address by default.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum RangeThumb {
    /// The low (minimum) thumb.
    #[default]
    Low,
    /// The high (maximum) thumb.
    High,
}

impl RangeThumb {
    fn index(self) -> usize {
        match self {
            RangeThumb::Low => 0,
            RangeThumb::High => 1,
        }
    }
}

/// Reusable RangeSlider configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RangeSliderConfig {
    /// Disabled state.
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
    pub custom_variant: Option<crate::style::Style>,
}

impl RangeSliderConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> RangeSliderConfig {
        RangeSliderConfig {
            disabled: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set disabled.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> RangeSliderConfig {
        self.disabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> RangeSliderConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> RangeSliderConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> RangeSliderConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> RangeSliderConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> RangeSliderConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> RangeSliderConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Dual-thumb range slider.
pub struct RangeSlider {
    id: ElementId,
    theme: Option<Theme>,
    min: f32,
    max: f32,
    value: (f32, f32),
    step: Option<f32>,
    disabled: bool,
    read_only: bool,
    focus_handle: Option<FocusHandle>,
    low_focus_handle: Option<FocusHandle>,
    high_focus_handle: Option<FocusHandle>,
    low_accessible_label: Option<gpui::SharedString>,
    high_accessible_label: Option<gpui::SharedString>,
    cursor: Option<gpui::CursorStyle>,
    on_change: Option<RangeSliderHandler>,
    on_change_end: Option<RangeSliderHandler>,
    handle: Option<RangeSliderHandle>,
    styles: StyleProps,
    on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    min_distance: Option<f32>,
    max_distance: Option<f32>,
    range_drag: bool,
    active_thumb: RangeThumb,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for RangeSlider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RangeSlider")
            .field("min", &self.min)
            .field("max", &self.max)
            .field("value", &self.value)
            .field("step", &self.step)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

impl RangeSlider {
    /// New range slider over `[min, max]` at `(low, high)`
    /// (clamped, snapped, and ordered when rendered).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, min: f32, max: f32, value: (f32, f32)) -> RangeSlider {
        let (min, max) = if max > min {
            (min, max)
        } else {
            (min, min + 1.0)
        };
        let mut slider = RangeSlider {
            id: id.into(),
            theme: None,
            min,
            max,
            value,
            step: None,
            disabled: false,
            read_only: false,
            focus_handle: None,
            low_focus_handle: None,
            high_focus_handle: None,
            low_accessible_label: None,
            high_accessible_label: None,
            cursor: None,
            on_change: None,
            on_change_end: None,
            handle: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Slider,
            ),
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            min_distance: None,
            max_distance: None,
            range_drag: true,
            active_thumb: RangeThumb::Low,
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().range_slider.clone();
        if let Some(v) = defaults.disabled {
            slider.disabled = v;
        }
        if let Some(motion) = defaults.motion {
            slider.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            slider.effect = Some(*effect);
        }
        slider
    }

    /// Uncontrolled range slider backed by a shared
    /// [`RangeSliderHandle`]: drags/keyboard update the handle
    /// (and still fire `on_change`).
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        min: f32,
        max: f32,
        handle: RangeSliderHandle,
    ) -> RangeSlider {
        RangeSlider {
            handle: Some(handle),
            ..RangeSlider::new(id, min, max, (min, max))
        }
    }

    /// Effective `(low, high)`: handle value (uncontrolled) or
    /// controlled value, snapped to step and ordered `low <= high`.
    fn effective_value(&self) -> (f32, f32) {
        let raw = self
            .handle
            .as_ref()
            .map_or(self.value, RangeSliderHandle::get);
        normalize_pair(
            self.min,
            self.max,
            self.step,
            self.min_distance,
            self.max_distance,
            raw,
        )
    }

    /// Snap values to multiples of `step` from `min` (must be > 0).
    #[must_use]
    pub fn step(mut self, step: f32) -> RangeSlider {
        self.step = Some(step).filter(|step| *step > 0.0);
        self
    }

    /// Minimum distance between thumbs (low thumb stops this far
    /// below high and vice versa). Negative values are ignored.
    #[must_use]
    pub fn min_distance(mut self, distance: f32) -> RangeSlider {
        self.min_distance = Some(distance).filter(|d| *d >= 0.0);
        self
    }

    /// Maximum distance between thumbs (moving one thumb away
    /// from the other stops at this gap). Negative values and
    /// values below the step are ignored; a max below an also-set
    /// min yields to the min in normalization.
    #[must_use]
    pub fn max_distance(mut self, distance: f32) -> RangeSlider {
        self.max_distance = Some(distance).filter(|d| *d > 0.0);
        self
    }

    /// Dragging the selected range (pressing between the thumbs)
    /// moves both thumbs together, preserving their distance.
    /// Default `true`; `false` restores jump-nearest-thumb
    /// behaviour everywhere on the track.
    #[must_use]
    pub fn range_drag(mut self, enabled: bool) -> RangeSlider {
        self.range_drag = enabled;
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> RangeSlider {
        self.disabled = disabled;
        self
    }

    /// Behavioral variant: read-only (drag/keyboard/semantic
    /// value changes blocked; focus preserved).
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> RangeSlider {
        self.read_only = read_only;
        self
    }

    /// Thumb addressed by plain arrow keys (default low);
    /// Shift+arrows address the other thumb, and pointer
    /// interaction moves the active thumb to the one grabbed.
    #[must_use]
    pub fn active_thumb(mut self, thumb: RangeThumb) -> RangeSlider {
        self.active_thumb = thumb;
        self
    }

    /// Focus handle: enables keyboard adjustment.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> RangeSlider {
        self.focus_handle = Some(handle);
        self
    }

    /// Per-thumb focus handle for the low thumb's slider node:
    /// enables keyboard adjustment of the low thumb while it is
    /// focused (and makes that node the tab stop owner's target
    /// for semantic `Focus`). Falls back to `.focus_handle(..)`
    /// when unset.
    #[must_use]
    pub fn low_focus_handle(mut self, handle: FocusHandle) -> RangeSlider {
        self.low_focus_handle = Some(handle);
        self
    }

    /// Per-thumb focus handle for the high thumb's slider node:
    /// enables keyboard adjustment of the high thumb while it is
    /// focused. Falls back to `.focus_handle(..)` when unset.
    #[must_use]
    pub fn high_focus_handle(mut self, handle: FocusHandle) -> RangeSlider {
        self.high_focus_handle = Some(handle);
        self
    }

    /// Cursor override.
    #[must_use]
    pub fn cursor(mut self, cursor: gpui::CursorStyle) -> RangeSlider {
        self.cursor = Some(cursor);
        self
    }

    /// Change handler (pointer drags and keyboard adjustments).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn((f32, f32), &mut Window, &mut App) + 'static,
    ) -> RangeSlider {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Completion handler: fires once per completed interaction —
    /// on pointer release after a drag/click, and immediately
    /// after each keyboard adjustment (discrete commits).
    #[must_use]
    pub fn on_change_end(
        mut self,
        handler: impl Fn((f32, f32), &mut Window, &mut App) + 'static,
    ) -> RangeSlider {
        self.on_change_end = Some(Rc::new(handler));
        self
    }

    /// Apply a reusable [`RangeSliderConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: RangeSliderConfig) -> RangeSlider {
        if let Some(v) = config.disabled {
            self.disabled = v;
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

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> RangeSlider {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> RangeSlider {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> RangeSlider {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    /// Names the root container node; the per-thumb slider nodes
    /// keep their own names (see `.low_accessible_label(..)`).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> RangeSlider {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible name of the low thumb's slider node
    /// (default "Low").
    #[must_use]
    pub fn low_accessible_label(mut self, label: impl Into<gpui::SharedString>) -> RangeSlider {
        self.low_accessible_label = Some(label.into());
        self
    }

    /// Accessible name of the high thumb's slider node
    /// (default "High").
    #[must_use]
    pub fn high_accessible_label(mut self, label: impl Into<gpui::SharedString>) -> RangeSlider {
        self.high_accessible_label = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> RangeSlider {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> RangeSlider {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> RangeSlider {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> RangeSlider {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (pointer entered the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> RangeSlider {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-leave handler (pointer left the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> RangeSlider {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: PlainStyle) -> RangeSlider {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: PlainStyle) -> RangeSlider {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: PlainStyle) -> RangeSlider {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: PlainStyle) -> RangeSlider {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`PlainStyle`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> RangeSlider {
        self.styles.hover = build(PlainStyle::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`PlainStyle`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> RangeSlider {
        self.styles.focus = build(PlainStyle::new());
        self
    }

    /// Active-state style built by a closure over an empty [`PlainStyle`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> RangeSlider {
        self.styles.active = build(PlainStyle::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`PlainStyle`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> RangeSlider {
        self.styles.disabled = build(PlainStyle::new());
        self
    }

    /// Value at a normalised `0.0..=1.0` track fraction (step-snapped).
    #[must_use]
    pub fn value_at_fraction(&self, fraction: f32) -> f32 {
        snap_value(self.min, self.max, self.step, fraction)
    }
}

/// Per-thumb semantic-action handler: SetValue/SetText(numeric)
/// and Increment/Decrement address thumb `thumb` (0 = low,
/// 1 = high) only, clamped against the other thumb via
/// `move_thumb` (the `commit_pair` ordering rule).
#[allow(clippy::too_many_arguments)]
fn thumb_semantic_handler(
    thumb: usize,
    handler: Option<RangeSliderHandler>,
    handle: Option<RangeSliderHandle>,
    min: f32,
    max: f32,
    step: Option<f32>,
    min_distance: Option<f32>,
    max_distance: Option<f32>,
    disabled: bool,
    read_only: bool,
    current: (f32, f32),
) -> crate::semantic_actions::SemanticActionHandler {
    Rc::new(move |action, _bounds, window, cx| {
        if handler.is_none() && handle.is_none() {
            return Err(crate::semantic_actions::ActionError::Unsupported);
        }
        let action = crate::components::forms::slider::as_numeric_action(action)?;
        let thumb_value = [current.0, current.1][thumb];
        let mut behavior = crate::interaction::RangeBehavior::new(min, max, thumb_value)
            .disabled(disabled)
            .read_only(read_only);
        if let Some(step) = step {
            behavior = behavior.with_step(step);
        }
        let next_value = behavior.handle_action(action)?;
        let next = move_thumb(
            min,
            max,
            step,
            min_distance,
            max_distance,
            current,
            thumb,
            next_value,
        );
        commit_pair(handle.as_ref(), handler.as_ref(), current, next, window, cx);
        Ok(())
    })
}

/// Accessibility info for one thumb's slider node, built locally
/// from the component base info (no shared `AccessibilityInfo`
/// extension): reachable bounds, own name (override or the
/// "Low"/"High" default), own value in `value_now`/`value_text`
/// so both UIA patterns round-trip this thumb only.
fn thumb_accessibility_info(
    base: &crate::accessibility::AccessibilityInfo,
    thumb: RangeThumb,
    min: f32,
    max: f32,
    pair: (f32, f32),
    name_override: Option<&gpui::SharedString>,
) -> crate::accessibility::AccessibilityInfo {
    let mut info = base.clone();
    info.role = crate::accessibility::SemanticRole::Slider;
    info.name = Some(name_override.cloned().unwrap_or_else(|| match thumb {
        RangeThumb::Low => "Low".into(),
        RangeThumb::High => "High".into(),
    }));
    let (value_min, value_max, value_now) = match thumb {
        RangeThumb::Low => (min, pair.1, pair.0),
        RangeThumb::High => (pair.0, max, pair.1),
    };
    info.value_min = Some(f64::from(value_min));
    info.value_max = Some(f64::from(value_max));
    info.value_now = Some(f64::from(value_now));
    info.value_text = Some(format!("{value_now}").into());
    info.text_value = None;
    info.selection_start = None;
    info.selection_end = None;
    info
}

/// Snap one value through the shared range behaviour.
fn snap_one(min: f32, max: f32, step: Option<f32>, value: f32) -> f32 {
    let mut behavior = crate::interaction::RangeBehavior::new(min, max, value);
    if let Some(step) = step {
        behavior = behavior.with_step(step);
    }
    behavior
        .request_set(value)
        .unwrap_or_else(|| behavior.value())
}

/// Value at a normalised `0.0..=1.0` track fraction (step-snapped).
fn snap_value(min: f32, max: f32, step: Option<f32>, fraction: f32) -> f32 {
    let raw = min + fraction.clamp(0.0, 1.0) * (max - min);
    snap_one(min, max, step, raw)
}

/// Clamp, snap, and order a `(low, high)` pair.
fn normalize_pair(
    min: f32,
    max: f32,
    step: Option<f32>,
    min_distance: Option<f32>,
    max_distance: Option<f32>,
    pair: (f32, f32),
) -> (f32, f32) {
    let mut lo = snap_one(min, max, step, pair.0);
    let mut hi = snap_one(min, max, step, pair.1);
    if lo > hi {
        std::mem::swap(&mut lo, &mut hi);
    }
    if let Some(min_d) = min_distance
        && hi - lo < min_d
    {
        // Expand high first, then pull low down.
        hi = snap_one(min, max, step, (lo + min_d).min(max));
        if hi - lo < min_d {
            lo = snap_one(min, max, step, (hi - min_d).max(min));
            hi = snap_one(min, max, step, lo + min_d);
        }
    }
    if let Some(max_d) = max_distance
        && hi - lo > max_d
    {
        hi = snap_one(min, max, step, lo + max_d);
        if hi - lo < min_distance.unwrap_or(0.0) {
            lo = snap_one(min, max, step, hi - min_distance.unwrap_or(0.0));
        }
    }
    (lo, hi)
}

/// Move thumb `thumb` (0 = low, 1 = high) to `value` (snapped,
/// clamped against the other thumb so thumbs never cross).
#[allow(clippy::too_many_arguments)] // thumb-move bounds bundle mirrors normalize_pair
fn move_thumb(
    min: f32,
    max: f32,
    step: Option<f32>,
    min_distance: Option<f32>,
    max_distance: Option<f32>,
    pair: (f32, f32),
    thumb: usize,
    value: f32,
) -> (f32, f32) {
    let snapped = snap_one(min, max, step, value);
    let min_d = min_distance.unwrap_or(0.0);
    if thumb == 0 {
        let mut lo = snapped.min((pair.1 - min_d).max(min));
        if let Some(max_d) = max_distance {
            lo = lo.max((pair.1 - max_d).max(min));
        }
        (lo, pair.1)
    } else {
        let mut hi = snapped.max((pair.0 + min_d).min(max));
        if let Some(max_d) = max_distance {
            hi = hi.min((pair.0 + max_d).min(max));
        }
        if hi < pair.0 {
            hi = pair.0;
        }
        (pair.0, hi)
    }
}

/// Move both thumbs together (range drag): `grab_offset` is
/// the pointer's distance from the low thumb at grab time,
/// so the pair keeps its shape and distance, clamped inside
/// `[min, max]` and re-normalized against step/distance
/// policies at the end.
#[allow(clippy::too_many_arguments)] // range-move bounds bundle mirrors normalize_pair
fn move_range(
    min: f32,
    max: f32,
    step: Option<f32>,
    min_distance: Option<f32>,
    max_distance: Option<f32>,
    pair: (f32, f32),
    grab_offset: f32,
    value: f32,
) -> (f32, f32) {
    let distance = pair.1 - pair.0;
    let lo = snap_one(min, max, step, value - grab_offset).min((max - distance).max(min));
    normalize_pair(
        min,
        max,
        step,
        min_distance,
        max_distance,
        (lo, lo + distance),
    )
}

/// Commit a candidate pair: write the handle (when
/// uncontrolled) and fire `on_change` when the effective pair
/// actually changed.
fn commit_pair(
    handle: Option<&RangeSliderHandle>,
    handler: Option<&RangeSliderHandler>,
    current: (f32, f32),
    next: (f32, f32),
    window: &mut Window,
    cx: &mut App,
) -> bool {
    if next == current {
        return false;
    }
    if let Some(handle) = handle {
        handle.set(next);
    }
    if let Some(handler) = handler {
        handler(next, window, cx);
    }
    true
}

/// Keyboard handler for one focus layer of the track (`layer`
/// 0 = the outer/low div, 1 = the inner/high div). Routing:
/// when explicit per-thumb handles are in play (distinct low +
/// high handles, or a high handle alone), the thumb whose handle
/// is focused receives the key and the other layer ignores it
/// (keys bubble from the inner layer to the outer, so exactly
/// one layer acts); otherwise the legacy rule applies — arrows
/// address the active thumb, Shift+arrows the other thumb.
#[allow(clippy::too_many_arguments)]
fn range_key_handler(
    layer: usize,
    key_handle: Option<RangeSliderHandle>,
    handler: Option<RangeSliderHandler>,
    end_handler: Option<RangeSliderHandler>,
    key_active: Rc<Cell<usize>>,
    low_focus: Option<FocusHandle>,
    high_focus: Option<FocusHandle>,
    min: f32,
    max: f32,
    step: Option<f32>,
    min_distance: Option<f32>,
    max_distance: Option<f32>,
    disabled: bool,
    read_only: bool,
    current: (f32, f32),
) -> impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static {
    move |event: &KeyDownEvent, window, cx| {
        let explicit = match (&low_focus, &high_focus) {
            (Some(low), Some(high)) => low != high,
            (None, Some(_)) => true,
            _ => false,
        };
        let thumb = if explicit {
            match (&low_focus, &high_focus) {
                (_, Some(high)) if high.is_focused(window) => 1,
                (Some(_), _) => 0,
                _ => 1,
            }
        } else if event.keystroke.modifiers.shift {
            1 - key_active.get()
        } else {
            key_active.get()
        };
        if explicit && thumb != layer {
            return;
        }
        let current_thumb_value = [current.0, current.1][thumb];
        let mut behavior = crate::interaction::RangeBehavior::new(min, max, current_thumb_value)
            .disabled(disabled)
            .read_only(read_only);
        if let Some(step) = step {
            behavior = behavior.with_step(step);
        }
        let next_value = match event.keystroke.key.as_str() {
            "left" | "down" => behavior.decrement(),
            "right" | "up" => behavior.increment(),
            "pageup" => behavior.page_increment(),
            "pagedown" => behavior.page_decrement(),
            "home" => behavior.home(),
            "end" => behavior.end(),
            _ => None,
        };
        if let Some(next_value) = next_value {
            key_active.set(thumb);
            let next = move_thumb(
                min,
                max,
                step,
                min_distance,
                max_distance,
                current,
                thumb,
                next_value,
            );
            if commit_pair(
                key_handle.as_ref(),
                handler.as_ref(),
                current,
                next,
                window,
                cx,
            ) && let Some(end_handler) = &end_handler
            {
                end_handler(next, window, cx);
            }
        }
    }
}

#[derive(Clone)]
struct RangeValueAt {
    sink: Rc<RefCell<Option<Bounds<Pixels>>>>,
    min: f32,
    max: f32,
    step: Option<f32>,
}

impl RangeValueAt {
    fn compute(&self, position: gpui::Point<Pixels>) -> Option<f32> {
        let bounds = (*self.sink.borrow())?;
        if bounds.size.width <= px(0.0) {
            return None;
        }
        let fraction =
            (f32::from(position.x - bounds.left()) / f32::from(bounds.size.width)).clamp(0.0, 1.0);
        Some(snap_value(self.min, self.max, self.step, fraction))
    }
}

/// Drag payload for GPUI's drag session (pointer capture, as in Slider).
struct RangeSliderDrag;

/// Invisible drag ghost rendered at the cursor during a drag.
struct RangeSliderDragGhost;

impl Render for RangeSliderDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

struct RangeSliderPaint {
    active: Rc<Cell<usize>>,
    owner: Rc<str>,
    theme: Theme,
    lo_fraction: f32,
    hi_fraction: f32,
    disabled: bool,
    bounds_sink: Rc<RefCell<Option<Bounds<Pixels>>>>,
}

impl GpuiElement for RangeSliderPaint {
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
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        if let Some(id) = id {
            window.with_element_state(id, |previous: Option<Rc<Cell<usize>>>, window| {
                if crate::pointer_capture::is_owner(window, &self.owner)
                    && let Some(previous) = previous
                {
                    self.active.set(previous.get());
                }
                ((), self.active.clone())
            });
        }
    }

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
        let thumb_d = px(16.0);
        let centre_y = bounds.top() + bounds.size.height * 0.5;
        let track_h = px(4.0);
        let track_bounds = Bounds::new(
            point(bounds.left(), centre_y - track_h * 0.5),
            size(bounds.size.width, track_h),
        );
        window.paint_quad(gpui::fill(track_bounds, track_colour).corner_radii(px(2.0)));
        let fill_left_fraction = self.lo_fraction.clamp(0.0, 1.0);
        let fill_right_fraction = self.hi_fraction.clamp(0.0, 1.0);
        if fill_right_fraction > fill_left_fraction {
            let fill_bounds = Bounds::new(
                point(
                    track_bounds.left() + track_bounds.size.width * fill_left_fraction,
                    track_bounds.top(),
                ),
                size(
                    track_bounds.size.width * (fill_right_fraction - fill_left_fraction),
                    track_h,
                ),
            );
            window.paint_quad(gpui::fill(fill_bounds, fill_colour).corner_radii(px(2.0)));
        }
        for fraction in [self.lo_fraction, self.hi_fraction] {
            let thumb_x =
                bounds.left() + track_bounds.size.width * fraction.clamp(0.0, 1.0) - thumb_d * 0.5;
            let thumb_bounds = Bounds::new(
                point(
                    thumb_x.clamp(bounds.left(), (bounds.right() - thumb_d).max(bounds.left())),
                    centre_y - thumb_d * 0.5,
                ),
                size(thumb_d, thumb_d),
            );
            let mut quad = gpui::fill(thumb_bounds, thumb_bg).corner_radii(px(8.0));
            quad.border_widths = Edges::all(px(2.0));
            quad.border_color = thumb_border;
            window.paint_quad(quad);
        }
    }
}

impl IntoElement for RangeSlider {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // paint wiring + pointer/keyboard handlers
    fn into_element(self) -> AnyElement {
        let comp_id = self.id.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let effective = self.effective_value();
        let (lo, hi) = effective;
        let span = self.max - self.min;
        let fraction_of = |value: f32| {
            if span > 0.0 {
                ((value - self.min) / span).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        // Root container node: component name/description and
        // shared states, but no value of its own (the two thumb
        // slider nodes below carry the values).
        let mut root_info = self.accessibility.clone();
        root_info.role = crate::accessibility::SemanticRole::Group;
        root_info.value_min = None;
        root_info.value_max = None;
        root_info.value_now = None;
        root_info.value_text = None;
        root_info.text_value = None;
        root_info.selection_start = None;
        root_info.selection_end = None;
        root_info.disabled = self.disabled;
        root_info.read_only = self.read_only;
        let mut low_info = thumb_accessibility_info(
            &self.accessibility,
            RangeThumb::Low,
            self.min,
            self.max,
            effective,
            self.low_accessible_label.as_ref(),
        );
        low_info.disabled = self.disabled;
        low_info.read_only = self.read_only;
        let mut high_info = thumb_accessibility_info(
            &self.accessibility,
            RangeThumb::High,
            self.min,
            self.max,
            effective,
            self.high_accessible_label.as_ref(),
        );
        high_info.disabled = self.disabled;
        high_info.read_only = self.read_only;
        let low_semantic_handler = thumb_semantic_handler(
            0,
            self.on_change.clone(),
            self.handle.clone(),
            self.min,
            self.max,
            self.step,
            self.min_distance,
            self.max_distance,
            self.disabled,
            self.read_only,
            effective,
        );
        let high_semantic_handler = thumb_semantic_handler(
            1,
            self.on_change.clone(),
            self.handle.clone(),
            self.min,
            self.max,
            self.step,
            self.min_distance,
            self.max_distance,
            self.disabled,
            self.read_only,
            effective,
        );
        // Effective per-thumb focus handles: explicit per-thumb
        // builders win; the legacy single handle backs both
        // thumbs when no per-thumb handle is given for a thumb.
        let low_focus = self
            .low_focus_handle
            .clone()
            .or_else(|| self.focus_handle.clone());
        let high_focus = self
            .high_focus_handle
            .clone()
            .or_else(|| self.focus_handle.clone());
        let high_layer_tracked = high_focus.is_some() && high_focus != low_focus;
        let theme = resolve_theme(self.theme.clone());
        let bounds_sink: Rc<RefCell<Option<Bounds<Pixels>>>> = Rc::new(RefCell::new(None));
        let hit_height = theme.tokens.control_height(crate::tokens::ControlSize::Sm);
        let active = Rc::new(Cell::new(self.active_thumb.index()));
        let capture_owner: Rc<str> = format!("range-slider:{comp_id:?}").into();
        let paint = RangeSliderPaint {
            owner: capture_owner.clone(),
            active: active.clone(),
            theme: theme.clone(),
            lo_fraction: fraction_of(lo),
            hi_fraction: fraction_of(hi),
            disabled: self.disabled,
            bounds_sink: bounds_sink.clone(),
        };
        // Inner (high-thumb) focus layer: a full-size div inside
        // the outer (low-thumb) track div so each per-thumb focus
        // handle has its own tracked focusable element (GPUI
        // tracks one handle per div). Paint/pointer behaviour is
        // unchanged: paint fills the inner layer and pointer
        // handlers stay on the outer element (events bubble).
        let mut inner = div()
            .id(ElementId::NamedChild(
                Arc::new(comp_id.clone()),
                gpui::SharedString::from("thumb-high"),
            ))
            .relative()
            .w_full()
            .h_full()
            .border_1()
            .border_color(gpui::transparent_black())
            .child(paint);
        if high_layer_tracked && let Some(handle) = high_focus.clone() {
            inner = inner.track_focus(&handle).tab_stop(true);
            let ring = theme.colors.focus_ring;
            inner = inner.focus(move |style| style.border_color(ring));
            if !self.disabled {
                inner = inner.on_key_down(range_key_handler(
                    1,
                    self.handle.clone(),
                    self.on_change.clone(),
                    self.on_change_end.clone(),
                    active.clone(),
                    low_focus.clone(),
                    high_focus.clone(),
                    self.min,
                    self.max,
                    self.step,
                    self.min_distance,
                    self.max_distance,
                    self.disabled,
                    self.read_only,
                    effective,
                ));
            }
        }
        let mut element = div()
            .id(self.id.clone())
            .relative()
            .w_full()
            .h(hit_height)
            .border_1()
            .border_color(gpui::transparent_black())
            .cursor(match self.cursor {
                Some(cursor) if !self.disabled => cursor,
                _ if self.disabled => gpui::CursorStyle::OperationNotAllowed,
                _ => gpui::CursorStyle::PointingHand,
            })
            .child(inner);
        if let Some(handle) = &low_focus {
            element = element.track_focus(handle).tab_stop(true);
            let ring = theme.colors.focus_ring;
            element = element.focus(move |style| style.border_color(ring));
            if !self.disabled {
                element = element.on_key_down(range_key_handler(
                    0,
                    self.handle.clone(),
                    self.on_change.clone(),
                    self.on_change_end.clone(),
                    active.clone(),
                    low_focus.clone(),
                    high_focus.clone(),
                    self.min,
                    self.max,
                    self.step,
                    self.min_distance,
                    self.max_distance,
                    self.disabled,
                    self.read_only,
                    effective,
                ));
            }
        }
        if !self.disabled
            && !self.read_only
            && (self.on_change.is_some() || self.handle.is_some() || self.on_change_end.is_some())
        {
            let handler = self.on_change.clone();
            let end_handler = self.on_change_end.clone();
            let slider_handle = self.handle.clone();
            let (min, max, step, min_distance, max_distance) = (
                self.min,
                self.max,
                self.step,
                self.min_distance,
                self.max_distance,
            );
            let value_at = RangeValueAt {
                sink: bounds_sink.clone(),
                min,
                max,
                step,
            };
            let value_at_up = value_at.clone();
            let drag_active = active.clone();
            let drag_current = effective;
            let range_grab: Rc<RefCell<Option<f32>>> = Rc::new(RefCell::new(None));
            let range_drag_enabled = self.range_drag;
            element =
                element
                    .on_mouse_down(MouseButton::Left, {
                        let handler = handler.clone();
                        let slider_handle = slider_handle.clone();
                        let value_at = value_at.clone();
                        let capture_owner = capture_owner.clone();
                        let drag_active = drag_active.clone();
                        let range_grab = range_grab.clone();
                        move |event: &MouseDownEvent, window, cx| {
                            if !crate::pointer_capture::acquire(
                                window,
                                capture_owner.to_string(),
                                |_window, _cx| {},
                            ) {
                                return;
                            }
                            if let Some(value) = value_at.compute(event.position) {
                                // Pressing on the selected range (away
                                // from both thumbs) grabs the range:
                                // the pair then moves together.
                                let thumb_dist = (value - drag_current.0)
                                    .abs()
                                    .min((value - drag_current.1).abs());
                                let grab_threshold = step.unwrap_or(0.0).max((max - min) * 0.02);
                                if range_drag_enabled
                                    && value > drag_current.0
                                    && value < drag_current.1
                                    && thumb_dist > grab_threshold
                                {
                                    *range_grab.borrow_mut() = Some(value - drag_current.0);
                                    return;
                                }
                                *range_grab.borrow_mut() = None;
                                // Jump the nearer thumb.
                                let thumb = usize::from(
                                    (value - drag_current.0).abs() > (value - drag_current.1).abs(),
                                );
                                drag_active.set(thumb);
                                let next = move_thumb(
                                    min,
                                    max,
                                    step,
                                    min_distance,
                                    max_distance,
                                    drag_current,
                                    thumb,
                                    value,
                                );
                                commit_pair(
                                    slider_handle.as_ref(),
                                    handler.as_ref(),
                                    drag_current,
                                    next,
                                    window,
                                    cx,
                                );
                            }
                        }
                    })
                    .on_drag(RangeSliderDrag, |_value, _offset, _window, cx| {
                        cx.new(|_cx| RangeSliderDragGhost)
                    })
                    .on_drag_move::<RangeSliderDrag>({
                        let handler = handler.clone();
                        let slider_handle = slider_handle.clone();
                        let drag_active = drag_active.clone();
                        let range_grab = range_grab.clone();
                        let owner = capture_owner.clone();
                        move |event: &DragMoveEvent<RangeSliderDrag>, window, cx| {
                            if !crate::pointer_capture::is_owner(window, &owner) {
                                return;
                            }
                            let Some(value) = value_at.compute(event.event.position) else {
                                return;
                            };
                            let next = match *range_grab.borrow() {
                                Some(grab_offset) => move_range(
                                    min,
                                    max,
                                    step,
                                    min_distance,
                                    max_distance,
                                    drag_current,
                                    grab_offset,
                                    value,
                                ),
                                None => move_thumb(
                                    min,
                                    max,
                                    step,
                                    min_distance,
                                    max_distance,
                                    drag_current,
                                    drag_active.get(),
                                    value,
                                ),
                            };
                            commit_pair(
                                slider_handle.as_ref(),
                                handler.as_ref(),
                                drag_current,
                                next,
                                window,
                                cx,
                            );
                        }
                    })
                    .on_mouse_up(MouseButton::Left, {
                        let capture_owner = capture_owner.clone();
                        let end_handler = end_handler.clone();
                        let slider_handle = slider_handle.clone();
                        let drag_active = drag_active.clone();
                        let range_grab = range_grab.clone();
                        let value_at = value_at_up.clone();
                        move |event: &gpui::MouseUpEvent, window, cx| {
                            if crate::pointer_capture::release(window, &capture_owner)
                                && let Some(end_handler) = &end_handler
                            {
                                let pair = match &slider_handle {
                                    Some(handle) => Some(handle.get()),
                                    None => value_at.compute(event.position).map(|value| {
                                        match *range_grab.borrow() {
                                            Some(grab_offset) => move_range(
                                                min,
                                                max,
                                                step,
                                                min_distance,
                                                max_distance,
                                                drag_current,
                                                grab_offset,
                                                value,
                                            ),
                                            None => move_thumb(
                                                min,
                                                max,
                                                step,
                                                min_distance,
                                                max_distance,
                                                drag_current,
                                                drag_active.get(),
                                                value,
                                            ),
                                        }
                                    }),
                                };
                                if let Some(pair) = pair {
                                    end_handler(pair, window, cx);
                                }
                                *range_grab.borrow_mut() = None;
                            }
                        }
                    })
                    .on_mouse_up_out(MouseButton::Left, {
                        let capture_owner = capture_owner.clone();
                        let end_handler = end_handler.clone();
                        let slider_handle = slider_handle.clone();
                        let drag_active = drag_active.clone();
                        let range_grab = range_grab.clone();
                        let value_at = value_at_up.clone();
                        move |event: &gpui::MouseUpEvent, window, cx| {
                            if crate::pointer_capture::release(window, &capture_owner)
                                && let Some(end_handler) = &end_handler
                            {
                                let pair = match &slider_handle {
                                    Some(handle) => Some(handle.get()),
                                    None => value_at.compute(event.position).map(|value| {
                                        match *range_grab.borrow() {
                                            Some(grab_offset) => move_range(
                                                min,
                                                max,
                                                step,
                                                min_distance,
                                                max_distance,
                                                drag_current,
                                                grab_offset,
                                                value,
                                            ),
                                            None => move_thumb(
                                                min,
                                                max,
                                                step,
                                                min_distance,
                                                max_distance,
                                                drag_current,
                                                drag_active.get(),
                                                value,
                                            ),
                                        }
                                    }),
                                };
                                if let Some(pair) = pair {
                                    end_handler(pair, window, cx);
                                }
                                *range_grab.borrow_mut() = None;
                            }
                        }
                    });
        }
        let element = self.styles.apply_all(element, &theme, self.disabled);
        let mut element = self.styles.apply_active(element, &theme, self.disabled);
        if (self.on_mouse_enter.is_some() || self.on_mouse_leave.is_some()) && !self.disabled {
            let enter_handler = self.on_mouse_enter.clone();
            let leave_handler = self.on_mouse_leave.clone();
            element = element.on_hover(move |hovered, window, cx| {
                if *hovered {
                    if let Some(handler) = &enter_handler {
                        handler(window, cx);
                    }
                } else if let Some(handler) = &leave_handler {
                    handler(window, cx);
                }
            });
        }
        let focus_watch_handle = low_focus.clone().or(high_focus.clone());
        if let Some(handle) = &focus_watch_handle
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
        // Exactly three accessibility nodes: the root Group
        // container plus one Slider node per thumb (nested
        // wrappers around the same track element, so each thumb
        // node reports the full track bounds; in the UIA
        // snapshot the high node parents under the low node via
        // longest-path-prefix — both are inside the root).
        let element = crate::motion::wrap_config_motion_effect(
            element.into_any_element(),
            Some(&comp_id),
            motion_cfg,
            effect_cfg,
            comp_theme,
        );
        let element = crate::accessibility::wrap_accessible_with_actions(
            element,
            high_info,
            high_focus.clone(),
            high_semantic_handler,
        );
        let element = crate::accessibility::wrap_accessible_with_actions(
            element,
            low_info,
            low_focus.clone(),
            low_semantic_handler,
        );
        crate::accessibility::wrap_accessible(element, root_info, None)
    }
}

impl RangeSliderConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> RangeSliderConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for RangeSliderConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for RangeSliderConfig {
    fn merged(self, other: RangeSliderConfig) -> RangeSliderConfig {
        RangeSliderConfig {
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
        }
    }
}
