//! Design tokens: the typed, customisable numeric foundation of PlainUI.
//!
//! Tokens are plain data with sensible defaults, never globals and never
//! constants you cannot change: every value lives on [`Tokens`] (or one of
//! its sub-structs) as a public field, so users create their own token set
//! by mutating a default instance, or by struct-update syntax:
//!
//! ```rust
//! use plainui::tokens::{Density, Tokens};
//!
//! let mut tokens = Tokens::default();
//! tokens.spacing_unit = 6.0; // wider default rhythm
//! let compact = Tokens {
//!     density: Density::Compact,
//!     ..Tokens::default()
//! };
//! assert!(tokens.spacing(2.0) > compact.spacing(2.0));
//! ```
//!
//! Lengths are GPUI [`Pixels`] (logical pixels). Token *ratios* (line
//! height, letter spacing) are unitless multipliers applied to a font
//! size at the call site. This module intentionally contains no
//! responsive engine, animation engine, or event logic — only values and
//! pure conversions future systems will consume.

use gpui::{BoxShadow, Corners, CursorStyle, FontWeight, Pixels, point, px};
use std::time::Duration;

/// Component density: scales spacing, control heights, font sizes,
/// radii, and icon sizes by [`Density::factor`] (E5). Border widths
/// deliberately stay unscaled on the 1px grid — fractional borders
/// would alias inconsistently across DPIs.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Density {
    /// Tighter spacing (`0.85×`) for data-dense interfaces.
    Compact,
    /// Default rhythm (`1.0×`).
    #[default]
    Comfortable,
    /// Relaxed rhythm (`1.18×`) for touch-friendly interfaces.
    Spacious,
    /// Caller-chosen multiplier (clamped to `0.5..=2.0` when applied).
    Custom(f32),
}

impl Density {
    /// Effective multiplier for spacing/control/font/radius/icon sizing.
    #[must_use]
    pub fn factor(self) -> f32 {
        match self {
            Density::Compact => 0.85,
            Density::Comfortable => 1.0,
            Density::Spacious => 1.18,
            Density::Custom(factor) => factor.clamp(0.5, 2.0),
        }
    }
}

/// Font-size step (`xs` … `3xl`). Defaults are in [`TypographyTokens`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TextSize {
    /// Extra-small text.
    Xs,
    /// Small text.
    Sm,
    /// Base (body) text.
    Base,
    /// Medium text.
    Md,
    /// Large text.
    Lg,
    /// Extra-large text.
    Xl,
    /// Double-extra-large text.
    TwoXl,
    /// Triple-extra-large text.
    ThreeXl,
}

/// Font weight step, mapping 1:1 onto GPUI [`FontWeight`] constants.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Weight {
    /// Thin (100).
    Thin,
    /// Extra light (200).
    ExtraLight,
    /// Light (300).
    Light,
    /// Normal (400).
    Normal,
    /// Medium (500).
    Medium,
    /// Semi-bold (600).
    SemiBold,
    /// Bold (700).
    Bold,
    /// Extra-bold (800).
    ExtraBold,
    /// Black (900).
    Black,
}

impl Weight {
    /// All weights, thinnest first.
    pub const ALL: [Weight; 9] = [
        Weight::Thin,
        Weight::ExtraLight,
        Weight::Light,
        Weight::Normal,
        Weight::Medium,
        Weight::SemiBold,
        Weight::Bold,
        Weight::ExtraBold,
        Weight::Black,
    ];

    /// Numeric CSS-style weight (`100..=900`).
    #[must_use]
    pub const fn numeric(self) -> u16 {
        match self {
            Weight::Thin => 100,
            Weight::ExtraLight => 200,
            Weight::Light => 300,
            Weight::Normal => 400,
            Weight::Medium => 500,
            Weight::SemiBold => 600,
            Weight::Bold => 700,
            Weight::ExtraBold => 800,
            Weight::Black => 900,
        }
    }

    /// GPUI font weight for this step.
    #[must_use]
    pub const fn to_gpui(self) -> FontWeight {
        match self {
            Weight::Thin => FontWeight::THIN,
            Weight::ExtraLight => FontWeight::EXTRA_LIGHT,
            Weight::Light => FontWeight::LIGHT,
            Weight::Normal => FontWeight::NORMAL,
            Weight::Medium => FontWeight::MEDIUM,
            Weight::SemiBold => FontWeight::SEMIBOLD,
            Weight::Bold => FontWeight::BOLD,
            Weight::ExtraBold => FontWeight::EXTRA_BOLD,
            Weight::Black => FontWeight::BLACK,
        }
    }
}

/// Line-height step, as a ratio of the font size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LineHeight {
    /// Tight leading for large display text.
    Tight,
    /// Snug leading for headings.
    Snug,
    /// Default body leading.
    Normal,
    /// Relaxed leading.
    Relaxed,
    /// Loose leading for long-form text.
    Loose,
}

/// Letter-spacing step, as an em fraction of the font size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum LetterSpacing {
    /// Tighter than normal (headings).
    Tight,
    /// Normal tracking.
    Normal,
    /// Wide tracking (labels).
    Wide,
    /// Wider tracking (overline labels).
    Wider,
}

