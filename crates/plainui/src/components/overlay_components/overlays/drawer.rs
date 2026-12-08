//! drawer (split from `overlays.rs`; see the parent module docs).

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::overlay_layer::{
    AnchoredLayer, BackdropSpec, DragSpec, EdgeSide, LayerContext, OpenChangeHandler,
    OverlayContentBuilder, TriggerMode,
};
use crate::effects::EffectConfig;
use crate::motion::{AnimationConfig, AnimationTrigger};
use crate::overlay::{DismissConfig, DismissReason, OverlayConfig, OverlayKind, OverlayPlacement};
use crate::semantic::SemanticColor;
use crate::slots::Slot;
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, ShadowLevel, TextSize, Weight};
use gpui::{
    AnyElement, App, Div, ElementId, FocusHandle, IntoElement, ParentElement, Styled, Window, div,
    px,
};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use super::alert_dialog::*;
use super::dialog::*;
use super::helpers::*;
use super::hover_card::*;
use super::popover::*;
use super::*;

/// Reusable drawer configuration (const-friendly).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DrawerConfig {
    /// Docked edge.
    pub side: EdgeSide,
    /// Panel width for left/right drawers (logical px).
    pub width: Option<f32>,
    /// Panel height for top/bottom drawers (logical px).
    pub height: Option<f32>,
    /// Modal (blocks background + traps focus when modal).
    pub modal: bool,
    /// Dismissal behaviour.
    pub dismiss: DismissConfig,
    /// Backdrop blur radius.
    pub backdrop_blur: Option<f32>,
    /// Backdrop tint alpha (0..=1).
    pub backdrop_alpha: f32,
    /// Enter animation.
    pub motion: Option<AnimationConfig>,
    /// Panel effect stack.
    pub effect: Option<EffectConfig>,
    /// Drag-to-dismiss / resize behaviour (`None` = no gesture
    /// handling). The spec's edge is overridden by `side` when the
    /// layer is built, so presets stay side-agnostic.
    pub drag: Option<DragSpec>,
}

impl Default for DrawerConfig {
    fn default() -> DrawerConfig {
        DrawerConfig::new()
    }
}

impl DrawerConfig {
    /// Defaults: right edge, modal, 320px width.
    #[must_use]
    pub const fn new() -> DrawerConfig {
        DrawerConfig {
            side: EdgeSide::Right,
            width: Some(320.0),
            height: None,
            modal: true,
            dismiss: DismissConfig::new(),
            backdrop_blur: None,
            backdrop_alpha: 0.55,
            motion: None,
            effect: None,
            drag: None,
        }
    }

    /// Docked edge.
    #[must_use]
    pub const fn side(mut self, side: EdgeSide) -> DrawerConfig {
        self.side = side;
        self
    }

    /// Panel width (logical px; left/right drawers).
    #[must_use]
    pub const fn width(mut self, value: f32) -> DrawerConfig {
        self.width = Some(value);
        self
    }

    /// Panel height (logical px; top/bottom sheets).
    #[must_use]
    pub const fn height(mut self, value: f32) -> DrawerConfig {
        self.height = Some(value);
        self
    }

    /// Modal switch.
    #[must_use]
    pub const fn modal(mut self, value: bool) -> DrawerConfig {
        self.modal = value;
        self
    }

    /// Dismissal behaviour.
    #[must_use]
    pub const fn dismiss(mut self, dismiss: DismissConfig) -> DrawerConfig {
        self.dismiss = dismiss;
        self
    }

    /// Backdrop blur radius.
    #[must_use]
    pub const fn backdrop_blur(mut self, radius: f32) -> DrawerConfig {
        self.backdrop_blur = Some(radius);
        self
    }

    /// Backdrop tint alpha.
    #[must_use]
    pub const fn backdrop_alpha(mut self, alpha: f32) -> DrawerConfig {
        self.backdrop_alpha = alpha;
        self
    }

    /// Enter animation.
    #[must_use]
    pub const fn motion(mut self, motion: AnimationConfig) -> DrawerConfig {
        self.motion = Some(motion);
        self
    }

    /// Panel effect stack.
    #[must_use]
    pub const fn effect(mut self, effect: EffectConfig) -> DrawerConfig {
        self.effect = Some(effect);
        self
    }

    /// Full drag-to-dismiss / resize spec (edge taken from `side`).
    #[must_use]
    pub const fn drag(mut self, drag: DragSpec) -> DrawerConfig {
        self.drag = Some(drag);
        self
    }

    /// Enable drag-to-dismiss with default thresholds for `side`.
    #[must_use]
    pub const fn drag_dismiss(mut self, value: bool) -> DrawerConfig {
        self.drag = if value {
            Some(DragSpec::new(self.side))
        } else {
            None
        };
        self
    }

