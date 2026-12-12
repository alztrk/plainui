//! Toast notifications: standalone `Toast` elements and a
//! window-scoped notification manager + `ToastHost` for
//! programmatic pushes. Toasts never steal focus, pause on hover
//! (configurable), auto-dismiss via the layer deadline (no polling
//! loops), and clean up their manager entries on close.

use super::overlay_layer::{
    AnchoredLayer, LayerContext, LayerMode, OpenChangeHandler, OverlayContentBuilder,
    ToastPosition, TriggerMode,
};
use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::effects::EffectConfig;
use crate::motion::AnimationConfig;
use crate::overlay::{DismissConfig, DismissReason, OverlayConfig, OverlayKind};
use crate::semantic::SemanticColor;
use crate::styling::TokenStyleExt;
use crate::theme::Theme;
use crate::tokens::{LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{
    AnyElement, App, Bounds, Display, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Position, Style, Styled,
    Window, WindowId, div,
};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

/// Toast visual variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Default)]
pub enum ToastVariant {
    /// Neutral.
    #[default]
    Default,
    /// Success (check glyph).
    Success,
    /// Warning (bang glyph).
    Warning,
    /// Error (cross glyph).
    Error,
    /// Informational.
    Info,
    /// Loading-function indicator (ellipsis glyph).
    Loading,
}

impl ToastVariant {
    fn glyph(self) -> &'static str {
        match self {
            ToastVariant::Default => "•",
            ToastVariant::Success => "✓",
            ToastVariant::Warning => "!",
            ToastVariant::Error => "✕",
            ToastVariant::Info => "i",
            ToastVariant::Loading => "…",
        }
    }

    fn color(self, theme: &Theme) -> Hsla {
        match self {
            ToastVariant::Default => theme.colors.get(SemanticColor::Foreground),
            ToastVariant::Success => theme.colors.get(SemanticColor::Success),
            ToastVariant::Warning => theme.colors.get(SemanticColor::Warning),
            ToastVariant::Error => theme.colors.get(SemanticColor::Destructive),
            ToastVariant::Info | ToastVariant::Loading => theme.colors.get(SemanticColor::Primary),
        }
    }

    /// Foreground paired with the badge background above
    /// (matching `*Foreground` roles per variant).
    fn foreground(self, theme: &Theme) -> Hsla {
        match self {
            ToastVariant::Default => theme.colors.get(SemanticColor::Background),
            ToastVariant::Success => theme.colors.get(SemanticColor::SuccessForeground),
            ToastVariant::Warning => theme.colors.get(SemanticColor::WarningForeground),
            ToastVariant::Error => theme.colors.get(SemanticColor::DestructiveForeground),
            ToastVariant::Info | ToastVariant::Loading => {
                theme.colors.get(SemanticColor::PrimaryForeground)
            }
        }
    }
}

/// Toast action/close handler (runs, then the toast closes).
pub type ToastHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// Static toast payload (programmatic manager entries and the
/// `Toast` element share this shape).
#[derive(Clone)]
pub struct ToastData {
    /// Visual variant.
    pub variant: ToastVariant,
    /// Title text.
    pub title: String,
    /// Optional description line.
    pub description: Option<String>,
    /// Auto-dismiss duration (`None` = persistent until dismissed).
    pub duration: Option<Duration>,
    /// Explicitly persistent (never auto-dismisses, even when a
    /// host/config default duration exists).
    pub persistent: bool,
    /// Deduplication key (re-notify with the same key updates in place).
    pub dedup_key: Option<String>,
    /// Action button label.
    pub action_label: Option<String>,
    /// Action handler (runs, then the toast closes).
    pub on_action: Option<ToastHandler>,
    /// Close handler (any reason, once).
    pub on_close: Option<ToastHandler>,
}

