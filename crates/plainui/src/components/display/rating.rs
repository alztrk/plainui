//! Rating: a star row showing/setting a fractional value in
//! `0.0..=max` (default 5 stars).
//!
//! Controlled (`Rating::new(id, value)`) or uncontrolled via a shared
//! [`RatingHandle`] (mirrors `SliderHandle`/`RadioGroupHandle`).
//! Precision is whole-star or half-star ([`RatingPrecision`]); half
//! values render as a clipped filled star and are reachable by
//! keyboard/semantic actions, programmatically, and by pointer:
//! mirroring `Slider`'s bounds-sink pattern, an invisible paint
//! element records the stars-row bounds on every paint, and pointer
//! press/drag map the x position onto uniform per-star slots
//! (`row width / max`, so the inter-star gaps are apportioned
//! evenly — a few px of drift at the last star). The left half of a
//! star selects `index + 0.5` and the right half `index + 1` when
//! precision allows half steps; whole precision always selects the
//! whole star. Drags ride GPUI's drag session (with the shared
//! pointer-capture engine tracking ownership), so the value keeps
//! tracking when the cursor leaves the row. A press before the
//! first paint has no recorded bounds and is ignored (same as
//! `Slider`). Keyboard (when a focus handle is set) and the
//! Semantic Action Engine funnel through the shared
//! `RangeBehavior`, exactly like `Slider`.
//!
//! Automation writes accept `SetValue(f64)` (UIA RangeValue) and
//! `SetText(String)` (UIA Value pattern, also exposed via the
//! `value_text`; parsed as one finite number). Values clamp to
//! `0.0..=max` and snap to the configured precision through the
//! same `commit(..)` path as pointer/keyboard; non-finite or
//! unparseable payloads are `InvalidValue`, and disabled/
//! read-only ratings reject writes (`Disabled`/`ReadOnly`).

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, Bounds, Context, DragMoveEvent, Element as GpuiElement, ElementId,
    FocusHandle, GlobalElementId, InspectorElementId, InteractiveElement, IntoElement,
    KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, ParentElement, Pixels, Render,
    StatefulInteractiveElement, Styled, Window, div, px, relative,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::Arc;

