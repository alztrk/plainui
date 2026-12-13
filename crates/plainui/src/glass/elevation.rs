//! Surface elevation: one value that says how high a glass surface
//! sits.
//!
//! An [`Elevation`] picks the shadow token, the base glass preset, the
//! optical scales and the [`Layer`] of a surface from one place, so an
//! application never pairs [`ShadowLevel`], [`GlassMaterialKind`] and
//! [`Layer`] by hand:
//!
//! | Elevation | Shadow | Base material | Layer |
//! | --- | --- | --- | --- |
//! | `Dock` | `Sm` | `Clear` | `Base` |
//! | `Raised` | `Md` | `Frosted` | `Raised` |
//! | `Flyout` | `Lg` | `Frosted` | `Dropdown` |
//! | `Panel` | `Xl` | `Acrylic` | `Overlay` |
//! | `Modal` | `TwoXl` | `Frosted` | `Modal` |
//!
//! The shadow and the blur, edge-light and tint scales come from
//! [`Tokens::elevations`](crate::tokens::Tokens::elevations); the base
//! material and layer are the fixed part of the table above.
//!
//! The layer order follows the [`Layer`] token values: `Dock` = `Base`
//! (0) <= `Raised` = `Raised` (10) <= `Flyout` = `Dropdown` (30) <=
//! `Panel` = `Overlay` (40) < `Modal` = `Modal` (50), so a panel never
//! paints above a modal dialog. `Layer::Popover` (60) stays above
//! `Modal` and is reserved for anchored popovers, not for panels.
//!
//! [`ElevationTransition`] animates a level change by lerping the two
//! materials ([`GlassMaterial::lerp`]) over the theme's
//! [`DurationToken::Normal`] with the theme's default easing. When the
//! effective [`MotionPreference`] is not `Full`, or motion is switched
//! off in the config, the change takes [`DurationToken::Instant`].

use super::material::{GlassMaterial, GlassMaterialKind};
use crate::effects::ShadowConfig;
use crate::motion::MotionPreference;
use crate::style::StyleColor;
use crate::theme::Theme;
use crate::tokens::{DurationToken, Easing, ElevationSpec, Layer, ShadowLevel, Tokens};
use std::time::{Duration, Instant};

/// Surface elevation level, lowest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Elevation {
    /// Dock / taskbar body: the lowest glass surface ([`Layer::Base`]).
    Dock,
    /// Cards and fixed panels ([`Layer::Raised`]).
    Raised,
    /// Flyouts and menus ([`Layer::Dropdown`]).
    Flyout,
    /// Widget and settings panels that stay open ([`Layer::Overlay`],
    /// below [`Elevation::Modal`]'s [`Layer::Modal`]).
    Panel,
    /// Dialogs ([`Layer::Modal`]).
    Modal,
}

/// Everything an [`Elevation`] resolves to on a theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ElevationProfile {
    /// Shadow token (resolved with [`Tokens::shadow`]).
    pub shadow: ShadowLevel,
    /// Glass preset the level starts from.
    pub base_material: GlassMaterialKind,
    /// Multiplier for the backdrop blur radius.
    pub blur_scale: f32,
    /// Multiplier for the edge light (Fresnel, specular, sheen).
    pub edge_light_scale: f32,
    /// Multiplier for the tint alpha.
    pub tint_scale: f32,
    /// Layer name, also usable in screen-reader announcements.
    pub layer: Layer,
}

impl Elevation {
    /// All levels, lowest first.
    pub const ALL: [Elevation; 5] = [
        Elevation::Dock,
        Elevation::Raised,
        Elevation::Flyout,
        Elevation::Panel,
        Elevation::Modal,
    ];

    /// Next level up; `Modal` wraps around to `Dock`.
    #[must_use]
    pub const fn next(self) -> Elevation {
        match self {
            Elevation::Dock => Elevation::Raised,
            Elevation::Raised => Elevation::Flyout,
            Elevation::Flyout => Elevation::Panel,
            Elevation::Panel => Elevation::Modal,
            Elevation::Modal => Elevation::Dock,
        }
    }

