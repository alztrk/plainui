//! Carousel: one page at a time, with prev/next buttons, dot
//! indicators and keyboard arrows.
//!
//! Controlled (`Carousel::new(id, page)`) or uncontrolled via a
//! shared [`CarouselHandle`]. Pages are slotted with `.page(..)`
//! (append) or `.pages(..)` (replace); only the current page is
//! rendered. The visible page can carry a slide/fade transition
//! ([`.slide_animation(..)`], default fade) by keying the shared
//! motion wrapper (`AnimatedView`, mount trigger) on the page
//! index, so changing page remounts the animation — no timers.
//!
//! Autoplay (opt-in, [`.autoplay(..)`]) is driven by a tiny
//! zero-visual-impact driver element whose `prepaint` evaluates a
//! stored deadline and, while a countdown is live, re-requests a
//! frame through the shared coalesced scheduler
//! (`crate::motion::request_frame_coalesced`, the same mechanism
//! `AnimatedView` uses while an animation runs — never
//! `Window::refresh()`, which is a no-op mid-draw in GPUI).
//! When the deadline passes, advancement itself (handle write +
//! `on_change`) is deferred to a one-shot `Window::on_next_frame`
//! callback so no user handler runs inside the draw phase. The
//! chain exists only while autoplay is enabled, has a non-zero
//! interval, has more than one page, and is not paused (hover
//! when `pause_on_hover`, focus, or an active swipe drag); it
//! stops at a hard end when `loop_wrap` is off, and resumes with
//! a fresh interval when the pausing condition clears. There is
//! no idle timer, polling thread, or background loop.
//!
//! Swipe: a GPUI drag session on the page area (with the shared
//! pointer-capture engine owning the drag, like the slider) —
//! during the drag the page is offset horizontally by the pointer
//! delta (clamped to the page width, container clips overflow);
//! releasing beyond ~15% of the page width steps one page in the
//! drag direction (honouring `loop_wrap`), anything less snaps
//! back. Disable with `.swipe_enabled(false)`; note an enabled
//! swipe registers capture on page-area mouse-down, so pages
//! hosting their own drags should opt out.
//!
//! Autoplay + controlled contract: autoplay advancement goes
//! through the same `go_to` path as arrows/dots/keys — the
//! uncontrolled handle is updated and `on_change` fires. A
//! controlled parent must apply the reported page; if it does
//! not, the next interval simply reports the same step again
//! (the carousel never mutates controlled state behind the
//! parent's back).

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, Bounds, Context, Display, DragMoveEvent, Element, ElementId,
    FocusHandle, GlobalElementId, InspectorElementId, InteractiveElement, IntoElement,
    KeyDownEvent, LayoutId, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Position,
    StatefulInteractiveElement, Style as GpuiStyle, Styled, Task, Window, WindowId, div, px,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

/// Carousel page-change handler receiving the new page index.
pub type CarouselHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Internal prev/next/dot navigation handler (no index argument;
/// the target page is captured by the closure).
pub(crate) type CarouselNavHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`Carousel::uncontrolled`]
/// (mirrors `SliderHandle`).
#[derive(Clone, Debug)]
pub struct CarouselHandle(pub Rc<Cell<usize>>);

impl CarouselHandle {
    /// New handle at `page`.
    #[must_use]
    pub fn new(page: usize) -> CarouselHandle {
        CarouselHandle(Rc::new(Cell::new(page)))
    }

    /// Current page (unclamped; carousels clamp to their pages).
    #[must_use]
    pub fn get(&self) -> usize {
        self.0.get()
    }

    /// Set page.
    pub fn set(&self, page: usize) {
        self.0.set(page);
    }
}

/// Reusable carousel configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CarouselConfig {
    /// Wrap around at the ends (prev at first page goes to last).
    pub loop_wrap: Option<bool>,
    /// Show prev/next buttons.
    pub show_arrows: Option<bool>,
    /// Show dot indicators.
    pub show_indicators: Option<bool>,
    /// Disabled state (controls inert; page still displayed).
    pub disabled: Option<bool>,
    /// Page transition animation (keyed by page index).
    pub slide_animation: Option<crate::motion::AnimationConfig>,
    /// Autoplay interval (`None` = off; zero = off).
    pub autoplay: Option<Duration>,
    /// Autoplay master switch.
    pub autoplay_enabled: Option<bool>,
    /// Pause autoplay while hovered (default `true`).
    pub pause_on_hover: Option<bool>,
    /// Pointer swipe/drag page changes (default `true`).
    pub swipe_enabled: Option<bool>,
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

