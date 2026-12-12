//! FileInput and Dropzone: native file selection presentation.
//!
//! `FileInputState` owns the selected paths and opens the
//! platform file dialog (`App::prompt_for_paths`) on Browse;
//! cancellation keeps the previous selection. No file contents
//! are read, uploaded or sent anywhere — PlainUI only reports
//! paths. `Dropzone` accepts external file drops
//! (`ExternalPaths`) plus an accessible Browse button.

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::rc::Rc;

use gpui::{
    App, AppContext, Context, ExternalPaths, InteractiveElement, IntoElement, ParentElement,
    Styled, Window, div, px,
};

use crate::components::actions::button::Button;
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};

/// File selection handler receiving the selected paths.
pub type FileInputSelectHandler = Rc<dyn Fn(&[PathBuf], &mut Window, &mut App) + 'static>;

/// Dropzone Browse-button handler.
pub(crate) type DropzoneBrowseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// File input entity (owns the selected-path list).
pub struct FileInputState {
    paths: RefCell<Vec<PathBuf>>,
    multiple: Cell<bool>,
    directories: Cell<bool>,
    prompt: RefCell<Option<String>>,
    accept: RefCell<Vec<String>>,
    disabled: Cell<bool>,
    theme: RefCell<Option<Theme>>,
    on_select: RefCell<Option<FileInputSelectHandler>>,
    weak_self: RefCell<Option<gpui::WeakEntity<FileInputState>>>,
}

impl std::fmt::Debug for FileInputState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FileInputState")
            .field("paths", &self.paths.borrow().len())
            .field("multiple", &self.multiple.get())
            .finish_non_exhaustive()
    }
}

impl FileInputState {
    /// New file input with no selection.
    #[must_use]
    pub fn new(cx: &mut Context<Self>) -> FileInputState {
        let state = FileInputState {
            paths: RefCell::new(Vec::new()),
            multiple: Cell::new(false),
            directories: Cell::new(false),
            prompt: RefCell::new(None),
            accept: RefCell::new(Vec::new()),
            disabled: Cell::new(false),
            theme: RefCell::new(None),
            on_select: RefCell::new(None),
            weak_self: RefCell::new(None),
        };
        *state.weak_self.borrow_mut() = Some(cx.weak_entity());
        state
    }

    /// Selected paths (empty until the user picks files).
    #[must_use]
    pub fn paths(&self) -> Vec<PathBuf> {
        self.paths.borrow().clone()
    }

    /// Set the selection programmatically (no callback).
    pub fn set_paths(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        *self.paths.borrow_mut() = paths;
        cx.notify();
    }

