//! Unified Semantic Action Engine: the shared activation layer
//! behind mouse, keyboard, accessibility (Windows UIA patterns)
//! and programmatic dispatch.
//!
//! Components register a [`SemanticActionHandler`] against their
//! accessibility path during paint (via `AccessibleElement`); the
//! handler receives the component's transformed bounds plus the
//! window/app exactly like a normal event handler, so mouse,
//! keyboard and accessibility activation all run the *same*
//! component behaviour — no synthetic pointer coordinates.
//!
//! Registration is generation-swept with the frame lifecycle:
//! handlers of unmounted components disappear within a frame and
//! stale dispatch is rejected (`ActionError::NotRegistered`).
//! Reentrancy is safe: dispatch clones the handler `Rc` out of
//! the registry before invoking it, so handlers may re-dispatch.

use gpui::{App, Bounds, ElementId, FocusHandle, Pixels, Window, WindowId};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// A typed semantic action (the contract all input methods share).
#[derive(Clone, Debug, PartialEq)]
pub enum SemanticAction {
    /// Activate (button/menu-item invoke, checkbox toggle-on-activate).
    Invoke,
    /// Toggle checked state.
    Toggle,
    /// Select this item.
    Select,
    /// Add this item to a multi-selection.
    AddToSelection,
    /// Remove this item from a multi-selection.
    RemoveFromSelection,
    /// Set a numeric value directly (range/set-value patterns).
    SetValue(f64),
    /// Increment by the component's step.
    Increment,
    /// Decrement by the component's step.
    Decrement,
    /// Expand a collapsible element.
    Expand,
    /// Collapse an expanded element.
    Collapse,
    /// Move keyboard focus to the element.
    Focus,
    /// Scroll to percentages (0..100; `None` = unchanged axis).
    ScrollTo {
        /// Horizontal percent 0..100.
        horizontal_percent: Option<f64>,
        /// Vertical percent 0..100.
        vertical_percent: Option<f64>,
    },
    /// Scroll the element (or the dispatch target) into view.
    /// `target_automation_id` is set when dispatched to a scroll
    /// container on behalf of one of its items (UIA ScrollItem).
    ScrollIntoView {
        /// Automation id of the item to reveal, if dispatched via container.
        target_automation_id: Option<String>,
    },
    /// Set the text selection (UTF-8 byte offsets for PlainUI
    /// handlers; UIA conversion happens at the provider edge).
    SetTextSelection {
        /// Selection start offset.
        start: usize,
        /// Selection end offset.
        end: usize,
    },
    /// Replace the element's text/value content.
    SetText(String),
    /// Dismiss/close the element.
    Dismiss,
    /// Custom component-specific action.
    Custom(&'static str),
}

/// Typed semantic-action failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionError {
    /// No handler registered for the target (stale/unknown node).
    NotRegistered,
    /// The component is disabled.
    Disabled,
    /// The component is read-only for this action.
    ReadOnly,
    /// The action is not supported by this component.
    Unsupported,
    /// Payload out of range (clamped values are *not* errors;
    /// this is for structurally invalid payloads).
    InvalidValue,
}

impl ActionError {
    /// HRESULT-style code surfaced to UIA callers.
    #[must_use]
    pub const fn hresult(self) -> i32 {
        match self {
            ActionError::NotRegistered => 0x8004_0201u32.cast_signed(), // UIA_E_ELEMENTNOTAVAILABLE
            ActionError::Unsupported => 0x8004_0200u32.cast_signed(),   // UIA_E_NOT_SUPPORTED
            ActionError::Disabled | ActionError::ReadOnly => 0x8007_0005u32.cast_signed(), // E_ACCESSDENIED
            ActionError::InvalidValue => 0x8007_0057u32.cast_signed(), // E_INVALIDARG
        }
    }
}

impl core::fmt::Display for ActionError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ActionError::NotRegistered => write!(f, "semantic action target is not registered"),
            ActionError::Disabled => write!(f, "semantic action target is disabled"),
            ActionError::ReadOnly => write!(f, "semantic action target is read-only"),
            ActionError::Unsupported => write!(f, "semantic action is not supported"),
            ActionError::InvalidValue => write!(f, "semantic action payload is invalid"),
        }
    }
}

