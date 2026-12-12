//! User custom fragment shaders (DirectX backend).
//!
//! A [`ShaderConfig`] carries HLSL source for a `custom_fragment`
//! entry point plus up to 8 `float4` uniforms. PlainUI prepends
//! [`CUSTOM_QUAD_PRELUDE`] (globals, quad struct, sprite texture)
//! and the vendored GPUI DirectX renderer compiles the result
//! once per distinct source (pipeline cache keyed by content
//! hash); compile errors are logged once and the quad is skipped
//! — never faked with a substitute effect.
//!
//! Contract (what your fragment shader sees):
//! - `Texture2D<float4> t_sprite : register(t0)` — captured
//!   content (backdrop region or captured subtree), straight
//!   viewport UVs via `src / global_viewport_size`.
//! - `SamplerState s_sprite : register(s0)`.
//! - `StructuredBuffer<CustomQuad> custom_quads : register(t1)` —
//!   per-quad data; read `custom_quads[quad_id].uniforms[i]`.
//! - `cbuffer GlobalParams : register(b0)` — `global_viewport_size`.
//! - Entry: `float4 custom_fragment(float4 position : SV_Position,
//!   float2 src : TEXCOORD0, uint quad_id : TEXCOORD1) : SV_Target`
//!   where `src` is pixel coordinates in the capture texture and
//!   output is premultiplied-alpha colour (the fx pipeline's
//!   blend state is premultiplied).
//!
//! Unsupported outside DirectX/Windows in this tree — Metal
//! and Blade report custom shaders unavailable (no Blade
//! renderer is vendored; capability-gated, and effects fall
//! back to the built-in fx path only where fx is supported).
//! User shader code is not a
//! sandbox: it runs with GPU resource access bounded only by the
//! fixed bindings above.

/// Declarations prepended to every user fragment shader.
pub const CUSTOM_QUAD_PRELUDE: &str = r"
cbuffer GlobalParams : register(b0) {
    float4 gamma_ratios;
    float2 global_viewport_size;
    float grayscale_enhanced_contrast;
    uint _pad;
};
Texture2D<float4> t_sprite : register(t0);
SamplerState s_sprite : register(s0);
Texture2D<float4> t_user : register(t2);
SamplerState s_user : register(s1);
Texture2D<float4> t_user2 : register(t3);
SamplerState s_user2 : register(s2);
Texture2D<float4> t_user3 : register(t4);
SamplerState s_user3 : register(s3);
struct Bounds { float2 origin; float2 size; };
struct Corners { float top_left; float top_right; float bottom_right; float bottom_left; };
struct TransformationMatrix { float2x2 rotation_scale; float2 translation; };
struct CustomQuad {
    uint order;
    uint shader_hash_lo;
    uint shader_hash_hi;
    uint uniform_count;
    uint uniform_offset;
    uint texture_hash_lo; uint texture_hash_hi; uint sampler_packed;
    Bounds bounds;
    Bounds content_mask;
    Bounds source_bounds;
    Corners corner_radii;
    TransformationMatrix transform;
    TransformationMatrix transform_inv;
    float opacity;
    uint pad3; uint pad4; uint pad5;
    uint texture2_hash_lo; uint texture2_hash_hi; uint sampler2_packed;
    uint texture3_hash_lo; uint texture3_hash_hi; uint sampler3_packed;
    float4 uniforms[8];
};
StructuredBuffer<CustomQuad> custom_quads : register(t1);
";

/// Built-in alpha-mask fragment (used when an `EffectConfig`
/// has a mask but no user shader). Uniforms:
/// `u[0].x` = kind (0 texture-alpha, 1 texture-luminance,
/// 2 inverted-alpha, 3 inverted-luminance, 4 linear-gradient,
/// 5 radial-gradient), `u[1]` = uv offset.xy + scale.zw,
/// gradient kinds: `u[2]` = direction.xy + center.zw,
/// `u[3]` = from colour (straight RGBA), `u[4]` = to colour,
/// `u[5].x` = radius. Premultiplied in/out.
pub const MASK_FRAGMENT: &str = r"
float4 custom_fragment(float4 position : SV_Position, float2 src : TEXCOORD0, uint quad_id : TEXCOORD1) : SV_Target {
    CustomQuad q = custom_quads[quad_id];
    float2 uv = src / global_viewport_size;
    float4 col = t_sprite.Sample(s_sprite, uv);
    float kind = q.uniforms[0].x;
    float m = 0.0;
    if (kind < 3.5) {
        float2 muv = q.uniforms[1].xy + uv * q.uniforms[1].zw;
        float4 tx = t_user.Sample(s_user, muv);
        float lum = dot(tx.rgb, float3(0.299, 0.587, 0.114));
        m = (kind < 0.5) ? tx.a : (kind < 1.5) ? lum * tx.a : (kind < 2.5) ? (1.0 - tx.a) : (1.0 - lum) * tx.a;
        if (kind > 2.5) { m = (1.0 - lum); }
    } else if (kind < 4.5) {
        float2 dir = q.uniforms[2].xy;
        float t = dot(uv - q.uniforms[2].zw, dir);
        float4 g = lerp(q.uniforms[3], q.uniforms[4], saturate(t));
        m = g.a;
    } else {
        float2 d = uv - q.uniforms[2].zw;
        float t = saturate(length(d) / max(q.uniforms[5].x, 0.0001));
        float4 g = lerp(q.uniforms[3], q.uniforms[4], t);
        m = g.a;
    }
    col.a *= saturate(m);
    return col;
}
";

/// Built-in refraction/distortion fragment: displaces the
/// captured-content UV by a vector field sampled from
/// `t_user` (RG = offset in [-1, 1] after `*2-1`, B = optional
/// strength mask), scaled by `uniforms[0].x` (strength) and
/// `uniforms[0].y` (aspect correction). This is a general
/// texture-coordinate displacement primitive — not a glass
/// material (no Fresnel/lens/specular terms).
pub const REFRACTION_FRAGMENT: &str = r"
float4 custom_fragment(float4 position : SV_Position, float2 src : TEXCOORD0, uint quad_id : TEXCOORD1) : SV_Target {
    CustomQuad q = custom_quads[quad_id];
    float2 uv = src / global_viewport_size;
    float4 field = t_user.Sample(s_user, uv);
    float2 offset = (field.rg * 2.0 - 1.0) * q.uniforms[0].x;
    offset.y *= q.uniforms[0].y;
    float2 duv = uv + offset * field.b;
    return t_sprite.Sample(s_sprite, saturate(duv));
}
";

