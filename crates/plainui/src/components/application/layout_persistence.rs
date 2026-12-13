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
//! Multi-panel dock layouts ([`save_layout_docks`] /
//! [`load_layout_docks`] / [`LayoutDocksPersistence`]) store
//! many [`DockLayoutState`]s under one key, one per panel id:
//! entries are joined with `;`, each entry is
//! `"<panel_id>=<edge>|<floating>|<x>|<y>"` (the per-panel
//! encoding of [`save_layout_dock`]). Panel ids containing
//! `;`, `=`, `|`, or a newline cannot round-trip and are
//! skipped on save; malformed entries are skipped on load
//! (the caller's fallback for that panel is kept). The
//! singular [`load_layout_dock`] / [`save_layout_dock`] and
//! [`LayoutDockPersistence`] formats are unchanged. The
//! shared-state [`DockLayoutHandle`](super::dockable_panel::DockLayoutHandle)
//! (in `dockable_panel`) snapshots/restores exactly this
//! multi-panel shape (`snapshot()` / `restore()`, plus
//! `persist(..)` / `persist_bound(..)` / `restore_bound(..)`
//! conveniences over these helpers).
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
//!   [`LayoutBoolPersistence`], [`LayoutDockPersistence`],
//!   [`LayoutDocksPersistence`], [`LayoutMultiSplitPersistence`]) for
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
/// # Errors
///
/// Returns the [`PersistenceError`] from [`save_typed`] if the ratio
/// cannot be stored.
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
/// # Errors
///
/// Returns the [`PersistenceError`] from [`save_typed`] if the flag
/// cannot be stored.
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
    #[must_use]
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
    /// # Errors
    ///
    /// Returns the [`PersistenceError`] from the underlying store write if
    /// the ratio cannot be persisted. The error is also retained for
    /// [`Self::last_error`].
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
    #[must_use]
    pub fn load_or(&self, fallback: bool) -> bool {
        if let Some(current) = self.inner.current.get() {
            return current;
        }
        let value = load_layout_bool(&*self.inner.store, &self.inner.key, fallback);
        self.inner.current.set(Some(value));
        value
    }

    /// Persist `value`, skipping the write when already saved.
    /// # Errors
    ///
    /// Returns the [`PersistenceError`] from the underlying store write if
    /// the flag cannot be persisted. The error is also retained for
    /// [`Self::last_error`].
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

fn encode_dock_state(state: DockLayoutState) -> String {
    let sanitize = |value: f32| if value.is_finite() { value } else { 0.0 };
    format!(
        "{}|{}|{}|{}",
        state.dock.map_or("none", EdgeSide::name),
        state.floating,
        sanitize(state.float_position.0),
        sanitize(state.float_position.1)
    )
}

/// Decode one `"<edge>|<floating>|<x>|<y>"` entry; `None` when
/// any field is missing/unparsable/non-finite (singular-load
/// semantics: the caller keeps its fallback).
fn decode_dock_state(raw: &str) -> Option<DockLayoutState> {
    let parts: Vec<&str> = raw.split('|').collect();
    if parts.len() != 4 {
        return None;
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
        return None;
    };
    if !x.is_finite() || !y.is_finite() {
        return None;
    }
    dock.map(|dock| DockLayoutState {
        dock,
        floating,
        float_position: (x, y),
    })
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
    decode_dock_state(&raw).unwrap_or(fallback)
}

/// Save a [`DockLayoutState`] under `key`. Non-finite position
/// components are written as `0`.
/// # Errors
///
/// Returns the [`PersistenceError`] from [`save_typed`] if the encoded
/// state cannot be stored.
pub fn save_layout_dock(
    store: &dyn PersistStore,
    key: &str,
    state: DockLayoutState,
) -> Result<(), PersistenceError> {
    let encoded = encode_dock_state(state);
    save_typed(store, key, &encoded, |value: &String| value.clone())
}