/// Corner-radius step. `Full` is intended for pills/circles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Radius {
    /// Square corners.
    None,
    /// Extra-small radius.
    Xs,
    /// Small radius.
    Sm,
    /// Medium radius.
    Md,
    /// Large radius.
    Lg,
    /// Extra-large radius.
    Xl,
    /// Double-extra-large radius.
    TwoXl,
    /// Fully rounded (pill/circle).
    Full,
}

/// Border-width step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BorderWidth {
    /// No border.
    None,
    /// Hairline (one device pixel once rounded by the renderer).
    Hairline,
    /// Thin border.
    Thin,
    /// Medium border.
    Medium,
    /// Thick border / emphasis ring.
    Thick,
}

/// Shadow elevation level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ShadowLevel {
    /// No shadow.
    None,
    /// Extra-small shadow (subtle separation).
    Xs,
    /// Small shadow (cards at rest).
    Sm,
    /// Medium shadow (raised surfaces).
    Md,
    /// Large shadow (menus/popovers).
    Lg,
    /// Extra-large shadow (dialogs).
    Xl,
    /// Double-extra-large shadow (modals/toasts).
    TwoXl,
}

impl ShadowLevel {
    /// All levels, lowest first.
    pub const ALL: [ShadowLevel; 7] = [
        ShadowLevel::None,
        ShadowLevel::Xs,
        ShadowLevel::Sm,
        ShadowLevel::Md,
        ShadowLevel::Lg,
        ShadowLevel::Xl,
        ShadowLevel::TwoXl,
    ];
}

/// Predefined opacity role.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpacityRole {
    /// Disabled-content opacity.
    Disabled,
    /// Muted/de-emphasised content opacity.
    Muted,
    /// Scrim behind overlays (used as colour alpha, exposed here too).
    Overlay,
    /// Hover-state overlay alpha.
    HoverOverlay,
    /// Pressed-state overlay alpha.
    PressedOverlay,
}

/// Size step for controls (buttons, inputs).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ControlSize {
    /// Extra-small control.
    Xs,
    /// Small control.
    Sm,
    /// Default control.
    Md,
    /// Large control.
    Lg,
    /// Extra-large control.
    Xl,
}

/// Size step for icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum IconSize {
    /// Extra-small icon.
    Xs,
    /// Small icon.
    Sm,
    /// Default icon.
    Md,
    /// Large icon.
    Lg,
    /// Extra-large icon.
    Xl,
}

/// Animation-duration step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DurationToken {
    /// No motion (`0ms`).
    Instant,
    /// Micro-interactions (hovers, toggles).
    Fast,
    /// Default transitions.
    Normal,
    /// Larger movements (panels, dialogs).
    Slow,
    /// Slowest standard motion.
    Slower,
}

/// Animation-delay step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DelayToken {
    /// No delay.
    None,
    /// Short stagger delay.
    Short,
    /// Standard delay.
    Normal,
    /// Long delay.
    Long,
}

/// Easing curve step. Pure functions of normalised time; a future motion
/// engine consumes [`Easing::apply`] (or [`Easing::to_gpui_fn`] where a
/// GPUI easing closure is required).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Easing {
    /// Constant speed.
    Linear,
    /// Quadratic acceleration.
    QuadIn,
    /// Quadratic deceleration.
    QuadOut,
    /// Quadratic in-out.
    QuadInOut,
    /// Cubic in-out.
    CubicInOut,
    /// Quintic deceleration (soft landing).
    QuintOut,
}

impl Easing {
    /// Evaluate the curve at `t` (clamped to `0.0..=1.0`).
    #[must_use]
    pub fn apply(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Easing::Linear => t,
            Easing::QuadIn => t * t,
            Easing::QuadOut => 1.0 - (1.0 - t) * (1.0 - t),
            Easing::QuadInOut => {
                if t < 0.5 {
                    2.0 * t * t
                } else {
                    1.0 - ((-2.0 * t + 2.0).powi(2)) / 2.0
                }
            }
            Easing::CubicInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - ((-2.0 * t + 2.0).powi(3)) / 2.0
                }
            }
            Easing::QuintOut => 1.0 - (1.0 - t).powi(5),
        }
    }

    /// GPUI easing function pointer for animation APIs that accept one.
    #[must_use]
    pub fn to_gpui_fn(self) -> fn(f32) -> f32 {
        fn linear(t: f32) -> f32 {
            Easing::Linear.apply(t)
        }
        fn quad_in(t: f32) -> f32 {
            Easing::QuadIn.apply(t)
        }
        fn quad_out(t: f32) -> f32 {
            Easing::QuadOut.apply(t)
        }
        fn quad_in_out(t: f32) -> f32 {
            Easing::QuadInOut.apply(t)
        }
        fn cubic_in_out(t: f32) -> f32 {
            Easing::CubicInOut.apply(t)
        }
        fn quint_out(t: f32) -> f32 {
            Easing::QuintOut.apply(t)
        }
        match self {
            Easing::Linear => linear,
            Easing::QuadIn => quad_in,
            Easing::QuadOut => quad_out,
            Easing::QuadInOut => quad_in_out,
            Easing::CubicInOut => cubic_in_out,
            Easing::QuintOut => quint_out,
        }
    }
}

