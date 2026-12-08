//! Button family: [`Button`], [`IconButton`], [`ButtonGroup`],
//! [`SplitButton`], and [`ToggleButton`].
//!
//! All five share one rendering core ([`render_button_core`]): visual
//! variant, size, state colours, and behaviour are independent inputs to
//! that core, so no variant family duplicates another's implementation.
//! Colours come from the Phase 1 theme/tokens; hover/pressed colours are
//! derived by compositing the theme's state overlays over the base
//! colour (no per-variant hover colour tables).
//!
//! Keyboard activation follows GPUI's native model: pass a
//! [`FocusHandle`] (created in the owning view via `cx.focus_handle()`)
//! with [`Button::focus_handle`]; the button then tracks focus, joins
//! the tab order, shows the theme focus ring, and GPUI delivers keyboard
//! clicks (Space/Enter) through the same click handler as the mouse.
//! Focus-visible (keyboard-only ring) is GPUI-`main`-only; on the pinned
//! GPUI the ring follows GPUI focus styling — see `.dev/docs/GPUI_CAPABILITIES.md`.

use crate::components::spinner::Spinner;
use crate::components::tooltip::{IntoTooltipSpec, TooltipSpec};
use crate::connected::{ConnectedGeometry, GroupOrientation, GroupPosition};
use crate::effects::{EffectConfig, EffectView};
use crate::motion::{AnimatedView, AnimationConfig, AnimationTrigger};
use crate::style::{Style, StyleColor, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{ControlSize, IconSize, Radius, TextSize};
use gpui::{
    AnyElement, App, ClickEvent, CursorStyle, Div, ElementId, FocusHandle, Hsla,
    InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseUpEvent, ParentElement,
    Rgba, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
};
use std::rc::Rc;

/// Click/press handler shared by the button family.
/// Key-down handler for focused buttons.
/// Mouse-move handler.
pub type MouseMoveHandler = Rc<dyn Fn(&gpui::MouseMoveEvent, &mut Window, &mut App) + 'static>;
/// Key-up handler.
pub type KeyUpHandler = Rc<dyn Fn(&gpui::KeyUpEvent, &mut Window, &mut App) + 'static>;

/// Key-down handler.
pub type KeyDownHandler = Rc<dyn Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static>;

/// Click handler receiving the GPUI click event.
pub type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Mouse-down handler (left button).
pub type MouseDownHandler = Rc<dyn Fn(&MouseDownEvent, &mut Window, &mut App) + 'static>;

/// Mouse-up handler (left button).
pub type MouseUpHandler = Rc<dyn Fn(&MouseUpEvent, &mut Window, &mut App) + 'static>;

/// Hover handler receiving `true` on enter, `false` on leave.
pub type HoverHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;

/// Escape-hatch transform applied to the fully-styled button element.
pub type CustomizeHandler = Rc<dyn Fn(Stateful<Div>) -> Stateful<Div>>;

/// Visual style of a button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ButtonVariant {
    /// Primary solid fill.
    Solid,
    /// Secondary solid fill (theme secondary role).
    Secondary,
    /// Translucent primary tint over the surface.
    Soft,
    /// Transparent fill, visible border.
    Outline,
    /// No fill, no border (quiet action).
    Ghost,
    /// Text-only link appearance.
    Link,
    /// Destructive action fill.
    Destructive,
    /// Elevated surface fill with shadow.
    Elevated,
    /// Primary → accent horizontal gradient.
    Gradient,
}

impl ButtonVariant {
    /// Alias for the primary variant ([`ButtonVariant::Solid`]).
    pub const PRIMARY: ButtonVariant = ButtonVariant::Solid;
}

/// Structural variant: where the leading icon content sits
/// relative to the main label/content. A real composition
/// change (see [`ButtonStructure`]); TOML:
/// `[variants.button.<name>.structure] icon_position = "leading"`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum IconPosition {
    /// Icon before the label (default row arrangement).
    #[default]
    Leading,
    /// Icon after the label.
    Trailing,
    /// Icon above the label (column arrangement).
    Above,
    /// Icon below the label (column arrangement).
    Below,
}

impl IconPosition {
    /// Parse a TOML/config name (`leading`/`trailing`/`above`/`below`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<IconPosition> {
        Some(match name.trim().to_lowercase().as_str() {
            "leading" | "left" | "start" => IconPosition::Leading,
            "trailing" | "right" | "end" => IconPosition::Trailing,
            "above" | "top" => IconPosition::Above,
            "below" | "bottom" => IconPosition::Below,
            _ => return None,
        })
    }

    /// Short config name for diagnostics.
    #[must_use]
    pub const fn as_name(self) -> &'static str {
        match self {
            IconPosition::Leading => "leading",
            IconPosition::Trailing => "trailing",
            IconPosition::Above => "above",
            IconPosition::Below => "below",
        }
    }
}

/// Structural variant: horizontal alignment of the button
/// content row/column within the button surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ContentAlignment {
    /// Content hugs the start edge.
    Start,
    /// Content centered (default).
    #[default]
    Center,
    /// Content hugs the end edge.
    End,
}

impl ContentAlignment {
    /// Parse a TOML/config name (`start`/`center`/`end`).
    #[must_use]
    pub fn from_name(name: &str) -> Option<ContentAlignment> {
        Some(match name.trim().to_lowercase().as_str() {
            "start" => ContentAlignment::Start,
            "center" | "centre" => ContentAlignment::Center,
            "end" => ContentAlignment::End,
            _ => return None,
        })
    }
}

/// Structural variant configuration for the button family
/// (immutable config; runtime state is untouched when changed).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ButtonStructure {
    /// Leading-icon placement.
    pub icon_position: IconPosition,
    /// Content alignment.
    pub content_alignment: ContentAlignment,
}

impl ButtonStructure {
    /// Default structure (leading icon, centered content).
    #[must_use]
    pub const fn new() -> ButtonStructure {
        ButtonStructure {
            icon_position: IconPosition::Leading,
            content_alignment: ContentAlignment::Center,
        }
    }

    /// Leading-icon placement override.
    #[must_use]
    pub const fn icon_position(mut self, position: IconPosition) -> ButtonStructure {
        self.icon_position = position;
        self
    }

    /// Content alignment override.
    #[must_use]
    pub const fn content_alignment(mut self, alignment: ContentAlignment) -> ButtonStructure {
        self.content_alignment = alignment;
        self
    }
}

/// Behavioral variant configuration for the button family:
/// immutable flags feeding the shared `PressableBehavior`
/// gate. Named variants register in config
/// (`[variants.button.<name>.behavior]` in TOML).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ButtonBehavior {
    /// While loading, block activation like disabled
    /// (default) or allow clicks/semantic invokes through.
    pub loading_blocks_activation: bool,
}

impl Default for ButtonBehavior {
    fn default() -> ButtonBehavior {
        ButtonBehavior {
            loading_blocks_activation: true,
        }
    }
}

impl ButtonBehavior {
    /// Default behaviour (loading blocks activation).
    #[must_use]
    pub const fn new() -> ButtonBehavior {
        ButtonBehavior {
            loading_blocks_activation: true,
        }
    }

    /// Whether loading blocks activation.
    #[must_use]
    pub const fn loading_blocks(mut self, blocks: bool) -> ButtonBehavior {
        self.loading_blocks_activation = blocks;
        self
    }
}

/// Dimensional size of a button.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ButtonSize {
    /// Extra-small.
    Xs,
    /// Small.
    Sm,
    /// Default.
    Md,
    /// Large.
    Lg,
    /// Extra-large.
    Xl,
}

impl ButtonSize {
    /// All sizes, smallest first.
    pub const ALL: [ButtonSize; 5] = [
        ButtonSize::Xs,
        ButtonSize::Sm,
        ButtonSize::Md,
        ButtonSize::Lg,
        ButtonSize::Xl,
    ];

    const fn control_size(self) -> ControlSize {
        match self {
            ButtonSize::Xs => ControlSize::Xs,
            ButtonSize::Sm => ControlSize::Sm,
            ButtonSize::Md => ControlSize::Md,
            ButtonSize::Lg => ControlSize::Lg,
            ButtonSize::Xl => ControlSize::Xl,
        }
    }

    const fn font_size(self) -> TextSize {
        match self {
            ButtonSize::Xs => TextSize::Xs,
            ButtonSize::Sm => TextSize::Sm,
            ButtonSize::Md => TextSize::Base,
            ButtonSize::Lg => TextSize::Md,
            ButtonSize::Xl => TextSize::Lg,
        }
    }

    const fn radius(self) -> Radius {
        match self {
            ButtonSize::Xs => Radius::Xs,
            ButtonSize::Sm => Radius::Sm,
            ButtonSize::Md => Radius::Md,
            ButtonSize::Lg => Radius::Lg,
            ButtonSize::Xl => Radius::Xl,
        }
    }

    const fn padding_steps(self) -> f32 {
        match self {
            ButtonSize::Xs => 2.0,
            ButtonSize::Sm => 2.5,
            ButtonSize::Md => 3.0,
            ButtonSize::Lg => 4.0,
            ButtonSize::Xl => 5.0,
        }
    }
}

/// Per-instance colour overrides for a button (component-level styling).
/// `None` fields keep the variant/theme defaults; set fields win,
/// including over hover/pressed derivation for background.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ButtonStyleOverride {
    /// Base background.
    pub background: Option<Hsla>,
    /// Foreground (label/icon colour).
    pub foreground: Option<Hsla>,
    /// Border colour.
    pub border_color: Option<Hsla>,
    /// Hover background (defaults to overlay-composited base).
    pub hover_background: Option<Hsla>,
    /// Pressed background (defaults to overlay-composited base).
    pub active_background: Option<Hsla>,
}

struct Resolved {
    background: Hsla,
    foreground: Hsla,
    border: Hsla,
    hover: Hsla,
    active: Hsla,
    gradient_from: Option<Hsla>,
}

fn composite_over(foreground: Hsla, background: Hsla) -> Hsla {
    crate::colors::manipulate::mix(
        Rgba::from(background),
        Rgba::from(foreground),
        Rgba::from(foreground).a,
    )
    .into()
}

fn resolve(theme: &Theme, variant: ButtonVariant) -> Resolved {
    let c = &theme.colors;
    let (background, foreground, border, gradient_from) = match variant {
        ButtonVariant::Solid => (c.primary, c.primary_foreground, transparent(), None),
        ButtonVariant::Secondary => (c.secondary, c.secondary_foreground, transparent(), None),
        ButtonVariant::Soft => (
            Hsla {
                a: 0.16,
                ..c.primary
            },
            c.primary,
            transparent(),
            None,
        ),
        ButtonVariant::Outline => (transparent(), c.primary, c.border, None),
        ButtonVariant::Ghost => (transparent(), c.foreground, transparent(), None),
        ButtonVariant::Link => (transparent(), c.link, transparent(), None),
        ButtonVariant::Destructive => {
            (c.destructive, c.destructive_foreground, transparent(), None)
        }
        ButtonVariant::Elevated => (
            c.surface_elevated,
            c.surface_elevated_foreground,
            c.border,
            None,
        ),
        ButtonVariant::Gradient => (
            c.primary,
            c.primary_foreground,
            transparent(),
            Some(c.accent),
        ),
    };
    let effective_bg = if background.a >= 0.99 {
        background
    } else {
        composite_over(background, c.surface)
    };
    Resolved {
        background,
        foreground,
        border,
        hover: c.hover_over(effective_bg),
        active: c.pressed_over(effective_bg),
        gradient_from,
    }
}