/// Whether `panel_id` can round-trip through the multi-panel
/// encoding (`"<panel_id>=..."` entries joined with `;`): ids
/// containing `;`, `=`, `|`, or a newline are rejected.
fn dock_panel_id_encodable(panel_id: &str) -> bool {
    !panel_id.is_empty()
        && !panel_id
            .chars()
            .any(|c| c == ';' || c == '=' || c == '|' || c == '\n' || c == '\r')
}

/// Encode multi-panel entries: `"<id>=<edge>|<floating>|<x>|<y>"`
/// joined with `;`. Entries whose panel id cannot round-trip
/// (see module docs) are skipped. An empty result encodes as
/// the empty string.
fn encode_layout_docks(entries: &[(impl AsRef<str>, DockLayoutState)]) -> String {
    let mut encoded = String::new();
    for (panel_id, state) in entries {
        let panel_id = panel_id.as_ref();
        if !dock_panel_id_encodable(panel_id) {
            continue;
        }
        if !encoded.is_empty() {
            encoded.push(';');
        }
        encoded.push_str(panel_id);
        encoded.push('=');
        encoded.push_str(&encode_dock_state(*state));
    }
    encoded
}

/// Save many panels' [`DockLayoutState`]s under one `key` (see
/// module docs for the exact format). Non-finite position
/// components are written as `0`; unencodable panel ids are
/// skipped. Saving an empty slice writes the empty string.
/// # Errors
///
/// Returns the [`PersistenceError`] from [`save_typed`] if the encoded
/// entries cannot be stored.
pub fn save_layout_docks(
    store: &dyn PersistStore,
    key: &str,
    entries: &[(impl AsRef<str>, DockLayoutState)],
) -> Result<(), PersistenceError> {
    let encoded = encode_layout_docks(entries);
    save_typed(store, key, &encoded, |value: &String| value.clone())
}

/// Load the multi-panel dock layout under `key`, resolved
/// against `fallback` entries: the result has one entry per
/// fallback entry, in fallback order — the stored state where
/// the id was stored and decodable, otherwise the fallback
/// state. Stored ids with no fallback entry are ignored (the
/// result never invents panels the caller did not ask about);
/// malformed/duplicate stored entries are skipped (first
/// decodable occurrence wins). Absent/unreadable store values
/// yield the fallbacks unchanged.
#[must_use]
pub fn load_layout_docks(
    store: &dyn PersistStore,
    key: &str,
    fallback: &[(String, DockLayoutState)],
) -> Vec<(String, DockLayoutState)> {
    let stored: Vec<(String, DockLayoutState)> =
        match load_typed(store, key, |raw: &str| Some(raw.trim().to_string())) {
            Some(raw) if !raw.is_empty() => raw
                .split(';')
                .filter_map(|entry| {
                    let (panel_id, state) = entry.split_once('=')?;
                    let panel_id = panel_id.trim();
                    if !dock_panel_id_encodable(panel_id) {
                        return None;
                    }
                    decode_dock_state(state).map(|state| (panel_id.to_string(), state))
                })
                .collect(),
            _ => Vec::new(),
        };
    fallback
        .iter()
        .map(|(panel_id, state)| {
            let resolved = stored
                .iter()
                .find(|(stored_id, _)| stored_id == panel_id)
                .map_or(*state, |(_, stored_state)| *stored_state);
            (panel_id.clone(), resolved)
        })
        .collect()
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
    #[must_use]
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
    /// # Errors
    ///
    /// Returns the [`PersistenceError`] from the underlying store write if
    /// the state cannot be persisted. The error is also retained for
    /// [`Self::last_error`].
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

/// Retained multi-panel dock binding (see
/// [`save_layout_docks`] for the format); same contract as
/// [`LayoutDockPersistence`], for layouts rebuilt per frame
/// (e.g. one `DockLayout` whose panels dock/float between
/// zones). Entries are compared as whole vectors for the
/// duplicate-write skip, so entry order is significant:
/// keep a stable order across rebuilds.
#[derive(Clone)]
pub struct LayoutDocksPersistence {
    inner: Rc<DocksInner>,
}

struct DocksInner {
    store: Rc<dyn PersistStore>,
    key: String,
    current: RefCell<Option<Vec<(String, DockLayoutState)>>>,
    last_saved: RefCell<Option<Vec<(String, DockLayoutState)>>>,
    last_error: RefCell<Option<String>>,
}

impl std::fmt::Debug for LayoutDocksPersistence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LayoutDocksPersistence")
            .field("key", &self.inner.key)
            .field("current", &self.inner.current.borrow())
            .field("last_error", &self.inner.last_error.borrow())
            .finish()
    }
}