impl ToastData {
    /// Neutral toast with a title.
    #[must_use]
    pub fn new(title: impl Into<String>) -> ToastData {
        ToastData {
            variant: ToastVariant::Default,
            title: title.into(),
            description: None,
            duration: Some(Duration::from_millis(4000)),
            persistent: false,
            dedup_key: None,
            action_label: None,
            on_action: None,
            on_close: None,
        }
    }

    /// Success toast.
    #[must_use]
    pub fn success(title: impl Into<String>) -> ToastData {
        ToastData {
            variant: ToastVariant::Success,
            ..ToastData::new(title)
        }
    }

    /// Warning toast.
    #[must_use]
    pub fn warning(title: impl Into<String>) -> ToastData {
        ToastData {
            variant: ToastVariant::Warning,
            ..ToastData::new(title)
        }
    }

    /// Error toast.
    #[must_use]
    pub fn error(title: impl Into<String>) -> ToastData {
        ToastData {
            variant: ToastVariant::Error,
            ..ToastData::new(title)
        }
    }

    /// Info toast.
    #[must_use]
    pub fn info(title: impl Into<String>) -> ToastData {
        ToastData {
            variant: ToastVariant::Info,
            ..ToastData::new(title)
        }
    }

    /// Loading toast (persistent by default; give it a duration
    /// or dismiss programmatically when the work finishes).
    #[must_use]
    pub fn loading(title: impl Into<String>) -> ToastData {
        ToastData {
            variant: ToastVariant::Loading,
            duration: None,
            persistent: true,
            ..ToastData::new(title)
        }
    }