    /// Clear the selection.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.set_paths(Vec::new(), cx);
    }

    /// Apply a dialog result (shared by Browse and Dropzone
    /// integration): replaces the selection, fires `on_select`.
    pub fn apply_paths(&mut self, paths: Vec<PathBuf>, window: &mut Window, app: &mut App) {
        *self.paths.borrow_mut() = if self.multiple.get() {
            paths
        } else {
            paths.into_iter().take(1).collect()
        };
        if let Some(handler) = &*self.on_select.borrow() {
            let selected = self.paths.borrow().clone();
            handler(&selected, window, app);
        }
    }

    /// Open the platform dialog and apply the result
    /// asynchronously (cancellation keeps the selection).
    pub fn browse(&self, window: &mut Window, app: &mut App) {
        let Some(weak) = self.weak_self.borrow().clone() else {
            return;
        };
        Self::browse_async(
            weak,
            window.window_handle(),
            self.multiple.get(),
            self.directories.get(),
            self.prompt.borrow().clone(),
            self.accept.borrow().clone(),
            app,
        );
    }

    /// Dialog options currently configured (multiple,
    /// directories, prompt) — for owners that drive the dialog
    /// from their own event handlers.
    #[must_use]
    pub fn dialog_options(&self) -> (bool, bool, Option<String>) {
        (
            self.multiple.get(),
            self.directories.get(),
            self.prompt.borrow().clone(),
        )
    }

    /// Open the dialog for `weak`'s entity and apply the result
    /// (usable from handlers that cannot nest an entity update
    /// around `browse`).
    pub fn browse_via(
        weak: gpui::WeakEntity<FileInputState>,
        window_handle: gpui::AnyWindowHandle,
        multiple: bool,
        directories: bool,
        prompt: Option<String>,
        app: &mut App,
    ) {
        Self::browse_via_filtered(
            weak,
            window_handle,
            multiple,
            directories,
            prompt,
            Vec::new(),
            app,
        );
    }

    /// [`Self::browse_via`] with an extension allow-list (see
    /// [`Self::accept_extensions`]).
    pub fn browse_via_filtered(
        weak: gpui::WeakEntity<FileInputState>,
        window_handle: gpui::AnyWindowHandle,
        multiple: bool,
        directories: bool,
        prompt: Option<String>,
        accept: Vec<String>,
        app: &mut App,
    ) {
        Self::browse_async(
            weak,
            window_handle,
            multiple,
            directories,
            prompt,
            accept,
            app,
        );
    }

    fn browse_async(
        weak: gpui::WeakEntity<FileInputState>,
        window_handle: gpui::AnyWindowHandle,
        multiple: bool,
        directories: bool,
        prompt: Option<String>,
        accept: Vec<String>,
        app: &mut App,
    ) {
        let receiver = app.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories,
            multiple,
            prompt: prompt.map(Into::into),
        });
        app.spawn(async move |acx| {
            if let Ok(Ok(Some(paths))) = receiver.await {
                let paths: Vec<PathBuf> = if accept.is_empty() {
                    paths
                } else {
                    paths
                        .into_iter()
                        .filter(|path| {
                            path.is_dir()
                                || path.extension().is_some_and(|ext| {
                                    accept
                                        .iter()
                                        .any(|a| a == &ext.to_string_lossy().to_ascii_lowercase())
                                })
                        })
                        .collect()
                };
                if paths.is_empty() {
                    return;
                }
                let _ = acx.update_window(window_handle, |_view, window, app| {
                    // Entity update and the handler call cannot nest
                    // (both need `app` mutably), so apply inside the
                    // update, then fire the handler afterwards.
                    let applied = weak.update(app, |this, cx| {
                        let selected: Vec<PathBuf> = if this.multiple.get() {
                            paths.clone()
                        } else {
                            paths.iter().take(1).cloned().collect()
                        };
                        (*this.paths.borrow_mut()).clone_from(&selected);
                        cx.notify();
                        (selected, this.on_select.borrow().clone())
                    });
                    if let Ok((selected, Some(handler))) = applied {
                        handler(&selected, window, app);
                    }
                });
            }
        })
        .detach();
    }

    // -- configuration builders --

    /// Allow multiple selection.
    #[must_use]
    pub fn multiple(self, multiple: bool) -> FileInputState {
        self.multiple.set(multiple);
        self
    }

    /// Allow selecting directories as well as files.
    #[must_use]
    pub fn directories(self, directories: bool) -> FileInputState {
        self.directories.set(directories);
        self
    }

    /// Restrict the selection to these extensions (e.g.
    /// `vec!["png".into(), "jpg".into()]`; leading dots are
    /// stripped, matching is case-insensitive). The platform
    /// dialog itself still lists all files (GPUI exposes no
    /// dialog filter), so non-matching picks are filtered out
    /// afterwards and never applied (directories always pass
    /// when directory selection is enabled).
    #[must_use]
    pub fn accept_extensions(self, extensions: Vec<String>) -> FileInputState {
        *self.accept.borrow_mut() = extensions
            .into_iter()
            .map(|e| e.trim_start_matches('.').to_ascii_lowercase())
            .filter(|e| !e.is_empty())
            .collect();
        self
    }

    /// Dialog prompt title.
    #[must_use]
    pub fn prompt(self, prompt: impl Into<String>) -> FileInputState {
        *self.prompt.borrow_mut() = Some(prompt.into());
        self
    }

    /// Disabled state (Browse blocked).
    #[must_use]
    pub fn disabled(self, disabled: bool) -> FileInputState {
        self.disabled.set(disabled);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(self, theme: Theme) -> FileInputState {
        *self.theme.borrow_mut() = Some(theme);
        self
    }

    /// Selection handler.
    #[must_use]
    pub fn on_select(
        self,
        handler: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static,
    ) -> FileInputState {
        *self.on_select.borrow_mut() = Some(Rc::new(handler));
        self
    }
}

impl gpui::Render for FileInputState {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = resolve_theme(self.theme.borrow().clone());
        let tokens = theme.tokens.clone();
        let disabled = self.disabled.get();
        let paths = self.paths.borrow().clone();
        #[allow(clippy::expect_used)] // weak_self is set in new() before render
        let weak = self
            .weak_self
            .borrow()
            .clone()
            .expect("weak_self set in new()");

        let mut column = div()
            .id(gpui::ElementId::View(cx.entity_id()))
            .flex()
            .flex_col()
            .gap(tokens.spacing(2.0));
        let browse_weak = weak.clone();
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0));
        row = row.child(
            Button::with_id(
                gpui::ElementId::NamedChild(
                    std::sync::Arc::new(gpui::ElementId::View(cx.entity_id())),
                    gpui::SharedString::from("browse"),
                ),
                "Browse…",
            )
            .theme(theme.clone())
            .disabled(disabled)
            .on_click(move |_event, window, app| {
                let config = browse_weak.update(app, |this, _cx| {
                    (
                        this.multiple.get(),
                        this.directories.get(),
                        this.prompt.borrow().clone(),
                        this.accept.borrow().clone(),
                    )
                });
                if let Ok((multiple, directories, prompt, accept)) = config {
                    FileInputState::browse_async(
                        browse_weak.clone(),
                        window.window_handle(),
                        multiple,
                        directories,
                        prompt,
                        accept,
                        app,
                    );
                }
            }),
        );
        if !paths.is_empty() {
            let clear_weak = weak.clone();
            row = row.child(
                Button::with_id(
                    gpui::ElementId::NamedChild(
                        std::sync::Arc::new(gpui::ElementId::View(cx.entity_id())),
                        gpui::SharedString::from("clear"),
                    ),
                    "Clear",
                )
                .variant(crate::components::actions::button::ButtonVariant::Ghost)
                .size(crate::components::actions::button::ButtonSize::Sm)
                .theme(theme.clone())
                .disabled(disabled)
                .on_click(move |_event, _window, app| {
                    let _ = clear_weak.update(app, FileInputState::clear);
                }),
            );
        }
        column = column.child(row);
        if paths.is_empty() {
            column = column.child(
                div()
                    .typography_token(&tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::MutedForeground)
                    .child(if disabled {
                        "Selection disabled"
                    } else {
                        "No files selected"
                    }),
            );
        } else {
            for path in &paths {
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                column = column.child(
                    div()
                        .typography_token(&tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                        .text_theme(&theme, SemanticColor::Foreground)
                        .child(name),
                );
            }
        }
        column.into_any_element()
    }
}