impl CarouselConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> CarouselConfig {
        CarouselConfig {
            loop_wrap: None,
            show_arrows: None,
            show_indicators: None,
            disabled: None,
            slide_animation: None,
            autoplay: None,
            autoplay_enabled: None,
            pause_on_hover: None,
            swipe_enabled: None,
            styles: StyleProps::new(),
            accessibility: AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Wrap around at the ends.
    #[must_use]
    pub const fn loop_wrap(mut self, value: bool) -> CarouselConfig {
        self.loop_wrap = Some(value);
        self
    }

    /// Show prev/next buttons.
    #[must_use]
    pub const fn show_arrows(mut self, value: bool) -> CarouselConfig {
        self.show_arrows = Some(value);
        self
    }

    /// Show dot indicators.
    #[must_use]
    pub const fn show_indicators(mut self, value: bool) -> CarouselConfig {
        self.show_indicators = Some(value);
        self
    }

    /// Disabled state.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> CarouselConfig {
        self.disabled = Some(value);
        self
    }

    /// Page transition animation.
    #[must_use]
    pub const fn slide_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> CarouselConfig {
        self.slide_animation = Some(config);
        self
    }

    /// Autoplay interval (enables autoplay; zero disables).
    #[must_use]
    pub const fn autoplay(mut self, interval: Duration) -> CarouselConfig {
        self.autoplay = Some(interval);
        self.autoplay_enabled = Some(true);
        self
    }

    /// Autoplay master switch.
    #[must_use]
    pub const fn autoplay_enabled(mut self, value: bool) -> CarouselConfig {
        self.autoplay_enabled = Some(value);
        self
    }

    /// Pause autoplay while hovered.
    #[must_use]
    pub const fn pause_on_hover(mut self, value: bool) -> CarouselConfig {
        self.pause_on_hover = Some(value);
        self
    }

    /// Pointer swipe/drag page changes.
    #[must_use]
    pub const fn swipe_enabled(mut self, value: bool) -> CarouselConfig {
        self.swipe_enabled = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> CarouselConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> CarouselConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> CarouselConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under explicit styles).
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> CarouselConfig {
        self.custom_variant = Some(style);
        self
    }
}

/// Paged carousel (one page visible at a time).
#[allow(clippy::struct_excessive_bools)] // loop/arrows/indicators/disabled/autoplay flags are independent UI states
pub struct Carousel {
    id: ElementId,
    theme: Option<Theme>,
    page: usize,
    handle: Option<CarouselHandle>,
    on_change: Option<CarouselHandler>,
    pages: Vec<AnyElement>,
    loop_wrap: bool,
    show_arrows: bool,
    show_indicators: bool,
    disabled: bool,
    slide_animation: Option<crate::motion::AnimationConfig>,
    autoplay: Option<Duration>,
    autoplay_enabled: bool,
    pause_on_hover: bool,
    swipe_enabled: bool,
    focus_handle: Option<FocusHandle>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for Carousel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Carousel")
            .field("page", &self.page)
            .field("pages", &self.pages.len())
            .field("loop_wrap", &self.loop_wrap)
            .field("disabled", &self.disabled)
            .finish_non_exhaustive()
    }
}

/// Next/previous index honouring `loop_wrap` (`None` at a hard end).
fn step_index(current: usize, len: usize, forward: bool, loop_wrap: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    if forward {
        if current + 1 < len {
            Some(current + 1)
        } else if loop_wrap {
            Some(0)
        } else {
            None
        }
    } else if current > 0 {
        Some(current - 1)
    } else if loop_wrap {
        Some(len - 1)
    } else {
        None
    }
}

/// Apply a chosen page: update the uncontrolled handle, then notify.
fn go_to(
    target: usize,
    handle: Option<&CarouselHandle>,
    handler: Option<&CarouselHandler>,
    window: &mut Window,
    cx: &mut App,
) {
    if let Some(handle) = handle {
        handle.set(target);
    }
    if let Some(handler) = handler {
        handler(target, window, cx);
    }
}

/// Fraction of the page width a swipe must travel to step.
const SWIPE_THRESHOLD: f32 = 0.15;

/// Finish a swipe at release position `up_x` (window coords):
/// step one page past the threshold, otherwise snap back. Always
/// clears the drag state and the live offset, and re-kicks the
/// frame chain so a drag-paused autoplay resumes next frame.
#[allow(clippy::too_many_arguments)]
fn finish_swipe(
    runtime: &Rc<RefCell<CarouselRuntime>>,
    handle: Option<&CarouselHandle>,
    handler: Option<&CarouselHandler>,
    interval: Option<Duration>,
    len: usize,
    loop_wrap: bool,
    disabled: bool,
    owner: &str,
    up_x: f32,
    window: &mut Window,
    cx: &mut App,
) {
    let (target, was_dragging) = {
        let mut runtime = runtime.borrow_mut();
        let was_dragging = runtime.dragging;
        let delta = up_x - runtime.drag_start_x;
        let width = runtime.drag_width;
        runtime.dragging = false;
        runtime.drag_delta_x = 0.0;
        let target = if !was_dragging || disabled || len <= 1 || width <= 0.0 {
            None
        } else if delta < -SWIPE_THRESHOLD * width {
            step_index(runtime.page_hint, len, true, loop_wrap)
        } else if delta > SWIPE_THRESHOLD * width {
            step_index(runtime.page_hint, len, false, loop_wrap)
        } else {
            None
        };
        (target, was_dragging)
    };
    if was_dragging {
        crate::pointer_capture::release(window, owner);
    }
    if let Some(target) = target {
        go_to(target, handle, handler, window, cx);
        reset_autoplay_deadline(runtime, interval);
    }
    if was_dragging {
        crate::motion::request_frame_coalesced(window);
        window.refresh();
    }
}

