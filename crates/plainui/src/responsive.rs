//! Responsive engine and container queries.
//!
//! Two complementary mechanisms, both evaluated in GPUI's layout
//! phase (`request_layout`, where the real window size, scale
//! factor, and measured container sizes are available):
//!
//! - **Viewport rules** ([`ResponsiveCondition`]) match against the
//!   window's logical size/scale at layout time — no polling, no
//!   timers, no per-frame allocation beyond the matched styles.
//! - **Container rules** ([`ContainerCondition`]) match against the
//!   nearest ancestor container (by name) measured in the previous
//!   frame. Using last-frame measurements keeps evaluation
//!   loop-free: a query result can never change the measurement it
//!   was computed from within the same frame, and sizes are
//!   published bucketed to 4px steps so sub-pixel oscillation
//!   cannot flap styles back and forth.
//!
//! The universal entry point is [`Responsive`], a wrapper element
//! usable around any component:
//!
//! ```text
//! Responsive::new(card)
//!     .viewport(ResponsiveCondition::new().min_width(768.0), Style::new().p(24.0))
//!     .container("content", ContainerCondition::new().max_width(600.0), Style::new().p(8.0))
//! ```
//!
//! (Shown as text, not a doctest.) Flex and Container integrate the
//! same machinery for layout-level changes (direction, gaps).

use crate::style::Style;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, Bounds, Element, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Refineable, Size,
    StatefulInteractiveElement, Style as GpuiStyle, Window,
};
use std::cell::RefCell;
use std::collections::HashMap;

/// Orientation condition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ResponsiveOrientation {
    /// Height >= width.
    Portrait,
    /// Width > height.
    Landscape,
}

/// A composable viewport condition (all set fields must match).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ResponsiveCondition {
    /// Minimum viewport width (logical px, inclusive).
    pub min_width: Option<f32>,
    /// Maximum viewport width (logical px, inclusive).
    pub max_width: Option<f32>,
    /// Minimum viewport height (logical px, inclusive).
    pub min_height: Option<f32>,
    /// Maximum viewport height (logical px, inclusive).
    pub max_height: Option<f32>,
    /// Orientation requirement.
    pub orientation: Option<ResponsiveOrientation>,
    /// Minimum scale factor.
    pub min_scale: Option<f32>,
    /// Maximum scale factor.
    pub max_scale: Option<f32>,
}

impl ResponsiveCondition {
    /// Empty condition (matches everything).
    pub const fn new() -> ResponsiveCondition {
        ResponsiveCondition {
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
            orientation: None,
            min_scale: None,
            max_scale: None,
        }
    }

    /// Minimum width (logical px).
    #[must_use]
    pub const fn min_width(mut self, value: f32) -> ResponsiveCondition {
        self.min_width = Some(value);
        self
    }

    /// Maximum width (logical px).
    #[must_use]
    pub const fn max_width(mut self, value: f32) -> ResponsiveCondition {
        self.max_width = Some(value);
        self
    }

    /// Width range (inclusive both ends).
    #[must_use]
    pub const fn width_range(mut self, min: f32, max: f32) -> ResponsiveCondition {
        self.min_width = Some(min);
        self.max_width = Some(max);
        self
    }

    /// Minimum height (logical px).
    #[must_use]
    pub const fn min_height(mut self, value: f32) -> ResponsiveCondition {
        self.min_height = Some(value);
        self
    }

    /// Maximum height (logical px).
    #[must_use]
    pub const fn max_height(mut self, value: f32) -> ResponsiveCondition {
        self.max_height = Some(value);
        self
    }

    /// Height range (inclusive both ends).
    #[must_use]
    pub const fn height_range(mut self, min: f32, max: f32) -> ResponsiveCondition {
        self.min_height = Some(min);
        self.max_height = Some(max);
        self
    }

    /// Portrait orientation.
    #[must_use]
    pub const fn portrait(mut self) -> ResponsiveCondition {
        self.orientation = Some(ResponsiveOrientation::Portrait);
        self
    }

    /// Landscape orientation.
    #[must_use]
    pub const fn landscape(mut self) -> ResponsiveCondition {
        self.orientation = Some(ResponsiveOrientation::Landscape);
        self
    }

    /// Minimum scale factor.
    #[must_use]
    pub const fn min_scale(mut self, value: f32) -> ResponsiveCondition {
        self.min_scale = Some(value);
        self
    }

    /// Maximum scale factor.
    #[must_use]
    pub const fn max_scale(mut self, value: f32) -> ResponsiveCondition {
        self.max_scale = Some(value);
        self
    }

    /// Whether the condition matches the given viewport/scale.
    #[must_use]
    pub fn matches(self, viewport: Size<Pixels>, scale: f32) -> bool {
        let w = f32::from(viewport.width);
        let h = f32::from(viewport.height);
        if self.min_width.is_some_and(|min| w < min) {
            return false;
        }
        if self.max_width.is_some_and(|max| w > max) {
            return false;
        }
        if self.min_height.is_some_and(|min| h < min) {
            return false;
        }
        if self.max_height.is_some_and(|max| h > max) {
            return false;
        }
        if self.min_scale.is_some_and(|min| scale < min) {
            return false;
        }
        if self.max_scale.is_some_and(|max| scale > max) {
            return false;
        }
        match self.orientation {
            Some(ResponsiveOrientation::Portrait) => h >= w,
            Some(ResponsiveOrientation::Landscape) => w > h,
            None => true,
        }
    }

    /// Named breakpoint condition: `min-width` at the named
    /// breakpoint from the active config (built-in defaults
    /// sm=640, md=768, lg=1024, xl=1280, 2xl=1536).
    #[must_use]
    pub fn breakpoint(name: &str) -> ResponsiveCondition {
        match crate::config::current().breakpoint_width(name) {
            Some(width) => ResponsiveCondition::new().min_width(width),
            None => ResponsiveCondition::new().min_width(f32::MAX),
        }
    }
}

/// A container-size condition (all set fields must match).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ContainerCondition {
    /// Minimum container width (logical px, inclusive).
    pub min_width: Option<f32>,
    /// Maximum container width (logical px, inclusive).
    pub max_width: Option<f32>,
    /// Minimum container height (logical px, inclusive).
    pub min_height: Option<f32>,
    /// Maximum container height (logical px, inclusive).
    pub max_height: Option<f32>,
}

impl ContainerCondition {
    /// Empty condition (matches any measured container).
    pub const fn new() -> ContainerCondition {
        ContainerCondition {
            min_width: None,
            max_width: None,
            min_height: None,
            max_height: None,
        }
    }

    /// Minimum width (logical px).
    #[must_use]
    pub const fn min_width(mut self, value: f32) -> ContainerCondition {
        self.min_width = Some(value);
        self
    }

    /// Maximum width (logical px).
    #[must_use]
    pub const fn max_width(mut self, value: f32) -> ContainerCondition {
        self.max_width = Some(value);
        self
    }