    /// Description line.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> ToastData {
        self.description = Some(description.into());
        self
    }

    /// Auto-dismiss duration (`None` = persistent).
    #[must_use]
    pub fn duration(mut self, duration: Option<Duration>) -> ToastData {
        self.persistent = duration.is_none();
        self.duration = duration;
        self
    }

    /// Persistent (no auto-dismiss).
    #[must_use]
    pub fn persistent(mut self) -> ToastData {
        self.persistent = true;
        self.duration = None;
        self
    }

    /// Deduplication key.
    #[must_use]
    pub fn dedup_key(mut self, key: impl Into<String>) -> ToastData {
        self.dedup_key = Some(key.into());
        self
    }

    /// Action button (label + handler; handler runs, then closes).
    #[must_use]
    pub fn action(
        mut self,
        label: impl Into<String>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ToastData {
        self.action_label = Some(label.into());
        self.on_action = Some(Rc::new(handler));
        self
    }

    /// Close handler (any reason, once).
    #[must_use]
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> ToastData {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

/// Global notification defaults (`[notifications]` TOML).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NotificationDefaults {
    /// Stack corner.
    pub position: ToastPosition,
    /// Default auto-dismiss (0 = persistent).
    pub duration_ms: u64,
    /// Maximum simultaneously visible toasts.
    pub max_visible: usize,
    /// Pause timers while hovered.
    pub pause_on_hover: bool,
}

impl Default for NotificationDefaults {
    fn default() -> NotificationDefaults {
        NotificationDefaults {
            position: ToastPosition::BottomEnd,
            duration_ms: 4000,
            max_visible: 4,
            pause_on_hover: true,
        }
    }
}

/// Reusable toast configuration (const-friendly).
#[derive(Clone, Debug, PartialEq)]
pub struct ToastConfig {
    /// Stack position.
    pub position: ToastPosition,
    /// Auto-dismiss duration (`None` = persistent).
    pub duration: Option<Duration>,
    /// Pause the timer while hovered.
    pub pause_on_hover: bool,
    /// Enter animation.
    pub motion: Option<AnimationConfig>,
    /// Surface effect stack.
    pub effect: Option<Box<EffectConfig>>,
}

impl Default for ToastConfig {
    fn default() -> ToastConfig {
        ToastConfig::new()
    }
}

impl ToastConfig {
    /// Defaults: bottom-end, 4s, pause on hover.
    #[must_use]
    pub const fn new() -> ToastConfig {
        ToastConfig {
            position: ToastPosition::BottomEnd,
            duration: Some(Duration::from_millis(4000)),
            pause_on_hover: true,
            motion: None,
            effect: None,
        }
    }

    /// Stack position.
    #[must_use]
    pub const fn position(mut self, position: ToastPosition) -> ToastConfig {
        self.position = position;
        self
    }

    /// Auto-dismiss duration.
    #[must_use]
    pub const fn duration(mut self, duration: Option<Duration>) -> ToastConfig {
        self.duration = duration;
        self
    }

    /// Pause on hover.
    #[must_use]
    pub const fn pause_on_hover(mut self, value: bool) -> ToastConfig {
        self.pause_on_hover = value;
        self
    }

    /// Enter animation.
    #[must_use]
    pub const fn motion(mut self, motion: AnimationConfig) -> ToastConfig {
        self.motion = Some(motion);
        self
    }

    /// Surface effect stack.
    #[must_use]
    pub fn effect(mut self, effect: EffectConfig) -> ToastConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Merge `other` over `self`.
    #[must_use]
    pub fn merged(self, other: ToastConfig) -> ToastConfig {
        ToastConfig {
            position: other.position,
            duration: match other.duration {
                Some(value) => Some(value),
                None => self.duration,
            },
            pause_on_hover: other.pause_on_hover,
            motion: match other.motion {
                Some(value) => Some(value),
                None => self.motion,
            },
            effect: match other.effect {
                Some(value) => Some(value),
                None => self.effect,
            },
        }
    }
}

#[derive(Clone)]
struct ToastEntry {
    id: u64,
    data: ToastData,
}

thread_local! {
    static TOAST_MANAGER: RefCell<HashMap<WindowId, Vec<ToastEntry>>> =
        RefCell::new(HashMap::new());
    static TOAST_MANAGER_GEN: RefCell<HashMap<WindowId, u64>> = RefCell::new(HashMap::new());
    static TOAST_NEXT_ID: Cell<u64> = const { Cell::new(1) };
}

fn next_toast_id() -> u64 {
    TOAST_NEXT_ID.with(|cell| {
        let id = cell.get();
        cell.set(id.wrapping_add(1).max(1));
        id
    })
}

fn touch_manager(window_id: WindowId) {
    let generation = crate::lifecycle::current_generation();
    TOAST_MANAGER_GEN.with(|gens| {
        gens.borrow_mut().insert(window_id, generation);
    });
}

/// Lifecycle sweep: drop manager state for windows that stopped
/// rendering (closed windows / hosts unmounted).
pub(crate) fn sweep_toasts(generation: u64) {
    TOAST_MANAGER_GEN.with(|gens| {
        let mut gens = gens.borrow_mut();
        let stale: Vec<WindowId> = gens
            .iter()
            .filter(|(_, touched)| generation.saturating_sub(**touched) > 1)
            .map(|(window, _)| *window)
            .collect();
        for window in &stale {
            gens.remove(window);
        }
        drop(gens);
        if !stale.is_empty() {
            TOAST_MANAGER.with(|manager| {
                let mut manager = manager.borrow_mut();
                for window in &stale {
                    manager.remove(window);
                }
            });
        }
    });
}

fn remove_entry(window_id: WindowId, id: u64) {
    TOAST_MANAGER.with(|manager| {
        if let Some(entries) = manager.borrow_mut().get_mut(&window_id) {
            entries.retain(|entry| entry.id != id);
        }
    });
}

fn snapshot(window_id: WindowId, max_visible: usize) -> Vec<(u64, ToastData)> {
    touch_manager(window_id);
    TOAST_MANAGER.with(|manager| {
        manager.borrow().get(&window_id).map_or_default(|entries| {
            entries
                .iter()
                .take(max_visible.max(1))
                .map(|entry| (entry.id, entry.data.clone()))
                .collect()
        })
    })
}

/// Handle to a queued notification (update/dismiss in place).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToastHandle {
    window_id: Option<WindowId>,
    id: u64,
}

