//! Native Rendering Engine infrastructure on top of GPUI's
//! public paint API.
//!
//! Architecture (what is real where):
//!
//! - **GPUI public paint API** (`Window::paint_quad`, `paint_path`,
//!   `paint_image`, `paint_svg`, `with_content_mask`,
//!   `with_element_offset`, element state): the actual rasterizer.
//!   PlainUI builds on it, never replaces it.
//! - **This module**: the PlainUI-side engine layer GPUI does not
//!   provide — renderer capability reporting
//!   ([`RendererCapabilities`]), affine transform math
//!   ([`Transform2D`]), bounded paint-resource caches (gradient
//!   textures, resolved paints), and a CPU gradient rasterizer
//!   whose output textures are uploaded once through GPUI's image
//!   pipeline and GPU-scaled by the sprite atlas (advanced
//!   gradients: multi-stop linear, radial, elliptical, conic —
//!   real pixels in a texture, not per-frame rectangle strips).
//! - **Vendored-patch fx path** (DirectX renderer, Windows):
//!   `Window::fx_begin_capture`/`fx_end_capture` capture a
//!   sub-scene offscreen; `paint_fx_quad` captures a frame region
//!   (backdrop). Both composite through one fx shader pipeline
//!   (transform, gaussian blur, colour matrix) — real subtree
//!   transforms, content/backdrop blur, and colour filters on
//!   DirectX/Windows in this tree; skipped (capability-reported)
//!   on Metal and on Blade/Linux, where no Blade renderer is
//!   vendored. See `ARCHITECTURE.md` §Native Rendering Engine.
//!
//! Resource policy: caches are thread-local and hard-bounded
//! (LRU eviction). Immutable configs (effects/gradients) are
//! hashed to cache keys; runtime playback state stays in GPUI
//! element state, fully separate. Evicting a texture drops our
//! `Arc<Image>`; GPUI frees the atlas tile when no sprite
//! references it (plus `Window::drop_image` on window teardown
//! paths in GPUI itself).

use gpui::{Hsla, Image, ImageFormat, Pixels, Point, point, px};
use std::collections::HashMap;
use std::sync::Arc;

/// Renderer quality / cache limits (from `[rendering]` TOML or
/// programmatic config). Defaults are conservative and bounded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RenderingConfig {
    /// Max cached gradient textures (LRU eviction).
    pub gradient_cache_entries: usize,
    /// Longest-side cap (px) for rasterized gradient textures;
    /// GPU bilinear scaling covers the rest.
    pub gradient_texture_max_px: u32,
    /// Total byte budget for cached gradient textures (decoded
    /// BMP payload estimate); eviction respects whichever bound
    /// (count or bytes) is hit first. Default 64 MiB.
    pub gradient_cache_max_bytes: usize,
    /// Maximum shadow layers resolved per effect (configurable
    /// resource budget; default 12). Layers beyond the budget are
    /// dropped at resolve time (documented truncation).
    pub max_shadow_layers: usize,
    /// Default blur quality when an effect doesn't specify one.
    pub blur_quality: crate::effects::BlurQuality,
    /// GPU texture budget in MiB for the gradient texture cache
    /// (0 = derive solely from `gradient_cache_max_bytes`). When
    /// positive, the effective byte budget is the smaller of the
    /// two. (GPUI's own window-sized fx capture targets are fixed
    /// pooled resources, not budgeted here.)
    pub texture_budget_mb: u32,
    /// Render-target pool budget in MiB (policy/diagnostics:
    /// vendor fx targets are window-sized fixed allocations;
    /// this bounds PlainUI-side estimated allocation reporting
    /// and quality decisions, 0 = unbounded estimate).
    pub render_target_budget_mb: u32,
    /// Shader/texture registry budget in MiB (0 = entry-count
    /// bound only). Enforced by wholesale eviction of the
    /// user-texture registry when estimated bytes exceed it.
    pub shader_cache_budget_mb: u32,
}

impl Default for RenderingConfig {
    fn default() -> RenderingConfig {
        RenderingConfig {
            gradient_cache_entries: 32,
            gradient_texture_max_px: 256,
            gradient_cache_max_bytes: 64 * 1024 * 1024,
            max_shadow_layers: 12,
            blur_quality: crate::effects::BlurQuality::Auto,
            texture_budget_mb: 0,
            render_target_budget_mb: 0,
            shader_cache_budget_mb: 0,
        }
    }
}

