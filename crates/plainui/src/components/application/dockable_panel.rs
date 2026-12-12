//! DockablePanel: panel chrome — a title bar (title, pin and
//! close actions), a content slot, and an optional resize-edge
//! drag on the panel's inner edge.
//!
//! Without `.dock(..)` the legacy layout is preserved exactly:
//! title bar on top, resize strip on the right edge. With
//! `.dock(edge)` ([`EdgeSide`], reused from the overlay layer)
//! the title bar moves to the docked edge side — top/bottom
//! keep a horizontal title row (border on the outer side),
//! left/right get a vertical title strip — the content fills
//! the remaining space, and the resize strip (when enabled)
//! sits on the inner edge only: bottom for a top-docked panel,
//! top for bottom, right for left, left for right. Docking
//! *placement/size* stays app-owned as before; this only
//! arranges the chrome and reports resize deltas.
//!
//! Docking *placement* (which edge/area a panel docks into, and
//! the resulting size/position) stays app-owned: this component
//! renders chrome and reports intents (`on_close`,
//! `on_pinned_change`, `on_resize_delta`) through callbacks.
//! The resize drag mirrors the slider/resizable-panel pattern
//! (GPUI drag session + `crate::pointer_capture` ownership);
//! the app owns the resulting width and clamps it (the drawer's
//! `DragSpec` min/max live in overlay-land and are not reused
//! here, since a docked panel's size is the caller's layout
//! decision).
//!
//! Icons: close defaults to the core `X` icon and pin to the
//! core `Star` icon (no pin glyph exists in the core set yet);
//! both can be overridden with `.close_icon(..)` / `.pin_icon(..)`.
//!
//! Floating mode (`.floating(true)`): the panel is absolutely
//! positioned over its parent's content at `.float_position(..)`
//! (top-left, logical px; a [`DockablePanelHandle`] wins over
//! the builder value when present) and its title bar drags it
//! (GPUI drag session + `crate::pointer_capture`, mirroring
//! `ResizablePanel`). Floating takes precedence over `.dock(..)`
//! for chrome (legacy top title bar); the dock side is retained
//! for persistence/restoration. Parent size is unknown in the
//! build pass, so drag clamping is honest only against
//! caller-supplied `.float_bounds((w, h))` (logical px of the
//! area the panel must stay inside): with bounds + `.float_size`
//! the panel is kept fully inside; with bounds alone only its
//! top-left corner is clamped inside; without bounds positions
//! are unclamped (non-finite components sanitize to 0). The
//! fully-inside size is measured > none too: a float drag's
//! `DragMoveEvent.bounds` (vendor `gpui` `elements/div.rs`:
//! bounds of the element receiving `on_drag_move` — here the
//! floating root itself) supplies the panel size when
//! `.float_size` is unset (precedence for every explicit
//! override: explicit > measured > none; `.float_bounds`
//! itself has no measured source — it is a parent-area size,
//! not this panel's). Place
//! the panel inside a sized, relative container div.
//! `.persist_dock(..)` / `.persist_dock_bound(..)` save dock
//! side + floating flag + float position (see
//! `layout_persistence`): at float drag end, and once at render
//! when builders change the state versus the binding's cache.
//!
//! Nested splits compose as ordinary content — any panel can
//! host a `SplitPanel`/`ResizablePanel` (and vice versa):
//!
//! ```rust,ignore
//! DockablePanel::new("tools")
//!     .title("Tools")
//!     .content(
//!         SplitPanel::new("tools-split").ratio(0.35)
//!             .first(sidebar_element)
//!             .second(resizable_element),
//!     )
//! ```
//!
//! [`DockLayout`] composes left/right/top/bottom/center zones
//! around such panels (div composition only; by default zone
//! sizing stays app-owned: side zones take their content's
//! natural size, the center zone flexes). Zones accept *any*
//! element — another `DockLayout`, a `SplitPanel`, a
//! `ResizablePanel`, a `DockablePanel`, a `Sidebar` — with no
//! special casing. The opt-in `.left_width(..)` /
//! `.right_width(..)` / `.top_height(..)` / `.bottom_height(..)`
//! builders pin a side zone to a fixed logical-px size instead
//! of its natural size (exact size, no clamping: the caller
//! owns overflow behaviour in small containers). There are no
//! zone resize handles: dynamic resizing is composition — put
//! a `ResizablePanel` in a zone, or rebuild `DockLayout` with
//! a new fixed size from your own drag state
//! (`DockablePanel::on_resize_delta` / `ResizablePanel` drags).
//!
//! ## Dock drop targets + preview zones
//!
//! A floating panel can be dropped onto a registered dock
//! area. The mechanism is deliberately small and honest
//! about what the build pass cannot know:
//!
//! * [`dock_zone_at`] is a pure function: given an area
//!   (`gpui::Bounds<Pixels>`, e.g. a `DragMoveEvent.bounds`
//!   captured by the owner) and a point, it returns the
//!   [`DockZone`] (`Left`/`Right`/`Top`/`Bottom` edge strips
//!   of [`DOCK_ZONE_FRACTION`], else `Center`) and the preview
//!   rect for that zone ([`dock_preview_rect`]). Points
//!   outside the area, or empty/non-finite areas, yield
//!   `None`. Edge strips win in corner overlap (left/right
//!   before top/bottom).
//! * [`DockPreview`] / [`DockDropZone`] render that rect as an
//!   absolutely positioned translucent highlight. Absolute
//!   positioning is relative to the nearest positioned
//!   ancestor, so place them inside a full-size relative
//!   container whose origin matches the bounds' coordinate
//!   space (window coordinates, for event positions).
//! * A [`DockDropTargets`] shared registry
//!   (`Rc<RefCell<Vec<DockDropTarget>>>`, created by
//!   [`new_dock_drop_targets`]) holds named areas.
//!   `DockLayout::dock_drop_targets(..)` +
//!   `DockLayout::drop_target(bounds)` upserts the layout's
//!   own entry (`zone: Center`, meaning "subdivide with
//!   [`dock_zone_at`] at drop time") on every render;
//!   owners may also push specific entries (a fixed zone
//!   area with `zone: Left`, …) via
//!   [`upsert_dock_drop_target`]. Resolution is
//!   innermost-wins: among registered areas containing the
//!   point, the smallest-area entry wins (ties keep the
//!   earliest registration), so nested layouts resolve to
//!   the inner one. Bounds precedence is
//!   **explicit > measured > none**: `.drop_target(bounds)`
//!   (explicit, caller-supplied window coordinates) still
//!   wins when set; otherwise a `DockLayout` with
//!   `.dock_drop_targets(..)` (or `.handle(..)`) auto-
//!   measures its laid-out bounds every paint via an
//!   invisible full-size paint element (the
//!   `RatingBoundsPaint`/`SliderPaint` bounds-sink pattern)
//!   and upserts that single entry in place — no caller
//!   sync after resizes. Measured bounds exist only after
//!   the first paint, so a drop before any frame resolves
//!   against nothing (honest `None`).
//! * A floating `DockablePanel` with `.dock_drop_targets(..)`
//!   resolves the drop at its existing float-drag mouse-up
//!   (the pointer position of that event): on a hit it
//!   invokes `.on_dock_drop(..)` with the [`DockZone`] and,
//!   with `.persist_dock*` set, saves `floating: false` +
//!   `dock: zone.edge_side()` (`None` for `Center`) exactly
//!   once instead of the floating save; on a miss the
//!   floating save is unchanged. The panel itself is
//!   stateless — the handler (and the persist binding's
//!   cache, which `persist_dock_bound` loads from) is what
//!   makes the next rebuild actually docked; rebuild with
//!   `.floating(false).dock(zone.edge_side()..)` (or rely on
//!   the binding) or the panel stays floating visually.
//!   Non-floating panels never resolve drops: they are
//!   docked by being placed in a `DockLayout` zone.
//!
//! [`DockLayoutHandle`] is the optional shared state owner:
//! `DockLayout::handle(..)` registers the layout's (explicit
//! or measured) bounds into it, and
//! `DockablePanel::dock_handle(..)` makes the panel read its
//! dock side / floating flag / float position from the model
//! at build when an entry exists (**model wins over props**;
//! a panel with no entry yet is seeded from its props), and
//! update the model at float-drag end (docked on a drop hit,
//! floating on a miss — a drop also resolves against the
//! handle's registered layout bounds when no
//! [`DockDropTargets`] registry is set, smallest area wins).
//! Ownership = state, placement = composition: elements
//! cannot teleport in GPUI's builder model, so after a drop
//! the *owner* still rebuilds with the panel placed in the
//! target `DockLayout` zone; the model then agrees with the
//! chrome (title-strip side) the panel renders. A panel's
//! model key is its [`ElementId`] `Display` form (the plain
//! name for `DockablePanel::new("tools")`). Persist the model
//! via [`DockLayoutHandle::persist`] /
//! [`DockLayoutHandle::persist_bound`] (backed by
//! [`super::layout_persistence::save_layout_docks`]) and
//! reload with [`DockLayoutHandle::restore`] /
//! [`DockLayoutHandle::restore_bound`].
//!
//! Layout serialization for many panels at once lives in
//! [`super::layout_persistence`] (`save_layout_docks` /
//! `load_layout_docks` / `LayoutDocksPersistence`); the
//! singular `.persist_dock(..)` behaviour above is
//! unchanged.

