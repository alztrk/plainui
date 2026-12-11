//! FileExplorer: a directory listing with name/size/modified
//! columns, controlled selection, double-click open, and
//! up-level / directory navigation callbacks.
//!
//! Data source (honest scope): entries are either supplied by
//! the application ([`FileExplorer::new`] + `.entries(..)`) or
//! read from a path with `std::fs` **at construction time**
//! ([`FileExplorer::from_path`]) — never at render time, and
//! never watched. The component is stateless across frames:
//! navigation callbacks (`on_navigate`, fired for the up row and
//! for double-clicked directories) tell the owner to rebuild
//! with the new path (`FileExplorer::from_path(new_path)`),
//! which re-reads the directory then. There is no async watcher.
//! A failed read yields an empty listing plus an `error` caption
//! (see [`FileExplorer::error`]); it never panics.
//!
//! Sorting (additive): with no explicit sort the historical
//! order is preserved exactly (construction/`read_entries`
//! order: directories-first by name for path reads, supplied
//! order otherwise). `.sort_by(field, direction)` sorts the
//! display copy at render (directories always first, ties by
//! case-insensitive name); `selected`/`on_select` then index
//! the *sorted display* order. Header clicks cycle via
//! `on_sort` (new column → ascending, same column → toggle
//! direction); the owner stores the state and rebuilds with
//! `.sort_by(..)` — the component keeps no cross-frame state,
//! like DataGrid's `on_sort`.
//!
//! View modes: [`FileViewMode::List`] (default, unchanged
//! columns) or [`FileViewMode::Grid`] (icon tiles; the column
//! header row is hidden, so sorting stays builder-driven).
//! Breadcrumbs: in path-based mode a segments row (ancestors
//! of the current path, each clickable through `on_navigate`
//! when a handler is attached) renders above the listing;
//! `.breadcrumbs(false)` hides it. No async watching in
//! either mode.
//!
//! Accessibility: Grid/GridRow/GridCell like DataGrid, with
//! per-row semantic `Select`/`Invoke` (Invoke = open) actions;
//! breadcrumb segments use the Link role.

use crate::accessibility::{
    AccessibilityInfo, SemanticRole, wrap_accessible, wrap_accessible_with_actions,
};
use crate::semantic::SemanticColor;
use crate::semantic_actions::{ActionError, SemanticAction, SemanticActionHandler};
use crate::style::StyleProps;
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, CursorStyle, ElementId, FocusHandle, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::cmp::Ordering;
use std::path::{Component, Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Selection handler receiving the selected entry index.
pub type FileSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Open handler receiving the opened entry (double-click / Invoke).
pub type FileOpenHandler = Rc<dyn Fn(FileEntry, &mut Window, &mut App) + 'static>;

/// Navigation handler receiving the target directory path.
pub type FileNavigateHandler = Rc<dyn Fn(PathBuf, &mut Window, &mut App) + 'static>;

/// Sort handler receiving the next `(field, direction)` after
/// a header click; the owner stores it and rebuilds with
/// [`FileExplorer::sort_by`].
pub type FileSortHandler =
    Rc<dyn Fn(FileSortField, FileSortDirection, &mut Window, &mut App) + 'static>;

/// Custom renderer for an entry's row/tile content:
/// `(entry, view_mode, theme)`. Replaces only the inner
/// content; the component still emits the row/tile frame,
/// selection background, click/double-click handlers, and the
/// single GridRow accessible node per entry. The theme is
/// passed instead of the `Window`/`App` pair ListView/DataGrid
/// pass: FileExplorer renders eagerly in `into_element`
/// (outside any `uniform_list` closure), mirroring
/// `Table::cell_renderer`.
pub type FileEntryRenderer = Rc<dyn Fn(&FileEntry, FileViewMode, &Theme) -> AnyElement + 'static>;

/// Sortable field (header columns Name | Size | Modified).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FileSortField {
    /// Entry name (case-insensitive).
    #[default]
    Name,
    /// Entry size (directories group first regardless).
    Size,
    /// Last-modified time.
    Modified,
}

/// Sort direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FileSortDirection {
    /// Smallest/earliest first.
    #[default]
    Ascending,
    /// Largest/latest first.
    Descending,
}

impl FileSortDirection {
    /// Opposite direction (header-click toggle).
    #[must_use]
    pub const fn toggled(self) -> FileSortDirection {
        match self {
            FileSortDirection::Ascending => FileSortDirection::Descending,
            FileSortDirection::Descending => FileSortDirection::Ascending,
        }
    }
}