/// What the pinned GPUI 0.2.2 public paint API can actually do,
/// as seen by the Native Rendering Engine. Machine-readable form
/// of `RENDERING_CAPABILITIES.md`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // independent renderer capability flags
pub struct RendererCapabilities {
    /// GPU adapter description (empty when unknown/unsupported).
    pub adapter_name: String,
    /// Raw D3D_FEATURE_LEVEL of the live device (0xB000 = 11.0,
    /// 0xB100 = 11.1; 0 = unknown/unsupported platform).
    pub feature_level: u32,
    /// Live device generation (increments on device-loss recovery).
    pub device_generation: u64,
    /// Two-stop linear gradient quads (`Background`).
    pub linear_gradient_quad: bool,
    /// Textured quads (`Window::paint_image` + sprite atlas) —
    /// the path advanced gradients rasterize through.
    pub textured_quad: bool,
    /// Path fills (`Window::paint_path`).
    pub path_fill: bool,
    /// Monochrome SVG sprites (`Window::paint_svg`).
    pub svg_monochrome: bool,
    /// Scene readback / render-to-texture of drawn content.
    pub scene_readback: bool,
    /// Custom shader / pipeline registration.
    pub custom_shader: bool,
    /// Backdrop sampling (in-window content behind an element).
    pub backdrop_sampling: bool,
    /// Subtree scale/rotation/skew transforms.
    pub subtree_transform: bool,
    /// Content blur of an arbitrary subtree.
    pub content_blur: bool,
    /// Backdrop blur.
    pub backdrop_blur: bool,
    /// Colour filters on arbitrary subtrees.
    pub subtree_color_filter: bool,
    /// CSS blend-mode group compositing (DirectX fx path).
    pub blend_modes: bool,
}

impl RendererCapabilities {
    /// Capabilities by target platform (window-less estimate):
    /// fx capture/composite, custom shaders and blend modes are
    /// DirectX/Windows in this tree. Metal and Blade report them
    /// unavailable (fx batches skipped): no Blade renderer is
    /// vendored here, so Linux/macOS-blade fx support is not
    /// claimed until one is vendored and patched.
    #[must_use]
    pub const fn current() -> RendererCapabilities {
        #[cfg(windows)]
        let fx = true;
        #[cfg(not(windows))]
        let fx = false;
        #[cfg(windows)]
        let custom_shader = true;
        #[cfg(not(windows))]
        let custom_shader = false;
        RendererCapabilities {
            adapter_name: String::new(),
            feature_level: 0,
            device_generation: 0,
            linear_gradient_quad: true,
            textured_quad: true,
            path_fill: true,
            svg_monochrome: true,
            scene_readback: false,
            custom_shader,
            backdrop_sampling: fx,
            subtree_transform: fx,
            content_blur: fx,
            backdrop_blur: fx,
            subtree_color_filter: fx,
            blend_modes: cfg!(windows),
        }
    }

    /// Capabilities for a concrete window (fx fields follow the
    /// window renderer's `fx_supported()`).
    #[must_use]
    pub fn current_for(window: &gpui::Window) -> RendererCapabilities {
        let mut caps = Self::current();
        caps.adapter_name = window.fx_adapter_name();
        if caps.adapter_name.is_empty()
            && let Some(specs) = window.gpu_specs()
        {
            caps.adapter_name = specs.device_name;
        }
        caps.feature_level = window.fx_feature_level();
        caps.device_generation = window.fx_device_generation();
        if !window.fx_supported() {
            caps.blend_modes = false;
            caps.backdrop_sampling = false;
            caps.subtree_transform = false;
            caps.content_blur = false;
            caps.backdrop_blur = false;
            caps.subtree_color_filter = false;
        }
        caps
    }
}

/// 2D affine transform:
/// `x' = a*x + c*y + e`, `y' = b*x + d*y + f` (row-major
/// `[a c e; b d f]`). Pure math used for transform composition,
/// origin handling, and inverse hit-testing of capability-gated
/// transform parts (layout itself is never transformed —
/// transforms here are paint-space, like CSS transforms).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform2D {
    /// Basis X from X.
    pub a: f32,
    /// Basis X from Y.
    pub b: f32,
    /// Basis Y from X.
    pub c: f32,
    /// Basis Y from Y.
    pub d: f32,
    /// Translation X.
    pub e: f32,
    /// Translation Y.
    pub f: f32,
}

impl Default for Transform2D {
    fn default() -> Transform2D {
        Transform2D::identity()
    }
}

impl Transform2D {
    /// Identity transform.
    #[must_use]
    pub const fn identity() -> Transform2D {
        Transform2D {
            a: 1.0,
            b: 0.0,
            c: 0.0,
            d: 1.0,
            e: 0.0,
            f: 0.0,
        }
    }