const fn transparent() -> Hsla {
    Hsla {
        h: 0.0,
        s: 0.0,
        l: 0.0,
        a: 0.0,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Join {
    None,
    First,
    Middle,
    Last,
}

#[allow(clippy::struct_excessive_bools)] // independent button state flags
struct CoreParams {
    id: ElementId,
    theme: Theme,
    variant: ButtonVariant,
    size: ButtonSize,
    disabled: bool,
    loading: bool,
    loading_indicator: Option<AnyElement>,
    full_width: bool,
    join: Join,
    group_orientation: GroupOrientation,
    padding_steps_override: Option<f32>,
    selected: bool,
    leading: Option<AnyElement>,
    main: AnyElement,
    trailing: Option<AnyElement>,
    focus_handle: Option<FocusHandle>,
    cursor: Option<CursorStyle>,
    style_override: ButtonStyleOverride,
    customize: Option<CustomizeHandler>,
    on_click: Option<ClickHandler>,
    on_double_click: Option<ClickHandler>,
    on_mouse_down: Option<MouseDownHandler>,
    on_mouse_up: Option<MouseUpHandler>,
    on_hover: Option<HoverHandler>,
    on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    on_key_down: Option<KeyDownHandler>,
    on_key_up: Option<KeyUpHandler>,
    on_mouse_move: Option<MouseMoveHandler>,
    peer_id: Option<String>,
    structure: ButtonStructure,
    behavior: ButtonBehavior,
    plain_style: Style,
    radius_override: Option<crate::tokens::Radius>,
    hover_plain_style: Style,
    focus_plain_style: Style,
    active_plain_style: Style,
}

/// Icon slot size for a button size (shared by the core renderer
/// and grouped segments such as the SplitButton chevron).
fn button_icon_px(size: ButtonSize, tokens: &crate::tokens::Tokens) -> gpui::Pixels {
    tokens.icon_size(match size {
        ButtonSize::Xs => IconSize::Xs,
        ButtonSize::Sm => IconSize::Sm,
        ButtonSize::Md => IconSize::Md,
        ButtonSize::Lg | ButtonSize::Xl => IconSize::Lg,
    })
}

#[allow(clippy::too_many_arguments, clippy::too_many_lines)] // shared core for the whole button family
fn render_button_core(params: CoreParams) -> Stateful<Div> {
    let theme = &params.theme;
    let tokens = &theme.tokens;
    let colors = &theme.colors;
    let mut resolved = resolve(theme, params.variant);
    if params.selected {
        resolved.background = colors.primary;
        resolved.foreground = colors.primary_foreground;
        resolved.border = transparent();
        resolved.gradient_from = None;
        resolved.hover = colors.hover_over(colors.primary);
        resolved.active = colors.pressed_over(colors.primary);
    }
    if params.disabled {
        resolved.background = colors.disabled;
        resolved.foreground = colors.disabled_foreground;
        resolved.border = colors.border;
        resolved.gradient_from = None;
        resolved.hover = colors.disabled;
        resolved.active = colors.disabled;
    }
    let ov = params.style_override;
    if let Some(bg) = ov.background {
        resolved.background = bg;
    }
    if let Some(fg) = ov.foreground {
        resolved.foreground = fg;
    }
    if let Some(border) = ov.border_color {
        resolved.border = border;
    }
    if let Some(hover) = ov.hover_background {
        resolved.hover = hover;
    }
    if let Some(active) = ov.active_background {
        resolved.active = active;
    }

    let height = tokens.control_height(params.size.control_size());
    let radius = params
        .radius_override
        .map_or_else(|| tokens.radius(params.size.radius()), |r| tokens.radius(r));
    let icon_px = button_icon_px(params.size, tokens);

    // Structural variant: icon placement + alignment are
    // real composition changes (row vs column, child order).
    let columnar = matches!(
        params.structure.icon_position,
        IconPosition::Above | IconPosition::Below
    );
    let mut row = div()
        .flex()
        .items_center()
        .justify_center()
        .gap(tokens.spacing(if params.size == ButtonSize::Xs {
            1.0
        } else {
            2.0
        }));
    if columnar {
        row = row.flex_col();
    }
    let icon_slot = |content: AnyElement| {
        div()
            .size(icon_px)
            .flex()
            .items_center()
            .justify_center()
            .child(content)
            .into_any_element()
    };
    let leading_content: Option<AnyElement> = if params.loading {
        Some(match params.loading_indicator {
            Some(indicator) => indicator,
            None => Spinner::with_element_id((params.id.clone(), "loading").into())
                .theme(theme.clone())
                .size(icon_px)
                .color(resolved.foreground)
                .into_any_element(),
        })
    } else {
        params.leading
    };
    let leading_el = leading_content.map(icon_slot);
    let trailing_el = params.trailing.map(icon_slot);
    match params.structure.icon_position {
        IconPosition::Leading => {
            row = row
                .children(leading_el.into_iter())
                .child(params.main)
                .children(trailing_el.into_iter());
        }
        IconPosition::Trailing => {
            row = row
                .child(params.main)
                .children(leading_el.into_iter())
                .children(trailing_el.into_iter());
        }
        IconPosition::Above => {
            row = row
                .children(leading_el.into_iter())
                .child(params.main)
                .children(trailing_el.into_iter());
        }
        IconPosition::Below => {
            row = row
                .child(params.main)
                .children(leading_el.into_iter())
                .children(trailing_el.into_iter());
        }
    }

    let mut element = div()
        .id(params.id.clone())
        .flex()
        .items_center()
        .px(tokens.spacing(
            params
                .padding_steps_override
                .unwrap_or_else(|| params.size.padding_steps()),
        ))
        .text_size(tokens.font_size(params.size.font_size()))
        .font_weight(crate::tokens::Weight::Medium.to_gpui())
        .text_color(resolved.foreground)
        .border_1()
        .border_color(resolved.border)
        .cursor(match params.cursor {
            Some(cursor) if !params.disabled => cursor,
            _ if params.disabled => CursorStyle::OperationNotAllowed,
            _ => CursorStyle::PointingHand,
        })
        .child(row);
    element = if columnar {
        element.min_h(height)
    } else {
        element.h(height)
    };
    element = match params.structure.content_alignment {
        ContentAlignment::Start => element.justify_start(),
        ContentAlignment::Center => element.justify_center(),
        ContentAlignment::End => element.justify_end(),
    };

    // Background: gradient, solid, or elevation shadow.
    if let Some(to) = resolved.gradient_from {
        element = element.bg(gpui::linear_gradient(
            90.0,
            gpui::linear_color_stop(resolved.background, 0.0),
            gpui::linear_color_stop(to, 1.0),
        ));
    } else {
        element = element.bg(resolved.background);
    }
    if params.variant == ButtonVariant::Elevated && !params.disabled {
        element = element.shadow(tokens.shadow(crate::tokens::ShadowLevel::Md, colors.shadow));
    }

    // Connected-group geometry (shared outer shape): junction
    // corners square, one shared border via a -1px leading
    // overlap. Computed here, applied AFTER plain_style below so
    // user styles/effects cannot round the junction away.
    let connected = ConnectedGeometry::new(
        radius,
        match params.join {
            Join::None => GroupPosition::Single,
            Join::First => GroupPosition::First,
            Join::Middle => GroupPosition::Middle,
            Join::Last => GroupPosition::Last,
        },
        params.group_orientation,
    );

    if params.full_width {
        element = element.w_full();
    }

    let interactive = !params.disabled && !params.loading;
    if interactive {
        let hover_bg = resolved.hover;
        let active_bg = resolved.active;
        let hover_plain = params.hover_plain_style;
        let active_plain = params.active_plain_style;
        let theme_hover = theme.clone();
        let theme_active = theme.clone();
        element = element
            .hover(move |style| {
                let style = style.bg(hover_bg);
                if hover_plain.is_empty() {
                    style
                } else {
                    hover_plain.apply(style, &theme_hover)
                }
            })
            .active(move |style| {
                let style = style.bg(active_bg);
                if active_plain.is_empty() {
                    style
                } else {
                    active_plain.apply(style, &theme_active)
                }
            });
    }

    if let Some(handle) = &params.focus_handle {
        element = element.track_focus(handle).tab_stop(true);
        let ring = colors.focus_ring;
        if let Some(handler) = &params.on_key_down {
            let handler = handler.clone();
            element = element.on_key_down(move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        if let Some(handler) = &params.on_key_up {
            let handler = handler.clone();
            element = element.on_key_up(move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        let focus_plain = params.focus_plain_style;
        let theme_focus = theme.clone();
        element = element.focus(move |style| {
            let style = style.border_color(ring);
            if focus_plain.is_empty() {
                style
            } else {
                focus_plain.apply(style, &theme_focus)
            }
        });
    }

    element = params.plain_style.apply(element, theme);

    // Re-assert junction geometry last (plain_style may carry a
    // uniform radius): inner corners stay square, shared border
    // stays exactly one border width.
    connected.apply(element.style());

    if let Some(customize) = &params.customize {
        element = customize(element);
    }

    if interactive {
        if let Some(handler) = &params.on_mouse_down {
            let handler = handler.clone();
            element = element.on_mouse_down(MouseButton::Left, move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        if let Some(handler) = &params.on_mouse_up {
            let handler = handler.clone();
            element = element.on_mouse_up(MouseButton::Left, move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        if params.on_hover.is_some()
            || params.on_mouse_enter.is_some()
            || params.on_mouse_leave.is_some()
            || params.peer_id.is_some()
        {
            let hover_handler = params.on_hover.clone();
            let enter_handler = params.on_mouse_enter.clone();
            let leave_handler = params.on_mouse_leave.clone();
            let hover_peer = params.peer_id.clone();
            let hover_disabled = params.disabled;
            let hover_loading = params.loading;
            element = element.on_hover(move |hovered, window, cx| {
                if let Some(peer) = &hover_peer {
                    crate::responsive::update_peer_state(window, peer, |peer| {
                        peer.hovered = *hovered;
                        peer.disabled = hover_disabled;
                        peer.loading = hover_loading;
                    });
                }
                if *hovered {
                    if let Some(handler) = &enter_handler {
                        handler(window, cx);
                    }
                    if let Some(handler) = &hover_handler {
                        handler(hovered, window, cx);
                    }
                } else {
                    if let Some(handler) = &leave_handler {
                        handler(window, cx);
                    }
                    if let Some(handler) = &hover_handler {
                        handler(hovered, window, cx);
                    }
                }
            });
        }
        if let Some(handler) = &params.on_mouse_move {
            let handler = handler.clone();
            element = element.on_mouse_move(move |event, window, cx| {
                handler(event, window, cx);
            });
        }
        {
            // Shared pressable gate: disabled/loading block every
            // activation path through one decision.
            let mut pressable = crate::interaction::PressableBehavior::new();
            pressable.set_disabled(params.disabled);
            pressable.set_loading(params.loading && params.behavior.loading_blocks_activation);
            if let (Some(single), Some(double)) = (&params.on_click, &params.on_double_click) {
                let single = single.clone();
                let double = double.clone();
                element = element.on_click(move |event, window, cx| {
                    let mut behavior = pressable;
                    if behavior
                        .handle_action(crate::semantic_actions::SemanticAction::Invoke)
                        .is_ok()
                    {
                        match event {
                            ClickEvent::Mouse(mouse) if mouse.up.click_count >= 2 => {
                                double(event, window, cx)
                            }
                            _ => single(event, window, cx),
                        }
                    }
                });
            } else if let Some(single) = &params.on_click {
                let single = single.clone();
                element = element.on_click(move |event, window, cx| {
                    let mut behavior = pressable;
                    if behavior
                        .handle_action(crate::semantic_actions::SemanticAction::Invoke)
                        .is_ok()
                    {
                        single(event, window, cx);
                    }
                });
            }
        }
    }

    if let Some(handle) = &params.focus_handle {
        if params.on_focus.is_some() || params.on_blur.is_some() || params.peer_id.is_some() {
            let focus_peer = params.peer_id.clone();
            let on_focus = match (&params.on_focus, &focus_peer) {
                (Some(handler), Some(peer)) => {
                    let handler = handler.clone();
                    let peer = peer.clone();
                    Some(std::rc::Rc::new(move |window: &mut Window, cx: &mut App| {
                        crate::responsive::update_peer_state(window, &peer, |peer| {
                            peer.focused = true;
                            peer.focus_visible = true;
                        });
                        handler(window, cx);
                    })
                        as crate::components::focus_watcher::FocusHandler)
                }
                (Some(handler), None) => Some(handler.clone()),
                (None, Some(peer)) => {
                    let peer = peer.clone();
                    Some(std::rc::Rc::new(move |window: &mut Window, _cx: &mut App| {
                        crate::responsive::update_peer_state(window, &peer, |peer| {
                            peer.focused = true;
                            peer.focus_visible = true;
                        });
                    })
                        as crate::components::focus_watcher::FocusHandler)
                }
                (None, None) => None,
            };
            let blur_peer = params.peer_id.clone();
            let on_blur = match (&params.on_blur, &blur_peer) {
                (Some(handler), Some(peer)) => {
                    let handler = handler.clone();
                    let peer = peer.clone();
                    Some(std::rc::Rc::new(move |window: &mut Window, cx: &mut App| {
                        crate::responsive::update_peer_state(window, &peer, |peer| {
                            peer.focused = false;
                            peer.focus_visible = false;
                        });
                        handler(window, cx);
                    })
                        as crate::components::focus_watcher::FocusHandler)
                }
                (Some(handler), None) => Some(handler.clone()),
                (None, Some(peer)) => {
                    let peer = peer.clone();
                    Some(std::rc::Rc::new(move |window: &mut Window, _cx: &mut App| {
                        crate::responsive::update_peer_state(window, &peer, |peer| {
                            peer.focused = false;
                            peer.focus_visible = false;
                        });
                    })
                        as crate::components::focus_watcher::FocusHandler)
                }
                (None, None) => None,
            };
            let watcher = crate::components::focus_watcher::FocusWatcher::new(
                element.into_any_element(),
                handle.clone(),
                Some((params.id.clone(), "focus").into()),
                on_focus,
                on_blur,
            );
            let focus_root_id: ElementId = (params.id.clone(), "focus-root").into();
            element = <Div as gpui::InteractiveElement>::id(div(), focus_root_id).child(watcher);
        }
    }

    element
}

fn foreground_role(role: crate::semantic::SemanticColor) -> crate::semantic::SemanticColor {
    #[allow(clippy::enum_glob_use)]
    use crate::semantic::SemanticColor::*;
    match role {
        Primary => PrimaryForeground,
        Secondary => SecondaryForeground,
        Accent => AccentForeground,
        Destructive => DestructiveForeground,
        Success => SuccessForeground,
        Warning => WarningForeground,
        Info => InfoForeground,
        Muted => MutedForeground,
        Surface => SurfaceForeground,
        SurfaceElevated => SurfaceElevatedForeground,
        Selection => SelectionForeground,
        Input => InputForeground,
        Disabled => DisabledForeground,
        other => {
            let _ = other;
            Foreground
        }
    }
}

fn label_element(theme: &Theme, text: gpui::SharedString, variant: ButtonVariant) -> AnyElement {
    let mut label = div()
        .typography_token(
            &theme.tokens,
            TextSize::Base,
            crate::tokens::Weight::Medium,
            crate::tokens::LineHeight::Snug,
        )
        .child(text);
    if variant == ButtonVariant::Link {
        label = label.underline();
    }
    label.into_any_element()
}

/// Reusable event-handler bundle (runtime closures — deliberately
/// not part of any `const` config). One definition, applied to many
/// components:
///
/// ```text
/// let interaction = InteractionConfig::new()
///     .on_click(log_click)
///     .on_focus(|w, cx| { /* … */ });
/// let save = interaction.clone().apply(Button::new("Save"));
/// ```
#[derive(Clone)]
pub struct InteractionConfig {
    /// Click handler.
    pub on_click: Option<ClickHandler>,
    /// Focus handler.
    pub on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    /// Blur handler.
    pub on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    /// Mouse-enter handler.
    pub on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    /// Mouse-leave handler.
    pub on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    /// Mouse-move handler.
    pub on_mouse_move: Option<MouseMoveHandler>,
    /// Key-down handler.
    pub on_key_down: Option<KeyDownHandler>,
    /// Key-up handler.
    pub on_key_up: Option<KeyUpHandler>,
}

impl InteractionConfig {
    /// Empty interaction bundle.
    #[must_use]
    pub fn new() -> InteractionConfig {
        InteractionConfig {
            on_click: None,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_mouse_move: None,
            on_key_down: None,
            on_key_up: None,
        }
    }

    /// Set the click handler.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_click = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the focus handler.
    #[must_use]
    pub fn on_focus(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the blur handler.
    #[must_use]
    pub fn on_blur(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the mouse-enter handler.
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the mouse-leave handler.
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the mouse-move handler.
    #[must_use]
    pub fn on_mouse_move(
        mut self,
        handler: impl Fn(&gpui::MouseMoveEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_mouse_move = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the key-down handler.
    #[must_use]
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_key_down = Some(std::rc::Rc::new(handler));
        self
    }

    /// Set the key-up handler.
    #[must_use]
    pub fn on_key_up(
        mut self,
        handler: impl Fn(&gpui::KeyUpEvent, &mut Window, &mut App) + 'static,
    ) -> InteractionConfig {
        self.on_key_up = Some(std::rc::Rc::new(handler));
        self
    }

    /// Apply to a [`Button`] (set handlers win over previous builders).
    #[must_use]
    pub fn apply(self, mut button: Button) -> Button {
        if let Some(handler) = self.on_click {
            button.on_click = Some(handler);
        }
        if let Some(handler) = self.on_focus {
            button.on_focus = Some(handler);
        }
        if let Some(handler) = self.on_blur {
            button.on_blur = Some(handler);
        }
        if let Some(handler) = self.on_mouse_enter {
            button.on_mouse_enter = Some(handler);
        }
        if let Some(handler) = self.on_mouse_leave {
            button.on_mouse_leave = Some(handler);
        }
        if let Some(handler) = self.on_mouse_move {
            button.on_mouse_move = Some(handler);
        }
        if let Some(handler) = self.on_key_down {
            button.on_key_down = Some(handler);
        }
        if let Some(handler) = self.on_key_up {
            button.on_key_up = Some(handler);
        }
        button
    }

    /// Apply to an [`IconButton`].
    #[must_use]
    pub fn apply_icon_button(self, mut button: IconButton) -> IconButton {
        if let Some(handler) = self.on_click {
            button.on_click = Some(handler);
        }
        if let Some(handler) = self.on_focus {
            button.on_focus = Some(handler);
        }
        if let Some(handler) = self.on_blur {
            button.on_blur = Some(handler);
        }
        if let Some(handler) = self.on_mouse_enter {
            button.on_mouse_enter = Some(handler);
        }
        if let Some(handler) = self.on_mouse_leave {
            button.on_mouse_leave = Some(handler);
        }
        if let Some(handler) = self.on_mouse_move {
            button.on_mouse_move = Some(handler);
        }
        if let Some(handler) = self.on_key_down {
            button.on_key_down = Some(handler);
        }
        if let Some(handler) = self.on_key_up {
            button.on_key_up = Some(handler);
        }
        button
    }

    /// Apply to a [`ToggleButton`].
    #[must_use]
    pub fn apply_toggle_button(self, mut button: ToggleButton) -> ToggleButton {
        if let Some(handler) = self.on_click {
            button.on_click = Some(handler);
        }
        if let Some(handler) = self.on_focus {
            button.on_focus = Some(handler);
        }
        if let Some(handler) = self.on_blur {
            button.on_blur = Some(handler);
        }
        if let Some(handler) = self.on_mouse_enter {
            button.on_mouse_enter = Some(handler);
        }
        if let Some(handler) = self.on_mouse_leave {
            button.on_mouse_leave = Some(handler);
        }
        if let Some(handler) = self.on_mouse_move {
            button.on_mouse_move = Some(handler);
        }
        if let Some(handler) = self.on_key_down {
            button.on_key_down = Some(handler);
        }
        if let Some(handler) = self.on_key_up {
            button.on_key_up = Some(handler);
        }
        button
    }
}

/// Reusable, const-friendly button configuration (static data only;
/// callbacks/state stay on the builder). Apply with [`Button::config`]:
///
/// ```text
/// const SAVE_BUTTON: ButtonConfig = ButtonConfig::new()
///     .variant(ButtonVariant::PRIMARY)
///     .size(ButtonSize::Lg)
///     .style(PRIMARY_STYLE)
///     .tooltip(SAVE_TOOLTIP);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ButtonConfig {
    /// Visual variant.
    pub variant: Option<ButtonVariant>,
    /// Dimensional size.
    pub size: Option<ButtonSize>,
    /// Base + conditional styles.
    pub styles: StyleProps,
    /// Custom variant style payload.
    pub custom_variant: Option<Style>,
    /// Radius token override.
    pub radius: Option<crate::tokens::Radius>,
    /// Static tooltip definition.
    pub tooltip: Option<crate::components::tooltip::TooltipConfig>,
    /// Initial disabled state.
    pub disabled: Option<bool>,
    /// Initial loading state.
    pub loading: Option<bool>,
    /// Full-width flag.
    pub full_width: Option<bool>,
    /// Cursor override.
    pub cursor: Option<CursorStyle>,
    /// Mount/trigger animation applied to the whole button
    /// (suppressed while disabled; see `MOTION.md`).
    pub motion: Option<AnimationConfig>,
    /// Trigger for `motion`.
    pub motion_trigger: AnimationTrigger,
    /// Surface effect stack (gradient/shadows/border/radius/
    /// opacity/translate; see `EFFECTS.md`).
    pub effect: Option<EffectConfig>,
    /// Accessibility defaults.
    pub accessibility: crate::accessibility::AccessibilityConfig,
}

impl crate::accessibility::ComponentAccessibilityConfig for ButtonConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl ButtonConfig {
    /// Empty configuration (no fields set).
    pub const fn new() -> ButtonConfig {
        ButtonConfig {
            variant: None,
            size: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            radius: None,
            tooltip: None,
            disabled: None,
            loading: None,
            full_width: None,
            cursor: None,
            motion: None,
            motion_trigger: AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Visual variant.
    #[must_use]
    pub const fn variant(mut self, variant: ButtonVariant) -> ButtonConfig {
        self.variant = Some(variant);
        self
    }

    /// Dimensional size.
    #[must_use]
    pub const fn size(mut self, size: ButtonSize) -> ButtonConfig {
        self.size = Some(size);
        self
    }

    /// Base style (merged into the base slot).
    #[must_use]
    pub const fn style(mut self, style: Style) -> ButtonConfig {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Full conditional style set.
    #[must_use]
    pub const fn styles(mut self, styles: StyleProps) -> ButtonConfig {
        self.styles = styles;
        self
    }

    /// Custom variant style payload.
    #[must_use]
    pub const fn custom_variant(mut self, style: Style) -> ButtonConfig {
        self.custom_variant = Some(style);
        self
    }

    /// Radius token override.
    #[must_use]
    pub const fn radius(mut self, radius: crate::tokens::Radius) -> ButtonConfig {
        self.radius = Some(radius);
        self
    }

    /// Static tooltip definition.
    #[must_use]
    pub const fn tooltip(
        mut self,
        tooltip: crate::components::tooltip::TooltipConfig,
    ) -> ButtonConfig {
        self.tooltip = Some(tooltip);
        self
    }

    /// Initial disabled state.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> ButtonConfig {
        self.disabled = Some(disabled);
        self
    }

    /// Initial loading state.
    #[must_use]
    pub const fn loading(mut self, loading: bool) -> ButtonConfig {
        self.loading = Some(loading);
        self
    }

    /// Full-width flag.
    #[must_use]
    pub const fn full_width(mut self, full_width: bool) -> ButtonConfig {
        self.full_width = Some(full_width);
        self
    }

    /// Cursor override.
    #[must_use]
    pub const fn cursor(mut self, cursor: CursorStyle) -> ButtonConfig {
        self.cursor = Some(cursor);
        self
    }

    /// Animation applied to the whole button with an explicit
    /// trigger (suppressed while disabled).
    #[must_use]
    pub const fn motion(
        mut self,
        config: AnimationConfig,
        trigger: AnimationTrigger,
    ) -> ButtonConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) animation shortcut.
    #[must_use]
    pub const fn enter_animation(mut self, config: AnimationConfig) -> ButtonConfig {
        self.motion = Some(config);
        self.motion_trigger = AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed animation shortcut.
    #[must_use]
    pub const fn hover_animation(mut self, config: AnimationConfig) -> ButtonConfig {
        self.motion = Some(config);
        self.motion_trigger = AnimationTrigger::Hover;
        self
    }

    /// Named animation from the active config
    /// (`[animations.<name>]`, resolved at call time; unknown
    /// names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> ButtonConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = AnimationTrigger::Mount;
        }
        self
    }

    /// Surface effect stack.
    #[must_use]
    pub const fn effect(mut self, effect: EffectConfig) -> ButtonConfig {
        self.effect = Some(effect);
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> ButtonConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(effect);
        }
        self
    }
}

/// A push button: text, icon combinations, custom content, loading and
/// disabled states, on top of GPUI mouse/keyboard click handling.
///
/// Minimal (id derived from the label):
///
/// ```rust
/// use plainui::prelude::*;
/// let save = Button::new("Save");
/// ```
///
/// Standard (variant/size/disabled chain):
///
/// ```rust
/// use plainui::prelude::*;
/// let button = Button::new("Save")
///     .variant(ButtonVariant::Secondary)
///     .size(ButtonSize::Lg)
///     .disabled(false);
/// ```
///
/// Advanced (semantic colour role + click handler):
///
/// ```rust
/// use plainui::prelude::*;
/// let button = Button::new("Delete")
///     .color_role(SemanticColor::Destructive)
///     .on_click(|_event, _window, _cx| {});
/// ```
#[allow(clippy::struct_excessive_bools)] // disabled/loading/full-width are independent UI states
pub struct Button {
    id: ElementId,
    theme: Option<Theme>,
    variant: ButtonVariant,
    size: ButtonSize,
    label: Option<gpui::SharedString>,
    content: Option<AnyElement>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    disabled: bool,
    loading: bool,
    full_width: bool,
    join: Join,
    join_orientation: GroupOrientation,
    padding_steps_override: Option<f32>,
    focus_handle: Option<FocusHandle>,
    cursor: Option<CursorStyle>,
    style_override: ButtonStyleOverride,
    customize: Option<CustomizeHandler>,
    on_click: Option<ClickHandler>,
    on_double_click: Option<ClickHandler>,
    on_mouse_down: Option<MouseDownHandler>,
    on_mouse_up: Option<MouseUpHandler>,
    on_hover: Option<HoverHandler>,
    color_role: Option<crate::semantic::SemanticColor>,
    tooltip: Option<TooltipSpec>,
    styles: StyleProps,
    on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    on_key_down: Option<KeyDownHandler>,
    on_key_up: Option<KeyUpHandler>,
    on_mouse_move: Option<MouseMoveHandler>,
    custom_variant_style: Option<Style>,
    radius_override: Option<crate::tokens::Radius>,
    loading_indicator: Option<AnyElement>,
    motion: Option<(AnimationConfig, AnimationTrigger)>,
    effect: Option<EffectConfig>,
    peer_id: Option<String>,
    structure: ButtonStructure,
    behavior: ButtonBehavior,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Button")
            .field("variant", &self.variant)
            .field("size", &self.size)
            .field("label", &self.label)
            .field("disabled", &self.disabled)
            .field("loading", &self.loading)
            .finish_non_exhaustive()
    }
}

impl Button {
    /// Button with a text label. The element id is derived from the
    /// label (stable across frames, unique per distinct label on the
    /// page). For duplicate labels use [`Button::with_id`].
    #[must_use]
    pub fn new(label: impl Into<gpui::SharedString>) -> Button {
        let label: gpui::SharedString = label.into();
        Button::with_id(ElementId::from(label.clone()), label)
    }

    /// Button with an explicit element id (for duplicate labels).
    #[must_use]
    pub fn with_id(id: impl Into<ElementId>, label: impl Into<gpui::SharedString>) -> Button {
        Button {
            id: id.into(),
            theme: None,
            variant: ButtonVariant::Solid,
            size: ButtonSize::Md,
            label: Some(label.into()),
            content: None,
            leading: None,
            trailing: None,
            disabled: false,
            loading: false,
            full_width: false,
            join: Join::None,
            join_orientation: GroupOrientation::Horizontal,
            padding_steps_override: None,
            focus_handle: None,
            cursor: None,
            style_override: ButtonStyleOverride::default(),
            customize: None,
            on_click: None,
            on_double_click: None,
            on_mouse_down: None,
            on_mouse_up: None,
            on_hover: None,
            color_role: None,
            tooltip: None,
            styles: StyleProps::default(),
            peer_id: None,
            structure: ButtonStructure::new(),
            behavior: ButtonBehavior::new(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Button,
            ),
            loading_indicator: None,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_key_down: None,
            on_key_up: None,
            on_mouse_move: None,
            custom_variant_style: None,
            radius_override: None,
            motion: None,
            effect: None,
        }
        .apply_config_defaults()
    }

    /// Hover tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> Button {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }

    /// Reusable style overrides (merged over the component variant; see
    /// `plainui::style::Style`). May be called repeatedly; later calls win.
    #[must_use]
    pub fn style(mut self, style: Style) -> Button {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Button {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Button {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Button {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Button {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Button {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Button {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`]
    /// (merged over the base style while disabled).
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Button {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`ButtonConfig`] (only set fields are applied;
    /// later builders override the config).
    #[must_use]
    pub fn config(mut self, config: ButtonConfig) -> Button {
        if let Some(variant) = config.variant {
            self.variant = variant;
        }
        if let Some(size) = config.size {
            self.size = size;
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(style) = config.custom_variant {
            self.custom_variant_style = Some(style);
        }
        if let Some(radius) = config.radius {
            self.radius_override = Some(radius);
        }
        if let Some(disabled) = config.disabled {
            self.disabled = disabled;
        }
        if let Some(loading) = config.loading {
            self.loading = loading;
        }
        if let Some(full_width) = config.full_width {
            self.full_width = full_width;
        }
        if let Some(cursor) = config.cursor {
            self.cursor = Some(cursor);
        }
        if let Some(tooltip) = config.tooltip {
            self = self.tooltip(tooltip);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(effect);
        }
        self
    }

    /// Loading indicator slot (replaces the built-in spinner while loading).
    #[must_use]
    pub fn loading_indicator(mut self, element: impl IntoElement) -> Button {
        self.loading_indicator = Some(element.into_any_element());
        self
    }

    /// Leading icon (alias for `leading_icon`); accepts core
    /// `Icon`s, pack icons (`lucide::Save`), and styled configs.
    #[must_use]
    pub fn icon(self, icon: impl IntoElement) -> Button {
        self.leading_icon(icon)
    }

    /// Alias for `leading_icon`.
    #[must_use]
    pub fn leading(self, icon: impl IntoElement) -> Button {
        self.leading_icon(icon)
    }

    /// Alias for `trailing_icon`.
    #[must_use]
    pub fn trailing(self, icon: impl IntoElement) -> Button {
        self.trailing_icon(icon)
    }

    /// Apply `[components.button]` defaults from the active config
    /// (variant/size/radius) when they were not explicitly set builders-side.
    fn apply_config_defaults(mut self) -> Button {
        let config = crate::config::current();
        if let Some(variant) = &config.button.variant {
            match variant.trim().to_lowercase().as_str() {
                "solid" => self.variant = ButtonVariant::Solid,
                "secondary" => self.variant = ButtonVariant::Secondary,
                "soft" => self.variant = ButtonVariant::Soft,
                "outline" => self.variant = ButtonVariant::Outline,
                "ghost" => self.variant = ButtonVariant::Ghost,
                "link" => self.variant = ButtonVariant::Link,
                "destructive" => self.variant = ButtonVariant::Destructive,
                "elevated" => self.variant = ButtonVariant::Elevated,
                "gradient" => self.variant = ButtonVariant::Gradient,
                custom => {
                    if let Some(style) = config.button_variant_named(custom) {
                        self.custom_variant_style = Some(style);
                    }
                }
            }
        }
        if let Some(size) = &config.button.size {
            self.size = match size.trim().to_lowercase().as_str() {
                "xs" => ButtonSize::Xs,
                "sm" => ButtonSize::Sm,
                "lg" => ButtonSize::Lg,
                "xl" => ButtonSize::Xl,
                _ => ButtonSize::Md,
            };
        }
        if let Some(radius) = config.button.radius {
            self.radius_override = Some(radius);
        }
        if let Some(name) = &config.button.motion {
            if let Some(animation) = config.animation_named(name) {
                self.motion = Some((animation, AnimationTrigger::Mount));
            }
        }
        if let Some(name) = &config.button.effect {
            if let Some(effect) = config.effect_named(name) {
                self.effect = Some(effect);
            }
        }
        self
    }

    /// Custom variant style (theme-resolved at render; merged under
    /// `.style(..)` overrides). Pairs with reusable const styles:
    /// `Button::new("Delete").custom_variant(DANGER_STYLE)`.
    #[must_use]
    pub fn custom_variant(mut self, style: Style) -> Button {
        self.custom_variant_style = Some(style);
        self
    }

    /// Radius token override for this button.
    #[must_use]
    pub fn radius_token(mut self, radius: crate::tokens::Radius) -> Button {
        self.radius_override = Some(radius);
        self
    }

    /// Background colour shortcut (delegates to `.style(..)`).
    #[must_use]
    pub fn bg(mut self, color: impl Into<StyleColor>) -> Button {
        self.styles.style = self.styles.style.merge(Style::new().bg(color.into()));
        self
    }

    /// Text colour shortcut (delegates to `.style(..)`).
    #[must_use]
    pub fn text_color(mut self, color: impl Into<StyleColor>) -> Button {
        self.styles.style = self
            .styles
            .style
            .merge(Style::new().text_color(color.into()));
        self
    }

    /// Corner radius shortcut in logical px (delegates to `.style(..)`).
    #[must_use]
    pub fn rounded_px(self, value: f32) -> Button {
        self.style(Style::new().rounded(value))
    }

    /// Horizontal padding shortcut in logical px (delegates to `.style(..)`).
    #[must_use]
    pub fn px(self, value: f32) -> Button {
        self.style(Style::new().px(value))
    }

    /// Vertical padding shortcut in logical px (delegates to `.style(..)`).
    #[must_use]
    pub fn py(self, value: f32) -> Button {
        self.style(Style::new().py(value))
    }

    /// Semantic colour role for background/foreground (shortcut for a
    /// `ButtonStyleOverride` pair; explicit overrides still win).
    #[must_use]
    pub fn color_role(mut self, role: crate::semantic::SemanticColor) -> Button {
        self.color_role = Some(role);
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Button {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Button {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (pointer entered the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Button {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Automatic peer-state publishing id (hover/focus/loading/
    /// disabled published from the shared behaviour).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> Button {
        self.peer_id = Some(id.into());
        self
    }

    /// Mouse-leave handler (pointer left the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Button {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Key-down handler (fires only while this component holds focus,
    /// and only when a focus handle is set).
    #[must_use]
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_key_down = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-move handler (fires while the pointer moves over the
    /// component; suppressed while disabled/loading via core gating).
    #[must_use]
    pub fn on_mouse_move(
        mut self,
        handler: impl Fn(&gpui::MouseMoveEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_mouse_move = Some(std::rc::Rc::new(handler));
        self
    }

    /// Key-up handler (fires while focused).
    #[must_use]
    pub fn on_key_up(
        mut self,
        handler: impl Fn(&gpui::KeyUpEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_key_up = Some(std::rc::Rc::new(handler));
        self
    }

    /// Theme for colours/tokens (defaults to light; pass the app theme).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Button {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Button {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Button {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Button {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Button {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Visual variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> Button {
        self.variant = variant;
        self
    }

    /// Structural variant (icon placement + content alignment).
    #[must_use]
    pub fn structure(mut self, structure: ButtonStructure) -> Self {
        self.structure = structure;
        self
    }

    /// Icon placement (leading/trailing/above/below the label).
    #[must_use]
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.structure.icon_position = position;
        self
    }

    /// Content alignment within the button surface.
    #[must_use]
    pub fn content_alignment(mut self, alignment: ContentAlignment) -> Self {
        self.structure.content_alignment = alignment;
        self
    }

    /// Behavioral variant (loading activation policy).
    #[must_use]
    pub fn behavior(mut self, behavior: ButtonBehavior) -> Self {
        self.behavior = behavior;
        self
    }

    /// Whether activation is blocked while loading (default
    /// true). When false, clicks/semantic invokes run during
    /// loading (visual loading state unchanged).
    #[must_use]
    pub fn loading_blocks_activation(mut self, blocks: bool) -> Self {
        self.behavior.loading_blocks_activation = blocks;
        self
    }

    /// Named structural variant from the active config
    /// (`[variants.button.<name>.structure]`); unknown names
    /// leave the structure unchanged.
    #[must_use]
    pub fn structure_variant(mut self, name: &str) -> Self {
        if let Some(structure) = crate::config::current().button_structure_named(name) {
            self.structure = structure;
        }
        self
    }

    /// Named behavioral variant from the active config
    /// (`[variants.button.<name>.behavior]`); unknown names
    /// leave the behaviour unchanged.
    #[must_use]
    pub fn behavior_variant(mut self, name: &str) -> Self {
        if let Some(behavior) = crate::config::current().button_behavior_named(name) {
            self.behavior = behavior;
        }
        self
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`): its disabled /
    /// loading flags seed this button's state (later builders
    /// override). Unknown names leave the button unchanged.
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> Self {
        if let Some(preset) = crate::config::current().behavior_preset_named(name) {
            if let Some(disabled) = preset.disabled {
                self.disabled = disabled;
            }
            if let Some(loading) = preset.loading {
                self.loading = loading;
            }
        }
        self
    }

    /// Dimensional size.
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> Button {
        self.size = size;
        self
    }

    /// Disabled buttons render muted, never fire events, and show the
    /// not-allowed cursor.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> Button {
        self.disabled = disabled;
        self
    }

    /// Loading buttons show a spinner in the leading slot and do not
    /// fire click events.
    #[must_use]
    pub fn loading(mut self, loading: bool) -> Button {
        self.loading = loading;
        self
    }

    /// Stretch to the container width.
    #[must_use]
    pub fn full_width(mut self, full_width: bool) -> Button {
        self.full_width = full_width;
        self
    }

    /// Icon/content before the label.
    #[must_use]
    pub fn leading_icon(mut self, icon: impl IntoElement) -> Button {
        self.leading = Some(icon.into_any_element());
        self
    }

    /// Icon/content after the label.
    #[must_use]
    pub fn trailing_icon(mut self, icon: impl IntoElement) -> Button {
        self.trailing = Some(icon.into_any_element());
        self
    }

    /// Replace label+icons with fully custom content.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Button {
        self.content = Some(content.into_any_element());
        self
    }

    /// Focus handle enabling tab focus, focus ring, and keyboard clicks.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> Button {
        self.focus_handle = Some(handle);
        self
    }

    /// Override the pointer cursor (disabled always wins).
    #[must_use]
    pub fn cursor(mut self, cursor: CursorStyle) -> Button {
        self.cursor = Some(cursor);
        self
    }

    /// Colour overrides (over variant/theme defaults).
    #[must_use]
    pub fn style_override(mut self, style_override: ButtonStyleOverride) -> Button {
        self.style_override = style_override;
        self
    }

    /// Escape hatch: transform the fully-styled GPUI element (any GPUI
    /// style can still be applied or replaced after PlainUI defaults).
    #[must_use]
    pub fn customize(
        mut self,
        customize: impl Fn(Stateful<Div>) -> Stateful<Div> + 'static,
    ) -> Button {
        self.customize = Some(Rc::new(customize));
        self
    }

    /// Click handler (mouse and keyboard clicks, when focused).
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Double-click handler (mouse `click_count >= 2`); falls back to
    /// the single-click handler otherwise.
    #[must_use]
    pub fn on_double_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_double_click = Some(Rc::new(handler));
        self
    }

    /// Mouse-down handler (left button; suppressed when disabled/loading).
    #[must_use]
    pub fn on_mouse_down(
        mut self,
        handler: impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_mouse_down = Some(Rc::new(handler));
        self
    }

    /// Mouse-up handler (left button; suppressed when disabled/loading).
    #[must_use]
    pub fn on_mouse_up(
        mut self,
        handler: impl Fn(&MouseUpEvent, &mut Window, &mut App) + 'static,
    ) -> Button {
        self.on_mouse_up = Some(Rc::new(handler));
        self
    }

    /// Hover handler receiving `true` on enter, `false` on leave.
    #[must_use]
    pub fn on_hover(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Button {
        self.on_hover = Some(Rc::new(handler));
        self
    }

    /// Mark as part of a joined group (internal; set by `ButtonGroup`).
    pub(crate) fn joined(mut self, join: Join) -> Button {
        self.join = join;
        self.join_orientation = GroupOrientation::Horizontal;
        self
    }

    /// Mark as part of a joined group along `orientation`
    /// (internal; set by vertical `ButtonGroup`).
    pub(crate) fn joined_oriented(mut self, join: Join, orientation: GroupOrientation) -> Button {
        self.join = join;
        self.join_orientation = orientation;
        self
    }

    /// Horizontal padding override in spacing steps (replaces the
    /// size's default padding; used by compact segments such as
    /// the SplitButton chevron).
    #[must_use]
    pub fn padding_steps(mut self, steps: f32) -> Button {
        self.padding_steps_override = Some(steps.max(0.0));
        self
    }
}

/// Semantic-action handler for plain buttons: Invoke runs the
/// component's own click handler with a keyboard click event
/// (the same shape GPUI produces for Enter/Space activation).
fn button_semantic_handler(
    on_click: Option<ClickHandler>,
    disabled: bool,
    loading: bool,
    loading_blocks_activation: bool,
) -> crate::semantic_actions::SemanticActionHandler {
    std::rc::Rc::new(move |action, bounds, window, cx| {
        use crate::semantic_actions::{ActionError, SemanticAction};
        if disabled {
            return Err(ActionError::Disabled);
        }
        match action {
            SemanticAction::Invoke => {
                // Shared pressable gate (loading blocks like
                // disabled, on every activation path).
                let mut pressable = crate::interaction::PressableBehavior::new();
                pressable.set_disabled(disabled);
                pressable.set_loading(loading && loading_blocks_activation);
                pressable.handle_action(action)?;
                match &on_click {
                    Some(handler) => {
                        handler(
                            &gpui::ClickEvent::Keyboard(gpui::KeyboardClickEvent {
                                button: gpui::KeyboardButton::Enter,
                                bounds,
                            }),
                            window,
                            cx,
                        );
                        Ok(())
                    }
                    None => Err(ActionError::Unsupported),
                }
            }
            _ => Err(ActionError::Unsupported),
        }
    })
}

impl IntoElement for Button {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let button_id = self.id.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let is_disabled = self.disabled;
        let motion_focus = self.focus_handle.clone();
        let fx_theme = resolve_theme(self.theme.clone());
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name = self.label.clone();
        }
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let main = match self.content {
            Some(content) => content,
            None => label_element(
                &resolve_theme(self.theme.clone()),
                self.label.clone().unwrap_or_default(),
                self.variant,
            ),
        };
        let tooltip_focus_handle = self.focus_handle.clone();
        let mut style_override = self.style_override;
        if let Some(role) = self.color_role {
            let theme = resolve_theme(self.theme.clone());
            if style_override.background.is_none() {
                style_override.background = Some(theme.colors.get(role));
            }
            if style_override.foreground.is_none() {
                style_override.foreground = Some(theme.colors.get(foreground_role(role)));
            }
        }
        let semantic_handler = button_semantic_handler(
            self.on_click.clone(),
            self.disabled,
            self.loading,
            self.behavior.loading_blocks_activation,
        );
        let core = render_button_core(CoreParams {
            id: self.id.clone(),
            theme: resolve_theme(self.theme.clone()),
            variant: self.variant,
            size: self.size,
            disabled: self.disabled,
            loading: self.loading,
            loading_indicator: self.loading_indicator,
            full_width: self.full_width,
            join: self.join,
            group_orientation: self.join_orientation,
            padding_steps_override: self.padding_steps_override,
            selected: false,
            leading: self.leading,
            main,
            trailing: self.trailing,
            focus_handle: self.focus_handle,
            cursor: self.cursor,
            style_override,
            customize: self.customize,
            on_click: self.on_click,
            on_double_click: self.on_double_click,
            on_mouse_down: self.on_mouse_down,
            on_mouse_up: self.on_mouse_up,
            on_hover: self.on_hover,
            on_focus: self.on_focus.clone(),
            on_blur: self.on_blur.clone(),
            on_mouse_enter: self.on_mouse_enter.clone(),
            on_mouse_leave: self.on_mouse_leave.clone(),
            on_key_down: self.on_key_down.clone(),
            on_key_up: self.on_key_up.clone(),
            on_mouse_move: self.on_mouse_move.clone(),
            peer_id: self.peer_id.clone(),
            structure: self.structure,
            behavior: self.behavior,
            plain_style: self
                .custom_variant_style
                .unwrap_or_default()
                .merge(self.styles.effective(self.disabled)),
            radius_override: self.radius_override,
            hover_plain_style: self.styles.hover,
            focus_plain_style: self.styles.focus,
            active_plain_style: self.styles.active,
        });
        let wrapped = match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger(
                (self.id.clone(), "tooltip").into(),
                self.theme.clone(),
                tooltip_focus_handle,
                spec,
                core.into_any_element(),
            ),
            None => core,
        };
        let mut element = wrapped.into_any_element();
        if let Some(effect) = effect_cfg {
            element = EffectView::new(
                crate::motion::derived_element_id(&button_id, "effect"),
                element,
                effect,
            )
            .theme(fx_theme)
            .into_any_element();
        }
        if let Some((config, trigger)) = motion_cfg {
            if !is_disabled {
                let mut view = AnimatedView::new(
                    crate::motion::derived_element_id(&button_id, "motion"),
                    element,
                    config,
                    trigger,
                );
                if trigger == AnimationTrigger::Focus {
                    if let Some(handle) = motion_focus {
                        view = view.focus_handle(handle);
                    }
                }
                element = view.into_any_element();
            }
        }
        crate::accessibility::wrap_accessible_with_actions(
            element,
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}

/// Square icon-only button.
pub struct IconButton {
    id: ElementId,
    theme: Option<Theme>,
    variant: ButtonVariant,
    size: ButtonSize,
    icon: AnyElement,
    label: Option<gpui::SharedString>,
    disabled: bool,
    loading: bool,
    focus_handle: Option<FocusHandle>,
    cursor: Option<CursorStyle>,
    style_override: ButtonStyleOverride,
    on_click: Option<ClickHandler>,
    tooltip: Option<TooltipSpec>,
    styles: StyleProps,
    loading_indicator: Option<AnyElement>,
    on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    on_key_down: Option<KeyDownHandler>,
    on_key_up: Option<KeyUpHandler>,
    on_mouse_move: Option<MouseMoveHandler>,
    peer_id: Option<String>,
    structure: ButtonStructure,
    behavior: ButtonBehavior,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for IconButton {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IconButton")
            .field("variant", &self.variant)
            .field("size", &self.size)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl IconButton {
    /// Icon-only button. `icon` is any element sized by the caller to
    /// fit the button's icon token (e.g. a text glyph or SVG element).
    #[must_use]
    pub fn new(id: impl Into<ElementId>, icon: impl IntoElement) -> IconButton {
        IconButton {
            id: id.into(),
            theme: None,
            variant: ButtonVariant::Ghost,
            size: ButtonSize::Md,
            icon: icon.into_any_element(),
            label: None,
            disabled: false,
            loading: false,
            focus_handle: None,
            cursor: None,
            style_override: ButtonStyleOverride::default(),
            on_click: None,
            tooltip: None,
            styles: StyleProps::default(),
            peer_id: None,
            structure: ButtonStructure::new(),
            behavior: ButtonBehavior::new(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Button,
            ),
            loading_indicator: None,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_key_down: None,
            on_key_up: None,
            on_mouse_move: None,
        }
    }

    /// Hover tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> IconButton {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }

    /// Reusable style overrides (merged over the component variant; see
    /// `plainui::style::Style`). May be called repeatedly; later calls win.
    #[must_use]
    pub fn style(mut self, style: Style) -> IconButton {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> IconButton {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> IconButton {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> IconButton {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> IconButton {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> IconButton {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> IconButton {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`]
    /// (merged over the base style while disabled).
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> IconButton {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Loading indicator slot (replaces the built-in spinner while loading).
    #[must_use]
    pub fn loading_indicator(mut self, element: impl IntoElement) -> IconButton {
        self.loading_indicator = Some(element.into_any_element());
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> IconButton {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> IconButton {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (pointer entered the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> IconButton {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Automatic peer-state publishing id (hover/focus/loading/
    /// disabled published from the shared behaviour).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> IconButton {
        self.peer_id = Some(id.into());
        self
    }

    /// Mouse-leave handler (pointer left the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> IconButton {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Key-down handler (fires only while this component holds focus,
    /// and only when a focus handle is set).
    #[must_use]
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> IconButton {
        self.on_key_down = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-move handler (fires while the pointer moves over the
    /// component; suppressed while disabled/loading via core gating).
    #[must_use]
    pub fn on_mouse_move(
        mut self,
        handler: impl Fn(&gpui::MouseMoveEvent, &mut Window, &mut App) + 'static,
    ) -> IconButton {
        self.on_mouse_move = Some(std::rc::Rc::new(handler));
        self
    }

    /// Key-up handler (fires while focused).
    #[must_use]
    pub fn on_key_up(
        mut self,
        handler: impl Fn(&gpui::KeyUpEvent, &mut Window, &mut App) + 'static,
    ) -> IconButton {
        self.on_key_up = Some(std::rc::Rc::new(handler));
        self
    }

    /// Accessible/tooltip name for this action. Stored for the future
    /// accessibility layer; GPUI 0.2.2 has no element aria-label setter.
    #[must_use]
    pub fn label(mut self, label: impl Into<gpui::SharedString>) -> IconButton {
        self.label = Some(label.into());
        self
    }

    /// Stored accessible name.
    #[must_use]
    pub fn aria_label(&self) -> Option<&gpui::SharedString> {
        self.label.as_ref()
    }

    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> IconButton {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> IconButton {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> IconButton {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> IconButton {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> IconButton {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Visual variant.
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> IconButton {
        self.variant = variant;
        self
    }

    /// Structural variant (icon placement + content alignment).
    #[must_use]
    pub fn structure(mut self, structure: ButtonStructure) -> Self {
        self.structure = structure;
        self
    }

    /// Icon placement (leading/trailing/above/below the label).
    #[must_use]
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.structure.icon_position = position;
        self
    }

    /// Content alignment within the button surface.
    #[must_use]
    pub fn content_alignment(mut self, alignment: ContentAlignment) -> Self {
        self.structure.content_alignment = alignment;
        self
    }

    /// Behavioral variant (loading activation policy).
    #[must_use]
    pub fn behavior(mut self, behavior: ButtonBehavior) -> Self {
        self.behavior = behavior;
        self
    }

    /// Whether activation is blocked while loading (default
    /// true). When false, clicks/semantic invokes run during
    /// loading (visual loading state unchanged).
    #[must_use]
    pub fn loading_blocks_activation(mut self, blocks: bool) -> Self {
        self.behavior.loading_blocks_activation = blocks;
        self
    }

    /// Named structural variant from the active config
    /// (`[variants.button.<name>.structure]`); unknown names
    /// leave the structure unchanged.
    #[must_use]
    pub fn structure_variant(mut self, name: &str) -> Self {
        if let Some(structure) = crate::config::current().button_structure_named(name) {
            self.structure = structure;
        }
        self
    }

    /// Named behavioral variant from the active config
    /// (`[variants.button.<name>.behavior]`); unknown names
    /// leave the behaviour unchanged.
    #[must_use]
    pub fn behavior_variant(mut self, name: &str) -> Self {
        if let Some(behavior) = crate::config::current().button_behavior_named(name) {
            self.behavior = behavior;
        }
        self
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`): its disabled /
    /// loading flags seed this button's state (later builders
    /// override). Unknown names leave the button unchanged.
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> Self {
        if let Some(preset) = crate::config::current().behavior_preset_named(name) {
            if let Some(disabled) = preset.disabled {
                self.disabled = disabled;
            }
            if let Some(loading) = preset.loading {
                self.loading = loading;
            }
        }
        self
    }

    /// Dimensional size (square: control height = width).
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> IconButton {
        self.size = size;
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> IconButton {
        self.disabled = disabled;
        self
    }

    /// Loading state (spinner replaces the icon).
    #[must_use]
    pub fn loading(mut self, loading: bool) -> IconButton {
        self.loading = loading;
        self
    }

    /// Focus handle for keyboard activation.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> IconButton {
        self.focus_handle = Some(handle);
        self
    }

    /// Cursor override.
    #[must_use]
    pub fn cursor(mut self, cursor: CursorStyle) -> IconButton {
        self.cursor = Some(cursor);
        self
    }

    /// Colour overrides.
    #[must_use]
    pub fn style_override(mut self, style_override: ButtonStyleOverride) -> IconButton {
        self.style_override = style_override;
        self
    }

    /// Click handler.
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> IconButton {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for IconButton {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let tooltip_focus_handle = self.focus_handle.clone();
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name = self.label.clone();
        }
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let semantic_handler = button_semantic_handler(
            self.on_click.clone(),
            self.disabled,
            self.loading,
            self.behavior.loading_blocks_activation,
        );
        let params = CoreParams {
            id: self.id.clone(),
            theme: resolve_theme(self.theme.clone()),
            variant: self.variant,
            size: self.size,
            disabled: self.disabled,
            loading: self.loading,
            loading_indicator: self.loading_indicator,
            full_width: false,
            join: Join::None,
            group_orientation: GroupOrientation::Horizontal,
            padding_steps_override: None,
            selected: false,
            leading: None,
            main: self.icon,
            trailing: None,
            focus_handle: self.focus_handle,
            cursor: self.cursor,
            style_override: self.style_override,
            customize: None,
            on_click: self.on_click,
            on_double_click: None,
            on_mouse_down: None,
            on_mouse_up: None,
            on_hover: None,
            peer_id: self.peer_id.clone(),
            structure: self.structure,
            behavior: self.behavior,
            plain_style: self.styles.effective(self.disabled),
            radius_override: None,
            on_focus: self.on_focus.clone(),
            on_blur: self.on_blur.clone(),
            on_mouse_enter: self.on_mouse_enter.clone(),
            on_mouse_leave: self.on_mouse_leave.clone(),
            on_key_down: self.on_key_down.clone(),
            on_key_up: self.on_key_up.clone(),
            on_mouse_move: self.on_mouse_move.clone(),
            hover_plain_style: self.styles.hover,
            focus_plain_style: self.styles.focus,
            active_plain_style: self.styles.active,
        };
        // Square button: width equals the control height for this size.
        let height = params
            .theme
            .tokens
            .control_height(params.size.control_size());
        let core = render_button_core(params).w(height);
        let wrapped = match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger(
                (self.id.clone(), "tooltip").into(),
                self.theme.clone(),
                tooltip_focus_handle,
                spec,
                core.into_any_element(),
            )
            .into_any_element(),
            None => core.into_any_element(),
        };
        crate::accessibility::wrap_accessible_with_actions(
            wrapped,
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}

/// Joined group of buttons (shared borders, squared inner corners).
#[derive(Debug)]
pub struct ButtonGroup {
    buttons: Vec<Button>,
    /// Vertical stacking instead of horizontal.
    vertical: bool,
}

impl ButtonGroup {
    /// Group of already-configured buttons.
    #[must_use]
    pub fn new(buttons: Vec<Button>) -> ButtonGroup {
        ButtonGroup {
            buttons,
            vertical: false,
        }
    }

    /// Stack vertically.
    #[must_use]
    pub fn vertical(mut self, vertical: bool) -> ButtonGroup {
        self.vertical = vertical;
        self
    }
}

impl IntoElement for ButtonGroup {
    type Element = Div;

    fn into_element(self) -> Div {
        let count = self.buttons.len();
        let mut element = div().flex();
        element = if self.vertical {
            element.flex_col()
        } else {
            element.flex_row()
        };
        let orientation = if self.vertical {
            GroupOrientation::Vertical
        } else {
            GroupOrientation::Horizontal
        };
        for (index, button) in self.buttons.into_iter().enumerate() {
            let position = GroupPosition::for_index(index, count);
            let join = match position {
                GroupPosition::Single => Join::None,
                GroupPosition::First => Join::First,
                GroupPosition::Middle => Join::Middle,
                GroupPosition::Last => Join::Last,
            };
            element = element.child(button.joined_oriented(join, orientation));
        }
        element
    }
}

/// Toggle change handler: receives the *new* selected value.
pub type ToggleHandler = Rc<dyn Fn(bool, &mut Window, &mut App) + 'static>;

/// Shared uncontrolled state for [`ToggleButton::uncontrolled`].
#[derive(Clone, Debug)]
pub struct ToggleHandle(pub std::rc::Rc<std::cell::Cell<bool>>);

impl ToggleHandle {
    /// New handle with initial value.
    #[must_use]
    pub fn new(selected: bool) -> ToggleHandle {
        ToggleHandle(std::rc::Rc::new(std::cell::Cell::new(selected)))
    }

    /// Current value.
    #[must_use]
    pub fn get(&self) -> bool {
        self.0.get()
    }

    /// Set value.
    pub fn set(&self, selected: bool) {
        self.0.set(selected);
    }
}

/// Pressable toggle button (controlled `selected` state).
pub struct ToggleButton {
    id: ElementId,
    theme: Option<Theme>,
    variant: ButtonVariant,
    size: ButtonSize,
    label: Option<gpui::SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    selected: bool,
    disabled: bool,
    focus_handle: Option<FocusHandle>,
    on_change: Option<ToggleHandler>,
    on_click: Option<ClickHandler>,
    tooltip: Option<TooltipSpec>,
    styles: StyleProps,
    loading_indicator: Option<AnyElement>,
    loading: bool,
    on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    on_key_down: Option<KeyDownHandler>,
    on_key_up: Option<KeyUpHandler>,
    on_mouse_move: Option<MouseMoveHandler>,
    handle: Option<ToggleHandle>,
    peer_id: Option<String>,
    structure: ButtonStructure,
    behavior: ButtonBehavior,
}

impl std::fmt::Debug for ToggleButton {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ToggleButton")
            .field("selected", &self.selected)
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl ToggleButton {
    /// Controlled toggle button; update `selected` from `on_change`.
    #[must_use]
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<gpui::SharedString>,
        selected: bool,
    ) -> ToggleButton {
        ToggleButton {
            id: id.into(),
            theme: None,
            variant: ButtonVariant::Soft,
            size: ButtonSize::Md,
            label: Some(label.into()),
            leading: None,
            trailing: None,
            selected,
            disabled: false,
            focus_handle: None,
            on_change: None,
            on_click: None,
            handle: None,
            tooltip: None,
            styles: StyleProps::default(),
            peer_id: None,
            structure: ButtonStructure::new(),
            behavior: ButtonBehavior::new(),
            loading_indicator: None,
            loading: false,
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
            on_key_down: None,
            on_key_up: None,
            on_mouse_move: None,
        }
    }

    /// Loading state (spinner replaces the leading slot;
    /// activation gating follows the behavioral variant).
    #[must_use]
    pub fn loading(mut self, loading: bool) -> ToggleButton {
        self.loading = loading;
        self
    }

    /// Uncontrolled toggle backed by a shared [`ToggleHandle`].
    #[must_use]
    pub fn uncontrolled(
        id: impl Into<ElementId>,
        label: impl Into<gpui::SharedString>,
        handle: ToggleHandle,
    ) -> ToggleButton {
        ToggleButton {
            handle: Some(handle),
            ..ToggleButton::new(id, label, false)
        }
    }

    /// Hover tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> ToggleButton {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }

    /// Reusable style overrides (merged over the component variant; see
    /// `plainui::style::Style`). May be called repeatedly; later calls win.
    #[must_use]
    pub fn style(mut self, style: Style) -> ToggleButton {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> ToggleButton {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> ToggleButton {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> ToggleButton {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> ToggleButton {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> ToggleButton {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> ToggleButton {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`]
    /// (merged over the base style while disabled).
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> ToggleButton {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Loading indicator slot (replaces the built-in spinner while loading).
    #[must_use]
    pub fn loading_indicator(mut self, element: impl IntoElement) -> ToggleButton {
        self.loading_indicator = Some(element.into_any_element());
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> ToggleButton {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> ToggleButton {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (pointer entered the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Automatic peer-state publishing id (hover/focus/loading/
    /// disabled published from the shared behaviour).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> ToggleButton {
        self.peer_id = Some(id.into());
        self
    }

    /// Mouse-leave handler (pointer left the component bounds;
    /// suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Key-down handler (fires only while this component holds focus,
    /// and only when a focus handle is set).
    #[must_use]
    pub fn on_key_down(
        mut self,
        handler: impl Fn(&gpui::KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_key_down = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-move handler (fires while the pointer moves over the
    /// component; suppressed while disabled/loading via core gating).
    #[must_use]
    pub fn on_mouse_move(
        mut self,
        handler: impl Fn(&gpui::MouseMoveEvent, &mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_mouse_move = Some(std::rc::Rc::new(handler));
        self
    }

    /// Key-up handler (fires while focused).
    #[must_use]
    pub fn on_key_up(
        mut self,
        handler: impl Fn(&gpui::KeyUpEvent, &mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_key_up = Some(std::rc::Rc::new(handler));
        self
    }

    /// Theme for colours/tokens.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> ToggleButton {
        self.theme = Some(theme);
        self
    }

    /// Visual variant (selected state always renders primary).
    #[must_use]
    pub fn variant(mut self, variant: ButtonVariant) -> ToggleButton {
        self.variant = variant;
        self
    }

    /// Structural variant (icon placement + content alignment).
    #[must_use]
    pub fn structure(mut self, structure: ButtonStructure) -> Self {
        self.structure = structure;
        self
    }

    /// Icon placement (leading/trailing/above/below the label).
    #[must_use]
    pub fn icon_position(mut self, position: IconPosition) -> Self {
        self.structure.icon_position = position;
        self
    }

    /// Content alignment within the button surface.
    #[must_use]
    pub fn content_alignment(mut self, alignment: ContentAlignment) -> Self {
        self.structure.content_alignment = alignment;
        self
    }

    /// Behavioral variant (loading activation policy).
    #[must_use]
    pub fn behavior(mut self, behavior: ButtonBehavior) -> Self {
        self.behavior = behavior;
        self
    }

    /// Whether activation is blocked while loading (default
    /// true). When false, clicks/semantic invokes run during
    /// loading (visual loading state unchanged).
    #[must_use]
    pub fn loading_blocks_activation(mut self, blocks: bool) -> Self {
        self.behavior.loading_blocks_activation = blocks;
        self
    }

    /// Named structural variant from the active config
    /// (`[variants.button.<name>.structure]`); unknown names
    /// leave the structure unchanged.
    #[must_use]
    pub fn structure_variant(mut self, name: &str) -> Self {
        if let Some(structure) = crate::config::current().button_structure_named(name) {
            self.structure = structure;
        }
        self
    }

    /// Named behavioral variant from the active config
    /// (`[variants.button.<name>.behavior]`); unknown names
    /// leave the behaviour unchanged.
    #[must_use]
    pub fn behavior_variant(mut self, name: &str) -> Self {
        if let Some(behavior) = crate::config::current().button_behavior_named(name) {
            self.behavior = behavior;
        }
        self
    }

    /// Apply a named headless behaviour preset from the
    /// active config (`[behaviors.<name>]`): its disabled /
    /// loading flags seed this button's state (later builders
    /// override). Unknown names leave the button unchanged.
    #[must_use]
    pub fn behavior_preset(mut self, name: &str) -> Self {
        if let Some(preset) = crate::config::current().behavior_preset_named(name) {
            if let Some(disabled) = preset.disabled {
                self.disabled = disabled;
            }
            if let Some(loading) = preset.loading {
                self.loading = loading;
            }
        }
        self
    }

    /// Dimensional size.
    #[must_use]
    pub fn size(mut self, size: ButtonSize) -> ToggleButton {
        self.size = size;
        self
    }

    /// Disabled state.
    #[must_use]
    pub fn disabled(mut self, disabled: bool) -> ToggleButton {
        self.disabled = disabled;
        self
    }

    /// Icon/content before the label.
    #[must_use]
    pub fn leading_icon(mut self, icon: impl IntoElement) -> ToggleButton {
        self.leading = Some(icon.into_any_element());
        self
    }

    /// Leading icon (alias for `leading_icon`).
    #[must_use]
    pub fn icon(self, icon: impl IntoElement) -> ToggleButton {
        self.leading_icon(icon)
    }

    /// Focus handle for keyboard activation.
    #[must_use]
    pub fn focus_handle(mut self, handle: FocusHandle) -> ToggleButton {
        self.focus_handle = Some(handle);
        self
    }

    /// Toggle handler receiving the new value (controlled state).
    #[must_use]
    pub fn on_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Raw click handler (in addition to `on_change`).
    #[must_use]
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> ToggleButton {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl IntoElement for ToggleButton {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let mut a11y_info = crate::accessibility::AccessibilityInfo::for_role(
            crate::accessibility::SemanticRole::ToggleButton,
        );
        a11y_info.name = self.label.clone();
        let selected = self
            .handle
            .as_ref()
            .map_or(self.selected, ToggleHandle::get);
        a11y_info.checked = Some(selected);
        a11y_info.selected = Some(selected);
        a11y_info.disabled = self.disabled;
        let a11y_focus = self.focus_handle.clone();
        let handle = self.handle.clone();
        let on_change = self.on_change.clone();
        let on_click = self.on_click.clone();
        let tooltip_focus_handle = self.focus_handle.clone();
        let behavior = {
            let tri = if selected {
                crate::interaction::TriState::Checked
            } else {
                crate::interaction::TriState::Unchecked
            };
            crate::interaction::ToggleBehavior::new(crate::interaction::ToggleBehaviorConfig {
                checked: if self.handle.is_none() {
                    Some(tri)
                } else {
                    None
                },
                default_checked: Some(tri),
                disabled: self.disabled,
                read_only: false,
                allow_indeterminate: false,
            })
        };
        let toggle_peer = self.peer_id.clone();
        let wrapped: Option<ClickHandler> = if self.disabled {
            None
        } else {
            Some(Rc::new(
                move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
                    if let Some(handler) = &on_click {
                        handler(event, window, cx);
                    }
                    let mut behavior = behavior;
                    if let Some(next) = behavior.toggle() {
                        if let Some(handle) = &handle {
                            handle.set(next.is_checked());
                        }
                        if let Some(peer) = &toggle_peer {
                            crate::responsive::update_peer_state(window, peer, |peer| {
                                peer.checked = next.is_checked();
                                peer.selected = next.is_checked();
                            });
                        }
                        if let Some(handler) = &on_change {
                            handler(next.is_checked(), window, cx);
                        }
                    }
                },
            ))
        };
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let wrapped_click = wrapped.clone();
            let disabled = self.disabled;
            std::rc::Rc::new(move |action, bounds, window, cx| {
                use crate::semantic_actions::{ActionError, SemanticAction};
                if disabled {
                    return Err(ActionError::Disabled);
                }
                match action {
                    SemanticAction::Invoke | SemanticAction::Toggle => match &wrapped_click {
                        Some(handler) => {
                            handler(
                                &gpui::ClickEvent::Keyboard(gpui::KeyboardClickEvent {
                                    button: gpui::KeyboardButton::Enter,
                                    bounds,
                                }),
                                window,
                                cx,
                            );
                            Ok(())
                        }
                        None => Err(ActionError::Unsupported),
                    },
                    _ => Err(ActionError::Unsupported),
                }
            })
        };
        let core = render_button_core(CoreParams {
            id: self.id.clone(),
            theme: resolve_theme(self.theme.clone()),
            variant: self.variant,
            size: self.size,
            disabled: self.disabled,
            loading: self.loading,
            loading_indicator: self.loading_indicator,
            full_width: false,
            join: Join::None,
            group_orientation: GroupOrientation::Horizontal,
            padding_steps_override: None,
            selected,
            leading: self.leading,
            main: label_element(
                &resolve_theme(self.theme.clone()),
                self.label.clone().unwrap_or_default(),
                self.variant,
            ),
            trailing: self.trailing,
            focus_handle: self.focus_handle,
            cursor: None,
            style_override: ButtonStyleOverride::default(),
            customize: None,
            on_click: wrapped,
            on_double_click: None,
            on_mouse_down: None,
            on_mouse_up: None,
            on_hover: None,
            peer_id: self.peer_id.clone(),
            structure: self.structure,
            behavior: self.behavior,
            plain_style: self.styles.effective(self.disabled),
            radius_override: None,
            on_focus: self.on_focus.clone(),
            on_blur: self.on_blur.clone(),
            on_mouse_enter: self.on_mouse_enter.clone(),
            on_mouse_leave: self.on_mouse_leave.clone(),
            on_key_down: self.on_key_down.clone(),
            on_key_up: self.on_key_up.clone(),
            on_mouse_move: self.on_mouse_move.clone(),
            hover_plain_style: self.styles.hover,
            focus_plain_style: self.styles.focus,
            active_plain_style: self.styles.active,
        });
        let wrapped = match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger(
                (self.id.clone(), "tooltip").into(),
                self.theme.clone(),
                tooltip_focus_handle,
                spec,
                core.into_any_element(),
            )
            .into_any_element(),
            None => core.into_any_element(),
        };
        crate::accessibility::wrap_accessible_with_actions(
            wrapped,
            a11y_info,
            a11y_focus,
            semantic_handler,
        )
    }
}

/// Main-action + dropdown split button (controlled `open` state).
pub struct SplitButton {
    main: Button,
    open: bool,
    menu: Option<AnyElement>,
    on_open_change: Option<ToggleHandler>,
    peer_id: Option<String>,
    tooltip: Option<TooltipSpec>,
    styles: StyleProps,
    on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
}

impl std::fmt::Debug for SplitButton {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SplitButton")
            .field("open", &self.open)
            .field("main_label", &self.main.label)
            .finish_non_exhaustive()
    }
}

impl SplitButton {
    /// Split button whose primary action is `main` (a configured
    /// [`Button`]); the chevron toggles the `menu` panel.
    #[must_use]
    pub fn new(main: Button, open: bool) -> SplitButton {
        SplitButton {
            main,
            open,
            menu: None,
            on_open_change: None,
            peer_id: None,
            tooltip: None,
            styles: StyleProps::default(),
            on_focus: None,
            on_blur: None,
            on_mouse_enter: None,
            on_mouse_leave: None,
        }
    }

    /// Reusable style overrides (merged over the component variant).
    #[must_use]
    pub fn style(mut self, style: Style) -> SplitButton {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> SplitButton {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> SplitButton {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> SplitButton {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> SplitButton {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> SplitButton {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> SplitButton {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> SplitButton {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Focus handler (fires on focus gain; needs a focus handle).
    #[must_use]
    pub fn on_focus(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> SplitButton {
        self.on_focus = Some(std::rc::Rc::new(handler));
        self
    }

    /// Blur handler (fires on focus loss; needs a focus handle).
    #[must_use]
    pub fn on_blur(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> SplitButton {
        self.on_blur = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-enter handler (suppressed while disabled).
    #[must_use]
    pub fn on_mouse_enter(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> SplitButton {
        self.on_mouse_enter = Some(std::rc::Rc::new(handler));
        self
    }

    /// Mouse-leave handler (suppressed while disabled).
    #[must_use]
    pub fn on_mouse_leave(
        mut self,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> SplitButton {
        self.on_mouse_leave = Some(std::rc::Rc::new(handler));
        self
    }

    /// Dropdown panel content (rendered deferred, anchored below the
    /// button, when `open`).
    #[must_use]
    pub fn menu(mut self, menu: impl IntoElement) -> SplitButton {
        self.menu = Some(menu.into_any_element());
        self
    }

    /// Open-state change handler receiving the new value.
    #[must_use]
    pub fn on_open_change(
        mut self,
        handler: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> SplitButton {
        self.on_open_change = Some(Rc::new(handler));
        self
    }

    /// Automatic peer-state publishing id (open/disabled
    /// published from the chevron toggle path).
    #[must_use]
    pub fn peer_id(mut self, id: impl Into<String>) -> SplitButton {
        self.peer_id = Some(id.into());
        self
    }

    /// Hover/focus tooltip: text, a static TooltipConfig, or a Tooltip instance.
    /// State is keyed by this component's id, fully independent per trigger.
    #[must_use]
    pub fn tooltip(mut self, spec: impl IntoTooltipSpec) -> SplitButton {
        self.tooltip = Some(spec.into_tooltip_spec());
        self
    }
}

impl IntoElement for SplitButton {
    type Element = Div;

    fn into_element(self) -> Div {
        let theme = resolve_theme(self.main.theme.clone());
        let main_id = self.main.id.clone();
        let tooltip_focus_handle = self.main.focus_handle.clone();
        let open = self.open;
        let on_open_change = self.on_open_change.clone();
        let main_button = self.main.joined(Join::First);
        let main_size = main_button.size;
        let split_disabled = main_button.disabled;
        let split_disabled_peer = split_disabled;
        let chevron_id: ElementId = (main_id.clone(), "chevron").into();
        // Chevron segment: a real joined button-core segment
        // (Join::Last) sharing the main segment's height, variant,
        // and outer geometry — NOT a standalone rounded IconButton
        // (its full radius + own border produced the junction
        // notches and double seam). The glyph comes from the shared
        // Icon Engine at the button's icon token size; padding is
        // compact so the segment reads as a dropdown trigger.
        let chevron_icon_px = button_icon_px(main_button.size, &theme.tokens);
        let mut chevron = Button::with_id(chevron_id, "")
            .theme(theme.clone())
            .variant(self_main_variant(&main_button))
            .size(main_button.size)
            .disabled(main_button.disabled)
            .content(
                crate::icons::Icon::semantic(crate::icons::SemanticIcon::ChevronDown)
                    .size(f32::from(chevron_icon_px)),
            )
            .padding_steps(2.0)
            .joined(Join::Last);
        {
            // Shared overlay-trigger behaviour owns the
            // chevron toggle contract (controlled `open`).
            let trigger = crate::interaction::OverlayTriggerBehavior::controlled(open)
                .disabled(split_disabled);
            let peer = self.peer_id.clone();
            if let Some(handler) = on_open_change {
                chevron = chevron.on_click(move |_event, window, cx| {
                    let mut trigger = trigger;
                    if let Some(next) = trigger.toggle() {
                        if let Some(peer) = &peer {
                            crate::responsive::update_peer_state(window, peer, |peer| {
                                peer.open = next;
                                peer.disabled = split_disabled_peer;
                            });
                        }
                        handler(next, window, cx);
                    }
                });
            }
        }

        let mut root = div()
            .relative()
            .flex()
            .flex_row()
            .child(main_button)
            .child(chevron);
        if open && let Some(menu) = self.menu {
            let panel = div()
                .min_w(theme.tokens.control_height(main_size.control_size()) * 4.0)
                .rounded_token(&theme.tokens, Radius::Md)
                .bg(theme
                    .colors
                    .get(crate::semantic::SemanticColor::SurfaceElevated))
                .border_1()
                .border_theme(&theme, crate::semantic::SemanticColor::Border)
                .shadow_theme(&theme, crate::tokens::ShadowLevel::Lg)
                .p(theme.tokens.spacing(1.0))
                .child(menu);
            root = root.child(
                gpui::deferred(
                    gpui::anchored()
                        .anchor(gpui::Corner::TopLeft)
                        .offset(gpui::point(
                            px(0.0),
                            theme.tokens.control_height(main_size.control_size())
                                + theme.tokens.spacing(1.5),
                        ))
                        .child(panel),
                )
                .with_priority(1),
            );
        }
        let root = self.styles.apply_all(root, &theme, split_disabled);
        let mut root = root;
        if (self.on_mouse_enter.is_some() || self.on_mouse_leave.is_some()) && !split_disabled {
            root = crate::components::focus_watcher::wrap_hover_div(
                root.into_any_element(),
                Some((main_id.clone(), "hover").into()),
                self.on_mouse_enter.clone(),
                self.on_mouse_leave.clone(),
            );
        }
        if let Some(handle) = &tooltip_focus_handle {
            if self.on_focus.is_some() || self.on_blur.is_some() {
                root = crate::components::focus_watcher::wrap_focus_div(
                    root.into_any_element(),
                    Some((main_id.clone(), "focus").into()),
                    handle.clone(),
                    self.on_focus.clone(),
                    self.on_blur.clone(),
                );
            }
        }
        match self.tooltip {
            Some(spec) => crate::components::tooltip::wrap_trigger_div(
                (main_id.clone(), "tooltip").into(),
                Some(theme.clone()),
                tooltip_focus_handle,
                spec,
                root.into_any_element(),
            ),
            None => root,
        }
    }
}

fn self_main_variant(button: &Button) -> ButtonVariant {
    button.variant
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::Tokens;
    use gpui::{TestAppContext, div, prelude::*, px};

    #[test]
    fn toggle_handle_shares_uncontrolled_state() {
        let handle = ToggleHandle::new(false);
        let clone = handle.clone();
        assert!(!clone.get());
        handle.set(true);
        assert!(clone.get());
        let _ = Button::new("Save");
        let _ = Button::new("Save").color_role(crate::semantic::SemanticColor::Primary);
    }

    #[test]
    fn variant_resolution_uses_theme_roles() {
        let theme = Theme::dark();
        let solid = resolve(&theme, ButtonVariant::Solid);
        assert_eq!(solid.background, theme.colors.primary);
        let soft = resolve(&theme, ButtonVariant::Soft);
        assert_eq!(soft.foreground, theme.colors.primary);
        assert!(soft.background.a < 1.0);
        let destructive = resolve(&theme, ButtonVariant::Destructive);
        assert_eq!(destructive.background, theme.colors.destructive);
        let gradient = resolve(&theme, ButtonVariant::Gradient);
        assert_eq!(gradient.gradient_from, Some(theme.colors.accent));
    }

    #[test]
    fn size_spec_is_monotonic() {
        let tokens = Tokens::default();
        let mut previous = px(0.0);
        for size in ButtonSize::ALL {
            let height = tokens.control_height(size.control_size());
            assert!(height > previous, "{size:?}");
            previous = height;
        }
    }

    struct ClickRoot {
        clicks: std::rc::Rc<std::cell::Cell<u32>>,
        disabled: bool,
    }

    impl Render for ClickRoot {
        fn render(
            &mut self,
            _window: &mut Window,
            _cx: &mut Context<Self>,
        ) -> impl gpui::IntoElement {
            let counter = self.clicks.clone();
            let id = if self.disabled {
                "save-disabled"
            } else {
                "save"
            };
            div().size_full().child(
                Button::with_id(id, "Save")
                    .disabled(self.disabled)
                    .on_click(move |_event, _window, _cx| {
                        counter.set(counter.get() + 1);
                    }),
            )
        }
    }

    #[gpui::test]
    fn button_click_fires_handler_and_disabled_does_not(cx: &mut TestAppContext) {
        use std::cell::Cell;
        use std::rc::Rc as StdRc;
        let clicks = StdRc::new(Cell::new(0_u32));
        let counter = clicks.clone();
        let (_view, cx) = cx.add_window_view(|_window, _cx| ClickRoot {
            clicks: clicks.clone(),
            disabled: false,
        });
        let _ = &counter;
        cx.simulate_click(gpui::point(px(20.0), px(18.0)), gpui::Modifiers::default());
        assert_eq!(clicks.get(), 1);

        let disabled_clicks = StdRc::new(Cell::new(0_u32));
        let disabled_counter = disabled_clicks.clone();
        let (_view2, cx2) = cx.add_window_view(|_window, _cx| ClickRoot {
            clicks: disabled_clicks.clone(),
            disabled: true,
        });
        let _ = &disabled_counter;
        cx2.simulate_click(gpui::point(px(20.0), px(18.0)), gpui::Modifiers::default());
        assert_eq!(disabled_clicks.get(), 0);
    }
}
