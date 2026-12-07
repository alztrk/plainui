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
            ShaderError::Unsupported => {
                write!(f, "custom shaders unsupported on this platform")
            }
        }
    }
}

impl std::error::Error for ShaderError {}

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

    /// Static validation (no GPU): non-empty source with the
    /// entry point present, contiguous uniform slots from 0.
    pub fn validate(&self) -> Result<(), ShaderError> {
        if self.source.trim().is_empty() {
            return Err(ShaderError::EmptySource);
        }
        if !self.source.contains("custom_fragment") {
            return Err(ShaderError::MissingEntryPoint);
        }
        let gap = self.uniforms.iter().position(|slot| slot.is_none());
        if let Some(gap_at) = gap {
            if let Some(set_at) = (gap_at + 1..MAX_UNIFORMS)
                .find(|&index| self.uniforms[index].is_some())
            {
                return Err(ShaderError::NonContiguousUniforms { gap_at, set_at });
            }
        }
        Ok(())
    }

    /// Full validation against a window's renderer: static checks
    /// plus an HLSL compile check (DirectX). On unsupported
    /// platforms this reports [`ShaderError::Unsupported`]
    /// instead of pretending the shader ran.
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
