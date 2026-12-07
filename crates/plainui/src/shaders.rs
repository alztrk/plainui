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
//! Unsupported on Blade/Metal (capability-gated; effects fall
//! back to the built-in fx path). User shader code is not a
//! sandbox: it runs with GPU resource access bounded only by the
//! fixed bindings above.

/// Declarations prepended to every user fragment shader.
pub const CUSTOM_QUAD_PRELUDE: &str = r#"
cbuffer GlobalParams : register(b0) {
    float4 gamma_ratios;
    float2 global_viewport_size;
    float grayscale_enhanced_contrast;
    uint _pad;
};
Texture2D<float4> t_sprite : register(t0);
SamplerState s_sprite : register(s0);
struct Bounds { float2 origin; float2 size; };
struct Corners { float top_left; float top_right; float bottom_right; float bottom_left; };
struct TransformationMatrix { float2x2 rotation_scale; float2 translation; };
struct CustomQuad {
    uint order;
    uint shader_hash_lo;
    uint shader_hash_hi;
    uint uniform_count;
    uint uniform_offset;
    uint pad0; uint pad1; uint pad2;
    Bounds bounds;
    Bounds content_mask;
    Bounds source_bounds;
    Corners corner_radii;
    TransformationMatrix transform;
    TransformationMatrix transform_inv;
    float opacity;
    uint pad3; uint pad4; uint pad5;
    float4 uniforms[8];
};
StructuredBuffer<CustomQuad> custom_quads : register(t1);
"#;

/// Reusable user-shader configuration (const-friendly; attach via
/// `EffectConfig::custom_shader`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShaderConfig {
    /// HLSL fragment source (entry point `custom_fragment`).
    pub source: &'static str,
    /// Uniform slots 0..8 (`None` = unset; contiguous from 0).
    pub uniforms: [Option<[f32; 4]>; 8],
}

impl ShaderConfig {
    /// New shader from HLSL source.
    #[must_use]
    pub const fn new(source: &'static str) -> ShaderConfig {
        ShaderConfig {
            source,
            uniforms: [None; 8],
        }
    }

    /// Set uniform slot `index` (0..8; out-of-range ignored).
    #[must_use]
    pub const fn uniform(mut self, index: usize, value: [f32; 4]) -> ShaderConfig {
        if index < 8 {
            self.uniforms[index] = Some(value);
        }
        self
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
