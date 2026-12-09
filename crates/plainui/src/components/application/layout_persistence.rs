//! Layout persistence helpers for the application-shell panels.
//!
//! These helpers reuse the existing persistence engine in
//! [`crate::app::persistence`] (`PersistStore`, `load_typed` /
//! `save_typed`) — they do not fork it and add no new store
//! implementation, file format, or dependency. Ratio values are
//! stored as plain decimal strings (`"0.25"`) and booleans as
//! `"true"` / `"false"`, through the same explicit codec closures
//! `load_typed` / `save_typed` already use elsewhere.
//!
//! Everything here is synchronous. Builders in this module have
//! no `App` context, so loading happens at builder-call time on
//! the caller's thread (fine for [`crate::app::persistence::MemoryStore`];
//! a `FileStore` load reads one small file then). Saving is
//! deliberately *not* wired to per-move drag events: panels call
//! [`LayoutRatioPersistence::track`] (in-memory only, no IO) during
//! a drag and save once at drag end / on a discrete keyboard
//! commit, so `FileStore` writes never happen per drag-move.
//!
//! Two usage shapes:
//!
//! * Stateless one-shot helpers ([`load_layout_ratio`],
//!   [`save_layout_ratio`], [`load_layout_bool`],
//!   [`save_layout_bool`], [`load_layout_dock`],
//!   [`save_layout_dock`]) for apps that own the layout state
//!   themselves (e.g. `SplitPanel`, which has no resize
//!   interaction and therefore no internal save trigger).
//! * Retained bindings ([`LayoutRatioPersistence`],
//!   [`LayoutBoolPersistence`], [`LayoutDockPersistence`]) for
//!   per-frame rebuilds: construct
//!   the binding once, hand clones to the builders, and their
//!   load falls back to the binding's cached current value
//!   instead of re-reading the store on every rebuild (which
//!   would revert an in-progress drag to the pre-drag value).

use crate::app::persistence::{PersistStore, PersistenceError, load_typed, save_typed};
use crate::components::overlay_layer::EdgeSide;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Load a first-pane ratio (0.0–1.0) from `store`, or return the
/// clamped `fallback` when absent, unreadable, or unparsable.
/// Non-finite stored values are rejected.
#[must_use]
pub fn load_layout_ratio(store: &dyn PersistStore, key: &str, fallback: f32) -> f32 {
    load_typed(store, key, |raw: &str| {
        raw.trim()
            .parse::<f32>()
            .ok()
            .filter(|value| value.is_finite())
    })
    .map_or(fallback.clamp(0.0, 1.0), |value| value.clamp(0.0, 1.0))
}

/// Save a first-pane ratio (clamped to 0.0–1.0) under `key`.
pub fn save_layout_ratio(
    store: &dyn PersistStore,
    key: &str,
    ratio: f32,
) -> Result<(), PersistenceError> {
    let ratio = ratio.clamp(0.0, 1.0);
    save_typed(store, key, &ratio, |value: &f32| value.to_string())
}

/// Load a boolean layout flag (e.g. sidebar collapsed) from
/// `store`, or return `fallback` when absent/unparsable.
#[must_use]
pub fn load_layout_bool(store: &dyn PersistStore, key: &str, fallback: bool) -> bool {
    load_typed(store, key, |raw: &str| raw.trim().parse::<bool>().ok()).unwrap_or(fallback)
}

/// Save a boolean layout flag under `key` (`"true"` / `"false"`).
pub fn save_layout_bool(
    store: &dyn PersistStore,
    key: &str,
    value: bool,
) -> Result<(), PersistenceError> {
    save_typed(store, key, &value, |value: &bool| value.to_string())
}

/// Retained ratio binding behind the panel `persist_ratio*`
/// builders. Cloneable (shared `Rc` state); construct once and
/// keep alongside the app state it mirrors.
///
/// The binding is the sole writer for its key: after
/// [`Self::save`], later [`Self::load_or`] calls return the
/// saved/tracked value from cache rather than re-reading the
/// store. Save errors are returned by [`Self::save`] and also
/// retained for [`Self::last_error`]; nothing panics.
#[derive(Clone)]
pub struct LayoutRatioPersistence {
    inner: Rc<RatioInner>,
}

struct RatioInner {
    store: Rc<dyn PersistStore>,
    key: String,
    /// Last loaded/tracked/saved value (`None` before first load).
    current: Cell<Option<f32>>,
    /// Last value actually written (duplicate writes are skipped,
    /// so a drag-end delivered twice costs one store write).
    last_saved: Cell<Option<f32>>,
    last_error: RefCell<Option<String>>,
}

impl std::fmt::Debug for LayoutRatioPersistence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LayoutRatioPersistence")
            .field("key", &self.inner.key)
            .field("current", &self.inner.current.get())
            .field("last_error", &self.inner.last_error.borrow())
            .finish()
    }
}