/// Built-in glass fragment (used by `crate::glass::GlassMaterial`):
/// a real optical surface over the backdrop copy in `t_sprite`
/// (the backdrop custom-quad path). Per pixel it computes the
/// rounded-rect SDF from `q.bounds`/`q.corner_radii`, displaces
/// the backdrop UV toward the centre near the edges (lens
/// refraction scaled by `thickness`), blurs with a multi-tap
/// gaussian (5/13/21 taps by quality), splits RGB radially
/// (chromatic aberration), grades saturation/contrast, mixes
/// the tint, adds procedural grain, a Fresnel-style edge light
/// and a specular sheen from the configured light direction,
/// and edge ambient occlusion from the slab thickness.
/// Uniforms: `u[0]` = tint straight RGBA, `u[1]` = blur px,
/// saturation, contrast, opacity; `u[2]` = refraction px,
/// thickness px, chromatic px, noise amount; `u[3]` = fresnel,
/// specular, sheen, edge width px; `u[4]` = light dir xy,
/// quality (0 low, 1 medium, 2 high), unused. Premultiplied
/// in/out. DirectX only (capability-gated like all custom
/// shaders); the fx backdrop path is the fallback elsewhere.
pub const GLASS_FRAGMENT: &str = r"
float4 plainui_glass_blur(float2 uv, float radius, float quality) {
    float2 texel = 1.0 / global_viewport_size;
    float4 acc = t_sprite.Sample(s_sprite, uv) * 0.4;
    if (quality < 0.5) {
        float2 o = float2(radius, 0.0) * texel;
        float2 p = float2(0.0, radius) * texel;
        acc += t_sprite.Sample(s_sprite, uv + o) * 0.15;
        acc += t_sprite.Sample(s_sprite, uv - o) * 0.15;
        acc += t_sprite.Sample(s_sprite, uv + p) * 0.15;
        acc += t_sprite.Sample(s_sprite, uv - p) * 0.15;
        return acc;
    }
    acc = t_sprite.Sample(s_sprite, uv) * 0.22;
    float2 hx = float2(radius * 0.5, 0.0) * texel;
    float2 hy = float2(0.0, radius * 0.5) * texel;
    float2 fx = float2(radius, 0.0) * texel;
    float2 fy = float2(0.0, radius) * texel;
    float2 dg = float2(radius * 0.7, radius * 0.7) * texel;
    acc += t_sprite.Sample(s_sprite, uv + hx) * 0.09;
    acc += t_sprite.Sample(s_sprite, uv - hx) * 0.09;
    acc += t_sprite.Sample(s_sprite, uv + hy) * 0.09;
    acc += t_sprite.Sample(s_sprite, uv - hy) * 0.09;
    acc += t_sprite.Sample(s_sprite, uv + fx) * 0.06;
    acc += t_sprite.Sample(s_sprite, uv - fx) * 0.06;
    acc += t_sprite.Sample(s_sprite, uv + fy) * 0.06;
    acc += t_sprite.Sample(s_sprite, uv - fy) * 0.06;
    acc += t_sprite.Sample(s_sprite, uv + dg) * 0.045;
    acc += t_sprite.Sample(s_sprite, uv - dg) * 0.045;
    acc += t_sprite.Sample(s_sprite, uv + float2(dg.x, -dg.y)) * 0.045;
    acc += t_sprite.Sample(s_sprite, uv - float2(dg.x, -dg.y)) * 0.045;
    if (quality < 1.5) {
        return acc;
    }
    // High tier: reweight to a 21-tap two-ring kernel.
    acc = t_sprite.Sample(s_sprite, uv) * 0.14;
    for (int i = 0; i < 8; i++) {
        float a = float(i) * 0.78539816;
        float2 dir = float2(cos(a), sin(a));
        acc += t_sprite.Sample(s_sprite, uv + dir * radius * 0.5 * texel) * 0.055;
        acc += t_sprite.Sample(s_sprite, uv + dir * radius * texel) * 0.035;
    }
    acc += t_sprite.Sample(s_sprite, uv + fx * 1.6) * 0.035;
    acc += t_sprite.Sample(s_sprite, uv - fx * 1.6) * 0.035;
    acc += t_sprite.Sample(s_sprite, uv + fy * 1.6) * 0.035;
    acc += t_sprite.Sample(s_sprite, uv - fy * 1.6) * 0.035;
    return acc;
}
float plainui_glass_hash(float2 p) {
    float3 p3 = frac(float3(p.xyx) * 0.1031);
    p3 += dot(p3, p3.yzx + 33.33);
    return frac((p3.x + p3.y) * p3.z);
}
float4 custom_fragment(float4 position : SV_Position, float2 src : TEXCOORD0, uint quad_id : TEXCOORD1) : SV_Target {
    CustomQuad q = custom_quads[quad_id];
    float2 uv = src / global_viewport_size;
    float2 texel = 1.0 / global_viewport_size;
    float2 p = src - q.bounds.origin;
    float2 c = q.bounds.size * 0.5;
    float r = (p.x < c.x) ? ((p.y < c.y) ? q.corner_radii.top_left : q.corner_radii.bottom_left)
                          : ((p.y < c.y) ? q.corner_radii.top_right : q.corner_radii.bottom_right);
    float2 qq = abs(p - c) - (c - r);
    float sdf = length(max(qq, 0.0)) + min(max(qq.x, qq.y), 0.0) - r;
    float coverage = smoothstep(0.5, -0.5, sdf);
    if (coverage <= 0.0) {
        return float4(0.0, 0.0, 0.0, 0.0);
    }
    float edge_dist = min(-sdf, 10000.0);
    float2 n = (p - c) / max(c, float2(1.0, 1.0));
    float radial = saturate(length(n));
    float refr_px = q.uniforms[2].x;
    float thickness = q.uniforms[2].y;
    float falloff = exp(-edge_dist / max(thickness, 1.0));
    float2 inward = normalize(c - p + float2(0.0001, 0.0));
    float2 refr_uv = uv + inward * (refr_px * falloff) * texel;
    float2 ca_dir = normalize(p - c + float2(0.0001, 0.0));
    float2 ca_off = ca_dir * (q.uniforms[2].z * radial * radial) * texel;
    float blur_px = q.uniforms[1].x;
    float quality = q.uniforms[4].z;
    float4 col_r = plainui_glass_blur(refr_uv + ca_off, blur_px, quality);
    float4 col_g = plainui_glass_blur(refr_uv, blur_px, quality);
    float4 col_b = plainui_glass_blur(refr_uv - ca_off, blur_px, quality);
    float4 col = float4(col_r.r, col_g.g, col_b.b, col_g.a);
    float alpha = max(col.a, 0.0001);
    float3 straight = col.rgb / alpha;
    float sat = q.uniforms[1].y;
    float contrast = q.uniforms[1].z;
    float lum = dot(straight, float3(0.299, 0.587, 0.114));
    straight = lerp(float3(lum, lum, lum), straight, sat);
    straight = saturate((straight - 0.5) * contrast + 0.5);
    float4 tint = q.uniforms[0];
    straight = lerp(straight, tint.rgb, saturate(tint.a));
    straight += (plainui_glass_hash(floor(src)) - 0.5) * q.uniforms[2].w;
    straight = saturate(straight);
    float edge_w = max(q.uniforms[3].w, 0.5);
    float edge_band = exp(-edge_dist / edge_w);
    float2 light_dir = normalize(q.uniforms[4].xy + float2(0.0001, 0.0));
    float2 ndir = normalize(n + float2(0.0001, 0.0));
    float facing = saturate(dot(ndir, light_dir) * 0.5 + 0.5);
    float fresnel = q.uniforms[3].x;
    straight += fresnel * edge_band * edge_band * 0.35 * (0.35 + 0.65 * facing);
    straight += q.uniforms[3].y * pow(facing, 6.0) * (0.25 + 0.75 * edge_band) * 0.5;
    straight += q.uniforms[3].z * pow(facing, 2.0) * 0.12;
    float ao = 1.0 - 0.18 * exp(-edge_dist / max(thickness * 0.5, 1.0)) * saturate(thickness / 8.0);
    straight = saturate(straight * ao);
    float out_a = coverage * saturate(q.uniforms[1].w);
    return float4(straight * out_a, out_a);
}
";

