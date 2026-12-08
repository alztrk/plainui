//! PlainUI components, built on the Phase 1 design system (colours,
//! tokens, semantic roles, themes) and GPUI's native element/event
//! systems. Components are value-type GPUI elements: build them in
//! `render`, style them through variants/tokens/theme, and drive them
//! with closures or view listeners — raw GPUI remains accessible via
//! `crate::gpui` at every level.
//!
//! Layout/responsive/animation *engines* are deliberately not here yet
//! (deferred roadmap phases); components use GPUI's own layout and the
//! small set of GPUI-native animation mechanisms they need.

/// Circular avatar.
pub mod avatar;
/// Status badge pill.
pub mod badge;
/// Button family (`Button`, `IconButton`, `ButtonGroup`, `SplitButton`,
/// `ToggleButton`).
pub mod button;
/// Surface card container.
pub mod card;
/// Checkbox (controlled + state helper).
pub mod checkbox;
/// Collapsible sections and grouped Accordion (expandable).
pub mod collapsible;
/// Sortable/selectable data grid on virtualized rows.
pub mod datagrid;
/// Focus transition watcher used for `on_focus`/`on_blur`.
pub mod focus_watcher;
/// Form label.
pub mod label;
/// Option listbox (single/multiple selection).
pub mod listbox;
/// Dropdown/context menus on the shared overlay layer.
pub mod menus;
/// Numeric text field with steppers (entity).
pub mod number_input;
/// Shared anchored-overlay layer machinery (popover/dialog/menus).
pub(crate) mod overlay_layer;
/// Advanced overlay components: Popover, Dialog, AlertDialog,
/// Drawer/Sheet, HoverCard.
pub mod overlays;
/// Linear progress bar.
pub mod progress;
/// Radio button and group.
pub mod radio;
/// Scrollbar and ScrollArea.
pub mod scrollbar;
/// Controlled select dropdown.
pub mod select;
/// Read-only selectable text entity.
pub mod selectable_text;
/// Horizontal/vertical separator.
pub mod separator;
/// Shimmering skeleton placeholder.
pub mod skeleton;
/// Draggable slider.
pub mod slider;
/// Rotating loading spinner (custom GPUI element).
pub mod spinner;
/// Toggle switch.
pub mod switch;
/// Controlled tabs.
pub mod tabs;
/// Editable text input / textarea entity with IME, selection, clipboard.
pub mod text_input;
/// Toast notifications + window-scoped notification manager/host.
pub mod toast;
/// Hover tooltip.
pub mod tooltip;

pub use avatar::{Avatar, AvatarConfig, AvatarSize};
pub use badge::{Badge, BadgeConfig, BadgeSize, BadgeVariant};
pub use button::{
    Button, ButtonBehavior, ButtonConfig, ButtonGroup, ButtonSize, ButtonStructure,
    ButtonStyleOverride, ButtonVariant, ClickHandler, ContentAlignment, IconButton, IconPosition,
    InteractionConfig, KeyDownHandler, KeyUpHandler, MouseMoveHandler, SplitButton, ToggleButton,
    ToggleHandle, ToggleHandler,
};
pub use card::{Card, CardConfig};
pub use checkbox::{Checkbox, CheckboxConfig, CheckboxHandle, CheckboxState, LabelPosition};
pub use collapsible::{
    Accordion, AccordionConfig, AccordionHandle, AccordionItem, AccordionMode, Collapsible,
    CollapsibleConfig, CollapsibleHandle,
};
pub use datagrid::{
    DataColumn, DataGrid, GridAlign, GridCellRenderer, GridSelectHandler, GridSortHandler,
    SortDirection, SortState, sort_rows,
};
pub use focus_watcher::FocusHandler;
pub use label::{Label, LabelConfig};
pub use listbox::{ListBox, ListBoxConfig, ListBoxHandle, ListBoxItem};
pub use menus::{ContextMenu, DropdownMenu, MenuConfig, MenuItem};
pub use number_input::{NumberHandler, NumberInputConfig, NumberInputState};
pub use overlay_layer::{DragSpec, EdgeSide, ToastPosition, TriggerMode};
pub use overlays::{
    AlertDialog, Dialog, DialogConfig, Drawer, DrawerConfig, HoverCard, HoverCardConfig, Popover,
    PopoverConfig, Sheet, SheetConfig,
};
pub use progress::{ProgressBar, ProgressBarConfig};
pub use radio::{RadioButton, RadioConfig, RadioGroup};
pub use scrollbar::{
    AUTO_HIDE_QUIET, OverscrollBehavior, ScrollArea, ScrollBehaviorConfig, ScrollMargin,
    ScrollOrientation, ScrollPadding, ScrollSnapAlign, ScrollSnapConfig, ScrollSnapStrictness,
    Scrollbar, ScrollbarConfig, ScrollbarStyle, ScrollbarVisibility, scroll_item_into_view,
};
pub use select::{Select, SelectConfig};
pub use selectable_text::SelectableTextState;
pub use separator::{Orientation, Separator, SeparatorConfig};
pub use skeleton::{Skeleton, SkeletonConfig, SkeletonShape};
pub use slider::{Slider, SliderConfig, SliderDragPolicy, SliderHandle};
pub use spinner::{Spinner, SpinnerConfig, SpinnerElement};
pub use switch::{Switch, SwitchConfig, SwitchHandle};
pub use tabs::{Tabs, TabsConfig, TabsOrientation, TabsVariant};
pub use text_input::{
    Input, TextInputConfig, TextInputState, Textarea, ValidationState,
    bind_keys as bind_text_input_keys,
};
pub use toast::{
    NotificationDefaults, Toast, ToastConfig, ToastData, ToastHandle, ToastHost, ToastVariant,
    notify as notify_toast,
};
pub use tooltip::{
    IntoTooltipSpec, Tooltip, TooltipConfig, TooltipExt, TooltipLayer, TooltipPlacement,
    WithTooltip,
};
