//! Sheet: a bottom sheet built by **composition over [`Drawer`]**
//! (public API only — no fork of the shared overlay layer).
//!
//! Defaults: docked [`EdgeSide::Bottom`], drag-to-dismiss on,
//! edge-drag resizing on with snap points
//! ([`DEFAULT_SHEET_SNAP_POINTS`], logical px panel thickness),
//! and a centred drag-handle pill at the top of the body.
//!
//! Snap-point caveat: `DragSpec::snap_points` takes a
//! `&'static [f32]` (drawer drag spec is `Copy`), so
//! [`Sheet::snap_points`] accepts a `'static` slice; pass a
//! `const`/`static` (see [`DEFAULT_SHEET_SNAP_POINTS`]). Resizing
//! (and therefore snapping) only engages while the sheet is open
//! and the panel edge is dragged, per the shared layer's drag
//! handling.
//!
//! Motion: `SheetConfig` carries no motion field of its own —
//! enter animation lives in `DrawerConfig::motion` (set via
//! [`SheetConfig::motion`]/[`Sheet::motion`] or a full
//! `.config(..)`) and is applied by Drawer's content wrap
//! (`wrap_content` → `wrap_config_motion_effect`), which is
//! where the panel surface is built. Sheet therefore has no
//! wrap call site of its own; wrapping again here would
//! double-apply the animation.
//!
//! Drag-handle caveat: `Drawer` has no dedicated top-chrome slot,
//! so the handle pill is composed at the top of the *body* slot
//! (below any header/close-button row). It is purely visual — the
//! drag gesture itself is owned by the layer's `DragSpec` over the
//! whole panel, not by the pill.

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::overlay_components::overlays::drawer::{Drawer, DrawerConfig, DrawerHandle};
use crate::components::overlay_layer::{DragSpec, EdgeSide};
use crate::overlay::DismissReason;
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::Radius;
use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, ParentElement, Styled, Window, div,
};
use std::rc::Rc;

/// Default snap-point panel thicknesses (logical px) for a sheet.
pub const DEFAULT_SHEET_SNAP_POINTS: &[f32] = &[240.0, 360.0, 480.0];

/// Sheet change handler (open-state notification, same shape as
/// `Drawer::on_open_change`).
pub type SheetOpenChangeHandler = Rc<dyn Fn(bool, DismissReason, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled open state for [`Sheet::uncontrolled`]
/// (same handle type as `Drawer` — Sheet composes Drawer).
pub type SheetHandle = DrawerHandle;

/// Reusable sheet configuration: a [`DrawerConfig`] preset plus the
/// sheet-specific drag-handle switch. Apply with `.config(..)`
/// (deep-merged over the current config via `DrawerConfig::merged`).
#[derive(Clone, Debug, PartialEq)]
pub struct SheetConfig {
    /// Underlying drawer configuration (side, size, drag, motion…).
    pub drawer: DrawerConfig,
    /// Show the drag-handle pill at the top of the body.
    pub show_drag_handle: bool,
}

impl SheetConfig {
    /// Merge `other` over `self` (drawer config merged, handle flag from `other`).
    #[must_use]
    pub fn merged(self, other: SheetConfig) -> SheetConfig {
        SheetConfig {
            drawer: self.drawer.merged(other.drawer),
            show_drag_handle: other.show_drag_handle,
        }
    }
}

impl Default for SheetConfig {
    fn default() -> SheetConfig {
        SheetConfig::new()
    }
}

impl SheetConfig {
    /// Defaults: bottom edge, 320px panel height, drag-to-dismiss +
    /// resizable with the default snap points, handle shown.
    #[must_use]
    pub fn new() -> SheetConfig {
        SheetConfig {
            drawer: DrawerConfig::new()
                .side(EdgeSide::Bottom)
                .height(320.0)
                .drag(
                    DragSpec::new(EdgeSide::Bottom)
                        .resizable(true)
                        .snap_points(DEFAULT_SHEET_SNAP_POINTS),
                ),
            show_drag_handle: true,
        }
    }

    /// Docked edge (default bottom).
    #[must_use]
    pub const fn side(mut self, side: EdgeSide) -> SheetConfig {
        self.drawer.side = side;
        self
    }

    /// Panel height in logical px (top/bottom sheets).
    #[must_use]
    pub const fn height(mut self, value: f32) -> SheetConfig {
        self.drawer.height = Some(value);
        self
    }

    /// Snap points for edge-drag resizing release (logical px).
    /// Must be `'static` (the shared `DragSpec` is `Copy`).
    #[must_use]
    pub const fn snap_points(mut self, points: &'static [f32]) -> SheetConfig {
        let spec = match self.drawer.drag {
            Some(spec) => spec,
            None => DragSpec::new(self.drawer.side),
        };
        self.drawer.drag = Some(DragSpec {
            resizable: true,
            ..spec.snap_points(points)
        });
        self
    }

    /// Enter animation (stored on the underlying drawer config;
    /// applied by Drawer's content wrap — see module docs).
    #[must_use]
    pub const fn motion(mut self, motion: crate::motion::AnimationConfig) -> SheetConfig {
        self.drawer.motion = Some(motion);
        self
    }

    /// Requested writing direction (stored on the underlying
    /// drawer config as `drawer.direction`).
    #[must_use]
    pub const fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> SheetConfig {
        self.drawer.direction = direction;
        self
    }

    /// Show the drag-handle pill.
    #[must_use]
    pub const fn show_drag_handle(mut self, value: bool) -> SheetConfig {
        self.show_drag_handle = value;
        self
    }
}

impl crate::config::ComponentConfigMerge for SheetConfig {
    fn merged(self, other: SheetConfig) -> SheetConfig {
        SheetConfig {
            drawer: self.drawer.merged(other.drawer),
            show_drag_handle: other.show_drag_handle,
        }
    }
}

/// Bottom sheet on the shared drawer layer (see module docs).
pub struct Sheet {
    header: Option<AnyElement>,
    body: Option<AnyElement>,
    footer: Option<AnyElement>,
    close_button: bool,
    config: SheetConfig,
    handle: Option<SheetHandle>,
    open: Option<bool>,
    on_open_change: Option<SheetOpenChangeHandler>,
    identity: Option<ElementId>,
    preset_name: Option<String>,
    focus_handles: Vec<FocusHandle>,
    theme: Option<Theme>,
    accessibility: AccessibilityInfo,
}

impl std::fmt::Debug for Sheet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Sheet")
            .field("side", &self.config.drawer.side)
            .field("open", &self.open)
            .field("show_drag_handle", &self.config.show_drag_handle)
            .finish_non_exhaustive()
    }
}

