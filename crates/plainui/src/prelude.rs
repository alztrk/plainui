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
    ComponentAccessibilityConfig, ContrastLevel, HighContrastPreference, SemanticRole,
    accessibility_tree, contrast_ratio, meets_contrast, path_automation_id, system_high_contrast,
};
pub use crate::components::{
    AlertDialog, Avatar, AvatarConfig, AvatarSize, Badge, BadgeConfig, BadgeSize, BadgeVariant,
    Button, ButtonConfig, ButtonGroup, ButtonSize, ButtonStyleOverride, ButtonVariant, Card,
    CardConfig, Checkbox, CheckboxConfig, CheckboxHandle, CheckboxState, ContextMenu, Dialog,
    DialogConfig, DragSpec, Drawer, DrawerConfig, DropdownMenu, EdgeSide, HoverCard,
    HoverCardConfig, IconButton, Input, Label, LabelConfig, MenuConfig, MenuItem, Orientation,
    Popover, PopoverConfig, ProgressBar, ProgressBarConfig, RadioButton, RadioConfig, RadioGroup,
    ScrollArea, ScrollBehaviorConfig, ScrollOrientation, ScrollSnapAlign, ScrollSnapConfig,
    ScrollSnapStrictness, Scrollbar, ScrollbarStyle, ScrollbarVisibility, Select, SelectConfig,
    SelectableTextState, Separator, SeparatorConfig, Sheet, SheetConfig, Skeleton, SkeletonConfig,
    SkeletonShape, Slider, SliderConfig, SliderHandle, Spinner, SpinnerConfig, SplitButton, Switch,
    SwitchConfig, SwitchHandle, Tabs, TabsConfig, TabsVariant, TextInputConfig, TextInputState,
    Textarea, Toast, ToastConfig, ToastData, ToastHandle, ToastHost, ToastPosition, ToastVariant,
    ToggleButton, ToggleHandle, Tooltip, TooltipConfig, TooltipExt, TooltipLayer, TooltipPlacement,
    TriggerMode, ValidationState, WithTooltip, notify_toast,
};
pub use crate::config::{
    ButtonDefaults, ComponentConfigMerge, ConfigError, PalettePreset, PlainUI, PlainUIBuilder,
    PlainUIConfig, ScrollbarDefaults, ShadowPreset, StylePreset, ThemeDefault, TooltipDefaults,
    TypographyPreset,
};
pub use crate::connected::{ConnectedGeometry, GroupOrientation, GroupPosition, GroupSeparator};
pub use crate::effects::{
    AdvancedGradientConfig, BlurQuality, ColorFilterConfig, Effect, EffectCapabilities,
    EffectConfig, EffectExt, EffectView, GlassConfig, GradientConfig, GradientDirection,
    GradientShape, GradientStop, InnerShadowConfig, ShadowConfig, TransformConfig, TransitionView,
    apply_effect, interpolate_effect,
};
pub use crate::focus::{
    Direction, FocusConfig, FocusTrapConfig, NavigationConfig, handle_directional_key,
    spatial_focus, spatial_next,
};
pub use crate::gpui;
pub use crate::icons::{
    CombinedAssets, FluentIcon, HeroIcon, Icon, IconConfig, IconKind, IconPack, IconPackMeta,
    IconSource, MaterialIcon, PackIcon, PhosphorIcon, PlainUiAssets, SemanticIcon, pack_icon_names,
    pack_lookup, supports_stroke,
};
pub use crate::interaction::{
    InteractionExt, InteractionHandlers, PressableState, SelectableState, ToggleableState,
};
pub use crate::layout::{
    Box as PlainBox, Center, Container, Fixed, Flex, Grid, GridAreaPlacement, GridConfig,
    GridFlow, GridRepeat, GridRule, GridTemplatePart, GridTrackSize, HStack, Intrinsic,
    LayoutAlignContent, LayoutAlignItems, LayoutConfig, LayoutDirection, LayoutJustify, Spacer,
    Split, Stack, Sticky, VStack, Wrap,
};
pub use crate::metadata::{ComponentMetadata, component_metadata, metadata_count, metadata_for};
pub use crate::motion::{
    Animated, AnimatedView, AnimationConfig, AnimationDirection, AnimationFillMode,
    AnimationHandle, AnimationPlayback, AnimationRepeat, AnimationTrigger, Easing, Interpolate,
    Keyframe, MotionConfig, MotionExt, MotionPreference, PresenceView, Property,
    PropertyTransition, SpringConfig, StaggerConfig, StaggerOrder, Transition, TransitionDriver,
    interpolate_style, sanitize, staggered_animation,
};
pub use crate::overlay::{
    DismissConfig, DismissReason, OverlayDefaults, OverlayKind, ScrollBehavior,
};
pub use crate::overlay::{
    OverlayAlignment, OverlayConfig, OverlayFrame, OverlayMode, OverlayPlacement, OverlaySide,
};
pub use crate::pointer_capture::{
    CaptureLostHandler, acquire as acquire_pointer_capture, cancel as cancel_pointer_capture,
    is_owner as is_pointer_capture_owner, owner_of as pointer_capture_owner,
    release as release_pointer_capture,
};
pub use crate::rendering::{RendererCapabilities, RenderingConfig, Transform2D};
pub use crate::responsive::{
    ContainerCondition, Observed, ObservedEntry, ObservedHandler, ResizeObserver, Responsive,
    ResponsiveCondition, ResponsiveOrientation, ScopeCondition, ScopeSnapshot, StyleScope,
    VisibilityObserver,
};
pub use crate::semantic::SemanticColor;
pub use crate::semantic_actions::{
    ActionError, SemanticAction, SemanticActionHandler, dispatch as dispatch_semantic_action,
    has_handler as has_semantic_handler,
};
pub use crate::shaders::{
    SamplerAddressMode, SamplerConfig, SamplerFilter, SamplerMipFilter, ShaderConfig, ShaderError,
    ShaderTextureBinding, register_shader_texture,
};
pub use crate::slots::Slot;
pub use crate::style::{
    Color, PlainStyleExt, StackingLayer, Style, StyleAlignSelf, StyleColor, StyleDirection,
    StyleLength, StylePosition, StyleVisibility, TextTransform,
};
pub use crate::theme::{DesignSystem, Theme, ThemeMode};
pub use crate::tokens::{ControlSize, IconSize, Radius, TextSize, Weight};