    /// Width range (inclusive both ends).
    #[must_use]
    pub const fn width_range(mut self, min: f32, max: f32) -> ContainerCondition {
        self.min_width = Some(min);
        self.max_width = Some(max);
        self
    }

    /// Minimum height (logical px).
    #[must_use]
    pub const fn min_height(mut self, value: f32) -> ContainerCondition {
        self.min_height = Some(value);
        self
    }

    /// Maximum height (logical px).
    #[must_use]
    pub const fn max_height(mut self, value: f32) -> ContainerCondition {
        self.max_height = Some(value);
        self
    }

    /// Height range (inclusive both ends).
    #[must_use]
    pub const fn height_range(mut self, min: f32, max: f32) -> ContainerCondition {
        self.min_height = Some(min);
        self.max_height = Some(max);
        self
    }

    /// Whether the condition matches a measured container size.
    #[must_use]
    pub fn matches(self, size: Size<Pixels>) -> bool {
        let w = f32::from(size.width);
        let h = f32::from(size.height);
        if self.min_width.is_some_and(|min| w < min) {
            return false;
        }
        if self.max_width.is_some_and(|max| w > max) {
            return false;
        }
        if self.min_height.is_some_and(|min| h < min) {
            return false;
        }
        if self.max_height.is_some_and(|max| h > max) {
            return false;
        }
        true
    }
}

#[derive(Clone)]
struct ContainerEntry {
    name: String,
    path: Vec<gpui::ElementId>,
    size: Size<Pixels>,
    prev_size: Size<Pixels>,
    /// Last publish frame generation (lifecycle sweep drops
    /// entries unseen since before the previous frame).
    last_seen_gen: u64,
}

/// Hard cap on published container entries (lifecycle hygiene):
/// stale paths from unmounted containers are evicted FIFO once the
/// cap is exceeded, so dynamic UIs with churning ids cannot grow
/// the registry without bound. Eviction only affects containers
/// that never publish again (live containers re-publish every
/// frame and refresh their queue position on change).
const CONTAINER_REGISTRY_CAP: usize = 512;

thread_local! {
    /// Published container measurements from the previous frame's
    /// prepaint pass, keyed by element-id path. Paths are recycled
    /// naturally: a new container at the same path replaces the
    /// entry. Entries whose path never appears again simply stop
    /// matching (no query element will carry that prefix); the
    /// FIFO cap above bounds their lifetime.
    static CONTAINER_REGISTRY: RefCell<HashMap<String, ContainerEntry>> =
        RefCell::new(HashMap::new());
    static CONTAINER_ORDER: RefCell<std::collections::VecDeque<String>> =
        RefCell::new(std::collections::VecDeque::new());
}

fn path_key(path: &[gpui::ElementId]) -> String {
    path.iter()
        .map(|id| id.to_string())
        .collect::<Vec<_>>()
        .join("/")
}

fn publish_container(name: &str, path: &[gpui::ElementId], size: Size<Pixels>) -> bool {
    // Exact measurement with a 1px deadband and an oscillation
    // freeze: if the size alternates A-B-A (style feedback), the
    // last published size is kept instead of flapping. Returns
    // whether the published size changed (caller should refresh so
    // queries apply within a frame or two, never in a loop).
    let key = format!("{name}@{}", path_key(path));
    let generation = crate::lifecycle::current_generation();
    CONTAINER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let width_now = f32::from(size.width);
        let height_now = f32::from(size.height);
        if let Some(entry) = registry.get_mut(&key) {
            // Oscillation-freeze reset across gaps: if this
            // container was not published last frame (unmounted in
            // between), external size changes re-evaluate at once.
            if generation > entry.last_seen_gen + 1 {
                entry.prev_size = entry.size;
            }
            entry.last_seen_gen = generation;
            let last_w = f32::from(entry.size.width);
            let last_h = f32::from(entry.size.height);
            let prev_w = f32::from(entry.prev_size.width);
            let prev_h = f32::from(entry.prev_size.height);
            let deadband = |a: f32, b: f32| (a - b).abs() <= 1.0;
            if deadband(width_now, last_w) && deadband(height_now, last_h) {
                return false;
            }
            if deadband(width_now, prev_w) && deadband(height_now, prev_h) {
                // A-B-A oscillation: freeze at the current value.
                return false;
            }
            entry.prev_size = entry.size;
            entry.size = size;
            drop(registry);
            // Refresh FIFO position: live containers stay young.
            CONTAINER_ORDER.with(|order| {
                let mut order = order.borrow_mut();
                if let Some(pos) = order.iter().position(|k| *k == key) {
                    let _ = order.remove(pos);
                }
                order.push_back(key);
            });
            true
        } else {
            registry.insert(
                key.clone(),
                ContainerEntry {
                    name: name.to_string(),
                    path: path.to_vec(),
                    size,
                    prev_size: size,
                    last_seen_gen: generation,
                },
            );
            drop(registry);
            CONTAINER_ORDER.with(|order| {
                let mut order = order.borrow_mut();
                order.push_back(key.clone());
                while order.len() > CONTAINER_REGISTRY_CAP {
                    if let Some(evict) = order.pop_front() {
                        CONTAINER_REGISTRY.with(|reg| {
                            reg.borrow_mut().remove(&evict);
                        });
                    } else {
                        break;
                    }
                }
            });
            true
        }
    })
}

/// Lifecycle sweep (frame-generation callback): drop entries not
/// published within the last frame (unmounted containers) and
/// sync the FIFO order queue.
pub(crate) fn sweep_containers(generation: u64) {
    CONTAINER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        registry.retain(|_, entry| generation.saturating_sub(entry.last_seen_gen) <= 1);
        CONTAINER_ORDER.with(|order| {
            order.borrow_mut().retain(|k| registry.contains_key(k));
        });
    });
}

/// Find the nearest ancestor container named `name` for an element
/// at `own_path`: longest published path that is a proper prefix.
fn lookup_container(name: &str, own_path: &[gpui::ElementId]) -> Option<Size<Pixels>> {
    CONTAINER_REGISTRY.with(|registry| {
        let registry = registry.borrow();
        let mut best: Option<(usize, Size<Pixels>)> = None;
        for entry in registry.values() {
            if entry.path.len() >= own_path.len() {
                continue;
            }
            if own_path[..entry.path.len()] == entry.path[..] {
                if name.is_empty() || entry.name == name {
                    if best.is_none_or(|(len, _)| entry.path.len() > len) {
                        best = Some((entry.path.len(), entry.size));
                    }
                }
            }
        }
        best.map(|(_, size)| size)
    })
}

/// Nearest ancestor container size for `own_path` (crate-internal
/// shared lookup used by layout rules).
pub(crate) fn lookup_container_size(
    name: &str,
    own_path: &[gpui::ElementId],
) -> Option<Size<Pixels>> {
    lookup_container(name, own_path)
}