use super::layout_persistence::{
    DockLayoutState, LayoutDockPersistence, LayoutDocksPersistence, save_layout_docks,
};
use crate::app::persistence::{PersistStore, PersistenceError};
use crate::components::actions::button::IconButton;
use crate::components::overlay_layer::EdgeSide;
use crate::icons::Icon;
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, AppContext, Bounds, CursorStyle, DragMoveEvent, Element as GpuiElement,
    ElementId, GlobalElementId, Hsla, InspectorElementId, InteractiveElement, IntoElement,
    LayoutId, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Pixels, Point, Render,
    StatefulInteractiveElement, Styled, Window, div, px, relative,
};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Close handler (no payload; the app removes the panel).
pub type DockCloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
/// Pin-state handler receiving the new pinned value.
pub type DockPinHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Resize handler receiving the pointer displacement from
/// drag start along the resize axis in logical px (x for a
/// vertical strip — legacy/`Left`/`Right` docks; y for a
/// horizontal strip — `Top`/`Bottom` docks). Sign/clamping
/// interpretation per dock edge is app-owned sizing.
pub type DockResizeHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;
/// Float-position handler receiving the new top-left position
/// (logical px) during a title-bar float drag.
pub type DockFloatHandler = Rc<dyn Fn((f32, f32), &mut Window, &mut App) + 'static>;
/// Dock-drop handler receiving the zone a floating panel was
/// dropped onto (see module docs).
pub type DockDropHandler = Rc<dyn Fn(DockZone, &mut Window, &mut App) + 'static>;

/// Fraction of an area's width/height each edge drop zone
/// occupies in [`dock_zone_at`] (and therefore the preview
/// rect size from [`dock_preview_rect`]). The remainder is
/// `Center`.
pub const DOCK_ZONE_FRACTION: f32 = 0.25;

/// A dock area subdivision: which part of an area a drop
/// (or a [`DockDropTarget`] registration) targets.
/// `Center` has no edge side — docking there means the
/// panel fills/undocks (`DockLayoutState.dock == None`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DockZone {
    /// Left edge strip/stacked area.
    Left,
    /// Right edge strip/stacked area.
    Right,
    /// Top edge strip/area.
    Top,
    /// Bottom edge strip/area.
    Bottom,
    /// Middle area (the default).
    #[default]
    Center,
}

impl DockZone {
    /// The [`EdgeSide`] this zone docks to, or `None` for
    /// `Center` (undocked/fill).
    #[must_use]
    pub const fn edge_side(self) -> Option<EdgeSide> {
        match self {
            DockZone::Left => Some(EdgeSide::Left),
            DockZone::Right => Some(EdgeSide::Right),
            DockZone::Top => Some(EdgeSide::Top),
            DockZone::Bottom => Some(EdgeSide::Bottom),
            DockZone::Center => None,
        }
    }

    /// The zone for a docked edge side.
    #[must_use]
    pub const fn from_edge_side(edge: EdgeSide) -> DockZone {
        match edge {
            EdgeSide::Left => DockZone::Left,
            EdgeSide::Right => DockZone::Right,
            EdgeSide::Top => DockZone::Top,
            EdgeSide::Bottom => DockZone::Bottom,
        }
    }

    /// Machine name (`"left"|"right"|"top"|"bottom"|"center"`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            DockZone::Left => "left",
            DockZone::Right => "right",
            DockZone::Top => "top",
            DockZone::Bottom => "bottom",
            DockZone::Center => "center",
        }
    }

    /// Parse a machine name (case-insensitive; surrounding
    /// whitespace tolerated).
    #[must_use]
    pub fn from_name(name: &str) -> Option<DockZone> {
        Some(match name.trim().to_lowercase().as_str() {
            "left" => DockZone::Left,
            "right" => DockZone::Right,
            "top" => DockZone::Top,
            "bottom" => DockZone::Bottom,
            "center" => DockZone::Center,
            _ => return None,
        })
    }
}

fn bounds_from_xywh(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
    Bounds {
        origin: Point { x: px(x), y: px(y) },
        size: gpui::Size {
            width: px(width),
            height: px(height),
        },
    }
}

/// The preview rect a drop into `zone` highlights within
/// `bounds`: the full edge strip for edge zones
/// ([`DOCK_ZONE_FRACTION`] of the area), the whole area for
/// `Center`. Pure arithmetic — degenerate bounds simply
/// produce degenerate rects.
#[must_use]
pub fn dock_preview_rect(bounds: Bounds<Pixels>, zone: DockZone) -> Bounds<Pixels> {
    let (x, y) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let strip_w = w * DOCK_ZONE_FRACTION;
    let strip_h = h * DOCK_ZONE_FRACTION;
    match zone {
        DockZone::Left => bounds_from_xywh(x, y, strip_w, h),
        DockZone::Right => bounds_from_xywh(x + w - strip_w, y, strip_w, h),
        DockZone::Top => bounds_from_xywh(x, y, w, strip_h),
        DockZone::Bottom => bounds_from_xywh(x, y + h - strip_h, w, strip_h),
        DockZone::Center => bounds,
    }
}

/// Which [`DockZone`] of `bounds` contains `point`, plus that
/// zone's preview rect (see [`dock_preview_rect`]). Returns
/// `None` when the point is outside `bounds`, when the area
/// is empty, or when any coordinate is non-finite. This is
/// the pure core behind [`DockDropZone`] and registered dock
/// drops: feed it a `DragMoveEvent.bounds` and
/// `DragMoveEvent.event.position` (or any window-coordinate
/// bounds/point pair) during an external drag.
#[must_use]
pub fn dock_zone_at(
    bounds: Bounds<Pixels>,
    point: Point<Pixels>,
) -> Option<(DockZone, Bounds<Pixels>)> {
    let (left, top) = (f32::from(bounds.origin.x), f32::from(bounds.origin.y));
    let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
    let (px_x, px_y) = (f32::from(point.x), f32::from(point.y));
    if !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
        return None;
    }
    if !bounds.contains(&point) {
        return None;
    }
    let rel_x = (px_x - left) / w;
    let rel_y = (px_y - top) / h;
    if !rel_x.is_finite() || !rel_y.is_finite() {
        return None;
    }
    let zone = if rel_x < DOCK_ZONE_FRACTION {
        DockZone::Left
    } else if rel_x > 1.0 - DOCK_ZONE_FRACTION {
        DockZone::Right
    } else if rel_y < DOCK_ZONE_FRACTION {
        DockZone::Top
    } else if rel_y > 1.0 - DOCK_ZONE_FRACTION {
        DockZone::Bottom
    } else {
        DockZone::Center
    };
    Some((zone, dock_preview_rect(bounds, zone)))
}

/// One registered dock drop area: a named `bounds` and the
/// zone drops inside it target. `zone: Center` means
/// "subdivide this area with [`dock_zone_at`]'s edge strips
/// at drop time" (what `DockLayout::drop_target(..)`
/// registers); any other zone is a fixed-zone area whose
/// whole bounds is the preview rect.
#[derive(Clone, Debug, PartialEq)]
pub struct DockDropTarget {
    /// Registration id (upsert/replace key; also reported to
    /// owners debugging registrations).
    pub id: String,
    /// Area bounds in window coordinates (explicit/caller-
    /// supplied, or measured by `DockLayout` paint; see
    /// module docs for the coordinate-space contract).
    pub bounds: Bounds<Pixels>,
    /// Zone this area targets (`Center` = subdivide).
    pub zone: DockZone,
}

impl DockDropTarget {
    /// New registration for `bounds` targeting `zone`.
    #[must_use]
    pub fn new(id: impl Into<String>, bounds: Bounds<Pixels>, zone: DockZone) -> DockDropTarget {
        DockDropTarget {
            id: id.into(),
            bounds,
            zone,
        }
    }
}

/// Shared dock drop registry: the `Rc<RefCell<..>>` cell
/// handed to `DockLayout::dock_drop_targets(..)` /
/// `DockablePanel::dock_drop_targets(..)` (`Rc` cells are
/// the handle pattern used throughout this module).
pub type DockDropTargets = Rc<RefCell<Vec<DockDropTarget>>>;

/// New empty [`DockDropTargets`] registry.
#[must_use]
pub fn new_dock_drop_targets() -> DockDropTargets {
    Rc::new(RefCell::new(Vec::new()))
}

/// Insert `target`, replacing any existing entry with the
/// same id in place (one bounded entry per id; registration
/// order is preserved across re-renders and breaks
/// smallest-area ties in [`dock_drop_zone_at`]).
pub fn upsert_dock_drop_target(targets: &DockDropTargets, target: DockDropTarget) {
    let mut entries = targets.borrow_mut();
    if let Some(existing) = entries.iter_mut().find(|entry| entry.id == target.id) {
        *existing = target;
    } else {
        entries.push(target);
    }
}

fn bounds_area(bounds: Bounds<Pixels>) -> f64 {
    f64::from(f32::from(bounds.size.width)) * f64::from(f32::from(bounds.size.height))
}

/// Resolve a drop `point` against a [`DockDropTargets`]
/// registry: **innermost-wins** — among registered areas
/// containing the point, the smallest-area entry wins
/// (ties keep the earliest registration), so a nested
/// `DockLayout` entry beats its parent's. Fixed-zone
/// entries report their zone with the whole area as
/// preview; a `Center` entry subdivides via
/// [`dock_zone_at`]. Returns `None` when no area contains
/// the point.
#[must_use]
pub fn dock_drop_zone_at(
    targets: &DockDropTargets,
    point: Point<Pixels>,
) -> Option<(DockZone, Bounds<Pixels>)> {
    let entries = targets.borrow();
    let mut best: Option<(f64, DockZone, Bounds<Pixels>)> = None;
    for entry in entries.iter() {
        let hit = if entry.zone == DockZone::Center {
            dock_zone_at(entry.bounds, point)
        } else if entry.bounds.contains(&point) {
            Some((entry.zone, entry.bounds))
        } else {
            None
        };
        if let Some((zone, preview)) = hit {
            let area = bounds_area(entry.bounds);
            if best
                .as_ref()
                .is_none_or(|(best_area, _, _)| area < *best_area)
            {
                best = Some((area, zone, preview));
            }
        }
    }
    best.map(|(_, zone, preview)| (zone, preview))
}

