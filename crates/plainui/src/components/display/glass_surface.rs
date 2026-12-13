//! GlassSurface: a glass panel as a first-class component.
//!
//! [`GlassExt::glass`](crate::glass::GlassExt::glass) attaches an
//! optical material to any element but leaves the fallback decision,
//! and knowing which rung actually rendered, to the caller.
//! `GlassSurface` resolves the material against the window's
//! [`glass_capabilities`], takes its corner radius and shadow from
//! theme tokens, and reports the outcome as a [`GlassSurfaceStatus`]
//! through a [`GlassSurfaceHandle`]:
//!
//! | State | Reason | Painted as |
//! | --- | --- | --- |
//! | `Live` | `shader` | full optics over the real backdrop |
//! | `Live` | `fx_blur` | fx backdrop-blur composition |
//! | `Fallback` | `tint_only` | compensated tint (alpha >= 0.85) |
//! | `Off` | `reduced_transparency` | opaque tint (alpha >= 0.92) |
//! | `Off` | `disabled` | opaque tint (alpha >= 0.92) |
//! | `Off` | `invalid_material` | opaque tint (alpha >= 0.92) |
//!
//! `Off` means "no glass was built", never "nothing is painted": the
//! content always keeps a readable surface behind it.
//!
//! The material is set with [`GlassSurface::material`], derived from
//! a surface [`Elevation`] with [`GlassSurface::elevation`], or
//! sampled from an animated [`ElevationTransition`] with
//! [`GlassSurface::transition`]; the last of the three calls wins.
//! Building it from the glass parameters shared with `OpenTaskbar`
//! belongs here too, once the crate that defines those parameters
//! exists.

use crate::accessibility::{AccessibilityInfo, SemanticRole, wrap_accessible};
use crate::effects::{EffectConfig, EffectView, ShadowConfig};
use crate::glass::{
    Elevation, ElevationTransition, GlassCapabilities, GlassMaterial, glass_capabilities,
};
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{Radius, ShadowLevel};
use gpui::{AnyElement, App, AppContext, ElementId, Entity, IntoElement, Window, div};
use std::time::Instant;

/// Which rung of the glass ladder a surface is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GlassSurfaceState {
    /// The real backdrop is sampled (shader optics or fx blur).
    Live,
    /// The window cannot sample its backdrop; a compensated
    /// translucent tint is painted instead.
    Fallback,
    /// No glass was built; an opaque tint is painted instead.
    Off,
}

/// Outcome of resolving a [`GlassSurface`] on a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct GlassSurfaceStatus {
    /// Ladder rung.
    pub state: GlassSurfaceState,
    /// Short stable cause (see the module table for the values).
    pub reason: &'static str,
}

impl GlassSurfaceStatus {
    const fn new(state: GlassSurfaceState, reason: &'static str) -> GlassSurfaceStatus {
        GlassSurfaceStatus { state, reason }
    }

    /// State machine, most restrictive condition first. Missing
    /// backdrop support outranks `custom_optics` because the shader
    /// is painted through the backdrop path.
    fn evaluate(
        enabled: bool,
        material: &GlassMaterial,
        capabilities: GlassCapabilities,
        high_contrast: bool,
    ) -> GlassSurfaceStatus {
        use GlassSurfaceState::{Fallback, Live, Off};
        if !enabled {
            Self::new(Off, "disabled")
        } else if high_contrast {
            Self::new(Off, "high_contrast")
        } else if material.reduced_transparency {
            Self::new(Off, "reduced_transparency")
        } else if material.validate().is_err() {
            Self::new(Off, "invalid_material")
        } else if capabilities.tint_only || !capabilities.backdrop_blur {
            Self::new(Fallback, "tint_only")
        } else if capabilities.custom_optics {
            Self::new(Live, "shader")
        } else {
            Self::new(Live, "fx_blur")
        }
    }
}

/// Reads the status of the [`GlassSurface`] it is attached to with
/// [`GlassSurface::track`]. Clones share the same status.
#[derive(Clone, Debug)]
pub struct GlassSurfaceHandle(pub(crate) Entity<GlassSurfaceStatus>);

impl GlassSurfaceHandle {
    /// New handle. Until a tracked surface renders it reports
    /// [`GlassSurfaceState::Off`] with reason `not_rendered`.
    #[must_use]
    pub fn new(cx: &mut App) -> GlassSurfaceHandle {
        GlassSurfaceHandle(
            cx.new(|_| GlassSurfaceStatus::new(GlassSurfaceState::Off, "not_rendered")),
        )
    }

