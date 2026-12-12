//! Image: a `gpui::img` wrapper with rounded corners, fit mode and
//! a fallback rendered underneath (visible while loading or when
//! loading fails — the same pattern as `Avatar`).

use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::Radius;
use gpui::{AnyElement, ElementId, IntoElement, ParentElement, Pixels, Styled, StyledImage, div};

/// How the image fits its box (maps 1:1 onto `gpui::ObjectFit`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ImageFit {
    /// Stretch to fill (default).
    #[default]
    Fill,
    /// Scale to fit within the box.
    Contain,
    /// Scale to cover the box (cropping overflow).
    Cover,
    /// Scale down only, to fit.
    ScaleDown,
    /// Natural size.
    None,
}

impl ImageFit {
    const fn to_gpui(self) -> gpui::ObjectFit {
        match self {
            ImageFit::Fill => gpui::ObjectFit::Fill,
            ImageFit::Contain => gpui::ObjectFit::Contain,
            ImageFit::Cover => gpui::ObjectFit::Cover,
            ImageFit::ScaleDown => gpui::ObjectFit::ScaleDown,
            ImageFit::None => gpui::ObjectFit::None,
        }
    }
}

/// Reusable image configuration (static data only; the fallback
/// slot stays on the builder). Apply with `.config(..)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ImageConfig {
    /// Fit mode.
    pub fit: Option<ImageFit>,
    /// Corner radius step.
    pub radius: Option<Radius>,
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

impl ImageConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> ImageConfig {
        ImageConfig {
            fit: None,
            radius: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set fit.
    #[must_use]
    pub const fn fit(mut self, value: ImageFit) -> ImageConfig {
        self.fit = Some(value);
        self
    }

    /// Set radius.
    #[must_use]
    pub const fn radius(mut self, value: Radius) -> ImageConfig {
        self.radius = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> ImageConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> ImageConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> ImageConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> ImageConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> ImageConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> ImageConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Image with fallback-under-image rendering.
pub struct Image {
    theme: Option<Theme>,
    source: Option<gpui::ImageSource>,
    fallback: Option<AnyElement>,
    fit: ImageFit,
    radius: Radius,
    width: Option<Pixels>,
    height: Option<Pixels>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Image {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Image")
            .field("has_source", &self.source.is_some())
            .field("fit", &self.fit)
            .finish_non_exhaustive()
    }
}

impl Image {
    /// New image from any source [`gpui::ImageSource`] accepts
    /// (path, URI, embedded asset, `Arc<RenderImage>`, custom loader).
    #[must_use]
    pub fn new(source: impl Into<gpui::ImageSource>) -> Image {
        let image = Image {
            theme: None,
            source: Some(source.into()),
            fallback: None,
            fit: ImageFit::Fill,
            radius: Radius::Md,
            width: None,
            height: None,
            styles: StyleProps::default(),
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Image,
            ),
        };
        image.config((*crate::config::current().image).clone())
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Image {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Image {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Image {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Image {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Image {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Image {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Image {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Image {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`ImageConfig`]: only set fields are applied;
    /// later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: ImageConfig) -> Image {
        if let Some(v) = config.fit {
            self.fit = v;
        }
        if let Some(v) = config.radius {
            self.radius = v;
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
    pub fn theme(mut self, theme: Theme) -> Image {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Image {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (alt text), independent of visible content.
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Image {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Image {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Image {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect state.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Image {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Image {
        self.identity = Some(key.into());
        self
    }

    /// Replace the source.
    #[must_use]
    pub fn source(mut self, source: impl Into<gpui::ImageSource>) -> Image {
        self.source = Some(source.into());
        self
    }

    /// Fallback content rendered under the image: visible while the
    /// image loads and when loading fails (a loading/failed image
    /// paints nothing over it — the `Avatar` pattern). Without a
    /// fallback, a muted surface shows instead.
    #[must_use]
    pub fn fallback(mut self, fallback: impl IntoElement) -> Image {
        self.fallback = Some(fallback.into_any_element());
        self
    }

    /// Fit mode (default `Fill`).
    #[must_use]
    pub fn fit(mut self, fit: ImageFit) -> Image {
        self.fit = fit;
        self
    }

    /// Corner radius step (default `Md`).
    #[must_use]
    pub fn radius(mut self, radius: Radius) -> Image {
        self.radius = radius;
        self
    }

    /// Explicit box width in px. Setting either dimension switches
    /// the image to fill-box rendering; with neither set the image
    /// keeps its natural size.
    #[must_use]
    pub fn width(mut self, width: Pixels) -> Image {
        self.width = Some(width);
        self
    }

    /// Explicit box height in px (see [`Image::width`]).
    #[must_use]
    pub fn height(mut self, height: Pixels) -> Image {
        self.height = Some(height);
        self
    }
}

impl IntoElement for Image {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let a11y_info = self.accessibility.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;

        let fill_box = self.width.is_some() || self.height.is_some();
        let mut element = div()
            .relative()
            .rounded_token(tokens, self.radius)
            .bg(theme.colors.get(SemanticColor::Muted));
        if let Some(width) = self.width {
            element = element.w(width);
        }
        if let Some(height) = self.height {
            element = element.h(height);
        }
        if fill_box {
            // Fallback under an absolutely-filled image.
            if let Some(fallback) = self.fallback {
                element = element.child(div().absolute().inset_0().child(fallback));
            }
            if let Some(source) = self.source {
                element = element.child(
                    gpui::img(source)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded_token(tokens, self.radius)
                        .object_fit(self.fit.to_gpui()),
                );
            }
        } else {
            // Natural size: the image sizes the box; a fallback (or
            // the muted surface) shows through until it paints.
            if let Some(fallback) = self.fallback {
                element = element.child(div().absolute().inset_0().child(fallback));
            }
            if let Some(source) = self.source {
                element = element.child(
                    gpui::img(source)
                        .rounded_token(tokens, self.radius)
                        .object_fit(self.fit.to_gpui()),
                );
            }
        }

        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                self.styles
                    .apply_all(element, &theme, false)
                    .into_any_element(),
                comp_id.as_ref(),
                motion_cfg,
                effect_cfg,
                comp_theme,
            ),
            a11y_info,
            None,
        )
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for ImageConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for ImageConfig {
    fn merged(self, other: ImageConfig) -> ImageConfig {
        ImageConfig {
            fit: other.fit.or(self.fit),
            radius: other.radius.or(self.radius),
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