/// Drag-and-drop file area with an accessible Browse button.
pub struct Dropzone {
    theme: Option<Theme>,
    title: String,
    description: Option<String>,
    disabled: bool,
    on_drop: Option<FileInputSelectHandler>,
    on_browse: Option<DropzoneBrowseHandler>,
    accept: Vec<String>,
    id: gpui::ElementId,
}

impl Dropzone {
    /// New dropzone with element `id` and a title line.
    #[must_use]
    pub fn new(id: impl Into<gpui::ElementId>, title: impl Into<String>) -> Dropzone {
        Dropzone {
            theme: None,
            title: title.into(),
            description: None,
            disabled: false,
            on_drop: None,
            on_browse: None,
            accept: Vec::new(),
            id: id.into(),
        }
    }

    /// Description under the title.
    #[must_use]
    pub fn description(mut self, text: impl Into<String>) -> Dropzone {
        self.description = Some(text.into());
        self
    }

    /// Disabled state (drops and Browse blocked).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Dropzone {
        self.disabled = disabled;
        self
    }

    /// Drop handler receiving the dropped paths (non-empty only).
    #[must_use]
    pub fn on_drop(
        mut self,
        handler: impl Fn(&[PathBuf], &mut Window, &mut App) + 'static,
    ) -> Dropzone {
        self.on_drop = Some(Rc::new(handler));
        self
    }

    /// Browse button handler (the accessible alternative to
    /// dragging). Shown only when set.
    #[must_use]
    pub fn on_browse(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Dropzone {
        self.on_browse = Some(Rc::new(handler));
        self
    }

    /// Restrict dropped paths to these extensions (see
    /// `FileInputState::accept_extensions`); a drop with no
    /// matching files does not fire `on_drop`.
    #[must_use]
    pub fn accept_extensions(mut self, extensions: Vec<String>) -> Dropzone {
        self.accept = extensions
            .into_iter()
            .map(|e| e.trim_start_matches('.').to_ascii_lowercase())
            .filter(|e| !e.is_empty())
            .collect();
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Dropzone {
        self.theme = Some(theme);
        self
    }
}

impl IntoElement for Dropzone {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let mut zone = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(tokens.spacing(2.0))
            .px(tokens.spacing(6.0))
            .py(tokens.spacing(8.0))
            .rounded_token(&tokens, Radius::Lg)
            .border_1()
            .border_theme(
                &theme,
                if self.disabled {
                    SemanticColor::Disabled
                } else {
                    SemanticColor::Border
                },
            )
            .bg(theme.colors.get(SemanticColor::SurfaceSunken))
            .child(
                div()
                    .typography_token(&tokens, TextSize::Base, Weight::SemiBold, LineHeight::Snug)
                    .text_theme(
                        &theme,
                        if self.disabled {
                            SemanticColor::DisabledForeground
                        } else {
                            SemanticColor::Foreground
                        },
                    )
                    .child(self.title.clone()),
            );
        if let Some(description) = &self.description {
            zone = zone.child(
                div()
                    .typography_token(&tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::MutedForeground)
                    .child(description.clone()),
            );
        }
        if let Some(handler) = &self.on_browse {
            let handler = handler.clone();
            zone = zone.child(
                Button::with_id((self.id.clone(), "browse"), "Browse files")
                    .theme(theme.clone())
                    .disabled(self.disabled)
                    .on_click(move |_event, window, app| {
                        handler(window, app);
                    }),
            );
        }
        if let Some(handler) = &self.on_drop
            && !self.disabled
        {
            let handler = handler.clone();
            let accept = self.accept.clone();
            zone = zone.on_drop(move |paths: &ExternalPaths, window, app| {
                let mut list: Vec<PathBuf> = paths.paths().to_vec();
                if !accept.is_empty() {
                    list.retain(|path| {
                        path.is_dir()
                            || path.extension().is_some_and(|ext| {
                                accept
                                    .iter()
                                    .any(|a| a == &ext.to_string_lossy().to_ascii_lowercase())
                            })
                    });
                }
                if !list.is_empty() {
                    handler(&list, window, app);
                }
            });
        }
        let _ = px(1.0);
        zone.into_any_element()
    }
}