/// Listing view mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum FileViewMode {
    /// Column rows (Name | Size | Modified), the historical view.
    #[default]
    List,
    /// Icon tiles in a wrapping grid (no column header row).
    Grid,
}

/// One directory entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    /// Display name (file-name component).
    pub name: String,
    /// Full path.
    pub path: PathBuf,
    /// Directory (vs file/other).
    pub is_dir: bool,
    /// Size in bytes (`None` for directories).
    pub size: Option<u64>,
    /// Last-modified time, when the platform reports one.
    pub modified: Option<SystemTime>,
}

impl FileEntry {
    /// New entry from parts.
    #[must_use]
    pub fn new(
        name: impl Into<String>,
        path: impl Into<PathBuf>,
        is_dir: bool,
        size: Option<u64>,
        modified: Option<SystemTime>,
    ) -> FileEntry {
        FileEntry {
            name: name.into(),
            path: path.into(),
            is_dir,
            size,
            modified,
        }
    }
}

/// Human-readable byte size (`512 B`, `1.5 KiB`, …).
#[must_use]
pub fn format_file_size(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB"];
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", bytes, UNITS[unit])
    } else {
        format!("{value:.1} {}", UNITS[unit])
    }
}

/// `YYYY-MM-DD HH:MM` (UTC) for a modified time, computed from
/// the Unix timestamp (no date dependency). Dates before the
/// epoch render as `—`.
#[must_use]
pub fn format_file_time(time: SystemTime) -> String {
    let Ok(secs) = time.duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64) else {
        return "—".to_string();
    };
    let days = secs.div_euclid(86_400);
    let tod = secs.rem_euclid(86_400);
    let (hour, minute) = (tod / 3600, (tod % 3600) / 60);
    // Civil-from-days (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = if month <= 2 { year + 1 } else { year };
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02}")
}

/// Read `path`'s entries with `std::fs` now (construction-time
/// read), sorted directories-first then by name. Errors become
/// the `Err` string (listing is empty upstream).
fn read_entries(path: &Path) -> Result<Vec<FileEntry>, String> {
    let read_dir = std::fs::read_dir(path).map_err(|err| format!("{}: {err}", path.display()))?;
    let mut entries = Vec::new();
    for entry in read_dir {
        let Ok(entry) = entry else { continue };
        let metadata = entry.metadata().ok();
        let is_dir = metadata.as_ref().is_some_and(|meta| meta.is_dir());
        let size = if is_dir {
            None
        } else {
            metadata.as_ref().map(|meta| meta.len())
        };
        let modified = metadata.and_then(|meta| meta.modified().ok());
        entries.push(FileEntry {
            name: entry.file_name().to_string_lossy().into_owned(),
            path: entry.path(),
            is_dir,
            size,
            modified,
        });
    }
    entries.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    Ok(entries)
}

