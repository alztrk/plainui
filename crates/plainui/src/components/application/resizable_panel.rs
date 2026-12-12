//! ResizablePanel: two panes with a draggable divider.
//!
//! Controlled (`ratio` + `on_resize`) or uncontrolled via a
//! shared [`ResizablePanelHandle`]. The first pane gets `ratio`
//! of the main axis. Dragging follows the slider/overlay
//! pattern: GPUI's drag session (`on_drag` / `on_drag_move`,
//! with `DragMoveEvent.bounds` = this panel's bounds) plus the
//! shared Pointer Capture Engine (`crate::pointer_capture`)
//! for ownership and loss cleanup.
//!
//! Minimum/maximum first-pane sizes can be ratio bounds and/or
//! pixel bounds; pixel bounds are enforced during drags (when
//! the container size is known from the drag event) — the
//! rendered ratio itself is not pixel-clamped, since container
//! size is only known at drag time. Snap points are ratios
//! (the drawer `DragSpec` snaps in px; without a known container
//! size at rest, ratio snaps are the honest equivalent here),
//! applied when a drag comes within [`SNAP_THRESHOLD`] of one.

use super::layout_persistence::LayoutRatioPersistence;
use crate::app::persistence::PersistStore;
use crate::components::display::separator::Orientation;
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::theme::{Theme, resolve_theme};
use gpui::{
    AnyElement, App, AppContext, CursorStyle, DefiniteLength, DragMoveEvent, ElementId,
    FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, MouseButton, MouseDownEvent,
    MouseUpEvent, ParentElement, Render, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::cell::Cell;
use std::rc::Rc;

/// Ratio distance within which a drag snaps to a snap point.
pub const SNAP_THRESHOLD: f32 = 0.02;

/// Resize handler receiving the new first-pane ratio (0.0–1.0).
pub type ResizableHandler = Rc<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`ResizablePanel::uncontrolled`].
#[derive(Clone, Debug)]
pub struct ResizablePanelHandle(pub Rc<Cell<f32>>);

impl ResizablePanelHandle {
    /// New handle with initial ratio (clamped 0.0–1.0 at render).
    #[must_use]
    pub fn new(ratio: f32) -> ResizablePanelHandle {
        ResizablePanelHandle(Rc::new(Cell::new(ratio.clamp(0.0, 1.0))))
    }

    /// Current ratio.
    #[must_use]
    pub fn get(&self) -> f32 {
        self.0.get()
    }

    /// Set ratio.
    pub fn set(&self, ratio: f32) {
        self.0.set(ratio.clamp(0.0, 1.0));
    }
}

/// Reusable resizable panel configuration (static data only).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ResizablePanelConfig {
    /// Pane orientation.
    pub orientation: Option<Orientation>,
    /// First pane share (0.0–1.0).
    pub ratio: Option<f32>,
    /// Minimum first-pane ratio.
    pub min_ratio: Option<f32>,
    /// Maximum first-pane ratio.
    pub max_ratio: Option<f32>,
    /// Divider thickness (logical px).
    pub divider_size: Option<f32>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<Style>,
}

impl ResizablePanelConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> ResizablePanelConfig {
        ResizablePanelConfig {
            orientation: None,
            ratio: None,
            min_ratio: None,
            max_ratio: None,
            divider_size: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
        }
    }

    /// Set orientation.
    #[must_use]
    pub const fn orientation(mut self, value: Orientation) -> ResizablePanelConfig {
        self.orientation = Some(value);
        self
    }

    /// Set ratio.
    #[must_use]
    pub const fn ratio(mut self, value: f32) -> ResizablePanelConfig {
        self.ratio = Some(value);
        self
    }

    /// Set minimum ratio.
    #[must_use]
    pub const fn min_ratio(mut self, value: f32) -> ResizablePanelConfig {
        self.min_ratio = Some(value);
        self
    }

    /// Set maximum ratio.
    #[must_use]
    pub const fn max_ratio(mut self, value: f32) -> ResizablePanelConfig {
        self.max_ratio = Some(value);
        self
    }

    /// Set divider thickness (logical px).
    #[must_use]
    pub const fn divider_size(mut self, value: f32) -> ResizablePanelConfig {
        self.divider_size = Some(value);
        self
    }

    /// Custom visual variant style.
    #[must_use]
    pub const fn custom_variant(mut self, value: Style) -> ResizablePanelConfig {
        self.custom_variant = Some(value);
        self
    }
}

