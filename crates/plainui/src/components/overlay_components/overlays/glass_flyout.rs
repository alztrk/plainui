//! Anchored glass flyout overlay (`GlassFlyout`).
//!
//! `GlassFlyout` composes PlainUI's shared overlay layer
//! ([`AnchoredLayer`]), [`GlassSurface`], surface [`Elevation`]
//! (defaulting to [`Elevation::Flyout`]), and [`PresenceView`] into
//! one anchored panel for quick-settings, tray, and contextual
//! controls.
//!
//! Interaction (click/keyboard trigger, outside-click dismissal,
//! Escape dismissal, focus scoping and restoration) lives on
//! [`AnchoredLayer`] and is decoupled from [`GlassSurface`] rendering,
//! so switching glass to `Fallback` or `Off` (disabled, reduced
//! transparency, or an invalid custom material) never breaks
//! open/close or dismissal behaviour.

use crate::accessibility::{
    AccessibilityConfig, AccessibilityInfo, SemanticRole, wrap_accessible,
    wrap_accessible_with_actions,
};
use crate::components::display::glass_surface::{
    GlassSurface, GlassSurfaceHandle, GlassSurfaceStatus,
};
use crate::components::overlay_layer::{
    AnchoredLayer, LayerContext, LayerMode, OpenChangeHandler, OverlayContentBuilder, TriggerMode,
};
use crate::focus::FocusTrapConfig;
use crate::glass::{Elevation, GlassMaterial, GlassMaterialKind};
use crate::motion::{
    AnimationConfig, AnimationFillMode, Easing, Keyframe, MotionPreference, PresencePhase,
    PresenceView, derived_element_id, request_frame_coalesced,
};
use crate::overlay::{
    DEFAULT_OVERLAY_GAP, DEFAULT_OVERLAY_PADDING, DismissConfig, DismissReason, OverlayConfig,
    OverlayKind, OverlayPlacement, OverlaySide,
};
use crate::semantic::SemanticColor;
use crate::slots::Slot;
use crate::styling::TokenStyleExt;
use crate::text_engine::ParagraphDirection;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{
    AnyElement, App, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    SharedString, Styled, Window, div, px,
};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use super::helpers::{
    OverlayOpenHandle, effective_controlled, effective_open, effective_semantic_handler,
    resolve_slot, slot_cell,
};

const FLYOUT_ENTER_TOP_KEYFRAMES: [Keyframe; 2] = [
    Keyframe::new(0.0).opacity(0.0).translate_y(8.0),
    Keyframe::new(1.0).opacity(1.0).translate_y(0.0),
];

const FLYOUT_ENTER_BOTTOM_KEYFRAMES: [Keyframe; 2] = [
    Keyframe::new(0.0).opacity(0.0).translate_y(-8.0),
    Keyframe::new(1.0).opacity(1.0).translate_y(0.0),
];

const FLYOUT_ENTER_LEFT_KEYFRAMES: [Keyframe; 2] = [
    Keyframe::new(0.0).opacity(0.0).translate_x(8.0),
    Keyframe::new(1.0).opacity(1.0).translate_x(0.0),
];

const FLYOUT_ENTER_RIGHT_KEYFRAMES: [Keyframe; 2] = [
    Keyframe::new(0.0).opacity(0.0).translate_x(-8.0),
    Keyframe::new(1.0).opacity(1.0).translate_x(0.0),
];

const FLYOUT_EXIT_KEYFRAMES: [Keyframe; 2] = [
    Keyframe::new(0.0).opacity(1.0),
    Keyframe::new(1.0).opacity(0.0),
];

/// Viewport edge collision policy for [`GlassFlyout`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlyoutCollision {
    /// Flip to the opposite side when the preferred side does not fit
    /// and clamp the cross axis inside the viewport.
    #[default]
    Flip,
    /// Keep the requested side, fitting along the main axis and
    /// clamping the cross axis inside the viewport.
    Clamp,
    /// Disable flipping and cross-axis shifting (the overlay engine
    /// still refuses to cover the trigger).
    None,
}

/// Material source for a [`GlassFlyout`]'s [`GlassSurface`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[allow(clippy::large_enum_variant)] // keeps FlyoutMaterial Copy and const-constructible without heap allocation
pub enum FlyoutMaterial {
    /// Use the token-driven material of [`GlassFlyoutConfig::elevation`]
    /// (default: [`Elevation::Flyout`]).
    #[default]
    Elevation,
    /// Use a named PlainUI glass preset family (`GlassMaterial::preset`).
    Preset(GlassMaterialKind),
    /// Use an explicit [`GlassMaterial`].
    Custom(GlassMaterial),
}

/// Lifecycle phase of a [`GlassFlyout`], mirroring [`PresencePhase`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum FlyoutPhase {
    /// Flyout is closed and unmounted from the deferred overlay layer.
    #[default]
    Closed,
    /// Flyout is playing its enter transition.
    Opening,
    /// Flyout is open and settled.
    Open,
    /// Flyout is playing its exit transition before unmounting.
    Closing,
}

impl From<PresencePhase> for FlyoutPhase {
    fn from(phase: PresencePhase) -> Self {
        match phase {
            PresencePhase::Hidden => FlyoutPhase::Closed,
            PresencePhase::Entering => FlyoutPhase::Opening,
            PresencePhase::Shown => FlyoutPhase::Open,
            PresencePhase::Exiting => FlyoutPhase::Closing,
        }
    }
}

