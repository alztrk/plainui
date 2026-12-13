//! core_types (split from `button.rs`; see the parent module docs).

use crate::connected::GroupOrientation;
use crate::style::Style;
use crate::theme::Theme;
use crate::tokens::{ControlSize, IconSize, Radius, TextSize};
use gpui::{AnyElement, CursorStyle, ElementId, FocusHandle, Hsla, Rgba};

use super::*;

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

    pub(crate) const fn control_size(self) -> ControlSize {
        match self {
            ButtonSize::Xs => ControlSize::Xs,
            ButtonSize::Sm => ControlSize::Sm,
            ButtonSize::Md => ControlSize::Md,
            ButtonSize::Lg => ControlSize::Lg,
            ButtonSize::Xl => ControlSize::Xl,
        }
    }

    pub(crate) const fn font_size(self) -> TextSize {
        match self {
            ButtonSize::Xs => TextSize::Xs,
            ButtonSize::Sm => TextSize::Sm,
            ButtonSize::Md => TextSize::Base,
            ButtonSize::Lg => TextSize::Md,
            ButtonSize::Xl => TextSize::Lg,
        }
    }

    pub(crate) const fn radius(self) -> Radius {
        match self {
            ButtonSize::Xs => Radius::Xs,
            ButtonSize::Sm => Radius::Sm,
            ButtonSize::Md => Radius::Md,
            ButtonSize::Lg => Radius::Lg,
            ButtonSize::Xl => Radius::Xl,
        }
    }

    pub(crate) const fn padding_steps(self) -> f32 {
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

pub(super) struct Resolved {
    pub(super) background: Hsla,
    pub(super) foreground: Hsla,
    pub(super) border: Hsla,
    pub(super) hover: Hsla,
    pub(super) active: Hsla,
    /// Foreground paired with `hover` (unchanged for opaque fills
    /// so solid-variant contrast is preserved; overlay-composited
    /// for translucent/transparent fills).
    pub(super) hover_foreground: Hsla,
    pub(super) active_foreground: Hsla,
    pub(super) gradient_from: Option<Hsla>,
}

pub(super) fn composite_over(foreground: Hsla, background: Hsla) -> Hsla {
    crate::colors::manipulate::mix(
        Rgba::from(background),
        Rgba::from(foreground),
        Rgba::from(foreground).a,
    )
    .into()
}

pub(super) fn resolve(theme: &Theme, variant: ButtonVariant) -> Resolved {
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
    // Translucent/transparent fills (Soft/Outline/Ghost/Link):
    // shift the foreground with the same overlay so text tracks
    // the lightened hover surface. Opaque fills keep their paired
    // foreground exactly (contrast-preserving).
    let hover_foreground = if background.a >= 0.99 {
        foreground
    } else {
        c.hover_over(foreground)
    };
    let active_foreground = if background.a >= 0.99 {
        foreground
    } else {
        c.pressed_over(foreground)
    };
    Resolved {
        background,
        foreground,
        border,
        hover: c.hover_over(effective_bg),
        active: c.pressed_over(effective_bg),
        hover_foreground,
        active_foreground,
        gradient_from,
    }
}

pub(super) const fn transparent() -> Hsla {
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
pub(super) struct CoreParams {
    pub(super) id: ElementId,
    pub(super) theme: Theme,
    pub(super) variant: ButtonVariant,
    pub(super) size: ButtonSize,
    pub(super) disabled: bool,
    pub(super) loading: bool,
    pub(super) loading_indicator: Option<AnyElement>,
    pub(super) full_width: bool,
    pub(super) join: Join,
    pub(super) group_orientation: GroupOrientation,
    pub(super) padding_steps_override: Option<f32>,
    pub(super) selected: bool,
    pub(super) leading: Option<AnyElement>,
    pub(super) main: AnyElement,
    pub(super) trailing: Option<AnyElement>,
    pub(super) focus_handle: Option<FocusHandle>,
    pub(super) cursor: Option<CursorStyle>,
    pub(super) style_override: ButtonStyleOverride,
    pub(super) customize: Option<CustomizeHandler>,
    pub(super) on_click: Option<ClickHandler>,
    pub(super) on_double_click: Option<ClickHandler>,
    pub(super) on_mouse_down: Option<MouseDownHandler>,
    pub(super) on_mouse_up: Option<MouseUpHandler>,
    pub(super) on_mouse_up_out: Option<MouseUpHandler>,
    pub(super) on_hover: Option<HoverHandler>,
    pub(super) on_focus: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_blur: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_mouse_enter: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_mouse_leave: Option<crate::components::focus_watcher::FocusHandler>,
    pub(super) on_key_down: Option<KeyDownHandler>,
    pub(super) on_key_up: Option<KeyUpHandler>,
    pub(super) on_mouse_move: Option<MouseMoveHandler>,
    pub(super) peer_id: Option<String>,
    pub(super) structure: ButtonStructure,
    pub(super) behavior: ButtonBehavior,
    pub(super) plain_style: Style,
    pub(super) radius_override: Option<crate::tokens::Radius>,
    pub(super) hover_plain_style: Style,
    pub(super) focus_plain_style: Style,
    pub(super) active_plain_style: Style,
}

/// Icon slot size for a button size (shared by the core renderer
/// and grouped segments such as the SplitButton chevron).
pub(super) fn button_icon_px(size: ButtonSize, tokens: &crate::tokens::Tokens) -> gpui::Pixels {
    tokens.icon_size(match size {
        ButtonSize::Xs => IconSize::Xs,
        ButtonSize::Sm => IconSize::Sm,
        ButtonSize::Md => IconSize::Md,
        ButtonSize::Lg | ButtonSize::Xl => IconSize::Lg,
    })
}