impl std::error::Error for ActionError {}

/// Handler registered per element path. Receives the element's
/// current transformed bounds (refreshed every paint).
pub type SemanticActionHandler =
    Rc<dyn Fn(SemanticAction, Bounds<Pixels>, &mut Window, &mut App) -> Result<(), ActionError>>;

struct Entry {
    generation: u64,
    bounds: Bounds<Pixels>,
    focus_handle: Option<FocusHandle>,
    handler: SemanticActionHandler,
}

thread_local! {
    static REGISTRY: RefCell<HashMap<(WindowId, String), Entry>> =
        RefCell::new(HashMap::new());
    static INSTALLED_WINDOWS: RefCell<std::collections::HashSet<WindowId>> =
        RefCell::new(std::collections::HashSet::new());
}

/// Register (or refresh) the handler for one element path.
/// Called from `AccessibleElement` paint; cheap when unchanged
/// (same handler `Rc` + bounds keep the entry allocation-free).
pub(crate) fn register(
    window: &Window,
    path: &[ElementId],
    bounds: Bounds<Pixels>,
    focus_handle: Option<FocusHandle>,
    handler: &SemanticActionHandler,
) {
    let key = (
        window.window_handle().window_id(),
        crate::accessibility::path_key(path),
    );
    let generation = crate::lifecycle::current_generation();
    REGISTRY.with(|registry| {
        let mut registry = registry.borrow_mut();
        match registry.get_mut(&key) {
            Some(entry) => {
                entry.generation = generation;
                entry.bounds = bounds;
                entry.focus_handle = focus_handle;
                entry.handler = handler.clone();
            }
            None => {
                registry.insert(
                    key,
                    Entry {
                        generation,
                        bounds,
                        focus_handle,
                        handler: handler.clone(),
                    },
                );
            }
        }
    });
}

/// Frame-generation sweep (lifecycle callback): drop handlers of
/// components that stopped rendering.
pub(crate) fn sweep_semantic_actions(generation: u64) {
    REGISTRY.with(|registry| {
        registry
            .borrow_mut()
            .retain(|_, entry| generation.saturating_sub(entry.generation) <= 1);
    });
    INSTALLED_WINDOWS.with(|installed| {
        // Window ids of closed windows would linger; drop entries
        // whose handlers all swept away is overkill — the set is
        // bounded by windows ever opened (tiny). Prune by checking
        // registry keys once per sweep is O(n); instead rebuild
        // from live registry keys when it grows past a bound.
        let mut installed = installed.borrow_mut();
        if installed.len() > 64 {
            let live: std::collections::HashSet<WindowId> =
                REGISTRY.with(|registry| registry.borrow().keys().map(|(id, _)| *id).collect());
            installed.retain(|id| live.contains(id));
        }
    });
}

/// Dispatch a semantic action to the element registered under
/// `automation_id` (the accessibility path key). `Focus` is
/// handled generically from the registered focus handle.
/// # Errors
///
/// Returns [`ActionError::NotRegistered`] if no live handler is
/// registered under `automation_id` (unknown or stale generation),
/// [`ActionError::Unsupported`] for `Focus` without a focus handle,
/// or the registered handler's error.
pub fn dispatch(
    window: &mut Window,
    cx: &mut App,
    automation_id: &str,
    action: SemanticAction,
) -> Result<(), ActionError> {
    let window_id = window.window_handle().window_id();
    let key = (window_id, automation_id.to_owned());
    // Clone the handler `Rc` out of the registry first, so a
    // handler may safely re-dispatch (reentrancy) or unregister
    // itself mid-call without borrow hazards.
    let snapshot = REGISTRY.with(|registry| {
        registry.borrow().get(&key).map(|entry| {
            (
                entry.generation,
                entry.bounds,
                entry.focus_handle.clone(),
                entry.handler.clone(),
            )
        })
    });
    let Some((generation, bounds, focus_handle, handler)) = snapshot else {
        return Err(ActionError::NotRegistered);
    };
    if crate::lifecycle::current_generation().saturating_sub(generation) > 1 {
        return Err(ActionError::NotRegistered);
    }
    if matches!(action, SemanticAction::Focus) {
        if let Some(handle) = focus_handle {
            handle.focus(window, cx);
            return Ok(());
        }
        return Err(ActionError::Unsupported);
    }
    handler(action, bounds, window, cx)
}