/// Reusable configuration for [`GlassFlyout`].
#[derive(Clone, Debug, PartialEq)]
pub struct GlassFlyoutConfig {
    /// Preferred anchor placement (`TooltipPlacement` is an alias).
    pub placement: OverlayPlacement,
    /// Viewport edge collision policy (default [`FlyoutCollision::Flip`]).
    pub collision: FlyoutCollision,
    /// Gap between the trigger and flyout in logical px (default 8).
    pub gap_px: f32,
    /// Viewport padding in logical px (default 8).
    pub padding_px: f32,
    /// Surface elevation level (default [`Elevation::Flyout`]).
    pub elevation: Elevation,
    /// Glass material source (default [`FlyoutMaterial::Elevation`]).
    pub material: FlyoutMaterial,
    /// Optional corner radius token override.
    pub radius: Option<Radius>,
    /// Whether glass is enabled (`false` paints an opaque tint and
    /// reports `Off / disabled` without affecting interaction).
    pub glass_enabled: bool,
    /// Force opaque tint rendering (`true` reports
    /// `Off / reduced_transparency` without affecting interaction).
    pub reduced_transparency: bool,
    /// Custom enter animation (`None` derives a directional slide+fade
    /// using `theme.tokens.duration_fast_ms`).
    pub enter_motion: Option<AnimationConfig>,
    /// Custom exit animation (`None` derives a fade-out using
    /// `theme.tokens.duration_fast_ms`).
    pub exit_motion: Option<AnimationConfig>,
    /// Optional reduced-motion override (`None` follows global config
    /// and OS/GPUI reduced-motion settings).
    pub motion_preference: Option<MotionPreference>,
    /// Dismissal configuration (default: Escape and outside click on).
    pub dismiss: DismissConfig,
    /// How the trigger activates the flyout (default [`TriggerMode::Click`]).
    pub trigger_mode: TriggerMode,
    /// Focus scoping and close-time restoration (default: enabled and
    /// restore-on-close).
    pub trap: FocusTrapConfig,
    /// Writing direction (`Auto` resolves LTR; RTL mirrors `Start`/`End`).
    pub direction: ParagraphDirection,
    /// Accessibility defaults applied to the open `Dialog` panel.
    pub accessibility: AccessibilityConfig,
}

impl Default for GlassFlyoutConfig {
    fn default() -> GlassFlyoutConfig {
        GlassFlyoutConfig::new()
    }
}

impl GlassFlyoutConfig {
    /// Default flyout configuration: `Top` placement, `Flip` collision,
    /// [`Elevation::Flyout`], click trigger, Escape/outside-click
    /// dismissal, and focus restoration enabled.
    #[must_use]
    pub const fn new() -> GlassFlyoutConfig {
        GlassFlyoutConfig {
            placement: OverlayPlacement::Top,
            collision: FlyoutCollision::Flip,
            gap_px: DEFAULT_OVERLAY_GAP,
            padding_px: DEFAULT_OVERLAY_PADDING,
            elevation: Elevation::Flyout,
            material: FlyoutMaterial::Elevation,
            radius: None,
            glass_enabled: true,
            reduced_transparency: false,
            enter_motion: None,
            exit_motion: None,
            motion_preference: None,
            dismiss: DismissConfig::new(),
            trigger_mode: TriggerMode::Click,
            trap: FocusTrapConfig::new(),
            direction: ParagraphDirection::Auto,
            accessibility: AccessibilityConfig::new(),
        }
    }

    /// Preferred anchor placement.
    #[must_use]
    pub const fn placement(mut self, placement: OverlayPlacement) -> GlassFlyoutConfig {
        self.placement = placement;
        self
    }

    /// Viewport edge collision policy.
    #[must_use]
    pub const fn collision(mut self, collision: FlyoutCollision) -> GlassFlyoutConfig {
        self.collision = collision;
        self
    }

    /// Gap between trigger and flyout in logical px.
    #[must_use]
    pub const fn gap_px(mut self, gap: f32) -> GlassFlyoutConfig {
        self.gap_px = gap;
        self
    }

    /// Viewport edge padding in logical px.
    #[must_use]
    pub const fn padding_px(mut self, padding: f32) -> GlassFlyoutConfig {
        self.padding_px = padding;
        self
    }

    /// Surface elevation level (default [`Elevation::Flyout`]).
    #[must_use]
    pub const fn elevation(mut self, elevation: Elevation) -> GlassFlyoutConfig {
        self.elevation = elevation;
        self
    }

    /// Explicit glass material source.
    #[must_use]
    pub const fn material(mut self, material: FlyoutMaterial) -> GlassFlyoutConfig {
        self.material = material;
        self
    }

    /// Use a preset glass family while keeping the elevation's shadow.
    #[must_use]
    pub const fn material_preset(mut self, kind: GlassMaterialKind) -> GlassFlyoutConfig {
        self.material = FlyoutMaterial::Preset(kind);
        self
    }

    /// Use a custom [`GlassMaterial`].
    #[must_use]
    pub const fn custom_material(mut self, material: GlassMaterial) -> GlassFlyoutConfig {
        self.material = FlyoutMaterial::Custom(material);
        self
    }

    /// Corner radius token override.
    #[must_use]
    pub const fn radius(mut self, radius: Radius) -> GlassFlyoutConfig {
        self.radius = Some(radius);
        self
    }

    /// Enable or disable glass composition (`false` paints opaque tint).
    #[must_use]
    pub const fn glass_enabled(mut self, enabled: bool) -> GlassFlyoutConfig {
        self.glass_enabled = enabled;
        self
    }

    /// Force opaque tint rendering (reduced transparency).
    #[must_use]
    pub const fn reduced_transparency(mut self, reduced: bool) -> GlassFlyoutConfig {
        self.reduced_transparency = reduced;
        self
    }

    /// Custom enter animation.
    #[must_use]
    pub const fn enter_motion(mut self, motion: AnimationConfig) -> GlassFlyoutConfig {
        self.enter_motion = Some(motion);
        self
    }

    /// Custom exit animation.
    #[must_use]
    pub const fn exit_motion(mut self, motion: AnimationConfig) -> GlassFlyoutConfig {
        self.exit_motion = Some(motion);
        self
    }

    /// Reduced-motion preference override.
    #[must_use]
    pub const fn motion_preference(mut self, preference: MotionPreference) -> GlassFlyoutConfig {
        self.motion_preference = Some(preference);
        self
    }

    /// Dismissal configuration.
    #[must_use]
    pub const fn dismiss(mut self, dismiss: DismissConfig) -> GlassFlyoutConfig {
        self.dismiss = dismiss;
        self
    }

    /// Dismiss when Escape is pressed.
    #[must_use]
    pub const fn dismiss_on_escape(mut self, value: bool) -> GlassFlyoutConfig {
        self.dismiss.on_escape = value;
        self
    }

    /// Dismiss when clicking outside the flyout and trigger.
    #[must_use]
    pub const fn dismiss_on_outside_click(mut self, value: bool) -> GlassFlyoutConfig {
        self.dismiss.on_outside_click = value;
        self
    }

    /// Trigger activation mode.
    #[must_use]
    pub const fn trigger_mode(mut self, mode: TriggerMode) -> GlassFlyoutConfig {
        self.trigger_mode = mode;
        self
    }

