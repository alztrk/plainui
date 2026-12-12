//! Spinner: animated loading indicators.
//!
//! Implemented as a small custom GPUI [`Element`] driven by GPUI's
//! `with_animation`. It schedules frames only while animating; a zero
//! duration renders a static indicator (reduced-motion friendly) and
//! schedules nothing.

use crate::style::{Style as PlainStyle, StyleColor, StyleProps};
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{DurationToken, IconSize};
use gpui::{
    Animation, AnimationExt, AnyElement, App, Bounds, Element, ElementId, GlobalElementId, Hsla,
    InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels, Point, Style, Window, div,
    point, px,
};
use std::time::Duration;

/// Geometry and motion of the loading indicator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpinnerVariant {
    /// Eight radial spokes.
    #[default]
    Spokes,
    /// Three dots that pulse in sequence.
    Dots,
    /// Five bars with a travelling height wave.
    Bars,
}

/// Reusable spinner configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
/// Rotating loading spinner.
pub struct SpinnerConfig {
    /// Size in logical px.
    pub size_px: Option<f32>,
    /// Rotation duration in milliseconds.
    pub duration_ms: Option<u64>,
    /// Colour reference.
    pub color: Option<StyleColor>,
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
    /// Custom visual variant style (merged under explicit styles).
    pub custom_variant: Option<crate::style::Style>,
}