/// Exact-path container size (a container measuring *itself* for
/// unit resolution in its subtree; fresh within one generation).
pub(crate) fn lookup_exact_container_size(
    name: &str,
    own_path: &[gpui::ElementId],
) -> Option<Size<Pixels>> {
    let generation = crate::lifecycle::current_generation();
    CONTAINER_REGISTRY.with(|registry| {
        let registry = registry.borrow();
        registry
            .values()
            .find(|entry| {
                entry.name == name
                    && entry.path == own_path
                    && generation.saturating_sub(entry.last_seen_gen) <= 1
            })
            .map(|entry| entry.size)
    })
}

/// One responsive rule on a [`Responsive`] wrapper.
#[derive(Clone, Copy)]
pub(crate) enum ResponsiveRule {
    /// Viewport condition → style.
    Viewport(ResponsiveCondition, Style),
    /// Named-container condition → style.
    Container(&'static str, ContainerCondition, Style),
}

/// Universal responsive wrapper: applies matched [`Style`]s to a
/// wrapper around any child element, evaluated at layout time from
/// the real window size and/or measured ancestor containers.
///
/// ```text
/// Responsive::new(card)
///     .viewport(ResponsiveCondition::new().min_width(768.0), Style::new().p(24.0))
///     .container("content", ContainerCondition::new().max_width(600.0), Style::new().p(8.0))
/// ```
pub struct Responsive {
    child: AnyElement,
    rules: Vec<ResponsiveRule>,
    theme: Option<Theme>,
}

impl Responsive {
    /// Wrap `child`.
    #[must_use]
    pub fn new(child: impl IntoElement) -> Responsive {
        Responsive {
            child: child.into_any_element(),
            rules: Vec::new(),
            theme: None,
        }
    }

    /// Style to apply when the viewport matches `condition`.
    /// Rules apply in registration order (later wins per field).
    #[must_use]
    pub fn viewport(mut self, condition: ResponsiveCondition, style: Style) -> Responsive {
        self.rules.push(ResponsiveRule::Viewport(condition, style));
        self
    }

    /// Style to apply when the nearest ancestor container named
    /// `name` (see `Container::query_container`) matches.
    #[must_use]
    pub fn container(
        mut self,
        name: &'static str,
        condition: ContainerCondition,
        style: Style,
    ) -> Responsive {
        self.rules
            .push(ResponsiveRule::Container(name, condition, style));
        self
    }

    /// Named-breakpoint style (`min-width` at the breakpoint).
    #[must_use]
    pub fn breakpoint(self, name: &'static str, style: Style) -> Responsive {
        self.viewport(ResponsiveCondition::breakpoint(name), style)
    }

    /// Theme used to resolve semantic colours in rule styles.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Responsive {
        self.theme = Some(theme);
        self
    }
}

impl std::fmt::Debug for Responsive {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Responsive")
            .field("rules", &self.rules.len())
            .finish_non_exhaustive()
    }
}

impl IntoElement for Responsive {
    type Element = ResponsiveView;

    fn into_element(self) -> ResponsiveView {
        ResponsiveView {
            child: self.child,
            rules: self.rules,
            theme: self.theme,
        }
    }
}

/// Custom element backing [`Responsive`]: computes the merged style
/// in `request_layout` (viewport fresh, containers previous-frame)
/// and lays out its child inside a wrapper with that style.
pub struct ResponsiveView {
    child: AnyElement,
    rules: Vec<ResponsiveRule>,
    theme: Option<Theme>,
}

/// Layout state for [`ResponsiveView`].
pub struct ResponsiveViewState {
    /// Layout id of the wrapped child.
    pub child_layout: LayoutId,
}

impl ResponsiveView {
    fn merged_style(&self, window: &Window, own_path: &[gpui::ElementId]) -> Style {
        let mut merged = Style::new();
        let viewport = window.viewport_size();
        let scale = window.scale_factor();
        for rule in &self.rules {
            let applies = match *rule {
                ResponsiveRule::Viewport(condition, _) => condition.matches(viewport, scale),
                ResponsiveRule::Container(name, condition, _) => {
                    lookup_container(name, own_path).is_some_and(|size| condition.matches(size))
                }
            };
            if applies {
                let style = match *rule {
                    ResponsiveRule::Viewport(_, style) | ResponsiveRule::Container(_, _, style) => {
                        style
                    }
                };
                merged = merged.merge(style);
            }
        }
        merged
    }
}

impl Element for ResponsiveView {
    type RequestLayoutState = ResponsiveViewState;
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ResponsiveViewState) {
        let own_path: Vec<gpui::ElementId> = id.map_or_else(Vec::new, |gid| gid.to_vec());
        let child_layout = self.child.request_layout(window, cx);
        let mut style = self.merged_style(window, &own_path);
        if style.is_empty() {
            style = Style::new();
        }
        let theme = resolve_theme(self.theme.clone());
        let refinement = style.to_refinement(&theme);
        let mut layout_style = GpuiStyle::default();
        layout_style.refine(&refinement);
        let layout_id = window.request_layout(layout_style, [child_layout], cx);
        (layout_id, ResponsiveViewState { child_layout })
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut ResponsiveViewState,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut ResponsiveViewState,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

impl IntoElement for ResponsiveView {
    type Element = ResponsiveView;

    fn into_element(self) -> ResponsiveView {
        self
    }
}

/// Measuring wrapper published by `Container::query_container`:
/// records its bounds (bucketed) under its name during prepaint.
pub struct ContainerMeasure {
    child: std::rc::Rc<std::cell::RefCell<AnyElement>>,
    name: String,
    id_hint: Option<gpui::ElementId>,
    /// Definite size known at build time (from a fixed-size
    /// container style), used for first-frame unit resolution
    /// before any measurement is published.
    known_size: Option<Size<Pixels>>,
}

impl ContainerMeasure {
    /// Wrap `child` as a named query container.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        id_hint: Option<gpui::ElementId>,
        child: AnyElement,
    ) -> ContainerMeasure {
        ContainerMeasure {
            child: std::rc::Rc::new(std::cell::RefCell::new(child)),
            name: name.into(),
            id_hint,
            known_size: None,
        }
    }

    /// Definite container size for first-frame unit resolution.
    #[must_use]
    pub fn known_size(mut self, size: Size<Pixels>) -> ContainerMeasure {
        self.known_size = Some(size);
        self
    }
}