/// Programmatic convenience: dispatch by element path.
/// # Errors
///
/// Returns the errors of [`dispatch`] for the element at `path`.
pub fn dispatch_to_path(
    window: &mut Window,
    cx: &mut App,
    path: &[ElementId],
    action: SemanticAction,
) -> Result<(), ActionError> {
    let key = crate::accessibility::path_key(path);
    dispatch(window, cx, &key, action)
}

/// Whether an automation id currently has a live handler.
#[must_use]
pub fn has_handler(window: &Window, automation_id: &str) -> bool {
    let key = (window.window_handle().window_id(), automation_id.to_owned());
    REGISTRY.with(|registry| registry.borrow().contains_key(&key))
}

/// Install the GPUI-side semantic-action dispatcher for this
/// window (idempotent; called from the accessibility sync path).
pub(crate) fn ensure_installed(window: &mut Window) {
    let window_id = window.window_handle().window_id();
    let fresh = INSTALLED_WINDOWS.with(|installed| installed.borrow_mut().insert(window_id));
    if !fresh {
        return;
    }
    window.set_semantic_action_handler(std::rc::Rc::new(
        |request: &gpui::SemanticActionRequest, window: &mut Window, cx: &mut App| {
            let Some(action) = from_gpui_request(request) else {
                return ActionError::Unsupported.hresult();
            };
            match dispatch(window, cx, &request.automation_id, action) {
                Ok(()) => 0,
                Err(error) => error.hresult(),
            }
        },
    ));
}

#[allow(clippy::cast_possible_truncation)] // selection offsets arrive as integral f64 byte offsets; the fraction is truncated then range-checked by try_from
fn from_gpui_request(request: &gpui::SemanticActionRequest) -> Option<SemanticAction> {
    Some(match request.kind {
        gpui::SemanticActionKind::Invoke => SemanticAction::Invoke,
        gpui::SemanticActionKind::Toggle => SemanticAction::Toggle,
        gpui::SemanticActionKind::Select => SemanticAction::Select,
        gpui::SemanticActionKind::AddToSelection => SemanticAction::AddToSelection,
        gpui::SemanticActionKind::RemoveFromSelection => SemanticAction::RemoveFromSelection,
        gpui::SemanticActionKind::SetValue => match &request.text {
            Some(text) => SemanticAction::SetText(text.clone()),
            None => SemanticAction::SetValue(request.value?),
        },
        gpui::SemanticActionKind::Increment => SemanticAction::Increment,
        gpui::SemanticActionKind::Decrement => SemanticAction::Decrement,
        gpui::SemanticActionKind::Expand => SemanticAction::Expand,
        gpui::SemanticActionKind::Collapse => SemanticAction::Collapse,
        gpui::SemanticActionKind::Focus => SemanticAction::Focus,
        gpui::SemanticActionKind::ScrollTo => SemanticAction::ScrollTo {
            horizontal_percent: request.value,
            vertical_percent: request.value2,
        },
        gpui::SemanticActionKind::ScrollIntoView => SemanticAction::ScrollIntoView {
            target_automation_id: request.text.clone(),
        },
        gpui::SemanticActionKind::SetTextSelection => SemanticAction::SetTextSelection {
            start: usize::try_from(request.value? as i64).ok()?,
            end: usize::try_from(request.value2? as i64).ok()?,
        },
        gpui::SemanticActionKind::Dismiss => SemanticAction::Dismiss,
        gpui::SemanticActionKind::Custom => return None,
    })
}