impl SpinnerConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> SpinnerConfig {
        SpinnerConfig {
            size_px: None,
            duration_ms: None,
            color: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set size_px.
    #[must_use]
    pub const fn size_px(mut self, value: f32) -> SpinnerConfig {
        self.size_px = Some(value);
        self
    }

    /// Set duration_ms.
    #[must_use]
    pub const fn duration_ms(mut self, value: u64) -> SpinnerConfig {
        self.duration_ms = Some(value);
        self
    }

    /// Set color.
    #[must_use]
    pub const fn color(mut self, value: StyleColor) -> SpinnerConfig {
        self.color = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> Self {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> Self {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> Self {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> Self {
        self.effect = Some(Box::new(effect));
        self
    }
}
/// Rotating loading spinner.
#[derive(Clone, Debug)]
pub struct Spinner {
    variant: SpinnerVariant,
    id: ElementId,
    theme: Option<Theme>,
    size: Option<Pixels>,
    color: Option<Hsla>,
    duration: Duration,
    styles: StyleProps,
    color_style: Option<StyleColor>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl Spinner {
    /// New spinner. `id` must be unique among animated siblings (it keys
    /// the animation state, as in GPUI's own animated elements).
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> Spinner {
        let spinner = Spinner {
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Status,
            ),
            color_style: None,
            id: id.into(),
            theme: None,
            size: None,
            color: None,
            duration: Duration::from_millis(700),
            variant: SpinnerVariant::Spokes,
            motion: None,
            effect: None,
        };
        spinner.config((*crate::config::current().spinner).clone())
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: PlainStyle) -> Spinner {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: PlainStyle) -> Spinner {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: PlainStyle) -> Spinner {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: PlainStyle) -> Spinner {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> Spinner {
        self.styles.hover = build(PlainStyle::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> Spinner {
        self.styles.focus = build(PlainStyle::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> Spinner {
        self.styles.active = build(PlainStyle::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(PlainStyle) -> PlainStyle) -> Spinner {
        self.styles.disabled = build(PlainStyle::new());
        self
    }

    /// Apply a reusable [`SpinnerConfig`]: only set fields are applied;
    /// later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: SpinnerConfig) -> Spinner {
        if let Some(v) = config.size_px {
            self.size = Some(px(v));
        }
        if let Some(v) = config.duration_ms {
            self.duration = std::time::Duration::from_millis(v);
        }
        if let Some(v) = config.color {
            self.color_style = Some(v);
        }
        self.styles = self.styles.merge(config.styles);
        self.accessibility.merge_config(&config.accessibility);
        if let Some(custom) = config.custom_variant {
            self.styles.style = custom.merge(self.styles.style);
        }
        if let Some(motion) = config.motion {
            self.motion = Some((motion, config.motion_trigger));
        }
        if let Some(effect) = config.effect {
            self.effect = Some(*effect);
        }
        self
    }
    /// Theme supplying default size/colour (icon `md` size and the
    /// primary colour unless overridden).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Spinner {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Spinner {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Spinner {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Spinner {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Spinner {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> Spinner {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Explicit diameter in px.
    #[must_use]
    pub fn size(mut self, size: Pixels) -> Spinner {
        self.size = Some(size);
        self
    }

    /// Explicit colour (defaults to the theme's primary).
    #[must_use]
    pub fn color(mut self, color: Hsla) -> Spinner {
        self.color = Some(color);
        self
    }

    /// Rotation period. `Duration::ZERO` renders a static spinner and
    /// schedules no animation frames.
    #[must_use]
    pub fn duration(mut self, duration: Duration) -> Spinner {
        self.duration = duration;
        self
    }

    /// Select a loading indicator design.
    #[must_use]
    pub fn variant(mut self, variant: SpinnerVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Rotation period from a duration token of the current theme.
    #[must_use]
    pub fn duration_token(mut self, token: DurationToken) -> Spinner {
        self.duration = resolve_theme(self.theme.clone()).tokens.duration(token);
        self
    }

    /// Build with an explicit element id (used by Button's loading slot).
    pub(crate) fn with_element_id(id: ElementId) -> Spinner {
        Spinner::new(id)
    }

    fn size_px(&self) -> Pixels {
        self.size.unwrap_or_else(|| {
            resolve_theme(self.theme.clone())
                .tokens
                .icon_size(IconSize::Md)
        })
    }

    fn color_hsla(&self) -> Hsla {
        match self.color_style {
            Some(color) => color.resolve(&resolve_theme(self.theme.clone())),
            None => self
                .color
                .unwrap_or_else(|| resolve_theme(self.theme.clone()).colors.primary),
        }
    }
}

impl IntoElement for Spinner {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.id.clone();
        let a11y_info = self.accessibility.clone();
        let a11y_focus = None;
        let comp_theme = self.theme.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let element = SpinnerElement {
            size: self.size_px(),
            color: self.color_hsla(),
            angle: 0.0,
            variant: self.variant,
        };
        let animated: AnyElement = if self.duration.is_zero()
            || crate::config::current().motion.preference.effective()
                != crate::motion::MotionPreference::Full
        {
            element.into_any_element()
        } else {
            element
                .with_animation(
                    self.id,
                    Animation::new(self.duration).repeat(),
                    |mut el, delta| {
                        el.angle = delta * std::f32::consts::TAU;
                        el
                    },
                )
                .into_any_element()
        };
        let theme = resolve_theme(self.theme.clone());
        let root = self
            .styles
            .apply_all(div().child(animated), &theme, false)
            .into_any_element();
        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                root,
                Some(&comp_id),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            a11y_focus,
        )
    }
}

/// Custom element rendering the spokes at a given rotation angle.
pub struct SpinnerElement {
    variant: SpinnerVariant,
    size: Pixels,
    color: Hsla,
    angle: f32,
}

#[allow(clippy::cast_precision_loss)] // spoke index is 0..8, exact in f32
impl Element for SpinnerElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = self.size.into();
        style.size.height = self.size.into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _window: &mut Window,
        _cx: &mut App,
    ) {
    }

    fn paint(
        &mut self,
        _id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut (),
        _prepaint: &mut (),
        window: &mut Window,
        _cx: &mut App,
    ) {
        let centre = bounds.center();
        let radius = bounds.size.width.min(bounds.size.height) * 0.5 - px(1.0);
        if radius <= px(0.0) {
            return;
        }
        if self.variant != SpinnerVariant::Spokes {
            let dots = self.variant == SpinnerVariant::Dots;
            let count = if dots { 3 } else { 5 };
            let step = radius * (2.0 / count as f32);
            for index in 0..count {
                let phase = self.angle - index as f32 * std::f32::consts::FRAC_PI_3;
                let wave = 0.5 + 0.5 * phase.sin();
                let width = step * if dots { 0.52 + wave * 0.32 } else { 0.65 };
                let height = if dots {
                    width
                } else {
                    radius * (0.5 + wave * 1.35)
                };
                let x = centre.x - radius + step * (index as f32 + 0.5);
                let rect = Bounds::new(
                    point(x - width * 0.5, centre.y - height * 0.5),
                    gpui::size(width, height),
                );
                let color = Hsla {
                    a: self.color.a * (0.35 + wave * 0.65),
                    ..self.color
                };
                window.paint_quad(gpui::fill(rect, color).corner_radii(width * 0.5));
            }
            return;
        }
        let stroke = (self.size * 0.16).max(px(1.0));
        for index in 0..8_usize {
            let fade = 1.0 - (index as f32 / 8.0) * 0.8;
            let colour = Hsla {
                a: self.color.a * fade,
                ..self.color
            };
            let theta = self.angle + (index as f32) * std::f32::consts::TAU / 8.0;
            let (sin, cos) = theta.sin_cos();
            let half = stroke * 0.5;
            let point_at = |along: Pixels, side: Pixels| -> Point<Pixels> {
                let along = f32::from(along);
                let side = f32::from(side);
                point(
                    centre.x + px(cos * along - sin * side),
                    centre.y + px(sin * along + cos * side),
                )
            };
            let inner = radius * 0.45;
            let mut path = gpui::PathBuilder::fill();
            path.move_to(point_at(inner, -half));
            path.line_to(point_at(radius, -half));
            path.line_to(point_at(radius, half));
            path.line_to(point_at(inner, half));
            path.line_to(point_at(inner, -half));
            if let Ok(path) = path.build() {
                window.paint_path(path, colour);
            }
        }
    }
}

impl SpinnerConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> SpinnerConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for SpinnerConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for SpinnerConfig {
    fn merged(self, other: SpinnerConfig) -> SpinnerConfig {
        SpinnerConfig {
            size_px: other.size_px.or(self.size_px),
            duration_ms: other.duration_ms.or(self.duration_ms),
            color: other.color.or(self.color),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
            motion: other.motion.or(self.motion),
            motion_trigger: other.motion_trigger,
            effect: other.effect.or(self.effect),
        }
    }
}