/// Shared uncontrolled float position for floating panels
/// (mirrors `ResizablePanelHandle`): title-bar drags write it,
/// renders read it in preference to `.float_position(..)`.
#[derive(Clone, Debug)]
pub struct DockablePanelHandle(pub Rc<Cell<(f32, f32)>>);

impl DockablePanelHandle {
    /// New handle at `position` (top-left, logical px).
    #[must_use]
    pub fn new(position: (f32, f32)) -> DockablePanelHandle {
        DockablePanelHandle(Rc::new(Cell::new(sanitize_position(position))))
    }

    /// Current position.
    #[must_use]
    pub fn get(&self) -> (f32, f32) {
        self.0.get()
    }

    /// Set position (non-finite components are ignored).
    pub fn set(&self, position: (f32, f32)) {
        if position.0.is_finite() && position.1.is_finite() {
            self.0.set(position);
        }
    }
}

/// Shared dock-layout model behind [`DockLayoutHandle`]:
/// per-panel [`DockLayoutState`]s (insertion order, one entry
/// per panel id), measured/explicit `DockLayout` bounds (one
/// entry per layout id), and the latest measured floating-
/// panel bounds from drag events (one entry per panel id).
/// All collections are bounded by the number of distinct ids
/// ever registered and upserted in place.
#[derive(Clone, Debug, Default)]
pub struct DockLayoutModel {
    panels: Vec<(String, DockLayoutState)>,
    layout_bounds: Vec<(String, Bounds<Pixels>)>,
    panel_bounds: Vec<(String, Bounds<Pixels>)>,
}

fn upsert_entry<T: Clone>(entries: &mut Vec<(String, T)>, id: &str, value: T) {
    if let Some(existing) = entries.iter_mut().find(|(entry_id, _)| entry_id == id) {
        existing.1 = value;
    } else {
        entries.push((id.to_string(), value));
    }
}

/// Shared, cloneable owner of dock state (see module docs):
/// one handle handed to a `DockLayout` and its
/// `DockablePanel`s so drops/drags update one model instead
/// of round-tripping through owner rebuilds. Cheap `Rc`
/// clone, like the other handles in this module.
#[derive(Clone, Debug)]
pub struct DockLayoutHandle(pub Rc<RefCell<DockLayoutModel>>);

impl DockLayoutHandle {
    /// New empty handle.
    #[must_use]
    pub fn new() -> DockLayoutHandle {
        DockLayoutHandle(Rc::new(RefCell::new(DockLayoutModel::default())))
    }

    /// Current model state for `panel_id`, when registered.
    #[must_use]
    pub fn panel_state(&self, panel_id: &str) -> Option<DockLayoutState> {
        self.0
            .borrow()
            .panels
            .iter()
            .find(|(id, _)| id == panel_id)
            .map(|(_, state)| *state)
    }

    /// Model state for `panel_id` when present (**model wins
    /// over props**), otherwise `fallback`.
    #[must_use]
    pub fn state_for(&self, panel_id: &str, fallback: DockLayoutState) -> DockLayoutState {
        self.panel_state(panel_id).unwrap_or(fallback)
    }

    /// Register/replace one panel's state (in place; insertion
    /// order preserved).
    pub fn set_panel(&self, panel_id: impl Into<String>, state: DockLayoutState) {
        let panel_id = panel_id.into();
        upsert_entry(&mut self.0.borrow_mut().panels, &panel_id, state);
    }

    /// Zone `panel_id` currently occupies in the model:
    /// `Center` for a non-floating undocked panel, the edge
    /// zone for a docked one, `None` while floating or when
    /// the panel is unregistered.
    #[must_use]
    pub fn panel_zone(&self, panel_id: &str) -> Option<DockZone> {
        self.panel_state(panel_id).and_then(|state| {
            if state.floating {
                None
            } else {
                Some(
                    state
                        .dock
                        .map_or(DockZone::Center, DockZone::from_edge_side),
                )
            }
        })
    }