    /// Enable edge-drag resizing (creates a drag spec if needed).
    #[must_use]
    pub const fn resizable(mut self, value: bool) -> DrawerConfig {
        let spec = match self.drag {
            Some(spec) => spec,
            None => DragSpec::new(self.side),
        };
        self.drag = Some(DragSpec {
            resizable: value,
            ..spec
        });
        self
    }

    /// Drag dismiss distance threshold (logical px).
    #[must_use]
    pub const fn drag_threshold_px(mut self, value: f32) -> DrawerConfig {
        let spec = match self.drag {
            Some(spec) => spec,
            None => DragSpec::new(self.side),
        };
        self.drag = Some(DragSpec {
            threshold_px: value,
            ..spec
        });
        self
    }

    /// Merge `other` over `self`.
    #[must_use]
    pub fn merged(self, other: DrawerConfig) -> DrawerConfig {
        DrawerConfig {
            side: other.side,
            width: other.width.or(self.width),
            height: other.height.or(self.height),
            modal: other.modal,
            dismiss: other.dismiss,
            backdrop_blur: other.backdrop_blur.or(self.backdrop_blur),
            backdrop_alpha: other.backdrop_alpha,
            motion: other.motion.or(self.motion),
            effect: other.effect.or(self.effect),
            drag: other.drag.or(self.drag),
        }
    }
}

/// Edge-docked drawer/sheet panel on the shared layer machinery.
pub struct Drawer {
    pub(super) header: Slot,
    pub(super) body: Slot,
    pub(super) footer: Slot,
    pub(super) close_button: bool,
    pub(super) config: DrawerConfig,
    pub(super) open: Option<bool>,
    pub(super) on_open_change: Option<OpenChangeHandler>,
    pub(super) identity: Option<ElementId>,
    pub(super) trigger_focus: Option<FocusHandle>,
    pub(super) focus_handles: Vec<FocusHandle>,
    pub(super) theme: Option<Theme>,
    pub(super) accessibility: AccessibilityInfo,
}