/// Maximum `float4` uniform slots per custom shader.
pub const MAX_UNIFORMS: usize = 8;

/// Validation failures for a [`ShaderConfig`] (reported, never
/// silently dropped or replaced with a substitute effect).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShaderError {
    /// Source is empty (or whitespace only).
    EmptySource,
    /// Source does not mention the `custom_fragment` entry point.
    MissingEntryPoint,
    /// A uniform slot is set after an unset slot (`resolved_uniforms`
    /// would silently truncate there, dropping the later values).
    NonContiguousUniforms {
        /// First unset slot index.
        gap_at: usize,
        /// First set slot after the gap.
        set_at: usize,
    },
    /// Uniform slot index out of range (`>= MAX_UNIFORMS`).
    UniformOutOfRange {
        /// Offending slot index.
        index: usize,
    },
    /// HLSL compile diagnostic from the platform compiler.
    Compile(String),
    /// User texture dimensions exceed the renderer budget.
    TextureTooLarge {
        /// Width in pixels.
        width: u32,
        /// Height in pixels.
        height: u32,
    },
    /// User texture data is missing/truncated for its dimensions.
    UnsupportedTextureFormat,
    /// A texture binding was supplied without a custom shader.
    TextureWithoutShader,
    /// Custom shaders are not supported on this window's renderer.
    Unsupported,
}

impl core::fmt::Display for ShaderError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            ShaderError::EmptySource => write!(f, "shader source is empty"),
            ShaderError::MissingEntryPoint => {
                write!(f, "shader source has no `custom_fragment` entry point")
            }
            ShaderError::NonContiguousUniforms { gap_at, set_at } => write!(
                f,
                "uniform slots must be contiguous from 0 (gap at {gap_at}, set at {set_at})"
            ),
            ShaderError::UniformOutOfRange { index } => {
                write!(f, "uniform slot {index} out of range (max {MAX_UNIFORMS})")
            }
            ShaderError::Compile(message) => write!(f, "HLSL compile failed: {message}"),
            ShaderError::TextureTooLarge { width, height } => {
                write!(
                    f,
                    "shader texture {width}x{height} exceeds the 16384px budget"
                )
            }
            ShaderError::UnsupportedTextureFormat => {
                write!(f, "shader texture data missing or truncated")
            }
            ShaderError::TextureWithoutShader => {
                write!(f, "shader texture binding requires a custom shader")
            }
            ShaderError::Unsupported => {
                write!(f, "custom shaders unsupported on this platform")
            }
        }
    }
}

impl std::error::Error for ShaderError {}

/// Sampler filter mode (mag/min).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SamplerFilter {
    /// Nearest neighbour.
    Nearest,
    /// Linear interpolation (default).
    #[default]
    Linear,
}

/// Sampler mip filter mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SamplerMipFilter {
    /// No mip sampling (textures are uploaded without mips).
    #[default]
    None,
    /// Linear mip sampling (clamped to level 0 without mips).
    Linear,
}

/// Sampler address mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SamplerAddressMode {
    /// Clamp to edge (default).
    #[default]
    Clamp,
    /// Wrap (repeat).
    Wrap,
    /// Mirror repeat.
    Mirror,
}

/// Typed sampler configuration for user texture bindings
/// (immutable config; GPU sampler states are cached by value).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct SamplerConfig {
    /// Mag/min filter.
    pub filter: SamplerFilter,
    /// Mip filter.
    pub mip_filter: SamplerMipFilter,
    /// Address mode.
    pub address: SamplerAddressMode,
}

impl SamplerConfig {
    /// Default sampler: linear, no mips, clamp.
    #[must_use]
    pub const fn new() -> SamplerConfig {
        SamplerConfig {
            filter: SamplerFilter::Linear,
            mip_filter: SamplerMipFilter::None,
            address: SamplerAddressMode::Clamp,
        }
    }

    /// Nearest-neighbour filtering.
    #[must_use]
    pub const fn nearest(mut self) -> SamplerConfig {
        self.filter = SamplerFilter::Nearest;
        self
    }

    /// Linear filtering.
    #[must_use]
    pub const fn linear(mut self) -> SamplerConfig {
        self.filter = SamplerFilter::Linear;
        self
    }

    /// Wrap addressing.
    #[must_use]
    pub const fn wrap(mut self) -> SamplerConfig {
        self.address = SamplerAddressMode::Wrap;
        self
    }

    /// Mirror addressing.
    #[must_use]
    pub const fn mirror(mut self) -> SamplerConfig {
        self.address = SamplerAddressMode::Mirror;
        self
    }