/// Window-width breakpoint (pure evaluation; no responsive engine here).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Breakpoint {
    /// Below the smallest breakpoint.
    Base,
    /// `sm` and up.
    Sm,
    /// `md` and up.
    Md,
    /// `lg` and up.
    Lg,
    /// `xl` and up.
    Xl,
    /// `2xl` and up.
    TwoXl,
}

/// Container/content max-width step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ContainerSize {
    /// Extra-small container.
    Xs,
    /// Small container.
    Sm,
    /// Medium container.
    Md,
    /// Large container.
    Lg,
    /// Extra-large container.
    Xl,
    /// Double-extra-large container.
    TwoXl,
    /// Triple-extra-large container.
    ThreeXl,
}

/// Cursor role, mapping faithfully onto GPUI [`CursorStyle`].
///
/// GPUI has no dedicated "wait/busy" cursor variant in its
/// inspected enum, so no `Wait` role is offered rather than faking one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CursorToken {
    /// Platform default arrow.
    Default,
    /// Clickable pointer (pointing hand).
    Pointer,
    /// Text caret (I-beam).
    Text,
    /// Grabbable surface (open hand).
    Grab,
    /// Actively grabbing/dragging (closed hand).
    Grabbing,
    /// Movable element (closed hand, matching GPUI's `cursor_move`).
    Move,
    /// Crosshair.
    Crosshair,
    /// Operation not allowed.
    NotAllowed,
    /// Horizontal resize.
    ResizeHorizontal,
    /// Vertical resize.
    ResizeVertical,
    /// Diagonal resize (`nwse`).
    ResizeDiagonal,
    /// Horizontal column resize.
    ResizeColumn,
}

impl CursorToken {
    /// GPUI cursor style for this role.
    #[must_use]
    pub const fn to_gpui(self) -> CursorStyle {
        match self {
            CursorToken::Default => CursorStyle::Arrow,
            CursorToken::Pointer => CursorStyle::PointingHand,
            CursorToken::Text => CursorStyle::IBeam,
            CursorToken::Grab => CursorStyle::OpenHand,
            CursorToken::Grabbing | CursorToken::Move => CursorStyle::ClosedHand,
            CursorToken::Crosshair => CursorStyle::Crosshair,
            CursorToken::NotAllowed => CursorStyle::OperationNotAllowed,
            CursorToken::ResizeHorizontal => CursorStyle::ResizeLeftRight,
            CursorToken::ResizeVertical => CursorStyle::ResizeUpDown,
            CursorToken::ResizeDiagonal => CursorStyle::ResizeUpLeftDownRight,
            CursorToken::ResizeColumn => CursorStyle::ResizeColumn,
        }
    }
}

/// Layering level for application stacking decisions.
///
/// GPUI paints in element-tree order (with deferred elements composited
/// explicitly by the application); there is no CSS-style `z-index`
/// property. `Layer` is therefore a *convention token*: it gives teams a
/// shared, ordered vocabulary for deciding paint/composition order, it
/// does not change GPUI rendering by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Layer {
    /// Normal document flow.
    Base,
    /// Slightly raised surfaces.
    Raised,
    /// Sticky headers/toolbars.
    Sticky,
    /// Dropdowns and menus.
    Dropdown,
    /// Modal scrims and dialogs.
    Overlay,
    /// Modal dialogs (above their scrim).
    Modal,
    /// Popovers anchored to content.
    Popover,
    /// Tooltips.
    Tooltip,
    /// Toasts/notifications (topmost transient layer).
    Toast,
}

impl Layer {
    /// Conventional ordering value (higher paints later).
    #[must_use]
    pub const fn value(self) -> i32 {
        match self {
            Layer::Base => 0,
            Layer::Raised => 10,
            Layer::Sticky => 20,
            Layer::Dropdown => 30,
            Layer::Overlay => 40,
            Layer::Modal => 50,
            Layer::Popover => 60,
            Layer::Tooltip => 70,
            Layer::Toast => 80,
        }
    }
}

/// One shadow's geometric parameters (colour comes from the theme).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowSpec {
    /// Vertical offset in px (positive moves the shadow down).
    pub offset_y: f32,
    /// Blur radius in px.
    pub blur_radius: f32,
    /// Spread radius in px.
    pub spread_radius: f32,
}

/// Shadow token preset (all levels, customisable fields).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShadowTokens {
    /// Extra-small shadow.
    pub xs: ShadowSpec,
    /// Small shadow.
    pub sm: ShadowSpec,
    /// Medium shadow.
    pub md: ShadowSpec,
    /// Large shadow.
    pub lg: ShadowSpec,
    /// Extra-large shadow.
    pub xl: ShadowSpec,
    /// Double-extra-large shadow.
    pub two_xl: ShadowSpec,
}

impl Default for ShadowTokens {
    fn default() -> ShadowTokens {
        ShadowTokens {
            xs: ShadowSpec {
                offset_y: 1.0,
                blur_radius: 2.0,
                spread_radius: 0.0,
            },
            // Widened from offset 1 / blur 3 (E9): Xs is offset 1 /
            // blur 2, so Sm now separates by 1px of offset and 2px of
            // blur and the two levels are distinguishable side by side.
            sm: ShadowSpec {
                offset_y: 2.0,
                blur_radius: 4.0,
                spread_radius: 0.0,
            },
            md: ShadowSpec {
                offset_y: 4.0,
                blur_radius: 12.0,
                spread_radius: -2.0,
            },
            lg: ShadowSpec {
                offset_y: 8.0,
                blur_radius: 24.0,
                spread_radius: -4.0,
            },
            xl: ShadowSpec {
                offset_y: 16.0,
                blur_radius: 40.0,
                spread_radius: -8.0,
            },
            two_xl: ShadowSpec {
                offset_y: 24.0,
                blur_radius: 64.0,
                spread_radius: -12.0,
            },
        }
    }
}