impl Drawer {
    /// New drawer (right edge by default).
    #[must_use]
    pub fn new() -> Drawer {
        let mut drawer = Drawer {
            header: Slot::Empty,
            body: Slot::Empty,
            footer: Slot::Empty,
            close_button: true,
            config: DrawerConfig::new(),
            open: None,
            on_open_change: None,
            identity: None,
            trigger_focus: None,
            focus_handles: Vec::new(),
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Dialog),
        };
        drawer.config = drawer.config.merged(crate::config::current().drawer);
        if let Some(preset) = crate::config::current().drawer_preset_name() {
            if let Some(config) = crate::config::current().drawer_named(preset) {
                drawer.config = drawer.config.merged(config);
            }
        }
        drawer
    }

    /// Header slot content.
    #[must_use]
    pub fn header(mut self, header: impl IntoElement) -> Drawer {
        self.header = Slot::element(header);
        self
    }

    /// Body content.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Drawer {
        self.body = Slot::element(content);
        self
    }

    /// Body slot.
    #[must_use]
    pub fn content_slot(mut self, content: Slot) -> Drawer {
        self.body = content;
        self
    }

    /// Footer slot content.
    #[must_use]
    pub fn footer(mut self, footer: impl IntoElement) -> Drawer {
        self.footer = Slot::element(footer);
        self
    }

    /// Show the built-in close button in the header area.
    #[must_use]
    pub fn close_button(mut self, value: bool) -> Drawer {
        self.close_button = value;
        self
    }

    /// Enable drag-to-dismiss (swipe toward the docked edge).
    #[must_use]
    pub fn drag_dismiss(mut self, value: bool) -> Drawer {
        self.config = self.config.drag_dismiss(value);
        self
    }

    /// Enable edge-drag resizing of the panel thickness.
    #[must_use]
    pub fn resizable(mut self, value: bool) -> Drawer {
        self.config = self.config.resizable(value);
        self
    }

    /// Full drag/resize spec (edge taken from the drawer side).
    #[must_use]
    pub fn drag_spec(mut self, spec: DragSpec) -> Drawer {
        self.config = self.config.drag(spec);
        self
    }

    /// Reusable configuration.
    #[must_use]
    pub fn config(mut self, config: DrawerConfig) -> Drawer {
        self.config = self.config.merged(config);
        self
    }

    /// Named preset from the active config (`[drawers.<name>]`).
    #[must_use]
    pub fn preset(self, name: &str) -> Drawer {
        match crate::config::current().drawer_named(name) {
            Some(config) => self.config(config),
            None => self,
        }
    }

    /// Controlled open state.
    #[must_use]
    pub fn open(mut self, open: bool) -> Drawer {
        self.open = Some(open);
        self
    }

    /// Open-change notification.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, DismissReason, &mut Window, &mut App) + 'static,
    ) -> Drawer {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Explicit identity.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Drawer {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Drawer {
        self.identity = Some(key.into());
        self
    }

    /// Focus handles inside the panel (trap order when modal).
    #[must_use]
    pub fn focus_handles(mut self, handles: Vec<FocusHandle>) -> Drawer {
        self.focus_handles = handles;
        self
    }

    /// Theme scope.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Drawer {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics.
    #[must_use]
    pub fn accessibility(mut self, config: AccessibilityConfig) -> Drawer {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Drawer {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Drawer {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style.
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Drawer {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
}

impl Default for Drawer {
    fn default() -> Drawer {
        Drawer::new()
    }
}

impl IntoElement for Drawer {
    type Element = gpui::AnyElement;

    fn into_element(self) -> gpui::AnyElement {
        let header = slot_cell(self.header);
        let body = slot_cell(self.body);
        let footer = slot_cell(self.footer);
        let close_button = self.close_button;
        let side = self.config.side;
        let width = self.config.width;
        let height = self.config.height;
        let motion_cfg = self.config.motion;
        let effect_cfg = self.config.effect;
        let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let mut col = surface(theme, Radius::None)
                .gap(theme.tokens.spacing(3.0))
                .p(theme.tokens.spacing(4.0));
            match side {
                EdgeSide::Left | EdgeSide::Right => {
                    col = col.w(px(ctx
                        .resize_size
                        .unwrap_or_else(|| width.unwrap_or(320.0))));
                }
                EdgeSide::Top | EdgeSide::Bottom => {
                    col = col.h(px(ctx
                        .resize_size
                        .unwrap_or_else(|| height.unwrap_or(240.0))));
                }
            }
            let mut header_row = div()
                .flex()
                .flex_row()
                .items_start()
                .justify_between()
                .gap(theme.tokens.spacing(3.0));
            if let Some(header) = resolve_slot(&header, ctx) {
                header_row = header_row.child(header);
            }
            if close_button {
                let actions = ctx.actions.clone();
                header_row = header_row.child(
                    crate::components::button::Button::new("✕")
                        .variant(crate::components::button::ButtonVariant::Ghost)
                        .size(crate::components::button::ButtonSize::Sm)
                        .on_click(move |_event, window, cx| {
                            actions.close(window, cx, DismissReason::Programmatic);
                        })
                        .into_any_element(),
                );
            }
            col = col.child(header_row);
            if let Some(body) = resolve_slot(&body, ctx) {
                col = col.child(body);
            }
            if let Some(footer) = resolve_slot(&footer, ctx) {
                col = col.child(footer);
            }
            wrap_content(
                col.into_any_element(),
                theme,
                motion_cfg,
                effect_cfg,
                ctx.opacity,
            )
        });
        let dialog_cfg = DialogConfig {
            backdrop_blur: self.config.backdrop_blur,
            backdrop_alpha: self.config.backdrop_alpha,
            ..DialogConfig::new()
        };
        let exit = motion_cfg
            .and_then(|config| config.total_duration())
            .unwrap_or(Duration::from_millis(150));
        let mut dismiss_cfg = self.config.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut OverlayConfig::new(), &mut dismiss_cfg);
        let layer = AnchoredLayer::new(
            div().into_any_element(),
            builder,
            OverlayConfig::new(),
            dismiss_cfg,
            OverlayKind::Drawer,
            crate::components::overlay_layer::LayerMode::Edge(side),
        )
        .backdrop(backdrop_spec(&dialog_cfg))
        .controlled(self.open, self.on_open_change.clone())
        .trigger_focus(self.trigger_focus.clone())
        .focus_handles(self.focus_handles.clone())
        .trap(crate::focus::FocusTrapConfig::new().enabled(self.config.modal))
        .modal(self.config.modal)
        .id_hint(self.identity.clone())
        .theme(self.theme.clone())
        .stack_name("drawer")
        .drag(self.config.drag.map(|spec| DragSpec { edge: side, ..spec }))
        .exit_duration(exit);
        crate::accessibility::wrap_accessible_with_actions(
            layer.into_any_element(),
            self.accessibility.clone(),
            self.trigger_focus.clone(),
            overlay_semantic_handler(self.on_open_change.clone(), self.open),
        )
    }
}

/// Bottom/top sheet: same edge-panel component with a top/bottom
/// default side applied by callers via `.config(..side(..))`.
pub type Sheet = Drawer;

/// Sheet configuration alias (same fields as [`DrawerConfig`]).
pub type SheetConfig = DrawerConfig;