impl LayoutRatioPersistence {
    /// New binding for `store`/`key` (no IO until first load/save).
    #[must_use]
    pub fn new(store: Rc<dyn PersistStore>, key: impl Into<String>) -> LayoutRatioPersistence {
        LayoutRatioPersistence {
            inner: Rc::new(RatioInner {
                store,
                key: key.into(),
                current: Cell::new(None),
                last_saved: Cell::new(None),
                last_error: RefCell::new(None),
            }),
        }
    }

    /// Storage key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.inner.key
    }

    /// Current cached value, when loaded/tracked/saved already.
    #[must_use]
    pub fn current(&self) -> Option<f32> {
        self.inner.current.get()
    }

    /// Last save error message, when the most recent save failed.
    #[must_use]
    pub fn last_error(&self) -> Option<String> {
        self.inner.last_error.borrow().clone()
    }

    /// Cached value when present, otherwise load from the store
    /// once (falling back to clamped `fallback`) and cache it.
    pub fn load_or(&self, fallback: f32) -> f32 {
        if let Some(current) = self.inner.current.get() {
            return current;
        }
        let value = load_layout_ratio(&*self.inner.store, &self.inner.key, fallback);
        self.inner.current.set(Some(value));
        value
    }

    /// Remember `ratio` without any IO. Called on every drag
    /// move; the store is only written by [`Self::save`].
    pub fn track(&self, ratio: f32) {
        self.inner.current.set(Some(ratio.clamp(0.0, 1.0)));
    }

    /// Persist `ratio` (clamped), skipping the write when it is
    /// already the last saved value. Intended for drag end and
    /// other discrete commits — never per drag-move.
    pub fn save(&self, ratio: f32) -> Result<(), PersistenceError> {
        let ratio = ratio.clamp(0.0, 1.0);
        self.inner.current.set(Some(ratio));
        if self.inner.last_saved.get() == Some(ratio) {
            return Ok(());
        }
        match save_layout_ratio(&*self.inner.store, &self.inner.key, ratio) {
            Ok(()) => {
                self.inner.last_saved.set(Some(ratio));
                *self.inner.last_error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                *self.inner.last_error.borrow_mut() = Some(error.to_string());
                Err(error)
            }
        }
    }
}

/// Retained boolean binding behind the sidebar `persist_collapsed*`
/// builders; same contract as [`LayoutRatioPersistence`].
#[derive(Clone)]
pub struct LayoutBoolPersistence {
    inner: Rc<BoolInner>,
}

struct BoolInner {
    store: Rc<dyn PersistStore>,
    key: String,
    current: Cell<Option<bool>>,
    last_saved: Cell<Option<bool>>,
    last_error: RefCell<Option<String>>,
}

impl std::fmt::Debug for LayoutBoolPersistence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LayoutBoolPersistence")
            .field("key", &self.inner.key)
            .field("current", &self.inner.current.get())
            .field("last_error", &self.inner.last_error.borrow())
            .finish()
    }
}

impl LayoutBoolPersistence {
    /// New binding for `store`/`key` (no IO until first load/save).
    #[must_use]
    pub fn new(store: Rc<dyn PersistStore>, key: impl Into<String>) -> LayoutBoolPersistence {
        LayoutBoolPersistence {
            inner: Rc::new(BoolInner {
                store,
                key: key.into(),
                current: Cell::new(None),
                last_saved: Cell::new(None),
                last_error: RefCell::new(None),
            }),
        }
    }

    /// Storage key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.inner.key
    }

    /// Current cached value, when loaded/saved already.
    #[must_use]
    pub fn current(&self) -> Option<bool> {
        self.inner.current.get()
    }

    /// Last save error message, when the most recent save failed.
    #[must_use]
    pub fn last_error(&self) -> Option<String> {
        self.inner.last_error.borrow().clone()
    }

    /// Cached value when present, otherwise load from the store
    /// once (falling back to `fallback`) and cache it.
    pub fn load_or(&self, fallback: bool) -> bool {
        if let Some(current) = self.inner.current.get() {
            return current;
        }
        let value = load_layout_bool(&*self.inner.store, &self.inner.key, fallback);
        self.inner.current.set(Some(value));
        value
    }

    /// Persist `value`, skipping the write when already saved.
    pub fn save(&self, value: bool) -> Result<(), PersistenceError> {
        self.inner.current.set(Some(value));
        if self.inner.last_saved.get() == Some(value) {
            return Ok(());
        }
        match save_layout_bool(&*self.inner.store, &self.inner.key, value) {
            Ok(()) => {
                self.inner.last_saved.set(Some(value));
                *self.inner.last_error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                *self.inner.last_error.borrow_mut() = Some(error.to_string());
                Err(error)
            }
        }
    }
}

/// Restorable dock layout state for `DockablePanel`: the docked
/// edge side (if any), whether the panel floats, and its float
/// position in logical px. Encoded as
/// `"<edge>|<floating>|<x>|<y>"` (edge via `EdgeSide::name()`,
/// `"none"` when undocked) through the same typed helpers.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DockLayoutState {
    /// Docked edge side (`None` = legacy/undocked), when set.
    pub dock: Option<EdgeSide>,
    /// Floating mode (absolute over content), when set/restored.
    pub floating: bool,
    /// Float top-left position in logical px.
    pub float_position: (f32, f32),
}

