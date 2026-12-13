//! Application-level layout containers: in-app shell pieces
//! composed from divs/slots (sidebar, toolbar, status bar, title
//! bar, splittable/resizable/dockable panels).
//!
//! These are *content* containers only. OS window chrome and
//! window options stay in `crate::app` (`shell.rs`), the menu bar
//! is `crate::app::MenuBar`, and the pure two-pane layout
//! primitive is `crate::layout_engine::layout::Split` (see
//! [`split_panel`], which wraps it rather than duplicating it).

pub mod dockable_panel;
pub mod layout_persistence;
pub mod multi_split_panel;
pub mod resizable_panel;
pub mod sidebar;
pub mod split_panel;
pub mod status_bar;
pub mod title_bar;
pub mod toolbar;

pub use dockable_panel::{
    DOCK_ZONE_FRACTION, DockDropHandler, DockDropTarget, DockDropTargets, DockDropZone,
    DockFloatHandler, DockLayout, DockLayoutHandle, DockLayoutModel, DockPreview, DockZone,
    DockablePanel, DockablePanelConfig, DockablePanelHandle, dock_drop_zone_at,
    dock_handle_drop_zone_at, dock_preview_rect, dock_zone_at, new_dock_drop_targets,
    upsert_dock_drop_target,
};
pub use layout_persistence::{
    DockLayoutState, LayoutBoolPersistence, LayoutDockPersistence, LayoutDocksPersistence,
    LayoutMultiSplitPersistence, LayoutRatioPersistence, SplitPaneState, load_layout_bool,
    load_layout_dock, load_layout_docks, load_layout_multi_split, load_layout_ratio,
    save_layout_bool, save_layout_dock, save_layout_docks, save_layout_multi_split,
    save_layout_ratio,
};
pub use multi_split_panel::{
    DEFAULT_KEYBOARD_COARSE_STEP, DEFAULT_KEYBOARD_STEP, DEFAULT_MIN_RATIO, DividerKeyboardAction,
    MULTI_SPLIT_SNAP_THRESHOLD, MultiSplitMetrics, MultiSplitPanel, MultiSplitPanelConfig,
    MultiSplitPanelHandle, MultiSplitResizeHandler, MultiSplitSnapshot, SplitPane,
    SplitPaneConstraints, allows_divider_motion, drag_divider_pair, normalize_multi_split,
    reset_all_panes, reset_divider_pair, set_pane_collapsed, step_divider_pair,
    toggle_pane_collapse,
};
pub use resizable_panel::{ResizablePanel, ResizablePanelConfig, ResizablePanelHandle};
pub use sidebar::{
    Sidebar, SidebarCollapsedHandler, SidebarConfig, SidebarHandle, SidebarItem, SidebarSection,
};
pub use split_panel::{SplitPanel, SplitPanelConfig, SplitRatioChangeHandler};
pub use status_bar::{StatusBar, StatusBarConfig};
pub use title_bar::{TitleBar, TitleBarConfig};
pub use toolbar::{Toolbar, ToolbarConfig, ToolbarDensity, ToolbarGroup};