impl Element for ContainerMeasure {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
        self.id_hint.clone()
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        _cx: &mut App,
    ) -> (LayoutId, ()) {
        // Measured layout: the measure closure sees the
        // parent-imposed definite size (`known_dimensions` —
        // flex stretch/grow, grid tracks, min/max clamps from
        // the parent) *before* the child is laid out, so
        // parent-constrained auto-sized containers resolve
        // container-relative units exactly on frame one.
        // Dimensions the parent leaves indefinite fall back to
        // the previous frame's measurement / explicit
        // `known_size`, then to the viewport (the documented
        // circular-dependency fallback; never a fake exact
        // size). The child is measured as a root (the same
        // pattern `Inline` uses) and prepainted normally.
        let previous_size = id
            .and_then(|global_id| {
                let own_path: Vec<gpui::ElementId> = global_id.to_vec();
                lookup_exact_container_size(&self.name, &own_path)
            })
            .or(self.known_size);
        let child = std::rc::Rc::clone(&self.child);
        let style = GpuiStyle {
            position: gpui::Position::Relative,
            display: gpui::Display::Flex,
            ..GpuiStyle::default()
        };
        let layout_id = window.request_measured_layout(
            style,
            move |known_dimensions, available, window, cx| {
                let width = known_dimensions
                    .width
                    .or(previous_size.map(|size| size.width));
                let height = known_dimensions
                    .height
                    .or(previous_size.map(|size| size.height));
                let pushed = match (width, height) {
                    (Some(w), Some(h)) => {
                        window.push_container_context(gpui::size(w, h));
                        true
                    }
                    _ => false,
                };
                let measure_width = known_dimensions
                    .width
                    .map(gpui::AvailableSpace::Definite)
                    .unwrap_or(available.width);
                let measure_height = known_dimensions
                    .height
                    .map(gpui::AvailableSpace::Definite)
                    .unwrap_or(available.height);
                let size = child.borrow_mut().layout_as_root(
                    gpui::Size {
                        width: measure_width,
                        height: measure_height,
                    },
                    window,
                    cx,
                );
                if pushed {
                    window.pop_container_context();
                }
                size
            },
        );
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        crate::lifecycle::touch_frame(window);
        if let Some(global_id) = id {
            let size = bounds.size;
            let name = self.name.clone();
            let path: Vec<gpui::ElementId> = global_id.iter().cloned().collect();
            if publish_container(&name, &path, size) {
                // Queries re-evaluate at layout time, so one extra
                // frame applies the new measurement (deadband +
                // freeze above guarantee this converges).
                // request_animation_frame, not refresh(): refresh()
                // is a no-op while drawing in GPUI 0.2.2.
                crate::motion::request_frame_coalesced(window);
            }
        }
        self.child.borrow_mut().prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.borrow_mut().paint(window, cx);
    }
}

impl IntoElement for ContainerMeasure {
    type Element = ContainerMeasure;

    fn into_element(self) -> ContainerMeasure {
        self
    }
}

/// Visibility classification from clipping intersection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ObservedVisibility {
    /// Fully inside the effective clip region.
    Visible,
    /// Partially inside.
    PartiallyVisible,
    /// Outside (or zero-area).
    Hidden,
}

/// One observation published by [`Observed`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ObservedEntry {
    /// Painted bounds of the observed element.
    pub bounds: Bounds<Pixels>,
    /// Painted size (same values as `bounds.size`).
    pub size: Size<Pixels>,
    /// Border box (painted bounds; GPUI has no separate border
    /// box reporting at this layer).
    pub border_box: Bounds<Pixels>,
    /// Content box (painted bounds; padding is not subtracted —
    /// GPUI reports only the laid-out box here).
    pub content_box: Bounds<Pixels>,
    /// Logical size (same as `size` in horizontal writing).
    pub logical_size: Size<Pixels>,
    /// Whether any part intersects the effective clip region
    /// (window ∪ nearest scroll viewport ∩ ancestor masks
    /// approximated by the scroll viewport). Occlusion by
    /// opaque siblings is NOT detected.
    pub visible: bool,
    /// Classified visibility against the effective clip region.
    pub visibility: ObservedVisibility,
    /// Fraction of the element's area inside the effective clip
    /// region (0.0–1.0).
    pub intersection_ratio: f32,
    /// Current viewport size.
    pub viewport: Size<Pixels>,
}

/// Resize/visibility callback.
pub type ObservedHandler = std::rc::Rc<dyn Fn(&ObservedEntry, &mut Window, &mut App)>;

const OBSERVER_REGISTRY_CAP: usize = 512;

thread_local! {
    static OBSERVER_REGISTRY: RefCell<(
        HashMap<String, (ObservedEntry, u64)>,
        std::collections::VecDeque<String>,
    )> = RefCell::new((HashMap::new(), std::collections::VecDeque::new()));
}

/// Lifecycle sweep: drop observer entries not published within
/// the last frame generation (unmounted observers). Active
/// observers re-publish every frame and are never evicted by
/// the sweep; the FIFO cap only bounds churn.
pub(crate) fn sweep_observers(generation: u64) {
    OBSERVER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let (map, order) = &mut *registry;
        map.retain(|_, (_, gen_val)| generation.saturating_sub(*gen_val) <= 1);
        order.retain(|k| map.contains_key(k));
    });
}

/// Element wrapper reporting resize and viewport-visibility
/// changes (1px deadband, like container measurements). Handlers
/// fire on the first frame and whenever the reported value
/// changes; they run during prepaint, so state updates should
/// notify the owning entity rather than mutate it directly.
pub struct Observed {
    child: AnyElement,
    id_hint: Option<gpui::ElementId>,
    on_resize: Option<ObservedHandler>,
    on_visibility: Option<ObservedHandler>,
}

/// Resize observer (see [`Observed`]).
pub type ResizeObserver = Observed;
/// Visibility observer (see [`Observed`]).
pub type VisibilityObserver = Observed;

impl Observed {
    /// Wrap `child` with observation handlers (none by default).
    #[must_use]
    pub fn new(child: impl IntoElement) -> Observed {
        Observed {
            child: child.into_any_element(),
            id_hint: None,
            on_resize: None,
            on_visibility: None,
        }
    }

    /// Stable element id (also the observation registry key).
    #[must_use]
    pub fn id(mut self, id: impl Into<gpui::ElementId>) -> Observed {
        self.id_hint = Some(id.into());
        self
    }

    /// Called when the size changes (1px deadband).
    #[must_use]
    pub fn on_resize(
        mut self,
        handler: impl Fn(&ObservedEntry, &mut Window, &mut App) + 'static,
    ) -> Observed {
        self.on_resize = Some(std::rc::Rc::new(handler));
        self
    }

    /// Called when viewport visibility flips.
    #[must_use]
    pub fn on_visibility(
        mut self,
        handler: impl Fn(&ObservedEntry, &mut Window, &mut App) + 'static,
    ) -> Observed {
        self.on_visibility = Some(std::rc::Rc::new(handler));
        self
    }
}