/// Display copy of `entries` ordered by `(field, direction)`:
/// directories always first, then the field comparison
/// (reversed for descending), ties by case-insensitive name.
fn sorted_entries(
    entries: &[FileEntry],
    sort: (FileSortField, FileSortDirection),
) -> Vec<FileEntry> {
    let (field, direction) = sort;
    let mut out = entries.to_vec();
    out.sort_by(|a, b| {
        // Directories-first grouping is direction-independent.
        let by_kind = b.is_dir.cmp(&a.is_dir);
        if by_kind != Ordering::Equal {
            return by_kind;
        }
        let by_field = match field {
            FileSortField::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            FileSortField::Size => a.size.cmp(&b.size),
            FileSortField::Modified => a.modified.cmp(&b.modified),
        };
        let by_field = if direction == FileSortDirection::Descending {
            by_field.reverse()
        } else {
            by_field
        };
        by_field.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    out
}

/// Next sort state after a header click on `clicked`: same
/// column toggles direction, a new column starts ascending.
/// `None` (historical order) behaves as Name/Ascending, so a
/// first click on Name yields descending.
fn next_sort(
    current: Option<(FileSortField, FileSortDirection)>,
    clicked: FileSortField,
) -> (FileSortField, FileSortDirection) {
    match current {
        Some((field, direction)) if field == clicked => (field, direction.toggled()),
        _ => (clicked, FileSortDirection::Ascending),
    }
}

/// Ancestor segments of `path` as `(target_path, label)` pairs
/// for the breadcrumbs row: the root/prefix first, then each
/// normal component. The bare root component is folded into
/// the prefix segment (`C:` + `\` stays one target).
fn path_segments(path: &Path) -> Vec<(PathBuf, String)> {
    let mut out: Vec<(PathBuf, String)> = Vec::new();
    let mut acc = PathBuf::new();
    for component in path.components() {
        acc.push(component.as_os_str());
        if matches!(component, Component::RootDir) && !out.is_empty() {
            continue;
        }
        let label = acc
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_else(|| acc.display().to_string());
        out.push((acc.clone(), label));
    }
    if out.is_empty() {
        out.push((path.to_path_buf(), path.display().to_string()));
    }
    out
}

/// Reusable fileexplorer configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FileExplorerConfig {
    /// Listing view mode.
    pub view_mode: Option<FileViewMode>,
    /// Display sort `(field, direction)` (directories first).
    pub sort: Option<(FileSortField, FileSortDirection)>,
    /// Show the breadcrumbs row in path-based mode.
    pub breadcrumbs: Option<bool>,
    /// Uniform row height in logical px.
    pub row_height: Option<f32>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl FileExplorerConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> FileExplorerConfig {
        FileExplorerConfig {
            view_mode: None,
            sort: None,
            breadcrumbs: None,
            row_height: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set view_mode.
    #[must_use]
    pub const fn view_mode(mut self, value: FileViewMode) -> FileExplorerConfig {
        self.view_mode = Some(value);
        self
    }

    /// Set display sort (field, direction).
    #[must_use]
    pub const fn sort_by(
        mut self,
        field: FileSortField,
        direction: FileSortDirection,
    ) -> FileExplorerConfig {
        self.sort = Some((field, direction));
        self
    }

    /// Set breadcrumbs.
    #[must_use]
    pub const fn breadcrumbs(mut self, value: bool) -> FileExplorerConfig {
        self.breadcrumbs = Some(value);
        self
    }

    /// Set row_height.
    #[must_use]
    pub const fn row_height(mut self, value: f32) -> FileExplorerConfig {
        self.row_height = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> FileExplorerConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> FileExplorerConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> FileExplorerConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> FileExplorerConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> FileExplorerConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> FileExplorerConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> FileExplorerConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Directory listing (controlled selection/navigation).
pub struct FileExplorer {
    id: ElementId,
    path: Option<PathBuf>,
    entries: Vec<FileEntry>,
    error: Option<String>,
    selected: Option<usize>,
    on_select: Option<FileSelectHandler>,
    on_open: Option<FileOpenHandler>,
    on_navigate: Option<FileNavigateHandler>,
    sort: Option<(FileSortField, FileSortDirection)>,
    on_sort: Option<FileSortHandler>,
    view_mode: FileViewMode,
    breadcrumbs: bool,
    entry_renderer: Option<FileEntryRenderer>,
    toolbar_slot: Option<AnyElement>,
    row_height: f32,
    focus_handle: Option<FocusHandle>,
    theme: Option<Theme>,
    styles: StyleProps,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for FileExplorer {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileExplorer")
            .field("path", &self.path)
            .field("entries", &self.entries.len())
            .field("error", &self.error)
            .field("selected", &self.selected)
            .finish_non_exhaustive()
    }
}

impl FileExplorer {
    /// New explorer over app-supplied `entries` (no path: no up
    /// row, directory double-clicks only fire `on_open`). The
    /// active global/scoped config is applied over the built-in
    /// defaults (including sort/view defaults), so explicit
    /// `.config(..)`/builders still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, entries: Vec<FileEntry>) -> FileExplorer {
        let mut file_explorer = FileExplorer {
            id: id.into(),
            path: None,
            entries,
            error: None,
            selected: None,
            on_select: None,
            on_open: None,
            on_navigate: None,
            sort: None,
            on_sort: None,
            view_mode: FileViewMode::List,
            breadcrumbs: true,
            entry_renderer: None,
            toolbar_slot: None,
            row_height: 36.0,
            focus_handle: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Grid),
        };
        let defaults = crate::config::current().file_explorer.clone();
        if let Some(v) = defaults.view_mode {
            file_explorer.view_mode = v;
        }
        if let Some(v) = defaults.sort {
            file_explorer.sort = Some(v);
        }
        if let Some(v) = defaults.breadcrumbs {
            file_explorer.breadcrumbs = v;
        }
        if let Some(v) = defaults.row_height {
            file_explorer.row_height = crate::motion::sanitize(v).max(1.0);
        }
        if let Some(motion) = defaults.motion {
            file_explorer.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            file_explorer.effect = Some(*effect);
        }
        file_explorer.config((*crate::config::current().file_explorer).clone())
    }

    /// Explorer over the directory at `path`, read with
    /// `std::fs` **now** (builder/construction time, not render
    /// time). The listing is a snapshot: rebuild to refresh.
    #[must_use]
    pub fn from_path(id: impl Into<ElementId>, path: impl Into<PathBuf>) -> FileExplorer {
        let path = path.into();
        match read_entries(&path) {
            Ok(entries) => FileExplorer {
                path: Some(path),
                entries,
                error: None,
                ..FileExplorer::new(id, Vec::new())
            },
            Err(error) => FileExplorer {
                path: Some(path),
                entries: Vec::new(),
                error: Some(error),
                ..FileExplorer::new(id, Vec::new())
            },
        }
    }

    /// Replace/supply the entry listing (app-driven mode).
    #[must_use]
    pub fn entries(mut self, entries: Vec<FileEntry>) -> FileExplorer {
        self.entries = entries;
        self.error = None;
        self
    }

    /// Current directory path (path-based mode only).
    #[must_use]
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Read error from [`FileExplorer::from_path`], when any.
    #[must_use]
    pub fn error(&self) -> Option<&str> {
        self.error.as_deref()
    }

    /// Controlled selected entry index.
    #[must_use]
    pub fn selected(mut self, selected: Option<usize>) -> FileExplorer {
        self.selected = selected;
        self
    }

    /// Selection handler (click, keyboard, semantic Select).
    #[must_use]
    pub fn on_select(
        mut self,
        handler: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> FileExplorer {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Open handler: double-click (or semantic Invoke) on an entry.
    #[must_use]
    pub fn on_open(
        mut self,
        handler: impl Fn(FileEntry, &mut Window, &mut App) + 'static,
    ) -> FileExplorer {
        self.on_open = Some(Rc::new(handler));
        self
    }

    /// Navigation handler: up-row click, or double-clicking a
    /// directory in path-based mode (also fires `on_open`).
    /// The owner rebuilds with `FileExplorer::from_path(target)`.
    #[must_use]
    pub fn on_navigate(
        mut self,
        handler: impl Fn(PathBuf, &mut Window, &mut App) + 'static,
    ) -> FileExplorer {
        self.on_navigate = Some(Rc::new(handler));
        self
    }

    /// Sort the display copy by `field`/`direction`
    /// (directories first, name tie-break). Unset (default)
    /// preserves the supplied/read order exactly. When set,
    /// `selected`/`on_select` index the sorted display order.
    #[must_use]
    pub fn sort_by(mut self, field: FileSortField, direction: FileSortDirection) -> FileExplorer {
        self.sort = Some((field, direction));
        self
    }

    /// Header-click sort handler `(field, direction)`: clicking
    /// the active column toggles direction, another column
    /// starts ascending. The owner rebuilds with
    /// [`FileExplorer::sort_by`]. Inert without a handler.
    #[must_use]
    pub fn on_sort(
        mut self,
        handler: impl Fn(FileSortField, FileSortDirection, &mut Window, &mut App) + 'static,
    ) -> FileExplorer {
        self.on_sort = Some(Rc::new(handler));
        self
    }

    /// View mode: list rows (default) or grid icon tiles.
    #[must_use]
    pub fn view_mode(mut self, mode: FileViewMode) -> FileExplorer {
        self.view_mode = mode;
        self
    }

    /// Show the breadcrumbs segments row in path-based mode
    /// (default true; segments call `on_navigate` when set).
    #[must_use]
    pub fn breadcrumbs(mut self, show: bool) -> FileExplorer {
        self.breadcrumbs = show;
        self
    }

    /// Row height in logical px (default 36).
    #[must_use]
    pub fn row_height(mut self, height: f32) -> FileExplorer {
        self.row_height = crate::motion::sanitize(height).max(1.0);
        self
    }

    /// Focus handle for keyboard navigation (tab stop).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> FileExplorer {
        self.focus_handle = Some(handle);
        self
    }

    /// Apply a reusable [`FileExplorerConfig`]: only set fields are applied;
    /// later builders override the config.
    #[must_use]
    pub fn config(mut self, config: FileExplorerConfig) -> FileExplorer {
        if let Some(v) = config.view_mode {
            self.view_mode = v;
        }
        if let Some(v) = config.sort {
            self.sort = Some(v);
        }
        if let Some(v) = config.breadcrumbs {
            self.breadcrumbs = v;
        }
        if let Some(v) = config.row_height {
            self.row_height = crate::motion::sanitize(v).max(1.0);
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
    pub fn theme(mut self, theme: Theme) -> FileExplorer {
        self.theme = Some(theme);
        self
    }

    /// Motion with explicit trigger (whole-explorer config-level motion).
    #[must_use]
    pub fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> FileExplorer {
        self.motion = Some((config, trigger));
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> FileExplorer {
        self.motion = Some((config, crate::motion::AnimationTrigger::Mount));
        self
    }

    /// Surface effect for the whole explorer.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> FileExplorer {
        self.effect = Some(effect);
        self
    }

    /// Reusable style overrides for the container.
    #[must_use]
    pub fn style(mut self, style: crate::style::Style) -> FileExplorer {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Accessible name for the container.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> FileExplorer {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Custom renderer for each entry's row/tile content
    /// `(entry, view_mode, theme)`; defaults to the built-in
    /// icon/name/size/modified rows (list) or icon tiles
    /// (grid). Navigation, sorting, selection, and open
    /// behavior are unchanged: the component still emits the
    /// row/tile frame, selection background, click handlers,
    /// and the single GridRow accessible node per entry, so
    /// the renderer must not add its own accessible row
    /// wrapper. In list mode the renderer owns the column
    /// layout (use [`format_file_size`] / [`format_file_time`]
    /// for the meta text); in grid mode it fills the tile.
    #[must_use]
    pub fn entry_renderer(
        mut self,
        renderer: impl Fn(&FileEntry, FileViewMode, &Theme) -> AnyElement + 'static,
    ) -> FileExplorer {
        self.entry_renderer = Some(Rc::new(renderer));
        self
    }

    /// Toolbar slot rendered as a row above the breadcrumbs /
    /// header chrome (the only above-listing chrome rows that
    /// exist). The slot element owns its own content and
    /// accessibility; no footer slot exists because the
    /// explorer has no footer chrome row.
    #[must_use]
    pub fn toolbar_slot(mut self, element: impl IntoElement) -> FileExplorer {
        self.toolbar_slot = Some(element.into_any_element());
        self
    }
}

/// Column widths: name flexes, size/modified fixed.
const SIZE_WIDTH: f32 = 100.0;
const MODIFIED_WIDTH: f32 = 170.0;
/// Grid-mode tile size in logical px.
const TILE_WIDTH: f32 = 128.0;
const TILE_HEIGHT: f32 = 96.0;

impl IntoElement for FileExplorer {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let toolbar_slot = self.toolbar_slot.take();
        let entry_renderer = self.entry_renderer.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let row_height = px(self.row_height.max(1.0));
        let selected = self.selected;
        let on_select = self.on_select.clone();
        let on_open = self.on_open.clone();
        let on_navigate = self.on_navigate.clone();
        let on_sort = self.on_sort.clone();
        let sort = self.sort;
        let is_grid = self.view_mode == FileViewMode::Grid;
        // Display order: historical order unless sort_by is set.
        let display_entries: Vec<FileEntry> = match sort {
            Some(state) => sorted_entries(&self.entries, state),
            None => self.entries.clone(),
        };

        // Header row (index -1): Name | Size | Modified.
        let mut header = div()
            .flex()
            .flex_row()
            .items_center()
            .border_b_1()
            .border_color(colors.get(SemanticColor::Border));
        for (column_ix, label) in ["Name", "Size", "Modified"].iter().enumerate() {
            let is_name = column_ix == 0;
            let field = match column_ix {
                0 => FileSortField::Name,
                1 => FileSortField::Size,
                _ => FileSortField::Modified,
            };
            let arrow = match sort {
                Some((active, FileSortDirection::Ascending)) if active == field => " ↑",
                Some((active, FileSortDirection::Descending)) if active == field => " ↓",
                _ => "",
            };
            let cell_label = format!("{}{}", label, arrow);
            let cell = div()
                .id(ElementId::NamedChild(
                    Arc::new(ElementId::NamedChild(
                        Arc::new(comp_id.clone()),
                        "header".into(),
                    )),
                    column_ix.to_string().into(),
                ))
                .flex()
                .items_center()
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(2.0))
                .cursor(if on_sort.is_some() {
                    CursorStyle::PointingHand
                } else {
                    CursorStyle::Arrow
                })
                .text_color(colors.get(SemanticColor::MutedForeground))
                .child(cell_label.clone());
            let cell = if is_name {
                cell.flex_1().min_w(px(0.0))
            } else if column_ix == 1 {
                cell.flex_none().w(px(SIZE_WIDTH)).justify_end()
            } else {
                cell.flex_none().w(px(MODIFIED_WIDTH))
            };
            let cell = if let Some(handler) = &on_sort {
                let handler = handler.clone();
                let (next_field, next_direction) = next_sort(sort, field);
                cell.on_click(move |_event, window, cx| {
                    handler(next_field, next_direction, window, cx);
                })
            } else {
                cell
            };
            let mut cell_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
            cell_info.name = Some((*label).into());
            cell_info.grid_row = Some(-1);
            cell_info.grid_column = Some(column_ix as i32);
            cell_info.grid_row_span = Some(1);
            cell_info.grid_column_span = Some(1);
            header = header.child(wrap_accessible(cell.into_any_element(), cell_info, None));
        }

        // List: vertical column. Grid: wrapping row of tiles
        // (full-width up/error rows keep their own line).
        let mut body = if is_grid {
            div()
                .id((comp_id.clone(), "body"))
                .flex()
                .flex_row()
                .flex_wrap()
                .items_start()
                .gap(tokens.spacing(2.0))
                .p(tokens.spacing(2.0))
                .overflow_y_scroll()
        } else {
            div()
                .id((comp_id.clone(), "body"))
                .flex()
                .flex_col()
                .overflow_y_scroll()
        };

        // Up-level row (path-based mode with a parent).
        if let (Some(path), Some(navigate)) = (&self.path, &on_navigate) {
            let navigate = navigate.clone();
            if let Some(parent) = path.parent() {
                let parent = parent.to_path_buf();
                let up = div()
                    .id(ElementId::NamedChild(
                        Arc::new(ElementId::NamedChild(
                            Arc::new(comp_id.clone()),
                            "up".into(),
                        )),
                        "up".into(),
                    ))
                    .flex()
                    .flex_row()
                    .w_full()
                    .items_center()
                    .h(row_height)
                    .px(tokens.spacing(2.0))
                    .cursor(CursorStyle::PointingHand)
                    .text_color(colors.get(SemanticColor::Foreground))
                    .child("⬆  ..")
                    .on_click(move |_event, window, cx| {
                        navigate(parent.clone(), window, cx);
                    });
                let mut up_info = AccessibilityInfo::for_role(SemanticRole::GridRow);
                up_info.name = Some("Up one level".into());
                up_info.grid_row = Some(-2);
                up_info.grid_row_span = Some(1);
                up_info.grid_column_span = Some(1);
                body = body.child(wrap_accessible(up.into_any_element(), up_info, None));
            }
        }

        // Error caption (failed construction-time read).
        if let Some(error) = &self.error {
            body = body.child(
                div()
                    .flex()
                    .flex_row()
                    .w_full()
                    .items_center()
                    .px(tokens.spacing(2.0))
                    .py(tokens.spacing(2.0))
                    .text_color(colors.get(SemanticColor::Destructive))
                    .child(format!("Could not read directory: {error}")),
            );
        } else if display_entries.is_empty() {
            body = body.child(
                div()
                    .flex()
                    .flex_row()
                    .w_full()
                    .items_center()
                    .px(tokens.spacing(2.0))
                    .py(tokens.spacing(2.0))
                    .text_color(colors.get(SemanticColor::MutedForeground))
                    .child("No entries"),
            );
        }

        for (row_ix, entry) in display_entries.iter().enumerate() {
            let is_selected = selected == Some(row_ix);
            let name_text = if entry.is_dir {
                format!("📁 {}", entry.name)
            } else {
                format!("📄 {}", entry.name)
            };
            let size_text = entry
                .size
                .map(format_file_size)
                .unwrap_or_else(|| "—".to_string());
            let modified_text = entry
                .modified
                .map(format_file_time)
                .unwrap_or_else(|| "—".to_string());
            // Inner content only: the frame below still owns
            // the row/tile id, cursor, selection background,
            // click handlers, and the GridRow accessible node.
            let entry_content: AnyElement = match &entry_renderer {
                Some(renderer) => renderer(entry, self.view_mode, &theme),
                None => {
                    if is_grid {
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .gap(tokens.spacing(1.0))
                            .child(div().child(if entry.is_dir { "📁" } else { "📄" }))
                            .child(div().overflow_hidden().child(entry.name.clone()))
                            .into_any_element()
                    } else {
                        div()
                            .flex()
                            .flex_row()
                            .flex_1()
                            .min_w(px(0.0))
                            .items_center()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w(px(0.0))
                                    .flex()
                                    .items_center()
                                    .px(tokens.spacing(2.0))
                                    .child(name_text.clone()),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(SIZE_WIDTH))
                                    .flex()
                                    .justify_end()
                                    .items_center()
                                    .px(tokens.spacing(2.0))
                                    .child(size_text.clone()),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .w(px(MODIFIED_WIDTH))
                                    .flex()
                                    .items_center()
                                    .px(tokens.spacing(2.0))
                                    .child(modified_text.clone()),
                            )
                            .into_any_element()
                    }
                }
            };
            let mut row_element = if is_grid {
                div()
                    .id(ElementId::NamedChild(
                        Arc::new(ElementId::NamedChild(
                            Arc::new(comp_id.clone()),
                            "row".into(),
                        )),
                        row_ix.to_string().into(),
                    ))
                    .flex()
                    .flex_col()
                    .flex_none()
                    .w(px(TILE_WIDTH))
                    .h(px(TILE_HEIGHT))
                    .items_center()
                    .justify_center()
                    .gap(tokens.spacing(1.0))
                    .p(tokens.spacing(2.0))
                    .rounded_md()
                    .cursor(CursorStyle::PointingHand)
                    .text_color(if is_selected {
                        colors.get(SemanticColor::PrimaryForeground)
                    } else {
                        colors.get(SemanticColor::Foreground)
                    })
                    .child(entry_content)
            } else {
                div()
                    .id(ElementId::NamedChild(
                        Arc::new(ElementId::NamedChild(
                            Arc::new(comp_id.clone()),
                            "row".into(),
                        )),
                        row_ix.to_string().into(),
                    ))
                    .flex()
                    .flex_row()
                    .items_center()
                    .h(row_height)
                    .cursor(CursorStyle::PointingHand)
                    .text_color(if is_selected {
                        colors.get(SemanticColor::PrimaryForeground)
                    } else {
                        colors.get(SemanticColor::Foreground)
                    })
                    .child(entry_content)
            };

            if is_selected {
                row_element = row_element.bg(colors.primary);
            }
            if on_select.is_some() || on_open.is_some() || on_navigate.is_some() {
                let select_handler = on_select.clone();
                let open_handler = on_open.clone();
                let navigate_handler = on_navigate.clone();
                let entry_snapshot = entry.clone();
                let entry_is_dir = entry.is_dir;
                let entry_path = entry.path.clone();
                row_element = row_element.on_click(move |event, window, cx| {
                    let double = matches!(event, gpui::ClickEvent::Mouse(mouse) if mouse.up.click_count >= 2);
                    if let Some(handler) = &select_handler {
                        handler(row_ix, window, cx);
                    }
                    if double {
                        if let Some(handler) = &open_handler {
                            handler(entry_snapshot.clone(), window, cx);
                        }
                        if entry_is_dir {
                            if let Some(navigate) = &navigate_handler {
                                navigate(entry_path.clone(), window, cx);
                            }
                        }
                    }
                });
            }
            let mut row_info = AccessibilityInfo::for_role(SemanticRole::GridRow);
            row_info.grid_row = Some(row_ix as i32);
            row_info.grid_row_span = Some(1);
            row_info.grid_column_span = Some(1);
            row_info.selected = Some(is_selected);
            let row_handler: SemanticActionHandler = {
                let select_handler = on_select.clone();
                let open_handler = on_open.clone();
                let navigate_handler = on_navigate.clone();
                let entry_snapshot = entry.clone();
                let entry_is_dir = entry.is_dir;
                let entry_path = entry.path.clone();
                Rc::new(move |action, _bounds, window, cx| match action {
                    SemanticAction::Select => match &select_handler {
                        Some(handler) => {
                            handler(row_ix, window, cx);
                            Ok(())
                        }
                        None => Err(ActionError::Unsupported),
                    },
                    SemanticAction::Invoke => {
                        if let Some(handler) = &open_handler {
                            handler(entry_snapshot.clone(), window, cx);
                        }
                        if entry_is_dir {
                            if let Some(navigate) = &navigate_handler {
                                navigate(entry_path.clone(), window, cx);
                            }
                        }
                        if open_handler.is_some() || navigate_handler.is_some() {
                            Ok(())
                        } else {
                            Err(ActionError::Unsupported)
                        }
                    }
                    _ => Err(ActionError::Unsupported),
                })
            };
            body = body.child(wrap_accessible_with_actions(
                row_element.into_any_element(),
                row_info,
                None,
                row_handler,
            ));
        }

        let row_count = display_entries.len();
        let body_wrap = div().flex_1().min_h(px(0.0)).child(body);

        // Breadcrumbs segments row (path-based mode only):
        // ancestors of the current path; segments navigate
        // when an on_navigate handler is attached.
        let mut breadcrumbs_row: Option<AnyElement> = None;
        if self.breadcrumbs {
            if let Some(path) = &self.path {
                let segments = path_segments(path);
                let last_ix = segments.len().saturating_sub(1);
                let mut row = div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(tokens.spacing(1.0))
                    .px(tokens.spacing(2.0))
                    .py(tokens.spacing(1.0))
                    .border_b_1()
                    .border_color(colors.get(SemanticColor::Border));
                for (seg_ix, (target, label)) in segments.into_iter().enumerate() {
                    if seg_ix > 0 {
                        row = row.child(
                            div()
                                .text_color(colors.get(SemanticColor::MutedForeground))
                                .child("›"),
                        );
                    }
                    let is_current = seg_ix == last_ix;
                    let mut segment_el = div()
                        .id(ElementId::NamedChild(
                            Arc::new(ElementId::NamedChild(
                                Arc::new(comp_id.clone()),
                                "crumb".into(),
                            )),
                            seg_ix.to_string().into(),
                        ))
                        .flex_none()
                        .cursor(if on_navigate.is_some() {
                            CursorStyle::PointingHand
                        } else {
                            CursorStyle::Arrow
                        })
                        .text_color(if is_current {
                            colors.get(SemanticColor::Foreground)
                        } else {
                            colors.get(SemanticColor::MutedForeground)
                        })
                        .child(label.clone());
                    if let Some(navigate) = &on_navigate {
                        let navigate = navigate.clone();
                        segment_el = segment_el.on_click(move |_event, window, cx| {
                            navigate(target.clone(), window, cx);
                        });
                        let mut seg_info = AccessibilityInfo::for_role(SemanticRole::Link);
                        seg_info.name = Some(label.into());
                        row = row.child(wrap_accessible(
                            segment_el.into_any_element(),
                            seg_info,
                            None,
                        ));
                    } else {
                        row = row.child(segment_el);
                    }
                }
                breadcrumbs_row = Some(row.into_any_element());
            }
        }

        let mut column = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0));
        if let Some(toolbar) = toolbar_slot {
            column = column.child(toolbar);
        }
        if let Some(crumbs) = breadcrumbs_row {
            column = column.child(crumbs);
        }
        if !is_grid {
            column = column.child(header);
        }
        column = column.child(body_wrap);
        if let Some(focus) = &self.focus_handle {
            column = column.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            column = column.focus(move |style| style.border_color(ring));
        }
        if self.focus_handle.is_some() && on_select.is_some() {
            let handler = on_select.clone().unwrap();
            column = column.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let next = match event.keystroke.key.as_str() {
                    "down" => Some(selected.unwrap_or(0).saturating_add(1)),
                    "up" => Some(selected.unwrap_or(0).saturating_sub(1)),
                    "home" => Some(0),
                    "end" => Some(row_count.saturating_sub(1)),
                    _ => None,
                };
                if let Some(next) = next {
                    if row_count > 0 {
                        handler(next.min(row_count - 1), window, cx);
                    }
                }
            });
        }
        let element = self
            .styles
            .apply_all(column, &theme, false)
            .into_any_element();
        wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                element,
                Some(&comp_id),
                self.motion,
                self.effect,
                self.theme.clone(),
            ),
            self.accessibility.clone(),
            self.focus_handle.clone(),
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for FileExplorerConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for FileExplorerConfig {
    fn merged(self, other: FileExplorerConfig) -> FileExplorerConfig {
        FileExplorerConfig {
            view_mode: other.view_mode.or(self.view_mode),
            sort: other.sort.or(self.sort),
            breadcrumbs: other.breadcrumbs.or(self.breadcrumbs),
            row_height: other.row_height.or(self.row_height),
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