    /// Focus-trap and close-time restoration configuration.
    #[must_use]
    pub const fn trap(mut self, trap: FocusTrapConfig) -> GlassFlyoutConfig {
        self.trap = trap;
        self
    }

    /// Writing direction (`Auto` resolves LTR; RTL mirrors `Start`/`End`).
    #[must_use]
    pub const fn direction(mut self, direction: ParagraphDirection) -> GlassFlyoutConfig {
        self.direction = direction;
        self
    }

    /// Accessibility defaults for the open dialog panel.
    #[must_use]
    pub const fn accessibility(mut self, accessibility: AccessibilityConfig) -> GlassFlyoutConfig {
        self.accessibility = accessibility;
        self
    }
}

/// Shared handle exposing a [`GlassFlyout`]'s open state, lifecycle
/// phase, and reported [`GlassSurfaceStatus`].
#[derive(Clone, Debug)]
pub struct GlassFlyoutHandle {
    /// Underlying [`GlassSurfaceHandle`] reporting the panel's rendered
    /// glass state (`Live`, `Fallback`, or `Off` with cause).
    pub surface: GlassSurfaceHandle,
    open: OverlayOpenHandle,
    phase: Rc<Cell<FlyoutPhase>>,
}

impl GlassFlyoutHandle {
    /// Create a new closed flyout handle. Until the flyout opens and
    /// renders its glass panel, [`Self::surface_status`] reports
    /// `Off / "not_rendered"`.
    #[must_use]
    pub fn new(cx: &mut App) -> GlassFlyoutHandle {
        GlassFlyoutHandle {
            surface: GlassSurfaceHandle::new(cx),
            open: OverlayOpenHandle::new(false),
            phase: Rc::new(Cell::new(FlyoutPhase::Closed)),
        }
    }

    /// Whether the flyout is logically open.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open.is_open()
    }

    /// Current presence lifecycle phase (`Closed`, `Opening`, `Open`,
    /// or `Closing`).
    #[must_use]
    pub fn phase(&self) -> FlyoutPhase {
        self.phase.get()
    }

    /// Open the flyout and schedule a redraw.
    pub fn open(&self, window: &mut Window, _cx: &mut App) {
        self.open.open();
        window.refresh();
        request_frame_coalesced(window);
    }

    /// Dismiss the flyout and schedule a redraw.
    pub fn dismiss(&self, window: &mut Window, _cx: &mut App) {
        self.open.close();
        window.refresh();
        request_frame_coalesced(window);
    }

    /// Toggle the flyout open/closed, scheduling a redraw, and return
    /// the new logical open state.
    pub fn toggle(&self, window: &mut Window, _cx: &mut App) -> bool {
        let next = self.open.toggle();
        window.refresh();
        request_frame_coalesced(window);
        next
    }

    /// Reported glass rendering status of the flyout's [`GlassSurface`].
    #[must_use]
    pub fn surface_status(&self, cx: &App) -> GlassSurfaceStatus {
        self.surface.status(cx)
    }
}

/// Anchored glass flyout component.
pub struct GlassFlyout {
    id: ElementId,
    trigger: Slot,
    content: Slot,
    header: Slot,
    footer: Slot,
    config: GlassFlyoutConfig,
    handle: Option<GlassFlyoutHandle>,
    open: Option<bool>,
    on_open_change: Option<OpenChangeHandler>,
    trigger_focus: Option<FocusHandle>,
    focus_handles: Vec<FocusHandle>,
    theme: Option<Theme>,
    accessibility: AccessibilityInfo,
}

impl GlassFlyout {
    /// Create a new glass flyout with stable element `id`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> GlassFlyout {
        GlassFlyout {
            id: id.into(),
            trigger: Slot::Empty,
            content: Slot::Empty,
            header: Slot::Empty,
            footer: Slot::Empty,
            config: GlassFlyoutConfig::new(),
            handle: None,
            open: None,
            on_open_change: None,
            trigger_focus: None,
            focus_handles: Vec::new(),
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Dialog),
        }
    }

    /// Trigger element that anchors the flyout.
    #[must_use]
    pub fn trigger(mut self, trigger: impl IntoElement) -> GlassFlyout {
        self.trigger = Slot::element(trigger);
        self
    }

    /// Trigger slot.
    #[must_use]
    pub fn trigger_slot(mut self, trigger: Slot) -> GlassFlyout {
        self.trigger = trigger;
        self
    }

    /// Body content element.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> GlassFlyout {
        self.content = Slot::element(content);
        self
    }

    /// Body content slot.
    #[must_use]
    pub fn content_slot(mut self, content: Slot) -> GlassFlyout {
        self.content = content;
        self
    }

    /// Per-frame body content builder receiving [`LayerContext`].
    #[must_use]
    pub fn content_builder(
        mut self,
        builder: impl Fn(&LayerContext) -> AnyElement + 'static,
    ) -> GlassFlyout {
        self.content = Slot::context_factory(builder);
        self
    }

    /// Optional header slot rendered above body content.
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> GlassFlyout {
        self.header = Slot::element(header);
        self
    }

    /// Optional footer slot rendered below body content.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> GlassFlyout {
        self.footer = Slot::element(footer);
        self
    }

    /// Replace the flyout configuration.
    #[must_use]
    pub fn config(mut self, config: GlassFlyoutConfig) -> GlassFlyout {
        self.config = config;
        self
    }

    /// Preferred anchor placement (shorthand for updating `config`).
    #[must_use]
    pub const fn placement(mut self, placement: OverlayPlacement) -> GlassFlyout {
        self.config.placement = placement;
        self
    }

    /// Viewport edge collision policy (shorthand for updating `config`).
    #[must_use]
    pub const fn collision(mut self, collision: FlyoutCollision) -> GlassFlyout {
        self.config.collision = collision;
        self
    }

    /// Surface elevation level (shorthand for updating `config`).
    #[must_use]
    pub const fn elevation(mut self, elevation: Elevation) -> GlassFlyout {
        self.config.elevation = elevation;
        self
    }

    /// Enable or disable glass composition (shorthand for updating `config`).
    #[must_use]
    pub const fn glass_enabled(mut self, enabled: bool) -> GlassFlyout {
        self.config.glass_enabled = enabled;
        self
    }

    /// Force reduced-transparency opaque rendering (shorthand for
    /// updating `config`).
    #[must_use]
    pub const fn reduced_transparency(mut self, reduced: bool) -> GlassFlyout {
        self.config.reduced_transparency = reduced;
        self
    }

    /// Attach a [`GlassFlyoutHandle`] for programmatic open/dismiss,
    /// lifecycle phase observation, and [`GlassSurfaceStatus`] reporting.
    #[must_use]
    pub fn handle(mut self, handle: &GlassFlyoutHandle) -> GlassFlyout {
        self.handle = Some(handle.clone());
        self
    }

    /// Controlled open state (ignored when a [`GlassFlyoutHandle`] is
    /// attached).
    #[must_use]
    pub fn open(mut self, open: bool) -> GlassFlyout {
        self.open = Some(open);
        self
    }

    /// Open-change notification receiving the new state and typed
    /// [`DismissReason`].
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> GlassFlyout {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Focus handle of the trigger element (used for Enter/Space
    /// activation and close-time focus restoration).
    #[must_use]
    pub fn trigger_focus(mut self, handle: FocusHandle) -> GlassFlyout {
        self.trigger_focus = Some(handle);
        self
    }

    /// Focusable elements inside the flyout for initial focus and
    /// Tab-trap cycling while open.
    #[must_use]
    pub fn focus_handles(mut self, handles: Vec<FocusHandle>) -> GlassFlyout {
        self.focus_handles = handles;
        self
    }

    /// Explicit theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> GlassFlyout {
        self.theme = Some(theme);
        self
    }

    /// Accessibility overrides for the open `Dialog` panel.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> GlassFlyout {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name for the open `Dialog` panel.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<SharedString>) -> GlassFlyout {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description for the open `Dialog` panel.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<SharedString>) -> GlassFlyout {
        self.accessibility.description = Some(description.into());
        self
    }
}

