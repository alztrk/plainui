//! Persistence: string key/value stores (memory + atomic files)
//! and signal binding on top of them.
//!
//! Stores hold plain strings; typed values go through explicit
//! `(to_string, from_string)` closure pairs (or the
//! `toml-config`-gated TOML helpers). [`persist_signal`] loads
//! the initial value from the store and saves on every committed
//! change — errors are retained on the returned
//! [`PersistBinding`] instead of panicking or being swallowed.

use crate::reactive::{Signal, Subscription};
use gpui::App;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;

/// Persistence failures.
#[derive(Debug)]
pub enum PersistenceError {
    /// Underlying IO failure.
    Io(std::io::Error),
    /// Invalid storage key (empty, separators, `..`, …).
    InvalidKey(String),
    /// (De)serialization failure (message from the codec).
    Codec(String),
}

impl core::fmt::Display for PersistenceError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            PersistenceError::Io(error) => write!(f, "persistence io error: {error}"),
            PersistenceError::InvalidKey(key) => write!(f, "invalid storage key {key:?}"),
            PersistenceError::Codec(message) => write!(f, "persistence codec error: {message}"),
        }
    }
}

impl std::error::Error for PersistenceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            PersistenceError::Io(error) => Some(error),
            PersistenceError::InvalidKey(_) | PersistenceError::Codec(_) => None,
        }
    }
}

impl From<std::io::Error> for PersistenceError {
    fn from(error: std::io::Error) -> PersistenceError {
        PersistenceError::Io(error)
    }
}

/// String key/value store contract.
pub trait PersistStore: 'static {
    /// Load the value for `key` (`None` when absent/unreadable —
    /// see `load_result` for the fallible form).
    fn load(&self, key: &str) -> Option<String>;

    /// Fallible load.
    /// # Errors
    ///
    /// Returns a [`PersistenceError`] when the underlying store cannot load
    /// the value. The default implementation wraps [`PersistStore::load`]
    /// and never fails.
    fn load_result(&self, key: &str) -> Result<Option<String>, PersistenceError> {
        Ok(self.load(key))
    }

    /// Store `value` under `key` (replacing any previous value).
    /// # Errors
    ///
    /// Returns a [`PersistenceError`] when the store cannot save the value
    /// under `key`.
    fn save(&self, key: &str, value: &str) -> Result<(), PersistenceError>;

    /// Remove `key`. Returns whether a value was present.
    /// # Errors
    ///
    /// Returns a [`PersistenceError`] when the store cannot remove the value
    /// under `key`.
    fn remove(&self, key: &str) -> Result<bool, PersistenceError>;

    /// All stored keys (sorted).
    fn keys(&self) -> Vec<String>;
}

/// In-memory store (shared `Rc` clone handle).
#[derive(Clone, Default)]
pub struct MemoryStore {
    entries: Rc<RefCell<HashMap<String, String>>>,
}

impl std::fmt::Debug for MemoryStore {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MemoryStore")
            .field("entries", &self.entries.borrow().len())
            .finish()
    }
}

impl MemoryStore {
    /// New empty store.
    #[must_use]
    pub fn new() -> MemoryStore {
        MemoryStore::default()
    }
}

impl PersistStore for MemoryStore {
    fn load(&self, key: &str) -> Option<String> {
        self.entries.borrow().get(key).cloned()
    }

    fn save(&self, key: &str, value: &str) -> Result<(), PersistenceError> {
        self.entries
            .borrow_mut()
            .insert(key.to_string(), value.to_string());
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<bool, PersistenceError> {
        Ok(self.entries.borrow_mut().remove(key).is_some())
    }

    fn keys(&self) -> Vec<String> {
        let mut keys: Vec<String> = self.entries.borrow().keys().cloned().collect();
        keys.sort();
        keys
    }
}

fn validate_key(key: &str) -> Result<(), PersistenceError> {
    let valid = !key.is_empty()
        && key.len() <= 128
        && key != ".."
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if valid {
        Ok(())
    } else {
        Err(PersistenceError::InvalidKey(key.to_string()))
    }
}

/// File-backed store: one file per key under a root directory,
/// written atomically (temp file + rename). Keys are restricted
/// to `[A-Za-z0-9._-]` (no separators, no `..`).
#[derive(Clone, Debug)]
pub struct FileStore {
    root: PathBuf,
    counter: Rc<Cell<usize>>,
}

use std::cell::Cell;

impl FileStore {
    /// New store rooted at `root` (created lazily on first save).
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> FileStore {
        FileStore {
            root: root.into(),
            counter: Rc::new(Cell::new(0)),
        }
    }

    /// Root directory.
    #[must_use]
    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    fn path_for(&self, key: &str) -> PathBuf {
        self.root.join(format!("{key}.store"))
    }
}

impl PersistStore for FileStore {
    fn load(&self, key: &str) -> Option<String> {
        self.load_result(key).ok().flatten()
    }