impl Sheet {
    /// New sheet (bottom edge, drag handle, drag-to-dismiss and
    /// resizable-with-snap-points on by default).
    #[must_use]
    pub fn new() -> Sheet {
        let sheet = Sheet {
            header: None,
            body: None,
            footer: None,
            close_button: true,
            config: SheetConfig::new(),
            handle: None,
            open: None,
            on_open_change: None,
            identity: None,
            preset_name: None,
            focus_handles: Vec::new(),
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Dialog),
        };
        sheet.config((*crate::config::current().sheet).clone())
    }

    /// Uncontrolled sheet backed by a shared handle: the handle
    /// value wins over any `.open(..)` prop, layer-driven
    /// changes are written back to it, and `on_open_change`
    /// (when set) still fires.
    #[must_use]
    pub fn uncontrolled(handle: SheetHandle) -> Sheet {
        Sheet {
            handle: Some(handle),
            ..Sheet::new()
        }
    }

    /// Enter animation. Stored on the underlying
    /// [`DrawerConfig`] and applied by Drawer's content wrap
    /// (`wrap_content` → `wrap_config_motion_effect` in
    /// `drawer.rs`); Sheet deliberately does not wrap again —
    /// that would double-apply the motion.
    #[must_use]
    pub fn motion(mut self, motion: crate::motion::AnimationConfig) -> Sheet {
        self.config = self.config.motion(motion);
        self
    }

    /// Requested writing direction (stored as
    /// `SheetConfig.drawer.direction`, forwarded by Drawer).
    #[must_use]
    pub fn direction(mut self, direction: crate::text_engine::ParagraphDirection) -> Sheet {
        self.config = self.config.direction(direction);
        self
    }

    /// Header slot content (rendered in the drawer's header row,
    /// next to the close button).
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Sheet {
        self.header = Some(header.into_any_element());
        self
    }

    /// Body content (the drag-handle pill is composed above it
    /// unless `.drag_handle(false)`).
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Sheet {
        self.body = Some(content.into_any_element());
        self
    }

    /// Footer slot content.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Sheet {
        self.footer = Some(footer.into_any_element());
        self
    }

    /// Show the drawer's built-in close button (default `true`).
    #[must_use]
    pub fn close_button(mut self, value: bool) -> Sheet {
        self.close_button = value;
        self
    }

    /// Show the drag-handle pill at the top of the body
    /// (default `true`).
    #[must_use]
    pub fn drag_handle(mut self, value: bool) -> Sheet {
        self.config.show_drag_handle = value;
        self
    }

    /// Docked edge (default [`EdgeSide::Bottom`]). The handle pill
    /// is a top-of-body visual and reads best on bottom/top edges.
    #[must_use]
    pub fn side(mut self, side: EdgeSide) -> Sheet {
        self.config = self.config.side(side);
        self
    }

    /// Panel height in logical px (top/bottom sheets).
    #[must_use]
    pub fn height(mut self, value: f32) -> Sheet {
        self.config = self.config.height(value);
        self
    }

    /// Snap-point panel thicknesses (logical px) for edge-drag
    /// resizing. Must be `'static` — pass a `const`/`static` slice
    /// (see [`DEFAULT_SHEET_SNAP_POINTS`]). Implies resizable.
    #[must_use]
    pub fn snap_points(mut self, points: &'static [f32]) -> Sheet {
        self.config = self.config.snap_points(points);
        self
    }

    /// Enable drag-to-dismiss toward the docked edge (default on
    /// via the default drag spec).
    #[must_use]
    pub fn drag_dismiss(mut self, value: bool) -> Sheet {
        self.config.drawer = self.config.drawer.drag_dismiss(value);
        self
    }

    /// Enable edge-drag resizing of the panel thickness.
    #[must_use]
    pub fn resizable(mut self, value: bool) -> Sheet {
        self.config.drawer = self.config.drawer.resizable(value);
        self
    }

    /// Full drag/resize spec (edge taken from the sheet side).
    #[must_use]
    pub fn drag_spec(mut self, spec: DragSpec) -> Sheet {
        self.config.drawer = self.config.drawer.drag(spec);
        self
    }

    /// Reusable configuration (merged over the current defaults).
    /// Constructors auto-apply the global/scoped `sheet` config
    /// first (built-in → global/scoped → explicit `.config(..)` →
    /// builders; a named drawer preset still applies last, at render).
    #[must_use]
    pub fn config(mut self, config: SheetConfig) -> Sheet {
        self.config = self.config.merged(config);
        self
    }

    /// Named drawer preset from the active config
    /// (`[drawers.<name>]`), applied at render (same path as
    /// `Drawer::preset`).
    #[must_use]
    pub fn preset(mut self, name: &str) -> Sheet {
        self.preset_name = Some(name.to_string());
        self
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> Sheet {
        self.open = Some(open);
        self
    }

    /// Open-change notification.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> Sheet {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Explicit identity.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Sheet {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Sheet {
        self.identity = Some(key.into());
        self
    }

    /// Focus handles inside the panel (trap order when modal).
    #[must_use]
    pub fn focus_handles(mut self, handles: Vec<FocusHandle>) -> Sheet {
        self.focus_handles = handles;
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Sheet {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> Sheet {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Sheet {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Sheet {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Sheet {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

impl Default for Sheet {
    fn default() -> Sheet {
        Sheet::new()
    }
}

impl IntoElement for Sheet {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;

        // Body: drag-handle pill centred above the user content
        // (Drawer has no top-chrome slot; see module docs).
        let body: Option<AnyElement> = if self.config.show_drag_handle {
            let pill = div()
                .w(tokens.spacing(12.0))
                .h(tokens.spacing(1.0))
                .rounded_token(tokens, Radius::Full)
                .bg(theme.colors.get(SemanticColor::MutedForeground));
            let mut col = div()
                .flex()
                .flex_col()
                .gap(tokens.spacing(3.0))
                .child(div().w_full().flex().justify_center().child(pill));
            if let Some(body) = self.body {
                col = col.child(body);
            }
            Some(col.into_any_element())
        } else {
            self.body
        };

        let mut drawer = Drawer::new()
            .config(self.config.drawer.clone())
            .close_button(self.close_button)
            .focus_handles(self.focus_handles.clone());
        if let Some(preset) = &self.preset_name {
            drawer = drawer.preset(preset);
        }
        if let Some(header) = self.header {
            drawer = drawer.header(header);
        }
        if let Some(body) = body {
            drawer = drawer.content(body);
        }
        if let Some(footer) = self.footer {
            drawer = drawer.footer(footer);
        }
        if let Some(handle) = &self.handle {
            drawer.handle = Some(handle.clone());
        }
        if let Some(open) = self.open {
            drawer = drawer.open(open);
        }
        if let Some(handler) = &self.on_open_change {
            let handler = handler.clone();
            drawer = drawer.on_open_change(move |open, reason, window, cx| {
                handler(open, reason, window, cx);
            });
        }
        if let Some(identity) = &self.identity {
            drawer = drawer.id(identity.clone());
        }
        if let Some(theme) = &self.theme {
            drawer = drawer.theme(theme.clone());
        }
        if let Some(name) = &self.accessibility.name {
            drawer = drawer.accessible_label(name.clone());
        }
        if let Some(description) = &self.accessibility.description {
            drawer = drawer.accessible_description(description.clone());
        }
        if let Some(style) = &self.accessibility.focus_visible_style {
            let style = *style;
            drawer = drawer.focus_visible(move |_| style);
        }
        drawer.into_any_element()
    }
}
