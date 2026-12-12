//! Avatar: circular initials or custom content.

use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{AnyElement, ElementId, Hsla, IntoElement, ParentElement, Styled, StyledImage, div};

/// Avatar diameter step.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum AvatarSize {
    /// Extra-small (24px at default tokens, via icon xs).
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

impl AvatarSize {
    const fn control(self) -> crate::tokens::ControlSize {
        match self {
            AvatarSize::Xs => crate::tokens::ControlSize::Xs,
            AvatarSize::Sm => crate::tokens::ControlSize::Sm,
            AvatarSize::Md => crate::tokens::ControlSize::Md,
            AvatarSize::Lg => crate::tokens::ControlSize::Lg,
            AvatarSize::Xl => crate::tokens::ControlSize::Xl,
        }
    }

    const fn font(self) -> TextSize {
        match self {
            AvatarSize::Xs | AvatarSize::Sm => TextSize::Xs,
            AvatarSize::Md => TextSize::Sm,
            AvatarSize::Lg => TextSize::Base,
            AvatarSize::Xl => TextSize::Md,
        }
    }
}

/// Reusable avatar configuration (static data only; callbacks and
/// runtime state stay on the builder). Apply with `.config(..)`:
/// only set fields are applied, later builders override the config.
#[derive(Clone, Debug, Default, PartialEq)]
/// Circular avatar showing initials (or custom content).
pub struct AvatarConfig {
    /// Size.
    pub size: Option<AvatarSize>,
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

impl AvatarConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> AvatarConfig {
        AvatarConfig {
            size: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            custom_variant: None,
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set size.
    #[must_use]
    pub const fn size(mut self, value: AvatarSize) -> AvatarConfig {
        self.size = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> AvatarConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(mut self, config: crate::motion::AnimationConfig) -> AvatarConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(mut self, config: crate::motion::AnimationConfig) -> AvatarConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> AvatarConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> AvatarConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> AvatarConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}
/// Circular avatar.
pub struct Avatar {
    theme: Option<Theme>,
    size: AvatarSize,
    initials: gpui::SharedString,
    content: Option<AnyElement>,
    image: Option<gpui::ImageSource>,
    background: Option<Hsla>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for Avatar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Avatar")
            .field("initials", &self.initials)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl Avatar {
    /// New avatar from initials (e.g. `"Ada Lovelace"` → first letters
    /// of the first two words, uppercased; callers may pass pre-formed
    /// initials like `"AL"`).
    #[must_use]
    pub fn new(initials: impl Into<gpui::SharedString>) -> Avatar {
        let mut avatar = Avatar {
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Image,
            ),
            theme: None,
            size: AvatarSize::Md,
            initials: initials.into(),
            content: None,
            image: None,
            background: None,
            identity: None,
            motion: None,
            effect: None,
        };
        let defaults = crate::config::current().avatar.clone();
        if let Some(size) = defaults.size {
            avatar.size = size;
        }
        if let Some(motion) = defaults.motion {
            avatar.motion = Some((motion, defaults.motion_trigger));
        }
        if let Some(effect) = defaults.effect {
            avatar.effect = Some(*effect);
        }
        avatar.config((*crate::config::current().avatar).clone())
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> Avatar {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> Avatar {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> Avatar {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> Avatar {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> Avatar {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> Avatar {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> Avatar {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> Avatar {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`AvatarConfig`]: only set fields are applied;
    /// later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: AvatarConfig) -> Avatar {
        if let Some(v) = config.size {
            self.size = v;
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
    /// Theme (also selects the deterministic palette shade by polarity).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Avatar {
        self.theme = Some(theme);
        self
    }
    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(mut self, config: crate::accessibility::AccessibilityConfig) -> Avatar {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> Avatar {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(mut self, description: impl Into<gpui::SharedString>) -> Avatar {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> Avatar {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub fn custom_variant(mut self, style: crate::style::Style) -> Avatar {
        self.styles.style = style.merge(self.styles.style);
        self
    }

    /// Explicit element identity for config-level motion/effect
    /// state (defaults to structural (positional) identity; set this when several instances of
    /// this component carry motion/effect).
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> Avatar {
        self.identity = Some(id.into());
        self
    }
    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`; prefer keys in dynamic lists so
    /// identity survives reordering).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> Avatar {
        self.identity = Some(key.into());
        self
    }

    /// Diameter step.
    #[must_use]
    pub fn size(mut self, size: AvatarSize) -> Avatar {
        self.size = size;
        self
    }

    /// Custom content (image element, glyph, …) replacing initials.
    #[must_use]
    pub fn content(mut self, content: impl IntoElement) -> Avatar {
        self.content = Some(content.into_any_element());
        self
    }

    /// Image source (path, URI, embedded asset, `Arc<RenderImage>`,
    /// or custom loader — anything [`gpui::ImageSource`] accepts,
    /// rendered with cover fit inside the circle). The initials are
    /// rendered *under* the image, so while the image loads — or if
    /// loading fails — the initials remain visible as the fallback.
    /// Custom `.content(..)` takes precedence: when set, the image
    /// is not rendered.
    #[must_use]
    pub fn image(mut self, source: impl Into<gpui::ImageSource>) -> Avatar {
        self.image = Some(source.into());
        self
    }

    /// Explicit background (defaults deterministically from initials).
    #[must_use]
    pub fn background(mut self, background: Hsla) -> Avatar {
        self.background = Some(background);
        self
    }

    fn derived_initials(&self) -> String {
        let text = self.initials.trim();
        if text.chars().count() <= 2 {
            return text.to_uppercase();
        }
        let mut out = String::new();
        for word in text.split_whitespace().take(2) {
            if let Some(first) = word.chars().next() {
                out.push(first.to_ascii_uppercase());
            }
        }
        out
    }

    /// Deterministic (per-initials) semantic colour pair: the
    /// background role cycles by name hash over the theme's
    /// chromatic roles, and the foreground is that role's paired
    /// foreground role — custom themes re-skin avatars for free.
    fn derived_colors(&self) -> (Hsla, Hsla) {
        use crate::semantic::SemanticColor;
        const PAIRS: [(SemanticColor, SemanticColor); 7] = [
            (SemanticColor::Primary, SemanticColor::PrimaryForeground),
            (SemanticColor::Secondary, SemanticColor::SecondaryForeground),
            (SemanticColor::Accent, SemanticColor::AccentForeground),
            (SemanticColor::Info, SemanticColor::InfoForeground),
            (SemanticColor::Success, SemanticColor::SuccessForeground),
            (SemanticColor::Warning, SemanticColor::WarningForeground),
            (
                SemanticColor::Destructive,
                SemanticColor::DestructiveForeground,
            ),
        ];
        let sum: usize = self.initials.bytes().map(usize::from).sum();
        let (bg_role, fg_role) = PAIRS[sum % PAIRS.len()];
        let theme = resolve_theme(self.theme.clone());
        (theme.colors.get(bg_role), theme.colors.get(fg_role))
    }

    /// White or ink, whichever contrasts more against `bg`.
    fn contrasting_fg(bg: Hsla) -> Hsla {
        let white = gpui::white();
        let ink: Hsla = crate::colors::palette::INK
            .get(crate::colors::Shade::S950)
            .into();
        let white_contrast = crate::colors::manipulate::contrast_ratio(
            gpui::Rgba::from(bg),
            gpui::Rgba::from(white),
        );
        let ink_contrast =
            crate::colors::manipulate::contrast_ratio(gpui::Rgba::from(bg), gpui::Rgba::from(ink));
        if white_contrast >= ink_contrast {
            white
        } else {
            ink
        }
    }
}

impl IntoElement for Avatar {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let mut a11y_info = self.accessibility.clone();
        if a11y_info.name.is_none() {
            a11y_info.name = Some(self.initials.clone());
        }
        let a11y_focus = None;
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let diameter = theme.tokens.control_height(self.size.control());
        // Explicit backgrounds have no paired role: pick white
        // vs ink by whichever contrasts more against the actual
        // background luminance.
        let (bg, fg) = if let Some(custom) = self.background {
            (custom, Self::contrasting_fg(custom))
        } else {
            self.derived_colors()
        };
        let mut element = div()
            .relative()
            .size(diameter)
            .flex()
            .items_center()
            .justify_center()
            .rounded_token(&theme.tokens, Radius::Full)
            .bg(bg)
            .text_color(fg);
        if let Some(content) = self.content {
            element = element.child(content);
        } else {
            // Initials render first (underneath): a loading or
            // failed image paints nothing over them, so they stay
            // visible as the fallback.
            element = element.child(
                div()
                    .typography_token(
                        &theme.tokens,
                        self.size.font(),
                        Weight::SemiBold,
                        LineHeight::Snug,
                    )
                    .text_color(fg)
                    .child(self.derived_initials()),
            );
            if let Some(source) = self.image {
                element = element.child(
                    gpui::img(source)
                        .absolute()
                        .inset_0()
                        .size_full()
                        .rounded_token(&theme.tokens, Radius::Full)
                        .object_fit(gpui::ObjectFit::Cover),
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
            a11y_focus,
        )
    }
}

impl AvatarConfig {
    /// Custom visual variant style (merged under `.style(..)` overrides).
    #[must_use]
    pub const fn custom_variant(mut self, style: crate::style::Style) -> AvatarConfig {
        self.custom_variant = Some(style);
        self
    }
}

impl crate::accessibility::ComponentAccessibilityConfig for AvatarConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for AvatarConfig {
    fn merged(self, other: AvatarConfig) -> AvatarConfig {
        AvatarConfig {
            size: other.size.or(self.size),
            styles: self.styles.merge(other.styles),
            accessibility: self.accessibility.merged(other.accessibility),
            custom_variant: other.custom_variant.or(self.custom_variant),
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_are_derived() {
        assert_eq!(Avatar::new("Ada Lovelace").derived_initials(), "AL");
        assert_eq!(Avatar::new("zoe").derived_initials(), "Z");
        assert_eq!(Avatar::new("ab").derived_initials(), "AB");
        assert_eq!(Avatar::new("Mary Jane Watson").derived_initials(), "MJ");
    }
}
