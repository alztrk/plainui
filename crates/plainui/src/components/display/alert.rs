//! Alert and Banner: tinted notice surfaces with optional icon,
//! actions and a close button.
//!
//! `Alert` is a bordered, rounded notice box for inline placement;
//! `Banner` is the same content edge-to-edge (full width, `Md`
//! corners like `Alert`) for page/app-level bars. Both differ from the rich-text
//! `Callout` (presentation-only) by carrying action slots and an
//! optional close button with an `on_close` handler.

use crate::icons::{Icon, IconKind};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{
    AnyElement, App, ClickEvent, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window, div,
};
use std::rc::Rc;

/// Close/action click handler (same signature as `Button::on_click`).
pub type NoticeHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Notice variant: accent colour + default icon. Mirrors the
/// rich-text `CalloutVariant` set (info/success/warning/destructive,
/// plus neutral).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AlertVariant {
    /// Informational (default).
    #[default]
    Info,
    /// Success confirmation.
    Success,
    /// Warning.
    Warning,
    /// Destructive/error.
    Destructive,
    /// Neutral notice.
    Neutral,
}

impl AlertVariant {
    fn color(self, theme: &Theme) -> gpui::Hsla {
        match self {
            AlertVariant::Info => theme.colors.get(SemanticColor::Info),
            AlertVariant::Success => theme.colors.get(SemanticColor::Success),
            AlertVariant::Warning => theme.colors.get(SemanticColor::Warning),
            AlertVariant::Destructive => theme.colors.get(SemanticColor::Destructive),
            AlertVariant::Neutral => theme.colors.get(SemanticColor::MutedForeground),
        }
    }

    const fn default_icon(self) -> IconKind {
        match self {
            AlertVariant::Info => IconKind::Info,
            AlertVariant::Success => IconKind::Check,
            AlertVariant::Warning => IconKind::AlertTriangle,
            AlertVariant::Destructive => IconKind::X,
            AlertVariant::Neutral => IconKind::Bell,
        }
    }
}

/// Shared static configuration for [`Alert`] / [`Banner`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AlertConfig {
    /// Visual variant.
    pub variant: Option<AlertVariant>,
    /// Show the close button.
    pub closable: Option<bool>,
    /// Hide the leading icon entirely.
    pub hide_icon: Option<bool>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Motion applied to the whole component (config-level).
    pub motion: Option<crate::motion::AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: crate::motion::AnimationTrigger,
    /// Surface effect applied to the whole component.
    pub effect: Option<Box<crate::effects::EffectConfig>>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
}

