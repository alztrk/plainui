//! DockablePanel: panel chrome — a title bar (title, pin and
//! close actions), a content slot, and an optional resize-edge
//! drag on the panel's inner edge.
//!
//! Without `.dock(..)` the legacy layout is preserved exactly:
//! title bar on top, resize strip on the right edge. With
//! `.dock(edge)` ([`EdgeSide`], reused from the overlay layer)
//! the title bar moves to the docked edge side — top/bottom
//! keep a horizontal title row (border on the outer side),
//! left/right get a vertical title strip — the content fills
//! the remaining space, and the resize strip (when enabled)
//! sits on the inner edge only: bottom for a top-docked panel,
//! top for bottom, right for left, left for right. Docking
//! *placement/size* stays app-owned as before; this only
//! arranges the chrome and reports resize deltas.
//!
//! Docking *placement* (which edge/area a panel docks into, and
//! the resulting size/position) stays app-owned: this component
//! renders chrome and reports intents (`on_close`,
//! `on_pinned_change`, `on_resize_delta`) through callbacks.
//! The resize drag mirrors the slider/resizable-panel pattern
//! (GPUI drag session + `crate::pointer_capture` ownership);
//! the app owns the resulting width and clamps it (the drawer's
//! `DragSpec` min/max live in overlay-land and are not reused
//! here, since a docked panel's size is the caller's layout
//! decision).
//!
//! Icons: close defaults to the core `X` icon and pin to the
//! core `Star` icon (no pin glyph exists in the core set yet);
//! both can be overridden with `.close_icon(..)` / `.pin_icon(..)`.
//!
//! Floating mode (`.floating(true)`): the panel is absolutely
//! positioned over its parent's content at `.float_position(..)`
//! (top-left, logical px; a [`DockablePanelHandle`] wins over
//! the builder value when present) and its title bar drags it
//! (GPUI drag session + `crate::pointer_capture`, mirroring
//! `ResizablePanel`). Floating takes precedence over `.dock(..)`
//! for chrome (legacy top title bar); the dock side is retained
//! for persistence/restoration. Parent size is unknown in the
//! build pass, so drag clamping is honest only against
//! caller-supplied `.float_bounds((w, h))` (logical px of the
//! area the panel must stay inside): with bounds + `.float_size`
//! the panel is kept fully inside; with bounds alone only its
//! top-left corner is clamped inside; without bounds positions
//! are unclamped (non-finite components sanitize to 0). Place
//! the panel inside a sized, relative container div.
//! `.persist_dock(..)` / `.persist_dock_bound(..)` save dock
//! side + floating flag + float position (see
//! `layout_persistence`): at float drag end, and once at render
//! when builders change the state versus the binding's cache.
//!
//! Nested splits compose as ordinary content — any panel can
//! host a `SplitPanel`/`ResizablePanel` (and vice versa):
//!
//! ```rust,ignore
//! DockablePanel::new("tools")
//!     .title("Tools")
//!     .content(
//!         SplitPanel::new("tools-split").ratio(0.35)
//!             .first(sidebar_element)
//!             .second(resizable_element),
//!     )
//! ```
//!
//! [`DockLayout`] composes left/right/top/bottom/center zones
//! around such panels (div composition only; zone sizing stays
//! app-owned: side zones take their content's natural size,
//! the center zone flexes).

use super::layout_persistence::{DockLayoutState, LayoutDockPersistence};
use crate::app::persistence::PersistStore;
use crate::components::actions::button::IconButton;
use crate::components::overlay_layer::EdgeSide;
use crate::icons::Icon;
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, AppContext, CursorStyle, DragMoveEvent, ElementId, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// Close handler (no payload; the app removes the panel).
pub type DockCloseHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;
/// Pin-state handler receiving the new pinned value.
pub type DockPinHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;
/// Resize handler receiving the pointer displacement from
/// drag start along the resize axis in logical px (x for a
/// vertical strip — legacy/`Left`/`Right` docks; y for a
/// horizontal strip — `Top`/`Bottom` docks). Sign/clamping
/// interpretation per dock edge is app-owned sizing.
pub type DockResizeHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;
/// Float-position handler receiving the new top-left position
/// (logical px) during a title-bar float drag.
pub type DockFloatHandler = Rc<dyn Fn((f32, f32), &mut Window, &mut App) + 'static>;

/// Shared uncontrolled float position for floating panels
/// (mirrors `ResizablePanelHandle`): title-bar drags write it,
/// renders read it in preference to `.float_position(..)`.
#[derive(Clone, Debug)]
pub struct DockablePanelHandle(pub Rc<Cell<(f32, f32)>>);