/// Per-carousel runtime shared across renders (deadline, hover and
/// drag state). A component rebuilt per frame cannot keep this in
/// the builder, so it lives in a thread-local LRU registry keyed by
/// `(WindowId, component id)` so multi-window instances do not collide
/// and eviction drops only the least-recently-used entry past the cap.
#[derive(Default)]
struct CarouselRuntime {
    /// Next autoplay deadline (`None` = not counting).
    deadline: Option<Instant>,
    /// Pointer over the component (set by `on_hover`).
    hovered: bool,
    /// A swipe drag is in flight.
    dragging: bool,
    drag_start_x: f32,
    /// Live horizontal page offset while dragging (logical px).
    drag_delta_x: f32,
    /// Last measured page-area width (drag threshold/offset clamp).
    drag_width: f32,
    /// Effective page as of the latest render (controlled source).
    page_hint: usize,
    /// An advance `on_next_frame` callback is already registered.
    tick_pending: bool,
    /// Deadline currently armed on `wakeup_task`.
    wakeup_deadline: Option<Instant>,
    /// One-shot background timer that refreshes the window at `wakeup_deadline`.
    wakeup_task: Option<Task<()>>,
    /// Set to `true` when `wakeup_task` fires so early OS wakeups re-arm cleanly.
    wakeup_fired: Arc<AtomicBool>,
}

const MAX_CAROUSEL_RUNTIMES: usize = 256;

struct CarouselRuntimeEntry {
    runtime: Rc<RefCell<CarouselRuntime>>,
    last_used: u64,
}

thread_local! {
    static CAROUSEL_LRU_TICK: Cell<u64> = const { Cell::new(0) };
    static CAROUSEL_RUNTIMES: RefCell<HashMap<(WindowId, String), CarouselRuntimeEntry>> =
        RefCell::new(HashMap::new());
}

fn next_carousel_tick() -> u64 {
    CAROUSEL_LRU_TICK.with(|tick| {
        let next = tick.get().wrapping_add(1);
        tick.set(next);
        next
    })
}

fn carousel_runtime(window_id: WindowId, comp_id: &ElementId) -> Rc<RefCell<CarouselRuntime>> {
    let key = (window_id, comp_id.to_string());
    let tick = next_carousel_tick();
    CAROUSEL_RUNTIMES.with(|map| {
        let mut map = map.borrow_mut();
        if let Some(entry) = map.get_mut(&key) {
            entry.last_used = tick;
            return entry.runtime.clone();
        }
        if map.len() >= MAX_CAROUSEL_RUNTIMES
            && let Some(oldest_key) = map
                .iter()
                .min_by_key(|(_, entry)| entry.last_used)
                .map(|(k, _)| k.clone())
        {
            map.remove(&oldest_key);
        }
        let runtime = Rc::new(RefCell::new(CarouselRuntime::default()));
        map.insert(
            key,
            CarouselRuntimeEntry {
                runtime: runtime.clone(),
                last_used: tick,
            },
        );
        runtime
    })
}

/// Drop cached carousel runtimes belonging to a closed window.
pub(crate) fn clear_window(window_id: WindowId) {
    CAROUSEL_RUNTIMES.with(|map| {
        map.borrow_mut().retain(|(wid, _), _| *wid != window_id);
    });
}

/// Restart the autoplay countdown at a fresh interval (manual
/// navigation counts as activity). No-op when not counting.
fn reset_autoplay_deadline(runtime: &Rc<RefCell<CarouselRuntime>>, interval: Option<Duration>) {
    if let Some(interval) = interval.filter(|d| !d.is_zero()) {
        runtime.borrow_mut().deadline = Some(Instant::now() + interval);
    }
}

/// GPUI drag payload for the page area (enables the drag session;
/// move events keep flowing to the page while dragging).
struct CarouselPageDrag;

/// Invisible drag ghost rendered at the cursor during a swipe.
struct CarouselPageDragGhost;

impl gpui::Render for CarouselPageDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Static per-render configuration for [`CarouselAutoplayDriver`].
#[allow(clippy::struct_excessive_bools)] // enabled/pause-on-hover/loop/disabled are independent driver states
struct CarouselDriverConfig {
    runtime: Rc<RefCell<CarouselRuntime>>,
    interval: Option<Duration>,
    enabled: bool,
    pause_on_hover: bool,
    loop_wrap: bool,
    disabled: bool,
    len: usize,
    current: usize,
    focus_handle: Option<FocusHandle>,
    handle: Option<CarouselHandle>,
    on_change: Option<CarouselHandler>,
}

impl CarouselDriverConfig {
    fn active_interval(&self) -> Option<Duration> {
        if self.enabled && !self.disabled && self.len > 1 {
            self.interval.filter(|d| !d.is_zero())
        } else {
            None
        }
    }