impl AlertConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> AlertConfig {
        AlertConfig {
            variant: None,
            closable: None,
            hide_icon: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set variant.
    #[must_use]
    pub const fn variant(mut self, value: AlertVariant) -> AlertConfig {
        self.variant = Some(value);
        self
    }

    /// Set closable.
    #[must_use]
    pub const fn closable(mut self, value: bool) -> AlertConfig {
        self.closable = Some(value);
        self
    }

    /// Set hide_icon.
    #[must_use]
    pub const fn hide_icon(mut self, value: bool) -> AlertConfig {
        self.hide_icon = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> AlertConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> AlertConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> AlertConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> AlertConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> AlertConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> AlertConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Shared render parameters for Alert/Banner.
struct NoticeParts {
    variant: AlertVariant,
    title: Option<gpui::SharedString>,
    description: Option<gpui::SharedString>,
    children: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    icon: Option<AnyElement>,
    hide_icon: bool,
    closable: bool,
    on_close: Option<NoticeHandler>,
    close_focus_handle: Option<FocusHandle>,
    close_accessible_label: Option<gpui::SharedString>,
    identity: Option<ElementId>,
    banner: bool,
}

/// The close (×) control. Exactly as before, it is only an
/// activation when both `closable` (checked by the caller) and an
/// `on_close` handler are present; without a handler it renders
/// as the same inert glyph div. With a handler it becomes a real
/// button (the `Button` pattern): a stateful div whose id derives
/// from the notice identity, tabbable via an explicit handle or
/// GPUI's internal `.focusable()` handle, activated by mouse
/// click or Enter/Space while focused — both through the single
/// `on_click` wiring — with the theme focus ring while focused,
/// plus a `Button` accessibility node whose semantic `Invoke` /
/// `Dismiss` actions run the same `on_close` path with a
/// keyboard click event.
fn render_close_button(
    on_close: Option<&NoticeHandler>,
    focus_handle: Option<FocusHandle>,
    accessible_label: Option<gpui::SharedString>,
    identity: Option<ElementId>,
    theme: &Theme,
) -> AnyElement {
    let tokens = &theme.tokens;
    let glyph = div()
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .size(tokens.spacing(5.0))
        .rounded_token(tokens, Radius::Sm)
        .text_color(theme.colors.get(SemanticColor::MutedForeground))
        .child(Icon::new(IconKind::X).size_px(tokens.icon_size(crate::tokens::IconSize::Sm)));
    let Some(handler) = on_close.cloned() else {
        return glyph.into_any_element();
    };
    let base_id: ElementId = identity.unwrap_or_else(|| ElementId::from("plainui-alert-close"));
    let close_id: ElementId = (base_id, "close").into();
    let ring = theme.colors.focus_ring;
    let hover_bg = theme
        .colors
        .hover_over(theme.colors.get(SemanticColor::Muted));
    let mut close_el = glyph
        .id(close_id)
        .cursor(gpui::CursorStyle::PointingHand)
        .border_1()
        .border_color(gpui::transparent_black())
        .hover(move |style| style.bg(hover_bg))
        .focus(move |style| style.border_color(ring));
    if let Some(handle) = &focus_handle {
        close_el = close_el.track_focus(handle).tab_stop(true);
    } else {
        // GPUI persists an internal focus handle in the element
        // state for `.focusable()` stateful divs (keyed by id).
        close_el = close_el.focusable().tab_stop(true);
    }
    let semantic_handler = handler.clone();
    close_el = close_el.on_click(move |event: &ClickEvent, window, cx| {
        handler(event, window, cx);
    });
    let mut info = crate::accessibility::AccessibilityInfo::for_role(
        crate::accessibility::SemanticRole::Button,
    );
    info.name = Some(accessible_label.unwrap_or_else(|| gpui::SharedString::from("Close")));
    crate::accessibility::wrap_accessible_with_actions(
        close_el.into_any_element(),
        info,
        focus_handle,
        std::rc::Rc::new(move |action, bounds, window, cx| {
            use crate::semantic_actions::{ActionError, SemanticAction};
            match action {
                SemanticAction::Invoke | SemanticAction::Dismiss => {
                    semantic_handler(
                        &ClickEvent::Keyboard(gpui::KeyboardClickEvent {
                            button: gpui::KeyboardButton::Enter,
                            bounds,
                        }),
                        window,
                        cx,
                    );
                    Ok(())
                }
                _ => Err(ActionError::Unsupported),
            }
        }),
    )
}

fn render_notice(mut parts: NoticeParts, theme: &Theme) -> gpui::Div {
    // Captured before `parts` fields are moved out below.
    let close_handler = parts.on_close.clone();
    let close_focus_handle = parts.close_focus_handle.clone();
    let close_accessible_label = parts.close_accessible_label.clone();
    let close_identity = parts.identity.clone();
    let closable = parts.closable;
    let tokens = &theme.tokens;
    let accent = parts.variant.color(theme);
    let mut bg = accent;
    bg.a *= 0.10;

    let mut outer = div()
        .flex()
        .flex_row()
        .items_start()
        .gap(tokens.spacing(3.0))
        .py(tokens.spacing(3.0))
        .bg(bg);
    if parts.banner {
        outer = outer
            .w_full()
            .px(tokens.spacing(4.0))
            .rounded_token(tokens, Radius::Md);
    } else {
        outer = outer
            .px(tokens.spacing(4.0))
            .rounded_token(tokens, Radius::Md)
            .border_1()
            .border_color(accent);
    }

    if !parts.hide_icon {
        let icon_element = match parts.icon {
            Some(icon) => icon,
            None => Icon::new(parts.variant.default_icon())
                .size_px(tokens.icon_size(crate::tokens::IconSize::Md))
                .into_any_element(),
        };
        outer = outer.child(
            div()
                .flex_none()
                .pt(tokens.spacing(0.5))
                .text_color(accent)
                .child(icon_element),
        );
    }

    let mut body = div().flex().flex_col().gap(tokens.spacing(1.0)).flex_1();
    if let Some(title) = &parts.title {
        body = body.child(
            div()
                .typography_token(tokens, TextSize::Sm, Weight::SemiBold, LineHeight::Snug)
                .text_theme(theme, SemanticColor::Foreground)
                .child(title.clone()),
        );
    }
    if let Some(description) = &parts.description {
        body = body.child(
            div()
                .typography_token(tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal)
                .text_color(theme.colors.get(SemanticColor::MutedForeground))
                .child(description.clone()),
        );
    }
    for child in parts.children {
        body = body.child(child);
    }
    let mut actions = std::mem::take(&mut parts.actions);
    if !parts.banner && !actions.is_empty() {
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .gap(tokens.spacing(2.0))
            .pt(tokens.spacing(1.0));
        for action in actions.drain(..) {
            row = row.child(action);
        }
        body = body.child(row);
    }
    outer = outer.child(body);

    if parts.banner && !actions.is_empty() {
        let mut row = div()
            .flex()
            .flex_row()
            .items_center()
            .flex_none()
            .gap(tokens.spacing(2.0));
        for action in actions {
            row = row.child(action);
        }
        outer = outer.child(row);
    }

    if closable {
        outer = outer.child(render_close_button(
            close_handler.as_ref(),
            close_focus_handle,
            close_accessible_label,
            close_identity,
            theme,
        ));
    }
    outer
}

#[allow(clippy::too_many_arguments, clippy::large_types_passed_by_value)] // wrap pipeline inputs; styles/effect are consumed downstream (apply_all / wrap_config_motion_effect), caller moves owned config
fn wrap_notice(
    element: gpui::Div,
    styles: StyleProps,
    theme: &Theme,
    comp_theme: Option<Theme>,
    comp_id: Option<&ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    mut info: crate::accessibility::AccessibilityInfo,
    title: Option<&gpui::SharedString>,
) -> AnyElement {
    if info.name.is_none()
        && let Some(title) = title
    {
        info.name = Some(title.clone());
    }
    crate::accessibility::wrap_accessible(
        crate::motion::wrap_config_motion_effect(
            styles.apply_all(element, theme, false).into_any_element(),
            comp_id,
            motion,
            effect,
            comp_theme,
        ),
        info,
        None,
    )
}

// `Banner` wraps an `Alert` whose private `banner` layout flag is
// set (full-width, Md corners (matching Alert), actions beside the message);
// its builders forward to the inner `Alert`, so state, `config`
// application, rendering (`render_notice`), the close-button
// focus/semantic wiring, and the motion/effect/a11y wraps exist
// exactly once, in the `Alert` path. Only the public builder
// signatures returning `Banner` (and the `banner` config source
// in `Banner::new`) remain per-type, since the distinct type is
// part of the public API.

/// Bordered, rounded inline notice box.
pub struct Alert {
    theme: Option<Theme>,
    variant: AlertVariant,
    title: Option<gpui::SharedString>,
    description: Option<gpui::SharedString>,
    children: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    icon: Option<AnyElement>,
    hide_icon: bool,
    closable: bool,
    on_close: Option<NoticeHandler>,
    close_focus_handle: Option<FocusHandle>,
    close_accessible_label: Option<gpui::SharedString>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Alert {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Alert")
            .field("variant", &self.variant)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl Alert {
    /// New alert of `variant` (default icon follows the variant).
    #[must_use]
    pub fn new(variant: AlertVariant) -> Alert {
        let alert = Alert {
            theme: None,
            variant,
            title: None,
            description: None,
            children: Vec::new(),
            actions: Vec::new(),
            icon: None,
            hide_icon: false,
            closable: false,
            on_close: None,
            close_focus_handle: None,
            close_accessible_label: None,
            styles: StyleProps::default(),
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Alert,
            ),
        };
        let mut defaults = (*crate::config::current().alert).clone();
        defaults.variant = None;
        alert.config(defaults)
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Alert {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Alert {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Alert {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Alert {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Alert {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Alert {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Alert {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Alert {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`AlertConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply
    /// the global/scoped config first (built-in → global/scoped →
    /// explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: AlertConfig) -> Alert {
        if let Some(v) = config.variant {
            self.variant = v;
        }
        if let Some(v) = config.closable {
            self.closable = v;
        }
        if let Some(v) = config.hide_icon {
            self.hide_icon = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Alert {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Alert {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Alert {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Alert {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Alert {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect state.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Alert {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Alert {
        self.identity = Some(key.into());
        self
    }

    /// Visual variant.
    #[must_use]
    pub fn variant(mut self, variant: AlertVariant) -> Alert {
        self.variant = variant;
        self
    }

    /// Title line.
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> Alert {
        self.title = Some(title.into());
        self
    }

    /// Description text under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<gpui::SharedString>) -> Alert {
        self.description = Some(description.into());
        self
    }

    /// Append body content (rendered under title/description).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Alert {
        self.children.push(child.into_any_element());
        self
    }

    /// Append an action element (buttons etc.), rendered in a row
    /// under the body content.
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Alert {
        self.actions.push(action.into_any_element());
        self
    }

    /// Custom leading icon (overrides the variant default icon).
    #[must_use]
    pub fn icon(mut self, icon: impl IntoElement) -> Alert {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Leading icon by core kind (overrides the variant default).
    #[must_use]
    pub fn icon_kind(mut self, kind: IconKind) -> Alert {
        self.icon = Some(Icon::new(kind).into_any_element());
        self
    }

    /// Hide the leading icon entirely.
    #[must_use]
    pub fn hide_icon(mut self, hide: bool) -> Alert {
        self.hide_icon = hide;
        self
    }

    /// Show the close (×) button.
    #[must_use]
    pub fn closable(mut self, closable: bool) -> Alert {
        self.closable = closable;
        self
    }

    /// Explicit focus handle for the close (×) control. When set,
    /// the control tracks this handle (tab stop, programmatic and
    /// semantic `Focus`); when unset, GPUI derives an internal
    /// handle from the element id (`.focusable()`), which is still
    /// tabbable and Enter/Space-activatable. Only matters with an
    /// `.on_close(..)` handler (otherwise the glyph is inert).
    #[must_use]
    pub fn close_focus_handle(mut self, handle: FocusHandle) -> Alert {
        self.close_focus_handle = Some(handle);
        self
    }

    /// Accessible name for the close (×) control (default: `"Close"`).
    #[must_use]
    pub fn close_accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Alert {
        self.close_accessible_label = Some(label.into());
        self
    }

    /// Close-button click handler (implies `.closable(true)`).
    /// Dismissal itself is the caller's job: flip your own state in
    /// the handler and stop rendering the alert. Fired by mouse
    /// click, Enter/Space while the close control is focused, and
    /// the semantic `Invoke`/`Dismiss` actions — one shared path.
    #[must_use]
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Alert {
        self.on_close = Some(Rc::new(handler));
        self.closable = true;
        self
    }
}

impl IntoElement for Alert {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let info = self.accessibility.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let title = self.title.clone();
        let element = render_notice(
            NoticeParts {
                variant: self.variant,
                title: self.title,
                description: self.description,
                children: self.children,
                actions: self.actions,
                icon: self.icon,
                hide_icon: self.hide_icon,
                closable: self.closable,
                on_close: self.on_close,
                close_focus_handle: self.close_focus_handle,
                close_accessible_label: self.close_accessible_label,
                identity: comp_id.clone(),
                banner: false,
            },
            &theme,
        );
        wrap_notice(
            element,
            self.styles,
            &theme,
            comp_theme,
            comp_id.as_ref(),
            motion_cfg,
            effect_cfg,
            info,
            title.as_ref(),
        )
    }
}

/// Full-width, edge-to-edge message bar (Md corners like Alert, actions
/// beside the message). Shares variant/icon/close semantics with
/// [`Alert`].
pub struct Banner {
    theme: Option<Theme>,
    variant: AlertVariant,
    title: Option<gpui::SharedString>,
    description: Option<gpui::SharedString>,
    children: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    icon: Option<AnyElement>,
    hide_icon: bool,
    closable: bool,
    on_close: Option<NoticeHandler>,
    close_focus_handle: Option<FocusHandle>,
    close_accessible_label: Option<gpui::SharedString>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Banner {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Banner")
            .field("variant", &self.variant)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl Banner {
    /// New banner of `variant` (default icon follows the variant).
    #[must_use]
    pub fn new(variant: AlertVariant) -> Banner {
        let banner = Banner {
            theme: None,
            variant,
            title: None,
            description: None,
            children: Vec::new(),
            actions: Vec::new(),
            icon: None,
            hide_icon: false,
            closable: false,
            on_close: None,
            close_focus_handle: None,
            close_accessible_label: None,
            styles: StyleProps::default(),
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Alert,
            ),
        };
        let mut defaults = (*crate::config::current().banner).clone();
        defaults.variant = None;
        banner.config(defaults)
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Banner {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Banner {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Banner {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Banner {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Banner {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Banner {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Banner {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Banner {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`AlertConfig`]: only set fields are applied;
    /// later builders override the config. Constructors auto-apply
    /// the global/scoped config first (built-in → global/scoped →
    /// explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: AlertConfig) -> Banner {
        if let Some(v) = config.variant {
            self.variant = v;
        }
        if let Some(v) = config.closable {
            self.closable = v;
        }
        if let Some(v) = config.hide_icon {
            self.hide_icon = v;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Banner {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Banner {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Banner {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Banner {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Banner {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect state.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Banner {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Banner {
        self.identity = Some(key.into());
        self
    }

    /// Visual variant.
    #[must_use]
    pub fn variant(mut self, variant: AlertVariant) -> Banner {
        self.variant = variant;
        self
    }

    /// Title line.
    #[must_use]
    pub fn title(mut self, title: impl Into<gpui::SharedString>) -> Banner {
        self.title = Some(title.into());
        self
    }

    /// Description text under the title.
    #[must_use]
    pub fn description(mut self, description: impl Into<gpui::SharedString>) -> Banner {
        self.description = Some(description.into());
        self
    }

    /// Append body content (rendered under title/description).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> Banner {
        self.children.push(child.into_any_element());
        self
    }

    /// Append an action element, rendered in a row beside the
    /// message (before the close button).
    #[must_use]
    pub fn action(mut self, action: impl IntoElement) -> Banner {
        self.actions.push(action.into_any_element());
        self
    }

    /// Custom leading icon (overrides the variant default icon).
    #[must_use]
    pub fn icon(mut self, icon: impl IntoElement) -> Banner {
        self.icon = Some(icon.into_any_element());
        self
    }

    /// Leading icon by core kind (overrides the variant default).
    #[must_use]
    pub fn icon_kind(mut self, kind: IconKind) -> Banner {
        self.icon = Some(Icon::new(kind).into_any_element());
        self
    }

    /// Hide the leading icon entirely.
    #[must_use]
    pub fn hide_icon(mut self, hide: bool) -> Banner {
        self.hide_icon = hide;
        self
    }

    /// Show the close (×) button.
    #[must_use]
    pub fn closable(mut self, closable: bool) -> Banner {
        self.closable = closable;
        self
    }

    /// Explicit focus handle for the close (×) control. When set,
    /// the control tracks this handle (tab stop, programmatic and
    /// semantic `Focus`); when unset, GPUI derives an internal
    /// handle from the element id (`.focusable()`), which is still
    /// tabbable and Enter/Space-activatable. Only matters with an
    /// `.on_close(..)` handler (otherwise the glyph is inert).
    #[must_use]
    pub fn close_focus_handle(mut self, handle: FocusHandle) -> Banner {
        self.close_focus_handle = Some(handle);
        self
    }

    /// Accessible name for the close (×) control (default: `"Close"`).
    #[must_use]
    pub fn close_accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Banner {
        self.close_accessible_label = Some(label.into());
        self
    }

    /// Close-button click handler (implies `.closable(true)`).
    /// Dismissal itself is the caller's job. Fired by mouse click,
    /// Enter/Space while the close control is focused, and the
    /// semantic `Invoke`/`Dismiss` actions — one shared path.
    #[must_use]
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Banner {
        self.on_close = Some(Rc::new(handler));
        self.closable = true;
        self
    }
}

impl IntoElement for Banner {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let info = self.accessibility.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let title = self.title.clone();
        let element = render_notice(
            NoticeParts {
                variant: self.variant,
                title: self.title,
                description: self.description,
                children: self.children,
                actions: self.actions,
                icon: self.icon,
                hide_icon: self.hide_icon,
                closable: self.closable,
                on_close: self.on_close,
                close_focus_handle: self.close_focus_handle,
                close_accessible_label: self.close_accessible_label,
                identity: comp_id.clone(),
                banner: true,
            },
            &theme,
        );
        wrap_notice(
            element,
            self.styles,
            &theme,
            comp_theme,
            comp_id.as_ref(),
            motion_cfg,
            effect_cfg,
            info,
            title.as_ref(),
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for AlertConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for AlertConfig {
    fn merged(self, other: AlertConfig) -> AlertConfig {
        AlertConfig {
            variant: other.variant.or(self.variant),
            closable: other.closable.or(self.closable),
            hide_icon: other.hide_icon.or(self.hide_icon),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            motion: other.motion.or(self.motion),
            motion_trigger: if other.motion.is_some() {
                other.motion_trigger
            } else {
                self.motion_trigger
            },
            effect: other.effect.or(self.effect),
        }
    }
}
