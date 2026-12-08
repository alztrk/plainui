//! wrap (split from `tooltip.rs`; see the parent module docs).

use crate::overlay::{
    DEFAULT_OVERLAY_GAP, OverlayConfig, OverlayFrame, OverlayMode, OverlayPlacement,
    compute_overlay,
};
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, Bounds, ContentMask, Display, Div, Element, ElementId, FocusHandle,
    GlobalElementId, InspectorElementId, InteractiveElement, IntoElement, LayoutId, ParentElement,
    Pixels, Point, Position, Stateful, Style, Styled, Task, Window, div, point, px,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{Duration, Instant};

use super::bubble::*;
use super::component::*;
use super::element::*;
use super::layer::*;
use super::spec::*;
use super::state::*;
use super::tests::*;
use super::*;

/// Build the tooltip layer for an attachment whose runtime identity
/// is `id` (the trigger component's own element id, suffixed).
pub(super) fn layer_for(
    id: ElementId,
    theme: Option<Theme>,
    focus_handle: Option<FocusHandle>,
    mut spec: TooltipSpec,
    trigger: AnyElement,
) -> TooltipLayer {
    spec.id = Some(id);
    if spec.theme.is_none() {
        spec.theme = theme;
    }
    if spec.focus_handle.is_none() {
        spec.focus_handle = focus_handle;
    }
    Tooltip::from_spec(spec, trigger).into_element()
}

/// Wrap `trigger` with a tooltip `spec`, keying all runtime state by
/// `id`. Used by the inherent `.tooltip(..)` builders on PlainUI
/// components, whose own element id provides strict per-trigger
/// independence. Returns a stateful root (same shape as the wrapped
/// components' own roots).
pub(crate) fn wrap_trigger(
    id: ElementId,
    theme: Option<Theme>,
    focus_handle: Option<FocusHandle>,
    spec: TooltipSpec,
    trigger: AnyElement,
) -> Stateful<Div> {
    <Div as InteractiveElement>::id(div(), id.clone())
        .relative()
        .child(layer_for(id, theme, focus_handle, spec, trigger))
}

/// Like [`wrap_trigger`], but returns a plain `Div` root (for
/// components whose element type is `Div`, e.g. `Select`).
pub(crate) fn wrap_trigger_div(
    id: ElementId,
    theme: Option<Theme>,
    focus_handle: Option<FocusHandle>,
    spec: TooltipSpec,
    trigger: AnyElement,
) -> Div {
    div()
        .relative()
        .child(layer_for(id, theme, focus_handle, spec, trigger))
}