    /// Status as of the surface's last render. A view that reads
    /// this while rendering is re-rendered when the status changes.
    #[must_use]
    pub fn status(&self, cx: &App) -> GlassSurfaceStatus {
        *self.0.read(cx)
    }

    /// Record `status`. Runs during draw, where GPUI drops
    /// notifications for entities on screen, so observers are
    /// notified right after the draw, and only on a change.
    fn record(&self, status: GlassSurfaceStatus, cx: &mut App) {
        if self.status(cx) == status {
            return;
        }
        self.0.update(cx, |current, _| *current = status);
        let entity = self.0.clone();
        cx.defer(move |cx| entity.update(cx, |_, cx| cx.notify()));
    }
}

/// Glass panel around one child (see the module docs).
#[derive(gpui::IntoElement)]
pub struct GlassSurface {
    id: ElementId,
    theme: Option<Theme>,
    material: GlassMaterial,
    /// Elevation source; a plain level is a settled transition.
    elevation: Option<ElevationTransition>,
    reduced_transparency: bool,
    radius: Option<Radius>,
    shadow: Option<ShadowLevel>,
    enabled: bool,
    child: Option<AnyElement>,
    handle: Option<GlassSurfaceHandle>,
}

impl std::fmt::Debug for GlassSurface {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GlassSurface")
            .field("id", &self.id)
            .field("material", &self.material)
            .field("elevation", &self.elevation)
            .field("reduced_transparency", &self.reduced_transparency)
            .field("radius", &self.radius)
            .field("shadow", &self.shadow)
            .field("enabled", &self.enabled)
            .finish_non_exhaustive()
    }
}

impl GlassSurface {
    /// New frosted surface with element `id`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>) -> GlassSurface {
        GlassSurface {
            id: id.into(),
            theme: None,
            material: GlassMaterial::frosted(),
            elevation: None,
            reduced_transparency: false,
            radius: None,
            shadow: None,
            enabled: true,
            child: None,
            handle: None,
        }
    }

    /// Surface material (default [`GlassMaterial::frosted`]). A
    /// material that fails [`GlassMaterial::validate`] is reported as
    /// `invalid_material` and painted as an opaque tint.
    #[must_use]
    pub fn material(mut self, material: GlassMaterial) -> GlassSurface {
        self.material = material;
        self.elevation = None;
        self
    }

    /// Material and shadow of a surface elevation level
    /// ([`Elevation::material`] on the surface's theme), replacing
    /// [`Self::material`]. [`Self::shadow`] still overrides the
    /// level's shadow.
    #[must_use]
    pub fn elevation(mut self, level: Elevation) -> GlassSurface {
        self.elevation = Some(ElevationTransition::new(level));
        self
    }

    /// Material sampled from `transition` at render time, replacing
    /// [`Self::material`]. While it runs the surface requests
    /// animation frames; a settled transition requests none.
    #[must_use]
    pub fn transition(mut self, transition: &ElevationTransition) -> GlassSurface {
        self.elevation = Some(*transition);
        self
    }

    /// Material to paint at `now`, and whether it is still animating.
    fn material_at(&self, theme: &Theme, now: Instant) -> (GlassMaterial, bool) {
        let (mut material, animating) = match &self.elevation {
            None => (self.material, false),
            Some(transition) => (
                transition.material_at(theme, now),
                !transition.is_finished_at(now),
            ),
        };
        if self.reduced_transparency {
            material.reduced_transparency = true;
        }
        (material, animating)
    }

    /// Paint an opaque tint instead of glass, whatever the material
    /// says (default false: the material's own flag decides). This is
    /// how an elevated surface follows a reduced-transparency setting.
    #[must_use]
    pub fn reduced_transparency(mut self, reduced: bool) -> GlassSurface {
        self.reduced_transparency = reduced;
        self
    }

    /// Corner radius from a theme token, replacing the material's.
    #[must_use]
    pub fn radius(mut self, radius: Radius) -> GlassSurface {
        self.radius = Some(radius);
        self
    }

    /// Shadow from a theme token, replacing the material's
    /// ([`ShadowLevel::None`] removes it).
    #[must_use]
    pub fn shadow(mut self, level: ShadowLevel) -> GlassSurface {
        self.shadow = Some(level);
        self
    }

    /// Whether to build glass at all (default true). When false the
    /// surface is still painted, as an opaque tint.
    #[must_use]
    pub fn enabled(mut self, enabled: bool) -> GlassSurface {
        self.enabled = enabled;
        self
    }

    /// Surface content. A later call replaces it.
    #[must_use]
    pub fn child(mut self, child: impl IntoElement) -> GlassSurface {
        self.child = Some(child.into_any_element());
        self
    }

    /// Report the status to `handle` on every render.
    #[must_use]
    pub fn track(mut self, handle: &GlassSurfaceHandle) -> GlassSurface {
        self.handle = Some(handle.clone());
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> GlassSurface {
        self.theme = Some(theme);
        self
    }

    /// Status and matching effect for a window with `capabilities`.
    #[cfg(test)]
    fn resolve(
        &self,
        theme: &Theme,
        capabilities: GlassCapabilities,
    ) -> (GlassSurfaceStatus, EffectConfig) {
        let (material, _) = self.material_at(theme, Instant::now());
        self.resolve_material(material, theme, capabilities)
    }

    /// [`Self::resolve`] for an already sampled `material`.
    fn resolve_material(
        &self,
        mut material: GlassMaterial,
        theme: &Theme,
        capabilities: GlassCapabilities,
    ) -> (GlassSurfaceStatus, EffectConfig) {
        let high_contrast = crate::accessibility::effective_high_contrast();
        let status =
            GlassSurfaceStatus::evaluate(self.enabled, &material, capabilities, high_contrast);
        if let Some(level) = self.shadow {
            material.shadow = Some(ShadowConfig::elevation(level));
        }
        let mut effect = match status.state {
            GlassSurfaceState::Live => material.resolve_with_high_contrast(theme, false, false),
            GlassSurfaceState::Fallback => material.resolve_with_capabilities(
                theme,
                false,
                GlassCapabilities {
                    tint_only: true,
                    ..GlassCapabilities::default()
                },
            ),
            GlassSurfaceState::Off if status.reason == "high_contrast" => {
                material.to_effect_high_contrast(theme)
            }
            GlassSurfaceState::Off => material.to_effect_reduced(theme),
        };
        // Set after resolving: the token value already carries the
        // theme and density scale that resolving applies to the
        // material's own radius, and must not be scaled twice.
        if let Some(radius) = self.radius {
            effect = effect.radius(f32::from(theme.tokens.radius(radius)));
        }
        (status, effect)
    }
}

