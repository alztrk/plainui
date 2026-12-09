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
pub use actions::button;
pub use data::{datagrid, scrollbar};
pub use display::{avatar, badge, card, progress, separator, skeleton, spinner};
pub use forms::{
    checkbox, label, listbox, number_input, radio, select, selectable_text, slider, switch,
    text_input,
};
pub use navigation::{collapsible, tabs};
pub(crate) use overlay_components::overlay_layer;
pub use overlay_components::{menus, overlays, toast, tooltip};

pub use actions::button::{
    Button, ButtonBehavior, ButtonConfig, ButtonGroup, ButtonSize, ButtonStructure,
    ButtonStyleOverride, ButtonVariant, ClickHandler, ContentAlignment, IconButton, IconPosition,
    InteractionConfig, KeyDownHandler, KeyUpHandler, MouseMoveHandler, SplitButton,
    SplitButtonHandle, ToggleButton, ToggleHandle, ToggleHandler,
};
pub use data::datagrid::{
    DataColumn, DataGrid, GridAlign, GridCellRenderer, GridMultiSelectHandler, GridSelectHandler,
    GridSortHandler, SortDirection, SortState, sort_rows,
};
pub use data::scrollbar::{
    AUTO_HIDE_QUIET, OverscrollBehavior, ScrollArea, ScrollBehaviorConfig, ScrollMargin,
    ScrollOrientation, ScrollPadding, ScrollSnapAlign, ScrollSnapConfig, ScrollSnapStrictness,
    Scrollbar, ScrollbarConfig, ScrollbarStyle, ScrollbarVisibility, scroll_item_into_view,
};
pub use display::avatar::{Avatar, AvatarConfig, AvatarSize};
pub use display::badge::{Badge, BadgeConfig, BadgeSize, BadgeVariant};
pub use display::card::{Card, CardConfig};
pub use display::progress::{ProgressBar, ProgressBarConfig};
pub use display::separator::{Orientation, Separator, SeparatorConfig};
pub use display::skeleton::{Skeleton, SkeletonConfig, SkeletonShape};
pub use display::spinner::{Spinner, SpinnerConfig, SpinnerElement};
pub use focus_watcher::FocusHandler;
pub use forms::checkbox::{Checkbox, CheckboxConfig, CheckboxHandle, CheckboxState, LabelPosition};
pub use forms::label::{Label, LabelConfig};
pub use forms::listbox::{ListBox, ListBoxConfig, ListBoxHandle, ListBoxItem};
pub use forms::number_input::{NumberHandler, NumberInputConfig, NumberInputState};
pub use forms::radio::{RadioButton, RadioConfig, RadioGroup, RadioGroupHandle};
pub use forms::select::{Select, SelectConfig, SelectHandle};
pub use forms::selectable_text::SelectableTextState;
pub use forms::slider::{Slider, SliderConfig, SliderDragPolicy, SliderHandle};
pub use forms::switch::{Switch, SwitchConfig, SwitchHandle};
pub use forms::text_input::{
    Input, TextInputConfig, TextInputState, Textarea, ValidationState,
    bind_keys as bind_text_input_keys,
};
pub use navigation::collapsible::{
    Accordion, AccordionConfig, AccordionHandle, AccordionItem, AccordionMode, Collapsible,
    CollapsibleConfig, CollapsibleHandle,
};
pub use navigation::tabs::{Tabs, TabsConfig, TabsHandle, TabsOrientation, TabsVariant};
pub use overlay_components::menus::{ContextMenu, DropdownMenu, MenuConfig, MenuItem};
pub use overlay_components::overlay_layer::{DragSpec, EdgeSide, ToastPosition, TriggerMode};
pub use overlay_components::overlays::{
    AlertDialog, Dialog, DialogConfig, Drawer, DrawerConfig, HoverCard, HoverCardConfig, Popover,
    PopoverConfig, Sheet, SheetConfig,
};
pub use overlay_components::toast::{
    NotificationDefaults, Toast, ToastConfig, ToastData, ToastHandle, ToastHost, ToastVariant,
    notify as notify_toast,
};
pub use overlay_components::tooltip::{
    IntoTooltipSpec, Tooltip, TooltipConfig, TooltipExt, TooltipLayer, TooltipPlacement,
    WithTooltip,
};