    /// Translation only.
    #[must_use]
    pub fn translation(x: f32, y: f32) -> Transform2D {
        Transform2D {
            e: x,
            f: y,
            ..Transform2D::identity()
        }
    }

    /// Scale only.
    #[must_use]
    pub fn scale(sx: f32, sy: f32) -> Transform2D {
        Transform2D {
            a: sx,
            d: sy,
            ..Transform2D::identity()
        }
    }

    /// Rotation by `degrees` (clockwise in screen space, y-down).
    #[must_use]
    pub fn rotate_degrees(degrees: f32) -> Transform2D {
        let rad = degrees.to_radians();
        let (sin, cos) = rad.sin_cos();
        Transform2D {
            a: cos,
            b: sin,
            c: -sin,
            d: cos,
            e: 0.0,
            f: 0.0,
        }
    }

    /// Skew by angles in degrees (x-shear, y-shear).
    #[must_use]
    pub fn skew(horizontal_deg: f32, vertical_deg: f32) -> Transform2D {
        Transform2D {
            a: 1.0,
            b: vertical_deg.to_radians().tan(),
            c: horizontal_deg.to_radians().tan(),
            d: 1.0,
            e: 0.0,
            f: 0.0,
        }
    }

    /// Composition `self ∘ other` (apply `other` first, then `self`).
    #[must_use]
    pub fn compose(self, other: Transform2D) -> Transform2D {
        Transform2D {
            a: self.a * other.a + self.c * other.b,
            b: self.b * other.a + self.d * other.b,
            c: self.a * other.c + self.c * other.d,
            d: self.b * other.c + self.d * other.d,
            e: self.a * other.e + self.c * other.f + self.e,
            f: self.b * other.e + self.d * other.f + self.f,
        }
    }

    /// Rebase around `origin`: `T(origin) ∘ self ∘ T(-origin)`.
    #[must_use]
    pub fn with_origin(self, origin: Point<Pixels>) -> Transform2D {
        let (ox, oy) = (f32::from(origin.x), f32::from(origin.y));
        Transform2D::translation(ox, oy)
            .compose(self)
            .compose(Transform2D::translation(-ox, -oy))
    }

    /// Apply to a point (logical px in, logical px out).
    #[must_use]
    pub fn apply(self, p: Point<Pixels>) -> Point<Pixels> {
        let (x, y) = (f32::from(p.x), f32::from(p.y));
        point(
            px(crate::motion::sanitize(self.a * x + self.c * y + self.e)),
            px(crate::motion::sanitize(self.b * x + self.d * y + self.f)),
        )
    }

    /// Determinant (`a*d - b*c`); zero means non-invertible.
    #[must_use]
    pub fn determinant(self) -> f32 {
        self.a * self.d - self.b * self.c
    }

    /// Inverse transform (for hit-testing: window point → local
    /// point). `None` when singular.
    #[must_use]
    pub fn inverse(self) -> Option<Transform2D> {
        let det = self.determinant();
        if det.abs() < 1e-12 || !det.is_finite() {
            return None;
        }
        Some(Transform2D {
            a: self.d / det,
            b: -self.b / det,
            c: -self.c / det,
            d: self.a / det,
            e: (self.c * self.f - self.d * self.e) / det,
            f: (self.b * self.e - self.a * self.f) / det,
        })
    }

    /// Whether this is (numerically) the identity.
    #[must_use]
    pub fn is_identity(self) -> bool {
        (self.a - 1.0).abs() < 1e-6
            && self.b.abs() < 1e-6
            && self.c.abs() < 1e-6
            && (self.d - 1.0).abs() < 1e-6
            && self.e.abs() < 1e-6
            && self.f.abs() < 1e-6
    }
}

// ---------------------------------------------------------------------------
// Bounded texture cache (gradient rasterizations)
// ---------------------------------------------------------------------------

/// Gradient texture cache: key -> (image, payload bytes,
/// last-access counter).
pub(crate) type GradientCache = HashMap<u64, (Arc<Image>, usize, u64)>;

thread_local! {
    /// key -> (image, payload bytes, last-access counter). The
    /// access counter implements true LRU eviction: hits refresh
    /// recency, eviction removes the least-recently-used entry.
    static GRADIENT_CACHE: std::cell::RefCell<GradientCache> =
        std::cell::RefCell::new(HashMap::new());
    static GRADIENT_ACCESS: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    static GRADIENT_BYTES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static RENDERING_OVERRIDES: std::cell::RefCell<RenderingConfig> =
        std::cell::RefCell::new(RenderingConfig::default());
}

fn next_gradient_access() -> u64 {
    GRADIENT_ACCESS.with(|counter| {
        let next = counter.get().wrapping_add(1).max(1);
        counter.set(next);
        next
    })
}