impl LayoutDocksPersistence {
    /// New binding for `store`/`key` (no IO until first load/save).
    #[must_use]
    pub fn new(store: Rc<dyn PersistStore>, key: impl Into<String>) -> LayoutDocksPersistence {
        LayoutDocksPersistence {
            inner: Rc::new(DocksInner {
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

    /// Current cached entries, when loaded/tracked/saved already.
    #[must_use]
    pub fn current(&self) -> Option<Vec<(String, DockLayoutState)>> {
        self.inner.current.borrow().clone()
    }

    /// Last save error message, when the most recent save failed.
    #[must_use]
    pub fn last_error(&self) -> Option<String> {
        self.inner.last_error.borrow().clone()
    }

    /// Cached entries when present, otherwise load from the
    /// store once (resolved against `fallback` via
    /// [`load_layout_docks`]) and cache them. When a cache
    /// exists it wins wholesale — `fallback` entries for
    /// panels added later are *not* merged in, so re-resolve
    /// additions with [`Self::state_for`] or
    /// [`load_layout_docks`] instead.
    #[must_use]
    pub fn load_or(
        &self,
        fallback: &[(String, DockLayoutState)],
    ) -> Vec<(String, DockLayoutState)> {
        if let Some(current) = self.inner.current.borrow().clone() {
            return current;
        }
        let value = load_layout_docks(&*self.inner.store, &self.inner.key, fallback);
        *self.inner.current.borrow_mut() = Some(value.clone());
        value
    }

    /// Cached state for one panel: the binding's current entry
    /// when present, otherwise `fallback`. (After a
    /// [`Self::load_or`] that populated the cache, an unknown
    /// panel id still resolves to `fallback` here rather than
    /// being dropped.)
    #[must_use]
    pub fn state_for(&self, panel_id: &str, fallback: DockLayoutState) -> DockLayoutState {
        self.inner
            .current
            .borrow()
            .as_ref()
            .and_then(|entries| {
                entries
                    .iter()
                    .find(|(id, _)| id == panel_id)
                    .map(|(_, state)| *state)
            })
            .unwrap_or(fallback)
    }

    /// Remember `entries` without any IO.
    pub fn track(&self, entries: Vec<(String, DockLayoutState)>) {
        *self.inner.current.borrow_mut() = Some(entries);
    }

    /// Persist `entries`, skipping the write when they are
    /// already the last saved entries. Intended for discrete
    /// commits (a dock drop, a float drag end) — never per
    /// drag-move.
    /// # Errors
    ///
    /// Returns the [`PersistenceError`] from the underlying store write if
    /// the entries cannot be persisted. The error is also retained for
    /// [`Self::last_error`].
    pub fn save(&self, entries: Vec<(String, DockLayoutState)>) -> Result<(), PersistenceError> {
        *self.inner.current.borrow_mut() = Some(entries.clone());
        if self.inner.last_saved.borrow().as_ref() == Some(&entries) {
            return Ok(());
        }
        match save_layout_docks(&*self.inner.store, &self.inner.key, &entries) {
            Ok(()) => {
                *self.inner.last_saved.borrow_mut() = Some(entries);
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

/// Restorable state for one pane in a multi-pane split layout:
/// its stable pane id, normalized ratio (`0.0..=1.0`), and
/// whether it is currently collapsed.
///
/// Multi-split persistence encodes panes as
/// `"<pane_id>=<ratio>|<collapsed>"` joined with `;` (same
/// delimiter rules as [`save_layout_docks`]).
#[derive(Clone, Debug, PartialEq)]
pub struct SplitPaneState {
    /// Stable pane identifier.
    pub id: String,
    /// Normalized share of the main axis (`0.0..=1.0`, `0.0` when collapsed).
    pub ratio: f32,
    /// Whether the pane is currently collapsed.
    pub collapsed: bool,
}

impl SplitPaneState {
    /// New pane state with finite ratio clamped to `0.0..=1.0`
    /// (non-finite ratios become `0.0`).
    #[must_use]
    pub fn new(id: impl Into<String>, ratio: f32, collapsed: bool) -> SplitPaneState {
        SplitPaneState {
            id: id.into(),
            ratio: sanitize_split_ratio(ratio),
            collapsed,
        }
    }
}

fn sanitize_split_ratio(ratio: f32) -> f32 {
    if ratio.is_finite() {
        ratio.clamp(0.0, 1.0)
    } else {
        0.0
    }
}

fn sanitize_split_states(entries: &[SplitPaneState]) -> Vec<SplitPaneState> {
    entries
        .iter()
        .map(|entry| SplitPaneState {
            id: entry.id.clone(),
            ratio: sanitize_split_ratio(entry.ratio),
            collapsed: entry.collapsed,
        })
        .collect()
}

fn encode_multi_split_entry(state: &SplitPaneState) -> String {
    format!("{}|{}", sanitize_split_ratio(state.ratio), state.collapsed)
}

fn decode_multi_split_entry(raw: &str) -> Option<(f32, bool)> {
    let mut parts = raw.split('|');
    let ratio_raw = parts.next()?;
    let collapsed_raw = parts.next()?;
    if parts.next().is_some() {
        return None;
    }
    let ratio = ratio_raw.trim().parse::<f32>().ok()?;
    if !ratio.is_finite() || !(0.0..=1.0).contains(&ratio) {
        return None;
    }
    let collapsed = collapsed_raw.trim().parse::<bool>().ok()?;
    Some((ratio, collapsed))
}

fn encode_layout_multi_split(entries: &[SplitPaneState]) -> String {
    let mut encoded = String::new();
    for entry in entries {
        if !dock_panel_id_encodable(&entry.id) {
            continue;
        }
        if !encoded.is_empty() {
            encoded.push(';');
        }
        encoded.push_str(&entry.id);
        encoded.push('=');
        encoded.push_str(&encode_multi_split_entry(entry));
    }
    encoded
}

/// Save a multi-pane split layout under `key`.
///
/// Format: `"<pane_id>=<ratio>|<collapsed>"` entries joined with
/// `;`. Non-finite ratios are written as `0`; ratios are clamped
/// to `0.0..=1.0`. Entries whose pane id is empty or contains
/// `;`, `=`, `|`, `\n`, or `\r` are skipped.
///
/// # Errors
///
/// Returns the [`PersistenceError`] from [`save_typed`] if the
/// encoded entries cannot be stored.
pub fn save_layout_multi_split(
    store: &dyn PersistStore,
    key: &str,
    entries: &[SplitPaneState],
) -> Result<(), PersistenceError> {
    let encoded = encode_layout_multi_split(entries);
    save_typed(store, key, &encoded, |value: &String| value.clone())
}

/// Load a multi-pane split layout under `key`, resolved against
/// `fallback` entries in `fallback` order.
///
/// Stored entries that decode cleanly (`ratio` finite and in
/// `0.0..=1.0`, `collapsed` a valid `bool`) replace their
/// matching fallback entry; missing or malformed entries keep
/// their fallback. Unknown stored pane ids not present in
/// `fallback` are ignored. Duplicate stored ids use the first
/// decodable occurrence.
#[must_use]
pub fn load_layout_multi_split(
    store: &dyn PersistStore,
    key: &str,
    fallback: &[SplitPaneState],
) -> Vec<SplitPaneState> {
    let stored: Vec<(String, f32, bool)> =
        match load_typed(store, key, |raw: &str| Some(raw.trim().to_string())) {
            Some(raw) if !raw.is_empty() => raw
                .split(';')
                .filter_map(|entry| {
                    let (pane_id, state) = entry.split_once('=')?;
                    let pane_id = pane_id.trim();
                    if !dock_panel_id_encodable(pane_id) {
                        return None;
                    }
                    decode_multi_split_entry(state)
                        .map(|(ratio, collapsed)| (pane_id.to_string(), ratio, collapsed))
                })
                .collect(),
            _ => Vec::new(),
        };
    fallback
        .iter()
        .map(|entry| {
            let resolved = stored
                .iter()
                .find(|(stored_id, _, _)| stored_id == &entry.id)
                .map_or(
                    (sanitize_split_ratio(entry.ratio), entry.collapsed),
                    |(_, ratio, collapsed)| (*ratio, *collapsed),
                );
            SplitPaneState {
                id: entry.id.clone(),
                ratio: resolved.0,
                collapsed: resolved.1,
            }
        })
        .collect()
}

/// Retained multi-split persistence binding (see
/// [`save_layout_multi_split`] for the format); same contract as
/// [`LayoutRatioPersistence`] and [`LayoutDocksPersistence`].
#[derive(Clone)]
pub struct LayoutMultiSplitPersistence {
    inner: Rc<MultiSplitPersistInner>,
}

struct MultiSplitPersistInner {
    store: Rc<dyn PersistStore>,
    key: String,
    current: RefCell<Option<Vec<SplitPaneState>>>,
    last_saved: RefCell<Option<Vec<SplitPaneState>>>,
    last_error: RefCell<Option<String>>,
}

impl std::fmt::Debug for LayoutMultiSplitPersistence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LayoutMultiSplitPersistence")
            .field("key", &self.inner.key)
            .field("current", &self.inner.current.borrow())
            .field("last_error", &self.inner.last_error.borrow())
            .finish()
    }
}

impl LayoutMultiSplitPersistence {
    /// New binding for `store`/`key` (no IO until first load/save).
    #[must_use]
    pub fn new(store: Rc<dyn PersistStore>, key: impl Into<String>) -> LayoutMultiSplitPersistence {
        LayoutMultiSplitPersistence {
            inner: Rc::new(MultiSplitPersistInner {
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

    /// Current cached pane states, when loaded/tracked/saved already.
    #[must_use]
    pub fn current(&self) -> Option<Vec<SplitPaneState>> {
        self.inner.current.borrow().clone()
    }

    /// Last save error message, when the most recent save failed.
    #[must_use]
    pub fn last_error(&self) -> Option<String> {
        self.inner.last_error.borrow().clone()
    }

    /// Cached pane states when present, otherwise load from the
    /// store once (resolved against `fallback` via
    /// [`load_layout_multi_split`]) and cache them.
    #[must_use]
    pub fn load_or(&self, fallback: &[SplitPaneState]) -> Vec<SplitPaneState> {
        if let Some(current) = self.inner.current.borrow().clone() {
            return current;
        }
        let value = load_layout_multi_split(&*self.inner.store, &self.inner.key, fallback);
        *self.inner.current.borrow_mut() = Some(value.clone());
        value
    }

    /// Remember `entries` in memory without any store IO. Called
    /// on every drag move; the store is only written by [`Self::save`].
    pub fn track(&self, entries: &[SplitPaneState]) {
        *self.inner.current.borrow_mut() = Some(sanitize_split_states(entries));
    }

    /// Persist `entries`, skipping the store write when they match
    /// the last saved entries. Intended for drag end, keyboard
    /// commits, and collapse/reset actions — never per drag-move.
    ///
    /// # Errors
    ///
    /// Returns the [`PersistenceError`] from the underlying store
    /// write if the entries cannot be persisted. The error is also
    /// retained for [`Self::last_error`].
    pub fn save(&self, entries: &[SplitPaneState]) -> Result<(), PersistenceError> {
        let sanitized = sanitize_split_states(entries);
        *self.inner.current.borrow_mut() = Some(sanitized.clone());
        if self.inner.last_saved.borrow().as_ref() == Some(&sanitized) {
            return Ok(());
        }
        match save_layout_multi_split(&*self.inner.store, &self.inner.key, &sanitized) {
            Ok(()) => {
                *self.inner.last_saved.borrow_mut() = Some(sanitized);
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