    /// Panel ids the model currently places in `zone`
    /// (insertion order; floating panels are in no zone).
    #[must_use]
    pub fn panels_in_zone(&self, zone: DockZone) -> Vec<String> {
        self.0
            .borrow()
            .panels
            .iter()
            .filter(|(_, state)| {
                !state.floating
                    && state
                        .dock
                        .map_or(DockZone::Center, DockZone::from_edge_side)
                        == zone
            })
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// All registered panel states, in registration order —
    /// the persistence snapshot shape.
    #[must_use]
    pub fn snapshot(&self) -> Vec<(String, DockLayoutState)> {
        self.0.borrow().panels.clone()
    }

    /// Replace the model panels with `entries` (later
    /// duplicates of an id win in place, keeping first
    /// position). Layout/panel bounds are retained.
    pub fn restore(&self, entries: &[(String, DockLayoutState)]) {
        let mut model = self.0.borrow_mut();
        model.panels.clear();
        for (panel_id, state) in entries {
            upsert_entry(&mut model.panels, panel_id, *state);
        }
    }

    /// Persist the current snapshot under `key` via
    /// [`save_layout_docks`] (see `layout_persistence` for
    /// the format and its panel-id restrictions).
    /// # Errors
    ///
    /// Returns the [`PersistenceError`] from [`save_layout_docks`] if the
    /// snapshot cannot be stored.
    #[allow(clippy::needless_pass_by_value)] // shared Rc store handle passed by value
    pub fn persist(
        &self,
        store: Rc<dyn PersistStore>,
        key: impl Into<String>,
    ) -> Result<(), PersistenceError> {
        save_layout_docks(&*store, &key.into(), &self.snapshot())
    }

    /// [`Self::persist`] through a retained
    /// [`LayoutDocksPersistence`] binding (dedupes repeat
    /// writes; intended for discrete commits, e.g. a dock
    /// drop — never per drag-move).
    /// # Errors
    ///
    /// Returns the [`PersistenceError`] from the binding's save if the
    /// entries cannot be stored.
    pub fn persist_bound(&self, binding: &LayoutDocksPersistence) -> Result<(), PersistenceError> {
        binding.save(self.snapshot())
    }

    /// Restore from a retained binding: resolves the binding
    /// against the current snapshot as fallback (cached
    /// binding state wins wholesale after its first load),
    /// then applies it via [`Self::restore`]. Returns the
    /// applied entries.
    #[must_use]
    pub fn restore_bound(
        &self,
        binding: &LayoutDocksPersistence,
    ) -> Vec<(String, DockLayoutState)> {
        let entries = binding.load_or(&self.snapshot());
        self.restore(&entries);
        entries
    }

    /// Register/replace a layout's bounds (explicit, or
    /// measured at paint by `DockLayout::handle(..)`).
    pub fn register_layout_bounds(&self, layout_id: impl Into<String>, bounds: Bounds<Pixels>) {
        let layout_id = layout_id.into();
        upsert_entry(&mut self.0.borrow_mut().layout_bounds, &layout_id, bounds);
    }

    /// Registered bounds for `layout_id`, when any.
    #[must_use]
    pub fn layout_bounds(&self, layout_id: &str) -> Option<Bounds<Pixels>> {
        self.0
            .borrow()
            .layout_bounds
            .iter()
            .find(|(id, _)| id == layout_id)
            .map(|(_, bounds)| *bounds)
    }

    /// All registered layout bounds, in registration order.
    #[must_use]
    pub fn layout_bounds_snapshot(&self) -> Vec<(String, Bounds<Pixels>)> {
        self.0.borrow().layout_bounds.clone()
    }

    /// Record a panel's latest measured bounds (from its
    /// float-drag `DragMoveEvent.bounds`).
    pub fn register_panel_bounds(&self, panel_id: &str, bounds: Bounds<Pixels>) {
        upsert_entry(&mut self.0.borrow_mut().panel_bounds, panel_id, bounds);
    }

    /// Latest measured bounds for `panel_id`, when recorded.
    #[must_use]
    pub fn panel_bounds(&self, panel_id: &str) -> Option<Bounds<Pixels>> {
        self.0
            .borrow()
            .panel_bounds
            .iter()
            .find(|(id, _)| id == panel_id)
            .map(|(_, bounds)| *bounds)
    }
}

impl Default for DockLayoutHandle {
    fn default() -> DockLayoutHandle {
        DockLayoutHandle::new()
    }
}

/// Resolve a drop `point` against a handle's registered
/// layout bounds (each subdivided like a `Center`
/// [`DockDropTarget`]): innermost (smallest area) wins,
/// ties keep registration order — the handle counterpart
/// of [`dock_drop_zone_at`], for layouts/panels wired with
/// `.handle(..)`/`dock_handle(..)` and no shared registry.
#[must_use]
pub fn dock_handle_drop_zone_at(
    handle: &DockLayoutHandle,
    point: Point<Pixels>,
) -> Option<(DockZone, Bounds<Pixels>)> {
    let entries = handle.0.borrow().layout_bounds.clone();
    let mut best: Option<(f64, DockZone, Bounds<Pixels>)> = None;
    for (_, bounds) in entries {
        if let Some((zone, preview)) = dock_zone_at(bounds, point) {
            let area = bounds_area(bounds);
            if best
                .as_ref()
                .is_none_or(|(best_area, _, _)| area < *best_area)
            {
                best = Some((area, zone, preview));
            }
        }
    }
    best.map(|(_, zone, preview)| (zone, preview))
}

fn sanitize_position(position: (f32, f32)) -> (f32, f32) {
    (
        if position.0.is_finite() {
            position.0
        } else {
            0.0
        },
        if position.1.is_finite() {
            position.1
        } else {
            0.0
        },
    )
}

/// Clamp a float position against caller-supplied bounds (see
/// module docs for the basis): fully-inside when the panel
/// size is known, top-left-inside otherwise.
fn clamp_float_position(
    position: (f32, f32),
    bounds: Option<(f32, f32)>,
    size: Option<(f32, f32)>,
) -> (f32, f32) {
    let (x, y) = sanitize_position(position);
    match bounds {
        Some((bounds_w, bounds_h)) => {
            let (panel_w, panel_h) = size.unwrap_or((0.0, 0.0));
            (
                x.clamp(0.0, (bounds_w - panel_w).max(0.0)),
                y.clamp(0.0, (bounds_h - panel_h).max(0.0)),
            )
        }
        None => (x, y),
    }
}

/// Float-drag end (shared by the title-bar and root mouse-up
/// handlers, which both observe the same release): resolve a
/// registered dock drop at the pointer position first — on a
/// hit, save the docked state (`floating: false`,
/// `dock: zone.edge_side()`) once and fire `on_dock_drop`;
/// on a miss keep the existing floating save. The binding
/// dedupes repeat writes.
#[allow(clippy::too_many_arguments)] // shared drag-end context mirrors the mouse handlers
fn finish_float_drag(
    persist: Option<&LayoutDockPersistence>,
    dock: Option<EdgeSide>,
    latest: (f32, f32),
    targets: Option<&DockDropTargets>,
    handler: Option<&DockDropHandler>,
    position: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
    handle: Option<&DockLayoutHandle>,
    panel_id: &str,
) {
    // Registry first (explicit + measured entries), then the
    // handle's registered layout bounds (explicit > measured
    // already held inside each `DockLayout` registration).
    let hit = targets
        .and_then(|targets| dock_drop_zone_at(targets, position))
        .or_else(|| handle.and_then(|handle| dock_handle_drop_zone_at(handle, position)));
    if let Some((zone, _preview)) = hit {
        if let Some(persist) = persist {
            let _ = persist.save(DockLayoutState {
                dock: zone.edge_side(),
                floating: false,
                float_position: latest,
            });
        }
        if let Some(handle) = handle {
            handle.set_panel(
                panel_id,
                DockLayoutState {
                    dock: zone.edge_side(),
                    floating: false,
                    float_position: latest,
                },
            );
        }
        if let Some(handler) = handler {
            handler(zone, window, cx);
        }
    } else {
        if let Some(persist) = persist {
            let _ = persist.save(DockLayoutState {
                dock,
                floating: true,
                float_position: latest,
            });
        }
        if let Some(handle) = handle {
            handle.set_panel(
                panel_id,
                DockLayoutState {
                    dock,
                    floating: true,
                    float_position: latest,
                },
            );
        }
    }
}

/// Reusable dockable panel configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DockablePanelConfig {
    /// Pinned state.
    pub pinned: Option<bool>,
    /// Show the close button (when `on_close` is set).
    pub closable: Option<bool>,
    /// Show the pin button (when `on_pinned_change` is set).
    pub pinnable: Option<bool>,
    /// Enable the resize-edge drag (legacy right edge, or the
    /// inner edge of the docked side when `dock` is set).
    pub resizable_edge: Option<bool>,
    /// Docked edge side (`None` = legacy top title bar).
    pub dock: Option<EdgeSide>,
    /// Floating mode (absolute over content).
    pub floating: Option<bool>,
    /// Float top-left position (logical px).
    pub float_position: Option<(f32, f32)>,
    /// Caller-supplied float clamp bounds (w, h; logical px).
    pub float_bounds: Option<(f32, f32)>,
    /// Floating panel size (w, h; logical px).
    pub float_size: Option<(f32, f32)>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl DockablePanelConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> DockablePanelConfig {
        DockablePanelConfig {
            pinned: None,
            closable: None,
            pinnable: None,
            resizable_edge: None,
            dock: None,
            floating: None,
            float_position: None,
            float_bounds: None,
            float_size: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set pinned.
    #[must_use]
    pub const fn pinned(mut self, value: bool) -> DockablePanelConfig {
        self.pinned = Some(value);
        self
    }

    /// Set closable.
    #[must_use]
    pub const fn closable(mut self, value: bool) -> DockablePanelConfig {
        self.closable = Some(value);
        self
    }

    /// Set pinnable.
    #[must_use]
    pub const fn pinnable(mut self, value: bool) -> DockablePanelConfig {
        self.pinnable = Some(value);
        self
    }

    /// Set resizable edge.
    #[must_use]
    pub const fn resizable_edge(mut self, value: bool) -> DockablePanelConfig {
        self.resizable_edge = Some(value);
        self
    }

    /// Set docked edge side.
    #[must_use]
    pub const fn dock(mut self, value: EdgeSide) -> DockablePanelConfig {
        self.dock = Some(value);
        self
    }

    /// Set floating mode.
    #[must_use]
    pub const fn floating(mut self, value: bool) -> DockablePanelConfig {
        self.floating = Some(value);
        self
    }

    /// Set float top-left position (logical px).
    #[must_use]
    pub const fn float_position(mut self, value: (f32, f32)) -> DockablePanelConfig {
        self.float_position = Some(value);
        self
    }

    /// Set caller-supplied float clamp bounds (w, h; logical px).
    #[must_use]
    pub const fn float_bounds(mut self, value: (f32, f32)) -> DockablePanelConfig {
        self.float_bounds = Some(value);
        self
    }

    /// Set floating panel size (w, h; logical px).
    #[must_use]
    pub const fn float_size(mut self, value: (f32, f32)) -> DockablePanelConfig {
        self.float_size = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> DockablePanelConfig {
        self.custom_variant = Some(value);
        self
    }
}

struct DockEdgeDrag;
struct DockEdgeDragGhost;

struct DockFloatDrag;
struct DockFloatDragGhost;

impl Render for DockFloatDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
    }
}

impl Render for DockEdgeDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Dockable panel chrome (title bar + content + optional resize edge).
#[allow(clippy::struct_excessive_bools)] // independent chrome flags
pub struct DockablePanel {
    id: ElementId,
    theme: Option<Theme>,
    title: Option<gpui::SharedString>,
    pinned: bool,
    closable: bool,
    pinnable: bool,
    resizable_edge: bool,
    dock: Option<EdgeSide>,
    floating: bool,
    float_position: (f32, f32),
    float_bounds: Option<(f32, f32)>,
    float_size: Option<(f32, f32)>,
    float_handle: Option<DockablePanelHandle>,
    dock_handle: Option<DockLayoutHandle>,
    dock_persist: Option<LayoutDockPersistence>,
    dock_drop_targets: Option<DockDropTargets>,
    on_dock_drop: Option<DockDropHandler>,
    on_float_change: Option<DockFloatHandler>,
    leading_slot: Option<AnyElement>,
    actions_slot: Option<AnyElement>,
    content: Option<AnyElement>,
    close_icon: Option<AnyElement>,
    pin_icon: Option<AnyElement>,
    on_close: Option<DockCloseHandler>,
    on_pinned_change: Option<DockPinHandler>,
    on_resize_delta: Option<DockResizeHandler>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for DockablePanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DockablePanel")
            .field("title", &self.title)
            .field("pinned", &self.pinned)
            .field("dock", &self.dock)
            .field("resizable_edge", &self.resizable_edge)
            .finish_non_exhaustive()
    }
}

