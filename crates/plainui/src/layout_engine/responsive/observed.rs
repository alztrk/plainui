//! observed (split from `responsive.rs`; see the parent module docs).

use crate::style::Style;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, Bounds, Element, FocusHandle, GlobalElementId, InspectorElementId,
    InteractiveElement, IntoElement, LayoutId, ParentElement, Pixels, Refineable, Size,
    StatefulInteractiveElement, Style as GpuiStyle, Window,
};
use std::cell::RefCell;
use std::collections::HashMap;

use super::conditions::*;
use super::registry::*;
use super::scope_peer::*;
use super::wrapper::*;
use super::*;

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

pub(super) const OBSERVER_REGISTRY_CAP: usize = 512;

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
    pub(super) child: AnyElement,
    pub(super) id_hint: Option<gpui::ElementId>,
    pub(super) on_resize: Option<ObservedHandler>,
    pub(super) on_visibility: Option<ObservedHandler>,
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