/// Optical parameters of one surface-elevation level (see
/// [`crate::glass::Elevation`]). The scales multiply the level's base
/// glass preset; they are starting values for visual calibration.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElevationSpec {
    /// Shadow token drawn under the surface.
    pub shadow: ShadowLevel,
    /// Multiplier for the backdrop blur radius.
    pub blur_scale: f32,
    /// Multiplier for the edge light (Fresnel, specular, sheen).
    pub edge_light_scale: f32,
    /// Multiplier for the tint alpha (result clamped to `0.0..=1.0`).
    pub tint_scale: f32,
}

/// Surface-elevation tokens, one [`ElevationSpec`] per level, lowest
/// first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElevationTokens {
    /// Dock / taskbar body: the lowest glass surface.
    pub dock: ElevationSpec,
    /// Cards and fixed panels.
    pub raised: ElevationSpec,
    /// Flyouts and menus.
    pub flyout: ElevationSpec,
    /// Widget and settings panels that stay open.
    pub panel: ElevationSpec,
    /// Dialogs.
    pub modal: ElevationSpec,
}

impl Default for ElevationTokens {
    fn default() -> ElevationTokens {
        const fn spec(
            shadow: ShadowLevel,
            blur_scale: f32,
            edge_light_scale: f32,
            tint_scale: f32,
        ) -> ElevationSpec {
            ElevationSpec {
                shadow,
                blur_scale,
                edge_light_scale,
                tint_scale,
            }
        }
        ElevationTokens {
            // The dock sits on the desktop: least blur, softest rim.
            dock: spec(ShadowLevel::Sm, 0.75, 0.8, 1.0),
            raised: spec(ShadowLevel::Md, 1.0, 1.0, 1.0),
            flyout: spec(ShadowLevel::Lg, 1.15, 1.1, 1.15),
            // Acrylic already carries the heavy tint.
            panel: spec(ShadowLevel::Xl, 1.0, 1.0, 1.0),
            // Frosted with a denser tint than the panel's acrylic
            // (0.35 x 1.7 > 0.55), so the tint keeps rising per level.
            modal: spec(ShadowLevel::TwoXl, 1.35, 1.25, 1.7),
        }
    }
}

/// Typography token values (sizes in px, ratios unitless).
#[derive(Clone, Debug, PartialEq)]
pub struct TypographyTokens {
    /// Font family name, or `None` to keep GPUI's platform default.
    pub font_family: Option<gpui::SharedString>,
    /// Extra-small font size (px).
    pub size_xs: f32,
    /// Small font size (px).
    pub size_sm: f32,
    /// Base font size (px).
    pub size_base: f32,
    /// Medium font size (px).
    pub size_md: f32,
    /// Large font size (px).
    pub size_lg: f32,
    /// Extra-large font size (px).
    pub size_xl: f32,
    /// Double-extra-large font size (px).
    pub size_2xl: f32,
    /// Triple-extra-large font size (px).
    pub size_3xl: f32,
    /// Tight line-height ratio.
    pub line_height_tight: f32,
    /// Snug line-height ratio.
    pub line_height_snug: f32,
    /// Normal line-height ratio.
    pub line_height_normal: f32,
    /// Relaxed line-height ratio.
    pub line_height_relaxed: f32,
    /// Loose line-height ratio.
    pub line_height_loose: f32,
    /// Tight letter-spacing (em).
    pub letter_spacing_tight: f32,
    /// Normal letter-spacing (em).
    pub letter_spacing_normal: f32,
    /// Wide letter-spacing (em).
    pub letter_spacing_wide: f32,
    /// Wider letter-spacing (em).
    pub letter_spacing_wider: f32,
    /// Extra word spacing (logical px; default 0).
    pub word_spacing: f32,
    /// Ordered fallback font families (`None` = GPUI platform
    /// fallback only).
    pub font_fallbacks: Option<Vec<gpui::SharedString>>,
}

impl Default for TypographyTokens {
    fn default() -> TypographyTokens {
        TypographyTokens {
            font_family: None,
            size_xs: 11.0,
            size_sm: 12.0,
            size_base: 14.0,
            size_md: 16.0,
            size_lg: 18.0,
            size_xl: 20.0,
            size_2xl: 24.0,
            size_3xl: 30.0,
            line_height_tight: 1.1,
            line_height_snug: 1.25,
            line_height_normal: 1.5,
            line_height_relaxed: 1.65,
            line_height_loose: 1.9,
            letter_spacing_tight: -0.02,
            letter_spacing_normal: 0.0,
            letter_spacing_wide: 0.025,
            letter_spacing_wider: 0.05,
            word_spacing: 0.0,
            font_fallbacks: None,
        }
    }
}