    /// Packed form consumed by the renderer (bits 0-1 filter,
    /// 2-3 mip, 4-5 address).
    #[must_use]
    pub const fn packed(self) -> u32 {
        let filter = match self.filter {
            SamplerFilter::Nearest => 0,
            SamplerFilter::Linear => 1,
        };
        let mip = match self.mip_filter {
            SamplerMipFilter::None => 0,
            SamplerMipFilter::Linear => 1,
        };
        let address = match self.address {
            SamplerAddressMode::Clamp => 0,
            SamplerAddressMode::Wrap => 1,
            SamplerAddressMode::Mirror => 2,
        };
        filter | (mip << 2) | (address << 4)
    }
}

/// Maximum user-texture dimension (logical device pixels).
pub const MAX_SHADER_TEXTURE_DIMENSION: u32 = 16384;

const MAX_SHADER_TEXTURES: usize = 16;

struct TextureRegistryEntry {
    image: std::sync::Arc<gpui::RenderImage>,
    bytes: usize,
    last_used: u64,
}

thread_local! {
    static TEXTURE_LRU_TICK: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    /// Live user textures by image id (bounded LRU at 16 entries and
    /// configurable byte budget).
    static TEXTURE_REGISTRY: std::cell::RefCell<
        std::collections::HashMap<u64, TextureRegistryEntry>,
    > = std::cell::RefCell::new(std::collections::HashMap::new());
}

fn next_texture_tick() -> u64 {
    TEXTURE_LRU_TICK.with(|tick| {
        let next = tick.get().wrapping_add(1);
        tick.set(next);
        next
    })
}

fn image_byte_size(image: &gpui::RenderImage) -> usize {
    let sz = image.size(0);
    (usize::try_from(sz.width.0.max(0)).unwrap_or(0))
        .saturating_mul(usize::try_from(sz.height.0.max(0)).unwrap_or(0))
        .saturating_mul(4)
}

/// Register a user texture for shader binding and return its
/// (Copy) binding handle. The registry keeps the image alive;
/// at most 16 images are retained (evicting the least-recently-used
/// entry past the entry or byte cap).
#[must_use]
pub fn register_shader_texture(image: std::sync::Arc<gpui::RenderImage>) -> ShaderTextureBinding {
    ShaderTextureBinding::with_sampler(image, SamplerConfig::new())
}

/// A user texture bound to `t_user`/`s_user` in a custom shader.
/// Copy config: the image itself lives in a bounded registry
/// (see [`register_shader_texture`]); the binding carries its id
/// plus the sampler. The image is GPU-copied once per renderer
/// (cache keyed by image id).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ShaderTextureBinding {
    /// Registered image id (`RenderImage::id`).
    pub image_id: u64,
    /// Sampler state for the binding.
    pub sampler: SamplerConfig,
}

impl ShaderTextureBinding {
    /// Bind an image with the default sampler (registers it).
    #[must_use]
    pub fn new(image: std::sync::Arc<gpui::RenderImage>) -> ShaderTextureBinding {
        Self::with_sampler(image, SamplerConfig::new())
    }

    /// Bind an image with an explicit sampler (registers it).
    #[must_use]
    pub fn with_sampler(
        image: std::sync::Arc<gpui::RenderImage>,
        sampler: SamplerConfig,
    ) -> ShaderTextureBinding {
        let image_id = image.id.0 as u64;
        let bytes = image_byte_size(&image);
        let tick = next_texture_tick();
        TEXTURE_REGISTRY.with(|registry| {
            let mut registry = registry.borrow_mut();
            registry.insert(
                image_id,
                TextureRegistryEntry {
                    image,
                    bytes,
                    last_used: tick,
                },
            );
            while registry.len() > MAX_SHADER_TEXTURES {
                let Some(evict_id) = registry
                    .iter()
                    .filter(|(k, _)| **k != image_id)
                    .min_by_key(|(_, entry)| entry.last_used)
                    .map(|(k, _)| *k)
                else {
                    break;
                };
                registry.remove(&evict_id);
            }
            let budget_mb = crate::rendering::rendering_config().shader_cache_budget_mb;
            if budget_mb > 0 {
                let budget = (budget_mb as usize).saturating_mul(1024 * 1024);
                let mut total: usize = registry.values().map(|entry| entry.bytes).sum();
                while total > budget && registry.len() > 1 {
                    let Some(evict_id) = registry
                        .iter()
                        .filter(|(k, _)| **k != image_id)
                        .min_by_key(|(_, entry)| entry.last_used)
                        .map(|(k, _)| *k)
                    else {
                        break;
                    };
                    if let Some(removed) = registry.remove(&evict_id) {
                        total = total.saturating_sub(removed.bytes);
                    }
                }
            }
        });
        ShaderTextureBinding { image_id, sampler }
    }

    /// Resolve the registered image, if still retained.
    #[must_use]
    pub fn resolve(&self) -> Option<std::sync::Arc<gpui::RenderImage>> {
        let tick = next_texture_tick();
        TEXTURE_REGISTRY.with(|registry| {
            let mut registry = registry.borrow_mut();
            registry.get_mut(&self.image_id).map(|entry| {
                entry.last_used = tick;
                entry.image.clone()
            })
        })
    }

    /// Validate dimensions/data against the renderer budget.
    /// # Errors
    ///
    /// Returns [`ShaderError::UnsupportedTextureFormat`] if the image
    /// cannot be resolved, has zero dimensions, or its data is
    /// shorter than `width * height * 4` bytes, or
    /// [`ShaderError::TextureTooLarge`] when a dimension exceeds the
    /// renderer budget.
    pub fn validate(&self) -> Result<(), ShaderError> {
        let Some(image) = self.resolve() else {
            return Err(ShaderError::UnsupportedTextureFormat);
        };
        let size = image.size(0);
        let width = u32::try_from(size.width.0.max(0)).unwrap_or(0);
        let height = u32::try_from(size.height.0.max(0)).unwrap_or(0);
        if width == 0 || height == 0 {
            return Err(ShaderError::UnsupportedTextureFormat);
        }
        if width > MAX_SHADER_TEXTURE_DIMENSION || height > MAX_SHADER_TEXTURE_DIMENSION {
            return Err(ShaderError::TextureTooLarge { width, height });
        }
        match image.as_bytes(0) {
            Some(bytes) if bytes.len() >= (width * height * 4) as usize => Ok(()),
            _ => Err(ShaderError::UnsupportedTextureFormat),
        }
    }
}