/// Load a [`DockLayoutState`] from `store`, or return `fallback`
/// when absent or any field is missing/unparsable/non-finite.
#[must_use]
pub fn load_layout_dock(
    store: &dyn PersistStore,
    key: &str,
    fallback: DockLayoutState,
) -> DockLayoutState {
    let Some(raw) = load_typed(store, key, |raw: &str| Some(raw.trim().to_string())) else {
        return fallback;
    };
    let parts: Vec<&str> = raw.split('|').collect();
    if parts.len() != 4 {
        return fallback;
    }
    let dock = if parts[0] == "none" {
        Some(None)
    } else {
        EdgeSide::from_name(parts[0]).map(Some)
    };
    let (Ok(floating), Ok(x), Ok(y)) = (
        parts[1].parse::<bool>(),
        parts[2].parse::<f32>(),
        parts[3].parse::<f32>(),
    ) else {
        return fallback;
    };
    if !x.is_finite() || !y.is_finite() {
        return fallback;
    }
    match dock {
        Some(dock) => DockLayoutState {
            dock,
            floating,
            float_position: (x, y),
        },
        None => fallback,
    }
}

/// Save a [`DockLayoutState`] under `key`. Non-finite position
/// components are written as `0`.
pub fn save_layout_dock(
    store: &dyn PersistStore,
    key: &str,
    state: DockLayoutState,
) -> Result<(), PersistenceError> {
    let sanitize = |value: f32| if value.is_finite() { value } else { 0.0 };
    let encoded = format!(
        "{}|{}|{}|{}",
        state.dock.map_or("none", EdgeSide::name),
        state.floating,
        sanitize(state.float_position.0),
        sanitize(state.float_position.1)
    );
    save_typed(store, key, &encoded, |value: &String| value.clone())
}

/// Retained dock binding behind the `DockablePanel::persist_dock*`
/// builders; same contract as [`LayoutRatioPersistence`].
#[derive(Clone)]
pub struct LayoutDockPersistence {
    inner: Rc<DockInner>,
}

struct DockInner {
    store: Rc<dyn PersistStore>,
    key: String,
    current: RefCell<Option<DockLayoutState>>,
    last_saved: RefCell<Option<DockLayoutState>>,
    last_error: RefCell<Option<String>>,
}

impl std::fmt::Debug for LayoutDockPersistence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LayoutDockPersistence")
            .field("key", &self.inner.key)
            .field("current", &self.inner.current.borrow())
            .field("last_error", &self.inner.last_error.borrow())
            .finish()
    }
}

impl LayoutDockPersistence {
    /// New binding for `store`/`key` (no IO until first load/save).
    #[must_use]
    pub fn new(store: Rc<dyn PersistStore>, key: impl Into<String>) -> LayoutDockPersistence {
        LayoutDockPersistence {
            inner: Rc::new(DockInner {
                store,
                key: key.into(),
                current: RefCell::new(None),
                last_saved: RefCell::new(None),
                last_error: RefCell::new(None),
            }),
        }
    }

    /// Storage key.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.inner.key
    }

    /// Current cached value, when loaded/tracked/saved already.
    #[must_use]
    pub fn current(&self) -> Option<DockLayoutState> {
        *self.inner.current.borrow()
    }

    /// Last save error message, when the most recent save failed.
    #[must_use]
    pub fn last_error(&self) -> Option<String> {
        self.inner.last_error.borrow().clone()
    }

    /// Cached value when present, otherwise load from the store
    /// once (falling back to `fallback`) and cache it.
    pub fn load_or(&self, fallback: DockLayoutState) -> DockLayoutState {
        if let Some(current) = *self.inner.current.borrow() {
            return current;
        }
        let value = load_layout_dock(&*self.inner.store, &self.inner.key, fallback);
        *self.inner.current.borrow_mut() = Some(value);
        value
    }

    /// Remember `state` without any IO. Called on every float
    /// drag move; the store is only written by [`Self::save`].
    pub fn track(&self, state: DockLayoutState) {
        *self.inner.current.borrow_mut() = Some(state);
    }

    /// Persist `state`, skipping the write when it is already
    /// the last saved value. Intended for drag end and other
    /// discrete commits — never per drag-move.
    pub fn save(&self, state: DockLayoutState) -> Result<(), PersistenceError> {
        *self.inner.current.borrow_mut() = Some(state);
        if *self.inner.last_saved.borrow() == Some(state) {
            return Ok(());
        }
        match save_layout_dock(&*self.inner.store, &self.inner.key, state) {
            Ok(()) => {
                *self.inner.last_saved.borrow_mut() = Some(state);
                *self.inner.last_error.borrow_mut() = None;
                Ok(())
            }
            Err(error) => {
                *self.inner.last_error.borrow_mut() = Some(error.to_string());
                Err(error)
            }
        }
    }
}