impl DockablePanelHandle {
    /// New handle at `position` (top-left, logical px).
    #[must_use]
    pub fn new(position: (f32, f32)) -> DockablePanelHandle {
        DockablePanelHandle(Rc::new(Cell::new(sanitize_position(position))))
    }

    /// Current position.
    #[must_use]
    pub fn get(&self) -> (f32, f32) {
        self.0.get()
    }

    /// Set position (non-finite components are ignored).
    pub fn set(&self, position: (f32, f32)) {
        if position.0.is_finite() && position.1.is_finite() {
            self.0.set(position);
        }
    }
}

fn sanitize_position(position: (f32, f32)) -> (f32, f32) {
    (
        if position.0.is_finite() {
            position.0
        } else {
            0.0
        },
        if position.1.is_finite() {
            position.1
        } else {
            0.0
        },
    )
}

/// Clamp a float position against caller-supplied bounds (see
/// module docs for the basis): fully-inside when the panel
/// size is known, top-left-inside otherwise.
fn clamp_float_position(
    position: (f32, f32),
    bounds: Option<(f32, f32)>,
    size: Option<(f32, f32)>,
) -> (f32, f32) {
    let (x, y) = sanitize_position(position);
    match bounds {
        Some((bounds_w, bounds_h)) => {
            let (panel_w, panel_h) = size.unwrap_or((0.0, 0.0));
            (
                x.clamp(0.0, (bounds_w - panel_w).max(0.0)),
                y.clamp(0.0, (bounds_h - panel_h).max(0.0)),
            )
        }
        None => (x, y),
    }
}

/// Reusable dockable panel configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DockablePanelConfig {
    /// Pinned state.
    pub pinned: Option<bool>,
    /// Show the close button (when `on_close` is set).
    pub closable: Option<bool>,
    /// Show the pin button (when `on_pinned_change` is set).
    pub pinnable: Option<bool>,
    /// Enable the resize-edge drag (legacy right edge, or the
    /// inner edge of the docked side when `dock` is set).
    pub resizable_edge: Option<bool>,
    /// Docked edge side (`None` = legacy top title bar).
    pub dock: Option<EdgeSide>,
    /// Floating mode (absolute over content).
    pub floating: Option<bool>,
    /// Float top-left position (logical px).
    pub float_position: Option<(f32, f32)>,
    /// Caller-supplied float clamp bounds (w, h; logical px).
    pub float_bounds: Option<(f32, f32)>,
    /// Floating panel size (w, h; logical px).
    pub float_size: Option<(f32, f32)>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl DockablePanelConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> DockablePanelConfig {
        DockablePanelConfig {
            pinned: None,
            closable: None,
            pinnable: None,
            resizable_edge: None,
            dock: None,
            floating: None,
            float_position: None,
            float_bounds: None,
            float_size: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set pinned.
    #[must_use]
    pub const fn pinned(mut self, value: bool) -> DockablePanelConfig {
        self.pinned = Some(value);
        self
    }

    /// Set closable.
    #[must_use]
    pub const fn closable(mut self, value: bool) -> DockablePanelConfig {
        self.closable = Some(value);
        self
    }

    /// Set pinnable.
    #[must_use]
    pub const fn pinnable(mut self, value: bool) -> DockablePanelConfig {
        self.pinnable = Some(value);
        self
    }

    /// Set resizable edge.
    #[must_use]
    pub const fn resizable_edge(mut self, value: bool) -> DockablePanelConfig {
        self.resizable_edge = Some(value);
        self
    }

    /// Set docked edge side.
    #[must_use]
    pub const fn dock(mut self, value: EdgeSide) -> DockablePanelConfig {
        self.dock = Some(value);
        self
    }

    /// Set floating mode.
    #[must_use]
    pub const fn floating(mut self, value: bool) -> DockablePanelConfig {
        self.floating = Some(value);
        self
    }

    /// Set float top-left position (logical px).
    #[must_use]
    pub const fn float_position(mut self, value: (f32, f32)) -> DockablePanelConfig {
        self.float_position = Some(value);
        self
    }

    /// Set caller-supplied float clamp bounds (w, h; logical px).
    #[must_use]
    pub const fn float_bounds(mut self, value: (f32, f32)) -> DockablePanelConfig {
        self.float_bounds = Some(value);
        self
    }

    /// Set floating panel size (w, h; logical px).
    #[must_use]
    pub const fn float_size(mut self, value: (f32, f32)) -> DockablePanelConfig {
        self.float_size = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> DockablePanelConfig {
        self.custom_variant = Some(value);
        self
    }
}

struct DockEdgeDrag;
struct DockEdgeDragGhost;

struct DockFloatDrag;
struct DockFloatDragGhost;

impl Render for DockFloatDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
    }
}