/// Effective gradient-cache byte budget: the smaller of the
/// byte cap and the optional MiB texture budget.
#[must_use]
pub fn effective_gradient_budget(config: &RenderingConfig) -> usize {
    let bytes = config.gradient_cache_max_bytes.max(1);
    if config.texture_budget_mb == 0 {
        bytes
    } else {
        bytes.min(
            (config.texture_budget_mb as usize)
                .saturating_mul(1024 * 1024)
                .max(1),
        )
    }
}

/// Live rendering limits (config snapshot at init/reload; the
/// cache reads them on insertion).
#[must_use]
pub fn rendering_config() -> RenderingConfig {
    RENDERING_OVERRIDES.with(|c| *c.borrow())
}

/// Install rendering limits (called by config application).
pub fn set_rendering_config(config: RenderingConfig) {
    RENDERING_OVERRIDES.with(|c| *c.borrow_mut() = config);
}

/// Cached gradient texture for `key`, rasterizing via `make_bmp`
/// (returns BMP bytes) on miss. Hard-bounded by
/// [`RenderingConfig::gradient_cache_entries`] and
/// [`RenderingConfig::gradient_cache_max_bytes`] with LRU
/// eviction (hits refresh recency). The returned image is
/// uploaded/deduped by GPUI's own asset pipeline
/// (`Image::use_render_image`, keyed by content hash).
pub fn gradient_texture(key: u64, make_bmp: impl FnOnce() -> Vec<u8>) -> Arc<Image> {
    if let Some(hit) = GRADIENT_CACHE.with(|cache| {
        let access = next_gradient_access();
        cache
            .borrow_mut()
            .get_mut(&key)
            .map(|(image, _bytes, last_access)| {
                *last_access = access;
                image.clone()
            })
    }) {
        return hit;
    }
    let bmp = make_bmp();
    let bytes = bmp.len();
    let image = Arc::new(Image::from_bytes(ImageFormat::Bmp, bmp));
    let config = rendering_config();
    let cap = config.gradient_cache_entries.max(1);
    let budget = effective_gradient_budget(&config);
    GRADIENT_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let access = next_gradient_access();
        if let Some((_, replaced_bytes, _)) = cache.insert(key, (image.clone(), bytes, access)) {
            GRADIENT_BYTES.with(|total| {
                total.set(total.get().saturating_sub(replaced_bytes));
            });
        }
        GRADIENT_BYTES.with(|total| total.set(total.get() + bytes));
        while cache.len() > cap || GRADIENT_BYTES.with(std::cell::Cell::get) > budget {
            let Some(evict) = cache
                .iter()
                .min_by_key(|(_, (_image, _bytes, last_access))| *last_access)
                .map(|(key, _entry)| *key)
            else {
                break;
            };
            if let Some((_, evicted_bytes, _)) = cache.remove(&evict) {
                GRADIENT_BYTES.with(|total| {
                    total.set(total.get().saturating_sub(evicted_bytes));
                });
            }
        }
        image
    })
}

/// Number of cached gradient textures (diagnostics/tests by owner).
#[must_use]
pub fn gradient_cache_len() -> usize {
    GRADIENT_CACHE.with(|cache| cache.borrow().len())
}

/// Total cached gradient payload bytes (diagnostics).
#[must_use]
pub fn gradient_cache_bytes() -> usize {
    GRADIENT_BYTES.with(std::cell::Cell::get)
}

/// Bucket a bounds size to a raster size: longest side capped at
/// `max_px`, aspect preserved, never zero.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // dims are positive-finite and the scaled size is <= max_px, which fits u32
pub fn bucket_size(width: f32, height: f32, max_px: u32) -> (u32, u32) {
    let max_px = max_px.max(1) as f32;
    let w = if width.is_finite() && width > 0.0 {
        width
    } else {
        1.0
    };
    let h = if height.is_finite() && height > 0.0 {
        height
    } else {
        1.0
    };
    let scale = (max_px / w.max(h)).min(1.0);
    (
        ((w * scale).round() as u32).max(1),
        ((h * scale).round() as u32).max(1),
    )
}