/// Breakpoint widths in logical px (min-width semantics).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Breakpoints {
    /// `sm` min-width (px).
    pub sm: f32,
    /// `md` min-width (px).
    pub md: f32,
    /// `lg` min-width (px).
    pub lg: f32,
    /// `xl` min-width (px).
    pub xl: f32,
    /// `2xl` min-width (px).
    pub two_xl: f32,
}

impl Default for Breakpoints {
    fn default() -> Breakpoints {
        Breakpoints {
            sm: 640.0,
            md: 768.0,
            lg: 1024.0,
            xl: 1280.0,
            two_xl: 1536.0,
        }
    }
}

impl Breakpoints {
    /// Largest breakpoint whose min-width is `<= width_px`.
    #[must_use]
    pub fn for_width(&self, width_px: f32) -> Breakpoint {
        if width_px >= self.two_xl {
            Breakpoint::TwoXl
        } else if width_px >= self.xl {
            Breakpoint::Xl
        } else if width_px >= self.lg {
            Breakpoint::Lg
        } else if width_px >= self.md {
            Breakpoint::Md
        } else if width_px >= self.sm {
            Breakpoint::Sm
        } else {
            Breakpoint::Base
        }
    }
}

/// Container/content max-widths in logical px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContainerSizes {
    /// Extra-small container width.
    pub xs: f32,
    /// Small container width.
    pub sm: f32,
    /// Medium container width.
    pub md: f32,
    /// Large container width.
    pub lg: f32,
    /// Extra-large container width.
    pub xl: f32,
    /// Double-extra-large container width.
    pub two_xl: f32,
    /// Triple-extra-large container width.
    pub three_xl: f32,
}

impl Default for ContainerSizes {
    fn default() -> ContainerSizes {
        ContainerSizes {
            xs: 320.0,
            sm: 384.0,
            md: 512.0,
            lg: 768.0,
            xl: 1024.0,
            two_xl: 1280.0,
            three_xl: 1536.0,
        }
    }
}

/// The complete PlainUI token set.
///
/// All fields are public and mutable; [`Tokens::default`] provides the
/// built-in values. Colours deliberately live in
/// [`crate::semantic::SemanticColors`] (theme layer), so this struct
/// stays copy-friendly except for the optional font family.
#[derive(Clone, Debug, PartialEq)]
pub struct Tokens {
    /// Component density.
    pub density: Density,
    /// Spacing unit in px: `spacing(n)` is `n` units (density-adjusted).
    pub spacing_unit: f32,
    /// Typography tokens.
    pub typography: TypographyTokens,
    /// Corner-radius values (px) by step (`full` uses a large sentinel).
    pub radius_none: f32,
    /// Extra-small radius (px).
    pub radius_xs: f32,
    /// Small radius (px).
    pub radius_sm: f32,
    /// Medium radius (px).
    pub radius_md: f32,
    /// Large radius (px).
    pub radius_lg: f32,
    /// Extra-large radius (px).
    pub radius_xl: f32,
    /// Double-extra-large radius (px).
    pub radius_2xl: f32,
    /// Border width: none (px).
    pub border_none: f32,
    /// Border width: hairline (px).
    pub border_hairline: f32,
    /// Border width: thin (px).
    pub border_thin: f32,
    /// Border width: medium (px).
    pub border_medium: f32,
    /// Border width: thick (px).
    pub border_thick: f32,
    /// Shadow presets by level.
    pub shadows: ShadowTokens,
    /// Surface-elevation levels.
    pub elevations: ElevationTokens,
    /// Icon size: extra-small (px).
    pub icon_xs: f32,
    /// Icon size: small (px).
    pub icon_sm: f32,
    /// Icon size: default (px).
    pub icon_md: f32,
    /// Icon size: large (px).
    pub icon_lg: f32,
    /// Icon size: extra-large (px).
    pub icon_xl: f32,
    /// Control height: extra-small (px, before density scaling).
    pub control_xs: f32,
    /// Control height: small (px, before density scaling).
    pub control_sm: f32,
    /// Control height: default (px, before density scaling).
    pub control_md: f32,
    /// Control height: large (px, before density scaling).
    pub control_lg: f32,
    /// Control height: extra-large (px, before density scaling).
    pub control_xl: f32,
    /// Opacity: disabled content.
    pub opacity_disabled: f32,
    /// Opacity: muted content.
    pub opacity_muted: f32,
    /// Opacity: overlay scrim. Defaults mirror the *light* semantic
    /// alphas (`hover` 0.06, `pressed` 0.12, overlay 0.45 — E16); the
    /// dark semantic alphas differ by mode (hover 0.08, pressed 0.16,
    /// overlay 0.6) and theme construction is the mode-aware source —
    /// components that need mode-accurate state overlays should use
    /// the `SemanticColors` roles, not these polarity-neutral tokens.
    pub opacity_overlay: f32,
    /// Opacity: hover overlay.
    pub opacity_hover_overlay: f32,
    /// Opacity: pressed overlay.
    pub opacity_pressed_overlay: f32,
    /// Animation duration: instant.
    pub duration_instant_ms: u64,
    /// Animation duration: fast.
    pub duration_fast_ms: u64,
    /// Animation duration: normal.
    pub duration_normal_ms: u64,
    /// Animation duration: slow.
    pub duration_slow_ms: u64,
    /// Animation duration: slower.
    pub duration_slower_ms: u64,
    /// Animation delay: none.
    pub delay_none_ms: u64,
    /// Animation delay: short.
    pub delay_short_ms: u64,
    /// Animation delay: normal.
    pub delay_normal_ms: u64,
    /// Animation delay: long.
    pub delay_long_ms: u64,
    /// Default easing curve for components.
    pub default_easing: Easing,
    /// Window breakpoints.
    pub breakpoints: Breakpoints,
    /// Container sizes.
    pub containers: ContainerSizes,
}

