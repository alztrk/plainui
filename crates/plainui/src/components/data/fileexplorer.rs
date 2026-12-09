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
//! Accessibility: Grid/GridRow/GridCell like DataGrid, with
//! per-row semantic `Select`/`Invoke` (Invoke = open) actions.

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
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

/// Selection handler receiving the selected entry index.
pub type FileSelectHandler = Rc<dyn Fn(usize, &mut Window, &mut App) + 'static>;

/// Open handler receiving the opened entry (double-click / Invoke).
pub type FileOpenHandler = Rc<dyn Fn(FileEntry, &mut Window, &mut App) + 'static>;

/// Navigation handler receiving the target directory path.
pub type FileNavigateHandler = Rc<dyn Fn(PathBuf, &mut Window, &mut App) + 'static>;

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
    /// row, directory double-clicks only fire `on_open`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, entries: Vec<FileEntry>) -> FileExplorer {
        FileExplorer {
            id: id.into(),
            path: None,
            entries,
            error: None,
            selected: None,
            on_select: None,
            on_open: None,
            on_navigate: None,
            row_height: 36.0,
            focus_handle: None,
            theme: None,
            styles: StyleProps::default(),
            motion: None,
            effect: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Grid),
        }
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
}

/// Column widths: name flexes, size/modified fixed.
const SIZE_WIDTH: f32 = 100.0;
const MODIFIED_WIDTH: f32 = 170.0;

impl IntoElement for FileExplorer {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let colors = theme.colors.clone();
        let comp_id = self.id.clone();
        let row_height = px(self.row_height.max(1.0));
        let selected = self.selected;
        let on_select = self.on_select.clone();
        let on_open = self.on_open.clone();
        let on_navigate = self.on_navigate.clone();

        // Header row (index -1): Name | Size | Modified.
        let mut header = div()
            .flex()
            .flex_row()
            .items_center()
            .border_b_1()
            .border_color(colors.get(SemanticColor::Border));
        for (column_ix, label) in ["Name", "Size", "Modified"].iter().enumerate() {
            let is_name = column_ix == 0;
            let cell = div()
                .id(ElementId::NamedChild(
                    Box::new(ElementId::NamedChild(
                        Box::new(comp_id.clone()),
                        "header".into(),
                    )),
                    column_ix.to_string().into(),
                ))
                .flex()
                .items_center()
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(2.0))
                .text_color(colors.get(SemanticColor::MutedForeground))
                .child((*label).to_string());
            let cell = if is_name {
                cell.flex_1().min_w(px(0.0))
            } else if column_ix == 1 {
                cell.flex_none().w(px(SIZE_WIDTH)).justify_end()
            } else {
                cell.flex_none().w(px(MODIFIED_WIDTH))
            };
            let mut cell_info = AccessibilityInfo::for_role(SemanticRole::GridCell);
            cell_info.name = Some((*label).into());
            cell_info.grid_row = Some(-1);
            cell_info.grid_column = Some(column_ix as i32);
            cell_info.grid_row_span = Some(1);
            cell_info.grid_column_span = Some(1);
            header = header.child(wrap_accessible(cell.into_any_element(), cell_info, None));
        }

        let mut body = div()
            .id((comp_id.clone(), "body"))
            .flex()
            .flex_col()
            .overflow_y_scroll();

        // Up-level row (path-based mode with a parent).
        if let (Some(path), Some(navigate)) = (&self.path, &on_navigate) {
            let navigate = navigate.clone();
            if let Some(parent) = path.parent() {
                let parent = parent.to_path_buf();
                let up = div()
                    .id(ElementId::NamedChild(
                        Box::new(ElementId::NamedChild(
                            Box::new(comp_id.clone()),
                            "up".into(),
                        )),
                        "up".into(),
                    ))
                    .flex()
                    .flex_row()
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
                    .items_center()
                    .px(tokens.spacing(2.0))
                    .py(tokens.spacing(2.0))
                    .text_color(colors.get(SemanticColor::Destructive))
                    .child(format!("Could not read directory: {error}")),
            );
        } else if self.entries.is_empty() {
            body = body.child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .px(tokens.spacing(2.0))
                    .py(tokens.spacing(2.0))
                    .text_color(colors.get(SemanticColor::MutedForeground))
                    .child("No entries"),
            );
        }

        for (row_ix, entry) in self.entries.iter().enumerate() {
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
            let mut row_element = div()
                .id(ElementId::NamedChild(
                    Box::new(ElementId::NamedChild(
                        Box::new(comp_id.clone()),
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
                        .child(size_text),
                )
                .child(
                    div()
                        .flex_none()
                        .w(px(MODIFIED_WIDTH))
                        .flex()
                        .items_center()
                        .px(tokens.spacing(2.0))
                        .child(modified_text),
                );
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

        let row_count = self.entries.len();
        let body_wrap = div().flex_1().min_h(px(0.0)).child(body);
        let mut column = div()
            .id(comp_id.clone())
            .flex()
            .flex_col()
            .flex_1()
            .min_h(px(0.0))
            .child(header)
            .child(body_wrap);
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