/// Typed shader uniform value. Packing into the renderer's
/// `float4` uniform slots is explicit and documented: each
/// slot is a 16-byte `float4`; scalars/vectors/colors occupy
/// the leading components of one slot, matrices occupy one
/// slot per row (row-major). Bool packs as `1.0`/`0.0` (HLSL
/// `bool` in a `float4` array slot reads the x component).
/// Colours pack as straight-alpha sRGB components.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ShaderUniform {
    /// Single float (slot x).
    Scalar(f32),
    /// 2-component float.
    Vec2([f32; 2]),
    /// 3-component float.
    Vec3([f32; 3]),
    /// 4-component float.
    Vec4([f32; 4]),
    /// Signed integer (bit-cast into slot x).
    Int(i32),
    /// Unsigned integer (bit-cast into slot x).
    UInt(u32),
    /// Boolean (1.0/0.0 in slot x).
    Bool(bool),
    /// Colour (straight-alpha sRGB r,g,b,a).
    Color(gpui::Hsla),
    /// 2x2 matrix (2 slots, row-major).
    Mat2([[f32; 2]; 2]),
    /// 3x3 matrix (3 slots, row-major, each row in one slot).
    Mat3([[f32; 3]; 3]),
    /// 4x4 matrix (4 slots, row-major).
    Mat4([[f32; 4]; 4]),
}

impl ShaderUniform {
    /// Number of `float4` uniform slots this value occupies.
    #[must_use]
    pub const fn slot_count(&self) -> usize {
        match self {
            ShaderUniform::Mat2(_) => 2,
            ShaderUniform::Mat3(_) => 3,
            ShaderUniform::Mat4(_) => 4,
            _ => 1,
        }
    }

    /// Packed slot values (leading `slot_count` entries used).
    #[must_use]
    pub fn packed(&self) -> [[f32; 4]; 4] {
        let mut out = [[0.0f32; 4]; 4];
        match *self {
            ShaderUniform::Scalar(x) => out[0] = [x, 0.0, 0.0, 0.0],
            ShaderUniform::Vec2(v) => out[0] = [v[0], v[1], 0.0, 0.0],
            ShaderUniform::Vec3(v) => out[0] = [v[0], v[1], v[2], 0.0],
            ShaderUniform::Vec4(v) => out[0] = v,
            ShaderUniform::Int(v) => out[0] = [f32::from_bits(v.cast_unsigned()), 0.0, 0.0, 0.0],
            ShaderUniform::UInt(v) => out[0] = [f32::from_bits(v), 0.0, 0.0, 0.0],
            ShaderUniform::Bool(v) => out[0] = [if v { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0],
            ShaderUniform::Color(c) => {
                let rgba: gpui::Rgba = c.into();
                out[0] = [rgba.r, rgba.g, rgba.b, rgba.a];
            }
            ShaderUniform::Mat2(m) => {
                out[0] = [m[0][0], m[0][1], 0.0, 0.0];
                out[1] = [m[1][0], m[1][1], 0.0, 0.0];
            }
            ShaderUniform::Mat3(m) => {
                for (i, row) in m.iter().enumerate() {
                    out[i] = [row[0], row[1], row[2], 0.0];
                }
            }
            ShaderUniform::Mat4(m) => out = m,
        }
        out
    }

    /// Linear interpolation with another value of the same
    /// kind (motion integration; `None` on kind mismatch).
    /// Integers/bools step at `t >= 0.5`.
    #[must_use]
    pub fn lerp(&self, other: &ShaderUniform, t: f32) -> Option<ShaderUniform> {
        let t = crate::motion::sanitize(t).clamp(0.0, 1.0);
        let mix = |a: f32, b: f32| a + (b - a) * t;
        Some(match (*self, *other) {
            (ShaderUniform::Scalar(a), ShaderUniform::Scalar(b)) => {
                ShaderUniform::Scalar(mix(a, b))
            }
            (ShaderUniform::Vec2(a), ShaderUniform::Vec2(b)) => {
                ShaderUniform::Vec2([mix(a[0], b[0]), mix(a[1], b[1])])
            }
            (ShaderUniform::Vec3(a), ShaderUniform::Vec3(b)) => {
                ShaderUniform::Vec3([mix(a[0], b[0]), mix(a[1], b[1]), mix(a[2], b[2])])
            }
            (ShaderUniform::Vec4(a), ShaderUniform::Vec4(b)) => ShaderUniform::Vec4([
                mix(a[0], b[0]),
                mix(a[1], b[1]),
                mix(a[2], b[2]),
                mix(a[3], b[3]),
            ]),
            (ShaderUniform::Int(a), ShaderUniform::Int(b)) => {
                ShaderUniform::Int(if t < 0.5 { a } else { b })
            }
            (ShaderUniform::UInt(a), ShaderUniform::UInt(b)) => {
                ShaderUniform::UInt(if t < 0.5 { a } else { b })
            }
            (ShaderUniform::Bool(a), ShaderUniform::Bool(b)) => {
                ShaderUniform::Bool(if t < 0.5 { a } else { b })
            }
            (ShaderUniform::Color(a), ShaderUniform::Color(b)) => {
                use crate::motion::Interpolate;
                ShaderUniform::Color(a.interpolate(b, t))
            }
            (ShaderUniform::Mat2(a), ShaderUniform::Mat2(b)) => ShaderUniform::Mat2([
                [mix(a[0][0], b[0][0]), mix(a[0][1], b[0][1])],
                [mix(a[1][0], b[1][0]), mix(a[1][1], b[1][1])],
            ]),
            (ShaderUniform::Mat3(a), ShaderUniform::Mat3(b)) => {
                let mut out = [[0.0f32; 3]; 3];
                for i in 0..3 {
                    for j in 0..3 {
                        out[i][j] = mix(a[i][j], b[i][j]);
                    }
                }
                ShaderUniform::Mat3(out)
            }
            (ShaderUniform::Mat4(a), ShaderUniform::Mat4(b)) => {
                let mut out = [[0.0f32; 4]; 4];
                for i in 0..4 {
                    for j in 0..4 {
                        out[i][j] = mix(a[i][j], b[i][j]);
                    }
                }
                ShaderUniform::Mat4(out)
            }
            _ => return None,
        })
    }
}

/// Reusable user-shader configuration (const-friendly; attach via
/// `EffectConfig::custom_shader`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderConfig {
    /// HLSL fragment source (entry point `custom_fragment`).
    pub source: &'static str,
    /// Uniform slots 0..8 (`None` = unset; contiguous from 0).
    pub uniforms: [Option<[f32; 4]>; 8],
    /// Extra user textures bound at `t3`/`s2` and `t4`/`s3`
    /// (slot 0/1). The primary texture remains `t_user`/`s_user`
    /// via `EffectConfig::shader_texture` (back-compat).
    pub extra_textures: [Option<ShaderTextureBinding>; 2],
}