impl Default for Tokens {
    fn default() -> Tokens {
        Tokens {
            density: Density::Comfortable,
            spacing_unit: 4.0,
            typography: TypographyTokens::default(),
            radius_none: 0.0,
            radius_xs: 2.0,
            radius_sm: 4.0,
            radius_md: 6.0,
            radius_lg: 8.0,
            radius_xl: 12.0,
            radius_2xl: 16.0,
            border_none: 0.0,
            border_hairline: 0.5,
            border_thin: 1.0,
            border_medium: 2.0,
            border_thick: 4.0,
            shadows: ShadowTokens::default(),
            elevations: ElevationTokens::default(),
            icon_xs: 12.0,
            icon_sm: 16.0,
            icon_md: 20.0,
            icon_lg: 24.0,
            icon_xl: 32.0,
            control_xs: 24.0,
            control_sm: 28.0,
            control_md: 36.0,
            control_lg: 44.0,
            control_xl: 52.0,
            opacity_disabled: 0.45,
            opacity_muted: 0.65,
            opacity_overlay: 0.45,
            opacity_hover_overlay: 0.06,
            opacity_pressed_overlay: 0.12,
            duration_instant_ms: 0,
            duration_fast_ms: 80,
            duration_normal_ms: 160,
            duration_slow_ms: 280,
            duration_slower_ms: 420,
            delay_none_ms: 0,
            delay_short_ms: 50,
            delay_normal_ms: 120,
            delay_long_ms: 240,
            default_easing: Easing::CubicInOut,
            breakpoints: Breakpoints::default(),
            containers: ContainerSizes::default(),
        }
    }
}

impl Tokens {
    /// `steps` spacing units (density-adjusted), clamped at zero.
    #[must_use]
    pub fn spacing(&self, steps: f32) -> Pixels {
        px((self.spacing_unit * self.density.factor() * steps).max(0.0))
    }

    /// Font size for a [`TextSize`] step (density-adjusted by the
    /// full [`Density::factor`]; the built-in presets are mild —
    /// 0.85×/1.0×/1.18× — so type tracks spacing/control growth).
    #[must_use]
    pub fn font_size(&self, size: TextSize) -> Pixels {
        let t = &self.typography;
        let base = match size {
            TextSize::Xs => t.size_xs,
            TextSize::Sm => t.size_sm,
            TextSize::Base => t.size_base,
            TextSize::Md => t.size_md,
            TextSize::Lg => t.size_lg,
            TextSize::Xl => t.size_xl,
            TextSize::TwoXl => t.size_2xl,
            TextSize::ThreeXl => t.size_3xl,
        };
        px((base * self.density.factor()).max(0.0))
    }

    /// Line-height ratio for a [`LineHeight`] step.
    #[must_use]
    pub fn line_height_ratio(&self, line_height: LineHeight) -> f32 {
        let t = &self.typography;
        match line_height {
            LineHeight::Tight => t.line_height_tight,
            LineHeight::Snug => t.line_height_snug,
            LineHeight::Normal => t.line_height_normal,
            LineHeight::Relaxed => t.line_height_relaxed,
            LineHeight::Loose => t.line_height_loose,
        }
    }

    /// Absolute line height (`ratio × font size`) in px.
    #[must_use]
    pub fn line_height(&self, line_height: LineHeight, size: TextSize) -> Pixels {
        px(self.line_height_ratio(line_height) * f32::from(self.font_size(size)))
    }

    /// Letter-spacing in em for a [`LetterSpacing`] step.
    #[must_use]
    pub fn letter_spacing_em(&self, spacing: LetterSpacing) -> f32 {
        let t = &self.typography;
        match spacing {
            LetterSpacing::Tight => t.letter_spacing_tight,
            LetterSpacing::Normal => t.letter_spacing_normal,
            LetterSpacing::Wide => t.letter_spacing_wide,
            LetterSpacing::Wider => t.letter_spacing_wider,
        }
    }

    /// Absolute letter-spacing (`em × font size`) in px.
    ///
    /// Note: GPUI's `Styled` API has no letter-spacing setter in the
    /// inspected source, so this is a token value for future text
    /// rendering paths rather than something styling helpers apply today.
    #[must_use]
    pub fn letter_spacing(&self, spacing: LetterSpacing, size: TextSize) -> Pixels {
        px(self.letter_spacing_em(spacing) * f32::from(self.font_size(size)))
    }

