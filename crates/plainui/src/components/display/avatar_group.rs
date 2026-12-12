//! AvatarGroup: overlapping avatars with an overflow count chip.

use crate::components::display::avatar::{Avatar, AvatarSize};
use crate::responsive::{TextLayoutDirection, resolve_layout_direction};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleProps};
use crate::styling::TokenStyleExt;
use crate::text_engine::ParagraphDirection;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, Radius, TextSize, Weight};
use gpui::{AnyElement, ElementId, IntoElement, ParentElement, Styled, div};

/// Which avatar paints on top where they overlap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarStacking {
    /// First avatar on top (leftmost is front-most; default).
    #[default]
    FirstOnTop,
    /// Last avatar on top.
    LastOnTop,
}

/// Reusable avatar-group configuration (static data only; children
/// stay on the builder). Apply with `.config(..)`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AvatarGroupConfig {
    /// Avatar diameter step (applied to `.avatar(..)` children and
    /// the overflow chip).
    pub size: Option<AvatarSize>,
    /// Maximum visible avatars before the overflow chip.
    pub max_visible: Option<usize>,
    /// Overlap in spacing steps (negative margin between avatars).
    pub overlap_steps: Option<f32>,
    /// Stacking order.
    pub stacking: Option<AvatarStacking>,
    /// Requested writing direction (default `Auto` → LTR; see
    /// [`AvatarGroup::direction`]).
    pub direction: Option<ParagraphDirection>,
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

impl AvatarGroupConfig {
    /// Empty configuration (no fields set).
    #[must_use]
    pub const fn new() -> AvatarGroupConfig {
        AvatarGroupConfig {
            size: None,
            max_visible: None,
            overlap_steps: None,
            stacking: None,
            direction: None,
            styles: StyleProps::new(),
            accessibility: crate::accessibility::AccessibilityConfig::new(),
            motion: None,
            motion_trigger: crate::motion::AnimationTrigger::Mount,
            effect: None,
        }
    }

    /// Set size.
    #[must_use]
    pub const fn size(mut self, value: AvatarSize) -> AvatarGroupConfig {
        self.size = Some(value);
        self
    }

    /// Set max_visible.
    #[must_use]
    pub const fn max_visible(mut self, value: usize) -> AvatarGroupConfig {
        self.max_visible = Some(value);
        self
    }

    /// Set overlap_steps.
    #[must_use]
    pub const fn overlap_steps(mut self, value: f32) -> AvatarGroupConfig {
        self.overlap_steps = Some(value);
        self
    }

    /// Set stacking.
    #[must_use]
    pub const fn stacking(mut self, value: AvatarStacking) -> AvatarGroupConfig {
        self.stacking = Some(value);
        self
    }

    /// Set requested writing direction.
    #[must_use]
    pub const fn direction(mut self, value: ParagraphDirection) -> AvatarGroupConfig {
        self.direction = Some(value);
        self
    }

    /// Motion with explicit trigger.
    #[must_use]
    pub const fn motion(
        mut self,
        config: crate::motion::AnimationConfig,
        trigger: crate::motion::AnimationTrigger,
    ) -> AvatarGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = trigger;
        self
    }

    /// Enter (mount) motion.
    #[must_use]
    pub const fn enter_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> AvatarGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        self
    }

    /// Hover-scrubbed motion.
    #[must_use]
    pub const fn hover_animation(
        mut self,
        config: crate::motion::AnimationConfig,
    ) -> AvatarGroupConfig {
        self.motion = Some(config);
        self.motion_trigger = crate::motion::AnimationTrigger::Hover;
        self
    }

    /// Surface effect.
    #[must_use]
    pub fn effect(mut self, effect: crate::effects::EffectConfig) -> AvatarGroupConfig {
        self.effect = Some(Box::new(effect));
        self
    }

    /// Named animation from the active config (`[animations.<name>]`,
    /// resolved at call time; unknown names leave motion unset).
    #[must_use]
    pub fn animation_preset(mut self, name: &str) -> AvatarGroupConfig {
        if let Some(animation) = crate::config::current().animation_named(name) {
            self.motion = Some(animation);
            self.motion_trigger = crate::motion::AnimationTrigger::Mount;
        }
        self
    }

    /// Named effect from the active config (`[effects.<name>]`,
    /// resolved at call time; unknown names leave effect unset).
    #[must_use]
    pub fn effect_preset(mut self, name: &str) -> AvatarGroupConfig {
        if let Some(effect) = crate::config::current().effect_named(name) {
            self.effect = Some(Box::new(effect));
        }
        self
    }
}