/// Convert flyout placement/collision settings into an [`OverlayConfig`]
/// for [`crate::overlay::compute_overlay`].
#[must_use]
pub(crate) fn overlay_config_for_flyout(
    placement: OverlayPlacement,
    collision: FlyoutCollision,
    gap_px: f32,
    padding_px: f32,
) -> OverlayConfig {
    let gap = if gap_px.is_finite() {
        gap_px.max(0.0)
    } else {
        DEFAULT_OVERLAY_GAP
    };
    let padding = if padding_px.is_finite() {
        padding_px.max(0.0)
    } else {
        DEFAULT_OVERLAY_PADDING
    };
    let base = OverlayConfig::new().gap_px(gap).padding(px(padding));
    match collision {
        FlyoutCollision::Flip => base.preferred(placement).auto_flip(true).auto_shift(true),
        FlyoutCollision::Clamp => base.fixed(placement).auto_flip(false).auto_shift(true),
        FlyoutCollision::None => base.custom(placement).auto_flip(false).auto_shift(false),
    }
}

/// Default enter animation for a flyout anchored on `placement`.
#[must_use]
pub(crate) fn default_flyout_enter(theme: &Theme, placement: OverlayPlacement) -> AnimationConfig {
    let keyframes: &'static [Keyframe] = match placement.side() {
        OverlaySide::Top => &FLYOUT_ENTER_TOP_KEYFRAMES,
        OverlaySide::Bottom => &FLYOUT_ENTER_BOTTOM_KEYFRAMES,
        OverlaySide::Left => &FLYOUT_ENTER_LEFT_KEYFRAMES,
        OverlaySide::Right => &FLYOUT_ENTER_RIGHT_KEYFRAMES,
    };
    AnimationConfig::new()
        .duration(theme.tokens.duration_fast_ms)
        .easing(Easing::EaseOut)
        .fill(AnimationFillMode::Both)
        .keyframes(keyframes)
}

/// Default exit animation for a flyout.
#[must_use]
pub(crate) fn default_flyout_exit(theme: &Theme) -> AnimationConfig {
    AnimationConfig::new()
        .duration(theme.tokens.duration_fast_ms)
        .easing(Easing::EaseOut)
        .fill(AnimationFillMode::Both)
        .keyframes(&FLYOUT_EXIT_KEYFRAMES)
}

fn effective_motion_preference(override_pref: Option<MotionPreference>) -> MotionPreference {
    if let Some(pref) = override_pref {
        return pref.effective();
    }
    let cfg = crate::config::current();
    if !cfg.motion.enabled {
        return MotionPreference::Disabled;
    }
    cfg.motion.preference.effective()
}

/// Effective exit duration passed to [`AnchoredLayer::exit_duration`]:
/// `Duration::ZERO` under reduced/disabled motion, otherwise matching
/// [`PresenceView::phase_end`].
#[must_use]
pub(crate) fn resolved_exit_duration(
    exit: &AnimationConfig,
    motion_preference: Option<MotionPreference>,
) -> Duration {
    if effective_motion_preference(motion_preference) != MotionPreference::Full {
        return Duration::ZERO;
    }
    PresenceView::phase_end(exit)
}

pub(crate) fn shadow_margin_for_elevation(elevation: Elevation, theme: &Theme) -> f32 {
    match elevation.profile(theme).shadow {
        ShadowLevel::None => 0.0,
        ShadowLevel::Xs | ShadowLevel::Sm => 20.0,
        ShadowLevel::Md => 28.0,
        ShadowLevel::Lg => 40.0,
        ShadowLevel::Xl => 64.0,
        ShadowLevel::TwoXl => 104.0,
    }
}

fn build_flyout_surface(
    surface_id: ElementId,
    theme: &Theme,
    config: &GlassFlyoutConfig,
    surface_handle: Option<&GlassSurfaceHandle>,
    child: AnyElement,
) -> GlassSurface {
    let mut surface = GlassSurface::new(surface_id)
        .theme(theme.clone())
        .enabled(config.glass_enabled)
        .reduced_transparency(config.reduced_transparency);
    if let Some(handle) = surface_handle {
        surface = surface.track(handle);
    }
    surface = match config.material {
        FlyoutMaterial::Elevation => surface.elevation(config.elevation),
        FlyoutMaterial::Preset(kind) => surface
            .material(GlassMaterial::preset(kind))
            .shadow(config.elevation.profile(theme).shadow),
        FlyoutMaterial::Custom(mat) => {
            let s = surface.material(mat);
            if mat.shadow.is_none() {
                s.shadow(config.elevation.profile(theme).shadow)
            } else {
                s
            }
        }
    };
    if let Some(radius) = config.radius {
        surface = surface.radius(radius);
    }
    surface.child(child)
}