impl ToastHandle {
    /// Entry id (diagnostics).
    #[must_use]
    pub const fn id(&self) -> u64 {
        self.id
    }

    /// Dismiss now (removes the manager entry; the host drops it
    /// next frame).
    pub fn dismiss(&self, cx: &mut App) {
        if let Some(window_id) = self.window_id {
            remove_entry(window_id, self.id);
            refresh_active(cx);
        }
    }

    /// Update the queued payload in place (same entry, no new toast).
    pub fn update(&self, cx: &mut App, update: impl FnOnce(&mut ToastData)) {
        let Some(window_id) = self.window_id else {
            return;
        };
        TOAST_MANAGER.with(|manager| {
            if let Some(entries) = manager.borrow_mut().get_mut(&window_id)
                && let Some(entry) = entries.iter_mut().find(|e| e.id == self.id)
            {
                update(&mut entry.data);
            }
        });
        refresh_active(cx);
    }
}

fn refresh_active(cx: &mut App) {
    if let Some(handle) = cx.active_window() {
        let _ = handle.update(cx, |_view, window, _cx| window.refresh());
    }
}

/// Queue a notification on the active window (requires a
/// `ToastHost` in the tree to render). Returns a handle for
/// update/dismiss. With no active window this is a no-op handle.
///
/// Resolution order for duration: entry duration → host default →
/// `[notifications]` default (4s unless configured 0 = persistent).
#[must_use]
pub fn notify(cx: &mut App, data: ToastData) -> ToastHandle {
    let window_id = cx.active_window().map(|handle| handle.window_id());
    let Some(window_id) = window_id else {
        return ToastHandle {
            window_id: None,
            id: 0,
        };
    };
    touch_manager(window_id);
    let id = TOAST_MANAGER.with(|manager| {
        let mut manager = manager.borrow_mut();
        let entries = manager.entry(window_id).or_default();
        if let Some(key) = &data.dedup_key
            && let Some(existing) = entries
                .iter_mut()
                .find(|e| e.data.dedup_key.as_ref() == Some(key))
        {
            existing.data = data;
            return existing.id;
        }
        let id = next_toast_id();
        entries.push(ToastEntry { id, data });
        id
    });
    refresh_active(cx);
    ToastHandle {
        window_id: Some(window_id),
        id,
    }
}