    /// Short stable name (`dock`, `raised`, `flyout`, `panel`, `modal`).
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Elevation::Dock => "dock",
            Elevation::Raised => "raised",
            Elevation::Flyout => "flyout",
            Elevation::Panel => "panel",
            Elevation::Modal => "modal",
        }
    }

    /// Glass preset the level starts from.
    #[must_use]
    pub const fn base_material(self) -> GlassMaterialKind {
        match self {
            Elevation::Dock => GlassMaterialKind::Clear,
            Elevation::Raised | Elevation::Flyout | Elevation::Modal => GlassMaterialKind::Frosted,
            Elevation::Panel => GlassMaterialKind::Acrylic,
        }
    }

    /// Layer token of the level: `Dock` -> `Base` (0), `Raised` ->
    /// `Raised` (10), `Flyout` -> `Dropdown` (30), `Panel` -> `Overlay`
    /// (40), `Modal` -> `Modal` (50); strictly ordered below `Modal`.
    #[must_use]
    pub const fn layer(self) -> Layer {
        match self {
            Elevation::Dock => Layer::Base,
            Elevation::Raised => Layer::Raised,
            Elevation::Flyout => Layer::Dropdown,
            Elevation::Panel => Layer::Overlay,
            Elevation::Modal => Layer::Modal,
        }
    }

    /// Token entry of the level.
    #[must_use]
    pub const fn spec(self, tokens: &Tokens) -> ElevationSpec {
        let levels = &tokens.elevations;
        match self {
            Elevation::Dock => levels.dock,
            Elevation::Raised => levels.raised,
            Elevation::Flyout => levels.flyout,
            Elevation::Panel => levels.panel,
            Elevation::Modal => levels.modal,
        }
    }

    /// Profile of the level on `theme`.
    #[must_use]
    pub fn profile(self, theme: &Theme) -> ElevationProfile {
        let spec = self.spec(&theme.tokens);
        ElevationProfile {
            shadow: spec.shadow,
            base_material: self.base_material(),
            blur_scale: scale(spec.blur_scale),
            edge_light_scale: scale(spec.edge_light_scale),
            tint_scale: scale(spec.tint_scale),
            layer: self.layer(),
        }
    }

    /// Material of the level on `theme`: the base preset with the
    /// token scales applied and the level's shadow token. Radius is
    /// left to the preset; resolving applies the theme's scale.
    #[must_use]
    pub fn material(self, theme: &Theme) -> GlassMaterial {
        let profile = self.profile(theme);
        let mut material = GlassMaterial::preset(profile.base_material);
        material.blur_radius *= profile.blur_scale;
        material.fresnel *= profile.edge_light_scale;
        material.specular *= profile.edge_light_scale;
        material.sheen *= profile.edge_light_scale;
        // Kept as the same colour with a new alpha, so a default-white
        // preset tint is still re-derived from the theme on resolve.
        material.tint = material.tint.map(|tint| {
            let color = tint.resolve(theme);
            StyleColor::Custom(crate::gpui::Hsla {
                a: (color.a * profile.tint_scale).clamp(0.0, 1.0),
                ..color
            })
        });
        material.shadow = Some(ShadowConfig::elevation(profile.shadow));
        material
    }
}

/// A token scale that is not a finite non-negative number counts as 1,
/// so an edited token cannot make every surface an invalid material.
fn scale(value: f32) -> f32 {
    if value.is_finite() && value >= 0.0 {
        value
    } else {
        1.0
    }
}

