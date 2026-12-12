//! LoadingOverlay: region-scoped busy presentation over a
//! child element — a themed scrim with a spinner and optional
//! description. Blocks pointer input to the covered region
//! while loading (when `.block_input(true)`, the default); the
//! rest of the application stays interactive.

use gpui::{
    AnyElement, ElementId, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div,
};

use crate::components::display::spinner::Spinner;
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};

/// Busy overlay over a child region.
pub struct LoadingOverlay {
    id: ElementId,
    theme: Option<Theme>,
    child: Option<AnyElement>,
    loading: bool,
    description: Option<String>,
    block_input: bool,
}

impl std::fmt::Debug for LoadingOverlay {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LoadingOverlay")
            .field("loading", &self.loading)
            .field("block_input", &self.block_input)
            .finish_non_exhaustive()
    }
}

impl LoadingOverlay {
    /// New overlay wrapping `child` with element `id`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, child: impl IntoElement) -> LoadingOverlay {
        LoadingOverlay {
            id: id.into(),
            theme: None,
            child: Some(child.into_any_element()),
            loading: false,
            description: None,
            block_input: true,
        }
    }

    /// Whether the busy presentation is shown.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> LoadingOverlay {
        self.loading = loading;
        self
    }

    /// Optional description under the spinner.
    #[must_use]
    pub fn description(mut self, text: impl Into<String>) -> LoadingOverlay {
        self.description = Some(text.into());
        self
    }

    /// Block pointer input to the covered region while loading
    /// (default true).
    #[must_use]
    pub fn block_input(mut self, block: bool) -> LoadingOverlay {
        self.block_input = block;
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> LoadingOverlay {
        self.theme = Some(theme);
        self
    }
}

impl IntoElement for LoadingOverlay {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let mut root = div().id(self.id.clone()).relative().flex().flex_col();
        if let Some(child) = self.child {
            root = root.child(child);
        }
        if self.loading {
            let mut scrim = div()
                .absolute()
                .inset_0()
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap(tokens.spacing(3.0))
                .bg(theme.colors.get(SemanticColor::Overlay))
                .child(Spinner::new((self.id.clone(), "spinner")).theme(theme.clone()));
            if let Some(description) = &self.description {
                scrim = scrim.child(
                    div()
                        .typography_token(&tokens, TextSize::Sm, Weight::Normal, LineHeight::Snug)
                        .text_theme(&theme, SemanticColor::Foreground)
                        .child(description.clone()),
                );
            }
            if self.block_input {
                scrim = scrim
                    .occlude()
                    .on_mouse_down(gpui::MouseButton::Left, |_event, _window, _cx| {});
            }
            root = root.child(scrim);
        }
        let mut info = crate::accessibility::AccessibilityInfo::for_role(
            crate::accessibility::SemanticRole::Group,
        );
        if self.loading {
            info.description = Some("Loading".into());
        }
        crate::accessibility::wrap_accessible(root.into_any_element(), info, None)
    }
}
