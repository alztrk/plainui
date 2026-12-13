//! Ergonomic prelude: `use plainui::prelude::*;` brings the commonly
//! used component builders, entity text types, theme helpers, and
//! semantic colour roles into scope in one line. Anything not listed
//! here remains available under its full module path
//! (`plainui::components::…`, `plainui::tokens::…`, …), and GPUI
//! itself stays reachable as [`crate::gpui`].
//!
//! ```rust
//! use plainui::prelude::*;
//!
//! let save = Button::new("Save");
//! let agree = CheckboxHandle::new(false);
//! let checkbox = Checkbox::uncontrolled("agree", agree).label("I agree");
//! let toggle = SwitchHandle::new(true);
//! let switch = Switch::uncontrolled("notifications", toggle).label("Notifications");
//! ```

pub use crate::accessibility::{
    AccessibilityConfig, AccessibilityInfo, AccessibilityNode, AccessibilityPlatform,
    ComponentAccessibilityConfig, ContrastLevel, HighContrastPreference, HighContrastSignature,
    HighContrastSignatureCache, SemanticRole, SystemColor, SystemColorPalette, accessibility_tree,
    contrast_ratio, effective_high_contrast, meets_contrast, path_automation_id,
    read_system_colors, refresh_system_high_contrast, system_high_contrast,
    system_high_contrast_palette, theme_mode_from_window_background,
};
pub use crate::assets::{ChainedAssets, DirectoryAssets, EmbeddedAssets, MemoryAssets};
pub use crate::canvas::{
    CanvasPainter, CanvasTransform, CanvasView, PathBounds, PathCmd, Vec2, VectorPath,
    distance_point_to_segment, point_in_circle, point_in_path, point_in_polygon, point_in_rect,
};
pub use crate::charts::{
    Chart, ChartHover, ChartHoverHandler, ChartKind, ChartSeries, LinearScale, nice_ticks,
};
pub use crate::command::{
    Command, CommandError, CommandOverride, CommandRegistry, InvokePlainUiCommand, command_button,
    dispatch_command, global_registry, install_global_listener, register_command,
};
pub use crate::components::{
    Accordion, AccordionConfig, AccordionHandle, AccordionItem, AccordionMode, Alert, AlertConfig,
    AlertDialog, AlertDialogHandle, AlertVariant, AspectRatio, AspectRatioConfig, Autocomplete,
    AutocompleteConfig, AutocompleteHandle, Avatar, AvatarConfig, AvatarGroup, AvatarGroupConfig,
    AvatarSize, AvatarStacking, Badge, BadgeConfig, BadgeSize, BadgeVariant, Banner, Breadcrumb,
    BreadcrumbClickHandler, BreadcrumbConfig, BreadcrumbItem, BreadcrumbOverflow, Button,
    ButtonBehavior, ButtonConfig, ButtonGroup, ButtonGroupConfig, ButtonSize, ButtonStructure,
    ButtonStyleOverride, ButtonVariant, Calendar, CalendarConfig, CalendarHandle, CalendarView,
    CalendarViewChangeHandler, CalendarViewHandle, Card, CardConfig, Carousel, CarouselConfig,
    CarouselHandle, CarouselHandler, Checkbox, CheckboxConfig, CheckboxHandle, CheckboxState, Chip,
    ChipConfig, ChipRemoveHandler, ChipSize, CircularProgress, Collapsible, CollapsibleConfig,
    CollapsibleHandle, ColorChangeHandler, ColorInput, ColorPalette, ColorPicker,
    ColorPickerDropdownState, ColorPickerHandle, ColorSwatch, Combobox, ComboboxConfig,
    ComboboxHandle, CommandPalette, CommandPaletteConfig, CommandPaletteHandle,
    CommandPaletteHandler, CommandPaletteItem, ContentAlignment, ContextMenu, ContextMenuHandle,
    DataColumn, DataGrid, DataGridConfig, DataGridHandle, DataGridViewEntry, DataTable,
    DataTableColumn, DataTableConfig, DataTableHandle, DateChangeHandler, DateClearHandler,
    DateFocusChangeHandler, DateMonthChangeHandler, DatePicker, DatePickerConfig, DatePickerHandle,
    DateRangeChangeHandler, DateRangeHandle, DateRangePicker, DateRangePickerConfig,
    DateSelectHandler, Dialog, DialogConfig, DialogHandle, DisabledDatePredicate, DockDropZone,
    DockLayout, DockLayoutHandle, DockLayoutModel, DockLayoutState, DockPreview, DockablePanel,
    DockablePanelConfig, DockablePanelHandle, DragSpec, Drawer, DrawerConfig, DrawerHandle,
    DropdownMenu, DropdownMenuHandle, Dropzone, EdgeSide, EditableCommitHandler, EditableTextState,
    EmptyState, EmptyStateConfig, Field, FieldGroup, FileEntry, FileExplorer, FileExplorerConfig,
    FileInputSelectHandler, FileInputState, FileNavigateHandler, FileOpenHandler,
    FileSelectHandler, FileSortDirection, FileSortField, FileSortHandler, FileViewMode,
    FlyoutCollision, FlyoutMaterial, FlyoutPhase, GlassFlyout, GlassFlyoutConfig,
    GlassFlyoutHandle, GlassSurface, GlassSurfaceHandle, GlassSurfaceState, GlassSurfaceStatus,
    GridAlign, HoldRepeatConfig, HotkeyChangeHandler, HotkeyInputState, HoverCard, HoverCardConfig,
    HoverCardHandle, IconButton, IconPosition, Image, ImageConfig, ImageFit, Input, InputGroup,
    InputGroupConfig, Kanban, KanbanCard, KanbanColumn, KanbanConfig, KanbanFocusCardHandler,
    KanbanMoveHandler, Kbd, KbdConfig, Label, LabelConfig, LabelPosition, LayoutBoolPersistence,
    LayoutDockPersistence, LayoutDocksPersistence, LayoutMultiSplitPersistence,
    LayoutRatioPersistence, ListBox, ListBoxConfig, ListBoxHandle, ListBoxItem, ListView,
    ListViewConfig, ListViewHandle, LoadingOverlay, MaskedInputConfig, MaskedInputState,
    MenuConfig, MenuItem, MultiSelect, MultiSelectConfig, MultiSelectHandle, MultiSplitMetrics,
    MultiSplitPanel, MultiSplitPanelConfig, MultiSplitPanelHandle, MultiSplitResizeHandler,
    MultiSplitSnapshot, NavigationChangeHandler, NavigationItemHandler, NavigationMenu,
    NavigationMenuConfig, NavigationMenuHandle, NavigationMenuItem, NavigationMenuOrientation,
    NavigationSection, NoticeHandler, NotificationDefaults, NumberHandler, NumberInputConfig,
    NumberInputState, OTPInput, OTPInputConfig, OTPInputHandle, Orientation, OverlayOpenHandle,
    OverscrollBehavior, PageChangeHandler, PageSlot, Pagination, PaginationConfig,
    PaginationHandle, PasswordInputConfig, PasswordInputState, PendingStartHandler,
    PickerOpenHandler, PinInput, PinInputHandle, PlainDate, PlainTime, Popover, PopoverConfig,
    PopoverHandle, ProgressBar, ProgressBarConfig, PropertyGrid, PropertyGridConfig, PropertyRow,
    PropertyValue, RadioButton, RadioConfig, RadioGroup, RadioGroupHandle, RangeSlider,
    RangeSliderConfig, RangeSliderHandle, Rating, RatingConfig, RatingHandle, RatingHandler,
    RatingPrecision, ResizablePanel, ResizablePanelConfig, ResizablePanelHandle, ScrollArea,
    ScrollBehaviorConfig, ScrollMargin, ScrollOrientation, ScrollPadding, ScrollSnapAlign,
    ScrollSnapConfig, ScrollSnapStrictness, Scrollbar, ScrollbarConfig, ScrollbarStyle,
    ScrollbarVisibility, SearchChangeHandler, SearchClearHandler, SearchFieldState,
    SearchSubmitHandler, SectionCard, SegmentedControl, SegmentedControlConfig,
    SegmentedControlHandle, Select, SelectConfig, SelectGroup, SelectHandle, SelectableTextConfig,
    SelectableTextState, Separator, SeparatorConfig, SettingGroup, SettingRow, SettingsMetrics,
    Sheet, SheetConfig, SheetHandle, Sidebar, SidebarConfig, SidebarHandle, SidebarItem,
    SidebarSection, Skeleton, SkeletonConfig, SkeletonShape, Slider, SliderConfig,
    SliderDragPolicy, SliderHandle, SortDirection, SortState, Spinner, SpinnerConfig,
    SpinnerVariant, SplitButton, SplitButtonConfig, SplitButtonHandle, SplitPane,
    SplitPaneConstraints, SplitPaneState, SplitPanel, SplitPanelConfig, StatusBar, StatusBarConfig,
    Step, StepChangeHandler, StepState, Stepper, StepperConfig, StepperHandle, StepperOrientation,
    Switch, SwitchConfig, SwitchHandle, Table, TableColumn, TableConfig, TableHandle, Tabs,
    TabsConfig, TabsHandle, TabsOrientation, TabsVariant, TagsChangeHandler, TagsInputState,
    TextInputConfig, TextInputState, Textarea, TimeChangeHandler, TimePicker, TimePickerConfig,
    TimePickerHandle, Timeline, TimelineConfig, TimelineEvent, TimelineOrientation, TitleBar,
    TitleBarConfig, Toast, ToastConfig, ToastData, ToastHandle, ToastHost, ToastPosition,
    ToastVariant, ToggleButton, ToggleGroup, ToggleGroupConfig, ToggleGroupHandle, ToggleHandle,
    Toolbar, ToolbarConfig, ToolbarDensity, ToolbarGroup, Tooltip, TooltipConfig, TooltipExt,
    TooltipLayer, TooltipPlacement, TransferChangeHandler, TransferListState, TreeGrid,
    TreeGridConfig, TreeItem, TreeSelectChangeHandler, TreeSelectState, TreeView, TreeViewConfig,
    TreeViewHandle, TriggerMode, Typography, TypographyVariant, ValidationState, Weekday,
    WithTooltip, bind_text_input_keys, notify_toast, page_window, scroll_item_into_view, sort_rows,
};
pub use crate::config::{
    ButtonDefaults, ComponentConfigMerge, ConfigError, PalettePreset, PlainUI, PlainUIBuilder,
    PlainUIConfig, ScrollbarDefaults, ShadowPreset, StylePreset, ThemeDefault, TooltipDefaults,
    TypographyPreset,
};
pub use crate::connected::{ConnectedGeometry, GroupOrientation, GroupPosition, GroupSeparator};
pub use crate::context::{ContextConsumer, ContextKey, ContextProvider, context, with_context};
pub use crate::design_systems::DesignSystemKind;
pub use crate::devtools::{
    AccessibilityTreeView, DiagnosticsPanel, PerfSample, clear_perf_samples, diagnostics_lines,
    measure, metadata_lines, perf_samples, tree_node_count, tree_summary,
};
pub use crate::dragdrop::{DragSession, DragSource, DropTarget, cancel_drag};
pub use crate::effects::{
    AdvancedGradientConfig, BlendMode, BlurQuality, ColorFilterConfig, Effect, EffectCapabilities,
    EffectConfig, EffectExt, EffectView, GlassConfig, GradientConfig, GradientDirection,
    GradientInterpolation, GradientMeshConfig, GradientShape, GradientStop, HueInterpolation,
    InnerShadowConfig, ShadowConfig, TransformConfig, TransitionView, apply_effect,
    interpolate_effect,
};
pub use crate::focus::{
    Direction, FocusConfig, FocusTrapConfig, NavigationConfig, handle_directional_key,
    spatial_focus, spatial_next,
};
pub use crate::fonts::{
    FontStack, available_font_families, has_font_family, register_font_bytes, register_fonts,
};
pub use crate::forms::{
    FieldValidator, Form, FormField, FormFieldLike, min_length_validator, range_validator,
    required_validator,
};
pub use crate::glass::{
    Elevation, ElevationProfile, ElevationTransition, GlassCapabilities, GlassError, GlassExt,
    GlassMaterial, GlassMaterialKind, GlassQuality, glass_capabilities,
};
pub use crate::gpui;
pub use crate::i18n::{Locale, StringTable, Translator, format_number};
pub use crate::icons::{
    CombinedAssets, FluentIcon, HeroIcon, Icon, IconConfig, IconKind, IconPack, IconPackMeta,
    IconSource, MaterialIcon, PackIcon, PhosphorIcon, PlainUiAssets, SemanticIcon, pack_icon_names,
    pack_lookup, supports_stroke,
};
pub use crate::interaction::{
    BehaviorPreset, EditableConfig, ExpandableBehavior, InteractionExt, InteractionHandlers,
    OverlayTriggerBehavior, PressableBehavior, PressableState, RangeBehavior, SelectableState,
    SelectionBehavior, ToggleBehavior, ToggleBehaviorConfig, ToggleableState, TriState,
    tri_state_from_name,
};
pub use crate::layout::{
    Box as PlainBox, Center, Container, Fixed, Flex, Grid, GridAreaPlacement, GridConfig, GridFlow,
    GridRepeat, GridRule, GridTemplatePart, GridTrackSize, HStack, Inline, Intrinsic,
    LayoutAlignContent, LayoutAlignItems, LayoutConfig, LayoutDirection, LayoutJustify,
    ScrollLinked, ScrollLinkedAxis, Spacer, Split, Stack, Sticky, VStack, Wrap,
};
pub use crate::metadata::{ComponentMetadata, component_metadata, metadata_count, metadata_for};
pub use crate::motion::{
    Animated, AnimatedView, AnimationConfig, AnimationDirection, AnimationFillMode,
    AnimationHandle, AnimationPlayback, AnimationRepeat, AnimationTrigger, Easing, Interpolate,
    Keyframe, MotionConfig, MotionExt, MotionPreference, PresencePhase, PresenceView, Property,
    PropertyTransition, ScrollMotion, SpringConfig, StaggerConfig, StaggerOrder, Transition,
    TransitionDriver, interpolate_style, sanitize, staggered_animation,
};
pub use crate::overlay::{
    DismissConfig, DismissReason, OverlayDefaults, OverlayKind, ScrollBehavior,
};
pub use crate::overlay::{
    OverlayAlignment, OverlayConfig, OverlayFrame, OverlayMode, OverlayPlacement, OverlaySide,
};
pub use crate::persistence::{
    FileStore, MemoryStore, PersistBinding, PersistStore, PersistenceError, load_typed,
    persist_router, persist_signal, save_typed,
};
pub use crate::pointer_capture::{
    CaptureLostHandler, acquire as acquire_pointer_capture, cancel as cancel_pointer_capture,
    is_owner as is_pointer_capture_owner, owner_of as pointer_capture_owner,
    release as release_pointer_capture,
};
pub use crate::reactive::{Signal, Subscription, batch, setter_for};
pub use crate::rendering::{
    RendererCapabilities, RenderingConfig, ResourceDiagnostics, Transform2D, resource_diagnostics,
};
pub use crate::responsive::{
    ContainerCondition, Observed, ObservedEntry, ObservedHandler, ObservedVisibility, PeerSnapshot,
    PeerState, ResizeObserver, Responsive, ResponsiveCondition, ResponsiveOrientation,
    ScopeCondition, ScopeSnapshot, StyleScope, TextLayoutDirection, VisibilityObserver,
    clear_peer_state, publish_peer_state, resolve_layout_direction,
    resolve_layout_direction_for_texts, wrap_responsive_rules,
};
pub use crate::richtext::{
    Callout, CalloutVariant, CodeBlock, RichText, SpanStyle, TextLink, TextSpan, measure_text,
};
pub use crate::routing::{RouteError, RouteMatch, Router, match_route};
pub use crate::semantic::SemanticColor;
pub use crate::semantic_actions::{
    ActionError, SemanticAction, SemanticActionHandler, dispatch as dispatch_semantic_action,
    has_handler as has_semantic_handler,
};
pub use crate::shaders::{
    MaskConfig, MaskMode, MaskSource, SamplerAddressMode, SamplerConfig, SamplerFilter,
    SamplerMipFilter, ShaderConfig, ShaderError, ShaderMaterial, ShaderMaterialInstance,
    ShaderTextureBinding, ShaderUniform, distortion_material, register_shader_texture,
};
pub use crate::shell::{
    MenuBar, MenuDef, MenuItemDef, PlatformInfo, ShellConfig, close_window, open_shell_window,
};
pub use crate::slots::{Slot, SlotContext};
pub use crate::sparkline::{
    Sparkline, SparklineBar, SparklineBaseline, SparklineColor, SparklineGeometry,
    SparklineMarkers, SparklineMetrics, SparklinePoint, SparklineStyle, SparklineTrend,
};
pub use crate::style::{
    Color, PlainStyleExt, StackingLayer, Style, StyleAlignSelf, StyleColor, StyleDirection,
    StyleLength, StyleLineKind, StylePointerEvents, StylePosition, StyleStrikethrough,
    StyleTextShadow, StyleUnderline, StyleUnset, StyleVisibility, StyleWhiteSpace, StyleWordBreak,
    TextTransform, TypographyConfig,
};
pub use crate::text_engine::{ParagraphDirection, TextDirection, TextEditingEngine};
pub use crate::text_mapping::TextIndexMap;
pub use crate::theme::{
    DesignSystem, HighContrastThemePolicy, Theme, ThemeMode, apply_high_contrast_if_active,
    apply_high_contrast_with_state,
};
pub use crate::tokens::{ControlSize, IconSize, Radius, TextSize, Weight};
pub use crate::virtualization::{
    FixedWindow, VariableVirtualList, VariableWindow, VirtualAlign, VirtualItemRenderer,
    VirtualList, scroll_strategy, scroll_virtual_list_to, variable_list_state,
};