impl Element for Observed {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
        self.id_hint.clone()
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
            position: gpui::Position::Relative,
            display: gpui::Display::Flex,
            ..GpuiStyle::default()
        };
        (window.request_layout(style, [child_layout], cx), ())
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let viewport = window.viewport_size();
        // Effective clip region: window ∩ nearest scroll viewport
        // (ancestor overflow clipping, not occlusion).
        let mut clip = Bounds::new(gpui::Point::default(), viewport);
        if let Some(global) = id {
            let own_path: Vec<gpui::ElementId> = global.to_vec();
            if let Some(scroll_bounds) = crate::layout::nearest_scroll_bounds(window, &own_path) {
                clip = clip.intersect(&scroll_bounds);
            }
        }
        let intersected = bounds.intersect(&clip);
        let area = |b: Bounds<Pixels>| f32::from(b.size.width) * f32::from(b.size.height);
        let bounds_area = area(bounds);
        let intersection_ratio = if bounds_area > 0.0 {
            (area(intersected) / bounds_area).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let visibility = if intersection_ratio >= 0.999 {
            ObservedVisibility::Visible
        } else if intersection_ratio > 0.0 {
            ObservedVisibility::PartiallyVisible
        } else {
            ObservedVisibility::Hidden
        };
        let entry = ObservedEntry {
            bounds,
            size: bounds.size,
            border_box: bounds,
            content_box: bounds,
            logical_size: bounds.size,
            visible: intersection_ratio > 0.0,
            visibility,
            intersection_ratio,
            viewport,
        };
        let key = match id {
            Some(global) => format!(
                "{}@{}",
                self.id_hint
                    .as_ref()
                    .map_or("observed".to_string(), |hint| hint.to_string()),
                global
                    .iter()
                    .map(|part| part.to_string())
                    .collect::<Vec<_>>()
                    .join("/")
            ),
            None => self
                .id_hint
                .as_ref()
                .map_or_else(|| "observed-root".to_string(), |hint| hint.to_string()),
        };
        let generation = crate::lifecycle::current_generation();
        let (resize_changed, visibility_changed) = OBSERVER_REGISTRY.with(|registry| {
            let mut registry = registry.borrow_mut();
            let previous = registry.0.get(&key).map(|(entry, _)| *entry);
            let size_differs = |a: Pixels, b: Pixels| (f32::from(a) - f32::from(b)).abs() > 1.0;
            let resize = previous.is_none_or(|prev| {
                size_differs(entry.size.width, prev.size.width)
                    || size_differs(entry.size.height, prev.size.height)
            });
            let visibility = previous.is_none_or(|prev| prev.visibility != entry.visibility);
            let is_new = !registry.0.contains_key(&key);
            registry.0.insert(key.clone(), (entry, generation));
            if is_new {
                registry.1.push_back(key);
                while registry.0.len() > OBSERVER_REGISTRY_CAP {
                    match registry.1.pop_front() {
                        Some(evict) => {
                            registry.0.remove(&evict);
                        }
                        None => break,
                    }
                }
            }
            (resize, visibility)
        });
        let mut fired = false;
        if resize_changed {
            if let Some(handler) = &self.on_resize {
                let handler = handler.clone();
                handler(&entry, window, cx);
                fired = true;
            }
        }
        if visibility_changed {
            if let Some(handler) = &self.on_visibility {
                let handler = handler.clone();
                handler(&entry, window, cx);
                fired = true;
            }
        }
        if fired {
            crate::motion::request_frame_coalesced(window);
        }
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}

impl IntoElement for Observed {
    type Element = Observed;

    fn into_element(self) -> Observed {
        self
    }
}

/// Condition evaluated against a [`StyleScope`] snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScopeCondition {
    /// Always applies.
    Always,
    /// The scope subtree is hovered.
    Hover,
    /// The scope's focus handle (if provided) is focused.
    Focus,
    /// A descendant of the scope (via its focus handle's group)
    /// is focused.
    FocusWithin,
    /// Owner-supplied checked state.
    Checked,
    /// Owner-supplied selected state.
    Selected,
    /// Owner-supplied open state.
    Open,
    /// Owner-supplied disabled state.
    Disabled,
    /// Owner-supplied invalid state.
    Invalid,
    /// Owner-supplied loading state.
    Loading,
    /// Data attribute equals a value.
    DataEquals(&'static str, &'static str),
    /// Data attribute is present.
    DataPresent(&'static str),
    /// Both conditions match.
    And(Box<ScopeCondition>, Box<ScopeCondition>),
    /// Either condition matches.
    Or(Box<ScopeCondition>, Box<ScopeCondition>),
    /// The inner condition does not match.
    Not(Box<ScopeCondition>),
    /// A peer element published under `id` is in `state`.
    Peer {
        /// Peer registry id (see [`publish_peer_state`]).
        id: &'static str,
        /// Required peer state.
        state: PeerState,
    },
    /// First child (1-based position 1).
    FirstChild,
    /// Last child.
    LastChild,
    /// Only child.
    OnlyChild,
    /// Odd-positioned child (1-based).
    OddChild,
    /// Even-positioned child (1-based).
    EvenChild,
    /// Child at 1-based position `n`.
    NthChild(usize),
    /// Child matching `An+B` (1-based; exists k ≥ 0 with
    /// `a·k + b = position`).
    NthChildAnB {
        /// Step.
        a: i32,
        /// Offset.
        b: i32,
    },
}

impl ScopeCondition {
    /// Logical AND combinator.
    #[must_use]
    pub fn and(self, other: ScopeCondition) -> ScopeCondition {
        ScopeCondition::And(Box::new(self), Box::new(other))
    }

    /// Logical OR combinator.
    #[must_use]
    pub fn or(self, other: ScopeCondition) -> ScopeCondition {
        ScopeCondition::Or(Box::new(self), Box::new(other))
    }

    /// Logical NOT.
    #[must_use]
    pub fn not(self) -> ScopeCondition {
        ScopeCondition::Not(Box::new(self))
    }

    fn collect_peer_ids<'a>(&'a self, out: &mut Vec<&'a str>) {
        match self {
            ScopeCondition::And(a, b) | ScopeCondition::Or(a, b) => {
                a.collect_peer_ids(out);
                b.collect_peer_ids(out);
            }
            ScopeCondition::Not(inner) => inner.collect_peer_ids(out),
            ScopeCondition::Peer { id, .. } => {
                if !out.contains(id) {
                    out.push(id);
                }
            }
            _ => {}
        }
    }
}

/// A single peer state (for [`ScopeCondition::Peer`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PeerState {
    /// Peer hovered.
    Hover,
    /// Peer focused.
    Focus,
    /// Peer focus-visible.
    FocusVisible,
    /// Peer checked.
    Checked,
    /// Peer selected.
    Selected,
    /// Peer open.
    Open,
    /// Peer disabled.
    Disabled,
    /// Peer invalid.
    Invalid,
    /// Peer loading.
    Loading,
    /// Peer indeterminate (tri-state).
    Indeterminate,
}