impl DockablePanel {
    /// New dockable panel (empty content; set `.content(..)`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> DockablePanel {
        DockablePanel {
            id: id.into(),
            theme: None,
            title: None,
            pinned: false,
            closable: true,
            pinnable: true,
            resizable_edge: false,
            dock: None,
            floating: false,
            float_position: (0.0, 0.0),
            float_bounds: None,
            float_size: None,
            float_handle: None,
            dock_handle: None,
            dock_persist: None,
            dock_drop_targets: None,
            on_dock_drop: None,
            on_float_change: None,
            leading_slot: None,
            actions_slot: None,
            content: None,
            close_icon: None,
            pin_icon: None,
            on_close: None,
            on_pinned_change: None,
            on_resize_delta: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        }
    }

    /// Apply a reusable [`DockablePanelConfig`]: only set fields apply.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // builder consumes config by value by design
    pub fn config(mut self, config: DockablePanelConfig) -> DockablePanel {
        if let Some(v) = config.pinned {
            self.pinned = v;
        }
        if let Some(v) = config.closable {
            self.closable = v;
        }
        if let Some(v) = config.pinnable {
            self.pinnable = v;
        }
        if let Some(v) = config.resizable_edge {
            self.resizable_edge = v;
        }
        if let Some(v) = config.dock {
            self.dock = Some(v);
        }
        if let Some(v) = config.floating {
            self.floating = v;
        }
        if let Some(v) = config.float_position {
            self.float_position = sanitize_position(v);
        }
        if let Some(v) = config.float_bounds {
            self.float_bounds = Some((v.0.max(0.0), v.1.max(0.0)));
        }
        if let Some(v) = config.float_size {
            self.float_size = Some((v.0.max(0.0), v.1.max(0.0)));
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> DockablePanel {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> DockablePanel {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> DockablePanel {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> DockablePanel {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> DockablePanel {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> DockablePanel {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Panel title (in the chrome title bar).
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> DockablePanel {
        self.title = Some(title.into());
        self
    }

    /// Pinned state (visual only; toggle via `on_pinned_change`).
    #[must_use]
    pub fn pinned(mut self, pinned: bool) -> DockablePanel {
        self.pinned = pinned;
        self
    }

    /// Whether the close button is shown (when `on_close` is set).
    #[must_use]
    pub fn closable(mut self, closable: bool) -> DockablePanel {
        self.closable = closable;
        self
    }

    /// Whether the pin button is shown (when `on_pinned_change` is set).
    #[must_use]
    pub fn pinnable(mut self, pinnable: bool) -> DockablePanel {
        self.pinnable = pinnable;
        self
    }

    /// Docked edge side: title bar on that side, content in the
    /// remaining space, resize strip (when `resizable_edge`) on
    /// the inner edge only. Without this call the legacy layout
    /// (title bar on top, resize strip on the right) is kept.
    /// Close/pin semantics are unchanged in every layout.
    #[must_use]
    pub fn dock(mut self, edge: EdgeSide) -> DockablePanel {
        self.dock = Some(edge);
        self
    }

    /// Docked edge side, when `.dock(..)` was set.
    #[must_use]
    pub fn dock_edge(&self) -> Option<EdgeSide> {
        self.dock
    }

    /// Floating mode: absolutely positioned over the parent's
    /// content at the float position (see module docs).
    /// Takes precedence over `.dock(..)` for chrome; the dock
    /// side is retained for persistence/restoration.
    #[must_use]
    pub fn floating(mut self, floating: bool) -> DockablePanel {
        self.floating = floating;
        self
    }

    /// Float top-left position in logical px (absolute over
    /// the parent's content). A [`DockablePanelHandle`] set via
    /// [`Self::float_handle`] wins over this value at render.
    #[must_use]
    pub fn float_position(mut self, position: (f32, f32)) -> DockablePanel {
        self.float_position = sanitize_position(position);
        self
    }

    /// Caller-supplied float clamp bounds `(w, h)` in logical
    /// px: the area (from the parent's top-left) the floating
    /// panel must stay inside. Parent size is unknown in the
    /// build pass, so this is the honest basis for clamping
    /// (see module docs). Without it, float positions are
    /// unclamped during drags.
    #[must_use]
    pub fn float_bounds(mut self, bounds: (f32, f32)) -> DockablePanel {
        self.float_bounds = Some((bounds.0.max(0.0), bounds.1.max(0.0)));
        self
    }

    /// Floating panel size `(w, h)` in logical px. With
    /// [`Self::float_bounds`] it keeps the panel fully inside
    /// the bounds; without it the floating root keeps its
    /// container size (`size_full` fallback).
    #[must_use]
    pub fn float_size(mut self, size: (f32, f32)) -> DockablePanel {
        self.float_size = Some((size.0.max(0.0), size.1.max(0.0)));
        self
    }

    /// Shared uncontrolled float position (mirrors
    /// `ResizablePanel::uncontrolled`): title-bar drags write
    /// it and renders read it in preference to
    /// [`Self::float_position`].
    #[must_use]
    pub fn float_handle(mut self, handle: DockablePanelHandle) -> DockablePanel {
        self.float_handle = Some(handle);
        self
    }

    /// Shared dock-state owner (see [`DockLayoutHandle`] and
    /// the module docs): at build, a model entry for this
    /// panel (keyed by its id's `Display` form) wins over
    /// `.dock(..)` / `.floating(..)` / `.float_position(..)`
    /// (a [`DockablePanelHandle`] is synced to the model
    /// position); with no entry the panel seeds the model
    /// from its props. At float-drag end the model is updated
    /// (docked on a drop hit — resolved against
    /// [`Self::dock_drop_targets`] first, then the handle's
    /// registered layout bounds — floating on a miss), and
    /// during drag moves it tracks the position and the
    /// measured panel bounds. Placement stays composition:
    /// rebuild the panel inside the target zone after a drop.
    #[must_use]
    pub fn dock_handle(mut self, handle: DockLayoutHandle) -> DockablePanel {
        self.dock_handle = Some(handle);
        self
    }

    /// Persist dock side + floating flag + float position in
    /// `store` under `key`.
    ///
    /// Loads synchronously at this builder call (stored state
    /// wins over `.dock(..)` / `.floating(..)` /
    /// `.float_position(..)` — call after those builders; the
    /// handle, when present, is set to the loaded position).
    /// Saves: once at float drag end (mouse-up after a
    /// title-bar drag; drag moves only track in memory), and
    /// once at render when builder-driven state (a changed
    /// `.dock(..)` / `.floating(..)` / `.float_position(..)`)
    /// differs from the binding's cached value — deduped in
    /// the binding, so unchanged rebuilds cost no write. This
    /// one-shot form builds a fresh binding per call: for
    /// per-frame rebuilds retain a [`LayoutDockPersistence`]
    /// and use [`Self::persist_dock_bound`] instead.
    #[must_use]
    pub fn persist_dock(
        self,
        store: Rc<dyn PersistStore>,
        key: impl Into<String>,
    ) -> DockablePanel {
        self.persist_dock_bound(LayoutDockPersistence::new(store, key))
    }

    /// [`Self::persist_dock`] with a caller-retained binding
    /// (see [`super::layout_persistence`]). The binding's
    /// cached state wins over the current dock/floating/
    /// position builders once it has loaded, been tracked
    /// during a float drag, or been saved.
    #[must_use]
    pub fn persist_dock_bound(mut self, persist: LayoutDockPersistence) -> DockablePanel {
        let current = DockLayoutState {
            dock: self.dock,
            floating: self.floating,
            float_position: self
                .float_handle
                .as_ref()
                .map_or(self.float_position, DockablePanelHandle::get),
        };
        let loaded = persist.load_or(current);
        self.dock = loaded.dock;
        self.floating = loaded.floating;
        self.float_position = loaded.float_position;
        if let Some(handle) = &self.float_handle {
            handle.set(loaded.float_position);
        }
        self.dock_persist = Some(persist);
        self
    }

    /// Last persistence save error from the bound dock
    /// persistence, when the most recent save failed (also
    /// retained on the binding itself).
    #[must_use]
    pub fn persist_last_error(&self) -> Option<String> {
        self.dock_persist
            .as_ref()
            .and_then(LayoutDockPersistence::last_error)
    }

    /// Float-change handler receiving the new top-left
    /// position (logical px) on every title-bar drag move
    /// (controlled callers rebuild with `.float_position(..)`;
    /// uncontrolled callers read the [`DockablePanelHandle`]).
    #[must_use]
    pub fn on_float_change(
        mut self,
        handler: impl Fn((f32, f32), &mut Window, &mut App) + 'static,
    ) -> DockablePanel {
        self.on_float_change = Some(Rc::new(handler));
        self
    }

    /// Shared dock drop registry (see module docs): with
    /// [`Self::on_dock_drop`] set, a floating title-bar drag
    /// ending over a registered area resolves the drop zone
    /// at drag end. Registration bounds are caller-supplied
    /// window coordinates — this panel cannot discover other
    /// panels' on-screen rects in the build pass.
    #[must_use]
    pub fn dock_drop_targets(mut self, targets: DockDropTargets) -> DockablePanel {
        self.dock_drop_targets = Some(targets);
        self
    }

    /// Dock-drop handler receiving the [`DockZone`] a
    /// floating drag ended over (resolved against
    /// [`Self::dock_drop_targets`], then the
    /// [`Self::dock_handle`] layout bounds when set, at the
    /// float-drag mouse-up pointer position). Fires once per drag, only
    /// on a hit. The panel is stateless: rebuild with
    /// `.floating(false)` + `.dock(zone.edge_side())` (for
    /// edge zones) to actually dock — with `.persist_dock*`
    /// set, the docked state (`floating: false`,
    /// `dock: zone.edge_side()`) is also saved once at the
    /// drop, and the binding's cache makes the next
    /// `persist_dock_bound` load it back.
    #[must_use]
    pub fn on_dock_drop(
        mut self,
        handler: impl Fn(DockZone, &mut Window, &mut App) + 'static,
    ) -> DockablePanel {
        self.on_dock_drop = Some(Rc::new(handler));
        self
    }

    /// Enable the resize-edge drag (see module docs): the
    /// legacy right edge, or the inner edge of the docked side.
    #[must_use]
    pub fn resizable_edge(mut self, resizable: bool) -> DockablePanel {
        self.resizable_edge = resizable;
        self
    }

    /// Leading slot in the title bar (before the title).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> DockablePanel {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Extra actions slot in the title bar (before pin/close).
    #[must_use]
    pub fn actions(mut self, element: impl IntoElement) -> DockablePanel {
        self.actions_slot = Some(element.into_any_element());
        self
    }

    /// Content slot (below the title bar, fills the panel).
    #[must_use]
    pub fn content(mut self, element: impl IntoElement) -> DockablePanel {
        self.content = Some(element.into_any_element());
        self
    }

    /// Override the close-button icon (default core `X`).
    #[must_use]
    pub fn close_icon(mut self, element: impl IntoElement) -> DockablePanel {
        self.close_icon = Some(element.into_any_element());
        self
    }

    /// Override the pin-button icon (default core `Star`).
    #[must_use]
    pub fn pin_icon(mut self, element: impl IntoElement) -> DockablePanel {
        self.pin_icon = Some(element.into_any_element());
        self
    }

    /// Close handler; its presence (with `closable`) shows the
    /// close button.
    #[must_use]
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> DockablePanel {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Pin-toggle handler receiving the new pinned value; its
    /// presence (with `pinnable`) shows the pin button.
    #[must_use]
    pub fn on_pinned_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> DockablePanel {
        self.on_pinned_change = Some(Rc::new(handler));
        self
    }

    /// Resize handler receiving the pointer displacement from
    /// drag start along the resize axis in logical px during a
    /// resize-edge drag (app-owned sizing/clamping/sign).
    #[must_use]
    pub fn on_resize_delta(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> DockablePanel {
        self.on_resize_delta = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for DockablePanel {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // dock layout assembly + wiring in one pass
    fn into_element(mut self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let comp_theme = self.theme.clone();
        let comp_id = self.id.clone();
        let icon_px = tokens.control_height(ControlSize::Sm);
        let panel_key = format!("{}", self.id);

        // DockLayoutHandle model wins over props at build
        // (see `dock_handle(..)`); an unregistered panel
        // seeds the model from its current props.
        if let Some(handle) = &self.dock_handle {
            let prop_position = self
                .float_handle
                .as_ref()
                .map_or(self.float_position, DockablePanelHandle::get);
            match handle.panel_state(&panel_key) {
                Some(state) => {
                    self.dock = state.dock;
                    self.floating = state.floating;
                    self.float_position = sanitize_position(state.float_position);
                    if let Some(float_handle) = &self.float_handle {
                        float_handle.set(self.float_position);
                    }
                }
                None => handle.set_panel(
                    panel_key.clone(),
                    DockLayoutState {
                        dock: self.dock,
                        floating: self.floating,
                        float_position: prop_position,
                    },
                ),
            }
        }

        let floating = self.floating;
        let raw_dock = self.dock;
        let start_float_position = self
            .float_handle
            .as_ref()
            .map_or(self.float_position, DockablePanelHandle::get);
        let render_pos =
            clamp_float_position(start_float_position, self.float_bounds, self.float_size);
        // Render-time save for builder-driven state changes
        // (dock side / floating / position differing from the
        // binding cache); float drags save at drag end instead
        // (moves only `track`). Deduped in the binding.
        if let Some(persist) = &self.dock_persist {
            let state = DockLayoutState {
                dock: raw_dock,
                floating,
                float_position: render_pos,
            };
            if persist.current().is_some_and(|current| current != state) {
                let _ = persist.save(state);
            }
        }
        // Floating takes precedence over dock for chrome; the
        // dock side is retained above for persistence.
        let dock_side = if floating { None } else { raw_dock };
        // Resize strip orientation: vertical strip (x-axis drag)
        // for the legacy layout and Left/Right docks; horizontal
        // strip (y-axis drag) for Top/Bottom docks.
        let resize_vertical = !matches!(dock_side, Some(EdgeSide::Top | EdgeSide::Bottom));
        let mut title_bar = div()
            .flex()
            .items_center()
            .gap(tokens.spacing(2.0))
            .border_color(colors.get(SemanticColor::Border))
            .bg(if self.pinned {
                colors.get(SemanticColor::Muted)
            } else {
                colors.get(SemanticColor::Surface)
            });
        title_bar = match dock_side {
            Some(EdgeSide::Bottom) => title_bar
                .flex_row()
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(1.0))
                .border_t_1(),
            Some(EdgeSide::Left) => title_bar
                .flex_col()
                .py(tokens.spacing(2.0))
                .px(tokens.spacing(1.0))
                .border_r_1(),
            Some(EdgeSide::Right) => title_bar
                .flex_col()
                .py(tokens.spacing(2.0))
                .px(tokens.spacing(1.0))
                .border_l_1(),
            // Legacy layout and Top dock: horizontal row, border below.
            _ => title_bar
                .flex_row()
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(1.0))
                .border_b_1(),
        };
        if let Some(leading) = self.leading_slot.take() {
            title_bar = title_bar.child(div().flex().items_center().child(leading));
        }
        if let Some(title) = &self.title {
            title_bar = title_bar.child(
                div()
                    .flex_1()
                    .typography_token(tokens, TextSize::Sm, Weight::SemiBold, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::Foreground)
                    .child(title.clone()),
            );
        } else {
            title_bar = title_bar.child(div().flex_1());
        }
        if let Some(actions) = self.actions_slot.take() {
            title_bar = title_bar.child(div().flex().items_center().child(actions));
        }
        if self.pinnable
            && let Some(pin_handler) = self.on_pinned_change.clone()
        {
            let next_pinned = !self.pinned;
            let pin_element = match self.pin_icon.take() {
                Some(icon) => icon,
                None => Icon::Star.size(f32::from(icon_px) * 0.6).into_any_element(),
            };
            title_bar = title_bar.child(
                IconButton::new((comp_id.clone(), "pin"), pin_element)
                    .theme(resolve_theme(comp_theme.clone()))
                    .accessible_label("Toggle pin")
                    .on_click(move |_event, window, cx| {
                        pin_handler(next_pinned, window, cx);
                    }),
            );
        }
        if self.closable
            && let Some(close_handler) = self.on_close.clone()
        {
            let close_element = match self.close_icon.take() {
                Some(icon) => icon,
                None => Icon::X.size(f32::from(icon_px) * 0.6).into_any_element(),
            };
            title_bar = title_bar.child(
                IconButton::new((comp_id.clone(), "close"), close_element)
                    .theme(resolve_theme(comp_theme.clone()))
                    .accessible_label("Close panel")
                    .on_click(move |_event, window, cx| {
                        close_handler(window, cx);
                    }),
            );
        }

        // Floating title-bar drag state (Rc cells, mirroring
        // ResizablePanel): mouse start, float start, latest.
        let float_mouse_start: Rc<Cell<Option<(f32, f32)>>> = Rc::new(Cell::new(None));
        let float_start_pos: Rc<Cell<(f32, f32)>> = Rc::new(Cell::new(render_pos));
        let latest_float_pos: Rc<Cell<(f32, f32)>> = Rc::new(Cell::new(render_pos));
        let title_bar_el: AnyElement = if floating {
            let float_owner = format!("dockable-panel-float:{comp_id:?}");
            let down_mouse = float_mouse_start.clone();
            let down_start = float_start_pos.clone();
            let down_latest = latest_float_pos.clone();
            let down_owner = float_owner.clone();
            let up_mouse = float_mouse_start.clone();
            let up_latest = latest_float_pos.clone();
            let up_owner = float_owner.clone();
            let up_persist = self.dock_persist.clone();
            let up_dock = raw_dock;
            let up_targets = self.dock_drop_targets.clone();
            let up_drop_handler = self.on_dock_drop.clone();
            let up_handle = self.dock_handle.clone();
            let up_panel_key = panel_key.clone();
            div()
                .id((comp_id.clone(), "title-bar"))
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, _cx| {
                        down_mouse.set(Some((
                            f32::from(event.position.x),
                            f32::from(event.position.y),
                        )));
                        down_start.set(down_latest.get());
                        crate::pointer_capture::acquire(window, down_owner.clone(), |_w, _cx| {});
                    },
                )
                .on_drag(DockFloatDrag, |_value, _offset, _window, cx| {
                    cx.new(|_cx| DockFloatDragGhost)
                })
                .on_mouse_up(
                    MouseButton::Left,
                    move |event: &MouseUpEvent, window, cx| {
                        // Only a real title-bar drag finishes here
                        // (the root handler observes the same
                        // release; `take` makes exactly one win).
                        let was_dragging = up_mouse.take().is_some();
                        crate::pointer_capture::release(window, &up_owner);
                        if was_dragging {
                            finish_float_drag(
                                up_persist.as_ref(),
                                up_dock,
                                up_latest.get(),
                                up_targets.as_ref(),
                                up_drop_handler.as_ref(),
                                event.position,
                                window,
                                cx,
                                up_handle.as_ref(),
                                &up_panel_key,
                            );
                        }
                    },
                )
                .child(title_bar)
                .into_any_element()
        } else {
            title_bar.into_any_element()
        };

        let mut content_div = div().flex_1().min_w(px(0.0)).min_h(px(0.0));
        if let Some(content) = self.content.take() {
            content_div = content_div.child(content);
        }

        let capture_owner = format!("dockable-panel:{comp_id:?}");
        let drag_start: Rc<Cell<Option<f32>>> = Rc::new(Cell::new(None));
        let mut resize_edge: Option<gpui::Stateful<gpui::Div>> = None;
        if self.resizable_edge && self.on_resize_delta.is_some() {
            let down_owner = capture_owner.clone();
            let start_for_down = drag_start.clone();
            let mut edge = div()
                .id((comp_id.clone(), "resize-edge"))
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, _cx| {
                        let axis = if resize_vertical {
                            f32::from(event.position.x)
                        } else {
                            f32::from(event.position.y)
                        };
                        start_for_down.set(Some(axis));
                        crate::pointer_capture::acquire(window, down_owner.clone(), |_w, _cx| {});
                    },
                )
                .on_drag(DockEdgeDrag, |_value, _offset, _window, cx| {
                    cx.new(|_cx| DockEdgeDragGhost)
                })
                .on_mouse_up(MouseButton::Left, {
                    let up_owner = capture_owner.clone();
                    let start_for_up = drag_start.clone();
                    move |_event: &MouseUpEvent, window, _cx| {
                        start_for_up.set(None);
                        crate::pointer_capture::release(window, &up_owner);
                    }
                });
            edge = if resize_vertical {
                edge.w(px(6.0))
                    .h_full()
                    .cursor(CursorStyle::ResizeLeftRight)
            } else {
                edge.h(px(6.0)).w_full().cursor(CursorStyle::ResizeUpDown)
            };
            edge = edge.rounded_token(tokens, Radius::Sm);
            resize_edge = Some(edge);
        }

        let mut root = div()
            .id(comp_id.clone())
            .flex()
            .size_full()
            .bg(colors.get(SemanticColor::Surface))
            .border_1()
            .border_color(colors.get(SemanticColor::Border));
        root = match dock_side {
            // Legacy layout, preserved exactly: row of
            // [column(title, content), right resize strip].
            None => {
                let column = div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(title_bar_el)
                    .child(content_div);
                let mut body = div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h(px(0.0))
                    .child(column);
                if let Some(edge) = resize_edge {
                    body = body.child(edge);
                }
                root.flex_col().child(body)
            }
            Some(EdgeSide::Top) => {
                let mut col = root.flex_col().child(title_bar_el).child(content_div);
                if let Some(edge) = resize_edge {
                    col = col.child(edge);
                }
                col
            }
            Some(EdgeSide::Bottom) => {
                let mut col = root.flex_col();
                if let Some(edge) = resize_edge {
                    col = col.child(edge);
                }
                col.child(content_div).child(title_bar_el)
            }
            Some(EdgeSide::Left) => {
                let mut row = root.flex_row().child(title_bar_el).child(content_div);
                if let Some(edge) = resize_edge {
                    row = row.child(edge);
                }
                row
            }
            Some(EdgeSide::Right) => {
                let mut row = root.flex_row();
                if let Some(edge) = resize_edge {
                    row = row.child(edge);
                }
                row.child(content_div).child(title_bar_el)
            }
        };

        if floating {
            let move_mouse = float_mouse_start.clone();
            let move_start = float_start_pos.clone();
            let move_latest = latest_float_pos.clone();
            let move_handle = self.float_handle.clone();
            let move_persist = self.dock_persist.clone();
            let move_dock = raw_dock;
            let move_handler = self.on_float_change.clone();
            let move_bounds = self.float_bounds;
            let move_size = self.float_size;
            let move_dock_handle = self.dock_handle.clone();
            let move_panel_key = panel_key.clone();
            let up_mouse = float_mouse_start.clone();
            let up_latest = latest_float_pos.clone();
            let up_persist = self.dock_persist.clone();
            let up_dock = raw_dock;
            let up_targets = self.dock_drop_targets.clone();
            let up_drop_handler = self.on_dock_drop.clone();
            let up_handle = self.dock_handle.clone();
            let up_panel_key = panel_key.clone();
            let up_owner = format!("dockable-panel-float:{comp_id:?}");
            root = root
                .on_drag_move::<DockFloatDrag>({
                    move |event: &DragMoveEvent<DockFloatDrag>, window, cx| {
                        if let Some((start_x, start_y)) = move_mouse.get() {
                            let start_pos = move_start.get();
                            let candidate = (
                                start_pos.0 + f32::from(event.event.position.x) - start_x,
                                start_pos.1 + f32::from(event.event.position.y) - start_y,
                            );
                            // Measured > none for the panel
                            // size: `DragMoveEvent.bounds` is
                            // this floating root's own laid-out
                            // bounds (vendor div.rs); an
                            // explicit `.float_size` still wins.
                            let measured_size = {
                                let (w, h) = (
                                    f32::from(event.bounds.size.width),
                                    f32::from(event.bounds.size.height),
                                );
                                (w.is_finite() && w >= 0.0 && h.is_finite() && h >= 0.0)
                                    .then_some((w, h))
                            };
                            let clamped = clamp_float_position(
                                candidate,
                                move_bounds,
                                move_size.or(measured_size),
                            );
                            move_latest.set(clamped);
                            if let Some(handle) = &move_handle {
                                handle.set(clamped);
                            }
                            // In-memory only during the drag;
                            // written at drag end (mouse-up).
                            if let Some(persist) = &move_persist {
                                persist.track(DockLayoutState {
                                    dock: move_dock,
                                    floating: true,
                                    float_position: clamped,
                                });
                            }
                            if let Some(handle) = &move_dock_handle {
                                handle.register_panel_bounds(&move_panel_key, event.bounds);
                                handle.set_panel(
                                    &move_panel_key,
                                    DockLayoutState {
                                        dock: move_dock,
                                        floating: true,
                                        float_position: clamped,
                                    },
                                );
                            }
                            if let Some(handler) = &move_handler {
                                handler(clamped, window, cx);
                            }
                        }
                    }
                })
                .on_mouse_up(
                    MouseButton::Left,
                    move |event: &MouseUpEvent, window, cx| {
                        // Drag end (see the title-bar handler):
                        // `take` ensures exactly one of the two
                        // mouse-up observers finishes the drag.
                        let was_dragging = up_mouse.take().is_some();
                        crate::pointer_capture::release(window, &up_owner);
                        if was_dragging {
                            finish_float_drag(
                                up_persist.as_ref(),
                                up_dock,
                                up_latest.get(),
                                up_targets.as_ref(),
                                up_drop_handler.as_ref(),
                                event.position,
                                window,
                                cx,
                                up_handle.as_ref(),
                                &up_panel_key,
                            );
                        }
                    },
                )
                .absolute()
                .left(px(render_pos.0))
                .top(px(render_pos.1));
            if let Some((float_w, float_h)) = self.float_size {
                root = root.w(px(float_w)).h(px(float_h));
            }
        }

        if self.resizable_edge
            && let Some(resize_handler) = self.on_resize_delta.clone()
        {
            let drag_owner = capture_owner.clone();
            let start_for_move = drag_start.clone();
            root = root
                .on_drag_move::<DockEdgeDrag>({
                    move |event: &DragMoveEvent<DockEdgeDrag>, window, cx| {
                        if let Some(start_axis) = start_for_move.get() {
                            let axis = if resize_vertical {
                                f32::from(event.event.position.x)
                            } else {
                                f32::from(event.event.position.y)
                            };
                            resize_handler(axis - start_axis, window, cx);
                        }
                    }
                })
                .on_mouse_up(
                    MouseButton::Left,
                    move |_event: &MouseUpEvent, window, _cx| {
                        crate::pointer_capture::release(window, &drag_owner);
                    },
                );
        }

        let a11y_info = self.accessibility.clone();
        let styled = self.styles.apply_all(root, &theme, false);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, None)
    }
}

/// Translucent highlight marking where a dragged panel
/// would dock: an absolutely positioned rect (border +
/// translucent primary fill) at [`DockPreview::new`]'s
/// bounds. Place it inside a sized, relative container
/// whose origin matches the bounds' coordinate space
/// (window coordinates, for bounds taken from drag events);
/// the rect is not clamped — a rect partly outside its
/// parent paints outside it (clipped only if the parent
/// clips). Purely visual: it captures no pointer events
/// beyond GPUI defaults and changes no layout.
pub struct DockPreview {
    rect: Bounds<Pixels>,
    theme: Option<Theme>,
    opacity: f32,
}

impl std::fmt::Debug for DockPreview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DockPreview")
            .field("rect", &self.rect)
            .field("opacity", &self.opacity)
            .finish_non_exhaustive()
    }
}

impl DockPreview {
    /// Preview highlight at `rect` (window coordinates;
    /// see the struct docs for placement).
    #[must_use]
    pub fn new(rect: Bounds<Pixels>) -> DockPreview {
        DockPreview {
            rect,
            theme: None,
            opacity: 0.35,
        }
    }

    /// Preview for dropping into `zone` of `bounds` (the
    /// rect from [`dock_preview_rect`]).
    #[must_use]
    pub fn at_zone(bounds: Bounds<Pixels>, zone: DockZone) -> DockPreview {
        DockPreview::new(dock_preview_rect(bounds, zone))
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> DockPreview {
        self.theme = Some(theme);
        self
    }

    /// Fill opacity (0.0–1.0, clamped; default 0.35). The
    /// border always renders at full primary alpha.
    #[must_use]
    pub fn opacity(mut self, opacity: f32) -> DockPreview {
        self.opacity = if opacity.is_finite() {
            opacity.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }
}

impl IntoElement for DockPreview {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let primary: Hsla = theme.colors.get(SemanticColor::Primary);
        let fill = Hsla {
            a: self.opacity,
            ..primary
        };
        div()
            .absolute()
            .left(self.rect.origin.x)
            .top(self.rect.origin.y)
            .w(self.rect.size.width)
            .h(self.rect.size.height)
            .rounded_token(tokens, Radius::Sm)
            .border_1()
            .border_color(primary)
            .bg(fill)
            .into_any_element()
    }
}

/// Drop-zone visual for an in-progress external drag: given
/// the dock `bounds` and the current pointer `point`,
/// renders a [`DockPreview`] at the zone [`dock_zone_at`]
/// resolves (nothing when the point is outside the bounds).
/// Pure build-pass computation — the owner supplies the
/// moving pointer position (e.g. from `DragMoveEvent`)
/// each rebuild; this helper does not track drags itself.
pub struct DockDropZone {
    bounds: Bounds<Pixels>,
    point: Option<Point<Pixels>>,
    theme: Option<Theme>,
    opacity: f32,
}

impl std::fmt::Debug for DockDropZone {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DockDropZone")
            .field("bounds", &self.bounds)
            .finish_non_exhaustive()
    }
}

impl DockDropZone {
    /// Drop-zone helper over `bounds` (no point yet —
    /// renders nothing until [`Self::point`] is set).
    #[must_use]
    pub fn new(bounds: Bounds<Pixels>) -> DockDropZone {
        DockDropZone {
            bounds,
            point: None,
            theme: None,
            opacity: 0.35,
        }
    }

    /// Current drag pointer position in the same
    /// (window) coordinate space as the bounds.
    #[must_use]
    pub fn point(mut self, point: Point<Pixels>) -> DockDropZone {
        self.point = Some(point);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> DockDropZone {
        self.theme = Some(theme);
        self
    }

    /// Preview fill opacity (0.0–1.0, clamped; default 0.35).
    #[must_use]
    pub fn opacity(mut self, opacity: f32) -> DockDropZone {
        self.opacity = if opacity.is_finite() {
            opacity.clamp(0.0, 1.0)
        } else {
            0.0
        };
        self
    }
}

impl IntoElement for DockDropZone {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let preview = self
            .point
            .and_then(|point| dock_zone_at(self.bounds, point))
            .map(|(_zone, rect)| rect);
        match preview {
            Some(rect) => DockPreview::new(rect)
                .theme(resolve_theme(self.theme.clone()))
                .opacity(self.opacity)
                .into_any_element(),
            None => div().into_any_element(),
        }
    }
}

/// Invisible paint element recording its laid-out bounds on
/// every paint (the `RatingBoundsPaint`/`SliderPaint`
/// bounds-sink pattern): upserts them — in place, one entry
/// per layout id — into the shared drop registry and/or the
/// [`DockLayoutHandle`]. Draws nothing; hosted in an absolute
/// full-size overlay (first child, so content paints above
/// it). Explicit `.drop_target(..)` bounds disable it
/// (explicit > measured).
struct DockLayoutBoundsPaint {
    targets: Option<DockDropTargets>,
    handle: Option<DockLayoutHandle>,
    id: String,
}

impl GpuiElement for DockLayoutBoundsPaint {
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
        let (w, h) = (f32::from(bounds.size.width), f32::from(bounds.size.height));
        if !w.is_finite() || !h.is_finite() || w <= 0.0 || h <= 0.0 {
            return;
        }
        if let Some(targets) = &self.targets {
            upsert_dock_drop_target(
                targets,
                DockDropTarget::new(self.id.clone(), bounds, DockZone::Center),
            );
        }
        if let Some(handle) = &self.handle {
            handle.register_layout_bounds(self.id.clone(), bounds);
        }
    }
}

/// Zone composition for dock areas: top/bottom rows spanning
/// the width, and a middle row of left / center / right.
/// Pure div composition — by default zone sizing stays
/// app-owned: the top/bottom zones take their content's
/// natural height, the left/right zones their content's
/// natural width, and the center zone flexes to fill. Each
/// zone accepts *any* element: typically a [`DockablePanel`]
/// (docked, floating, or legacy), a `SplitPanel`/
/// `ResizablePanel`, a `Sidebar` — or another `DockLayout`
/// (nested docking is ordinary composition; a nested layout
/// simply fills its zone). `.left_width(..)` /
/// `.right_width(..)` / `.top_height(..)` / `.bottom_height(..)`
/// optionally pin a side zone to a fixed logical-px size
/// instead of its natural size (exact; overflow in small
/// containers is the caller's concern). Optionally registers
/// itself as a dock drop target (see module docs).
pub struct DockLayout {
    id: ElementId,
    left: Option<AnyElement>,
    right: Option<AnyElement>,
    top: Option<AnyElement>,
    bottom: Option<AnyElement>,
    center: Option<AnyElement>,
    left_width: Option<f32>,
    right_width: Option<f32>,
    top_height: Option<f32>,
    bottom_height: Option<f32>,
    drop_targets: Option<DockDropTargets>,
    drop_bounds: Option<Bounds<Pixels>>,
    drop_id: Option<String>,
    handle: Option<DockLayoutHandle>,
}

fn sanitize_zone_size(value: f32) -> Option<f32> {
    value.is_finite().then(|| value.max(0.0))
}

fn wrap_fixed_width(element: AnyElement, width: Option<f32>) -> AnyElement {
    match width {
        Some(width) => div()
            .w(px(width))
            .flex_none()
            .child(element)
            .into_any_element(),
        None => element,
    }
}

fn wrap_fixed_height(element: AnyElement, height: Option<f32>) -> AnyElement {
    match height {
        Some(height) => div()
            .h(px(height))
            .flex_none()
            .child(element)
            .into_any_element(),
        None => element,
    }
}

impl std::fmt::Debug for DockLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DockLayout")
            .field("left", &self.left.is_some())
            .field("right", &self.right.is_some())
            .field("top", &self.top.is_some())
            .field("bottom", &self.bottom.is_some())
            .field("center", &self.center.is_some())
            .field("left_width", &self.left_width)
            .field("right_width", &self.right_width)
            .field("top_height", &self.top_height)
            .field("bottom_height", &self.bottom_height)
            .field("drop_target", &self.drop_bounds.is_some())
            .finish_non_exhaustive()
    }
}

impl DockLayout {
    /// New empty dock layout (set zone builders).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> DockLayout {
        DockLayout {
            id: id.into(),
            left: None,
            right: None,
            top: None,
            bottom: None,
            center: None,
            left_width: None,
            right_width: None,
            top_height: None,
            bottom_height: None,
            drop_targets: None,
            drop_bounds: None,
            drop_id: None,
            handle: None,
        }
    }

    /// Left zone (middle row, before center; natural width).
    #[must_use]
    pub fn left(mut self, element: impl IntoElement) -> DockLayout {
        self.left = Some(element.into_any_element());
        self
    }

    /// Right zone (middle row, after center; natural width).
    #[must_use]
    pub fn right(mut self, element: impl IntoElement) -> DockLayout {
        self.right = Some(element.into_any_element());
        self
    }

    /// Top zone (full-width row above the middle row).
    #[must_use]
    pub fn top(mut self, element: impl IntoElement) -> DockLayout {
        self.top = Some(element.into_any_element());
        self
    }

    /// Bottom zone (full-width row below the middle row).
    #[must_use]
    pub fn bottom(mut self, element: impl IntoElement) -> DockLayout {
        self.bottom = Some(element.into_any_element());
        self
    }

    /// Center zone (flexes to fill the remaining space).
    #[must_use]
    pub fn center(mut self, element: impl IntoElement) -> DockLayout {
        self.center = Some(element.into_any_element());
        self
    }

    /// Fixed width (logical px) for the left zone instead of
    /// its natural width (non-finite values are ignored;
    /// negative values clamp to 0). Exact size: the zone does
    /// not shrink in small containers — pair with responsive
    /// rebuilds or a `ResizablePanel` zone for dynamic sizes.
    /// There is no built-in zone resize handle.
    #[must_use]
    pub fn left_width(mut self, width: f32) -> DockLayout {
        if let Some(width) = sanitize_zone_size(width) {
            self.left_width = Some(width);
        }
        self
    }

    /// Fixed width (logical px) for the right zone (see
    /// [`Self::left_width`]).
    #[must_use]
    pub fn right_width(mut self, width: f32) -> DockLayout {
        if let Some(width) = sanitize_zone_size(width) {
            self.right_width = Some(width);
        }
        self
    }

    /// Fixed height (logical px) for the top zone instead of
    /// its natural height (see [`Self::left_width`]).
    #[must_use]
    pub fn top_height(mut self, height: f32) -> DockLayout {
        if let Some(height) = sanitize_zone_size(height) {
            self.top_height = Some(height);
        }
        self
    }

    /// Fixed height (logical px) for the bottom zone (see
    /// [`Self::left_width`]).
    #[must_use]
    pub fn bottom_height(mut self, height: f32) -> DockLayout {
        if let Some(height) = sanitize_zone_size(height) {
            self.bottom_height = Some(height);
        }
        self
    }

    /// Shared dock drop registry this layout registers into
    /// (see module docs). Alone it enables auto-measured
    /// bounds; pair with [`Self::drop_target`] for an
    /// explicit override (explicit > measured).
    #[must_use]
    pub fn dock_drop_targets(mut self, targets: DockDropTargets) -> DockLayout {
        self.drop_targets = Some(targets);
        self
    }

    /// This layout's drop-target bounds (window coordinates,
    /// captured by the owner): an explicit override that
    /// **wins over measured bounds** (explicit > measured >
    /// none). Registered at render under
    /// [`Self::drop_target_id`] (default: this layout's id)
    /// with `zone: Center` (subdivided by [`dock_zone_at`]
    /// at drop time), and into [`Self::handle`] when set.
    /// Omit it (with `.dock_drop_targets(..)` or `.handle(..)`
    /// set) to auto-measure instead — see module docs.
    #[must_use]
    pub fn drop_target(mut self, bounds: Bounds<Pixels>) -> DockLayout {
        self.drop_bounds = Some(bounds);
        self
    }

    /// Shared dock-state owner (see [`DockLayoutHandle`]):
    /// this layout registers its bounds into the handle —
    /// explicit bounds at build, otherwise measured bounds
    /// at paint (auto-measurement needs no
    /// [`Self::dock_drop_targets`] pairing). Nested layouts
    /// with distinct ids register independently.
    #[must_use]
    pub fn handle(mut self, handle: DockLayoutHandle) -> DockLayout {
        self.handle = Some(handle);
        self
    }

    fn registry_id(&self) -> String {
        self.drop_id
            .clone()
            .unwrap_or_else(|| format!("{:?}", self.id))
    }

    /// Registration id for [`Self::drop_target`] (default:
    /// the layout's [`ElementId`] debug form).
    #[must_use]
    pub fn drop_target_id(mut self, id: impl Into<String>) -> DockLayout {
        self.drop_id = Some(id.into());
        self
    }
}