    fn is_paused(&self, runtime: &CarouselRuntime, window: &Window) -> bool {
        runtime.dragging
            || (self.pause_on_hover && runtime.hovered)
            || self
                .focus_handle
                .as_ref()
                .is_some_and(|handle| handle.is_focused(window))
    }
}

/// Zero-size scheduling element for autoplay: delegates layout to
/// the page area and, in `prepaint`, evaluates the deadline —
/// requesting the next frame (coalesced) only while a countdown
/// is live, exactly like `AnimatedView` while an animation runs.
struct CarouselAutoplayDriver {
    child: AnyElement,
    config: CarouselDriverConfig,
}

impl CarouselAutoplayDriver {
    /// Register the one-shot advance callback for the next frame
    /// boundary. Deferred out of the draw phase: the handle write
    /// and the user `on_change` handler run between frames, never
    /// inside `prepaint`.
    fn register_tick(&self, window: &mut Window) {
        let runtime = self.config.runtime.clone();
        let interval = self.config.interval.unwrap_or_default();
        let enabled = self.config.enabled;
        let pause_on_hover = self.config.pause_on_hover;
        let loop_wrap = self.config.loop_wrap;
        let len = self.config.len;
        let disabled = self.config.disabled;
        let focus_handle = self.config.focus_handle.clone();
        let handle = self.config.handle.clone();
        let on_change = self.config.on_change.clone();
        window.on_next_frame(move |window: &mut Window, cx: &mut App| {
            let focused = focus_handle
                .as_ref()
                .is_some_and(|focus| focus.is_focused(window));
            let target = {
                let mut runtime = runtime.borrow_mut();
                runtime.tick_pending = false;
                let paused = runtime.dragging || (pause_on_hover && runtime.hovered) || focused;
                if paused || !enabled || disabled || len <= 1 || interval.is_zero() {
                    runtime.deadline = None;
                    None
                } else {
                    let current = handle
                        .as_ref()
                        .map_or(runtime.page_hint, CarouselHandle::get)
                        .min(len - 1);
                    runtime.page_hint = current;
                    let target = step_index(current, len, true, loop_wrap);
                    // Fresh interval from this tick, set before
                    // go_to so a re-entrant render sees it.
                    runtime.deadline = target.map(|_| Instant::now() + interval);
                    target
                }
            };
            if let Some(target) = target {
                go_to(target, handle.as_ref(), on_change.as_ref(), window, cx);
            }
            crate::motion::request_frame_coalesced(window);
        });
    }
}

impl Element for CarouselAutoplayDriver {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let child_layout = self.child.request_layout(window, cx);
        let style = GpuiStyle {
            position: Position::Relative,
            display: Display::Flex,
            ..GpuiStyle::default()
        };
        (window.request_layout(style, [child_layout], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<gpui::Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(interval) = self.config.active_interval() else {
            let mut runtime = self.config.runtime.borrow_mut();
            runtime.deadline = None;
            runtime.wakeup_deadline = None;
            runtime.wakeup_task = None;
            runtime.wakeup_fired.store(false, Ordering::Relaxed);
            drop(runtime);
            self.child.prepaint(window, cx);
            return;
        };
        crate::lifecycle::touch_frame(window);
        let runtime = self.config.runtime.clone();
        let mut due = false;
        let mut needs_immediate_frame = false;
        {
            let mut runtime = runtime.borrow_mut();
            runtime.page_hint = self.config.current;
            if f32::from(bounds.size.width) > 0.0 {
                runtime.drag_width = f32::from(bounds.size.width);
            }
            if self.config.is_paused(&runtime, window) {
                // Paused: stop the chain and cancel any armed timer.
                // Resume is kicked by the hover-leave / drag-end
                // handlers or by a focus-change redraw; the next
                // prepaint then starts a fresh interval.
                runtime.deadline = None;
                runtime.wakeup_deadline = None;
                runtime.wakeup_task = None;
                runtime.wakeup_fired.store(false, Ordering::Relaxed);
            } else if runtime.tick_pending {
                // Advance callback already registered for the next
                // frame boundary; cancel any timer until the tick runs.
                runtime.wakeup_deadline = None;
                runtime.wakeup_task = None;
                runtime.wakeup_fired.store(false, Ordering::Relaxed);
            } else {
                match runtime.deadline {
                    None => runtime.deadline = Some(Instant::now() + interval),
                    Some(deadline) if Instant::now() >= deadline => {
                        if step_index(
                            self.config.current,
                            self.config.len,
                            true,
                            self.config.loop_wrap,
                        )
                        .is_none()
                        {
                            // Hard end without loop: stop entirely.
                            runtime.deadline = None;
                            runtime.wakeup_deadline = None;
                            runtime.wakeup_task = None;
                            runtime.wakeup_fired.store(false, Ordering::Relaxed);
                        } else {
                            runtime.tick_pending = true;
                            runtime.wakeup_deadline = None;
                            runtime.wakeup_task = None;
                            runtime.wakeup_fired.store(false, Ordering::Relaxed);
                            due = true;
                        }
                    }
                    Some(_) => {}
                }
                if !due && let Some(deadline) = runtime.deadline {
                    let fired_flag = runtime.wakeup_fired.load(Ordering::Relaxed);
                    if runtime.wakeup_deadline != Some(deadline) || fired_flag {
                        let remaining = deadline.saturating_duration_since(Instant::now());
                        if remaining.is_zero() {
                            runtime.wakeup_deadline = None;
                            runtime.wakeup_task = None;
                            runtime.wakeup_fired.store(false, Ordering::Relaxed);
                            needs_immediate_frame = true;
                        } else {
                            let fired = runtime.wakeup_fired.clone();
                            fired.store(false, Ordering::Relaxed);
                            runtime.wakeup_deadline = Some(deadline);
                            runtime.wakeup_task = Some(cx.spawn(async move |acx| {
                                acx.background_executor().timer(remaining).await;
                                fired.store(true, Ordering::Relaxed);
                                let () = acx.refresh();
                            }));
                        }
                    }
                }
            }
        }
        if due {
            self.register_tick(window);
        } else if needs_immediate_frame {
            crate::motion::request_frame_coalesced(window);
        }
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<gpui::Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

impl Carousel {
    /// Controlled carousel showing `page` (clamped to the last
    /// slotted page at render).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, page: usize) -> Carousel {
        let carousel = Carousel {
            id: id.into(),
            theme: None,
            page,
            handle: None,
            on_change: None,
            pages: Vec::new(),
            loop_wrap: false,
            show_arrows: true,
            show_indicators: true,
            disabled: false,
            slide_animation: Some(crate::motion::AnimationConfig::fade()),
            autoplay: None,
            autoplay_enabled: false,
            pause_on_hover: true,
            swipe_enabled: true,
            focus_handle: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Group),
        };
        carousel.config((*crate::config::current().carousel).clone())
    }

    /// Uncontrolled carousel backed by a shared [`CarouselHandle`]:
    /// navigation updates the handle (and still fires `on_change`).
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: CarouselHandle) -> Carousel {
        let page = handle.get();
        Carousel {
            handle: Some(handle),
            ..Carousel::new(id, page)
        }
    }