/// Animated change between elevation levels: the material-level
/// counterpart of [`TransitionDriver`](crate::motion::TransitionDriver).
/// The owner keeps it in its state, calls [`Self::animate_to`] (or
/// [`Self::set_at`]) on a level change and passes it to
/// [`GlassSurface::transition`](crate::components::GlassSurface::transition),
/// which samples it and requests frames until it settles.
#[derive(Clone, Copy, Debug)]
pub struct ElevationTransition {
    /// Material at the moment of the last change; `None` when the
    /// transition has nothing to blend from.
    from: Option<GlassMaterial>,
    target: Elevation,
    started: Instant,
    duration: Duration,
    easing: Easing,
}

impl ElevationTransition {
    /// Transition settled at `level`.
    #[must_use]
    pub fn new(level: Elevation) -> ElevationTransition {
        ElevationTransition {
            from: None,
            target: level,
            started: Instant::now(),
            duration: Duration::ZERO,
            easing: Easing::Linear,
        }
    }

    /// Level the transition is heading to (or settled at).
    #[must_use]
    pub const fn target(&self) -> Elevation {
        self.target
    }

    /// Move to `level` now, honouring the configured motion
    /// preference and master switch.
    pub fn animate_to(&mut self, level: Elevation, theme: &Theme, cx: &gpui::App) {
        let motion = crate::config::current().motion;
        let preference = if motion.enabled {
            motion.preference.effective_in(cx)
        } else {
            MotionPreference::Disabled
        };
        self.set_at(level, theme, preference, Instant::now());
    }

    /// Move to `level` at `now`. The material sampled at `now`
    /// becomes the start, so a change mid-flight does not jump. With
    /// an effective `preference` other than `Full` the change takes
    /// [`DurationToken::Instant`]. Setting the current target again
    /// keeps the running transition.
    pub fn set_at(
        &mut self,
        level: Elevation,
        theme: &Theme,
        preference: MotionPreference,
        now: Instant,
    ) {
        if level == self.target {
            return;
        }
        let token = if preference.effective() == MotionPreference::Full {
            DurationToken::Normal
        } else {
            DurationToken::Instant
        };
        self.from = Some(self.material_at(theme, now));
        self.target = level;
        self.started = now;
        self.duration = theme.tokens.duration(token);
        self.easing = theme.tokens.default_easing;
    }

    /// Eased progress at `now`, `0.0..=1.0` (1 once settled).
    #[must_use]
    pub fn progress_at(&self, now: Instant) -> f32 {
        if self.duration.is_zero() {
            return 1.0;
        }
        let elapsed = now.saturating_duration_since(self.started);
        let linear = (elapsed.as_secs_f32() / self.duration.as_secs_f32()).clamp(0.0, 1.0);
        self.easing.apply(linear)
    }

    /// Whether the transition has settled at `now`.
    #[must_use]
    pub fn is_finished_at(&self, now: Instant) -> bool {
        now.saturating_duration_since(self.started) >= self.duration
    }