/// Overlapping row of avatars with a `+N` overflow chip.
pub struct AvatarGroup {
    theme: Option<Theme>,
    size: Option<AvatarSize>,
    max_visible: Option<usize>,
    overlap_steps: f32,
    stacking: AvatarStacking,
    direction: ParagraphDirection,
    children: Vec<AnyElement>,
    styles: StyleProps,
    identity: Option<ElementId>,
    motion: Option<(
        crate::motion::AnimationConfig,
        crate::motion::AnimationTrigger,
    )>,
    effect: Option<crate::effects::EffectConfig>,
    accessibility: crate::accessibility::AccessibilityInfo,
}

impl std::fmt::Debug for AvatarGroup {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AvatarGroup")
            .field("children", &self.children.len())
            .field("max_visible", &self.max_visible)
            .finish_non_exhaustive()
    }
}

impl AvatarGroup {
    /// New empty avatar group.
    #[must_use]
    pub fn new() -> AvatarGroup {
        let group = AvatarGroup {
            theme: None,
            size: None,
            max_visible: None,
            overlap_steps: 2.0,
            stacking: AvatarStacking::default(),
            direction: ParagraphDirection::Auto,
            children: Vec::new(),
            styles: StyleProps::default(),
            identity: None,
            motion: None,
            effect: None,
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::Group,
            ),
        };
        group.config((*crate::config::current().avatar_group).clone())
    }

    /// Reusable style overrides (merged over the component defaults).
    #[must_use]
    pub fn style(mut self, style: Style) -> AvatarGroup {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Hover-state style overrides.
    #[must_use]
    pub fn hover_style(mut self, style: Style) -> AvatarGroup {
        self.styles.hover = self.styles.hover.merge(style);
        self
    }

    /// Focus-state style overrides.
    #[must_use]
    pub fn focus_style(mut self, style: Style) -> AvatarGroup {
        self.styles.focus = self.styles.focus.merge(style);
        self
    }

    /// Active/pressed-state style overrides.
    #[must_use]
    pub fn active_style(mut self, style: Style) -> AvatarGroup {
        self.styles.active = self.styles.active.merge(style);
        self
    }

    /// Hover-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn hover(mut self, build: impl FnOnce(Style) -> Style) -> AvatarGroup {
        self.styles.hover = build(Style::new());
        self
    }

    /// Focus-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn focus(mut self, build: impl FnOnce(Style) -> Style) -> AvatarGroup {
        self.styles.focus = build(Style::new());
        self
    }

    /// Active-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn active(mut self, build: impl FnOnce(Style) -> Style) -> AvatarGroup {
        self.styles.active = build(Style::new());
        self
    }

    /// Disabled-state style built by a closure over an empty [`Style`].
    #[must_use]
    pub fn disabled_style(mut self, build: impl FnOnce(Style) -> Style) -> AvatarGroup {
        self.styles.disabled = build(Style::new());
        self
    }

    /// Apply a reusable [`AvatarGroupConfig`]: only set fields are
    /// applied; later builders override the config.
    /// Constructors auto-apply the global/scoped config first
    /// (built-in → global/scoped → explicit `.config(..)` → builders).
    #[must_use]
    pub fn config(mut self, config: AvatarGroupConfig) -> AvatarGroup {
        if let Some(v) = config.size {
            self.size = Some(v);
        }
        if let Some(v) = config.max_visible {
            self.max_visible = Some(v);
        }
        if let Some(v) = config.overlap_steps {
            self.overlap_steps = v.max(0.0);
        }
        if let Some(v) = config.stacking {
            self.stacking = v;
        }
        if let Some(v) = config.direction {
            self.direction = v;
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

    /// Theme (forwarded to `.avatar(..)` children).
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> AvatarGroup {
        self.theme = Some(theme);
        self
    }

    /// Accessibility semantics (role/name/state + tree registration).
    #[must_use]
    pub fn accessibility(
        mut self,
        config: crate::accessibility::AccessibilityConfig,
    ) -> AvatarGroup {
        self.accessibility.merge_config(&config);
        self
    }

    /// Accessible name (independent of visible text and tooltip).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> AvatarGroup {
        self.accessibility.name = Some(label.into());
        self
    }

    /// Accessible description.
    #[must_use]
    pub fn accessible_description(
        mut self,
        description: impl Into<gpui::SharedString>,
    ) -> AvatarGroup {
        self.accessibility.description = Some(description.into());
        self
    }

    /// Focus-visible indicator style (keyboard focus only).
    #[must_use]
    pub fn focus_visible(
        mut self,
        build: impl FnOnce(crate::style::Style) -> crate::style::Style,
    ) -> AvatarGroup {
        self.accessibility.focus_visible_style = Some(build(crate::style::Style::new()));
        self
    }

    /// Explicit element identity for config-level motion/effect state.
    #[must_use]
    pub fn id(mut self, id: impl Into<ElementId>) -> AvatarGroup {
        self.identity = Some(id.into());
        self
    }

    /// Stable list key for config-level motion/effect identity
    /// (alias of `.id(..)`).
    #[must_use]
    pub fn key(mut self, key: impl Into<ElementId>) -> AvatarGroup {
        self.identity = Some(key.into());
        self
    }

    /// Diameter step for `.avatar(..)` children and the overflow chip
    /// (arbitrary `.child(..)` elements keep their own size; the chip
    /// falls back to `Md` when unset).
    #[must_use]
    pub fn size(mut self, size: AvatarSize) -> AvatarGroup {
        self.size = Some(size);
        self
    }

    /// Maximum number of avatars shown before a `+N` chip replaces
    /// the hidden remainder. Unset = show all.
    #[must_use]
    pub fn max_visible(mut self, max: usize) -> AvatarGroup {
        self.max_visible = Some(max);
        self
    }

    /// Overlap between neighbours, in spacing steps (default 2;
    /// `0` lays avatars side by side).
    #[must_use]
    pub fn overlap_steps(mut self, steps: f32) -> AvatarGroup {
        self.overlap_steps = steps.max(0.0);
        self
    }

    /// Which overlapping avatar paints on top.
    #[must_use]
    pub fn stacking(mut self, stacking: AvatarStacking) -> AvatarGroup {
        self.stacking = stacking;
        self
    }

    /// Requested writing direction (default `Auto`).
    ///
    /// Children are opaque elements, so there is no sample text
    /// for `Auto` to resolve from: `Auto` resolves LTR (like
    /// `Pagination`); pass `.direction(ParagraphDirection::Rtl)`
    /// for RTL. Under a resolved RTL direction the row reverses
    /// (first avatar at the inline-start right edge, overflow
    /// chip at the inline-end left edge) and the overlap
    /// negative margin flips from the physical left edge
    /// (`ml`) to the physical right edge (`mr`), so each avatar
    /// still overlaps its inline-start neighbour. Stacking
    /// (`FirstOnTop`/`LastOnTop`) is by logical index and is
    /// unchanged; LTR is unchanged.
    #[must_use]
    pub fn direction(mut self, direction: ParagraphDirection) -> AvatarGroup {
        self.direction = direction;
        self
    }

    /// Resolved writing direction (no sample text: `Auto` is LTR).
    #[must_use]
    pub fn resolved_direction(&self) -> TextLayoutDirection {
        resolve_layout_direction(self.direction, None)
    }

    /// Append any avatar-like element (sized by the caller).
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> AvatarGroup {
        self.children.push(child.into_any_element());
        self
    }

    /// Append an [`Avatar`], applying the group's size (when set)
    /// and theme (when set) to it.
    #[must_use]
    pub fn avatar(mut self, avatar: Avatar) -> AvatarGroup {
        let mut avatar = avatar;
        if let Some(size) = self.size {
            avatar = avatar.size(size);
        }
        if let Some(theme) = &self.theme {
            avatar = avatar.theme(theme.clone());
        }
        self.children.push(avatar.into_any_element());
        self
    }

    /// Total number of avatars appended (including overflow-hidden ones).
    #[must_use]
    pub const fn count(&self) -> usize {
        self.children.len()
    }
}

