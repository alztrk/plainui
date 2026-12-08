//! Asset sources beyond GPUI's built-in `AssetSource` impls:
//! embedded byte pairs, in-memory maps, guarded directory
//! trees, and first-match chaining. All implement GPUI's
//! `AssetSource` contract (`load`/`list`), so they compose
//! with `Application::with_assets` and PlainUI's own
//! `CombinedAssets` the same way.

use gpui::{AssetSource, SharedString};
use std::borrow::Cow;
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

/// Assets embedded at compile time from byte pairs
/// (`("ui/icon.svg", include_bytes!("icon.svg"))`).
#[derive(Clone, Debug, Default)]
pub struct EmbeddedAssets {
    entries: std::sync::Arc<Vec<(&'static str, &'static [u8])>>,
}

impl EmbeddedAssets {
    /// New source from `(path, bytes)` pairs.
    #[must_use]
    pub fn new(entries: Vec<(&'static str, &'static [u8])>) -> EmbeddedAssets {
        EmbeddedAssets {
            entries: std::sync::Arc::new(entries),
        }
    }

    /// Empty source (builder-friendly start).
    #[must_use]
    pub fn empty() -> EmbeddedAssets {
        EmbeddedAssets {
            entries: std::sync::Arc::new(Vec::new()),
        }
    }
}

impl AssetSource for EmbeddedAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(self
            .entries
            .iter()
            .find(|(candidate, _)| *candidate == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut out: Vec<SharedString> = self
            .entries
            .iter()
            .filter(|(candidate, _)| candidate.starts_with(path))
            .map(|(candidate, _)| SharedString::from(*candidate))
            .collect();
        out.sort();
        Ok(out)
    }
}

/// Runtime-filled in-memory assets (tests, generated content,
/// downloaded payloads) behind a shared handle.
#[derive(Clone, Debug, Default)]
pub struct MemoryAssets {
    entries: std::sync::Arc<std::sync::Mutex<HashMap<String, Vec<u8>>>>,
}

impl MemoryAssets {
    /// New empty source.
    #[must_use]
    pub fn new() -> MemoryAssets {
        MemoryAssets::default()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<String, Vec<u8>>> {
        self.entries
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// Insert/replace an asset.
    pub fn insert(&self, path: impl Into<String>, bytes: impl Into<Vec<u8>>) {
        self.lock().insert(path.into(), bytes.into());
    }

    /// Remove an asset. Returns whether it existed.
    #[must_use]
    pub fn remove(&self, path: &str) -> bool {
        self.lock().remove(path).is_some()
    }
}

impl AssetSource for MemoryAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(self.lock().get(path).map(|bytes| Cow::Owned(bytes.clone())))
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut out: Vec<SharedString> = self
            .lock()
            .keys()
            .filter(|candidate| candidate.starts_with(path))
            .map(SharedString::from)
            .collect();
        out.sort();
        Ok(out)
    }
}

fn guarded_join(root: &Path, path: &str) -> Option<PathBuf> {
    let relative = Path::new(path);
    for component in relative.components() {
        match component {
            Component::Normal(_) | Component::CurDir => {}
            _ => return None,
        }
    }
    Some(root.join(relative))
}

/// Directory-backed assets with path-traversal protection:
/// only relative `Normal`/`CurDir` paths under the root are
/// served; anything else (absolute, `..`, prefixes) misses.
#[derive(Clone, Debug)]
pub struct DirectoryAssets {
    root: PathBuf,
}

impl DirectoryAssets {
    /// New source rooted at `root` (read lazily, created by saves elsewhere).
    #[must_use]
    pub fn new(root: impl Into<PathBuf>) -> DirectoryAssets {
        DirectoryAssets { root: root.into() }
    }

    /// Root directory.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Resolve `path` under the root when it stays inside the
    /// canonicalized root (symlink-safe when the root exists).
    fn resolve(&self, path: &str) -> Option<PathBuf> {
        let joined = guarded_join(&self.root, path)?;
        let root_canonical = self
            .root
            .canonicalize()
            .unwrap_or_else(|_| self.root.clone());
        match joined.canonicalize() {
            Ok(canonical) if canonical.starts_with(&root_canonical) => Some(canonical),
            Ok(_) => None,
            Err(_) => Some(joined),
        }
    }
}

impl AssetSource for DirectoryAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        let Some(resolved) = self.resolve(path) else {
            return Ok(None);
        };
        match std::fs::read(resolved) {
            Ok(bytes) => Ok(Some(Cow::Owned(bytes))),
            Err(_) => Ok(None),
        }
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let Some(dir) = self.resolve(path) else {
            return Ok(Vec::new());
        };
        let Ok(entries) = std::fs::read_dir(dir) else {
            return Ok(Vec::new());
        };
        let mut out: Vec<SharedString> = entries
            .flatten()
            .filter_map(|entry| entry.file_name().into_string().ok())
            .map(SharedString::from)
            .collect();
        out.sort();
        Ok(out)
    }
}

/// First-match chain over several sources (`load` returns the
/// first hit; `list` merges, de-duplicates and sorts).
#[derive(Clone, Default)]
pub struct ChainedAssets {
    sources: std::sync::Arc<Vec<std::sync::Arc<dyn AssetSource>>>,
}

impl std::fmt::Debug for ChainedAssets {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChainedAssets")
            .field("sources", &self.sources.len())
            .finish()
    }
}

impl ChainedAssets {
    /// New chain from `sources` in priority order.
    #[must_use]
    pub fn new(sources: Vec<std::sync::Arc<dyn AssetSource>>) -> ChainedAssets {
        ChainedAssets {
            sources: std::sync::Arc::new(sources),
        }
    }

    /// Append a lower-priority fallback source.
    #[must_use]
    pub fn fallback(self, source: std::sync::Arc<dyn AssetSource>) -> ChainedAssets {
        let mut sources = (*self.sources).clone();
        sources.push(source);
        ChainedAssets {
            sources: std::sync::Arc::new(sources),
        }
    }
}

impl AssetSource for ChainedAssets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        if self.sources.len() == 1 {
            return self.sources[0].load(path);
        }
        for source in self.sources.iter() {
            // Multi-source chains treat per-source errors as
            // misses (documented): a broken fallback must not
            // mask a later hit, and total miss stays a miss.
            if let Ok(Some(bytes)) = source.load(path) {
                return Ok(Some(bytes));
            }
        }
        Ok(None)
    }

    fn list(&self, path: &str) -> gpui::Result<Vec<SharedString>> {
        let mut merged: Vec<SharedString> = Vec::new();
        for source in self.sources.iter() {
            if let Ok(entries) = source.list(path) {
                for entry in entries {
                    if !merged.contains(&entry) {
                        merged.push(entry);
                    }
                }
            }
        }
        merged.sort();
        Ok(merged)
    }
}