impl ShaderConfig {
    /// New shader from HLSL source.
    #[must_use]
    pub const fn new(source: &'static str) -> ShaderConfig {
        ShaderConfig {
            source,
            uniforms: [None; 8],
            extra_textures: [None, None],
        }
    }

    /// Set uniform slot `index` (0..8; out-of-range ignored —
    /// prefer [`Self::try_uniform`] when the index is computed).
    #[must_use]
    pub const fn uniform(mut self, index: usize, value: [f32; 4]) -> ShaderConfig {
        if index < MAX_UNIFORMS {
            self.uniforms[index] = Some(value);
        }
        self
    }

    /// Set a uniform slot, reporting out-of-range indexes instead
    /// of silently dropping the value.
    /// # Errors
    ///
    /// Returns [`ShaderError::UniformOutOfRange`] if `index` is at or
    /// beyond the uniform slot limit.
    pub fn try_uniform(
        mut self,
        index: usize,
        value: [f32; 4],
    ) -> Result<ShaderConfig, ShaderError> {
        if index >= MAX_UNIFORMS {
            return Err(ShaderError::UniformOutOfRange { index });
        }
        self.uniforms[index] = Some(value);
        Ok(self)
    }

    /// Bind an extra texture at slot 0 (`t3`/`s2`) or 1
    /// (`t4`/`s3`); out-of-range slots are reported.
    /// # Errors
    ///
    /// Returns [`ShaderError::UniformOutOfRange`] if `slot` does not
    /// name one of the two extra-texture slots.
    pub fn try_extra_texture(
        mut self,
        slot: usize,
        binding: ShaderTextureBinding,
    ) -> Result<ShaderConfig, ShaderError> {
        let Some(target) = self.extra_textures.get_mut(slot) else {
            return Err(ShaderError::UniformOutOfRange { index: slot });
        };
        *target = Some(binding);
        Ok(self)
    }

    /// Extra texture at `t3`/`s2`.
    #[must_use]
    pub const fn texture2(mut self, binding: ShaderTextureBinding) -> ShaderConfig {
        self.extra_textures[0] = Some(binding);
        self
    }

    /// Set a typed uniform starting at slot `index`
    /// (matrices occupy consecutive row slots). Out-of-range
    /// writes are reported, never silently truncated.
    /// # Errors
    ///
    /// Returns [`ShaderError::UniformOutOfRange`] if `index` plus the
    /// value's slot count exceeds the uniform slot limit.
    pub fn uniform_typed(
        mut self,
        index: usize,
        value: ShaderUniform,
    ) -> Result<ShaderConfig, ShaderError> {
        let count = value.slot_count();
        if index + count > MAX_UNIFORMS {
            return Err(ShaderError::UniformOutOfRange { index });
        }
        let packed = value.packed();
        for (offset, slot) in packed.iter().take(count).enumerate() {
            self.uniforms[index + offset] = Some(*slot);
        }
        Ok(self)
    }

    /// Extra texture at `t4`/`s3`.
    #[must_use]
    pub const fn texture3(mut self, binding: ShaderTextureBinding) -> ShaderConfig {
        self.extra_textures[1] = Some(binding);
        self
    }

    /// Static validation (no GPU): non-empty source with the
    /// entry point present, contiguous uniform slots from 0.
    /// # Errors
    ///
    /// Returns [`ShaderError::EmptySource`] for an empty source,
    /// [`ShaderError::MissingEntryPoint`] when `custom_fragment` is
    /// absent, [`ShaderError::NonContiguousUniforms`] when a set slot
    /// follows an unset slot, or an extra texture binding's validation
    /// error.
    pub fn validate(&self) -> Result<(), ShaderError> {
        if self.source.trim().is_empty() {
            return Err(ShaderError::EmptySource);
        }
        if !self.source.contains("custom_fragment") {
            return Err(ShaderError::MissingEntryPoint);
        }
        for extra in self.extra_textures.iter().flatten() {
            extra.validate()?;
        }
        let gap = self.uniforms.iter().position(std::option::Option::is_none);
        if let Some(gap_at) = gap
            && let Some(set_at) =
                (gap_at + 1..MAX_UNIFORMS).find(|&index| self.uniforms[index].is_some())
        {
            return Err(ShaderError::NonContiguousUniforms { gap_at, set_at });
        }
        Ok(())
    }

    /// Full validation against a window's renderer: static checks
    /// plus an HLSL compile check (DirectX). On unsupported
    /// platforms this reports [`ShaderError::Unsupported`]
    /// instead of pretending the shader ran.
    /// # Errors
    ///
    /// Returns any static [`ShaderConfig::validate`] error,
    /// [`ShaderError::Unsupported`] when the window does not support
    /// custom shaders, or [`ShaderError::Compile`] with the HLSL
    /// diagnostic.
    pub fn validate_with(&self, window: &gpui::Window) -> Result<(), ShaderError> {
        self.validate()?;
        if !window.custom_shaders_supported() {
            return Err(ShaderError::Unsupported);
        }
        window
            .validate_custom_shader(&self.full_source())
            .map_err(ShaderError::Compile)
    }

    /// Contiguous uniforms from slot 0 (stops at first unset).
    #[must_use]
    pub fn resolved_uniforms(&self) -> Vec<[f32; 4]> {
        self.uniforms
            .iter()
            .take_while(|slot| slot.is_some())
            .flatten()
            .copied()
            .collect()
    }

    /// Full source with the shared prelude prepended (allocated
    /// per paint — shaders are an advanced path; the renderer
    /// caches compilation by content hash regardless).
    #[must_use]
    pub fn full_source(&self) -> String {
        let mut full = String::with_capacity(CUSTOM_QUAD_PRELUDE.len() + self.source.len() + 1);
        full.push_str(CUSTOM_QUAD_PRELUDE);
        full.push('\n');
        full.push_str(self.source);
        full
    }
}

