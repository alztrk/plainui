//! state (split from `tooltip.rs`; see the parent module docs).

use crate::overlay::{
    DEFAULT_OVERLAY_GAP, OverlayConfig, OverlayFrame, OverlayMode, OverlayPlacement,
    compute_overlay,
};
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, Bounds, ContentMask, Display, Div, Element, ElementId, FocusHandle,
    GlobalElementId, InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement,
    Pixels, Point, Position, Stateful, Style, Styled, Task, Window, div, point, px,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::bubble::*;
use super::component::*;
use super::element::*;
use super::layer::*;
use super::spec::*;
use super::tests::*;
use super::wrap::*;
use super::*;

/// Lifecycle sweep (frame-generation callback): drop tooltip
/// registry entries whose triggers stopped rendering.
pub(crate) fn sweep_tooltips(generation: u64) {
    SHARED_REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        registry.retain(|_, shared| generation.saturating_sub(shared.borrow().generation) <= 1);
        SHARED_ORDER.with(|order| {
            order.borrow_mut().retain(|k| registry.contains_key(k));
        });
    });
    HOVER_CELLS.with(|cells| {
        let mut cells = cells.borrow_mut();
        HOVER_GEN.with(|gens| {
            let mut gens = gens.borrow_mut();
            gens.retain(|id, last| generation.saturating_sub(*last) <= 1 && cells.contains_key(id));
            cells.retain(|id, _| gens.contains_key(id));
        });
        HOVER_ORDER.with(|order| {
            order.borrow_mut().retain(|k| cells.contains_key(k));
        });
    });
}

pub(super) fn shared_for(id: &Option<ElementId>) -> Rc<RefCell<TooltipShared>> {
    match id {
        Some(id) => SHARED_REGISTRY.with(|registry| {
            let mut registry = registry.borrow_mut();
            if let Some(shared) = registry.get(id) {
                shared.borrow_mut().generation = crate::lifecycle::current_generation();
            }
            if !registry.contains_key(id) {
                if registry.len() >= TOOLTIP_REGISTRY_CAP {
                    SHARED_ORDER.with(|order| {
                        if let Some(evict) = order.borrow_mut().pop_front() {
                            registry.remove(&evict);
                        }
                    });
                }
                registry.insert(id.clone(), Rc::new(RefCell::new(TooltipShared::default())));
                SHARED_ORDER.with(|order| order.borrow_mut().push_back(id.clone()));
            }
            registry
                .get(id)
                .cloned()
                .unwrap_or_else(|| Rc::new(RefCell::new(TooltipShared::default())))
        }),
        None => Rc::new(RefCell::new(TooltipShared::default())),
    }
}

pub(super) fn hover_cell_for(id: &ElementId) -> Rc<Cell<bool>> {
    HOVER_GEN.with(|gens| {
        gens.borrow_mut()
            .insert(id.clone(), crate::lifecycle::current_generation());
    });
    HOVER_CELLS.with(|cells| {
        let mut cells = cells.borrow_mut();
        if !cells.contains_key(id) {
            if cells.len() >= TOOLTIP_REGISTRY_CAP {
                HOVER_ORDER.with(|order| {
                    if let Some(evict) = order.borrow_mut().pop_front() {
                        cells.remove(&evict);
                    }
                });
            }
            cells.insert(id.clone(), Rc::new(Cell::new(false)));
            HOVER_ORDER.with(|order| order.borrow_mut().push_back(id.clone()));
        }
        cells
            .get(id)
            .cloned()
            .unwrap_or_else(|| Rc::new(Cell::new(false)))
    })
}