impl IntoElement for GlassFlyout {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // single cohesive assembly of trigger, glass panel, and layer
    fn into_element(mut self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let trigger_el = self.trigger.resolve(&theme);
        let content = slot_cell(self.content);
        let header = slot_cell(self.header);
        let footer = slot_cell(self.footer);

        let mut dialog_info = self.accessibility.clone();
        dialog_info.merge_config(&self.config.accessibility);
        dialog_info.role = SemanticRole::Dialog;

        let surface_id = derived_element_id(&self.id, "surface");
        let presence_id = derived_element_id(&self.id, "presence");
        let surface_handle = self.handle.as_ref().map(|h| h.surface.clone());
        let phase_cell = self.handle.as_ref().map(|h| h.phase.clone());
        let panel_config = self.config.clone();

        let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let mut col = div()
                .flex()
                .flex_col()
                .gap(theme.tokens.spacing(2.0))
                .p(theme.tokens.spacing(3.0))
                .typography_token(
                    &theme.tokens,
                    TextSize::Sm,
                    Weight::Normal,
                    LineHeight::Normal,
                )
                .text_color(theme.colors.get(SemanticColor::SurfaceElevatedForeground));

            if let Some(header_el) = resolve_slot(&header, ctx) {
                col = col.child(header_el);
            }
            if let Some(body_el) = resolve_slot(&content, ctx) {
                col = col.child(body_el);
            }
            if let Some(footer_el) = resolve_slot(&footer, ctx) {
                col = col.child(footer_el);
            }
            if let Some(handle) = &ctx.focus_handle {
                let ring = theme.colors.get(SemanticColor::FocusRing);
                col = col
                    .track_focus(handle)
                    .tab_stop(true)
                    .focus_visible(move |style| style.border_color(ring));
            }

            let surface = build_flyout_surface(
                surface_id.clone(),
                theme,
                &panel_config,
                surface_handle.as_ref(),
                col.into_any_element(),
            );
            let dialog_el = wrap_accessible(
                surface.into_any_element(),
                dialog_info.clone(),
                ctx.focus_handle.clone(),
            );

            let enter = panel_config
                .enter_motion
                .unwrap_or_else(|| default_flyout_enter(theme, panel_config.placement));
            let exit = panel_config
                .exit_motion
                .unwrap_or_else(|| default_flyout_exit(theme));
            // If the layer's exit timer already reached zero (e.g. a
            // long frame stall), snap PresenceView straight to Hidden
            // so phase reporting stays synchronized with unmounting.
            let pref_override = if !ctx.open && ctx.opacity <= 0.001 {
                Some(MotionPreference::Disabled)
            } else {
                panel_config.motion_preference
            };

            let mut presence = PresenceView::new(presence_id.clone(), ctx.open, dialog_el)
                .enter(enter)
                .exit(exit);
            if let Some(pref) = pref_override {
                presence = presence.preference(pref);
            }
            if let Some(phase_cell) = &phase_cell {
                let phase_cell = phase_cell.clone();
                presence = presence.on_phase(move |phase| {
                    phase_cell.set(FlyoutPhase::from(phase));
                });
            }
            presence.into_any_element()
        });

        let exit_anim = self
            .config
            .exit_motion
            .unwrap_or_else(|| default_flyout_exit(&theme));
        let exit_duration = resolved_exit_duration(&exit_anim, self.config.motion_preference);
        let overlay_cfg = overlay_config_for_flyout(
            self.config.placement,
            self.config.collision,
            self.config.gap_px,
            self.config.padding_px,
        );
        let open_handle = self.handle.as_ref().map(|h| &h.open);
        let (controlled_open, open_change) =
            effective_controlled(open_handle, self.open, self.on_open_change.as_ref());

        let mut root_accessibility = AccessibilityInfo::for_role(SemanticRole::Group);
        root_accessibility.expanded = effective_open(open_handle, self.open);

        let layer = AnchoredLayer::new(
            trigger_el,
            builder,
            overlay_cfg,
            self.config.dismiss,
            OverlayKind::Anchored,
            LayerMode::Anchored,
        )
        .controlled(controlled_open, open_change)
        .direction(self.config.direction)
        .trigger_mode(self.config.trigger_mode)
        .trigger_focus(self.trigger_focus.clone())
        .focus_handles(self.focus_handles)
        .trap(self.config.trap)
        .modal(false)
        .id_hint(Some(self.id))
        .theme(self.theme)
        .stack_name("glass-flyout")
        .shadow_margin_px(shadow_margin_for_elevation(self.config.elevation, &theme))
        .exit_duration(exit_duration);

        wrap_accessible_with_actions(
            layer.into_any_element(),
            root_accessibility,
            self.trigger_focus,
            effective_semantic_handler(open_handle, self.on_open_change.as_ref(), self.open),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accessibility::accessibility_tree;
    use crate::components::display::glass_surface::GlassSurfaceState;
    use crate::motion::{PresenceRuntime, advance_presence_phase, sync_presence_visibility};
    use crate::overlay::{MIN_OVERLAY_SIZE, compute_overlay};
    use crate::tokens::Layer;
    use gpui::{
        Bounds, Context, Modifiers, MouseButton, Render, TestAppContext, VisualTestContext, point,
        size,
    };
    use std::time::Instant;

    #[test]
    fn collision_flip_flips_when_edge_clipped() {
        let viewport = Bounds::new(point(px(0.0), px(0.0)), size(px(800.0), px(600.0)));
        // Trigger sits near the top edge, so Top cannot fit a 160px flyout.
        let anchor = Bounds::new(point(px(340.0), px(4.0)), size(px(80.0), px(32.0)));
        let content = size(px(240.0), px(160.0));
        let cfg = overlay_config_for_flyout(OverlayPlacement::Top, FlyoutCollision::Flip, 8.0, 8.0);
        let frame = compute_overlay(anchor, content, viewport, &cfg);
        assert!(frame.visible);
        assert_eq!(frame.placement, OverlayPlacement::Bottom);
        assert!(!frame.bounds().intersects(&anchor));
    }

    #[test]
    fn collision_clamp_keeps_side_and_clamps_cross_axis() {
        let viewport = Bounds::new(point(px(0.0), px(0.0)), size(px(800.0), px(600.0)));
        // Trigger near the bottom-right corner: Top fits vertically,
        // horizontal cross-axis would overflow right without clamping.
        let anchor = Bounds::new(point(px(760.0), px(540.0)), size(px(32.0), px(32.0)));
        let content = size(px(220.0), px(140.0));
        let cfg =
            overlay_config_for_flyout(OverlayPlacement::Top, FlyoutCollision::Clamp, 8.0, 8.0);
        assert!(!cfg.auto_flip);
        assert!(cfg.auto_shift);
        let frame = compute_overlay(anchor, content, viewport, &cfg);
        assert!(frame.visible);
        assert_eq!(frame.placement, OverlayPlacement::Top);
        assert!(frame.origin.x + frame.size.width <= viewport.right() - px(8.0) + px(0.01));
        assert!(frame.origin.x >= viewport.origin.x + px(8.0) - px(0.01));
        assert!(!frame.bounds().intersects(&anchor));
    }

    #[test]
    fn collision_none_respects_no_flip_no_shift_and_never_covers_trigger() {
        let viewport = Bounds::new(point(px(0.0), px(0.0)), size(px(800.0), px(600.0)));
        let cfg = overlay_config_for_flyout(OverlayPlacement::Top, FlyoutCollision::None, 8.0, 8.0);
        assert!(!cfg.auto_flip);
        assert!(!cfg.auto_shift);

        // Space above anchor is 4 - 8 - 8 < MIN_OVERLAY_SIZE -> not visible.
        let clipped_anchor = Bounds::new(point(px(340.0), px(4.0)), size(px(80.0), px(32.0)));
        let clipped = compute_overlay(clipped_anchor, size(px(200.0), px(120.0)), viewport, &cfg);
        assert!(!clipped.visible);

        // Roomy anchor still never intersects the trigger.
        let roomy_anchor = Bounds::new(point(px(340.0), px(300.0)), size(px(80.0), px(32.0)));
        let roomy = compute_overlay(roomy_anchor, size(px(200.0), px(120.0)), viewport, &cfg);
        assert!(roomy.visible);
        assert_eq!(roomy.placement, OverlayPlacement::Top);
        assert!(!roomy.bounds().intersects(&roomy_anchor));
        assert!(f32::from(roomy.size.height) >= MIN_OVERLAY_SIZE);
    }

    #[test]
    fn placement_x_collision_matrix_covers_all_edges() {
        let viewport = Bounds::new(point(px(0.0), px(0.0)), size(px(800.0), px(600.0)));
        let content = size(px(180.0), px(120.0));
        let anchors = [
            // Bottom dock center
            Bounds::new(point(px(360.0), px(556.0)), size(px(80.0), px(36.0))),
            // Top bar center
            Bounds::new(point(px(360.0), px(8.0)), size(px(80.0), px(36.0))),
            // Bottom-right tray corner
            Bounds::new(point(px(744.0), px(556.0)), size(px(48.0), px(36.0))),
        ];
        let placements = [
            OverlayPlacement::Top,
            OverlayPlacement::Bottom,
            OverlayPlacement::Left,
            OverlayPlacement::Right,
        ];
        let collisions = [
            FlyoutCollision::Flip,
            FlyoutCollision::Clamp,
            FlyoutCollision::None,
        ];

        for anchor in anchors {
            for placement in placements {
                for collision in collisions {
                    let cfg = overlay_config_for_flyout(placement, collision, 8.0, 8.0);
                    let frame = compute_overlay(anchor, content, viewport, &cfg);
                    if frame.visible {
                        assert!(
                            !frame.bounds().intersects(&anchor),
                            "flyout must never overlap its trigger ({placement:?}, {collision:?})"
                        );
                    }
                    if collision == FlyoutCollision::Flip {
                        assert!(
                            frame.visible,
                            "Flip must find a visible side on an 800x600 viewport ({placement:?})"
                        );
                    }
                    if collision == FlyoutCollision::Clamp && frame.visible {
                        assert_eq!(
                            frame.placement.side(),
                            placement.side(),
                            "Clamp must never flip sides"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn presence_phase_lifecycle_closed_opening_open_closing_closed() {
        let theme = Theme::dark();
        let enter = default_flyout_enter(&theme, OverlayPlacement::Top);
        let exit = default_flyout_exit(&theme);
        let now = Instant::now();
        let mut rt = PresenceRuntime::default();

        // Initially hidden -> Closed.
        sync_presence_visibility(&mut rt, false, false, now);
        assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Closed);

        // Open -> Opening.
        sync_presence_visibility(&mut rt, true, false, now);
        assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Opening);

        // Mid-enter: still Opening and requests another frame.
        let (_, needs_frame) = advance_presence_phase(
            &mut rt,
            &enter,
            &exit,
            MotionPreference::Full,
            Duration::from_millis(theme.tokens.duration_fast_ms / 2),
        );
        assert!(needs_frame);
        assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Opening);

        // Finish enter -> Open, stops requesting frames.
        let (_, needs_frame) = advance_presence_phase(
            &mut rt,
            &enter,
            &exit,
            MotionPreference::Full,
            Duration::from_millis(theme.tokens.duration_fast_ms),
        );
        assert!(!needs_frame);
        assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Open);

        // Begin closing -> Closing.
        sync_presence_visibility(&mut rt, false, false, now);
        assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Closing);
        let (_, needs_frame) = advance_presence_phase(
            &mut rt,
            &enter,
            &exit,
            MotionPreference::Full,
            Duration::from_millis(theme.tokens.duration_fast_ms / 2),
        );
        assert!(needs_frame);
        assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Closing);

        // Reopen mid-exit -> returns to Opening.
        sync_presence_visibility(&mut rt, true, false, now);
        assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Opening);
        let (_, needs_frame) = advance_presence_phase(
            &mut rt,
            &enter,
            &exit,
            MotionPreference::Full,
            Duration::from_millis(theme.tokens.duration_fast_ms),
        );
        assert!(!needs_frame);
        assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Open);

        // Close to completion -> Closed, stops requesting frames.
        sync_presence_visibility(&mut rt, false, false, now);
        assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Closing);
        let (sample, needs_frame) = advance_presence_phase(
            &mut rt,
            &enter,
            &exit,
            MotionPreference::Full,
            Duration::from_millis(theme.tokens.duration_fast_ms),
        );
        assert!(!needs_frame);
        assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Closed);
        assert_eq!(sample.opacity, Some(0.0));
    }

    #[test]
    fn reduced_motion_timing_is_instant() {
        let mut theme = Theme::light();
        theme.tokens.duration_fast_ms = 95;
        let enter = default_flyout_enter(&theme, OverlayPlacement::Top);
        let exit = default_flyout_exit(&theme);
        assert_eq!(enter.duration_ms, 95);
        assert_eq!(exit.duration_ms, 95);

        assert_eq!(
            resolved_exit_duration(&exit, Some(MotionPreference::Full)),
            Duration::from_millis(95)
        );
        assert_eq!(
            resolved_exit_duration(&exit, Some(MotionPreference::Reduced)),
            Duration::ZERO
        );
        assert_eq!(
            resolved_exit_duration(&exit, Some(MotionPreference::Disabled)),
            Duration::ZERO
        );

        let now = Instant::now();
        for pref in [MotionPreference::Reduced, MotionPreference::Disabled] {
            let mut rt = PresenceRuntime::default();
            sync_presence_visibility(&mut rt, true, true, now);
            assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Open);
            let (_, needs_frame) =
                advance_presence_phase(&mut rt, &enter, &exit, pref, Duration::ZERO);
            assert!(!needs_frame);
            assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Open);

            sync_presence_visibility(&mut rt, false, true, now);
            assert_eq!(FlyoutPhase::from(rt.phase), FlyoutPhase::Closed);
        }
    }

    #[test]
    fn elevation_defaults_to_flyout_and_allows_override() {
        let theme = Theme::dark();
        let default_cfg = GlassFlyoutConfig::new();
        assert_eq!(default_cfg.elevation, Elevation::Flyout);
        assert_eq!(default_cfg.elevation.layer(), Layer::Dropdown);
        assert_eq!(
            default_cfg.elevation.profile(&theme).shadow,
            ShadowLevel::Lg
        );
        assert_eq!(
            shadow_margin_for_elevation(default_cfg.elevation, &theme),
            40.0
        );

        let panel_cfg = GlassFlyoutConfig::new().elevation(Elevation::Panel);
        assert_eq!(panel_cfg.elevation, Elevation::Panel);
        assert_eq!(panel_cfg.elevation.profile(&theme).shadow, ShadowLevel::Xl);
        assert_eq!(
            shadow_margin_for_elevation(panel_cfg.elevation, &theme),
            64.0
        );

        let modal_cfg = GlassFlyoutConfig::new().elevation(Elevation::Modal);
        assert_eq!(
            modal_cfg.elevation.profile(&theme).shadow,
            ShadowLevel::TwoXl
        );
        assert_eq!(
            shadow_margin_for_elevation(modal_cfg.elevation, &theme),
            104.0
        );
    }

    struct FlyoutTestView {
        handle: GlassFlyoutHandle,
        trigger_focus: FocusHandle,
        inner_focus: FocusHandle,
        config: GlassFlyoutConfig,
        label: SharedString,
    }

    impl Render for FlyoutTestView {
        fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
            let trigger_focus = self.trigger_focus.clone();
            let inner_focus = self.inner_focus.clone();
            div().size_full().p(px(200.0)).child(
                GlassFlyout::new("test-glass-flyout")
                    .handle(&self.handle)
                    .config(self.config.clone())
                    .accessible_label(self.label.clone())
                    .trigger_focus(trigger_focus.clone())
                    .focus_handles(vec![inner_focus.clone()])
                    .trigger(
                        div()
                            .id("flyout-trigger")
                            .track_focus(&trigger_focus)
                            .tab_stop(true)
                            .w(px(120.0))
                            .h(px(36.0))
                            .child("Toggle flyout"),
                    )
                    .content(
                        div()
                            .id("flyout-inner")
                            .track_focus(&inner_focus)
                            .tab_stop(true)
                            .w(px(200.0))
                            .h(px(80.0))
                            .child("Quick controls"),
                    ),
            )
        }
    }

    fn spawn_flyout_view(
        cx: &mut TestAppContext,
        config: GlassFlyoutConfig,
    ) -> (
        gpui::Entity<FlyoutTestView>,
        &mut VisualTestContext,
        GlassFlyoutHandle,
        FocusHandle,
        FocusHandle,
    ) {
        let handle = cx.update(GlassFlyoutHandle::new);
        let handle_for_view = handle.clone();
        let (view, vcx) = cx.add_window_view(|_window, cx| FlyoutTestView {
            handle: handle_for_view,
            trigger_focus: cx.focus_handle(),
            inner_focus: cx.focus_handle(),
            config,
            label: SharedString::from("Quick Settings"),
        });
        let (trigger_focus, inner_focus) =
            view.read_with(vcx, |v, _| (v.trigger_focus.clone(), v.inner_focus.clone()));
        vcx.run_until_parked();
        (view, vcx, handle, trigger_focus, inner_focus)
    }

    #[gpui::test]
    fn reduced_motion_jumps_instantly_in_window(cx: &mut TestAppContext) {
        let cfg = GlassFlyoutConfig::new()
            .motion_preference(MotionPreference::Reduced)
            .enter_motion(AnimationConfig::new().duration(250).opacity(1.0))
            .exit_motion(AnimationConfig::new().duration(250).opacity(0.0));
        let (_view, vcx, handle, _tf, _if) = spawn_flyout_view(cx, cfg);

        assert!(!handle.is_open());
        assert_eq!(handle.phase(), FlyoutPhase::Closed);

        vcx.update(|window, app| handle.open(window, app));
        vcx.run_until_parked();
        assert!(handle.is_open());
        assert_eq!(handle.phase(), FlyoutPhase::Open);

        vcx.update(|window, app| handle.dismiss(window, app));
        vcx.run_until_parked();
        assert!(!handle.is_open());
        assert_eq!(handle.phase(), FlyoutPhase::Closed);
    }

    #[gpui::test]
    fn full_motion_reports_opening_and_closing_phases_in_window(cx: &mut TestAppContext) {
        let cfg = GlassFlyoutConfig::new()
            .motion_preference(MotionPreference::Full)
            .enter_motion(AnimationConfig::new().duration(400).opacity(1.0))
            .exit_motion(AnimationConfig::new().duration(400).opacity(0.0));
        let (_view, vcx, handle, _tf, _if) = spawn_flyout_view(cx, cfg);

        assert_eq!(handle.phase(), FlyoutPhase::Closed);

        vcx.update(|window, app| handle.open(window, app));
        assert!(vcx.refresh().is_ok());
        assert!(handle.is_open());
        assert_eq!(handle.phase(), FlyoutPhase::Opening);

        vcx.update(|window, app| handle.dismiss(window, app));
        assert!(vcx.refresh().is_ok());
        assert!(!handle.is_open());
        assert_eq!(handle.phase(), FlyoutPhase::Closing);
    }

    #[gpui::test]
    fn dismiss_escape_and_outside_click_work_across_all_glass_states(cx: &mut TestAppContext) {
        let cases: [(GlassFlyoutConfig, GlassSurfaceState, &'static str); 4] = [
            (
                GlassFlyoutConfig::new().motion_preference(MotionPreference::Reduced),
                GlassSurfaceState::Fallback,
                "tint_only",
            ),
            (
                GlassFlyoutConfig::new()
                    .motion_preference(MotionPreference::Reduced)
                    .reduced_transparency(true),
                GlassSurfaceState::Off,
                "reduced_transparency",
            ),
            (
                GlassFlyoutConfig::new()
                    .motion_preference(MotionPreference::Reduced)
                    .glass_enabled(false),
                GlassSurfaceState::Off,
                "disabled",
            ),
            (
                GlassFlyoutConfig::new()
                    .motion_preference(MotionPreference::Reduced)
                    .custom_material(GlassMaterial::frosted().blur(f32::NAN)),
                GlassSurfaceState::Off,
                "invalid_material",
            ),
        ];

        for (cfg, expected_state, expected_reason) in cases {
            let (_view, vcx, handle, _tf, _if) = spawn_flyout_view(cx, cfg);
            assert_eq!(
                vcx.update(|_, app| handle.surface_status(app)),
                GlassSurfaceStatus {
                    state: GlassSurfaceState::Off,
                    reason: "not_rendered",
                }
            );

            // Open -> check reported glass status -> dismiss via Escape.
            vcx.update(|window, app| handle.open(window, app));
            vcx.run_until_parked();
            assert!(handle.is_open());
            assert_eq!(handle.phase(), FlyoutPhase::Open);
            assert_eq!(
                vcx.update(|_, app| handle.surface_status(app)),
                GlassSurfaceStatus {
                    state: expected_state,
                    reason: expected_reason,
                }
            );

            vcx.simulate_keystrokes("escape");
            vcx.run_until_parked();
            assert!(
                !handle.is_open(),
                "Escape must close flyout under {expected_reason}"
            );
            assert_eq!(handle.phase(), FlyoutPhase::Closed);

            // Reopen -> dismiss via outside click at top-left corner (far from trigger/panel).
            vcx.update(|window, app| handle.open(window, app));
            vcx.run_until_parked();
            assert!(handle.is_open());

            vcx.simulate_mouse_down(
                point(px(4.0), px(4.0)),
                MouseButton::Left,
                Modifiers::none(),
            );
            vcx.simulate_mouse_up(
                point(px(4.0), px(4.0)),
                MouseButton::Left,
                Modifiers::none(),
            );
            vcx.run_until_parked();
            assert!(
                !handle.is_open(),
                "Outside click must close flyout under {expected_reason}"
            );
            assert_eq!(handle.phase(), FlyoutPhase::Closed);

            // Reopen -> dismiss via handle.dismiss().
            vcx.update(|window, app| handle.open(window, app));
            vcx.run_until_parked();
            assert!(handle.is_open());

            vcx.update(|window, app| handle.dismiss(window, app));
            vcx.run_until_parked();
            assert!(
                !handle.is_open(),
                "handle.dismiss() must close flyout under {expected_reason}"
            );
            assert_eq!(handle.phase(), FlyoutPhase::Closed);
        }
    }

    #[gpui::test]
    fn open_registers_dialog_role_and_close_removes_it(cx: &mut TestAppContext) {
        let cfg = GlassFlyoutConfig::new().motion_preference(MotionPreference::Reduced);
        let (_view, vcx, handle, _tf, _if) = spawn_flyout_view(cx, cfg);
        let window_id = vcx.update(|window, _| window.window_handle().window_id());

        let has_dialog = || {
            accessibility_tree(window_id)
                .iter()
                .any(|node| node.info.role == SemanticRole::Dialog)
        };
        assert!(!has_dialog(), "closed flyout must not register Dialog");

        vcx.update(|window, app| handle.open(window, app));
        vcx.run_until_parked();
        let dialog_node = accessibility_tree(window_id)
            .into_iter()
            .find(|node| node.info.role == SemanticRole::Dialog);
        assert!(dialog_node.is_some(), "open flyout must register Dialog");
        if let Some(node) = dialog_node {
            assert_eq!(node.info.name.as_deref(), Some("Quick Settings"));
        }

        vcx.simulate_keystrokes("escape");
        vcx.run_until_parked();
        assert!(!handle.is_open());
        // Accessibility lifecycle sweep runs in `window.on_next_frame`
        // and keeps nodes for a one-frame grace window; pump two frame
        // ticks so the unmounted Dialog node is swept.
        vcx.update(|window, app| {
            let _ = window.simulate_next_frame(app);
        });
        assert!(vcx.refresh().is_ok());
        vcx.run_until_parked();
        vcx.update(|window, app| {
            let _ = window.simulate_next_frame(app);
        });
        assert!(
            !has_dialog(),
            "closing flyout must remove Dialog from accessibility tree"
        );
    }

    #[gpui::test]
    fn focus_enters_flyout_on_open_and_restores_trigger_on_escape(cx: &mut TestAppContext) {
        let cfg = GlassFlyoutConfig::new().motion_preference(MotionPreference::Reduced);
        let (_view, vcx, handle, trigger_focus, inner_focus) = spawn_flyout_view(cx, cfg);

        vcx.update(|window, app| trigger_focus.focus(window, app));
        vcx.run_until_parked();
        assert!(vcx.update(|window, _| trigger_focus.is_focused(window)));

        // Activate via keyboard Enter on the focused trigger.
        vcx.simulate_keystrokes("enter");
        vcx.run_until_parked();
        assert!(
            handle.is_open(),
            "Enter on focused trigger must open flyout"
        );
        assert!(
            vcx.update(|window, _| inner_focus.is_focused(window)),
            "focus must move into flyout on open"
        );

        // Dismiss via Escape -> focus must return to the trigger.
        vcx.simulate_keystrokes("escape");
        vcx.run_until_parked();
        assert!(!handle.is_open());
        assert!(
            vcx.update(|window, _| trigger_focus.is_focused(window)),
            "focus must return to trigger on Escape"
        );
    }
}
