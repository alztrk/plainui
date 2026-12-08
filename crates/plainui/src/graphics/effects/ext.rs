//! ext (split from `effects.rs`; see the parent module docs).

use crate::effects::GradientDirection::*;
use crate::motion::{Interpolate, Property, Transition, sanitize};
use crate::style::StyleColor;
use crate::theme::Theme;
use crate::tokens::ShadowLevel;
use gpui::{
    AbsoluteLength, AnyElement, App, Background, Bounds, BoxShadow, Corners, Display, Element,
    ElementId, GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId, Pixels, Point,
    Position, Refineable, Style as GpuiStyle, StyleRefinement, Styled, Window, div,
    linear_color_stop, linear_gradient, point, px,
};
use std::time::{Duration, Instant};

use super::capabilities::*;
use super::config::*;
use super::glass_config::*;
use super::gradient::*;
use super::transform_filter::*;
use super::transition::*;
use super::view::*;
use super::*;

/// Extension trait: apply an effect stack to any element
/// (PlainUI components and raw GPUI elements alike). The `id` is
/// the wrapper's element identity (unique among siblings).
pub trait EffectExt: Sized {
    /// Attach an effect stack.
    fn effect(self, id: impl Into<ElementId>, config: EffectConfig) -> Effect<Self>;
    /// Attach a named effect from the active config
    /// (`[effects.<name>]` / [`crate::config::PlainUIConfig::effect_preset`]);
    /// an unknown name resolves to the empty effect (documented
    /// fallback — no visual change, never a panic).
    fn effect_preset(self, id: impl Into<ElementId>, name: &str) -> Effect<Self>;
    /// Attach a transform (translate/opacity rendered;
    /// scale/rotate capability-gated).
    fn transform(self, id: impl Into<ElementId>, transform: TransformConfig) -> Effect<Self>;
}

impl<E> EffectExt for E
where
    E: IntoElement + 'static,
{
    fn effect(self, id: impl Into<ElementId>, config: EffectConfig) -> Effect<Self> {
        Effect {
            child: self,
            id: id.into(),
            config,
            transform: TransformConfig::new(),
            theme_override: None,
        }
    }

    fn effect_preset(self, id: impl Into<ElementId>, name: &str) -> Effect<Self> {
        let config = crate::config::current()
            .effect_named(name)
            .unwrap_or_default();
        self.effect(id, config)
    }

    fn transform(self, id: impl Into<ElementId>, transform: TransformConfig) -> Effect<Self> {
        let mut effect = self.effect(
            id,
            EffectConfig::new().translate(transform.translate_x, transform.translate_y),
        );
        effect.transform = transform;
        effect
    }
}

/// Element with an effect stack attached (see [`EffectExt`]).
pub struct Effect<E> {
    pub(super) child: E,
    pub(super) id: ElementId,
    pub(super) config: EffectConfig,
    pub(super) transform: TransformConfig,
    pub(super) theme_override: Option<Theme>,
}

impl<E> std::fmt::Debug for Effect<E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Effect").finish_non_exhaustive()
    }
}

impl<E> Effect<E> {
    /// Explicit theme for resolving effect colours.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Effect<E> {
        // Stored on the wrapper and forwarded in `into_element`
        // via a thread-local-free field: kept simple by carrying
        // it on the EffectView built there.
        self.theme_override = Some(theme);
        self
    }
}

impl<E> IntoElement for Effect<E>
where
    E: IntoElement + 'static,
{
    type Element = EffectView;

    fn into_element(self) -> EffectView {
        let element = self.child.into_element();
        let mut view = EffectView::new(self.id.clone(), element.into_any_element(), self.config)
            .transform(self.transform);
        if let Some(theme) = self.theme_override.clone() {
            view = view.theme(theme);
        }
        view
    }
}