impl Default for AvatarGroup {
    fn default() -> AvatarGroup {
        AvatarGroup::new()
    }
}

impl IntoElement for AvatarGroup {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let comp_id = self.identity.clone();
        let a11y_info = self.accessibility.clone();
        let motion_cfg = self.motion;
        let effect_cfg = self.effect;
        let comp_theme = self.theme.clone();
        let theme = resolve_theme(self.theme.clone());
        let tokens = &theme.tokens;
        let total = self.children.len();
        let visible_count = match self.max_visible {
            Some(max) => max.min(total),
            None => total,
        };
        let overflow = total - visible_count;

        let rtl = self.resolved_direction().is_rtl();
        let mut row = div().flex().flex_row().items_center();
        if rtl {
            row = row.flex_row_reverse();
        }
        let overlap_px = f32::from(tokens.spacing(self.overlap_steps));
        let ring = theme.colors.get(SemanticColor::Background);
        let last = visible_count.saturating_sub(1);
        for (index, child) in self.children.into_iter().take(visible_count).enumerate() {
            let z = match self.stacking {
                AvatarStacking::FirstOnTop => i32::try_from(last - index).unwrap_or(i32::MAX),
                AvatarStacking::LastOnTop => i32::try_from(index).unwrap_or(i32::MAX),
            };
            let mut slot = div()
                .flex_none()
                .rounded_token(tokens, Radius::Full)
                .border_2()
                .border_color(ring)
                .z_index(z);
            if index > 0 && overlap_px > 0.0 {
                // Overlap pulls each avatar toward its
                // inline-start neighbour: physical left margin
                // in LTR, physical right margin under RTL.
                slot = if rtl {
                    slot.mr(gpui::px(-overlap_px))
                } else {
                    slot.ml(gpui::px(-overlap_px))
                };
            }
            row = row.child(slot.child(child));
        }
        if overflow > 0 {
            let chip_size = self.size.unwrap_or(AvatarSize::Md);
            let diameter = tokens.control_height(match chip_size {
                AvatarSize::Xs => crate::tokens::ControlSize::Xs,
                AvatarSize::Sm => crate::tokens::ControlSize::Sm,
                AvatarSize::Md => crate::tokens::ControlSize::Md,
                AvatarSize::Lg => crate::tokens::ControlSize::Lg,
                AvatarSize::Xl => crate::tokens::ControlSize::Xl,
            });
            let font = match chip_size {
                AvatarSize::Xs | AvatarSize::Sm => TextSize::Xs,
                AvatarSize::Md => TextSize::Sm,
                AvatarSize::Lg => TextSize::Base,
                AvatarSize::Xl => TextSize::Md,
            };
            let z = match self.stacking {
                AvatarStacking::FirstOnTop => -1,
                AvatarStacking::LastOnTop => i32::try_from(visible_count).unwrap_or(i32::MAX),
            };
            let mut chip = div()
                .flex_none()
                .size(diameter)
                .rounded_token(tokens, Radius::Full)
                .border_2()
                .border_color(ring)
                .bg(theme.colors.get(SemanticColor::Muted))
                .text_color(theme.colors.get(SemanticColor::MutedForeground))
                .flex()
                .items_center()
                .justify_center()
                .typography_token(tokens, font, Weight::SemiBold, LineHeight::Snug)
                .z_index(z)
                .child(gpui::SharedString::from(format!("+{overflow}")));
            if (visible_count > 0 || total > 0) && overlap_px > 0.0 {
                chip = if rtl {
                    chip.mr(gpui::px(-overlap_px))
                } else {
                    chip.ml(gpui::px(-overlap_px))
                };
            }
            row = row.child(chip);
        }

        crate::accessibility::wrap_accessible(
            crate::motion::wrap_config_motion_effect(
                self.styles.apply_all(row, &theme, false).into_any_element(),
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

impl crate::accessibility::ComponentAccessibilityConfig for AvatarGroupConfig {
    fn accessibility_field(&mut self) -> &mut crate::accessibility::AccessibilityConfig {
        &mut self.accessibility
    }
}

impl crate::config::ComponentConfigMerge for AvatarGroupConfig {
    fn merged(self, other: AvatarGroupConfig) -> AvatarGroupConfig {
        AvatarGroupConfig {
            size: other.size.or(self.size),
            max_visible: other.max_visible.or(self.max_visible),
            overlap_steps: other.overlap_steps.or(self.overlap_steps),
            stacking: other.stacking.or(self.stacking),
            direction: other.direction.or(self.direction),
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
