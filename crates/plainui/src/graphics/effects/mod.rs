//! Visual Effects Engine: shared gradients, layered shadows,
//! glass/glow compositions, transforms, and colour filters for
//! every PlainUI component and raw GPUI element.
//!
//! Capability truth (vendored GPUI 0.2.2 + PlainUI fx patch):
//! **real everywhere** — linear gradients (two-stop `Background`),
//! advanced gradient textures, box shadows, opacity, paint
//! translation, borders/radii. **Real where `Window::fx_supported()`**
//! (DirectX on Windows in this tree): subtree
//! scale/rotation/skew, content blur, backdrop blur, colour
//! filters — all via capture-and-composite through the fx
//! shader. **Skipped + reported** elsewhere (Metal/test, and
//! Blade/Linux where no Blade renderer is vendored): those
//! parts degrade to the translucent/identity
//! composition, never a fake look-alike. "Glass" is frosted where
//! supported and a documented translucent composition where not;
//! "glow" is layered same-colour shadows. See
//! `RENDERING_CAPABILITIES.md`.
//!
//! Precedence: [`EffectConfig`] values compose field-wise
//! ([`EffectConfig::merged`]); explicit builders win over
//! component-config effects, which win over TOML
//! `[components.*]` defaults, which win over the built-in
//! defaults (none). Disabled/loading components: effects are
//! surface data — components that skip motion while disabled
//! (Button) also skip their configured effect wrapper.

use crate::effects::GradientDirection::{
    Angle, ToBottom, ToBottomLeft, ToBottomRight, ToLeft, ToRight, ToTop, ToTopLeft, ToTopRight,
};

mod capabilities;
mod config;
mod ext;
mod glass_config;
mod gradient;
mod transform_filter;
mod transition;
mod view;
pub use capabilities::{BlendMode, BlurQuality, EffectCapabilities, InnerShadowConfig};
pub use config::{EffectConfig, apply_effect};
pub(crate) use config::{to_gpui_matrix, transformed_bounds};
pub use ext::{Effect, EffectExt};
pub use glass_config::GlassConfig;
pub use gradient::{
    AdvancedGradientConfig, GradientConfig, GradientDirection, GradientInterpolation,
    GradientMeshConfig, GradientShape, GradientStop, HueInterpolation,
};
pub use transform_filter::{ColorFilterConfig, ShadowConfig, TransformConfig};
pub use transition::{TransitionLayout, TransitionView, interpolate_effect};
pub use view::{EffectLayout, EffectView};