    /// Append one page (call once per page, in order).
    #[must_use]
    pub fn page(mut self, content: impl IntoElement) -> Carousel {
        self.pages.push(content.into_any_element());
        self
    }

    /// Replace all pages.
    #[must_use]
    pub fn pages(mut self, pages: Vec<AnyElement>) -> Carousel {
        self.pages = pages;
        self
    }

    /// Effective page index (handle or controlled, clamped).
    fn effective_page(&self) -> usize {
        if self.pages.is_empty() {
            return 0;
        }
        let raw = self.handle.as_ref().map_or(self.page, CarouselHandle::get);
        raw.min(self.pages.len() - 1)
    }

    /// Wrap from the last page to the first (and vice versa).
    #[must_use]
    pub fn loop_wrap(mut self, value: bool) -> Carousel {
        self.loop_wrap = value;
        self
    }

    /// Show prev/next arrow buttons (default `true`).
    #[must_use]
    pub fn show_arrows(mut self, value: bool) -> Carousel {
        self.show_arrows = value;
        self
    }

    /// Show dot indicators (default `true`).
    #[must_use]
    pub fn show_indicators(mut self, value: bool) -> Carousel {
        self.show_indicators = value;
        self
    }

    /// Disabled state (controls inert; arrows/dots muted).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Carousel {
        self.disabled = disabled;
        self
    }

    /// Page transition animation, remounted per page (keyed by the
    /// page index in the shared motion wrapper).
    #[must_use]
    pub fn slide_animation(mut self, config: crate::motion::AnimationConfig) -> Carousel {
        self.slide_animation = Some(config);
        self
    }

    /// Autoplay: advance one page every `interval`, wrapping per
    /// `loop_wrap` (at a hard end with wrap off, autoplay stops;
    /// a later manual navigation restarts the countdown). Enables
    /// autoplay; a zero interval disables it. See module docs for
    /// the scheduling mechanism and the controlled contract
    /// (controlled parents must apply the reported page).
    #[must_use]
    pub fn autoplay(mut self, interval: Duration) -> Carousel {
        self.autoplay = Some(interval);
        self.autoplay_enabled = true;
        self
    }

    /// Autoplay master switch (default off; `.autoplay(..)` turns
    /// it on). When off, no frames are scheduled for autoplay.
    #[must_use]
    pub const fn autoplay_enabled(mut self, value: bool) -> Carousel {
        self.autoplay_enabled = value;
        self
    }

    /// Pause autoplay while the pointer hovers the carousel
    /// (default `true`). Focus and an in-flight swipe always
    /// pause; resuming starts a fresh interval.
    #[must_use]
    pub const fn pause_on_hover(mut self, value: bool) -> Carousel {
        self.pause_on_hover = value;
        self
    }

    /// Pointer swipe on the page area: drag beyond ~15% of the
    /// page width to step one page (default `true`). The page is
    /// offset live during the drag. Disable for pages hosting
    /// their own drag interactions.
    #[must_use]
    pub const fn swipe_enabled(mut self, value: bool) -> Carousel {
        self.swipe_enabled = value;
        self
    }

    /// Disable the page transition (pages swap instantly).
    #[must_use]
    pub fn slide_animation_enabled(mut self, value: bool) -> Carousel {
        if value {
            self.slide_animation = Some(crate::motion::AnimationConfig::fade());
        } else {
            self.slide_animation = None;
        }
        self
    }

    /// Focus handle: enables tab focus and keyboard arrows
    /// (Left/Right step, Home/End jump).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Carousel {
        self.focus_handle = Some(handle);
        self
    }

    /// Page-change handler (arrows, dots, keyboard, semantic writes).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Carousel {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> Carousel {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Carousel {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Carousel {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Carousel {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Carousel {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Carousel {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Carousel {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Carousel {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Carousel {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Apply a reusable [`CarouselConfig`]: only set fields are
    /// applied; later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: CarouselConfig) -> Carousel {
        if let Some(v) = config.loop_wrap {
            self.loop_wrap = v;
        }
        if let Some(v) = config.show_arrows {
            self.show_arrows = v;
        }
        if let Some(v) = config.show_indicators {
            self.show_indicators = v;
        }
        if let Some(v) = config.disabled {
            self.disabled = v;
        }
        if let Some(v) = config.slide_animation {
            self.slide_animation = Some(v);
        }
        if let Some(v) = config.autoplay {
            self.autoplay = Some(v);
        }
        if let Some(v) = config.autoplay_enabled {
            self.autoplay_enabled = v;
        }
        if let Some(v) = config.pause_on_hover {
            self.pause_on_hover = v;
        }
        if let Some(v) = config.swipe_enabled {
            self.swipe_enabled = v;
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
    pub fn theme(mut self, theme: Theme) -> Carousel {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> Carousel {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Carousel {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> Carousel {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Carousel {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

#[derive(gpui::IntoElement)]
struct CarouselView(Carousel);

impl gpui::RenderOnce for CarouselView {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.0.render_in(window)
    }
}

impl IntoElement for Carousel {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        CarouselView(self).into_any_element()
    }
}

impl Carousel {
    #[allow(
        clippy::too_many_lines,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )] // page/controls assembly in one pass; SetValue cast saturates then mins to len-1
    fn render_in(mut self, window: &mut Window) -> AnyElement {
        let comp_id = self.id.clone();
        let len = self.pages.len();
        let current = self.effective_page();
        let loop_wrap = self.loop_wrap;
        let disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();

        let mut a11y_info = self.accessibility.clone();
        if len > 0 {
            a11y_info.value_min = Some(0.0);
            a11y_info.value_max = Some(f64::from(u32::try_from(len - 1).unwrap_or(u32::MAX)));
            a11y_info.value_now = Some(f64::from(u32::try_from(current).unwrap_or(u32::MAX)));
            a11y_info.value_text = Some(format!("Page {} of {len}", current + 1).into());
        }
        a11y_info.disabled = disabled;

        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;

        // Visible page only; keyed by index so the mount-triggered
        // slide animation restarts on page change.
        let page_el: AnyElement = if len == 0 {
            div().into_any_element()
        } else {
            let page = self.pages.swap_remove(current);
            match self.slide_animation {
                Some(config) => crate::motion::AnimatedView::new(
                    gpui::ElementId::NamedChild(
                        Arc::new(comp_id.clone()),
                        current.to_string().into(),
                    ),
                    page,
                    config,
                    crate::motion::AnimationTrigger::Mount,
                )
                .into_any_element(),
                None => page,
            }
        };

        // Shared runtime (deadline/hover/drag) for this carousel.
        let runtime = carousel_runtime(window.window_handle().window_id(), &comp_id);
        runtime.borrow_mut().page_hint = current;
        let drag_delta_x = runtime.borrow().drag_delta_x;

        // Live swipe offset: shift the page horizontally (the page
        // area clips overflow); zero outside a drag, so idle layout
        // is exactly the pre-swipe structure.
        let page_el: AnyElement = if drag_delta_x == 0.0 {
            page_el
        } else {
            div().ml(px(drag_delta_x)).child(page_el).into_any_element()
        };

        let swipe_active = self.swipe_enabled && !disabled && len > 1;
        let mut page_area = div().id((comp_id.clone(), "page")).flex_1().child(page_el);
        if swipe_active {
            page_area = page_area.overflow_hidden();
            let owner = format!("carousel:{comp_id:?}");
            let down_runtime = runtime.clone();
            let down_owner = owner.clone();
            page_area = page_area
                .on_mouse_down(MouseButton::Left, {
                    move |event: &MouseDownEvent, window, _cx| {
                        {
                            let mut runtime = down_runtime.borrow_mut();
                            runtime.dragging = true;
                            runtime.drag_start_x = f32::from(event.position.x);
                            runtime.drag_delta_x = 0.0;
                            runtime.deadline = None;
                        }
                        let lost_runtime = down_runtime.clone();
                        crate::pointer_capture::acquire(
                            window,
                            down_owner.clone(),
                            move |window, _cx| {
                                let mut runtime = lost_runtime.borrow_mut();
                                runtime.dragging = false;
                                runtime.drag_delta_x = 0.0;
                                drop(runtime);
                                window.refresh();
                            },
                        );
                    }
                })
                .on_drag(CarouselPageDrag, |_value, _offset, _window, cx| {
                    cx.new(|_cx| CarouselPageDragGhost)
                })
                .on_drag_move::<CarouselPageDrag>({
                    let move_runtime = runtime.clone();
                    move |event: &DragMoveEvent<CarouselPageDrag>, window, _cx| {
                        let mut runtime = move_runtime.borrow_mut();
                        if !runtime.dragging {
                            return;
                        }
                        let width = f32::from(event.bounds.size.width);
                        if width > 0.0 {
                            runtime.drag_width = width;
                        }
                        let limit = if width > 0.0 {
                            width
                        } else {
                            runtime.drag_width
                        };
                        let delta = f32::from(event.event.position.x) - runtime.drag_start_x;
                        runtime.drag_delta_x = delta.clamp(-limit, limit);
                        drop(runtime);
                        window.refresh();
                    }
                });
            // Release inside or outside the page (capture keeps
            // routing); finish_swipe no-ops when not dragging.
            let up_runtime = runtime.clone();
            let up_handle = self.handle.clone();
            let up_handler = self.on_change.clone();
            let up_owner = owner.clone();
            let interval = self.autoplay;
            page_area = page_area
                .on_mouse_up(MouseButton::Left, {
                    let up_runtime = up_runtime.clone();
                    let up_handle = up_handle.clone();
                    let up_handler = up_handler.clone();
                    let up_owner = up_owner.clone();
                    move |event: &MouseUpEvent, window, cx| {
                        finish_swipe(
                            &up_runtime,
                            up_handle.as_ref(),
                            up_handler.as_ref(),
                            interval,
                            len,
                            loop_wrap,
                            disabled,
                            &up_owner,
                            f32::from(event.position.x),
                            window,
                            cx,
                        );
                    }
                })
                .on_mouse_up_out(MouseButton::Left, {
                    let up_runtime = up_runtime.clone();
                    let up_handle = up_handle.clone();
                    let up_handler = up_handler.clone();
                    let up_owner = up_owner.clone();
                    move |event: &MouseUpEvent, window, cx| {
                        finish_swipe(
                            &up_runtime,
                            up_handle.as_ref(),
                            up_handler.as_ref(),
                            interval,
                            len,
                            loop_wrap,
                            disabled,
                            &up_owner,
                            f32::from(event.position.x),
                            window,
                            cx,
                        );
                    }
                });
        }

        let page_area: AnyElement = if self.autoplay.is_some() {
            CarouselAutoplayDriver {
                child: page_area.into_any_element(),
                config: CarouselDriverConfig {
                    runtime: runtime.clone(),
                    interval: self.autoplay,
                    enabled: self.autoplay_enabled,
                    pause_on_hover: self.pause_on_hover,
                    loop_wrap,
                    disabled,
                    len,
                    current,
                    focus_handle: a11y_focus.clone(),
                    handle: self.handle.clone(),
                    on_change: self.on_change.clone(),
                },
            }
            .into_any_element()
        } else {
            page_area.into_any_element()
        };

        let mut column = div()
            .id((comp_id.clone(), "root"))
            .flex()
            .flex_col()
            .gap(tokens.spacing(2.0))
            .border_1()
            .border_color(gpui::transparent_black())
            .rounded_token(tokens, crate::tokens::Radius::Md)
            .child(div().flex_1().child(page_area));

        // Controls row: prev / dots / next.
        let mut controls = div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(tokens.spacing(2.0));

        let nav = |target: Option<usize>,
                   handle: &Option<CarouselHandle>,
                   handler: &Option<CarouselHandler>|
         -> CarouselNavHandler {
            let handle = handle.clone();
            let handler = handler.clone();
            let runtime = runtime.clone();
            let interval = self.autoplay;
            Rc::new(move |window, cx| {
                if !disabled && let Some(target) = target {
                    go_to(target, handle.as_ref(), handler.as_ref(), window, cx);
                    reset_autoplay_deadline(&runtime, interval);
                }
            })
        };

        if self.show_arrows {
            let prev_target = step_index(current, len, false, loop_wrap);
            let prev_nav = nav(prev_target, &self.handle, &self.on_change);
            let prev = Button::with_id((comp_id.clone(), "prev"), "‹")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .disabled(disabled || prev_target.is_none())
                .on_click(move |_event, window, cx| prev_nav(window, cx));
            controls = controls.child(prev);
        }

        if self.show_indicators && len > 1 {
            let mut dots = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(tokens.spacing(1.0));
            for index in 0..len {
                let dot_nav = nav(Some(index), &self.handle, &self.on_change);
                let label = if index == current { "●" } else { "○" };
                let dot = Button::with_id(
                    gpui::ElementId::NamedChild(
                        Arc::new(comp_id.clone()),
                        index.to_string().into(),
                    ),
                    label,
                )
                // Current page gets the Solid (primary) variant,
                // never the disabled treatment; only a disabled
                // carousel disables its dots.
                .variant(if index == current {
                    ButtonVariant::Solid
                } else {
                    ButtonVariant::Ghost
                })
                .size(ButtonSize::Xs)
                .disabled(disabled)
                .on_click(move |_event, window, cx| dot_nav(window, cx));
                dots = dots.child(dot);
            }
            controls = controls.child(dots);
        }

        if self.show_arrows {
            let next_target = step_index(current, len, true, loop_wrap);
            let next_nav = nav(next_target, &self.handle, &self.on_change);
            let next = Button::with_id((comp_id.clone(), "next"), "›")
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Sm)
                .disabled(disabled || next_target.is_none())
                .on_click(move |_event, window, cx| next_nav(window, cx));
            controls = controls.child(next);
        }

        if self.show_arrows || (self.show_indicators && len > 1) {
            column = column.child(controls);
        }

        if self.autoplay.is_some() {
            let hover_runtime = runtime.clone();
            column = column.on_hover(move |hovered, window, _cx| {
                let mut runtime = hover_runtime.borrow_mut();
                runtime.hovered = *hovered;
                if !*hovered {
                    // Fresh interval on resume; the frame request
                    // restarts the driver's prepaint chain.
                    runtime.deadline = None;
                }
                drop(runtime);
                if !*hovered {
                    crate::motion::request_frame_coalesced(window);
                }
            });
        }

        if let Some(handle) = &self.focus_handle {
            column = column.track_focus(handle).tab_stop(true);
            let ring = theme.colors.focus_ring;
            column = column.focus(move |style| style.border_color(ring));
            if !disabled {
                let key_handle = self.handle.clone();
                let key_handler = self.on_change.clone();
                let key_runtime = runtime.clone();
                let key_interval = self.autoplay;
                column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let target = match event.keystroke.key.as_str() {
                        "left" | "up" => step_index(current, len, false, loop_wrap),
                        "right" | "down" => step_index(current, len, true, loop_wrap),
                        "home" => (len > 0).then_some(0),
                        "end" => len.checked_sub(1),
                        _ => None,
                    };
                    if let Some(target) = target {
                        go_to(
                            target,
                            key_handle.as_ref(),
                            key_handler.as_ref(),
                            window,
                            cx,
                        );
                        reset_autoplay_deadline(&key_runtime, key_interval);
                    }
                });
            }
        }

        let resolved = resolve_theme(self.theme.clone());
        let column = self.styles.apply_all(column, &resolved, disabled);
        let column = self.styles.apply_active(column, &resolved, disabled);

        // Semantic actions: Increment/Decrement page, SetValue jumps.
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = self.on_change.clone();
            let shared = self.handle.clone();
            let semantic_runtime = runtime.clone();
            let semantic_interval = self.autoplay;
            Rc::new(move |action, _bounds, window, cx| {
                use crate::semantic_actions::{ActionError, SemanticAction};
                if disabled {
                    return Err(ActionError::Disabled);
                }
                let target = match action {
                    SemanticAction::Increment => step_index(current, len, true, loop_wrap),
                    SemanticAction::Decrement => step_index(current, len, false, loop_wrap),
                    SemanticAction::SetValue(v) => {
                        if len == 0 {
                            None
                        } else {
                            Some((v.max(0.0) as usize).min(len - 1))
                        }
                    }
                    _ => return Err(ActionError::Unsupported),
                };
                let Some(target) = target else {
                    return Err(ActionError::Unsupported);
                };
                go_to(target, shared.as_ref(), handler.as_ref(), window, cx);
                reset_autoplay_deadline(&semantic_runtime, semantic_interval);
                Ok(())
            })
        };

        crate::accessibility::wrap_accessible_with_actions(
            crate::motion::wrap_config_motion_effect(
                column.into_any_element(),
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

impl crate::accessibility::ComponentAccessibilityConfig for CarouselConfig {
    fn accessibility_field(&mut self) -> &mut AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for CarouselConfig {
    fn merged(self, other: CarouselConfig) -> CarouselConfig {
        CarouselConfig {
            loop_wrap: other.loop_wrap.or(self.loop_wrap),
            show_arrows: other.show_arrows.or(self.show_arrows),
            show_indicators: other.show_indicators.or(self.show_indicators),
            disabled: other.disabled.or(self.disabled),
            slide_animation: other.slide_animation.or(self.slide_animation),
            autoplay: other.autoplay.or(self.autoplay),
            autoplay_enabled: other.autoplay_enabled.or(self.autoplay_enabled),
            pause_on_hover: other.pause_on_hover.or(self.pause_on_hover),
            swipe_enabled: other.swipe_enabled.or(self.swipe_enabled),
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