    /// Corner radius in px for a [`Radius`] step (density-adjusted
    /// by the full [`Density::factor`], already clamped to
    /// `0.5..=2.0`; `None` stays square and the `Full` sentinel is
    /// unscaled).
    #[must_use]
    pub fn radius(&self, radius: Radius) -> Pixels {
        let factor = self.density.factor();
        px(match radius {
            Radius::None => self.radius_none,
            Radius::Xs => (self.radius_xs * factor).max(0.0),
            Radius::Sm => (self.radius_sm * factor).max(0.0),
            Radius::Md => (self.radius_md * factor).max(0.0),
            Radius::Lg => (self.radius_lg * factor).max(0.0),
            Radius::Xl => (self.radius_xl * factor).max(0.0),
            Radius::TwoXl => (self.radius_2xl * factor).max(0.0),
            // Large sentinel: GPUI clamps radii to the element bounds.
            Radius::Full => 9999.0,
        })
    }

    /// Uniform [`Corners`] for use with GPUI styles.
    #[must_use]
    pub fn radius_corners(&self, radius: Radius) -> Corners<Pixels> {
        let value = self.radius(radius);
        Corners {
            top_left: value,
            top_right: value,
            bottom_right: value,
            bottom_left: value,
        }
    }

    /// Border width in px for a [`BorderWidth`] step. Deliberately
    /// *not* density-scaled (E5): widths stay on the 1px grid so
    /// hairlines/thin borders render identically at every density.
    #[must_use]
    pub fn border_width(&self, width: BorderWidth) -> Pixels {
        px(match width {
            BorderWidth::None => self.border_none,
            BorderWidth::Hairline => self.border_hairline,
            BorderWidth::Thin => self.border_thin,
            BorderWidth::Medium => self.border_medium,
            BorderWidth::Thick => self.border_thick,
        })
    }

    /// GPUI box shadows for a [`ShadowLevel`] using `color` (alpha is
    /// taken from the colour as supplied by the theme).
    #[must_use]
    pub fn shadow(&self, level: ShadowLevel, color: gpui::Hsla) -> Vec<BoxShadow> {
        let spec = match level {
            ShadowLevel::None => return Vec::new(),
            ShadowLevel::Xs => &self.shadows.xs,
            ShadowLevel::Sm => &self.shadows.sm,
            ShadowLevel::Md => &self.shadows.md,
            ShadowLevel::Lg => &self.shadows.lg,
            ShadowLevel::Xl => &self.shadows.xl,
            ShadowLevel::TwoXl => &self.shadows.two_xl,
        };
        vec![BoxShadow {
            color,
            offset: point(px(0.0), px(spec.offset_y)),
            blur_radius: px(spec.blur_radius),
            spread_radius: px(spec.spread_radius),
            inset: false,
        }]
    }

    /// Icon size in px for an [`IconSize`] step (density-adjusted
    /// by the full [`Density::factor`], clamped to `0.5..=2.0`).
    #[must_use]
    pub fn icon_size(&self, size: IconSize) -> Pixels {
        let factor = self.density.factor();
        px(match size {
            IconSize::Xs => (self.icon_xs * factor).max(0.0),
            IconSize::Sm => (self.icon_sm * factor).max(0.0),
            IconSize::Md => (self.icon_md * factor).max(0.0),
            IconSize::Lg => (self.icon_lg * factor).max(0.0),
            IconSize::Xl => (self.icon_xl * factor).max(0.0),
        })
    }

    /// Control height in px for a [`ControlSize`] (density-adjusted).
    #[must_use]
    pub fn control_height(&self, size: ControlSize) -> Pixels {
        let base = match size {
            ControlSize::Xs => self.control_xs,
            ControlSize::Sm => self.control_sm,
            ControlSize::Md => self.control_md,
            ControlSize::Lg => self.control_lg,
            ControlSize::Xl => self.control_xl,
        };
        px((base * self.density.factor()).max(0.0))
    }

    /// Opacity value for an [`OpacityRole`].
    #[must_use]
    pub fn opacity(&self, role: OpacityRole) -> f32 {
        match role {
            OpacityRole::Disabled => self.opacity_disabled,
            OpacityRole::Muted => self.opacity_muted,
            OpacityRole::Overlay => self.opacity_overlay,
            OpacityRole::HoverOverlay => self.opacity_hover_overlay,
            OpacityRole::PressedOverlay => self.opacity_pressed_overlay,
        }
    }

    /// Duration for a [`DurationToken`].
    #[must_use]
    pub fn duration(&self, token: DurationToken) -> Duration {
        Duration::from_millis(match token {
            DurationToken::Instant => self.duration_instant_ms,
            DurationToken::Fast => self.duration_fast_ms,
            DurationToken::Normal => self.duration_normal_ms,
            DurationToken::Slow => self.duration_slow_ms,
            DurationToken::Slower => self.duration_slower_ms,
        })
    }

    /// Delay for a [`DelayToken`].
    #[must_use]
    pub fn delay(&self, token: DelayToken) -> Duration {
        Duration::from_millis(match token {
            DelayToken::None => self.delay_none_ms,
            DelayToken::Short => self.delay_short_ms,
            DelayToken::Normal => self.delay_normal_ms,
            DelayToken::Long => self.delay_long_ms,
        })
    }

    /// Container width in px for a [`ContainerSize`].
    #[must_use]
    pub fn container_width(&self, size: ContainerSize) -> Pixels {
        let c = &self.containers;
        px(match size {
            ContainerSize::Xs => c.xs,
            ContainerSize::Sm => c.sm,
            ContainerSize::Md => c.md,
            ContainerSize::Lg => c.lg,
            ContainerSize::Xl => c.xl,
            ContainerSize::TwoXl => c.two_xl,
            ContainerSize::ThreeXl => c.three_xl,
        })
    }
}