impl gpui::RenderOnce for GlassSurface {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme.take());
        let (material, animating) = self.material_at(&theme, Instant::now());
        if animating {
            crate::motion::request_frame_coalesced(window);
        }
        let (status, effect) = self.resolve_material(material, &theme, glass_capabilities(window));
        if let Some(handle) = &self.handle {
            handle.record(status, cx);
        }
        let child = self.child.unwrap_or_else(|| div().into_any_element());
        wrap_accessible(
            EffectView::new(self.id, child, effect)
                .theme(theme)
                .into_any_element(),
            AccessibilityInfo::for_role(SemanticRole::Group),
            None,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tokens::Density;
    use gpui::{Context, ParentElement, Render, TestAppContext};
    use std::cell::Cell;
    use std::rc::Rc;

    const SHADER: GlassCapabilities = GlassCapabilities {
        custom_optics: true,
        backdrop_blur: true,
        tint_only: false,
    };
    const FX_BLUR: GlassCapabilities = GlassCapabilities {
        custom_optics: false,
        backdrop_blur: true,
        tint_only: false,
    };
    const TINT_ONLY: GlassCapabilities = GlassCapabilities {
        custom_optics: false,
        backdrop_blur: false,
        tint_only: true,
    };

    fn background_alpha(effect: &EffectConfig, theme: &Theme) -> f32 {
        effect
            .background
            .map_or(0.0, |color| color.resolve(theme).a)
    }

    #[test]
    fn status_follows_capabilities_and_configuration() {
        use GlassSurfaceState::{Fallback, Live, Off};
        let glass = GlassMaterial::clear();
        let reduced = glass.reduced_transparency(true);
        let invalid = glass.blur(f32::NAN);
        let cases = [
            (true, glass, SHADER, Live, "shader"),
            (true, glass, FX_BLUR, Live, "fx_blur"),
            (true, glass, TINT_ONLY, Fallback, "tint_only"),
            (true, reduced, SHADER, Off, "reduced_transparency"),
            (true, reduced, FX_BLUR, Off, "reduced_transparency"),
            (true, reduced, TINT_ONLY, Off, "reduced_transparency"),
            (false, glass, SHADER, Off, "disabled"),
            (false, glass, TINT_ONLY, Off, "disabled"),
            (false, reduced, SHADER, Off, "disabled"),
            (true, invalid, SHADER, Off, "invalid_material"),
        ];
        let theme = Theme::light();
        for (enabled, material, capabilities, state, reason) in cases {
            let (status, effect) = GlassSurface::new("surface")
                .material(material)
                .enabled(enabled)
                .resolve(&theme, capabilities);
            assert_eq!(status, GlassSurfaceStatus { state, reason });
            assert_eq!(
                effect.backdrop_blur.is_some(),
                state == Live,
                "only live glass samples the backdrop ({reason})"
            );
        }

        let mut hc_cfg = crate::config::PlainUIConfig::new();
        hc_cfg.accessibility.high_contrast = crate::accessibility::HighContrastPreference::On;
        let hc_cfg = Rc::new(hc_cfg);
        let (hc_status, hc_effect) = crate::config::with_scoped_config(&hc_cfg, || {
            GlassSurface::new("surface")
                .material(glass)
                .resolve(&Theme::high_contrast_dark(), SHADER)
        });
        assert_eq!(
            hc_status,
            GlassSurfaceStatus {
                state: Off,
                reason: "high_contrast",
            }
        );
        assert!(hc_effect.backdrop_blur.is_none());
        assert!(hc_effect.custom_shader.is_none());
        assert!(
            (background_alpha(&hc_effect, &Theme::high_contrast_dark()) - 1.0).abs() < f32::EPSILON
        );
    }

    #[test]
    fn surfaces_without_a_backdrop_stay_readable() {
        // Clear glass has the faintest preset tint (0.06).
        let surface = GlassSurface::new("surface").material(GlassMaterial::clear());
        for theme in [Theme::light(), Theme::dark()] {
            let (_, fallback) = surface.resolve(&theme, TINT_ONLY);
            assert!(background_alpha(&fallback, &theme) >= 0.85);
            let off = GlassSurface::new("surface")
                .material(GlassMaterial::clear())
                .enabled(false);
            let (_, off) = off.resolve(&theme, SHADER);
            assert!(background_alpha(&off, &theme) >= 0.92);
        }
    }

    #[test]
    fn invalid_materials_are_reported_and_painted_opaque() {
        let base = GlassMaterial::frosted();
        let theme = Theme::light();
        for material in [
            base.blur(f32::NAN),
            base.refraction(f32::INFINITY),
            base.radius(-4.0),
            base.radius(f32::NAN),
            base.opacity(1.5),
        ] {
            let (status, effect) = GlassSurface::new("surface")
                .material(material)
                .resolve(&theme, SHADER);
            assert_eq!(status.state, GlassSurfaceState::Off);
            assert_eq!(status.reason, "invalid_material");
            assert!(background_alpha(&effect, &theme) >= 0.92);
            assert!(effect.radius.is_some_and(|r| r.is_finite() && r >= 0.0));
        }
    }

    #[test]
    fn radius_and_shadow_come_from_theme_tokens() {
        let mut theme = Theme::light();
        // Non-default tokens and density: neither a hard-coded value
        // nor a radius scaled twice can match.
        theme.tokens.density = Density::Compact;
        theme.tokens.radius_md = 9.0;
        theme.tokens.radius_xl = 21.0;
        theme.tokens.shadows.lg.blur_radius = 33.0;
        let surface = GlassSurface::new("surface")
            .radius(Radius::Xl)
            .shadow(ShadowLevel::Lg);
        let expected_radius = f32::from(theme.tokens.radius(Radius::Xl));
        let expected_shadow = theme.tokens.shadow(ShadowLevel::Lg, theme.colors.shadow);
        for capabilities in [SHADER, FX_BLUR, TINT_ONLY] {
            let (_, effect) = surface.resolve(&theme, capabilities);
            assert_eq!(effect.radius, Some(expected_radius));
            assert_eq!(effect.resolved_shadows(&theme), expected_shadow);
        }
        let (_, flat) = surface.shadow(ShadowLevel::None).resolve(&theme, SHADER);
        assert_eq!(flat.resolved_shadows(&theme), Vec::new());
    }

    #[test]
    fn untouched_tokens_match_glass_ext() {
        let theme = Theme::dark();
        let material = GlassMaterial::liquid();
        let (_, effect) = GlassSurface::new("surface")
            .material(material)
            .resolve(&theme, SHADER);
        assert_eq!(effect, material.to_effect(&theme));
    }

    #[test]
    fn elevation_derives_the_material_and_shadow() {
        let theme = Theme::dark();
        for level in Elevation::ALL {
            let (status, effect) = GlassSurface::new("surface")
                .elevation(level)
                .resolve(&theme, SHADER);
            assert_eq!(
                status,
                GlassSurfaceStatus::new(GlassSurfaceState::Live, "shader")
            );
            assert_eq!(
                effect,
                level.material(&theme).to_effect(&theme),
                "{}",
                level.name()
            );
            let shadow = theme
                .tokens
                .shadow(level.profile(&theme).shadow, theme.colors.shadow);
            assert_eq!(effect.resolved_shadows(&theme), shadow);
        }
    }

    #[test]
    fn the_last_material_source_wins_and_shadow_still_overrides() {
        let theme = Theme::light();
        let frosted = GlassMaterial::frosted();
        let explicit = GlassSurface::new("surface")
            .elevation(Elevation::Modal)
            .material(frosted);
        assert_eq!(
            explicit.resolve(&theme, SHADER).1,
            frosted.to_effect(&theme)
        );
        let elevated = GlassSurface::new("surface")
            .material(frosted)
            .elevation(Elevation::Dock);
        assert_eq!(
            elevated.resolve(&theme, SHADER).1,
            Elevation::Dock.material(&theme).to_effect(&theme)
        );
        let (_, flat) = elevated.shadow(ShadowLevel::None).resolve(&theme, SHADER);
        assert_eq!(flat.resolved_shadows(&theme), Vec::new());
    }

    #[test]
    fn elevated_surfaces_follow_reduced_transparency() {
        let theme = Theme::light();
        for level in Elevation::ALL {
            let (status, effect) = GlassSurface::new("surface")
                .elevation(level)
                .reduced_transparency(true)
                .resolve(&theme, SHADER);
            assert_eq!(status.reason, "reduced_transparency");
            assert!(background_alpha(&effect, &theme) >= 0.92);
            // The level's shadow is kept on the opaque path.
            let shadow = theme
                .tokens
                .shadow(level.profile(&theme).shadow, theme.colors.shadow);
            assert_eq!(effect.resolved_shadows(&theme), shadow);
        }
    }

    #[test]
    fn a_settled_transition_paints_its_level() {
        let theme = Theme::light();
        let now = Instant::now();
        let mut transition = ElevationTransition::new(Elevation::Raised);
        transition.set_at(
            Elevation::Panel,
            &theme,
            crate::motion::MotionPreference::Disabled,
            now,
        );
        let surface = GlassSurface::new("surface").transition(&transition);
        let (material, animating) = surface.material_at(&theme, now);
        assert!(!animating, "reduced motion must not request frames");
        assert_eq!(material, Elevation::Panel.material(&theme));

        transition.set_at(
            Elevation::Modal,
            &theme,
            crate::motion::MotionPreference::Full,
            now,
        );
        let (_, animating) = GlassSurface::new("surface")
            .transition(&transition)
            .material_at(&theme, now);
        assert!(animating);
    }

    struct Root {
        handle: GlassSurfaceHandle,
        enabled: bool,
    }

    impl Render for Root {
        fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let reason = self.handle.status(cx).reason;
            div().child(reason).child(
                GlassSurface::new("surface")
                    .enabled(self.enabled)
                    .track(&self.handle)
                    .child("content"),
            )
        }
    }

    #[gpui::test]
    fn handle_reports_the_rendered_status_and_notifies_on_change(cx: &mut TestAppContext) {
        let handle = cx.update(GlassSurfaceHandle::new);
        assert_eq!(cx.update(|cx| handle.status(cx)).reason, "not_rendered");
        let notified = Rc::new(Cell::new(0));
        let count = notified.clone();
        cx.update(|cx| {
            cx.observe(&handle.0, move |_, _| count.set(count.get() + 1))
                .detach();
        });

        let (root, cx) = cx.add_window_view(|_window, _cx| Root {
            handle: handle.clone(),
            enabled: true,
        });
        cx.run_until_parked();
        // The test platform has no fx renderer.
        let status = cx.update(|_, cx| handle.status(cx));
        assert_eq!(status.state, GlassSurfaceState::Fallback);
        assert_eq!(status.reason, "tint_only");
        assert_eq!(notified.get(), 1);

        root.update(cx, |_, cx| cx.notify());
        cx.run_until_parked();
        assert_eq!(notified.get(), 1, "an unchanged status must not notify");

        root.update(cx, |root, cx| {
            root.enabled = false;
            cx.notify();
        });
        cx.run_until_parked();
        assert_eq!(cx.update(|_, cx| handle.status(cx)).reason, "disabled");
        assert_eq!(notified.get(), 2);
    }
}