    fn load_result(&self, key: &str) -> Result<Option<String>, PersistenceError> {
        validate_key(key)?;
        match std::fs::read_to_string(self.path_for(key)) {
            Ok(value) => Ok(Some(value)),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    fn save(&self, key: &str, value: &str) -> Result<(), PersistenceError> {
        validate_key(key)?;
        std::fs::create_dir_all(&self.root)?;
        let stamp = self.counter.get() + 1;
        self.counter.set(stamp);
        let tmp = self.root.join(format!(".{key}.tmp-{stamp}"));
        std::fs::write(&tmp, value)?;
        std::fs::rename(&tmp, self.path_for(key))?;
        Ok(())
    }

    fn remove(&self, key: &str) -> Result<bool, PersistenceError> {
        validate_key(key)?;
        match std::fs::remove_file(self.path_for(key)) {
            Ok(()) => Ok(true),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(error) => Err(error.into()),
        }
    }

    fn keys(&self) -> Vec<String> {
        let Ok(entries) = std::fs::read_dir(&self.root) else {
            return Vec::new();
        };
        let mut keys: Vec<String> = entries
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .filter_map(|name| name.strip_suffix(".store").map(ToString::to_string))
            .collect();
        keys.sort();
        keys
    }
}

/// Live signal-to-store binding returned by [`persist_signal`].
/// Holds the subscription (dropping the binding unbinds) and
/// the last save error, when any.
pub struct PersistBinding<T> {
    _subscription: Subscription,
    last_error: Rc<RefCell<Option<String>>>,
    _marker: std::marker::PhantomData<T>,
}

// Debug intentionally shows only the retained save error, not the subscription/marker.
#[allow(clippy::missing_fields_in_debug)]
impl<T> std::fmt::Debug for PersistBinding<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PersistBinding")
            .field("last_error", &self.last_error.borrow())
            .finish()
    }
}

impl<T> PersistBinding<T> {
    /// Last save error message, when the most recent save failed.
    #[must_use]
    pub fn last_error(&self) -> Option<String> {
        self.last_error.borrow().clone()
    }
}

/// Bind `signal` to `store` under `key`:
/// loads the stored value first (when it parses), then saves on
/// every subsequently committed signal change. `cx` is used for
/// the initial load notification.
pub fn persist_signal<T>(
    signal: &Signal<T>,
    store: Rc<dyn PersistStore>,
    key: &str,
    cx: &mut App,
    to_string: impl Fn(&T) -> String + 'static,
    from_string: impl Fn(&str) -> Option<T> + 'static,
) -> PersistBinding<T>
where
    T: Clone + 'static,
{
    if let Some(stored) = store.load(key)
        && let Some(value) = from_string(&stored)
    {
        signal.set(value, cx);
    }
    let last_error: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let subscription = {
        let error_slot = last_error.clone();
        let key = key.to_string();
        signal.subscribe(move |value, _app| {
            let text = to_string(value);
            match store.save(&key, &text) {
                Ok(()) => {
                    *error_slot.borrow_mut() = None;
                }
                Err(error) => {
                    *error_slot.borrow_mut() = Some(error.to_string());
                }
            }
        })
    };
    PersistBinding {
        _subscription: subscription,
        last_error,
        _marker: std::marker::PhantomData,
    }
}

/// Persist a [`crate::routing::Router`]'s current path (loads
/// the stored path as the initial route when present and
/// allowed by the router's guards, syncing history too).
pub fn persist_router(
    router: &crate::routing::Router,
    store: Rc<dyn PersistStore>,
    key: &str,
    cx: &mut App,
) -> PersistBinding<String> {
    if let Some(stored) = store.load(key) {
        let _ = router.replace(&stored, cx);
    }
    let signal = router.current_signal();
    persist_signal(
        &signal,
        store,
        key,
        cx,
        |path: &String| path.clone(),
        |raw: &str| Some(raw.to_string()),
    )
}

/// Load a typed value with explicit codecs (no serde needed).
#[must_use]
pub fn load_typed<T>(
    store: &dyn PersistStore,
    key: &str,
    from_string: impl Fn(&str) -> Option<T>,
) -> Option<T> {
    store.load(key).and_then(|raw| from_string(&raw))
}

/// Save a typed value with explicit codecs.
/// # Errors
///
/// Returns the [`PersistenceError`] from [`PersistStore::save`] if the
/// encoded value cannot be stored.
pub fn save_typed<T>(
    store: &dyn PersistStore,
    key: &str,
    value: &T,
    to_string: impl Fn(&T) -> String,
) -> Result<(), PersistenceError> {
    store.save(key, &to_string(value))
}

#[cfg(feature = "toml-config")]
/// Load a TOML-serialized typed value.
/// # Errors
///
/// Returns a [`PersistenceError`] if the store cannot load the value, or
/// the stored text cannot be deserialized as TOML.
pub fn load_toml<T>(store: &dyn PersistStore, key: &str) -> Result<Option<T>, PersistenceError>
where
    T: for<'de> serde::Deserialize<'de>,
{
    match store.load_result(key)? {
        None => Ok(None),
        Some(raw) => toml::from_str(&raw)
            .map(Some)
            .map_err(|error| PersistenceError::Codec(error.to_string())),
    }
}

#[cfg(feature = "toml-config")]
/// Save a typed value as TOML.
/// # Errors
///
/// Returns a [`PersistenceError`] if the value cannot be serialized as
/// TOML, or the store cannot save the encoded text.
pub fn save_toml<T>(store: &dyn PersistStore, key: &str, value: &T) -> Result<(), PersistenceError>
where
    T: serde::Serialize,
{
    let text =
        toml::to_string(value).map_err(|error| PersistenceError::Codec(error.to_string()))?;
    store.save(key, &text)
}