/// Reusable shader material definition (immutable): a shader
/// configuration, named typed parameters (declared in order;
/// resolved into uniform slots at build time — never in the
/// hot paint path), texture bindings, and quality/blend
/// metadata. The same material serves many components with
/// one compiled pipeline (the renderer caches by source).
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderMaterial {
    /// Base shader configuration (source + raw slots; named
    /// params below overwrite slots by declaration order when
    /// the material is resolved).
    pub shader: ShaderConfig,
    /// Primary user texture (`t_user`/`s_user`).
    pub texture: Option<ShaderTextureBinding>,
    /// Named parameters in declaration order (max 8 entries).
    pub params: Vec<(&'static str, ShaderUniform)>,
}

impl ShaderMaterial {
    /// New material from a shader configuration.
    #[must_use]
    pub fn new(shader: ShaderConfig) -> ShaderMaterial {
        ShaderMaterial {
            shader,
            texture: None,
            params: Vec::new(),
        }
    }

    /// Primary texture binding.
    #[must_use]
    pub fn texture(mut self, texture: ShaderTextureBinding) -> ShaderMaterial {
        self.texture = Some(texture);
        self
    }

    /// Declare a named typed parameter (later application
    /// order = slot order). Re-declaring a name replaces its
    /// value in place.
    #[must_use]
    pub fn param(mut self, name: &'static str, value: ShaderUniform) -> ShaderMaterial {
        if let Some(existing) = self.params.iter_mut().find(|(n, _)| *n == name) {
            existing.1 = value;
        } else if self.params.len() < 8 {
            self.params.push((name, value));
        }
        self
    }

    /// Resolve into a concrete `ShaderConfig`: raw slots from
    /// the base shader, then named params packed contiguously
    /// from slot 0 (total must fit `MAX_UNIFORMS`).
    /// # Errors
    ///
    /// Returns the [`ShaderError`] from packing a named param (see
    /// [`ShaderConfig::uniform_typed`]) if the params do not fit within
    /// the uniform slot limit.
    pub fn resolve_shader(&self) -> Result<ShaderConfig, ShaderError> {
        let mut config = ShaderConfig::new(self.shader.source);
        config.extra_textures = self.shader.extra_textures;
        let mut slot = 0usize;
        for (_name, value) in &self.params {
            config = config.uniform_typed(slot, *value)?;
            slot += value.slot_count();
        }
        // Raw base slots beyond the named range are preserved
        // only when no params were declared (back-compat).
        if self.params.is_empty() {
            config.uniforms = self.shader.uniforms;
        }
        Ok(config)
    }
}

/// Per-instance material state (mutable): parameter overrides
/// by name and texture overrides. The material definition
/// itself is never mutated; animation writes instance values
/// only (no recompilation — uniform values change, sources
/// don't).
#[derive(Clone, Debug, PartialEq)]
pub struct ShaderMaterialInstance {
    /// The shared material definition.
    pub material: ShaderMaterial,
    /// Named overrides (later wins).
    pub overrides: Vec<(&'static str, ShaderUniform)>,
    /// Primary texture override (`None` keeps the material's).
    pub texture_override: Option<ShaderTextureBinding>,
}

impl ShaderMaterialInstance {
    /// New instance of `material` with no overrides.
    #[must_use]
    pub fn new(material: ShaderMaterial) -> ShaderMaterialInstance {
        ShaderMaterialInstance {
            material,
            overrides: Vec::new(),
            texture_override: None,
        }
    }

    /// Set/replace a named parameter override.
    #[must_use]
    pub fn param(mut self, name: &'static str, value: ShaderUniform) -> ShaderMaterialInstance {
        if let Some(existing) = self.overrides.iter_mut().find(|(n, _)| *n == name) {
            existing.1 = value;
        } else {
            self.overrides.push((name, value));
        }
        self
    }

    /// Animate a parameter: interpolate between `from` and
    /// `to` at progress `t` (Motion Engine easing applies at
    /// the call site; reduced-motion policy is the caller's
    /// scheduler concern). Kind mismatches leave the override
    /// unset.
    #[must_use]
    pub fn param_animated(
        self,
        name: &'static str,
        from: ShaderUniform,
        to: ShaderUniform,
        t: f32,
    ) -> ShaderMaterialInstance {
        if let Some(value) = from.lerp(&to, t) {
            return self.param(name, value);
        }
        self
    }

    /// Primary texture override.
    #[must_use]
    pub const fn texture(mut self, texture: ShaderTextureBinding) -> ShaderMaterialInstance {
        self.texture_override = Some(texture);
        self
    }

    /// Current effective value of a named parameter
    /// (override wins over the material default).
    #[must_use]
    pub fn param_value(&self, name: &str) -> Option<ShaderUniform> {
        self.overrides
            .iter()
            .rev()
            .find(|(n, _)| *n == name)
            .map(|(_, v)| *v)
            .or_else(|| {
                self.material
                    .params
                    .iter()
                    .find(|(n, _)| *n == name)
                    .map(|(_, v)| *v)
            })
    }

    /// Resolve into an `EffectConfig` ready to attach:
    /// merged named params packed to slots, textures bound.
    /// # Errors
    ///
    /// Returns the [`ShaderError`] from [`ShaderMaterial::resolve_shader`] if
    /// the merged params cannot be packed into uniform slots.
    pub fn resolve(&self) -> Result<crate::effects::EffectConfig, ShaderError> {
        let mut material = self.material.clone();
        material.params = material
            .params
            .iter()
            .map(|(name, value)| {
                let value = self
                    .overrides
                    .iter()
                    .rev()
                    .find(|(n, _)| n == name)
                    .map_or(*value, |(_, v)| *v);
                (*name, value)
            })
            .collect();
        // Overrides for names the material did not declare
        // append in instance order.
        for (name, value) in &self.overrides {
            if !material.params.iter().any(|(n, _)| n == name) {
                material.params.push((name, *value));
            }
        }
        let shader = material.resolve_shader()?;
        let mut effect = crate::effects::EffectConfig::new().custom_shader(shader);
        if let Some(texture) = self.texture_override.or(material.texture) {
            effect = effect.custom_shader_texture(texture);
        }
        effect = effect.custom_shader_textures_extra(material.shader.extra_textures);
        Ok(effect)
    }
}

/// Refraction/distortion material over a vector-field texture:
/// `map` RG channels encode displacement in [-1, 1], B scales
/// per-pixel strength. `strength` is in UV units (typical
/// 0.001..0.05); `aspect` corrects Y for non-square regions.
/// Animating `strength` goes through
/// `ShaderMaterialInstance::param_animated` (no recompile).
#[must_use]
pub fn distortion_material(map: ShaderTextureBinding, strength: f32) -> ShaderMaterial {
    ShaderMaterial::new(ShaderConfig::new(REFRACTION_FRAGMENT))
        .texture(map)
        .param("strength", ShaderUniform::Vec2([strength, 1.0]))
}

/// How a mask texture/gradient value becomes mask alpha.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MaskMode {
    /// Sampled alpha channel.
    #[default]
    Alpha,
    /// Rec.601 luma of the sampled colour.
    Luminance,
    /// Inverted alpha (`1 - a`).
    InvertedAlpha,
    /// Inverted luma (`1 - luma`).
    InvertedLuminance,
}

impl MaskMode {
    /// Shader kind code for texture masks.
    #[must_use]
    pub const fn code(self) -> f32 {
        match self {
            MaskMode::Alpha => 0.0,
            MaskMode::Luminance => 1.0,
            MaskMode::InvertedAlpha => 2.0,
            MaskMode::InvertedLuminance => 3.0,
        }
    }
}

/// Mask source: a bound texture or a procedural gradient
/// (evaluated in the mask shader; no intermediate texture).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum MaskSource {
    /// GPU texture sampled at `t_user` (alpha/luma per mode).
    Texture(ShaderTextureBinding),
    /// Linear gradient mask (angle clockwise from top, like
    /// CSS conic convention degrees used by GradientShape).
    Linear {
        /// Direction angle in degrees (0 = top-to-bottom).
        angle_deg: f32,
        /// Gradient stop at t=0.
        from: crate::style::StyleColor,
        /// Gradient stop at t=1.
        to: crate::style::StyleColor,
    },
    /// Radial gradient mask.
    Radial {
        /// Centre as (x, y) fractions of bounds.
        center: (f32, f32),
        /// Radius as a fraction of the smaller dimension.
        radius: f32,
        /// Gradient stop at centre.
        from: crate::style::StyleColor,
        /// Gradient stop at radius.
        to: crate::style::StyleColor,
    },
}