/// Published peer state snapshot (see [`publish_peer_state`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PeerSnapshot {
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
    /// Open.
    pub open: bool,
    /// Disabled.
    pub disabled: bool,
    /// Invalid.
    pub invalid: bool,
    /// Loading.
    pub loading: bool,
    /// Indeterminate (tri-state mid).
    pub indeterminate: bool,
}

impl PeerSnapshot {
    fn matches(self, state: PeerState) -> bool {
        match state {
            PeerState::Hover => self.hovered,
            PeerState::Focus => self.focused,
            PeerState::FocusVisible => self.focus_visible,
            PeerState::Checked => self.checked,
            PeerState::Selected => self.selected,
            PeerState::Open => self.open,
            PeerState::Disabled => self.disabled,
            PeerState::Invalid => self.invalid,
            PeerState::Loading => self.loading,
            PeerState::Indeterminate => self.indeterminate,
        }
    }

    /// Builder-style setter for `hovered`.
    #[must_use]
    pub const fn hovered(mut self, value: bool) -> PeerSnapshot {
        self.hovered = value;
        self
    }

    /// Builder-style setter for `focused`.
    #[must_use]
    pub const fn focused(mut self, value: bool) -> PeerSnapshot {
        self.focused = value;
        self
    }

    /// Builder-style setter for `checked`.
    #[must_use]
    pub const fn checked(mut self, value: bool) -> PeerSnapshot {
        self.checked = value;
        self
    }

    /// Builder-style setter for `selected`.
    #[must_use]
    pub const fn selected(mut self, value: bool) -> PeerSnapshot {
        self.selected = value;
        self
    }

    /// Builder-style setter for `open`.
    #[must_use]
    pub const fn open(mut self, value: bool) -> PeerSnapshot {
        self.open = value;
        self
    }

    /// Builder-style setter for `disabled`.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> PeerSnapshot {
        self.disabled = value;
        self
    }

    /// Builder-style setter for `invalid`.
    #[must_use]
    pub const fn invalid(mut self, value: bool) -> PeerSnapshot {
        self.invalid = value;
        self
    }

    /// Builder-style setter for `loading`.
    #[must_use]
    pub const fn loading(mut self, value: bool) -> PeerSnapshot {
        self.loading = value;
        self
    }
}

const PEER_REGISTRY_CAP: usize = 256;

thread_local! {
    static PEER_REGISTRY: RefCell<(
        HashMap<String, (PeerSnapshot, u64)>,
        std::collections::VecDeque<String>,
    )> = RefCell::new((HashMap::new(), std::collections::VecDeque::new()));
}

/// Lifecycle sweep: drop peer entries neither published nor
/// looked up within the last frame generation (their scopes
/// stopped rendering). Mounted scopes look their peers up
/// every frame, so live peers are never evicted; the FIFO cap
/// remains as a backstop.
pub(crate) fn sweep_peers(generation: u64) {
    PEER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let (map, order) = &mut *registry;
        map.retain(|_, (_, gen_val)| generation.saturating_sub(*gen_val) <= 1);
        order.retain(|k| map.contains_key(k));
    });
}

/// Publish (or replace) the state of a peer element under `id`
/// for [`ScopeCondition::Peer`] resolution. Publishers should
/// call this on state changes (hover/focus/check events) and
/// [`clear_peer_state`] on unmount. Bounded registry.
pub fn publish_peer_state(window: &Window, id: &str, snapshot: PeerSnapshot) {
    let key = format!("{:?}:{id}", window.window_handle().window_id());
    let generation = crate::lifecycle::current_generation();
    let changed = PEER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let is_new = !registry.0.contains_key(&key);
        let changed = registry
            .0
            .get(&key)
            .map(|(existing, _)| *existing != snapshot)
            .unwrap_or(true);
        registry.0.insert(key, (snapshot, generation));
        if is_new {
            registry.1.push_back({
                let key = format!("{:?}:{id}", window.window_handle().window_id());
                key
            });
            while registry.0.len() > PEER_REGISTRY_CAP {
                match registry.1.pop_front() {
                    Some(evict) => {
                        registry.0.remove(&evict);
                    }
                    None => break,
                }
            }
        }
        changed
    });
    // Conditional invalidation: a changed peer snapshot
    // schedules one coalesced frame so dependent scopes
    // re-evaluate promptly (no polling; unchanged publishes
    // schedule nothing).
    if changed {
        crate::motion::request_frame_coalesced(window);
    }
}

/// Clear a peer's published state (unmount cleanup).
pub fn clear_peer_state(window: &Window, id: &str) {
    let key = format!("{:?}:{id}", window.window_handle().window_id());
    PEER_REGISTRY.with(|registry| {
        registry.borrow_mut().0.remove(&key);
    });
}

fn lookup_peer_state(window: &Window, id: &str) -> Option<PeerSnapshot> {
    let key = format!("{:?}:{id}", window.window_handle().window_id());
    let generation = crate::lifecycle::current_generation();
    PEER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        // Touch: a scope evaluating this peer each frame keeps
        // the entry alive across lifecycle sweeps.
        match registry.0.get_mut(&key) {
            Some((snapshot, gen_val)) => {
                *gen_val = generation;
                Some(*snapshot)
            }
            None => None,
        }
    })
}

/// Current published peer snapshot, if any.
#[must_use]
pub fn peer_state(window: &Window, id: &str) -> Option<PeerSnapshot> {
    lookup_peer_state(window, id)
}

/// Mutate a peer's published snapshot in place (creating it when
/// absent), preserving sibling fields — the automatic-publishing
/// entry point for standard components.
pub fn update_peer_state(window: &Window, id: &str, update: impl FnOnce(&mut PeerSnapshot)) {
    let key = format!("{:?}:{id}", window.window_handle().window_id());
    let generation = crate::lifecycle::current_generation();
    let changed = PEER_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        let is_new = !registry.0.contains_key(&key);
        let before = registry.0.get(&key).map(|(snapshot, _)| *snapshot);
        let entry = registry
            .0
            .entry(key.clone())
            .or_insert((PeerSnapshot::default(), generation));
        update(&mut entry.0);
        entry.1 = generation;
        let changed = before != Some(entry.0);
        if is_new {
            registry.1.push_back(key);
            while registry.0.len() > PEER_REGISTRY_CAP {
                match registry.1.pop_front() {
                    Some(evict) => {
                        registry.0.remove(&evict);
                    }
                    None => break,
                }
            }
        }
        changed
    });
    if changed {
        crate::motion::request_frame_coalesced(window);
    }
}

fn update_peer_hover(window: &Window, id: &str, hovered: bool) {
    update_peer_state(window, id, |peer| {
        peer.hovered = hovered;
    });
}

