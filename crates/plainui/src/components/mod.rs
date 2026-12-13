//! PlainUI components, built on the Phase 1 design system (colours,
//! tokens, semantic roles, themes) and GPUI's native element/event
//! systems. Components are value-type GPUI elements: build them in
//! `render`, style them through variants/tokens/theme, and drive them
//! with closures or view listeners — raw GPUI remains accessible via
//! `crate::gpui` at every level.
//!
//! Organisation (Faz 0 source reorganisation): components are grouped
//! by responsibility under `actions`, `forms`, `display`, `navigation`,
//! `overlay_components`, and `data`; `focus_watcher` stays at this
//! level because
//! every group depends on it. The flat re-exports below are the
//! stability anchor: every name that was previously available at
//! `components::*` still is, and each leaf module is also re-exported
//! under its historical `components::<leaf>` path (e.g.
//! `components::button::Button`) so existing imports keep working.

/// Action components: the button family.
pub mod actions;
/// Application-level layout containers: sidebar, toolbar, status
/// bar, title bar, splittable/resizable/dockable panels.
pub mod application;
/// Data components: virtualized grid and scrolling.
pub mod data;
/// Display components: avatar, badge, card, and feedback surfaces.
pub mod display;
/// Focus/hover transition watcher shared by all component groups.
pub mod focus_watcher;
/// Form controls: text entry, selection, toggles, sliders.
pub mod forms;
/// Navigation components: tabs and collapsible sections.
pub mod navigation;
/// Overlay components and the shared anchored-overlay layer.
pub mod overlay_components;

// Leaf-module compatibility shims: preserve the historical
// `components::<leaf>::…` paths after the regrouping above.
pub use crate::data::sparkline;
pub use actions::button;
pub use application::{
    dockable_panel, layout_persistence, multi_split_panel, resizable_panel, sidebar, split_panel,
    status_bar, title_bar, toolbar,
};
pub use data::{
    datagrid, datatable, fileexplorer, kanban, listview, propertygrid, scrollbar, table, treeview,
};
pub use display::{
    alert, aspect_ratio, avatar, avatar_group, badge, card, carousel, chip, circular_progress,
    color_controls, empty_state, glass_surface, image, kbd, loading_overlay, progress, rating,
    separator, settings_surface, skeleton, spinner, timeline, typography,
};
pub use forms::date_time;
pub use forms::{
    autocomplete, checkbox, combobox, editable_text, field, file_input, hotkey_input, input_group,
    label, listbox, masked_input, multi_select, number_input, otp_input, password_input, pin_input,
    radio, range_slider, search_field, select, selectable_text, slider, switch, tags_input,
    text_input, transfer_list, tree_select,
};
pub use navigation::{breadcrumb, collapsible, navigation_menu, pagination, stepper, tabs};
pub(crate) use overlay_components::overlay_layer;
pub use overlay_components::{command_palette, menus, overlays, toast, tooltip};

