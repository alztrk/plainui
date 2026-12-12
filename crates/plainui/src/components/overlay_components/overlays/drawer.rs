//! drawer (split from `overlays.rs`; see the parent module docs).

use crate::accessibility::{AccessibilityConfig, AccessibilityInfo, SemanticRole};
use crate::components::overlay_layer::{
    AnchoredLayer, DragSpec, EdgeSide, LayerContext, OpenChangeHandler, OverlayContentBuilder,
};
use crate::effects::EffectConfig;
use crate::motion::AnimationConfig;
use crate::overlay::{DismissConfig, DismissReason, OverlayConfig, OverlayKind};
use crate::semantic::SemanticColor;
use crate::slots::Slot;
use crate::theme::Theme;
use crate::tokens::Radius;
use gpui::{
    AbsoluteLength, App, ElementId, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    Styled, Window, div, px,
};
use std::rc::Rc;
use std::time::Duration;

use super::dialog::*;
use super::helpers::*;

/// Shared uncontrolled open state for [`Drawer::uncontrolled`].
pub type DrawerHandle = OverlayOpenHandle;

/// Reusable drawer configuration (const-friendly).
#[derive(Clone, Debug, PartialEq)]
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
    pub effect: Option<Box<EffectConfig>>,
    /// Drag-to-dismiss / resize behaviour (`None` = no gesture
    /// handling). The spec's edge is overridden by `side` when the
    /// layer is built, so presets stay side-agnostic.
    pub drag: Option<DragSpec>,
    /// Requested writing direction (`Auto` = no mirroring; edge
    /// sides are physical and unaffected either way).
    pub direction: crate::text_engine::ParagraphDirection,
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
            direction: crate::text_engine::ParagraphDirection::Auto,
        }
    }

    /// Requested writing direction.
    #[must_use]
    pub const fn direction(
        mut self,
        direction: crate::text_engine::ParagraphDirection,
    ) -> DrawerConfig {
        self.direction = direction;
        self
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
    pub fn effect(mut self, effect: EffectConfig) -> DrawerConfig {
        self.effect = Some(Box::new(effect));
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
            direction: other.direction,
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
    pub(super) handle: Option<DrawerHandle>,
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
            handle: None,
            open: None,
            on_open_change: None,
            identity: None,
            trigger_focus: None,
            focus_handles: Vec::new(),
            theme: None,
            accessibility: AccessibilityInfo::for_role(SemanticRole::Dialog),
        };
        drawer.config = drawer
            .config
            .merged((*crate::config::current().drawer).clone());
        if let Some(preset) = crate::config::current().drawer_preset_name()
            && let Some(config) = crate::config::current().drawer_named(preset)
        {
            drawer.config = drawer.config.merged(config);
        }
        drawer
    }

    /// Uncontrolled drawer backed by a shared handle: the
    /// handle value wins over any `.open(..)` prop, layer-driven
    /// changes are written back to it, and `on_open_change`
    /// (when set) still fires.
    #[must_use]
    pub fn uncontrolled(handle: DrawerHandle) -> Drawer {
        Drawer {
            handle: Some(handle),
            ..Drawer::new()
        }
    }

    /// Requested writing direction (forwarded to the layer;
    /// physical edge sides are unaffected).
    #[must_use]
    pub const fn direction(mut self, direction: crate::text_engine::ParagraphDirection) -> Drawer {
        self.config.direction = direction;
        self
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

    /// Reusable configuration. Constructors auto-apply the
    /// global/scoped component config, then the named preset (when
    /// one is configured), first; an explicit `.config(..)` here
    /// overrides both.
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

    #[allow(clippy::too_many_lines)] // drawer surface assembly in one pass
    fn into_element(self) -> gpui::AnyElement {
        let header = slot_cell(self.header);
        let body = slot_cell(self.body);
        let footer = slot_cell(self.footer);
        let close_button = self.close_button;
        let side = self.config.side;
        let width = self.config.width;
        let height = self.config.height;
        let motion_cfg = self.config.motion;
        let effect_cfg = self.config.effect.as_deref().copied();
        let builder: OverlayContentBuilder = Rc::new(move |ctx: &LayerContext| {
            let theme = &ctx.theme;
            let mut col = surface_with_shadow(theme, Radius::None, crate::tokens::ShadowLevel::Xl)
                .gap(theme.tokens.spacing(3.0))
                .p(theme.tokens.spacing(4.0));
            // Edge chrome: radius only on the free (trailing)
            // corners, border only on non-attached edges (the
            // attached edge sits on the viewport edge).
            {
                let md = AbsoluteLength::Pixels(theme.tokens.radius(Radius::Md));
                let zero = AbsoluteLength::Pixels(px(0.0));
                let style = col.style();
                match side {
                    EdgeSide::Bottom => {
                        style.corner_radii.top_left = Some(md);
                        style.corner_radii.top_right = Some(md);
                        style.border_widths.bottom = Some(zero);
                    }
                    EdgeSide::Top => {
                        style.corner_radii.bottom_left = Some(md);
                        style.corner_radii.bottom_right = Some(md);
                        style.border_widths.top = Some(zero);
                    }
                    EdgeSide::Left => {
                        style.corner_radii.top_right = Some(md);
                        style.corner_radii.bottom_right = Some(md);
                        style.border_widths.left = Some(zero);
                    }
                    EdgeSide::Right => {
                        style.corner_radii.top_left = Some(md);
                        style.corner_radii.bottom_left = Some(md);
                        style.border_widths.right = Some(zero);
                    }
                }
            }
            match side {
                EdgeSide::Left | EdgeSide::Right => {
                    // Fill the edge frame's height (viewport height),
                    // not just the content's intrinsic height.
                    col = col
                        .w(px(ctx
                            .resize_size
                            .unwrap_or_else(|| width.unwrap_or(320.0))))
                        .h_full();
                }
                EdgeSide::Top | EdgeSide::Bottom => {
                    col = col
                        .h(px(ctx
                            .resize_size
                            .unwrap_or_else(|| height.unwrap_or(240.0))))
                        .w_full();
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
            if let Some(handle) = &ctx.focus_handle {
                let ring = theme.colors.get(SemanticColor::FocusRing);
                col = col
                    .track_focus(handle)
                    .tab_stop(true)
                    .focus_visible(move |style| style.border_color(ring));
            }
            wrap_content(
                col.into_any_element(),
                theme,
                motion_cfg,
                effect_cfg,
                ctx.opacity,
            )
        });
        // Non-modal drawers/sheets get no scrim (only modal or
        // an explicit blur request paints one).
        let dialog_cfg = DialogConfig {
            modal: self.config.modal,
            backdrop_blur: self.config.backdrop_blur,
            backdrop_alpha: self.config.backdrop_alpha,
            ..DialogConfig::new()
        };
        let backdrop_theme = crate::theme::resolve_theme(self.theme.clone());
        let exit = motion_cfg
            .and_then(crate::motion::AnimationConfig::total_duration)
            .unwrap_or(Duration::from_millis(150));
        let mut dismiss_cfg = self.config.dismiss;
        crate::config::current()
            .overlay_defaults
            .apply(&mut OverlayConfig::new(), &mut dismiss_cfg);
        let (controlled_open, open_change) = effective_controlled(
            self.handle.as_ref(),
            self.open,
            self.on_open_change.as_ref(),
        );
        let mut accessibility = self.accessibility.clone();
        accessibility.expanded =
            effective_open(self.handle.as_ref(), self.open).or(accessibility.expanded);
        let layer = AnchoredLayer::new(
            div().into_any_element(),
            builder,
            OverlayConfig::new(),
            dismiss_cfg,
            OverlayKind::Drawer,
            crate::components::overlay_layer::LayerMode::Edge(side),
        )
        .backdrop(backdrop_spec(&backdrop_theme, &dialog_cfg))
        .controlled(controlled_open, open_change)
        .direction(self.config.direction)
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
            accessibility,
            self.trigger_focus.clone(),
            effective_semantic_handler(
                self.handle.as_ref(),
                self.on_open_change.as_ref(),
                self.open,
            ),
        )
    }
}

// Bottom/top sheets are the dedicated `sheet::Sheet` wrapper
// (bottom-default Drawer composition with drag handle + snap
// points) — see the sibling `sheet` module.