/// GPUI drag payload for the divider (enables the drag session;
/// move events keep flowing to the panel root while dragging).
struct PanelDividerDrag;

struct PanelDividerDragGhost;

impl Render for PanelDividerDragGhost {
    fn render(&mut self, _window: &mut Window, _cx: &mut gpui::Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Two panes split by a draggable divider.
pub struct ResizablePanel {
    id: ElementId,
    theme: Option<Theme>,
    ratio: f32,
    handle: Option<ResizablePanelHandle>,
    orientation: Orientation,
    min_ratio: f32,
    max_ratio: f32,
    min_first_px: Option<f32>,
    max_first_px: Option<f32>,
    snap_points: Vec<f32>,
    divider_size: f32,
    first: Option<AnyElement>,
    second: Option<AnyElement>,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    ratio_persist: Option<LayoutRatioPersistence>,
    on_resize: Option<ResizableHandler>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for ResizablePanel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ResizablePanel")
            .field("ratio", &self.ratio)
            .field("orientation", &self.orientation)
            .field("uncontrolled", &self.handle.is_some())
            .finish_non_exhaustive()
    }
}

impl ResizablePanel {
    /// New panel at controlled `ratio` (first pane share; the
    /// constructor argument wins over a global `ratio`). The
    /// active global/scoped config is applied over the built-in
    /// defaults, so explicit `.config(..)`/builders still win.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, ratio: f32) -> ResizablePanel {
        let panel = ResizablePanel {
            id: id.into(),
            theme: None,
            ratio: ratio.clamp(0.0, 1.0),
            handle: None,
            orientation: Orientation::Horizontal,
            min_ratio: 0.0,
            max_ratio: 1.0,
            min_first_px: None,
            max_first_px: None,
            snap_points: Vec::new(),
            divider_size: 6.0,
            first: None,
            second: None,
            disabled: false,
            focus_handle: None,
            ratio_persist: None,
            on_resize: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Separator,
            ),
        };
        // The constructor `ratio` argument wins over global config.
        let mut global = (*crate::config::current().resizable_panel).clone();
        global.ratio = None;
        panel.config(global)
    }

    /// Uncontrolled panel backed by a shared [`ResizablePanelHandle`].
    #[must_use]
    pub fn uncontrolled(id: impl Into<ElementId>, handle: ResizablePanelHandle) -> ResizablePanel {
        ResizablePanel {
            handle: Some(handle),
            ..ResizablePanel::new(id, 0.5)
        }
    }

    /// Apply a reusable [`ResizablePanelConfig`]: only set fields apply.
    #[must_use]
    #[allow(clippy::needless_pass_by_value)] // builder consumes config by value by design
    pub fn config(mut self, config: ResizablePanelConfig) -> ResizablePanel {
        if let Some(v) = config.orientation {
            self.orientation = v;
        }
        if let Some(v) = config.ratio {
            self.ratio = v.clamp(0.0, 1.0);
        }
        if let Some(v) = config.min_ratio {
            self.min_ratio = v.clamp(0.0, 1.0);
        }
        if let Some(v) = config.max_ratio {
            self.max_ratio = v.clamp(0.0, 1.0);
        }
        if let Some(v) = config.divider_size {
            self.divider_size = v.max(0.0);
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
    pub fn theme(mut self, theme: Theme) -> ResizablePanel {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides.
    #[must_use]
    pub fn style(mut self, style: Style) -> ResizablePanel {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Custom visual variant style (merged under `.style(..)`).
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> ResizablePanel {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> ResizablePanel {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> ResizablePanel {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> ResizablePanel {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Pane orientation: horizontal (side by side, default) or vertical.
    #[must_use]
    pub fn orientation(mut self, orientation: Orientation) -> ResizablePanel {
        self.orientation = orientation;
        self
    }

    /// Controlled first-pane ratio (0.0–1.0).
    #[must_use]
    pub fn ratio(mut self, ratio: f32) -> ResizablePanel {
        self.ratio = ratio.clamp(0.0, 1.0);
        self
    }

    /// Minimum first-pane ratio during drags/keyboard (default 0).
    #[must_use]
    pub fn min_ratio(mut self, min_ratio: f32) -> ResizablePanel {
        self.min_ratio = min_ratio.clamp(0.0, 1.0);
        self
    }

    /// Maximum first-pane ratio during drags/keyboard (default 1).
    #[must_use]
    pub fn max_ratio(mut self, max_ratio: f32) -> ResizablePanel {
        self.max_ratio = max_ratio.clamp(0.0, 1.0);
        self
    }

    /// Minimum/maximum first-pane size in logical px, enforced
    /// during drags (container size known from the drag event).
    #[must_use]
    pub fn min_first_px(mut self, value: f32) -> ResizablePanel {
        self.min_first_px = Some(value.max(0.0));
        self
    }

    /// Maximum first-pane size in logical px (see [`Self::min_first_px`]).
    #[must_use]
    pub fn max_first_px(mut self, value: f32) -> ResizablePanel {
        self.max_first_px = Some(value.max(0.0));
        self
    }

    /// Add a ratio snap point (drag snaps within [`SNAP_THRESHOLD`]).
    #[must_use]
    pub fn snap_point(mut self, ratio: f32) -> ResizablePanel {
        self.snap_points.push(ratio.clamp(0.0, 1.0));
        self
    }

    /// Divider thickness in logical px (default 6).
    #[must_use]
    pub fn divider_size(mut self, size: f32) -> ResizablePanel {
        self.divider_size = size.max(0.0);
        self
    }

    /// First pane content.
    #[must_use]
    pub fn first(mut self, content: impl IntoElement) -> ResizablePanel {
        self.first = Some(content.into_any_element());
        self
    }

    /// Second pane content.
    #[must_use]
    pub fn second(mut self, content: impl IntoElement) -> ResizablePanel {
        self.second = Some(content.into_any_element());
        self
    }

    /// Disabled state (divider not draggable).
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> ResizablePanel {
        self.disabled = disabled;
        self
    }

    /// Focus handle enabling arrow-key resizing on the panel
    /// (Left/Right or Up/Down by orientation, 0.01 per press).
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> ResizablePanel {
        self.focus_handle = Some(handle);
        self
    }

    /// Persist the ratio in `store` under `key`.
    ///
    /// Loads synchronously at this builder call (builders have
    /// no `App` context; `PersistStore` is synchronous, so this
    /// is a caller-thread read) and applies the stored value to
    /// the controlled ratio and to the uncontrolled handle, when
    /// present — call after `.ratio(..)` / construction so the
    /// stored value wins. During drags the ratio is only tracked
    /// in memory; the store write happens once at drag end
    /// (mouse-up) and on each discrete keyboard commit, never
    /// per drag-move, so a `FileStore` write never lands
    /// mid-drag. This one-shot form builds a fresh binding per
    /// call: for per-frame rebuilds retain a
    /// [`LayoutRatioPersistence`] and use
    /// [`Self::persist_ratio_bound`] instead, so rebuilds reuse
    /// the binding's cached value rather than re-reading the
    /// (not-yet-saved) store mid-drag. Programmatic ratio
    /// changes made outside this panel's drag/keyboard paths
    /// are not auto-saved; save them via the binding or
    /// `save_layout_ratio`.
    #[must_use]
    pub fn persist_ratio(
        self,
        store: Rc<dyn PersistStore>,
        key: impl Into<String>,
    ) -> ResizablePanel {
        self.persist_ratio_bound(LayoutRatioPersistence::new(store, key))
    }

    /// [`Self::persist_ratio`] with a caller-retained binding
    /// (see [`super::layout_persistence`]). The binding's
    /// cached value wins over the current ratio/handle once it
    /// has loaded, been tracked during a drag, or been saved.
    #[must_use]
    pub fn persist_ratio_bound(mut self, persist: LayoutRatioPersistence) -> ResizablePanel {
        let current = self
            .handle
            .as_ref()
            .map_or(self.ratio, ResizablePanelHandle::get);
        let loaded = persist.load_or(current);
        self.ratio = loaded;
        if let Some(handle) = &self.handle {
            handle.set(loaded);
        }
        self.ratio_persist = Some(persist);
        self
    }

    /// Last persistence save error from the bound ratio
    /// persistence, when the most recent drag-end/keyboard save
    /// failed (also retained on the binding itself).
    #[must_use]
    pub fn persist_last_error(&self) -> Option<String> {
        self.ratio_persist
            .as_ref()
            .and_then(LayoutRatioPersistence::last_error)
    }

    /// Resize handler receiving the new ratio.
    #[must_use]
    pub fn on_resize(
        mut self,
        handler: impl Fn(f32, &mut Window, &mut App) + 'static,
    ) -> ResizablePanel {
        self.on_resize = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for ResizablePanel {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // resize assembly + wiring in one pass
    fn into_element(mut self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let colors = &theme.colors;
        let vertical = self.orientation == Orientation::Vertical;
        let ratio = self
            .handle
            .as_ref()
            .map_or(self.ratio, ResizablePanelHandle::get)
            .clamp(0.0, 1.0);
        let disabled = self.disabled;
        let on_resize = self.on_resize.clone();
        let handle = self.handle.clone();
        // Latest ratio seen by drags/keyboard this render; the
        // persist binding tracks it in memory per move and is
        // written once at drag end (mouse-up) / keyboard commit.
        let ratio_persist = self.ratio_persist.clone();
        let latest_ratio: Rc<Cell<f32>> = Rc::new(Cell::new(ratio));
        let capture_owner = format!("resizable-panel:{:?}", self.id);
        let (min_ratio, max_ratio) = (
            self.min_ratio.min(self.max_ratio),
            self.min_ratio.max(self.max_ratio),
        );
        let (min_first_px, max_first_px) = (self.min_first_px, self.max_first_px);
        let snap_points: Rc<Vec<f32>> = Rc::new(self.snap_points.clone());

        let mut first_pane = div().flex().min_w(px(0.0)).min_h(px(0.0));
        first_pane.style().flex_basis = Some(DefiniteLength::Fraction(ratio).into());
        if let Some(content) = self.first.take() {
            first_pane = first_pane.child(content);
        }
        let mut second_pane = div().flex().min_w(px(0.0)).min_h(px(0.0));
        second_pane.style().flex_basis = Some(DefiniteLength::Fraction(1.0 - ratio).into());
        if let Some(content) = self.second.take() {
            second_pane = second_pane.child(content);
        }

        let divider_colour = if disabled {
            colors.get(SemanticColor::Disabled)
        } else {
            colors.get(SemanticColor::Border)
        };
        let mut divider = div()
            .id((self.id.clone(), "divider"))
            .flex()
            .bg(divider_colour)
            .cursor(if disabled {
                CursorStyle::OperationNotAllowed
            } else if vertical {
                CursorStyle::ResizeUpDown
            } else {
                CursorStyle::ResizeLeftRight
            });
        divider = if vertical {
            divider.w_full().h(px(self.divider_size.max(1.0)))
        } else {
            divider.h_full().w(px(self.divider_size.max(1.0)))
        };
        if !disabled {
            let down_owner = capture_owner.clone();
            divider = divider
                .on_mouse_down(
                    MouseButton::Left,
                    move |_event: &MouseDownEvent, window, _cx| {
                        crate::pointer_capture::acquire(window, down_owner.clone(), |_w, _cx| {});
                    },
                )
                .on_drag(PanelDividerDrag, |_value, _offset, _window, cx| {
                    cx.new(|_cx| PanelDividerDragGhost)
                })
                .on_mouse_up(MouseButton::Left, {
                    let up_owner = capture_owner.clone();
                    let up_persist = ratio_persist.clone();
                    let up_latest = latest_ratio.clone();
                    move |_event: &MouseUpEvent, window, _cx| {
                        crate::pointer_capture::release(window, &up_owner);
                        // Drag end: the single store write for the
                        // whole drag (duplicate delivery is a no-op
                        // in the binding's already-saved check).
                        if let Some(persist) = &up_persist {
                            let _ = persist.save(up_latest.get());
                        }
                    }
                });
        }

        let mut root = div().id(self.id.clone()).flex().size_full();
        root = if vertical {
            root.flex_col()
        } else {
            root.flex_row()
        };
        root = root.child(first_pane).child(divider).child(second_pane);

        if !disabled {
            let drag_handler = on_resize.clone();
            let drag_handle = handle.clone();
            let drag_owner = capture_owner.clone();
            let drag_snaps = snap_points.clone();
            let drag_persist = ratio_persist.clone();
            let drag_latest = latest_ratio.clone();
            root = root
                .on_drag_move::<PanelDividerDrag>({
                    move |event: &DragMoveEvent<PanelDividerDrag>, window, cx| {
                        let bounds = event.bounds;
                        let (span, position) = if vertical {
                            (
                                f32::from(bounds.size.height),
                                f32::from(event.event.position.y - bounds.top()),
                            )
                        } else {
                            (
                                f32::from(bounds.size.width),
                                f32::from(event.event.position.x - bounds.left()),
                            )
                        };
                        if span <= 0.0 {
                            return;
                        }
                        let mut first_px = (position / span).clamp(0.0, 1.0) * span;
                        if let Some(min_px) = min_first_px {
                            first_px = first_px.max(min_px);
                        }
                        if let Some(max_px) = max_first_px {
                            first_px = first_px.min(max_px);
                        }
                        let mut next = (first_px / span).clamp(min_ratio, max_ratio);
                        for point in drag_snaps.iter() {
                            if (next - point).abs() <= SNAP_THRESHOLD {
                                next = *point;
                                break;
                            }
                        }
                        if let Some(handle) = &drag_handle {
                            handle.set(next);
                        }
                        // In-memory only during the drag; written
                        // at drag end (mouse-up), never per move.
                        drag_latest.set(next);
                        if let Some(persist) = &drag_persist {
                            persist.track(next);
                        }
                        if let Some(handler) = &drag_handler {
                            handler(next, window, cx);
                        }
                    }
                })
                .on_mouse_up(MouseButton::Left, {
                    let up_persist = ratio_persist.clone();
                    let up_latest = latest_ratio.clone();
                    move |_event: &MouseUpEvent, window, _cx| {
                        crate::pointer_capture::release(window, &drag_owner);
                        if let Some(persist) = &up_persist {
                            let _ = persist.save(up_latest.get());
                        }
                    }
                });
        }

        if !disabled && let Some(focus) = &self.focus_handle {
            root = root.track_focus(focus).tab_stop(true);
            let ring = colors.focus_ring;
            root = root.focus(move |style| style.border_color(ring));
            let key_handler = on_resize.clone();
            let key_handle = handle.clone();
            let key_persist = ratio_persist.clone();
            let key_latest = latest_ratio.clone();
            let lo = min_ratio;
            let hi = max_ratio;
            let key_vertical = vertical;
            let key_snaps = snap_points.clone();
            let current = ratio;
            root = root.on_key_down(move |event: &KeyDownEvent, window, cx| {
                let delta = match event.keystroke.key.as_str() {
                    "right" if !key_vertical => Some(0.01),
                    "down" if key_vertical => Some(0.01),
                    "left" if !key_vertical => Some(-0.01),
                    "up" if key_vertical => Some(-0.01),
                    _ => None,
                };
                let Some(delta) = delta else {
                    return;
                };
                let mut next = (current + delta).clamp(lo, hi);
                for point in key_snaps.iter() {
                    if (next - point).abs() <= SNAP_THRESHOLD {
                        next = *point;
                        break;
                    }
                }
                if let Some(handle) = &key_handle {
                    handle.set(next);
                }
                // Each key press is a discrete commit, so it
                // saves immediately (unlike intermediate drags).
                key_latest.set(next);
                if let Some(persist) = &key_persist {
                    let _ = persist.save(next);
                }
                if let Some(handler) = &key_handler {
                    handler(next, window, cx);
                }
            });
        }

        let a11y_focus = self.focus_handle.clone();
        let mut a11y_info = self.accessibility.clone();
        a11y_info.disabled = disabled;
        let styled = self.styles.apply_all(root, &theme, disabled);
        crate::accessibility::wrap_accessible(styled.into_any_element(), a11y_info, a11y_focus)
    }
}