/// Rating change handler receiving the new value.
pub type RatingHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Rating::uncontrolled`].
#[derive(Clone, Debug)]
pub struct RatingHandle(pub Rc<Cell<f32>>);

impl RatingHandle {
    /// New handle with initial value.
    #[must_use]
    pub fn new(value: f32) -> RatingHandle {
        RatingHandle(Rc::new(Cell::new(value)))
    }

    /// Current value (unclamped; ratings clamp to `0.0..=max`).
    #[must_use]
    pub fn get(&self) -> f32 {
        self.0.get()
    }

    /// Set value.
    pub fn set(&self, value: f32) {
        self.0.set(value);
    }
}

/// Value granularity of a [`Rating`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum RatingPrecision {
    /// Whole stars only (step `1.0`).
    #[default]
    Whole,
    /// Half-star steps (step `0.5`); half stars render clipped.
    Half,
}

impl RatingPrecision {
    /// Step size in stars.
    #[must_use]
    pub const fn step(self) -> f32 {
        match self {
            RatingPrecision::Whole => 1.0,
            RatingPrecision::Half => 0.5,
        }
    }
}

/// Reusable rating configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RatingConfig {
    /// Star count (default 5 when unset on the component).
    pub max: Option<usize>,
    /// Whole vs half-star precision.
    pub precision: Option<RatingPrecision>,
    /// Disabled state (blocks clicks, keyboard and semantic writes).
    pub disabled: Option<bool>,
    /// Read-only state (focusable/displayed, writes blocked).
    pub read_only: Option<bool>,
    /// Show the numeric value beside the stars.
    pub show_value: Option<bool>,
    /// Star glyph size in logical px.
    pub star_size: Option<f32>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl RatingConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> RatingConfig {
        RatingConfig {
            max: None,
            precision: None,
            disabled: None,
            read_only: None,
            show_value: None,
            star_size: None,
            styles: StyleProps::new(),
            accessibility: AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Star count.
    #[must_use]
    pub const fn max(mut self, value: usize) -> RatingConfig {
        self.max = Some(value);
        self
    }

    /// Precision (whole/half stars).
    #[must_use]
    pub const fn precision(mut self, value: RatingPrecision) -> RatingConfig {
        self.precision = Some(value);
        self
    }

    /// Allow half-star steps.
    #[must_use]
    pub const fn allow_half(mut self, value: bool) -> RatingConfig {
        self.precision = Some(if value {
            RatingPrecision::Half
        } else {
            RatingPrecision::Whole
        });
        self
    }

    /// Disabled state.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> RatingConfig {
        self.disabled = Some(value);
        self
    }

    /// Read-only state.
    #[must_use]
    pub const fn read_only(mut self, value: bool) -> RatingConfig {
        self.read_only = Some(value);
        self
    }

    /// Show numeric value.
    #[must_use]
    pub const fn show_value(mut self, value: bool) -> RatingConfig {
        self.show_value = Some(value);
        self
    }

    /// Star size (logical px).
    #[must_use]
    pub const fn star_size(mut self, value: f32) -> RatingConfig {
        self.star_size = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> RatingConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> RatingConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> RatingConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under explicit styles).
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> RatingConfig {
        self.custom_variant = Some(style);
        self
    }
}

/// Star rating (`0.0..=max`, default max 5).
pub struct Rating {
    id: ElementId,
    theme: Option<Theme>,
    max: usize,
    value: f32,
    precision: RatingPrecision,
    disabled: bool,
    read_only: bool,
    show_value: bool,
    star_size: f32,
    focus_handle: Option<FocusHandle>,
    on_change: Option<RatingHandler>,
    handle: Option<RatingHandle>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for Rating {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Rating")
            .field("max", &self.max)
            .field("value", &self.value)
            .field("precision", &self.precision)
            .field("disabled", &self.disabled)
            .field("read_only", &self.read_only)
            .finish_non_exhaustive()
    }
}

// Normalize a semantic write payload to the numeric action the
// shared `RangeBehavior` consumes: `SetText` (UIA Value pattern)
// is parsed as one finite number, non-finite `SetValue` payloads
// are rejected. Finite out-of-range values pass through and are
// clamped/snapped by the behaviour and `commit`.

/// Snap `value` to `0.0..=max` at `precision` steps.
fn snapped(value: f32, max: usize, precision: RatingPrecision) -> f32 {
    let top = max.max(1) as f32;
    let step = precision.step();
    (((value.clamp(0.0, top)) / step).round() * step).clamp(0.0, top)
}

/// Apply a requested value: snap, update the uncontrolled handle,
/// then notify (the shared contract of every input path).
fn commit(
    next: f32,
    max: usize,
    precision: RatingPrecision,
    handle: Option<&RatingHandle>,
    handler: Option<&RatingHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    let value = snapped(next, max, precision);
    if let Some(handle) = handle {
        handle.set(value);
    }
    if let Some(handler) = handler {
        handler(value, window, cx);
    }
}

/// Value at pointer x within the recorded stars-row `bounds`:
/// the row is split into `max` uniform slots (`width / max`, gaps
/// apportioned evenly). The left half of a slot selects the half
/// star (`index + 0.5`) when precision allows, otherwise the whole
/// star (`index + 1`); positions outside the row clamp to its ends
/// (so a drag past the right edge saturates at `max`).
fn rating_value_at(
    bounds: Bounds<Pixels>,
    position_x: Pixels,
    max: usize,
    precision: RatingPrecision,
) -> Option<f32> {
    let width = f32::from(bounds.size.width);
    if width <= 0.0 || max == 0 {
        return None;
    }
    let max_f = max as f32;
    let offset = (f32::from(position_x - bounds.left())).clamp(0.0, width);
    let raw = offset / (width / max_f);
    let index = raw.floor();
    let candidate = if precision == RatingPrecision::Half && raw - index < 0.5 {
        index + 0.5
    } else {
        index + 1.0
    };
    Some(snapped(candidate, max, precision))
}

/// Drag payload for GPUI's drag session (enables pointer capture:
/// drag-move events keep flowing to the stars row even when the
/// cursor leaves it, mirroring `Slider`).
struct RatingDrag;

/// Invisible drag ghost rendered at the cursor during a drag.
struct RatingDragGhost;

impl Render for RatingDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Invisible paint element recording the stars-row bounds into the
/// sink on every paint (the `SliderPaint` bounds-sink pattern);
/// it draws nothing and takes no layout space beyond its absolute
/// full-size overlay host.
struct RatingBoundsPaint {
    bounds_sink: Rc<RefCell<Option<Bounds<Pixels>>>>,
}

impl GpuiElement for RatingBoundsPaint {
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
        let mut style = gpui::Style::default();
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

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) {
        *self.bounds_sink.borrow_mut() = Some(bounds);
    }
}

impl Rating {
    /// Controlled rating at `value` (clamped/snapped to `0.0..=5.0`
    /// by default; use `.max(..)`/`.precision(..)` to change).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, value: f32) -> Rating {
        let rating = Rating {
            id: id.into(),
            theme: None,
            max: 5,
            value: snapped(value, 5, RatingPrecision::Whole),
            precision: RatingPrecision::Whole,
            disabled: false,
            read_only: false,
            show_value: false,
            star_size: 20.0,
            focus_handle: None,
            on_change: None,
            handle: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Slider),
        };
        rating.config((*crate::config::current().rating).clone())
    }

    /// Uncontrolled rating backed by a shared [`RatingHandle`]:
    /// clicks/keyboard/semantic writes update the handle (and still
    /// fire `on_change` when set).
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: RatingHandle) -> Rating {
        let value = handle.get();
        Rating {
            handle: Some(handle),
            ..Rating::new(id, value)
        }
    }

    /// Effective value (handle value or controlled value,
    /// clamped/snapped).
    fn effective_value(&self) -> f32 {
        let raw = self.handle.as_ref().map_or(self.value, RatingHandle::get);
        snapped(raw, self.max, self.precision)
    }

    fn behavior(&self) -> crate::interaction::RangeBehavior {
        let mut behavior = crate::interaction::RangeBehavior::new(
            0.0,
            self.max.max(1) as f32,
            self.effective_value(),
        )
        .with_step(self.precision.step());
        if self.handle.is_none() {
            behavior = crate::interaction::RangeBehavior::controlled(
                0.0,
                self.max.max(1) as f32,
                self.effective_value(),
            )
            .with_step(self.precision.step());
        }
        behavior.disabled(self.disabled).read_only(self.read_only)
    }

    /// Star count (minimum 1).
    #[must_use]
    pub fn max(mut self, max: usize) -> Rating {
        self.max = max.max(1);
        self
    }

    /// Precision (whole/half stars).
    #[must_use]
    pub fn precision(mut self, precision: RatingPrecision) -> Rating {
        self.precision = precision;
        self
    }

    /// Allow half-star steps (`true`) or whole stars only (`false`).
    #[must_use]
    pub fn allow_half(mut self, value: bool) -> Rating {
        self.precision = if value {
            RatingPrecision::Half
        } else {
            RatingPrecision::Whole
        };
        self
    }

    /// Disabled state (no pointer/keyboard/semantic writes).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Rating {
        self.disabled = disabled;
        self
    }

    /// Read-only state (displayed and focusable, writes blocked).
    #[must_use]
    pub fn read_only(mut self, read_only: bool) -> Rating {
        self.read_only = read_only;
        self
    }

    /// Show the numeric value beside the stars.
    #[must_use]
    pub fn show_value(mut self, show_value: bool) -> Rating {
        self.show_value = show_value;
        self
    }

    /// Star glyph size in logical px.
    #[must_use]
    pub fn star_size(mut self, size: f32) -> Rating {
        self.star_size = size.max(1.0);
        self
    }

    /// Focus handle: enables tab focus and keyboard arrows
    /// (Left/Right/Down/Up step, Home/End jump to bounds).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Rating {
        self.focus_handle = Some(handle);
        self
    }

    /// Change handler (star clicks, keyboard and semantic writes).
    #[must_use]
    pub fn on_change(mut self, handler: impl Fn(f32, &mut Window, &mut App) + 'static) -> Rating {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> Rating {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Rating {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Rating {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Rating {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Rating {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Rating {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Rating {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Rating {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Rating {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Apply a reusable [`RatingConfig`]: only set fields are
    /// applied; later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: RatingConfig) -> Rating {
        if let Some(v) = config.max {
            self.max = v.max(1);
        }
        if let Some(v) = config.precision {
            self.precision = v;
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.read_only {
            self.read_only = v;
        }
        if let Some(v) = config.show_value {
            self.show_value = v;
        }
        if let Some(v) = config.star_size {
            self.star_size = v.max(1.0);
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
    pub fn theme(mut self, theme: Theme) -> Rating {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> Rating {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of any visible stars).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Rating {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Rating {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Rating {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

impl IntoElement for Rating {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // star/row assembly + pointer/keyboard wiring in one pass
    fn into_element(self) -> AnyElement {
        let comp_id = self.id.clone();
        let effective = self.effective_value();
        let max = self.max.max(1);
        let precision = self.precision;
        let interactive = !self.disabled && !self.read_only;

        let mut a11y_info = self.accessibility.clone();
        a11y_info.value_min = Some(0.0);
        a11y_info.value_max = Some(f64::from(u32::try_from(max).unwrap_or(u32::MAX)));
        a11y_info.value_now = Some(f64::from(effective));
        a11y_info.value_text = Some(format!("{effective} of {max} stars").into());
        a11y_info.disabled = self.disabled;
        a11y_info.read_only = self.read_only;
        let a11y_focus = self.focus_handle.clone();

        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let filled_color = if self.disabled {
            theme.colors.get(SemanticColor::DisabledForeground)
        } else {
            theme.colors.get(SemanticColor::Warning)
        };
        let empty_color = theme.colors.get(SemanticColor::MutedForeground);

        // Bounds sink filled by the invisible paint overlay below
        // (SliderPaint pattern); the stars sub-row is kept separate
        // from the optional value text so recorded bounds (and the
        // drag event's bounds) cover the stars only.
        let bounds_sink: Rc<RefCell<Option<Bounds<Pixels>>>> = Rc::new(RefCell::new(None));
        let mut stars = div()
            .id((comp_id.clone(), "stars"))
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(1.0));
        for index in 0..max {
            let fraction = (effective - index as f32).clamp(0.0, 1.0);
            let star = if fraction >= 0.99 {
                div()
                    .text_size(px(self.star_size))
                    .text_color(filled_color)
                    .child("★")
                    .into_any_element()
            } else if fraction <= 0.01 {
                div()
                    .text_size(px(self.star_size))
                    .text_color(empty_color)
                    .child("☆")
                    .into_any_element()
            } else {
                // Half star: empty glyph under a clipped filled glyph.
                div()
                    .relative()
                    .text_size(px(self.star_size))
                    .child(div().text_color(empty_color).child("☆"))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .top_0()
                            .w(relative(fraction))
                            .overflow_hidden()
                            .text_color(filled_color)
                            .child("★"),
                    )
                    .into_any_element()
            };
            let star_el = div()
                .id(gpui::ElementId::NamedChild(
                    Arc::new(comp_id.clone()),
                    index.to_string().into(),
                ))
                .flex()
                .items_center()
                .justify_center();
            stars = stars.child(star_el.child(star));
        }
        // Invisible full-size overlay recording the stars-row
        // bounds; absolute positioning keeps it out of the flex
        // layout the star glyphs size themselves by.
        stars = stars.child(div().absolute().left_0().top_0().w_full().h_full().child(
            RatingBoundsPaint {
                bounds_sink: bounds_sink.clone(),
            },
        ));
        // Pointer press/drag on the stars row (Slider-style):
        // press commits immediately from the recorded bounds,
        // drag-move commits from the drag event's bounds. Gated
        // exactly like the previous per-star clicks: interactive
        // (not disabled/read-only) and a handler or a shared
        // uncontrolled handle to write to.
        if interactive && (self.on_change.is_some() || self.handle.is_some()) {
            let pointer_handler = self.on_change.clone();
            let pointer_handle = self.handle.clone();
            let capture_owner = format!("rating:{comp_id:?}");
            let down_sink = bounds_sink.clone();
            stars = stars
                .on_mouse_down(MouseButton::Left, {
                    let pointer_handler = pointer_handler.clone();
                    let pointer_handle = pointer_handle.clone();
                    let capture_owner = capture_owner.clone();
                    move |event: &MouseDownEvent, window, cx| {
                        crate::pointer_capture::acquire(
                            window,
                            capture_owner.clone(),
                            |_window, _cx| {},
                        );
                        let bounds = *down_sink.borrow();
                        if let Some(bounds) = bounds
                            && let Some(value) =
                                rating_value_at(bounds, event.position.x, max, precision)
                        {
                            commit(
                                value,
                                max,
                                precision,
                                pointer_handle.as_ref(),
                                pointer_handler.as_ref(),
                                window,
                                cx,
                            );
                        }
                    }
                })
                .on_drag(RatingDrag, |_value, _offset, _window, cx| {
                    cx.new(|_cx| RatingDragGhost)
                })
                .on_drag_move::<RatingDrag>({
                    let pointer_handler = pointer_handler.clone();
                    let pointer_handle = pointer_handle.clone();
                    move |event: &DragMoveEvent<RatingDrag>, window, cx| {
                        if let Some(value) =
                            rating_value_at(event.bounds, event.event.position.x, max, precision)
                        {
                            commit(
                                value,
                                max,
                                precision,
                                pointer_handle.as_ref(),
                                pointer_handler.as_ref(),
                                window,
                                cx,
                            );
                        }
                    }
                })
                .on_mouse_up(MouseButton::Left, {
                    let capture_owner = capture_owner.clone();
                    move |_event: &gpui::MouseUpEvent, window, _cx| {
                        crate::pointer_capture::release(window, &capture_owner);
                    }
                });
        }
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(1.0))
            .child(stars);
        if self.show_value {
            row = row.child(
                div()
                    .pl(tokens.spacing(1.5))
                    .text_color(theme.colors.get(SemanticColor::MutedForeground))
                    .child(format!("{effective}")),
            );
        }

        let mut root = div()
            .id((comp_id.clone(), "root"))
            .flex()
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded_token(tokens, crate::tokens::Radius::Sm)
            .cursor(if self.disabled {
                gpui::CursorStyle::OperationNotAllowed
            } else {
                gpui::CursorStyle::PointingHand
            })
            .child(row);

        if let Some(handle) = &self.focus_handle {
            root = root.track_focus(handle).tab_stop(true);
            let ring = theme.colors.focus_ring;
            root = root.focus(move |style| style.border_color(ring));
            if interactive && (self.on_change.is_some() || self.handle.is_some()) {
                let behavior = self.behavior();
                let handler = self.on_change.clone();
                let shared = self.handle.clone();
                root = root.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let mut behavior = behavior;
                    let next = match event.keystroke.key.as_str() {
                        "left" | "down" => behavior.decrement(),
                        "right" | "up" => behavior.increment(),
                        "home" => behavior.home(),
                        "end" => behavior.end(),
                        _ => None,
                    };
                    if let Some(next) = next {
                        commit(
                            next,
                            max,
                            precision,
                            shared.as_ref(),
                            handler.as_ref(),
                            window,
                            cx,
                        );
                    }
                });
            }
        }

        let root = self
            .styles
            .apply_all(root, &resolve_theme(self.theme.clone()), self.disabled);
        let root =
            self.styles
                .apply_active(root, &resolve_theme(self.theme.clone()), self.disabled);

        // Semantic actions (accessibility/programmatic) share the
        // same RangeBehavior contract as Slider.
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = self.on_change.clone();
            let shared = self.handle.clone();
            let behavior = self.behavior();
            Rc::new(move |action, _bounds, window, cx| {
                if handler.is_none() && shared.is_none() {
                    return Err(crate::semantic_actions::ActionError::Unsupported);
                }
                let action = crate::components::forms::slider::as_numeric_action(action)?;
                let mut behavior = behavior;
                let next = behavior.handle_action(action)?;
                commit(
                    next,
                    max,
                    precision,
                    shared.as_ref(),
                    handler.as_ref(),
                    window,
                    cx,
                );
                Ok(())
            })
        };

        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                root.into_any_element(),
                Some(&comp_id),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for RatingConfig {
    fn accessibility_field(&mut self) -> &mut AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for RatingConfig {
    fn merged(self, other: RatingConfig) -> RatingConfig {
        RatingConfig {
            max: other.max.or(self.max),
            precision: other.precision.or(self.precision),
            disabled: other.disabled.or(self.disabled),
            read_only: other.read_only.or(self.read_only),
            show_value: other.show_value.or(self.show_value),
            star_size: other.star_size.or(self.star_size),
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