/// Encode top-down RGBA8 pixels as a 32bpp BMP (bottom-up BGRA).
/// BMP is the simplest lossless format GPUI's image pipeline
/// decodes (`image` crate), avoiding a PNG encoder dependency.
#[must_use]
#[allow(clippy::cast_possible_truncation)] // BMP header size fields are u32; encoding takes their low 32 bits
pub fn encode_bmp_bgra(rgba_top_down: &[u8], width: u32, height: u32) -> Vec<u8> {
    let row_bytes = (width as usize).saturating_mul(4);
    let pixel_bytes = row_bytes.saturating_mul(height as usize);
    let data_offset: u32 = 14 + 40;
    let file_size = data_offset as usize + pixel_bytes;
    let mut out = Vec::with_capacity(file_size);
    // BITMAPFILEHEADER
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(file_size as u32).to_le_bytes());
    out.extend_from_slice(&[0u8; 4]); // reserved
    out.extend_from_slice(&data_offset.to_le_bytes());
    // BITMAPINFOHEADER
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&width.cast_signed().to_le_bytes());
    out.extend_from_slice(&height.cast_signed().to_le_bytes()); // positive = bottom-up
    out.extend_from_slice(&1u16.to_le_bytes()); // planes
    out.extend_from_slice(&32u16.to_le_bytes()); // bpp
    out.extend_from_slice(&0u32.to_le_bytes()); // compression = BI_RGB
    out.extend_from_slice(&(pixel_bytes as u32).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes()); // ~72 DPI
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes()); // palette colours
    out.extend_from_slice(&0u32.to_le_bytes()); // important colours
    // Pixel rows, bottom-up, BGRA per pixel.
    for row in (0..height as usize).rev() {
        let start = row.saturating_mul(row_bytes);
        let slice = rgba_top_down.get(start..start + row_bytes);
        match slice {
            Some(bytes) => {
                for px in bytes.as_chunks::<4>().0 {
                    out.push(px[2]);
                    out.push(px[1]);
                    out.push(px[0]);
                    out.push(px[3]);
                }
            }
            None => out.extend(std::iter::repeat_n(0, row_bytes)),
        }
    }
    out
}

/// Convert an HSLA colour to RGBA8 via GPUI's colour conversion.
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // channels are clamped to 0..=1 (x255 after rounding fits u8)
pub fn hsla_to_rgba8(color: Hsla) -> [u8; 4] {
    let rgba: gpui::Rgba = color.into();
    let to_byte =
        |v: f32| -> u8 { (crate::motion::sanitize(v).clamp(0.0, 1.0) * 255.0).round() as u8 };
    [
        to_byte(rgba.r),
        to_byte(rgba.g),
        to_byte(rgba.b),
        to_byte(rgba.a),
    ]
}

/// Estimated GPU resource usage snapshot for diagnostics.
/// All byte figures are **estimates** computed from sizes and
/// formats (no driver query): the fx estimate covers the two
/// window-sized vendor targets (capture + blur ping-pong at
/// 4 bytes/device-pixel, RGBA8); path intermediates and driver
/// overhead are excluded and reported separately as unknown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ResourceDiagnostics {
    /// Adapter description (empty when unknown).
    pub adapter_name_utf8_len: usize,
    /// Cached gradient texture entries.
    pub gradient_cache_entries: usize,
    /// Cached gradient payload bytes (decoded BMP estimate).
    pub gradient_cache_bytes: usize,
    /// Registered user shader textures (entries, est. bytes).
    pub shader_textures: (usize, usize),
    /// Estimated fx capture+blur bytes at the window size.
    pub estimated_fx_bytes: usize,
    /// Configured budgets (MiB) for the categories above.
    pub texture_budget_mb: u32,
    /// Render-target budget (MiB, policy value).
    pub render_target_budget_mb: u32,
    /// Shader-cache budget (MiB, enforced on the registry).
    pub shader_cache_budget_mb: u32,
}

/// Resource diagnostics for a concrete window (estimates only;
/// see struct docs).
#[must_use]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // viewport dims x scale are >= 0 (.max(0.0)) and bounded by the window size
pub fn resource_diagnostics(window: &gpui::Window) -> ResourceDiagnostics {
    let size = window.viewport_size();
    let scale = window.scale_factor();
    let width = (f32::from(size.width) * scale).max(0.0) as usize;
    let height = (f32::from(size.height) * scale).max(0.0) as usize;
    let per_target = width.saturating_mul(height).saturating_mul(4);
    let config = rendering_config();
    ResourceDiagnostics {
        adapter_name_utf8_len: window.fx_adapter_name().len(),
        gradient_cache_entries: gradient_cache_len(),
        gradient_cache_bytes: gradient_cache_bytes(),
        shader_textures: crate::shaders::registered_texture_stats(),
        // Two nesting levels × (capture + blur) window-sized targets.
        estimated_fx_bytes: per_target.saturating_mul(4),
        texture_budget_mb: config.texture_budget_mb,
        render_target_budget_mb: config.render_target_budget_mb,
        shader_cache_budget_mb: config.shader_cache_budget_mb,
    }
}