#[cfg(test)]
#[allow(clippy::float_cmp)]
mod tests {
    use super::*;
    use gpui::hsla;

    #[test]
    fn defaults_are_sane_and_ordered() {
        let tokens = Tokens::default();
        assert_eq!(tokens.spacing(1.0), px(4.0));
        assert_eq!(tokens.spacing(0.5), px(2.0));
        assert_eq!(tokens.spacing(-3.0), px(0.0));
        assert!(tokens.font_size(TextSize::Xs) < tokens.font_size(TextSize::Base));
        assert!(tokens.font_size(TextSize::Base) < tokens.font_size(TextSize::ThreeXl));
        assert_eq!(
            tokens.line_height(LineHeight::Normal, TextSize::Base),
            px(21.0)
        );
        assert_eq!(tokens.radius(Radius::Md), px(6.0));
        assert_eq!(tokens.radius_corners(Radius::Lg).top_left, px(8.0));
        assert_eq!(tokens.border_width(BorderWidth::Thin), px(1.0));
        assert_eq!(tokens.icon_size(IconSize::Md), px(20.0));
        assert_eq!(tokens.control_height(ControlSize::Md), px(36.0));
    }

    #[test]
    fn density_scales_spacing_and_controls() {
        let compact = Tokens {
            density: Density::Compact,
            ..Tokens::default()
        };
        let comfortable = Tokens::default();
        assert!(compact.spacing(4.0) < comfortable.spacing(4.0));
        assert!(
            compact.control_height(ControlSize::Md) < comfortable.control_height(ControlSize::Md)
        );
        assert_eq!(Density::Custom(99.0).factor(), 2.0);
        assert_eq!(Density::Custom(0.0).factor(), 0.5);
    }

    #[test]
    fn shadows_follow_levels() {
        let tokens = Tokens::default();
        let colour = hsla(0.0, 0.0, 0.0, 0.2);
        assert_eq!(
            tokens.shadow(ShadowLevel::None, colour),
            [] as [gpui::BoxShadow; 0]
        );
        let sm = tokens.shadow(ShadowLevel::Sm, colour)[0].clone();
        let xl = tokens.shadow(ShadowLevel::Xl, colour)[0].clone();
        assert!(xl.blur_radius > sm.blur_radius);
        assert!(xl.offset.y > sm.offset.y);
        assert_eq!(ShadowLevel::ALL.len(), 7);
    }

    #[test]
    fn breakpoints_evaluate_by_width() {
        let bp = Breakpoints::default();
        assert_eq!(bp.for_width(320.0), Breakpoint::Base);
        assert_eq!(bp.for_width(640.0), Breakpoint::Sm);
        assert_eq!(bp.for_width(1023.0), Breakpoint::Md);
        assert_eq!(bp.for_width(1024.0), Breakpoint::Lg);
        assert_eq!(bp.for_width(5000.0), Breakpoint::TwoXl);
    }

    #[test]
    fn easing_endpoints_and_monotonicity() {
        for easing in [
            Easing::Linear,
            Easing::QuadIn,
            Easing::QuadOut,
            Easing::QuadInOut,
            Easing::CubicInOut,
            Easing::QuintOut,
        ] {
            assert_eq!(easing.apply(0.0), 0.0);
            assert_eq!(easing.apply(1.0), 1.0);
            let mut previous = easing.apply(0.0);
            for step in 1..=20_u8 {
                let value = easing.apply(f32::from(step) / 20.0);
                assert!(value >= previous, "{easing:?} not monotonic at {step}");
                previous = value;
            }
            // Function-pointer form agrees with apply().
            assert_eq!(easing.to_gpui_fn()(0.5), easing.apply(0.5));
        }
        assert_eq!(Easing::Linear.apply(2.0), 1.0);
    }

    #[test]
    fn cursor_and_layer_tokens_map_sensibly() {
        assert_eq!(CursorToken::Pointer.to_gpui(), CursorStyle::PointingHand);
        assert_eq!(CursorToken::Text.to_gpui(), CursorStyle::IBeam);
        assert_eq!(
            CursorToken::NotAllowed.to_gpui(),
            CursorStyle::OperationNotAllowed
        );
        assert!(Layer::Toast.value() > Layer::Base.value());
        assert!(Layer::Modal.value() > Layer::Overlay.value());
    }

    #[test]
    fn durations_and_delays() {
        let tokens = Tokens::default();
        assert_eq!(tokens.duration(DurationToken::Instant), Duration::ZERO);
        assert_eq!(
            tokens.duration(DurationToken::Normal),
            Duration::from_millis(160)
        );
        assert_eq!(tokens.delay(DelayToken::Long), Duration::from_millis(240));
        assert_eq!(tokens.opacity(OpacityRole::Disabled), 0.45);
        assert_eq!(tokens.container_width(ContainerSize::Md), px(512.0));
    }

    #[test]
    fn weight_mapping() {
        assert_eq!(Weight::Bold.numeric(), 700);
        assert_eq!(Weight::Bold.to_gpui(), FontWeight::BOLD);
        assert_eq!(Weight::ALL.len(), 9);
    }
}