/// Runtime snapshot a [`ScopeCondition`] matches against.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ScopeSnapshot {
    /// Scope hovered.
    pub hovered: bool,
    /// Scope focus handle focused.
    pub focused: bool,
    /// Checked state supplied by the owner.
    pub checked: bool,
    /// Selected state supplied by the owner.
    pub selected: bool,
    /// Open state supplied by the owner.
    pub open: bool,
    /// Disabled state supplied by the owner.
    pub disabled: bool,
    /// Invalid state supplied by the owner.
    pub invalid: bool,
    /// Loading state supplied by the owner.
    pub loading: bool,
    /// A descendant (focus group) is focused.
    pub focus_within: bool,
    /// 0-based structural index within the parent, if supplied.
    pub index: Option<usize>,
    /// Sibling count for structural selectors, if supplied.
    pub sibling_count: Option<usize>,
    /// Resolved peer snapshots for `Peer` conditions in scope.
    pub peers: Vec<(String, PeerSnapshot)>,
    /// Data attributes supplied by the owner.
    pub data: Vec<(String, String)>,
}

impl ScopeCondition {
    /// Whether this condition matches `snapshot`.
    #[must_use]
    pub fn matches(&self, snapshot: &ScopeSnapshot) -> bool {
        match self {
            ScopeCondition::Always => true,
            ScopeCondition::Hover => snapshot.hovered,
            ScopeCondition::Focus => snapshot.focused,
            ScopeCondition::Checked => snapshot.checked,
            ScopeCondition::Selected => snapshot.selected,
            ScopeCondition::Open => snapshot.open,
            ScopeCondition::Disabled => snapshot.disabled,
            ScopeCondition::Invalid => snapshot.invalid,
            ScopeCondition::FocusWithin => snapshot.focus_within,
            ScopeCondition::Loading => snapshot.loading,
            ScopeCondition::DataEquals(key, value) => {
                snapshot.data.iter().any(|(k, v)| k == key && v == value)
            }
            ScopeCondition::DataPresent(key) => snapshot.data.iter().any(|(k, _)| k == key),
            ScopeCondition::And(a, b) => a.matches(snapshot) && b.matches(snapshot),
            ScopeCondition::Or(a, b) => a.matches(snapshot) || b.matches(snapshot),
            ScopeCondition::Not(inner) => !inner.matches(snapshot),
            ScopeCondition::Peer { id, state } => snapshot
                .peers
                .iter()
                .find(|(peer_id, _)| peer_id == id)
                .is_some_and(|(_, peer)| peer.matches(*state)),
            ScopeCondition::FirstChild => snapshot.index == Some(0),
            ScopeCondition::LastChild => {
                snapshot.index.is_some()
                    && snapshot.sibling_count.is_some()
                    && snapshot.index.unwrap() + 1 == snapshot.sibling_count.unwrap()
            }
            ScopeCondition::OnlyChild => snapshot.sibling_count == Some(1),
            ScopeCondition::OddChild => snapshot.index.is_some_and(|ix| ix % 2 == 0),
            ScopeCondition::EvenChild => snapshot.index.is_some_and(|ix| ix % 2 == 1),
            ScopeCondition::NthChild(n) => snapshot.index.is_some_and(|ix| ix + 1 == *n),
            ScopeCondition::NthChildAnB { a, b } => snapshot.index.is_some_and(|ix| {
                let position = (ix + 1) as i32;
                if *a == 0 {
                    position == *b
                } else {
                    let k = position - *b;
                    k % *a == 0 && k / *a >= 0
                }
            }),
        }
    }
}

const SCOPE_REGISTRY_CAP: usize = 256;

thread_local! {
    static SCOPE_HOVER: RefCell<(HashMap<String, bool>, std::collections::VecDeque<String>)> =
        RefCell::new((HashMap::new(), std::collections::VecDeque::new()));
}

fn scope_key(window: &Window, id: &str) -> String {
    format!("{:?}:{id}", window.window_handle().window_id())
}

fn set_scope_hover(key: String, hovered: bool) {
    SCOPE_HOVER.with(|registry| {
        let mut registry = registry.borrow_mut();
        let is_new = !registry.0.contains_key(&key);
        registry.0.insert(key.clone(), hovered);
        if is_new {
            registry.1.push_back(key);
            while registry.0.len() > SCOPE_REGISTRY_CAP {
                match registry.1.pop_front() {
                    Some(evict) => {
                        registry.0.remove(&evict);
                    }
                    None => break,
                }
            }
        }
    });
}

fn scope_hovered(key: &str) -> bool {
    SCOPE_HOVER.with(|registry| registry.borrow().0.get(key).copied().unwrap_or(false))
}

/// Parent/group conditional styling: styles applied to the scope
/// root when conditions match. Hover is tracked live (pointer
/// over the subtree); focus uses the optional handle; checked/
/// selected/open/disabled/invalid and data attributes are
/// owner-supplied values re-read every frame (the owner rebuilds
/// the scope when they change). Sibling ("peer") styling is not
/// provided — compose scopes explicitly instead.
pub struct StyleScope {
    id: String,
    child: Option<AnyElement>,
    theme: Option<Theme>,
    base: Style,
    rules: Vec<(ScopeCondition, Style)>,
    data: Vec<(String, String)>,
    checked: bool,
    selected: bool,
    open: bool,
    disabled: bool,
    invalid: bool,
    loading: bool,
    index: Option<usize>,
    sibling_count: Option<usize>,
    focus_handle: Option<FocusHandle>,
}

impl StyleScope {
    /// New scope with a stable registry id.
    #[must_use]
    pub fn new(id: impl Into<String>) -> StyleScope {
        StyleScope {
            id: id.into(),
            child: None,
            theme: None,
            base: Style::new(),
            rules: Vec::new(),
            data: Vec::new(),
            checked: false,
            selected: false,
            open: false,
            disabled: false,
            invalid: false,
            loading: false,
            index: None,
            sibling_count: None,
            focus_handle: None,
        }
    }