impl IntoElement for DockLayout {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        // Bounds precedence: explicit > measured > none.
        // Explicit bounds register at build (upsert by id, in
        // place; zone `Center` — subdivided at drop time) and
        // disable measurement. Without them, a registry-only
        // or handle-only layout auto-measures at paint (see
        // `DockLayoutBoundsPaint`): one bounded entry per
        // layout id, replaced in place each frame.
        let registry_id = self.registry_id();
        let explicit = self.drop_bounds;
        if let Some(bounds) = explicit {
            if let Some(targets) = &self.drop_targets {
                upsert_dock_drop_target(
                    targets,
                    DockDropTarget::new(registry_id.clone(), bounds, DockZone::Center),
                );
            }
            if let Some(handle) = &self.handle {
                handle.register_layout_bounds(registry_id.clone(), bounds);
            }
        }
        let measure = explicit.is_none() && (self.drop_targets.is_some() || self.handle.is_some());
        let measure_targets = self.drop_targets.clone();
        let measure_handle = self.handle.clone();
        let mut middle = div().flex().flex_row().flex_1().min_h(px(0.0));
        if let Some(left) = self.left.take() {
            middle = middle.child(wrap_fixed_width(left, self.left_width));
        }
        let mut center = div().flex().flex_1().min_w(px(0.0)).min_h(px(0.0));
        if let Some(center_el) = self.center.take() {
            center = center.child(center_el);
        }
        middle = middle.child(center);
        if let Some(right) = self.right.take() {
            middle = middle.child(wrap_fixed_width(right, self.right_width));
        }
        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0));
        if measure {
            // The overlay anchors to this root; zones'
            // absolutely-positioned descendants (e.g. floating
            // panels) already expect a positioned ancestor, and
            // a nearer relative container inside a zone is
            // unaffected.
            root = root.relative();
            root = root.child(div().absolute().left_0().top_0().w_full().h_full().child(
                DockLayoutBoundsPaint {
                    targets: measure_targets,
                    handle: measure_handle,
                    id: registry_id,
                },
            ));
        }
        if let Some(top) = self.top.take() {
            root = root.child(wrap_fixed_height(top, self.top_height));
        }
        root = root.child(middle);
        if let Some(bottom) = self.bottom.take() {
            root = root.child(wrap_fixed_height(bottom, self.bottom_height));
        }
        root.into_any_element()
    }
}