impl Render for DockEdgeDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Dockable panel chrome (title bar + content + optional resize edge).
pub struct DockablePanel {
    id: ElementId,
    theme: Option<Theme>,
    title: Option<gpui::SharedString>,
    pinned: bool,
    closable: bool,
    pinnable: bool,
    resizable_edge: bool,
    dock: Option<EdgeSide>,
    floating: bool,
    float_position: (f32, f32),
    float_bounds: Option<(f32, f32)>,
    float_size: Option<(f32, f32)>,
    float_handle: Option<DockablePanelHandle>,
    dock_persist: Option<LayoutDockPersistence>,
    on_float_change: Option<DockFloatHandler>,
    leading_slot: Option<AnyElement>,
    actions_slot: Option<AnyElement>,
    content: Option<AnyElement>,
    close_icon: Option<AnyElement>,
    pin_icon: Option<AnyElement>,
    on_close: Option<DockCloseHandler>,
    on_pinned_change: Option<DockPinHandler>,
    on_resize_delta: Option<DockResizeHandler>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for DockablePanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DockablePanel")
            .field("title", &self.title)
            .field("pinned", &self.pinned)
            .field("dock", &self.dock)
            .field("resizable_edge", &self.resizable_edge)
            .finish_non_exhaustive()
    }
}