    /// Scoped child content.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> StyleScope {
        self.child = Some(child.into_any_element());
        self
    }

    /// Explicit theme for resolving rule styles.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> StyleScope {
        self.theme = Some(theme);
        self
    }

    /// Unconditional base style for the scope root.
    #[must_use]
    pub fn style(mut self, style: Style) -> StyleScope {
        self.base = self.base.merge(style);
        self
    }

    /// Apply a named style preset: its base style becomes the
    /// scope base (merged), and every typed condition rule
    /// (from `[styles.<name>.conditions.*]` TOML or
    /// programmatic `StylePreset::condition`) is appended in
    /// preset order.
    #[must_use]
    pub fn preset(mut self, preset: &crate::config::StylePreset) -> StyleScope {
        self.base = self.base.merge(preset.style);
        for (condition, style) in &preset.conditions {
            self.rules.push((condition.clone(), *style));
        }
        self
    }

    /// Add a conditional style (later rules win per field).
    #[must_use]
    pub fn when(mut self, condition: ScopeCondition, style: Style) -> StyleScope {
        self.rules.push((condition, style));
        self
    }

    /// Hover style shorthand.
    #[must_use]
    pub fn hover_style(self, style: Style) -> StyleScope {
        self.when(ScopeCondition::Hover, style)
    }

    /// Focus style shorthand (needs [`StyleScope::focus_handle`]).
    #[must_use]
    pub fn focus_style(self, style: Style) -> StyleScope {
        self.when(ScopeCondition::Focus, style)
    }

    /// Focus handle read for the `Focus` condition.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> StyleScope {
        self.focus_handle = Some(handle);
        self
    }

    /// Data attribute for `DataEquals`/`DataPresent` conditions.
    #[must_use]
    pub fn data(mut self, key: impl Into<String>, value: impl Into<String>) -> StyleScope {
        self.data.push((key.into(), value.into()));
        self
    }

    /// Owner-supplied checked state.
    #[must_use]
    pub const fn checked(mut self, value: bool) -> StyleScope {
        self.checked = value;
        self
    }

    /// Owner-supplied selected state.
    #[must_use]
    pub const fn selected(mut self, value: bool) -> StyleScope {
        self.selected = value;
        self
    }

    /// Owner-supplied open state.
    #[must_use]
    pub const fn open(mut self, value: bool) -> StyleScope {
        self.open = value;
        self
    }

    /// Owner-supplied disabled state.
    #[must_use]
    pub const fn disabled(mut self, value: bool) -> StyleScope {
        self.disabled = value;
        self
    }

    /// Owner-supplied invalid state.
    #[must_use]
    pub const fn invalid(mut self, value: bool) -> StyleScope {
        self.invalid = value;
        self
    }

    /// Owner-supplied loading state.
    #[must_use]
    pub const fn loading(mut self, value: bool) -> StyleScope {
        self.loading = value;
        self
    }

    /// Structural position (0-based index + sibling count) for
    /// First/Last/Odd/Even/Nth conditions.
    #[must_use]
    pub const fn at(mut self, index: usize, sibling_count: usize) -> StyleScope {
        self.index = Some(index);
        self.sibling_count = Some(sibling_count);
        self
    }

    /// Structural index (0-based) without a known sibling count.
    #[must_use]
    pub const fn index(mut self, index: usize) -> StyleScope {
        self.index = Some(index);
        self
    }

    /// Sibling count for structural selectors.
    #[must_use]
    pub const fn sibling_count(mut self, count: usize) -> StyleScope {
        self.sibling_count = Some(count);
        self
    }

    /// Peer-state style shorthand (see [`ScopeCondition::Peer`]).
    #[must_use]
    pub fn when_peer(self, peer_id: &'static str, state: PeerState, style: Style) -> StyleScope {
        self.when(ScopeCondition::Peer { id: peer_id, state }, style)
    }
}

struct ScopedStyleElement {
    id: String,
    child: Option<AnyElement>,
    theme: Option<Theme>,
    base: Style,
    rules: Vec<(ScopeCondition, Style)>,
    snapshot: ScopeSnapshot,
    focus_handle: Option<FocusHandle>,
}

impl IntoElement for ScopedStyleElement {
    type Element = ScopedStyleElement;

    fn into_element(self) -> ScopedStyleElement {
        self
    }
}

impl Element for ScopedStyleElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<gpui::ElementId> {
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
        let mut snapshot = self.snapshot.clone();
        snapshot.hovered = scope_hovered(&scope_key(window, &self.id));
        snapshot.focused = self
            .focus_handle
            .as_ref()
            .is_some_and(|handle| handle.is_focused(window));
        snapshot.focus_within = self
            .focus_handle
            .as_ref()
            .is_some_and(|handle| handle.within_focused(window, cx));
        // Resolve peer states referenced by this scope's rules
        // (skipped entirely when no rule references a peer).
        {
            fn has_peer(condition: &ScopeCondition) -> bool {
                match condition {
                    ScopeCondition::Peer { .. } => true,
                    ScopeCondition::And(a, b) | ScopeCondition::Or(a, b) => {
                        has_peer(a) || has_peer(b)
                    }
                    ScopeCondition::Not(inner) => has_peer(inner),
                    _ => false,
                }
            }
            if self.rules.iter().any(|(condition, _)| has_peer(condition)) {
                let mut peer_ids: Vec<&str> = Vec::new();
                for (condition, _) in &self.rules {
                    condition.collect_peer_ids(&mut peer_ids);
                }
                snapshot.peers = peer_ids
                    .iter()
                    .filter_map(|id| {
                        lookup_peer_state(window, id).map(|state| (id.to_string(), state))
                    })
                    .collect();
            }
        }
        let mut merged = self.base;
        for (condition, style) in &self.rules {
            if condition.matches(&snapshot) {
                merged = merged.merge(*style);
            }
        }
        let theme = resolve_theme(self.theme.clone());
        let refinement = merged.to_refinement(&theme);
        let mut style = GpuiStyle::default();
        style.refine(&refinement);
        match &mut self.child {
            Some(child) => {
                let child_layout = child.request_layout(window, cx);
                (window.request_layout(style, [child_layout], cx), ())
            }
            None => (window.request_layout(style, [], cx), ()),
        }
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = &mut self.child {
            child.paint(window, cx);
        }
    }
}

impl IntoElement for StyleScope {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let snapshot = ScopeSnapshot {
            hovered: false,
            focused: false,
            checked: self.checked,
            selected: self.selected,
            open: self.open,
            disabled: self.disabled,
            invalid: self.invalid,
            loading: self.loading,
            focus_within: false,
            index: self.index,
            sibling_count: self.sibling_count,
            peers: Vec::new(),
            data: self.data.clone(),
        };
        let inner = ScopedStyleElement {
            id: self.id.clone(),
            child: self.child,
            theme: self.theme,
            base: self.base,
            rules: self.rules,
            snapshot,
            focus_handle: self.focus_handle,
        };
        let scope_id = self.id.clone();
        <gpui::Div as InteractiveElement>::id(
            gpui::div().child(inner),
            gpui::ElementId::Name(format!("plainui-style-scope-{scope_id}").into()),
        )
        .on_hover(move |hovered, window, cx| {
            set_scope_hover(scope_key(window, &scope_id), *hovered);
            // Scopes also publish themselves as peers under their
            // id (hover bit merged into any existing peer state).
            update_peer_hover(window, &scope_id, *hovered);
            crate::motion::request_frame_coalesced(window);
            let _ = cx;
        })
        .into_any_element()
    }
}

/// Convenience: a plain div used as a named query container root
/// (prefer `Container::query_container` in the layout module).
#[must_use]
pub fn query_container_div(
    name: impl Into<String>,
    id_hint: Option<gpui::ElementId>,
    child: impl IntoElement,
) -> ContainerMeasure {
    ContainerMeasure::new(name, id_hint, child.into_any_element())
}