    /// Material at `now` on `theme`. The ends are exact: progress 0
    /// returns the start material, a settled transition the target
    /// level's material (colour lerping round-trips through OKLCH).
    #[must_use]
    pub fn material_at(&self, theme: &Theme, now: Instant) -> GlassMaterial {
        let target = self.target.material(theme);
        let Some(from) = self.from else {
            return target;
        };
        if self.is_finished_at(now) {
            return target;
        }
        let progress = self.progress_at(now);
        if progress <= 0.0 {
            from
        } else {
            from.lerp(&target, progress)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::Density;

    fn tint_alpha(material: &GlassMaterial, theme: &Theme) -> f32 {
        material.tint.map_or(0.0, |tint| tint.resolve(theme).a)
    }

    /// Equal up to float rounding; colours lerp through OKLCH, so
    /// they are compared per channel with a looser bound.
    fn assert_close(actual: &GlassMaterial, expected: &GlassMaterial, theme: &Theme) {
        let near = |a: f32, b: f32, eps: f32| (a - b).abs() <= eps;
        assert_eq!(actual.kind, expected.kind);
        assert_eq!(actual.quality, expected.quality);
        assert_eq!(actual.shadow, expected.shadow);
        assert_eq!(actual.reduced_transparency, expected.reduced_transparency);
        for (a, b) in [
            (actual.blur_radius, expected.blur_radius),
            (actual.saturation, expected.saturation),
            (actual.contrast, expected.contrast),
            (actual.opacity, expected.opacity),
            (actual.radius, expected.radius),
            (actual.border_width, expected.border_width),
            (actual.refraction_px, expected.refraction_px),
            (actual.thickness_px, expected.thickness_px),
            (actual.chromatic_px, expected.chromatic_px),
            (actual.noise, expected.noise),
            (actual.fresnel, expected.fresnel),
            (actual.specular, expected.specular),
            (actual.sheen, expected.sheen),
            (actual.edge_width_px, expected.edge_width_px),
        ] {
            assert!(near(a, b, 1e-4), "{a} != {b}");
        }
        for (a, b) in [
            (actual.tint, expected.tint),
            (actual.border_color, expected.border_color),
        ] {
            let (a, b) = (a.map(|c| c.resolve(theme)), b.map(|c| c.resolve(theme)));
            assert_eq!(a.is_some(), b.is_some());
            if let (Some(a), Some(b)) = (a, b) {
                let rgb = |c: crate::gpui::Hsla| -> crate::gpui::Rgba { c.into() };
                let (a, b) = (rgb(a), rgb(b));
                for (x, y) in [(a.r, b.r), (a.g, b.g), (a.b, b.b), (a.a, b.a)] {
                    assert!(near(x, y, 2e-3), "{a:?} != {b:?}");
                }
            }
        }
    }

    #[test]
    fn profile_table_is_frozen() {
        use GlassMaterialKind::{Acrylic, Clear, Frosted};
        let theme = Theme::light();
        let table = [
            (
                Elevation::Dock,
                ShadowLevel::Sm,
                Clear,
                Layer::Base,
                0.75,
                0.8,
                1.0,
            ),
            (
                Elevation::Raised,
                ShadowLevel::Md,
                Frosted,
                Layer::Raised,
                1.0,
                1.0,
                1.0,
            ),
            (
                Elevation::Flyout,
                ShadowLevel::Lg,
                Frosted,
                Layer::Dropdown,
                1.15,
                1.1,
                1.15,
            ),
            (
                Elevation::Panel,
                ShadowLevel::Xl,
                Acrylic,
                Layer::Overlay,
                1.0,
                1.0,
                1.0,
            ),
            (
                Elevation::Modal,
                ShadowLevel::TwoXl,
                Frosted,
                Layer::Modal,
                1.35,
                1.25,
                1.7,
            ),
        ];
        assert_eq!(table.map(|row| row.0), Elevation::ALL);
        for (level, shadow, base_material, layer, blur, edge, tint) in table {
            assert_eq!(
                level.profile(&theme),
                ElevationProfile {
                    shadow,
                    base_material,
                    blur_scale: blur,
                    edge_light_scale: edge,
                    tint_scale: tint,
                    layer,
                },
                "{}",
                level.name()
            );
        }
    }

    #[test]
    fn materials_are_derived_from_the_tokens() {
        let theme = Theme::dark();
        for level in Elevation::ALL {
            let profile = level.profile(&theme);
            let base = GlassMaterial::preset(profile.base_material);
            let material = level.material(&theme);
            assert_eq!(material.validate(), Ok(()), "{}", level.name());
            assert_eq!(material.kind, profile.base_material);
            assert_eq!(material.blur_radius, base.blur_radius * profile.blur_scale);
            assert_eq!(material.fresnel, base.fresnel * profile.edge_light_scale);
            assert_eq!(material.specular, base.specular * profile.edge_light_scale);
            assert_eq!(material.sheen, base.sheen * profile.edge_light_scale);
            assert_eq!(
                tint_alpha(&material, &theme),
                (tint_alpha(&base, &theme) * profile.tint_scale).min(1.0)
            );
            assert_eq!(
                material.shadow,
                Some(ShadowConfig::elevation(profile.shadow))
            );
            // Untouched optics stay the preset's.
            assert_eq!(material.radius, base.radius);
            assert_eq!(material.refraction_px, base.refraction_px);
        }
    }

    #[test]
    fn edited_tokens_change_the_material() {
        let mut theme = Theme::light();
        theme.tokens.density = Density::Compact;
        theme.tokens.elevations.flyout.shadow = ShadowLevel::Xs;
        theme.tokens.elevations.flyout.blur_scale = 2.0;
        theme.tokens.elevations.flyout.tint_scale = 10.0;
        let material = Elevation::Flyout.material(&theme);
        assert_eq!(
            material.shadow,
            Some(ShadowConfig::elevation(ShadowLevel::Xs))
        );
        assert_eq!(
            material.blur_radius,
            GlassMaterial::frosted().blur_radius * 2.0
        );
        assert_eq!(tint_alpha(&material, &theme), 1.0, "alpha is clamped");
    }

    #[test]
    fn unusable_token_scales_fall_back_to_one() {
        let mut theme = Theme::light();
        theme.tokens.elevations.modal.blur_scale = f32::NAN;
        theme.tokens.elevations.modal.edge_light_scale = -2.0;
        theme.tokens.elevations.modal.tint_scale = f32::INFINITY;
        let material = Elevation::Modal.material(&theme);
        let base = GlassMaterial::frosted();
        assert_eq!(material.validate(), Ok(()));
        assert_eq!(material.blur_radius, base.blur_radius);
        assert_eq!(material.fresnel, base.fresnel);
        assert_eq!(tint_alpha(&material, &theme), tint_alpha(&base, &theme));
    }

    #[test]
    fn higher_levels_are_never_lighter() {
        for theme in [Theme::light(), Theme::dark()] {
            for pair in Elevation::ALL.windows(2) {
                let (low, high) = (pair[0].profile(&theme), pair[1].profile(&theme));
                // Shadows and tint grow with the level; layers are
                // covered by `layers_map_exactly_and_stay_below_modal`.
                assert!(low.shadow < high.shadow);
                assert!(
                    tint_alpha(&pair[0].material(&theme), &theme)
                        < tint_alpha(&pair[1].material(&theme), &theme),
                    "{} -> {}",
                    pair[0].name(),
                    pair[1].name()
                );
            }
        }
    }

    #[test]
    fn layers_map_exactly_and_stay_below_modal() {
        let table = [
            (Elevation::Dock, Layer::Base, 0),
            (Elevation::Raised, Layer::Raised, 10),
            (Elevation::Flyout, Layer::Dropdown, 30),
            (Elevation::Panel, Layer::Overlay, 40),
            (Elevation::Modal, Layer::Modal, 50),
        ];
        assert_eq!(table.map(|row| row.0), Elevation::ALL);
        for (level, layer, value) in table {
            assert_eq!(level.layer(), layer, "{}", level.name());
            assert_eq!(layer.value(), value, "{layer:?}");
        }
        // A panel must never paint above a modal dialog.
        assert!(Elevation::Panel.layer().value() < Elevation::Modal.layer().value());
        assert!(Elevation::Dock.layer().value() <= Elevation::Raised.layer().value());
        assert!(Elevation::Raised.layer().value() <= Elevation::Panel.layer().value());
        // Anchored popovers keep their own layer above modal scrims.
        assert!(Layer::Popover.value() > Elevation::Modal.layer().value());
        assert_ne!(Elevation::Flyout.layer(), Layer::Popover);
    }

    #[test]
    fn next_cycles_through_every_level() {
        let mut level = Elevation::Dock;
        for expected in Elevation::ALL.iter().skip(1).chain([&Elevation::Dock]) {
            level = level.next();
            assert_eq!(level, *expected);
        }
    }

    #[test]
    fn lerp_between_levels_has_exact_ends_and_steps_at_half() {
        let theme = Theme::light();
        let from = Elevation::Dock.material(&theme);
        let to = Elevation::Panel.material(&theme);
        for (t, expected) in [
            (0.0, &from),
            (1.0, &to),
            (-1.0, &from),
            (2.0, &to),
            (f32::NAN, &from),
        ] {
            assert_close(&from.lerp(&to, t), expected, &theme);
        }
        let before = from.lerp(&to, 0.49);
        let after = from.lerp(&to, 0.5);
        assert_eq!(before.kind, from.kind);
        assert_eq!(before.shadow, from.shadow);
        assert_eq!(after.kind, to.kind);
        assert_eq!(after.shadow, to.shadow);
        assert!(before.blur_radius > from.blur_radius && before.blur_radius < to.blur_radius);
    }

    #[test]
    fn transition_animates_over_the_normal_duration() {
        let theme = Theme::light();
        let start = Instant::now();
        let mut transition = ElevationTransition::new(Elevation::Raised);
        let raised = Elevation::Raised.material(&theme);
        let flyout = Elevation::Flyout.material(&theme);
        assert_eq!(transition.material_at(&theme, start), raised);

        transition.set_at(Elevation::Flyout, &theme, MotionPreference::Full, start);
        let duration = theme.tokens.duration(DurationToken::Normal);
        assert!(!duration.is_zero());
        assert_eq!(transition.target(), Elevation::Flyout);
        assert_eq!(transition.material_at(&theme, start), raised);
        assert!(!transition.is_finished_at(start + duration / 2));
        let middle = start + duration / 2;
        let progress = transition.progress_at(middle);
        let eased = theme.tokens.default_easing.apply(0.5);
        assert!((progress - eased).abs() < 1e-4, "token easing is applied");
        assert_eq!(
            transition.material_at(&theme, middle),
            raised.lerp(&flyout, progress)
        );
        assert!(transition.is_finished_at(start + duration));
        assert_eq!(transition.material_at(&theme, start + duration), flyout);
        assert_eq!(transition.progress_at(start + duration * 3), 1.0);
    }

    #[test]
    fn reduced_motion_jumps_without_animation() {
        let theme = Theme::light();
        let now = Instant::now();
        for preference in [MotionPreference::Reduced, MotionPreference::Disabled] {
            let mut transition = ElevationTransition::new(Elevation::Raised);
            transition.set_at(Elevation::Modal, &theme, preference, now);
            assert!(transition.is_finished_at(now), "{preference:?}");
            assert_eq!(transition.progress_at(now), 1.0);
            assert_eq!(
                transition.material_at(&theme, now),
                Elevation::Modal.material(&theme)
            );
        }
    }

    #[test]
    fn retargeting_mid_flight_starts_from_the_current_material() {
        let theme = Theme::light();
        let start = Instant::now();
        let duration = theme.tokens.duration(DurationToken::Normal);
        let mut transition = ElevationTransition::new(Elevation::Dock);
        transition.set_at(Elevation::Modal, &theme, MotionPreference::Full, start);
        let middle = start + duration / 2;
        let current = transition.material_at(&theme, middle);
        transition.set_at(Elevation::Raised, &theme, MotionPreference::Full, middle);
        assert_eq!(transition.material_at(&theme, middle), current);
        // The same target again keeps the running transition.
        let later = middle + duration / 4;
        let sampled = transition.material_at(&theme, later);
        transition.set_at(Elevation::Raised, &theme, MotionPreference::Full, later);
        assert_eq!(transition.material_at(&theme, later), sampled);
        assert_eq!(
            transition.material_at(&theme, middle + duration),
            Elevation::Raised.material(&theme)
        );
    }
}