/// Alpha-mask configuration for `EffectConfig::mask`.
/// Applied in the fx capture composite (content) or backdrop
/// composite pass: the captured/backdrop alpha is multiplied
/// by the mask value (premultiplied in/out).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaskConfig {
    /// Mask source.
    pub source: MaskSource,
    /// How the source becomes alpha.
    pub mode: MaskMode,
    /// UV transform for texture masks: `uv * scale + offset`.
    pub uv_scale: [f32; 2],
    /// UV offset for texture masks.
    pub uv_offset: [f32; 2],
}

impl Default for MaskConfig {
    fn default() -> MaskConfig {
        MaskConfig {
            source: MaskSource::Linear {
                angle_deg: 0.0,
                from: crate::style::StyleColor::Custom(gpui::Hsla {
                    h: 0.0,
                    s: 0.0,
                    l: 1.0,
                    a: 1.0,
                }),
                to: crate::style::StyleColor::Custom(gpui::Hsla {
                    h: 0.0,
                    s: 0.0,
                    l: 1.0,
                    a: 1.0,
                }),
            },
            mode: MaskMode::Alpha,
            uv_scale: [1.0, 1.0],
            uv_offset: [0.0, 0.0],
        }
    }
}

impl MaskConfig {
    /// Texture alpha mask.
    #[must_use]
    pub const fn texture(binding: ShaderTextureBinding) -> MaskConfig {
        MaskConfig {
            source: MaskSource::Texture(binding),
            mode: MaskMode::Alpha,
            uv_scale: [1.0, 1.0],
            uv_offset: [0.0, 0.0],
        }
    }

    /// Mode override.
    #[must_use]
    pub const fn mode(mut self, mode: MaskMode) -> MaskConfig {
        self.mode = mode;
        self
    }

    /// UV transform override (texture masks).
    #[must_use]
    pub fn uv(mut self, offset: [f32; 2], scale: [f32; 2]) -> MaskConfig {
        self.uv_offset = offset;
        self.uv_scale = scale;
        self
    }

    /// Build the built-in mask `ShaderConfig` + primary texture
    /// binding (if any) resolved against `theme`.
    #[must_use]
    pub fn to_shader(
        &self,
        theme: &crate::theme::Theme,
    ) -> (ShaderConfig, Option<ShaderTextureBinding>) {
        let mut config = ShaderConfig::new(MASK_FRAGMENT);
        let straight = |color: crate::style::StyleColor| {
            let rgba: gpui::Rgba = color.resolve(theme).into();
            [rgba.r, rgba.g, rgba.b, rgba.a]
        };
        let (kind, texture) = match self.source {
            MaskSource::Texture(binding) => (self.mode.code(), Some(binding)),
            MaskSource::Linear {
                angle_deg,
                from,
                to,
            } => {
                let rad = crate::motion::sanitize(angle_deg).to_radians();
                let (dx, dy) = (rad.sin(), rad.cos());
                config = config.uniform(2, [dx, dy, 0.5, 0.5]);
                config = config.uniform(3, straight(from));
                config = config.uniform(4, straight(to));
                (4.0, None)
            }
            MaskSource::Radial {
                center,
                radius,
                from,
                to,
            } => {
                config = config.uniform(2, [0.0, 0.0, center.0, center.1]);
                config = config.uniform(3, straight(from));
                config = config.uniform(4, straight(to));
                config = config.uniform(5, [radius.max(0.0001), 0.0, 0.0, 0.0]);
                (5.0, None)
            }
        };
        config = config.uniform(0, [kind, 0.0, 0.0, 0.0]);
        config = config.uniform(
            1,
            [
                self.uv_offset[0],
                self.uv_offset[1],
                self.uv_scale[0],
                self.uv_scale[1],
            ],
        );
        (config, texture)
    }
}

/// (entry count, estimated decoded bytes) of the live user
/// texture registry (diagnostics; estimate = w*h*4 per image).
#[must_use]
pub fn registered_texture_stats() -> (usize, usize) {
    TEXTURE_REGISTRY.with(|registry| {
        let registry = registry.borrow();
        let bytes = registry.values().map(|entry| entry.bytes).sum();
        (registry.len(), bytes)
    })
}

/// Look up a named sampler preset from the active config
/// (`[samplers.<name>]`).
#[must_use]
pub fn sampler_named(name: &str) -> Option<SamplerConfig> {
    crate::config::current().sampler_named(name)
}
