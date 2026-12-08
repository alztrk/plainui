//! registry (split from `responsive.rs`; see the parent module docs).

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
use super::observed::*;
use super::scope_peer::*;
use super::wrapper::*;
use super::*;

#[derive(Clone)]
pub(super) struct ContainerEntry {
    pub(super) name: String,
    pub(super) path: Vec<gpui::ElementId>,
    pub(super) size: Size<Pixels>,
    pub(super) prev_size: Size<Pixels>,
    /// Last publish frame generation (lifecycle sweep drops
    /// entries unseen since before the previous frame).
    pub(super) last_seen_gen: u64,
}

/// Hard cap on published container entries (lifecycle hygiene):
/// stale paths from unmounted containers are evicted FIFO once the
/// cap is exceeded, so dynamic UIs with churning ids cannot grow
/// the registry without bound. Eviction only affects containers
/// that never publish again (live containers re-publish every
/// frame and refresh their queue position on change).
pub(super) const CONTAINER_REGISTRY_CAP: usize = 512;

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

pub(super) use crate::lifecycle::path_key;

pub(super) fn publish_container(name: &str, path: &[gpui::ElementId], size: Size<Pixels>) -> bool {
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
pub(super) fn lookup_container(name: &str, own_path: &[gpui::ElementId]) -> Option<Size<Pixels>> {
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