pub use crate::data::sparkline::{
    Sparkline, SparklineBar, SparklineBaseline, SparklineColor, SparklineGeometry,
    SparklineMarkers, SparklineMetrics, SparklinePoint, SparklineStyle, SparklineTrend,
};
pub use actions::button::{
    Button, ButtonBehavior, ButtonConfig, ButtonGroup, ButtonGroupConfig, ButtonSize,
    ButtonStructure, ButtonStyleOverride, ButtonVariant, ClickHandler, ContentAlignment,
    IconButton, IconPosition, InteractionConfig, KeyDownHandler, KeyUpHandler, MouseMoveHandler,
    SegmentedChangeHandler, SegmentedControl, SegmentedControlConfig, SegmentedControlHandle,
    SplitButton, SplitButtonConfig, SplitButtonHandle, ToggleButton, ToggleGroup,
    ToggleGroupConfig, ToggleGroupHandle, ToggleGroupHandler, ToggleHandle, ToggleHandler,
};
pub use application::dockable_panel::{
    DOCK_ZONE_FRACTION, DockDropHandler, DockDropTarget, DockDropTargets, DockDropZone,
    DockFloatHandler, DockLayout, DockLayoutHandle, DockLayoutModel, DockPreview, DockZone,
    DockablePanel, DockablePanelConfig, DockablePanelHandle, dock_drop_zone_at,
    dock_handle_drop_zone_at, dock_preview_rect, dock_zone_at, new_dock_drop_targets,
    upsert_dock_drop_target,
};
pub use application::layout_persistence::{
    DockLayoutState, LayoutBoolPersistence, LayoutDockPersistence, LayoutDocksPersistence,
    LayoutMultiSplitPersistence, LayoutRatioPersistence, SplitPaneState, load_layout_docks,
    load_layout_multi_split, save_layout_docks, save_layout_multi_split,
};
pub use application::multi_split_panel::{
    DEFAULT_KEYBOARD_COARSE_STEP, DEFAULT_KEYBOARD_STEP, DEFAULT_MIN_RATIO, DividerKeyboardAction,
    MULTI_SPLIT_SNAP_THRESHOLD, MultiSplitMetrics, MultiSplitPanel, MultiSplitPanelConfig,
    MultiSplitPanelHandle, MultiSplitResizeHandler, MultiSplitSnapshot, SplitPane,
    SplitPaneConstraints, allows_divider_motion, drag_divider_pair, normalize_multi_split,
    reset_all_panes, reset_divider_pair, set_pane_collapsed, step_divider_pair,
    toggle_pane_collapse,
};
pub use application::resizable_panel::{
    ResizablePanel, ResizablePanelConfig, ResizablePanelHandle,
};
pub use application::sidebar::{
    Sidebar, SidebarCollapsedHandler, SidebarConfig, SidebarHandle, SidebarItem, SidebarSection,
};
pub use application::split_panel::{SplitPanel, SplitPanelConfig, SplitRatioChangeHandler};
pub use application::status_bar::{StatusBar, StatusBarConfig};
pub use application::title_bar::{TitleBar, TitleBarConfig};
pub use application::toolbar::{Toolbar, ToolbarConfig, ToolbarDensity, ToolbarGroup};
pub use data::datagrid::{
    DataColumn, DataGrid, DataGridConfig, DataGridHandle, DataGridViewEntry, GRID_MIN_COLUMN_WIDTH,
    GridAlign, GridCellEditHandler, GridCellEditorRenderer, GridEditCancel, GridEditCommit,
    GridEditKey, GridEditKeyHandler, GridMultiSelectHandler, GridMultiSortHandler,
    GridReorderHandler, GridSelectHandler, GridSortHandler, SortDirection, SortState,
    data_grid_filter_indices, data_grid_group_is_collapsed, data_grid_index_of_row_id,
    data_grid_row_id_at, data_grid_split_frozen_entries, data_grid_view_entries,
    data_grid_view_entries_collapsed, data_grid_view_map, data_grid_visible_index_of_row_id,
    sort_rows, sort_rows_multi,
};
pub use data::datatable::{
    DataTable, DataTableColumn, DataTableConfig, DataTableHandle, DataTablePageHandler,
    DataTableSelectGlobalHandler, DataTableSortHandler, data_table_next_sort,
    data_table_page_count,
};
pub use data::fileexplorer::{
    FileEntry, FileExplorer, FileExplorerConfig, FileNavigateHandler, FileOpenHandler,
    FileSelectHandler, FileSortDirection, FileSortField, FileSortHandler, FileViewMode,
    format_file_size, format_file_time,
};
pub use data::kanban::{
    Kanban, KanbanCard, KanbanColumn, KanbanConfig, KanbanFocusCardHandler, KanbanMoveHandler,
};
pub use data::listview::{
    ListView, ListViewConfig, ListViewHandle, ListViewRowRenderer, ListViewSelectHandler,
};
pub use data::propertygrid::{
    PropertyChangeHandler, PropertyGrid, PropertyGridConfig, PropertyRow, PropertyValue,
};
pub use data::scrollbar::{
    AUTO_HIDE_QUIET, OverscrollBehavior, ScrollArea, ScrollBehaviorConfig, ScrollMargin,
    ScrollOrientation, ScrollPadding, ScrollSnapAlign, ScrollSnapConfig, ScrollSnapStrictness,
    Scrollbar, ScrollbarConfig, ScrollbarStyle, ScrollbarVisibility, scroll_item_into_view,
};
pub use data::table::{Table, TableColumn, TableConfig, TableHandle, TableSelectHandler};
pub use data::treeview::{
    TreeGrid, TreeGridConfig, TreeItem, TreeMultiSelectHandler, TreeSelectHandler,
    TreeToggleExpandHandler, TreeView, TreeViewConfig, TreeViewHandle, TreeViewHandleState,
};
pub use display::alert::{Alert, AlertConfig, AlertVariant, Banner, NoticeHandler};
pub use display::aspect_ratio::{AspectRatio, AspectRatioConfig};
pub use display::avatar::{Avatar, AvatarConfig, AvatarSize};
pub use display::avatar_group::{AvatarGroup, AvatarGroupConfig, AvatarStacking};
pub use display::badge::{Badge, BadgeConfig, BadgeSize, BadgeVariant};
pub use display::card::{Card, CardConfig};
pub use display::carousel::{Carousel, CarouselConfig, CarouselHandle, CarouselHandler};
pub use display::chip::{Chip, ChipConfig, ChipRemoveHandler, ChipSize};
pub use display::circular_progress::CircularProgress;
pub use display::color_controls::{
    ColorChangeHandler, ColorInput, ColorPalette, ColorPicker, ColorPickerDropdownState,
    ColorPickerHandle, ColorSwatch, format_hex_color, normalize_color, parse_hex_color,
};
pub use display::empty_state::{EmptyState, EmptyStateConfig};
pub use display::glass_surface::{
    GlassSurface, GlassSurfaceHandle, GlassSurfaceState, GlassSurfaceStatus,
};
pub use display::image::{Image, ImageConfig, ImageFit};
pub use display::kbd::{Kbd, KbdConfig};
pub use display::loading_overlay::LoadingOverlay;
pub use display::progress::{ProgressBar, ProgressBarConfig};
pub use display::rating::{Rating, RatingConfig, RatingHandle, RatingHandler, RatingPrecision};
pub use display::separator::{Orientation, Separator, SeparatorConfig};
pub use display::settings_surface::{SectionCard, SettingGroup, SettingRow, SettingsMetrics};
pub use display::skeleton::{Skeleton, SkeletonConfig, SkeletonShape};
pub use display::spinner::{Spinner, SpinnerConfig, SpinnerElement, SpinnerVariant};
pub use display::timeline::{Timeline, TimelineConfig, TimelineEvent, TimelineOrientation};
pub use display::typography::{Typography, TypographyConfig, TypographyVariant};
pub use focus_watcher::FocusHandler;
pub use forms::autocomplete::{
    Autocomplete, AutocompleteConfig, AutocompleteHandle, AutocompleteHighlightHandler,
    AutocompleteOpenHandler, AutocompleteSelectHandler,
};
pub use forms::checkbox::{Checkbox, CheckboxConfig, CheckboxHandle, CheckboxState, LabelPosition};
pub use forms::combobox::{
    Combobox, ComboboxChangeHandler, ComboboxConfig, ComboboxCustomHandler, ComboboxHandle,
    ComboboxHighlightHandler, ComboboxOpenHandler,
};
pub use forms::date_time::{
    Calendar, CalendarConfig, CalendarHandle, CalendarView, CalendarViewChangeHandler,
    CalendarViewHandle, DateChangeHandler, DateClearHandler, DateFocusChangeHandler,
    DateMonthChangeHandler, DatePicker, DatePickerConfig, DatePickerHandle, DateRangeChangeHandler,
    DateRangeHandle, DateRangePicker, DateRangePickerConfig, DateSelectHandler,
    DisabledDatePredicate, PendingStartHandler, PickerOpenHandler, PlainDate, PlainTime,
    TimeChangeHandler, TimePicker, TimePickerConfig, TimePickerHandle, Weekday,
};
pub use forms::editable_text::{EditableCommitHandler, EditableTextState};
pub use forms::field::{Field, FieldGroup};
pub use forms::file_input::{Dropzone, FileInputSelectHandler, FileInputState};
pub use forms::hotkey_input::{
    HotkeyChangeHandler, HotkeyInputState, format_hotkey, is_modifier_only,
};
pub use forms::input_group::{InputGroup, InputGroupConfig};
pub use forms::label::{Label, LabelConfig};
pub use forms::listbox::{ListBox, ListBoxConfig, ListBoxHandle, ListBoxItem};
pub use forms::masked_input::{MaskedInputConfig, MaskedInputState};
pub use forms::multi_select::{
    MultiSelect, MultiSelectChangeHandler, MultiSelectConfig, MultiSelectHandle,
    MultiSelectHighlightHandler, MultiSelectOpenHandler,
};
pub use forms::number_input::{
    DEFAULT_HOLD_REPEAT_DELAY, DEFAULT_HOLD_REPEAT_INTERVAL, HoldRepeatConfig,
    MIN_HOLD_REPEAT_INTERVAL, NumberHandler, NumberInputConfig, NumberInputState,
};
pub use forms::otp_input::{OTPInput, OTPInputConfig, OTPInputHandle};
pub use forms::password_input::{PasswordInputConfig, PasswordInputState};
pub use forms::pin_input::{PinInput, PinInputHandle};
pub use forms::radio::{RadioButton, RadioConfig, RadioGroup, RadioGroupHandle};
pub use forms::range_slider::{RangeSlider, RangeSliderConfig, RangeSliderHandle};
pub use forms::search_field::{
    SearchChangeHandler, SearchClearHandler, SearchFieldState, SearchSubmitHandler,
};
pub use forms::select::{Select, SelectConfig, SelectGroup, SelectHandle};
pub use forms::selectable_text::{SelectableTextConfig, SelectableTextState};
pub use forms::slider::{Slider, SliderConfig, SliderDragPolicy, SliderHandle};
pub use forms::switch::{Switch, SwitchConfig, SwitchHandle};
pub use forms::tags_input::{TagsChangeHandler, TagsInputState};
pub use forms::text_input::{
    Input, TextInputConfig, TextInputState, Textarea, ValidationState,
    bind_keys as bind_text_input_keys,
};
pub use forms::transfer_list::{TransferChangeHandler, TransferListState};
pub use forms::tree_select::{TreeSelectChangeHandler, TreeSelectState};
pub use navigation::breadcrumb::{
    Breadcrumb, BreadcrumbClickHandler, BreadcrumbConfig, BreadcrumbItem, BreadcrumbOverflow,
};
pub use navigation::collapsible::{
    Accordion, AccordionConfig, AccordionHandle, AccordionItem, AccordionMode, Collapsible,
    CollapsibleConfig, CollapsibleHandle,
};
pub use navigation::navigation_menu::{
    NavigationChangeHandler, NavigationItemHandler, NavigationMenu, NavigationMenuConfig,
    NavigationMenuHandle, NavigationMenuItem, NavigationMenuOrientation, NavigationSection,
};
pub use navigation::pagination::{
    PageChangeHandler, PageSlot, Pagination, PaginationConfig, PaginationHandle, page_window,
};
pub use navigation::stepper::{
    Step, StepChangeHandler, StepState, Stepper, StepperConfig, StepperHandle, StepperOrientation,
};
pub use navigation::tabs::{Tabs, TabsConfig, TabsHandle, TabsOrientation, TabsVariant};
pub use overlay_components::command_palette::{
    CommandPalette, CommandPaletteConfig, CommandPaletteHandle, CommandPaletteHandler,
    CommandPaletteItem,
};
pub use overlay_components::menus::{
    ContextMenu, ContextMenuHandle, DropdownMenu, DropdownMenuHandle, MenuConfig, MenuItem,
};
pub use overlay_components::overlay_layer::{DragSpec, EdgeSide, ToastPosition, TriggerMode};
pub use overlay_components::overlays::{
    AlertDialog, AlertDialogHandle, Dialog, DialogConfig, DialogHandle, Drawer, DrawerConfig,
    DrawerHandle, FlyoutCollision, FlyoutMaterial, FlyoutPhase, GlassFlyout, GlassFlyoutConfig,
    GlassFlyoutHandle, HoverCard, HoverCardConfig, HoverCardHandle, OverlayOpenHandle, Popover,
    PopoverConfig, PopoverHandle, Sheet, SheetConfig, SheetHandle,
};
pub use overlay_components::toast::{
    NotificationDefaults, Toast, ToastConfig, ToastData, ToastHandle, ToastHost, ToastVariant,
    notify as notify_toast,
};
pub use overlay_components::tooltip::{
    IntoTooltipSpec, Tooltip, TooltipConfig, TooltipExt, TooltipLayer, TooltipPlacement,
    WithTooltip,
};