#[allow(clippy::too_many_lines)] // toast row assembly + layer wiring in one pass
fn build_toast_layer(
    data: &ToastData,
    config: &ToastConfig,
    index: usize,
    theme: Option<Theme>,
    manager_entry: Option<(WindowId, u64)>,
) -> AnchoredLayer {
    let motion_cfg = config.motion;
    let effect_cfg = config.effect.as_deref().copied();
    let builder_data = data.clone();
    let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
        let theme = &ctx.theme;
        let data = &builder_data;
        let mut row = div()
            .flex()
            .flex_row()
            .items_start()
            .gap(theme.tokens.spacing(3.0))
            .min_w(theme.tokens.spacing(60.0))
            .max_w(theme.tokens.spacing(105.0))
            .p(theme.tokens.spacing(3.0))
            .rounded_token(&theme.tokens, Radius::Lg)
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .bg(theme.colors.get(SemanticColor::SurfaceElevated))
            .text_color(theme.colors.get(SemanticColor::SurfaceElevatedForeground))
            .shadow_theme(theme, ShadowLevel::TwoXl);
        row = row.child(
            div()
                .flex()
                .items_center()
                .justify_center()
                .w(theme.tokens.spacing(6.0))
                .h(theme.tokens.spacing(6.0))
                .rounded_token(&theme.tokens, Radius::Full)
                .bg(data.variant.color(theme))
                .text_color(data.variant.foreground(theme))
                .child(data.variant.glyph()),
        );
        let mut text_col = div()
            .flex()
            .flex_col()
            .gap(theme.tokens.spacing(1.0))
            .flex_1()
            .child(
                div()
                    .typography_token(
                        &theme.tokens,
                        TextSize::Base,
                        Weight::SemiBold,
                        LineHeight::Snug,
                    )
                    .child(data.title.clone()),
            );
        if let Some(description) = &data.description {
            text_col = text_col.child(
                div()
                    .typography_token(
                        &theme.tokens,
                        TextSize::Sm,
                        Weight::Normal,
                        LineHeight::Snug,
                    )
                    .text_theme(theme, SemanticColor::MutedForeground)
                    .child(description.clone()),
            );
        }
        row = row.child(text_col);
        if let (Some(label), Some(handler)) = (&data.action_label, &data.on_action) {
            let actions = ctx.actions.clone();
            let handler = handler.clone();
            row = row.child(
                crate::components::button::Button::new(gpui::SharedString::from(label.clone()))
                    .variant(crate::components::button::ButtonVariant::Secondary)
                    .size(crate::components::button::ButtonSize::Sm)
                    .on_click(move |_event, window, cx| {
                        handler(window, cx);
                        actions.close(window, cx, DismissReason::ActionSelected);
                    })
                    .into_any_element(),
            );
        }
        {
            let actions = ctx.actions.clone();
            row = row.child(
                crate::components::button::Button::new("✕")
                    .variant(crate::components::button::ButtonVariant::Ghost)
                    .size(crate::components::button::ButtonSize::Sm)
                    .on_click(move |_event, window, cx| {
                        actions.close(window, cx, DismissReason::Programmatic);
                    })
                    .into_any_element(),
            );
        }
        let mut element = row.into_any_element();
        if ctx.opacity < 0.999 {
            element = div().opacity(ctx.opacity).child(element).into_any_element();
        }
        crate::motion::wrap_config_motion_effect(
            element,
            None,
            motion_cfg.map(|config| (config, crate::motion::AnimationTrigger::Mount)),
            effect_cfg,
            Some(theme.clone()),
        )
    });
    let on_close_user = data.on_close.clone();
    let on_open_change: OpenChangeHandler = Rc::new(move |open, _reason, window, cx| {
        if !open {
            if let Some((window_id, id)) = manager_entry {
                remove_entry(window_id, id);
                crate::motion::request_frame_coalesced(window);
            }
            if let Some(handler) = &on_close_user {
                handler(window, cx);
            }
        }
    });
    let exit = motion_cfg
        .and_then(crate::motion::AnimationConfig::total_duration)
        .unwrap_or(Duration::from_millis(150));
    AnchoredLayer::new(
        div().into_any_element(),
        builder,
        OverlayConfig::new(),
        DismissConfig::new()
            .on_outside_click(false)
            .on_escape(false),
        OverlayKind::Notification,
        LayerMode::ToastCorner(config.position, index),
    )
    .controlled(None, Some(on_open_change))
    .trigger_mode(TriggerMode::Programmatic)
    .id_hint(Some(gpui::ElementId::NamedInteger(
        gpui::SharedString::from("toast"),
        manager_entry.map_or(0, |(_, id)| id),
    )))
    .initial_open(true)
    .auto_close(data.duration.or(config.duration))
    .pause_on_hover(config.pause_on_hover)
    .exit_duration(exit)
    .theme(theme)
    .stack_name("toast")
}

/// Standalone toast element (render it directly; auto-dismisses).
pub struct Toast {
    data: ToastData,
    config: ToastConfig,
    identity: Option<ElementId>,
    theme: Option<Theme>,
    accessibility: AccessibilityInfo,
}