impl DockablePanel {
    /// New dockable panel (empty content; set `.content(..)`).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> DockablePanel {
        DockablePanel {
            id: id.into(),
            theme: None,
            title: None,
            pinned: false,
            closable: true,
            pinnable: true,
            resizable_edge: false,
            dock: None,
            floating: false,
            float_position: (0.0, 0.0),
            float_bounds: None,
            float_size: None,
            float_handle: None,
            dock_persist: None,
            on_float_change: None,
            leading_slot: None,
            actions_slot: None,
            content: None,
            close_icon: None,
            pin_icon: None,
            on_close: None,
            on_pinned_change: None,
            on_resize_delta: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        }
    }

    /// Apply a reusable [`DockablePanelConfig`]: only set fields apply.
    #[must_use]
    pub fn config(mut self, config: DockablePanelConfig) -> DockablePanel {
        if let Some(v) = config.pinned {
            self.pinned = v;
        }
        if let Some(v) = config.closable {
            self.closable = v;
        }
        if let Some(v) = config.pinnable {
            self.pinnable = v;
        }
        if let Some(v) = config.resizable_edge {
            self.resizable_edge = v;
        }
        if let Some(v) = config.dock {
            self.dock = Some(v);
        }
        if let Some(v) = config.floating {
            self.floating = v;
        }
        if let Some(v) = config.float_position {
            self.float_position = sanitize_position(v);
        }
        if let Some(v) = config.float_bounds {
            self.float_bounds = Some((v.0.max(0.0), v.1.max(0.0)));
        }
        if let Some(v) = config.float_size {
            self.float_size = Some((v.0.max(0.0), v.1.max(0.0)));
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> DockablePanel {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> DockablePanel {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> DockablePanel {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> DockablePanel {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> DockablePanel {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> DockablePanel {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Panel title (in the chrome title bar).
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> DockablePanel {
        self.title = Some(title.into());
        self
    }

    /// Pinned state (visual only; toggle via `on_pinned_change`).
    #[must_use]
    pub fn pinned(mut self, pinned: bool) -> DockablePanel {
        self.pinned = pinned;
        self
    }

    /// Whether the close button is shown (when `on_close` is set).
    #[must_use]
    pub fn closable(mut self, closable: bool) -> DockablePanel {
        self.closable = closable;
        self
    }

    /// Whether the pin button is shown (when `on_pinned_change` is set).
    #[must_use]
    pub fn pinnable(mut self, pinnable: bool) -> DockablePanel {
        self.pinnable = pinnable;
        self
    }

    /// Docked edge side: title bar on that side, content in the
    /// remaining space, resize strip (when `resizable_edge`) on
    /// the inner edge only. Without this call the legacy layout
    /// (title bar on top, resize strip on the right) is kept.
    /// Close/pin semantics are unchanged in every layout.
    #[must_use]
    pub fn dock(mut self, edge: EdgeSide) -> DockablePanel {
        self.dock = Some(edge);
        self
    }

    /// Docked edge side, when `.dock(..)` was set.
    #[must_use]
    pub fn dock_edge(&self) -> Option<EdgeSide> {
        self.dock
    }

    /// Floating mode: absolutely positioned over the parent's
    /// content at the float position (see module docs).
    /// Takes precedence over `.dock(..)` for chrome; the dock
    /// side is retained for persistence/restoration.
    #[must_use]
    pub fn floating(mut self, floating: bool) -> DockablePanel {
        self.floating = floating;
        self
    }

    /// Float top-left position in logical px (absolute over
    /// the parent's content). A [`DockablePanelHandle`] set via
    /// [`Self::float_handle`] wins over this value at render.
    #[must_use]
    pub fn float_position(mut self, position: (f32, f32)) -> DockablePanel {
        self.float_position = sanitize_position(position);
        self
    }

    /// Caller-supplied float clamp bounds `(w, h)` in logical
    /// px: the area (from the parent's top-left) the floating
    /// panel must stay inside. Parent size is unknown in the
    /// build pass, so this is the honest basis for clamping
    /// (see module docs). Without it, float positions are
    /// unclamped during drags.
    #[must_use]
    pub fn float_bounds(mut self, bounds: (f32, f32)) -> DockablePanel {
        self.float_bounds = Some((bounds.0.max(0.0), bounds.1.max(0.0)));
        self
    }

    /// Floating panel size `(w, h)` in logical px. With
    /// [`Self::float_bounds`] it keeps the panel fully inside
    /// the bounds; without it the floating root keeps its
    /// container size (`size_full` fallback).
    #[must_use]
    pub fn float_size(mut self, size: (f32, f32)) -> DockablePanel {
        self.float_size = Some((size.0.max(0.0), size.1.max(0.0)));
        self
    }

    /// Shared uncontrolled float position (mirrors
    /// `ResizablePanel::uncontrolled`): title-bar drags write
    /// it and renders read it in preference to
    /// [`Self::float_position`].
    #[must_use]
    pub fn float_handle(mut self, handle: DockablePanelHandle) -> DockablePanel {
        self.float_handle = Some(handle);
        self
    }

    /// Persist dock side + floating flag + float position in
    /// `store` under `key`.
    ///
    /// Loads synchronously at this builder call (stored state
    /// wins over `.dock(..)` / `.floating(..)` /
    /// `.float_position(..)` — call after those builders; the
    /// handle, when present, is set to the loaded position).
    /// Saves: once at float drag end (mouse-up after a
    /// title-bar drag; drag moves only track in memory), and
    /// once at render when builder-driven state (a changed
    /// `.dock(..)` / `.floating(..)` / `.float_position(..)`)
    /// differs from the binding's cached value — deduped in
    /// the binding, so unchanged rebuilds cost no write. This
    /// one-shot form builds a fresh binding per call: for
    /// per-frame rebuilds retain a [`LayoutDockPersistence`]
    /// and use [`Self::persist_dock_bound`] instead.
    #[must_use]
    pub fn persist_dock(
        self,
        store: Rc<dyn PersistStore>,
        key: impl Into<String>,
    ) -> DockablePanel {
        self.persist_dock_bound(LayoutDockPersistence::new(store, key))
    }

    /// [`Self::persist_dock`] with a caller-retained binding
    /// (see [`super::layout_persistence`]). The binding's
    /// cached state wins over the current dock/floating/
    /// position builders once it has loaded, been tracked
    /// during a float drag, or been saved.
    #[must_use]
    pub fn persist_dock_bound(mut self, persist: LayoutDockPersistence) -> DockablePanel {
        let current = DockLayoutState {
            dock: self.dock,
            floating: self.floating,
            float_position: self
                .float_handle
                .as_ref()
                .map_or(self.float_position, DockablePanelHandle::get),
        };
        let loaded = persist.load_or(current);
        self.dock = loaded.dock;
        self.floating = loaded.floating;
        self.float_position = loaded.float_position;
        if let Some(handle) = &self.float_handle {
            handle.set(loaded.float_position);
        }
        self.dock_persist = Some(persist);
        self
    }

    /// Last persistence save error from the bound dock
    /// persistence, when the most recent save failed (also
    /// retained on the binding itself).
    #[must_use]
    pub fn persist_last_error(&self) -> Option<String> {
        self.dock_persist
            .as_ref()
            .and_then(LayoutDockPersistence::last_error)
    }

    /// Float-change handler receiving the new top-left
    /// position (logical px) on every title-bar drag move
    /// (controlled callers rebuild with `.float_position(..)`;
    /// uncontrolled callers read the [`DockablePanelHandle`]).
    #[must_use]
    pub fn on_float_change(
        mut self,
        handler: impl Fn((f32, f32), &mut Window, &mut App) + 'static,
    ) -> DockablePanel {
        self.on_float_change = Some(Rc::new(handler));
        self
    }

    /// Enable the resize-edge drag (see module docs): the
    /// legacy right edge, or the inner edge of the docked side.
    #[must_use]
    pub fn resizable_edge(mut self, resizable: bool) -> DockablePanel {
        self.resizable_edge = resizable;
        self
    }

    /// Leading slot in the title bar (before the title).
    #[must_use]
    pub fn leading(mut self, element: impl IntoElement) -> DockablePanel {
        self.leading_slot = Some(element.into_any_element());
        self
    }

    /// Extra actions slot in the title bar (before pin/close).
    #[must_use]
    pub fn actions(mut self, element: impl IntoElement) -> DockablePanel {
        self.actions_slot = Some(element.into_any_element());
        self
    }

    /// Content slot (below the title bar, fills the panel).
    #[must_use]
    pub fn content(mut self, element: impl IntoElement) -> DockablePanel {
        self.content = Some(element.into_any_element());
        self
    }

    /// Override the close-button icon (default core `X`).
    #[must_use]
    pub fn close_icon(mut self, element: impl IntoElement) -> DockablePanel {
        self.close_icon = Some(element.into_any_element());
        self
    }

    /// Override the pin-button icon (default core `Star`).
    #[must_use]
    pub fn pin_icon(mut self, element: impl IntoElement) -> DockablePanel {
        self.pin_icon = Some(element.into_any_element());
        self
    }

    /// Close handler; its presence (with `closable`) shows the
    /// close button.
    #[must_use]
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> DockablePanel {
        self.on_close = Some(Rc::new(handler));
        self
    }

    /// Pin-toggle handler receiving the new pinned value; its
    /// presence (with `pinnable`) shows the pin button.
    #[must_use]
    pub fn on_pinned_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> DockablePanel {
        self.on_pinned_change = Some(Rc::new(handler));
        self
    }

    /// Resize handler receiving the pointer displacement from
    /// drag start along the resize axis in logical px during a
    /// resize-edge drag (app-owned sizing/clamping/sign).
    #[must_use]
    pub fn on_resize_delta(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> DockablePanel {
        self.on_resize_delta = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for DockablePanel {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let colors = &theme.colors;
        let comp_theme = self.theme.clone();
        let comp_id = self.id.clone();
        let icon_px = tokens.control_height(ControlSize::Sm);

        let floating = self.floating;
        let raw_dock = self.dock;
        let start_float_position = self
            .float_handle
            .as_ref()
            .map_or(self.float_position, DockablePanelHandle::get);
        let render_pos =
            clamp_float_position(start_float_position, self.float_bounds, self.float_size);
        // Render-time save for builder-driven state changes
        // (dock side / floating / position differing from the
        // binding cache); float drags save at drag end instead
        // (moves only `track`). Deduped in the binding.
        if let Some(persist) = &self.dock_persist {
            let state = DockLayoutState {
                dock: raw_dock,
                floating,
                float_position: render_pos,
            };
            if persist.current().is_some_and(|current| current != state) {
                let _ = persist.save(state);
            }
        }
        // Floating takes precedence over dock for chrome; the
        // dock side is retained above for persistence.
        let dock_side = if floating { None } else { raw_dock };
        // Resize strip orientation: vertical strip (x-axis drag)
        // for the legacy layout and Left/Right docks; horizontal
        // strip (y-axis drag) for Top/Bottom docks.
        let resize_vertical = !matches!(dock_side, Some(EdgeSide::Top) | Some(EdgeSide::Bottom));
        let mut title_bar = div()
            .flex()
            .items_center()
            .gap(tokens.spacing(2.0))
            .border_color(colors.get(SemanticColor::Border))
            .bg(if self.pinned {
                colors.get(SemanticColor::Muted)
            } else {
                colors.get(SemanticColor::Surface)
            });
        title_bar = match dock_side {
            Some(EdgeSide::Bottom) => title_bar
                .flex_row()
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(1.0))
                .border_t_1(),
            Some(EdgeSide::Left) => title_bar
                .flex_col()
                .py(tokens.spacing(2.0))
                .px(tokens.spacing(1.0))
                .border_r_1(),
            Some(EdgeSide::Right) => title_bar
                .flex_col()
                .py(tokens.spacing(2.0))
                .px(tokens.spacing(1.0))
                .border_l_1(),
            // Legacy layout and Top dock: horizontal row, border below.
            _ => title_bar
                .flex_row()
                .px(tokens.spacing(2.0))
                .py(tokens.spacing(1.0))
                .border_b_1(),
        };
        if let Some(leading) = self.leading_slot.take() {
            title_bar = title_bar.child(div().flex().items_center().child(leading));
        }
        if let Some(title) = &self.title {
            title_bar = title_bar.child(
                div()
                    .flex_1()
                    .typography_token(tokens, TextSize::Sm, Weight::SemiBold, LineHeight::Snug)
                    .text_theme(&theme, SemanticColor::Foreground)
                    .child(title.clone()),
            );
        } else {
            title_bar = title_bar.child(div().flex_1());
        }
        if let Some(actions) = self.actions_slot.take() {
            title_bar = title_bar.child(div().flex().items_center().child(actions));
        }
        if self.pinnable
            && let Some(pin_handler) = self.on_pinned_change.clone()
        {
            let next_pinned = !self.pinned;
            let pin_element = match self.pin_icon.take() {
                Some(icon) => icon,
                None => Icon::Star.size(f32::from(icon_px) * 0.6).into_any_element(),
            };
            title_bar = title_bar.child(
                IconButton::new((comp_id.clone(), "pin"), pin_element)
                    .theme(resolve_theme(comp_theme.clone()))
                    .accessible_label("Toggle pin")
                    .on_click(move |_event, window, cx| {
                        pin_handler(next_pinned, window, cx);
                    }),
            );
        }
        if self.closable
            && let Some(close_handler) = self.on_close.clone()
        {
            let close_element = match self.close_icon.take() {
                Some(icon) => icon,
                None => Icon::X.size(f32::from(icon_px) * 0.6).into_any_element(),
            };
            title_bar = title_bar.child(
                IconButton::new((comp_id.clone(), "close"), close_element)
                    .theme(resolve_theme(comp_theme.clone()))
                    .accessible_label("Close panel")
                    .on_click(move |_event, window, cx| {
                        close_handler(window, cx);
                    }),
            );
        }

        // Floating title-bar drag state (Rc cells, mirroring
        // ResizablePanel): mouse start, float start, latest.
        let float_mouse_start: Rc<Cell<Option<(f32, f32)>>> = Rc::new(Cell::new(None));
        let float_start_pos: Rc<Cell<(f32, f32)>> = Rc::new(Cell::new(render_pos));
        let latest_float_pos: Rc<Cell<(f32, f32)>> = Rc::new(Cell::new(render_pos));
        let title_bar_el: AnyElement = if floating {
            let float_owner = format!("dockable-panel-float:{comp_id:?}");
            let down_mouse = float_mouse_start.clone();
            let down_start = float_start_pos.clone();
            let down_latest = latest_float_pos.clone();
            let down_owner = float_owner.clone();
            let up_mouse = float_mouse_start.clone();
            let up_latest = latest_float_pos.clone();
            let up_owner = float_owner.clone();
            let up_persist = self.dock_persist.clone();
            let up_dock = raw_dock;
            div()
                .id((comp_id.clone(), "title-bar"))
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, _cx| {
                        down_mouse.set(Some((
                            f32::from(event.position.x),
                            f32::from(event.position.y),
                        )));
                        down_start.set(down_latest.get());
                        crate::pointer_capture::acquire(window, down_owner.clone(), |_w, _cx| {});
                    },
                )
                .on_drag(DockFloatDrag, |_value, _offset, _window, cx| {
                    cx.new(|_cx| DockFloatDragGhost)
                })
                .on_mouse_up(
                    MouseButton::Left,
                    move |_event: &MouseUpEvent, window, _cx| {
                        up_mouse.set(None);
                        crate::pointer_capture::release(window, &up_owner);
                        // Drag end: the single store write for the
                        // whole float drag (binding dedupes repeats).
                        if let Some(persist) = &up_persist {
                            let _ = persist.save(DockLayoutState {
                                dock: up_dock,
                                floating: true,
                                float_position: up_latest.get(),
                            });
                        }
                    },
                )
                .child(title_bar)
                .into_any_element()
        } else {
            title_bar.into_any_element()
        };

        let mut content_div = div().flex_1().min_w(px(0.0)).min_h(px(0.0));
        if let Some(content) = self.content.take() {
            content_div = content_div.child(content);
        }

        let capture_owner = format!("dockable-panel:{comp_id:?}");
        let drag_start: Rc<Cell<Option<f32>>> = Rc::new(Cell::new(None));
        let mut resize_edge: Option<gpui::Stateful<gpui::Div>> = None;
        if self.resizable_edge && self.on_resize_delta.is_some() {
            let down_owner = capture_owner.clone();
            let start_for_down = drag_start.clone();
            let mut edge = div()
                .id((comp_id.clone(), "resize-edge"))
                .on_mouse_down(
                    MouseButton::Left,
                    move |event: &MouseDownEvent, window, _cx| {
                        let axis = if resize_vertical {
                            f32::from(event.position.x)
                        } else {
                            f32::from(event.position.y)
                        };
                        start_for_down.set(Some(axis));
                        crate::pointer_capture::acquire(window, down_owner.clone(), |_w, _cx| {});
                    },
                )
                .on_drag(DockEdgeDrag, |_value, _offset, _window, cx| {
                    cx.new(|_cx| DockEdgeDragGhost)
                })
                .on_mouse_up(MouseButton::Left, {
                    let up_owner = capture_owner.clone();
                    let start_for_up = drag_start.clone();
                    move |_event: &MouseUpEvent, window, _cx| {
                        start_for_up.set(None);
                        crate::pointer_capture::release(window, &up_owner);
                    }
                });
            edge = if resize_vertical {
                edge.w(px(6.0))
                    .h_full()
                    .cursor(CursorStyle::ResizeLeftRight)
            } else {
                edge.h(px(6.0)).w_full().cursor(CursorStyle::ResizeUpDown)
            };
            edge = edge.rounded_token(tokens, Radius::Sm);
            resize_edge = Some(edge);
        }

        let mut root = div()
            .id(comp_id.clone())
            .flex()
            .size_full()
            .bg(colors.get(SemanticColor::Surface))
            .border_1()
            .border_color(colors.get(SemanticColor::Border));
        root = match dock_side {
            // Legacy layout, preserved exactly: row of
            // [column(title, content), right resize strip].
            None => {
                let column = div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_w(px(0.0))
                    .child(title_bar_el)
                    .child(content_div);
                let mut body = div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h(px(0.0))
                    .child(column);
                if let Some(edge) = resize_edge {
                    body = body.child(edge);
                }
                root.flex_col().child(body)
            }
            Some(EdgeSide::Top) => {
                let mut col = root.flex_col().child(title_bar_el).child(content_div);
                if let Some(edge) = resize_edge {
                    col = col.child(edge);
                }
                col
            }
            Some(EdgeSide::Bottom) => {
                let mut col = root.flex_col();
                if let Some(edge) = resize_edge {
                    col = col.child(edge);
                }
                col.child(content_div).child(title_bar_el)
            }
            Some(EdgeSide::Left) => {
                let mut row = root.flex_row().child(title_bar_el).child(content_div);
                if let Some(edge) = resize_edge {
                    row = row.child(edge);
                }
                row
            }
            Some(EdgeSide::Right) => {
                let mut row = root.flex_row();
                if let Some(edge) = resize_edge {
                    row = row.child(edge);
                }
                row.child(content_div).child(title_bar_el)
            }
        };

        if floating {
            let move_mouse = float_mouse_start.clone();
            let move_start = float_start_pos.clone();
            let move_latest = latest_float_pos.clone();
            let move_handle = self.float_handle.clone();
            let move_persist = self.dock_persist.clone();
            let move_dock = raw_dock;
            let move_handler = self.on_float_change.clone();
            let move_bounds = self.float_bounds;
            let move_size = self.float_size;
            let up_mouse = float_mouse_start.clone();
            let up_latest = latest_float_pos.clone();
            let up_persist = self.dock_persist.clone();
            let up_dock = raw_dock;
            let up_owner = format!("dockable-panel-float:{comp_id:?}");
            root = root
                .on_drag_move::<DockFloatDrag>({
                    move |event: &DragMoveEvent<DockFloatDrag>, window, cx| {
                        if let Some((start_x, start_y)) = move_mouse.get() {
                            let start_pos = move_start.get();
                            let candidate = (
                                start_pos.0 + f32::from(event.event.position.x) - start_x,
                                start_pos.1 + f32::from(event.event.position.y) - start_y,
                            );
                            let clamped = clamp_float_position(candidate, move_bounds, move_size);
                            move_latest.set(clamped);
                            if let Some(handle) = &move_handle {
                                handle.set(clamped);
                            }
                            // In-memory only during the drag;
                            // written at drag end (mouse-up).
                            if let Some(persist) = &move_persist {
                                persist.track(DockLayoutState {
                                    dock: move_dock,
                                    floating: true,
                                    float_position: clamped,
                                });
                            }
                            if let Some(handler) = &move_handler {
                                handler(clamped, window, cx);
                            }
                        }
                    }
                })
                .on_mouse_up(
                    MouseButton::Left,
                    move |_event: &MouseUpEvent, window, _cx| {
                        up_mouse.set(None);
                        crate::pointer_capture::release(window, &up_owner);
                        if let Some(persist) = &up_persist {
                            let _ = persist.save(DockLayoutState {
                                dock: up_dock,
                                floating: true,
                                float_position: up_latest.get(),
                            });
                        }
                    },
                )
                .absolute()
                .left(px(render_pos.0))
                .top(px(render_pos.1));
            if let Some((float_w, float_h)) = self.float_size {
                root = root.w(px(float_w)).h(px(float_h));
            }
        }

        if self.resizable_edge
            && let Some(resize_handler) = self.on_resize_delta.clone()
        {
            let drag_owner = capture_owner.clone();
            let start_for_move = drag_start.clone();
            root = root
                .on_drag_move::<DockEdgeDrag>({
                    move |event: &DragMoveEvent<DockEdgeDrag>, window, cx| {
                        if let Some(start_axis) = start_for_move.get() {
                            let axis = if resize_vertical {
                                f32::from(event.event.position.x)
                            } else {
                                f32::from(event.event.position.y)
                            };
                            resize_handler(axis - start_axis, window, cx);
                        }
                    }
                })
                .on_mouse_up(
                    MouseButton::Left,
                    move |_event: &MouseUpEvent, window, _cx| {
                        crate::pointer_capture::release(window, &drag_owner);
                    },
                );
        }

        let a11y_info = self.accessibility.clone();
        let styled = self.styles.apply_all(root, &theme, false);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, None)
    }
}

/// Zone composition for dock areas: top/bottom rows spanning
/// the width, and a middle row of left / center / right.
/// Pure div composition — zone sizing stays app-owned: the
/// top/bottom zones take their content's natural height, the
/// left/right zones their content's natural width, and the
/// center zone flexes to fill. Each zone is typically a
/// [`DockablePanel`] (docked, floating, or legacy), a
/// `SplitPanel`/`ResizablePanel`, or a `Sidebar`.
pub struct DockLayout {
    id: ElementId,
    left: Option<AnyElement>,
    right: Option<AnyElement>,
    top: Option<AnyElement>,
    bottom: Option<AnyElement>,
    center: Option<AnyElement>,
}

impl std::fmt::Debug for DockLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DockLayout")
            .field("left", &self.left.is_some())
            .field("right", &self.right.is_some())
            .field("top", &self.top.is_some())
            .field("bottom", &self.bottom.is_some())
            .field("center", &self.center.is_some())
            .finish_non_exhaustive()
    }
}

impl DockLayout {
    /// New empty dock layout (set zone builders).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> DockLayout {
        DockLayout {
            id: id.into(),
            left: None,
            right: None,
            top: None,
            bottom: None,
            center: None,
        }
    }

    /// Left zone (middle row, before center; natural width).
    #[must_use]
    pub fn left(mut self, element: impl IntoElement) -> DockLayout {
        self.left = Some(element.into_any_element());
        self
    }

    /// Right zone (middle row, after center; natural width).
    #[must_use]
    pub fn right(mut self, element: impl IntoElement) -> DockLayout {
        self.right = Some(element.into_any_element());
        self
    }

    /// Top zone (full-width row above the middle row).
    #[must_use]
    pub fn top(mut self, element: impl IntoElement) -> DockLayout {
        self.top = Some(element.into_any_element());
        self
    }

    /// Bottom zone (full-width row below the middle row).
    #[must_use]
    pub fn bottom(mut self, element: impl IntoElement) -> DockLayout {
        self.bottom = Some(element.into_any_element());
        self
    }

    /// Center zone (flexes to fill the remaining space).
    #[must_use]
    pub fn center(mut self, element: impl IntoElement) -> DockLayout {
        self.center = Some(element.into_any_element());
        self
    }
}

impl IntoElement for DockLayout {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let mut middle = div().flex().flex_row().flex_1().min_h(px(0.0));
        if let Some(left) = self.left.take() {
            middle = middle.child(left);
        }
        let mut center = div().flex().flex_1().min_w(px(0.0)).min_h(px(0.0));
        if let Some(center_el) = self.center.take() {
            center = center.child(center_el);
        }
        middle = middle.child(center);
        if let Some(right) = self.right.take() {
            middle = middle.child(right);
        }
        let mut root = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .size_full()
            .min_w(px(0.0))
            .min_h(px(0.0));
        if let Some(top) = self.top.take() {
            root = root.child(top);
        }
        root = root.child(middle);
        if let Some(bottom) = self.bottom.take() {
            root = root.child(bottom);
        }
        root.into_any_element()
    }
}