impl Toast {
    /// New neutral toast.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Toast {
        Toast::from_data(ToastData::new(title))
    }

    /// Success toast.
    #[must_use]
    pub fn success(title: impl Into<String>) -> Toast {
        Toast::from_data(ToastData::success(title))
    }

    /// Warning toast.
    #[must_use]
    pub fn warning(title: impl Into<String>) -> Toast {
        Toast::from_data(ToastData::warning(title))
    }

    /// Error toast (assertive live-region role).
    #[must_use]
    pub fn error(title: impl Into<String>) -> Toast {
        Toast::from_data(ToastData::error(title))
    }

    /// Info toast.
    #[must_use]
    pub fn info(title: impl Into<String>) -> Toast {
        Toast::from_data(ToastData::info(title))
    }

    /// Loading toast (persistent by default).
    #[must_use]
    pub fn loading(title: impl Into<String>) -> Toast {
        Toast::from_data(ToastData::loading(title))
    }

    fn from_data(data: ToastData) -> Toast {
        let defaults = crate::config::current().notifications;
        let mut config = ToastConfig::new();
        config.position = defaults.position;
        config.pause_on_hover = defaults.pause_on_hover;
        if defaults.duration_ms == 0 {
            config.duration = None;
        } else {
            config.duration = Some(Duration::from_millis(defaults.duration_ms));
        }
        Toast {
            data,
            config,
            identity: None,
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Status),
        }
    }

    /// Description line.
    #[must_use]
    pub fn description(mut self, description: impl Into<String>) -> Toast {
        self.data = self.data.description(description);
        self
    }

    /// Auto-dismiss duration (`None` = persistent).
    #[must_use]
    pub fn duration(mut self, duration: Option<Duration>) -> Toast {
        self.data = self.data.duration(duration);
        self
    }

    /// Persistent (no auto-dismiss).
    #[must_use]
    pub fn persistent(mut self) -> Toast {
        self.data = self.data.persistent();
        self
    }

    /// Action button.
    #[must_use]
    pub fn action(
        mut self,
        label: impl Into<String>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Toast {
        self.data = self.data.action(label, handler);
        self
    }

    /// Close handler.
    #[must_use]
    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Toast {
        self.data = self.data.on_close(handler);
        self
    }

    /// Reusable configuration. Constructors auto-apply the
    /// global/scoped `[notifications]` defaults first (built-in →
    /// global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: ToastConfig) -> Toast {
        self.config = self.config.merged(config);
        self
    }

    /// Stack position.
    #[must_use]
    pub fn position(mut self, position: ToastPosition) -> Toast {
        self.config.position = position;
        self
    }

    /// Queue this toast through the window manager instead of
    /// rendering inline (needs a `ToastHost` in the tree); returns
    /// the manager handle.
    #[must_use]
    pub fn queue(self, cx: &mut App) -> ToastHandle {
        notify(cx, self.data)
    }

    /// Explicit identity.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Toast {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Toast {
        self.identity = Some(key.into());
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Toast {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> Toast {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Toast {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Toast {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Toast {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

impl IntoElement for Toast {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        let data = self.data.clone();
        let layer = build_toast_layer(&data, &self.config, 0, self.theme.clone(), None);
        let layer = layer.id_hint(self.identity.clone());
        crate::accessibility::wrap_accessible(
            layer.into_any_element(),
            self.accessibility.clone(),
            None,
        )
    }
}

/// Host element rendering the window's notification queue.
/// Place it as an overlay child of your root (it does not affect
/// layout of siblings when wrapped in a relative container).
pub struct ToastHost {
    position: ToastPosition,
    max_visible: usize,
    pause_on_hover: bool,
    duration: Option<Duration>,
    theme: Option<Theme>,
}

impl ToastHost {
    /// New host with `[notifications]` defaults applied.
    #[must_use]
    pub fn new() -> ToastHost {
        let defaults = crate::config::current().notifications;
        ToastHost {
            position: defaults.position,
            max_visible: defaults.max_visible.max(1),
            pause_on_hover: defaults.pause_on_hover,
            duration: if defaults.duration_ms == 0 {
                None
            } else {
                Some(Duration::from_millis(defaults.duration_ms))
            },
            theme: None,
        }
    }

    /// Stack position.
    #[must_use]
    pub fn position(mut self, position: ToastPosition) -> ToastHost {
        self.position = position;
        self
    }

    /// Maximum simultaneously visible toasts (rest stay queued).
    #[must_use]
    pub fn max_visible(mut self, value: usize) -> ToastHost {
        self.max_visible = value.max(1);
        self
    }

    /// Pause timers on hover.
    #[must_use]
    pub fn pause_on_hover(mut self, value: bool) -> ToastHost {
        self.pause_on_hover = value;
        self
    }

    /// Default auto-dismiss for entries without their own duration.
    #[must_use]
    pub fn duration(mut self, duration: Option<Duration>) -> ToastHost {
        self.duration = duration;
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ToastHost {
        self.theme = Some(theme);
        self
    }
}

impl Default for ToastHost {
    fn default() -> ToastHost {
        ToastHost::new()
    }
}

struct ToastHostElement {
    position: ToastPosition,
    max_visible: usize,
    pause_on_hover: bool,
    duration: Option<Duration>,
    theme: Option<Theme>,
    layers: Vec<AnyElement>,
}

impl Element for ToastHostElement {
    type RequestLayoutState = Vec<LayoutId>;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Vec<LayoutId>) {
        crate::lifecycle::touch_frame(window);
        let window_id = window.window_handle().window_id();
        let entries = snapshot(window_id, self.max_visible);
        let mut child_layouts = Vec::with_capacity(entries.len());
        self.layers.clear();
        for (index, (id, data)) in entries.into_iter().enumerate() {
            let config = ToastConfig {
                position: self.position,
                duration: if data.persistent {
                    None
                } else {
                    data.duration.or(self.duration)
                },
                pause_on_hover: self.pause_on_hover,
                motion: None,
                effect: None,
            };
            let toast_title = data.title.clone();
            let mut layer = build_toast_layer(
                &data,
                &config,
                index,
                self.theme.clone(),
                Some((window_id, id)),
            )
            .into_any_element();
            // Semantic dismiss: Invoke/Dismiss removes this
            // entry through the queue's single authoritative
            // handle path (same as ToastHandle::dismiss).
            let mut toast_info = crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Status,
            );
            toast_info.name = Some(toast_title.into());
            let dismiss_handle = ToastHandle {
                window_id: Some(window_id),
                id,
            };
            let toast_handler: crate::semantic_actions::SemanticActionHandler =
                std::rc::Rc::new(move |action, _bounds, _window, cx| {
                    use crate::semantic_actions::{ActionError, SemanticAction};
                    match action {
                        SemanticAction::Dismiss | SemanticAction::Invoke => {
                            dismiss_handle.dismiss(cx);
                            Ok(())
                        }
                        _ => Err(ActionError::Unsupported),
                    }
                });
            layer = crate::accessibility::wrap_accessible_with_actions(
                layer,
                toast_info,
                None,
                toast_handler,
            );
            child_layouts.push(layer.request_layout(window, cx));
            self.layers.push(layer);
        }
        let style = Style {
            position: Position::Absolute,
            display: Display::Flex,
            ..Style::default()
        };
        let layout_id = window.request_layout(style, child_layouts.iter().copied(), cx);
        (layout_id, child_layouts)
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Vec<LayoutId>,
        window: &mut Window,
        cx: &mut App,
    ) {
        for layer in &mut self.layers {
            layer.prepaint(window, cx);
        }
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Vec<LayoutId>,
        _prepaint: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        for layer in &mut self.layers {
            layer.paint(window, cx);
        }
    }
}

impl IntoElement for ToastHost {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        ToastHostElement {
            position: self.position,
            max_visible: self.max_visible,
            pause_on_hover: self.pause_on_hover,
            duration: self.duration,
            theme: self.theme,
            layers: Vec::new(),
        }
        .into_any_element()
    }
}
