use std::{
    mem::ManuallyDrop,
    sync::{Arc, OnceLock},
};

use ::util::ResultExt;
use anyhow::{Context, Result};
use windows::{
    Win32::{
        Foundation::HWND,
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            DirectComposition::*,
            DirectWrite::*,
            Dxgi::{Common::*, *},
        },
    },
    core::Interface,
};

use crate::{
    platform::windows::directx_renderer::shader_resources::{
        RawShaderBytes, ShaderModule, ShaderTarget,
    },
    *,
};

pub(crate) const DISABLE_DIRECT_COMPOSITION: &str = "GPUI_DISABLE_DIRECT_COMPOSITION";
const RENDER_TARGET_FORMAT: DXGI_FORMAT = DXGI_FORMAT_B8G8R8A8_UNORM;
// This configuration is used for MSAA rendering on paths only, and it's guaranteed to be supported by DirectX 11.
const PATH_MULTISAMPLE_COUNT: u32 = 4;

pub(crate) struct FontInfo {
    pub gamma_ratios: [f32; 4],
    pub grayscale_enhanced_contrast: f32,
}

/// PlainUI patch: fx capture/blur target nesting levels. Level 0
/// serves top-level captures; level 1 serves captures nested
/// inside a captured subtree (an outer capture keeps rendering
/// into level 0 while the inner one uses level 1, then composites
/// into it). Deeper nesting aliases level 1 (documented limit).
const FX_TARGET_LEVELS: usize = 2;

pub(crate) struct DirectXRenderer {
    // PlainUI patch: fx capture nesting depth (0 = main target).
    capture_depth: u32,
    // PlainUI patch: incremented on every successful device-loss
    // recovery; PlainUI-side caches keyed by device generation
    // must not reuse handles across generations.
    device_generation: u64,
    // PlainUI patch: custom-shader pipeline cache (hash -> compiled
    // pixel shader; None = compile failed, logged once).
    custom_pipelines: std::collections::HashMap<u64, Option<ID3D11PixelShader>>,
    // PlainUI patch: user-texture SRV cache (bounded at 16) and
    // sampler-state cache by packed config (bounded at 16).
    custom_textures: std::collections::HashMap<u64, ID3D11ShaderResourceView>,
    custom_samplers: std::collections::HashMap<u32, ID3D11SamplerState>,
    custom_vertex_shader: Option<ID3D11VertexShader>,
    custom_instance_buffer: Option<ID3D11Buffer>,
    custom_instance_view: [Option<ID3D11ShaderResourceView>; 1],
    custom_instance_capacity: usize,
    hwnd: HWND,
    atlas: Arc<DirectXAtlas>,
    devices: ManuallyDrop<DirectXRendererDevices>,
    resources: ManuallyDrop<DirectXResources>,
    globals: DirectXGlobalElements,
    pipelines: DirectXRenderPipelines,
    direct_composition: Option<DirectComposition>,
    font_info: &'static FontInfo,
}

/// Direct3D objects
#[derive(Clone)]
pub(crate) struct DirectXRendererDevices {
    pub(crate) adapter: IDXGIAdapter1,
    pub(crate) dxgi_factory: IDXGIFactory6,
    pub(crate) device: ID3D11Device,
    pub(crate) device_context: ID3D11DeviceContext,
    dxgi_device: Option<IDXGIDevice>,
    // PlainUI patch: capability facts copied from DirectXDevices.
    pub(crate) feature_level: u32,
    pub(crate) adapter_description: String,
}

struct DirectXResources {
    // Direct3D rendering objects
    swap_chain: IDXGISwapChain1,
    render_target: ManuallyDrop<ID3D11Texture2D>,
    render_target_view: [Option<ID3D11RenderTargetView>; 1],

    // PlainUI patch: fx capture textures (window-sized RT + SRV),
    // one pair per nesting level in `FX_TARGET_LEVELS`.
    fx_capture_texture: [ID3D11Texture2D; FX_TARGET_LEVELS],
    fx_capture_srv: [[Option<ID3D11ShaderResourceView>; 1]; FX_TARGET_LEVELS],
    fx_capture_view: [[Option<ID3D11RenderTargetView>; 1]; FX_TARGET_LEVELS],
    // PlainUI patch: fx blur ping-pong textures (separable
    // high-quality blur), one per nesting level.
    fx_blur_texture: [ID3D11Texture2D; FX_TARGET_LEVELS],
    fx_blur_srv: [[Option<ID3D11ShaderResourceView>; 1]; FX_TARGET_LEVELS],
    fx_blur_view: [[Option<ID3D11RenderTargetView>; 1]; FX_TARGET_LEVELS],

    // Path intermediate textures (with MSAA)
    path_intermediate_texture: ID3D11Texture2D,
    path_intermediate_srv: [Option<ID3D11ShaderResourceView>; 1],
    path_intermediate_msaa_texture: ID3D11Texture2D,
    path_intermediate_msaa_view: [Option<ID3D11RenderTargetView>; 1],

    // Cached window size and viewport
    width: u32,
    height: u32,
    viewport: [D3D11_VIEWPORT; 1],
}

struct DirectXRenderPipelines {
    shadow_pipeline: PipelineState<Shadow>,
    quad_pipeline: PipelineState<Quad>,
    path_rasterization_pipeline: PipelineState<PathRasterizationSprite>,
    path_sprite_pipeline: PipelineState<PathSprite>,
    underline_pipeline: PipelineState<Underline>,
    mono_sprites: PipelineState<MonochromeSprite>,
    poly_sprites: PipelineState<PolychromeSprite>,
    // PlainUI patch.
    fx_quad_pipeline: PipelineState<FxQuad>,
    gradient_quad_pipeline: PipelineState<GradientQuad>,
}

struct DirectXGlobalElements {
    global_params_buffer: [Option<ID3D11Buffer>; 1],
    sampler: [Option<ID3D11SamplerState>; 1],
}

struct DirectComposition {
    comp_device: IDCompositionDevice,
    comp_target: IDCompositionTarget,
    comp_visual: IDCompositionVisual,
}

impl DirectXRendererDevices {
    pub(crate) fn new(
        directx_devices: &DirectXDevices,
        disable_direct_composition: bool,
    ) -> Result<ManuallyDrop<Self>> {
        let DirectXDevices {
            adapter,
            dxgi_factory,
            device,
            device_context,
            feature_level,
            adapter_description,
        } = directx_devices;
        let dxgi_device = if disable_direct_composition {
            None
        } else {
            Some(device.cast().context("Creating DXGI device")?)
        };

        Ok(ManuallyDrop::new(Self {
            adapter: adapter.clone(),
            dxgi_factory: dxgi_factory.clone(),
            device: device.clone(),
            device_context: device_context.clone(),
            dxgi_device,
            feature_level: *feature_level,
            adapter_description: adapter_description.clone(),
        }))
    }
}

impl DirectXRenderer {
    pub(crate) fn new(
        hwnd: HWND,
        directx_devices: &DirectXDevices,
        disable_direct_composition: bool,
    ) -> Result<Self> {
        if disable_direct_composition {
            log::info!("Direct Composition is disabled.");
        }

        let devices = DirectXRendererDevices::new(directx_devices, disable_direct_composition)
            .context("Creating DirectX devices")?;
        let atlas = Arc::new(DirectXAtlas::new(&devices.device, &devices.device_context));

        let resources = DirectXResources::new(&devices, 1, 1, hwnd, disable_direct_composition)
            .context("Creating DirectX resources")?;
        let globals = DirectXGlobalElements::new(&devices.device)
            .context("Creating DirectX global elements")?;
        let pipelines = DirectXRenderPipelines::new(&devices.device)
            .context("Creating DirectX render pipelines")?;

        let direct_composition = if disable_direct_composition {
            None
        } else {
            let composition = DirectComposition::new(devices.dxgi_device.as_ref().unwrap(), hwnd)
                .context("Creating DirectComposition")?;
            composition
                .set_swap_chain(&resources.swap_chain)
                .context("Setting swap chain for DirectComposition")?;
            Some(composition)
        };

        Ok(DirectXRenderer {
            device_generation: 0,
            capture_depth: 0,
            custom_pipelines: std::collections::HashMap::new(),
            custom_textures: std::collections::HashMap::new(),
            custom_samplers: std::collections::HashMap::new(),
            custom_vertex_shader: None,
            custom_instance_buffer: None,
            custom_instance_view: [None],
            custom_instance_capacity: 0,
            hwnd,
            atlas,
            devices,
            resources,
            globals,
            pipelines,
            direct_composition,
            font_info: Self::get_font_info(),
        })
    }

    /// PlainUI patch: current device generation (increments on
    /// every successful device-loss recovery).
    pub(crate) fn device_generation(&self) -> u64 {
        self.device_generation
    }

    /// PlainUI patch: raw D3D_FEATURE_LEVEL of the live device.
    pub(crate) fn feature_level(&self) -> u32 {
        self.devices.feature_level
    }

    /// PlainUI patch: adapter description of the live device.
    pub(crate) fn adapter_description(&self) -> &str {
        &self.devices.adapter_description
    }

    pub(crate) fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.atlas.clone()
    }

    fn pre_draw(&self) -> Result<()> {
        update_buffer(
            &self.devices.device_context,
            self.globals.global_params_buffer[0].as_ref().unwrap(),
            &[GlobalParams {
                gamma_ratios: self.font_info.gamma_ratios,
                viewport_size: [
                    self.resources.viewport[0].Width,
                    self.resources.viewport[0].Height,
                ],
                grayscale_enhanced_contrast: self.font_info.grayscale_enhanced_contrast,
                _pad: 0,
            }],
        )?;
        unsafe {
            self.devices.device_context.ClearRenderTargetView(
                self.resources.render_target_view[0].as_ref().unwrap(),
                &[0.0; 4],
            );
            self.devices
                .device_context
                .OMSetRenderTargets(Some(&self.resources.render_target_view), None);
            self.devices
                .device_context
                .RSSetViewports(Some(&self.resources.viewport));
        }
        Ok(())
    }

    #[inline]
    fn present(&mut self) -> Result<()> {
        let result = unsafe { self.resources.swap_chain.Present(0, DXGI_PRESENT(0)) };
        result.ok().context("Presenting swap chain failed")
    }

    pub(crate) fn handle_device_lost(&mut self, directx_devices: &DirectXDevices) {
        try_to_recover_from_device_lost(
            || {
                self.handle_device_lost_impl(directx_devices)
                    .context("DirectXRenderer handling device lost")
            },
            |_| {},
            || {
                log::error!(
                    "DirectXRenderer failed to recover from device lost after multiple attempts"
                );
                // Do something here?
                // At this point, the device loss is considered unrecoverable.
            },
        );
    }

    fn handle_device_lost_impl(&mut self, directx_devices: &DirectXDevices) -> Result<()> {
        let disable_direct_composition = self.direct_composition.is_none();

        unsafe {
            #[cfg(debug_assertions)]
            report_live_objects(&self.devices.device)
                .context("Failed to report live objects after device lost")
                .log_err();

            ManuallyDrop::drop(&mut self.resources);
            self.devices.device_context.OMSetRenderTargets(None, None);
            self.devices.device_context.ClearState();
            self.devices.device_context.Flush();

            #[cfg(debug_assertions)]
            report_live_objects(&self.devices.device)
                .context("Failed to report live objects after device lost")
                .log_err();

            drop(self.direct_composition.take());
            ManuallyDrop::drop(&mut self.devices);
        }

        let devices = DirectXRendererDevices::new(directx_devices, disable_direct_composition)
            .context("Recreating DirectX devices")?;
        let resources = DirectXResources::new(
            &devices,
            self.resources.width,
            self.resources.height,
            self.hwnd,
            disable_direct_composition,
        )?;
        let globals = DirectXGlobalElements::new(&devices.device)?;
        let pipelines = DirectXRenderPipelines::new(&devices.device)?;

        let direct_composition = if disable_direct_composition {
            None
        } else {
            let composition =
                DirectComposition::new(devices.dxgi_device.as_ref().unwrap(), self.hwnd)?;
            composition.set_swap_chain(&resources.swap_chain)?;
            Some(composition)
        };

        self.atlas
            .handle_device_lost(&devices.device, &devices.device_context);
        // PlainUI patch: every cached COM object below belongs
        // to the lost device and must never be reused on the
        // recreated one. CPU-side shader sources live in the
        // scene (device-independent) and survive; compiled
        // pipelines/textures/samplers are lazily recreated.
        self.custom_pipelines.clear();
        self.custom_textures.clear();
        self.custom_samplers.clear();
        self.custom_vertex_shader = None;
        self.custom_instance_buffer = None;
        self.custom_instance_view = [None];
        self.custom_instance_capacity = 0;
        self.device_generation = self.device_generation.wrapping_add(1);
        self.devices = devices;
        self.resources = resources;
        self.globals = globals;
        self.pipelines = pipelines;
        self.direct_composition = direct_composition;

        unsafe {
            self.devices
                .device_context
                .OMSetRenderTargets(Some(&self.resources.render_target_view), None);
        }
        Ok(())
    }

    pub(crate) fn draw(&mut self, scene: &Scene) -> Result<()> {
        self.pre_draw()?;
        self.draw_batches(scene)?;
        self.present()
    }

    /// PlainUI patch: the batch loop, extracted so captured
    /// sub-scenes can be drawn into the fx capture target with the
    /// exact same pipeline code as the main frame.
    fn draw_batches(&mut self, scene: &Scene) -> Result<()> {
        // PlainUI patch: flush captured sub-scenes in paint order
        // (before the first batch with a strictly greater order),
        // so effects composite at their true stacking position
        // instead of all at frame end. Nested captures flush
        // recursively via draw_fx_capture -> draw_batches.
        let mut capture_idx = 0usize;
        let mut custom_capture_idx = 0usize;
        for batch in scene.batches() {
            let batch_order = fx_batch_min_order(&batch);
            loop {
                let fx_next = scene.fx_captures.get(capture_idx).map(|c| c.order);
                let custom_next = scene
                    .custom_captures
                    .get(custom_capture_idx)
                    .map(|c| c.order);
                match (fx_next, custom_next) {
                    (Some(fx_order), Some(custom_order))
                        if fx_order < batch_order && custom_order < batch_order =>
                    {
                        if fx_order <= custom_order {
                            let capture = &scene.fx_captures[capture_idx];
                            capture_idx += 1;
                            self.draw_fx_capture(capture)?;
                        } else {
                            let capture = &scene.custom_captures[custom_capture_idx];
                            custom_capture_idx += 1;
                            self.draw_custom_capture(capture)?;
                        }
                    }
                    (Some(fx_order), None) if fx_order < batch_order => {
                        let capture = &scene.fx_captures[capture_idx];
                        capture_idx += 1;
                        self.draw_fx_capture(capture)?;
                    }
                    (None, Some(custom_order)) if custom_order < batch_order => {
                        let capture = &scene.custom_captures[custom_capture_idx];
                        custom_capture_idx += 1;
                        self.draw_custom_capture(capture)?;
                    }
                    _ => break,
                }
            }
            match batch {
                PrimitiveBatch::Shadows(shadows) => self.draw_shadows(shadows),
                PrimitiveBatch::Quads(quads) => self.draw_quads(quads),
                PrimitiveBatch::Paths(paths) => {
                    self.draw_paths_to_intermediate(paths)?;
                    self.draw_paths_from_intermediate(paths)
                }
                PrimitiveBatch::Underlines(underlines) => self.draw_underlines(underlines),
                PrimitiveBatch::MonochromeSprites {
                    texture_id,
                    sprites,
                } => self.draw_monochrome_sprites(texture_id, sprites),
                PrimitiveBatch::PolychromeSprites {
                    texture_id,
                    sprites,
                } => self.draw_polychrome_sprites(texture_id, sprites),
                PrimitiveBatch::Surfaces(surfaces) => self.draw_surfaces(surfaces),
                PrimitiveBatch::FxQuads(fx_quads) => self.draw_fx_quads(fx_quads),
                PrimitiveBatch::GradientQuads(gradient_quads) => {
                    self.draw_gradient_quads(gradient_quads)
                }
                PrimitiveBatch::CustomQuads(custom_quads) => self.draw_custom_quads(
                    custom_quads,
                    &scene.custom_shader_sources,
                    &scene.custom_shader_textures,
                ),
            }.context(format!("scene too large: {} paths, {} shadows, {} quads, {} underlines, {} mono, {} poly, {} surfaces",
                    scene.paths.len(),
                    scene.shadows.len(),
                    scene.quads.len(),
                    scene.underlines.len(),
                    scene.monochrome_sprites.len(),
                    scene.polychrome_sprites.len(),
                    scene.surfaces.len(),))?;
        }
        while capture_idx < scene.fx_captures.len()
            || custom_capture_idx < scene.custom_captures.len()
        {
            let fx_order = scene
                .fx_captures
                .get(capture_idx)
                .map(|capture| capture.order);
            let custom_order = scene
                .custom_captures
                .get(custom_capture_idx)
                .map(|capture| capture.order);
            match (fx_order, custom_order) {
                (Some(fx_order), Some(custom_order)) if fx_order <= custom_order => {
                    let capture = &scene.fx_captures[capture_idx];
                    capture_idx += 1;
                    self.draw_fx_capture(capture)?;
                }
                (Some(_), None) => {
                    let capture = &scene.fx_captures[capture_idx];
                    capture_idx += 1;
                    self.draw_fx_capture(capture)?;
                }
                _ => {
                    let capture = &scene.custom_captures[custom_capture_idx];
                    custom_capture_idx += 1;
                    self.draw_custom_capture(capture)?;
                }
            }
        }
        Ok(())
    }

    /// PlainUI patch: active render target view (main or the
    /// capture level for the current nesting depth).
    fn active_rt_view(&self) -> &[Option<ID3D11RenderTargetView>; 1] {
        if self.capture_depth == 0 {
            &self.resources.render_target_view
        } else {
            &self.resources.fx_capture_view[self.fx_active_level()]
        }
    }

    /// PlainUI patch: capture target level for a capture drawn at
    /// the current nesting depth (clamped to the deepest level).
    fn fx_level(&self) -> usize {
        (self.capture_depth as usize).min(FX_TARGET_LEVELS - 1)
    }

    /// PlainUI patch: level of the capture currently being
    /// rendered into (0 when at the top level).
    fn fx_active_level(&self) -> usize {
        (self.capture_depth.saturating_sub(1) as usize).min(FX_TARGET_LEVELS - 1)
    }

    /// PlainUI patch: unbind the sprite SRV slot (PS + VS 0) so a
    /// texture can safely become a render target (D3D11 hazard:
    /// a resource must not be bound as SRV and RT at once).
    fn unbind_sprite_srv(&self) {
        let unbound: [Option<ID3D11ShaderResourceView>; 1] = [None];
        unsafe {
            self.devices
                .device_context
                .PSSetShaderResources(0, Some(&unbound));
            self.devices
                .device_context
                .VSSetShaderResources(0, Some(&unbound));
        }
    }

    /// PlainUI patch: draw one captured sub-scene into the fx
    /// capture texture, then composite it with its transform /
    /// blur / colour matrix.
    fn draw_fx_capture(&mut self, capture: &FxCapture) -> Result<()> {
        // PlainUI patch: render into this depth's capture level so
        // nested captures do not clear the outer capture's target.
        let level = self.fx_level();
        self.unbind_sprite_srv();
        unsafe {
            self.devices.device_context.ClearRenderTargetView(
                self.resources.fx_capture_view[level][0].as_ref().unwrap(),
                &[0.0; 4],
            );
            self.devices
                .device_context
                .OMSetRenderTargets(Some(&self.resources.fx_capture_view[level]), None);
        }
        self.capture_depth += 1;
        let result = self.draw_batches(&capture.scene);
        self.capture_depth = self.capture_depth.saturating_sub(1);
        self.unbind_sprite_srv();
        unsafe {
            self.devices
                .device_context
                .OMSetRenderTargets(Some(self.active_rt_view()), None);
        }
        result?;
        if capture.blur_quality >= 2 && capture.blur_radius > 0.5 {
            let region = fx_grown_bounds(&capture.dest, capture.blur_radius * 3.0);
            self.blur_fx_capture(capture.blur_radius, level, &region)?;
        }
        // PlainUI patch: blend modes composite against the
        // already-painted backdrop: copy the dest region into
        // the blur texture (scratch, post-blur) as `t_blend`.
        if capture.blend_mode != 0 {
            self.copy_region_to_blur_bounds(&capture.dest, level)?;
        }
        let width = self.resources.width as f32;
        let height = self.resources.height as f32;
        let quad = FxQuad {
            order: 0,
            pad: 0,
            blur_radius: capture.blur_radius,
            opacity: capture.opacity,
            bounds: capture.dest,
            content_mask: ContentMask {
                bounds: Bounds::new(
                    Point::new(ScaledPixels(0.0), ScaledPixels(0.0)),
                    Size::new(ScaledPixels(width), ScaledPixels(height)),
                ),
            },
            source_bounds: Bounds::new(
                Point::new(ScaledPixels(0.0), ScaledPixels(0.0)),
                Size::new(ScaledPixels(width), ScaledPixels(height)),
            ),
            corner_radii: capture.corner_radii,
            transform: capture.transform,
            transform_inv: capture.transform_inv,
            color_matrix: capture.color_matrix,
            blur_quality: capture.blur_quality,
            inner_kind: capture.inner_kind,
            pad2: capture.blend_mode,
            pad3: 0,
            inner_color: capture.inner_color,
            inner_params: capture.inner_params,
        };
        self.draw_fx_quad_instances(std::slice::from_ref(&quad), level)
    }

    /// PlainUI patch: backdrop fx quads — copy each quad's source
    /// region from the render target built so far, then composite.
    fn draw_fx_quads(&mut self, fx_quads: &[FxQuad]) -> Result<()> {
        let level = self.fx_active_level();
        for quad in fx_quads {
            self.copy_region_to_fx_capture(quad, level)?;
            if quad.blur_quality >= 2 && quad.blur_radius > 0.5 {
                self.blur_fx_capture(quad.blur_radius, level, &quad.source_bounds)?;
            }
            self.draw_fx_quad_instances(std::slice::from_ref(quad), level)?;
        }
        Ok(())
    }

    /// PlainUI patch: compile (once) and return the pixel shader
    /// for a custom-shader hash; `None` on compile failure
    /// (logged once, cached negatively).
    fn custom_pixel_shader(
        &mut self,
        hash: u64,
        source: Option<&str>,
    ) -> Option<ID3D11PixelShader> {
        if let Some(cached) = self.custom_pipelines.get(&hash) {
            return cached.clone();
        }
        let compiled = (|| -> Result<ID3D11PixelShader> {
            let source = source.ok_or_else(|| anyhow::anyhow!("custom shader source missing"))?;
            let blob = compile_hlsl(source, "custom_fragment", "ps_5_0")?;
            let bytes = unsafe {
                std::slice::from_raw_parts(
                    blob.GetBufferPointer() as *const u8,
                    blob.GetBufferSize(),
                )
            };
            create_fragment_shader(&self.devices.device, bytes)
        })();
        let shader = match compiled {
            Ok(shader) => Some(shader),
            Err(error) => {
                log::error!("PlainUI custom shader compile failed: {error}");
                None
            }
        };
        // Bounded cache (PlainUI patch): distinct user shaders are
        // expected to be few; clear rather than grow without limit.
        if self.custom_pipelines.len() >= 32 {
            self.custom_pipelines.clear();
        }
        self.custom_pipelines.insert(hash, shader.clone());
        shader
    }

    fn custom_vertex(&mut self) -> Result<ID3D11VertexShader> {
        if let Some(shader) = &self.custom_vertex_shader {
            return Ok(shader.clone());
        }
        let blob = compile_hlsl(CUSTOM_VERTEX_SOURCE, "custom_vertex", "vs_5_0")?;
        let bytes = unsafe {
            std::slice::from_raw_parts(blob.GetBufferPointer() as *const u8, blob.GetBufferSize())
        };
        let shader = create_vertex_shader(&self.devices.device, bytes)?;
        self.custom_vertex_shader = Some(shader.clone());
        Ok(shader)
    }

    /// PlainUI patch: draw custom-shader quads one by one (each
    /// copies its source region into the capture texture first,
    /// exactly like fx backdrop quads).
    fn draw_custom_quads(
        &mut self,
        custom_quads: &[CustomQuad],
        sources: &std::collections::HashMap<u64, String>,
        textures: &std::collections::HashMap<u64, std::sync::Arc<crate::RenderImage>>,
    ) -> Result<()> {
        let level = self.fx_active_level();
        for quad in custom_quads {
            self.copy_region_to_capture_bounds(&quad.source_bounds, level)?;
            let hash = ((quad.shader_hash_hi as u64) << 32) | quad.shader_hash_lo as u64;
            let source = sources.get(&hash).map(|text| text.as_str());
            let texture_hash = ((quad.pad1 as u64) << 32) | quad.pad0 as u64;
            let texture_image = if texture_hash != 0 {
                textures.get(&texture_hash).map(|arc| arc.as_ref())
            } else {
                None
            };
            let extra2_hash = ((quad.texture2_hash_hi as u64) << 32) | quad.texture2_hash_lo as u64;
            let extra3_hash = ((quad.texture3_hash_hi as u64) << 32) | quad.texture3_hash_lo as u64;
            let extras = [
                (
                    if extra2_hash != 0 {
                        textures.get(&extra2_hash).map(|arc| arc.as_ref())
                    } else {
                        None
                    },
                    quad.sampler2_packed,
                    extra2_hash,
                ),
                (
                    if extra3_hash != 0 {
                        textures.get(&extra3_hash).map(|arc| arc.as_ref())
                    } else {
                        None
                    },
                    quad.sampler3_packed,
                    extra3_hash,
                ),
            ];
            self.draw_custom_quad_instance(quad, hash, source, texture_image, &extras, level)?;
        }
        Ok(())
    }

    /// PlainUI patch: GPU SRV for a user texture (created once per
    /// image, cached; bounded at 16 entries, cleared wholesale).
    fn custom_texture_srv(
        &mut self,
        hash: u64,
        image: &crate::RenderImage,
    ) -> Option<ID3D11ShaderResourceView> {
        if let Some(srv) = self.custom_textures.get(&hash) {
            return Some(srv.clone());
        }
        let size = image.size(0);
        let (width, height) = (size.width.0.max(0) as u32, size.height.0.max(0) as u32);
        if width == 0 || height == 0 || width > 16384 || height > 16384 {
            return None;
        }
        let bytes = image.as_bytes(0)?;
        if bytes.len() < (width * height * 4) as usize {
            return None;
        }
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        let subresource = D3D11_SUBRESOURCE_DATA {
            pSysMem: bytes.as_ptr() as *const core::ffi::c_void,
            SysMemPitch: width * 4,
            SysMemSlicePitch: width * height * 4,
        };
        let mut texture: Option<ID3D11Texture2D> = None;
        let created = unsafe {
            self.devices
                .device
                .CreateTexture2D(&desc, Some(&subresource), Some(&mut texture))
        };
        if created.is_err() {
            return None;
        }
        let texture = texture?;
        let srv_desc = D3D11_SHADER_RESOURCE_VIEW_DESC {
            Format: DXGI_FORMAT_B8G8R8A8_UNORM,
            ViewDimension: D3D11_SRV_DIMENSION_TEXTURE2D,
            Anonymous: D3D11_SHADER_RESOURCE_VIEW_DESC_0 {
                Texture2D: D3D11_TEX2D_SRV {
                    MostDetailedMip: 0,
                    MipLevels: 1,
                },
            },
        };
        let mut srv: Option<ID3D11ShaderResourceView> = None;
        let created = unsafe {
            self.devices
                .device
                .CreateShaderResourceView(&texture, Some(&srv_desc), Some(&mut srv))
        };
        if created.is_err() {
            return None;
        }
        let srv = srv?;
        if self.custom_textures.len() >= 16 {
            self.custom_textures.clear();
        }
        self.custom_textures.insert(hash, srv.clone());
        Some(srv)
    }

    /// PlainUI patch: sampler state for a packed config
    /// (bits 0-1 filter, 2-3 mip filter, 4-5 address; cached, bounded).
    fn custom_sampler(&mut self, packed: u32) -> Option<ID3D11SamplerState> {
        if let Some(sampler) = self.custom_samplers.get(&packed) {
            return Some(sampler.clone());
        }
        let filter_mode = packed & 0b11;
        let mip_mode = (packed >> 2) & 0b11;
        let address_mode = (packed >> 4) & 0b11;
        let filter = match (filter_mode, mip_mode) {
            (0, 0) => D3D11_FILTER_MIN_MAG_MIP_POINT,
            (0, _) => D3D11_FILTER_MIN_MAG_POINT_MIP_LINEAR,
            (_, 0) => D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT,
            _ => D3D11_FILTER_MIN_MAG_MIP_LINEAR,
        };
        let address = match address_mode {
            1 => D3D11_TEXTURE_ADDRESS_WRAP,
            2 => D3D11_TEXTURE_ADDRESS_MIRROR,
            _ => D3D11_TEXTURE_ADDRESS_CLAMP,
        };
        let desc = D3D11_SAMPLER_DESC {
            Filter: filter,
            AddressU: address,
            AddressV: address,
            AddressW: address,
            MipLODBias: 0.0,
            MaxAnisotropy: 1,
            ComparisonFunc: D3D11_COMPARISON_NEVER,
            BorderColor: [0.0; 4],
            MinLOD: 0.0,
            MaxLOD: 0.0,
        };
        let mut sampler: Option<ID3D11SamplerState> = None;
        let created = unsafe {
            self.devices
                .device
                .CreateSamplerState(&desc, Some(&mut sampler))
        };
        if created.is_err() {
            return None;
        }
        let sampler = sampler?;
        if self.custom_samplers.len() >= 16 {
            self.custom_samplers.clear();
        }
        self.custom_samplers.insert(packed, sampler.clone());
        Some(sampler)
    }

    fn draw_custom_quad_instance(
        &mut self,
        quad: &CustomQuad,
        hash: u64,
        source: Option<&str>,
        texture_image: Option<&crate::RenderImage>,
        extras: &[(Option<&crate::RenderImage>, u32, u64); 2],
        level: usize,
    ) -> Result<()> {
        let Some(pixel) = self.custom_pixel_shader(hash, source) else {
            return Ok(());
        };
        let vertex = self.custom_vertex()?;
        if self.custom_instance_capacity < 1 {
            let buffer =
                create_buffer(&self.devices.device, std::mem::size_of::<CustomQuad>(), 16)?;
            let view = create_buffer_view(&self.devices.device, &buffer)?;
            self.custom_instance_buffer = Some(buffer);
            self.custom_instance_view = view;
            self.custom_instance_capacity = 16;
        }
        let buffer = self.custom_instance_buffer.as_ref().unwrap();
        update_buffer(
            &self.devices.device_context,
            buffer,
            std::slice::from_ref(quad),
        )?;
        let blend = self.pipelines.fx_quad_pipeline.blend_state.clone();
        set_pipeline_state(
            &self.devices.device_context,
            &self.custom_instance_view,
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &self.resources.viewport,
            &vertex,
            &pixel,
            &self.globals.global_params_buffer,
            &blend,
        );
        // PlainUI patch: optional user texture at t2/s1 (created
        // once per image, cached; unbound after the draw so later
        // quads never sample a stale binding).
        let texture_hash = ((quad.pad1 as u64) << 32) | quad.pad0 as u64;
        let user_srv = if texture_hash != 0 {
            texture_image.and_then(|image| self.custom_texture_srv(texture_hash, image))
        } else {
            None
        };
        let user_sampler = if user_srv.is_some() {
            self.custom_sampler(quad.pad2)
        } else {
            None
        };
        unsafe {
            self.devices
                .device_context
                .PSSetSamplers(0, Some(&self.globals.sampler));
            self.devices
                .device_context
                .VSSetShaderResources(0, Some(&self.resources.fx_capture_srv[level]));
            self.devices
                .device_context
                .PSSetShaderResources(0, Some(&self.resources.fx_capture_srv[level]));
            // PlainUI patch: user texture binds at PS slot 2
            // (`t_user : register(t2)` in the prelude). Slot 1
            // holds the `custom_quads` structured buffer set by
            // `set_pipeline_state` and must not be overwritten.
            if let Some(srv) = &user_srv {
                let views = [Some(srv.clone())];
                self.devices
                    .device_context
                    .PSSetShaderResources(2, Some(&views));
                if let Some(sampler) = &user_sampler {
                    let samplers = [Some(sampler.clone())];
                    self.devices
                        .device_context
                        .PSSetSamplers(1, Some(&samplers));
                }
            } else {
                let unbound: [Option<ID3D11ShaderResourceView>; 1] = [None];
                self.devices
                    .device_context
                    .PSSetShaderResources(2, Some(&unbound));
            }
            // PlainUI patch: extra user textures at t3/s2 and
            // t4/s3 (slots 3/4 SRV, 2/3 samplers), unbound after.
            for (slot, (extra_image, packed, extra_hash)) in extras.iter().enumerate() {
                let srv_slot = 3 + slot as u32;
                let sampler_slot = 2 + slot as u32;
                let extra_srv = if *extra_hash != 0 {
                    extra_image.and_then(|image| self.custom_texture_srv(*extra_hash, image))
                } else {
                    None
                };
                if let Some(srv) = &extra_srv {
                    let views = [Some(srv.clone())];
                    self.devices
                        .device_context
                        .PSSetShaderResources(srv_slot, Some(&views));
                    if let Some(sampler) = self.custom_sampler(*packed) {
                        let samplers = [Some(sampler)];
                        self.devices
                            .device_context
                            .PSSetSamplers(sampler_slot, Some(&samplers));
                    }
                }
            }
            self.devices.device_context.DrawInstanced(4, 1, 0, 0);
            for slot in 0..2u32 {
                let unbound: [Option<ID3D11ShaderResourceView>; 1] = [None];
                self.devices
                    .device_context
                    .PSSetShaderResources(3 + slot, Some(&unbound));
                let unbound_sampler: [Option<ID3D11SamplerState>; 1] = [None];
                self.devices
                    .device_context
                    .PSSetSamplers(2 + slot, Some(&unbound_sampler));
            }
            let unbound_srv: [Option<ID3D11ShaderResourceView>; 1] = [None];
            self.devices
                .device_context
                .PSSetShaderResources(2, Some(&unbound_srv));
            let unbound_sampler: [Option<ID3D11SamplerState>; 1] = [None];
            self.devices
                .device_context
                .PSSetSamplers(1, Some(&unbound_sampler));
            // PlainUI patch: unbind the captured-sprite slot too —
            // the capture texture must be free to become a render
            // target for the next capture (no SRV+RT hazard).
            self.devices
                .device_context
                .PSSetShaderResources(0, Some(&unbound_srv));
            self.devices
                .device_context
                .PSSetSamplers(0, Some(&unbound_sampler));
        }
        Ok(())
    }

    /// PlainUI patch: render a captured sub-scene into the fx
    /// capture texture, then composite it through a user custom
    /// fragment shader.
    fn draw_custom_capture(&mut self, capture: &CustomCapture) -> Result<()> {
        // PlainUI patch: per-depth capture level (see draw_fx_capture).
        let level = self.fx_level();
        self.unbind_sprite_srv();
        unsafe {
            self.devices.device_context.ClearRenderTargetView(
                self.resources.fx_capture_view[level][0].as_ref().unwrap(),
                &[0.0; 4],
            );
            self.devices
                .device_context
                .OMSetRenderTargets(Some(&self.resources.fx_capture_view[level]), None);
        }
        self.capture_depth += 1;
        let result = self.draw_batches(&capture.scene);
        self.capture_depth = self.capture_depth.saturating_sub(1);
        self.unbind_sprite_srv();
        unsafe {
            self.devices
                .device_context
                .OMSetRenderTargets(Some(self.active_rt_view()), None);
        }
        result?;
        let width = self.resources.width as f32;
        let height = self.resources.height as f32;
        let mut uniforms = [[0.0f32; 4]; 8];
        for (index, uniform) in capture.uniforms.iter().take(8).enumerate() {
            uniforms[index] = *uniform;
        }
        let quad = CustomQuad {
            order: 0,
            shader_hash_lo: capture.shader_hash_lo,
            shader_hash_hi: capture.shader_hash_hi,
            uniform_count: capture.uniforms.len().min(8) as u32,
            uniform_offset: 0,
            pad0: capture.texture_hash_lo,
            pad1: capture.texture_hash_hi,
            pad2: capture.sampler_packed,
            bounds: capture.dest,
            content_mask: ContentMask {
                bounds: Bounds::new(
                    Point::new(ScaledPixels(0.0), ScaledPixels(0.0)),
                    Size::new(ScaledPixels(width), ScaledPixels(height)),
                ),
            },
            source_bounds: Bounds::new(
                Point::new(ScaledPixels(0.0), ScaledPixels(0.0)),
                Size::new(ScaledPixels(width), ScaledPixels(height)),
            ),
            corner_radii: capture.corner_radii,
            transform: capture.transform,
            transform_inv: capture.transform_inv,
            opacity: capture.opacity,
            pad3: 0,
            pad4: 0,
            pad5: 0,
            texture2_hash_lo: capture.texture2_hash_lo,
            texture2_hash_hi: capture.texture2_hash_hi,
            sampler2_packed: capture.sampler2_packed,
            texture3_hash_lo: capture.texture3_hash_lo,
            texture3_hash_hi: capture.texture3_hash_hi,
            sampler3_packed: capture.sampler3_packed,
            uniforms,
        };
        let hash = ((quad.shader_hash_hi as u64) << 32) | quad.shader_hash_lo as u64;
        self.draw_custom_quad_instance(
            &quad,
            hash,
            Some(&capture.source),
            capture.texture.as_deref(),
            &[
                (
                    capture.texture2.as_deref(),
                    capture.sampler2_packed,
                    ((capture.texture2_hash_hi as u64) << 32) | capture.texture2_hash_lo as u64,
                ),
                (
                    capture.texture3.as_deref(),
                    capture.sampler3_packed,
                    ((capture.texture3_hash_hi as u64) << 32) | capture.texture3_hash_lo as u64,
                ),
            ],
            level,
        )
    }

    /// PlainUI patch: separable two-pass blur of the fx capture
    /// texture (H capture->blur, V blur->capture) for high quality.
    /// `region` (already grown by the caller to cover every tap)
    /// clamps the rasterization viewport so a small element does
    /// not pay a full-window blur; the textures stay window-sized.
    fn blur_fx_capture(
        &mut self,
        blur_radius: f32,
        level: usize,
        region: &Bounds<ScaledPixels>,
    ) -> Result<()> {
        let width = self.resources.width as f32;
        let height = self.resources.height as f32;
        let left = region.origin.x.0.max(0.0);
        let top = region.origin.y.0.max(0.0);
        let right = (region.origin.x.0 + region.size.width.0).clamp(0.0, width);
        let bottom = (region.origin.y.0 + region.size.height.0).clamp(0.0, height);
        let (view_x, view_y, view_w, view_h) = if right > left && bottom > top {
            (left, top, right - left, bottom - top)
        } else {
            (0.0, 0.0, width, height)
        };
        let viewport = [D3D11_VIEWPORT {
            TopLeftX: view_x,
            TopLeftY: view_y,
            Width: view_w,
            Height: view_h,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        }];
        let make_pass_quad = |pad: u32| FxQuad {
            order: 0,
            pad,
            blur_radius,
            opacity: 1.0,
            blur_quality: 1,
            inner_kind: 0,
            pad2: 0,
            pad3: 0,
            bounds: Bounds::new(
                Point::new(ScaledPixels(0.0), ScaledPixels(0.0)),
                Size::new(ScaledPixels(width), ScaledPixels(height)),
            ),
            content_mask: ContentMask {
                bounds: Bounds::new(
                    Point::new(ScaledPixels(0.0), ScaledPixels(0.0)),
                    Size::new(ScaledPixels(width), ScaledPixels(height)),
                ),
            },
            source_bounds: Bounds::new(
                Point::new(ScaledPixels(0.0), ScaledPixels(0.0)),
                Size::new(ScaledPixels(width), ScaledPixels(height)),
            ),
            corner_radii: Corners::default(),
            transform: TransformationMatrix::unit(),
            transform_inv: TransformationMatrix::unit(),
            color_matrix: [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
            inner_color: [0.0; 4],
            inner_params: [0.0; 4],
        };
        // Horizontal: capture -> blur.
        self.unbind_sprite_srv();
        unsafe {
            self.devices.device_context.ClearRenderTargetView(
                self.resources.fx_blur_view[level][0].as_ref().unwrap(),
                &[0.0; 4],
            );
            self.devices
                .device_context
                .OMSetRenderTargets(Some(&self.resources.fx_blur_view[level]), None);
        }
        self.pipelines.fx_quad_pipeline.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            std::slice::from_ref(&make_pass_quad(1)),
        )?;
        self.pipelines.fx_quad_pipeline.draw_with_texture(
            &self.devices.device_context,
            &self.resources.fx_capture_srv[level],
            &viewport,
            &self.globals.global_params_buffer,
            &self.globals.sampler,
            1,
        )?;
        // Vertical: blur -> capture.
        self.unbind_sprite_srv();
        unsafe {
            self.devices.device_context.ClearRenderTargetView(
                self.resources.fx_capture_view[level][0].as_ref().unwrap(),
                &[0.0; 4],
            );
            self.devices
                .device_context
                .OMSetRenderTargets(Some(&self.resources.fx_capture_view[level]), None);
        }
        self.pipelines.fx_quad_pipeline.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            std::slice::from_ref(&make_pass_quad(2)),
        )?;
        self.pipelines.fx_quad_pipeline.draw_with_texture(
            &self.devices.device_context,
            &self.resources.fx_blur_srv[level],
            &viewport,
            &self.globals.global_params_buffer,
            &self.globals.sampler,
            1,
        )?;
        unsafe {
            self.devices
                .device_context
                .OMSetRenderTargets(Some(self.active_rt_view()), None);
        }
        Ok(())
    }

    fn draw_gradient_quads(&mut self, gradient_quads: &[GradientQuad]) -> Result<()> {
        if gradient_quads.is_empty() {
            return Ok(());
        }
        self.pipelines.gradient_quad_pipeline.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            gradient_quads,
        )?;
        self.pipelines.gradient_quad_pipeline.draw(
            &self.devices.device_context,
            &self.resources.viewport,
            &self.globals.global_params_buffer,
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            4,
            gradient_quads.len() as u32,
        )
    }

    fn copy_region_to_fx_capture(&mut self, quad: &FxQuad, level: usize) -> Result<()> {
        self.copy_region_to_capture_bounds(&quad.source_bounds, level)
    }

    /// PlainUI patch: copy a frame region into the fx capture
    /// texture at `level` (shared by fx backdrop and custom-shader
    /// quads).
    fn copy_region_to_capture_bounds(
        &mut self,
        source_bounds: &Bounds<ScaledPixels>,
        level: usize,
    ) -> Result<()> {
        let src_box = D3D11_BOX {
            left: (source_bounds.origin.x.0).max(0.0) as u32,
            top: (source_bounds.origin.y.0).max(0.0) as u32,
            front: 0,
            right: ((source_bounds.origin.x.0 + source_bounds.size.width.0)
                .clamp(0.0, self.resources.width as f32)) as u32,
            bottom: ((source_bounds.origin.y.0 + source_bounds.size.height.0)
                .clamp(0.0, self.resources.height as f32)) as u32,
            back: 1,
        };
        if src_box.right <= src_box.left || src_box.bottom <= src_box.top {
            return Ok(());
        }
        unsafe {
            self.devices.device_context.OMSetRenderTargets(None, None);
            self.devices.device_context.CopySubresourceRegion(
                &self.resources.fx_capture_texture[level],
                0,
                src_box.left,
                src_box.top,
                0,
                &*self.resources.render_target,
                0,
                Some(&src_box),
            );
            self.devices
                .device_context
                .OMSetRenderTargets(Some(self.active_rt_view()), None);
        }
        Ok(())
    }

    /// PlainUI patch: copy a frame region into the fx blur
    /// texture at `level` (used as the blend backdrop `t_blend`).
    fn copy_region_to_blur_bounds(
        &mut self,
        source_bounds: &Bounds<ScaledPixels>,
        level: usize,
    ) -> Result<()> {
        let src_box = D3D11_BOX {
            left: (source_bounds.origin.x.0).max(0.0) as u32,
            top: (source_bounds.origin.y.0).max(0.0) as u32,
            front: 0,
            right: ((source_bounds.origin.x.0 + source_bounds.size.width.0)
                .clamp(0.0, self.resources.width as f32)) as u32,
            bottom: ((source_bounds.origin.y.0 + source_bounds.size.height.0)
                .clamp(0.0, self.resources.height as f32)) as u32,
            back: 1,
        };
        if src_box.right <= src_box.left || src_box.bottom <= src_box.top {
            return Ok(());
        }
        unsafe {
            self.devices.device_context.OMSetRenderTargets(None, None);
            self.devices.device_context.CopySubresourceRegion(
                &self.resources.fx_blur_texture[level],
                0,
                src_box.left,
                src_box.top,
                0,
                &*self.resources.render_target,
                0,
                Some(&src_box),
            );
            self.devices
                .device_context
                .OMSetRenderTargets(Some(self.active_rt_view()), None);
        }
        Ok(())
    }

    fn draw_fx_quad_instances(&mut self, quads: &[FxQuad], level: usize) -> Result<()> {
        if quads.is_empty() {
            return Ok(());
        }
        self.pipelines.fx_quad_pipeline.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            quads,
        )?;
        // PlainUI patch: blend-mode quads additionally sample
        // the backdrop copy at PS t2/s2 (unbound after draw).
        let needs_blend = quads.iter().any(|quad| quad.pad2 != 0);
        if needs_blend {
            unsafe {
                self.devices
                    .device_context
                    .PSSetShaderResources(2, Some(&self.resources.fx_blur_srv[level]));
                self.devices
                    .device_context
                    .PSSetSamplers(2, Some(&self.globals.sampler));
            }
        }
        let result = self.pipelines.fx_quad_pipeline.draw_with_texture(
            &self.devices.device_context,
            &self.resources.fx_capture_srv[level],
            &self.resources.viewport,
            &self.globals.global_params_buffer,
            &self.globals.sampler,
            quads.len() as u32,
        );
        if needs_blend {
            unsafe {
                let unbound: [Option<ID3D11ShaderResourceView>; 1] = [None];
                self.devices
                    .device_context
                    .PSSetShaderResources(2, Some(&unbound));
                let unbound_sampler: [Option<ID3D11SamplerState>; 1] = [None];
                self.devices
                    .device_context
                    .PSSetSamplers(2, Some(&unbound_sampler));
            }
        }
        result
    }

    pub(crate) fn resize(&mut self, new_size: Size<DevicePixels>) -> Result<()> {
        let width = new_size.width.0.max(1) as u32;
        let height = new_size.height.0.max(1) as u32;
        if self.resources.width == width && self.resources.height == height {
            return Ok(());
        }
        self.resources.width = width;
        self.resources.height = height;

        // Clear the render target before resizing
        unsafe { self.devices.device_context.OMSetRenderTargets(None, None) };
        unsafe { ManuallyDrop::drop(&mut self.resources.render_target) };
        drop(self.resources.render_target_view[0].take().unwrap());

        // Resizing the swap chain requires a call to the underlying DXGI adapter, which can return the device removed error.
        // The app might have moved to a monitor that's attached to a different graphics device.
        // When a graphics device is removed or reset, the desktop resolution often changes, resulting in a window size change.
        // But here we just return the error, because we are handling device lost scenarios elsewhere.
        unsafe {
            self.resources
                .swap_chain
                .ResizeBuffers(
                    BUFFER_COUNT as u32,
                    width,
                    height,
                    RENDER_TARGET_FORMAT,
                    DXGI_SWAP_CHAIN_FLAG(0),
                )
                .context("Failed to resize swap chain")?;
        }

        self.resources
            .recreate_resources(&self.devices, width, height)?;
        unsafe {
            self.devices
                .device_context
                .OMSetRenderTargets(Some(&self.resources.render_target_view), None);
        }

        Ok(())
    }

    fn draw_shadows(&mut self, shadows: &[Shadow]) -> Result<()> {
        if shadows.is_empty() {
            return Ok(());
        }
        self.pipelines.shadow_pipeline.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            shadows,
        )?;
        self.pipelines.shadow_pipeline.draw(
            &self.devices.device_context,
            &self.resources.viewport,
            &self.globals.global_params_buffer,
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            4,
            shadows.len() as u32,
        )
    }

    fn draw_quads(&mut self, quads: &[Quad]) -> Result<()> {
        if quads.is_empty() {
            return Ok(());
        }
        self.pipelines.quad_pipeline.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            quads,
        )?;
        self.pipelines.quad_pipeline.draw(
            &self.devices.device_context,
            &self.resources.viewport,
            &self.globals.global_params_buffer,
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            4,
            quads.len() as u32,
        )
    }

    fn draw_paths_to_intermediate(&mut self, paths: &[Path<ScaledPixels>]) -> Result<()> {
        if paths.is_empty() {
            return Ok(());
        }

        // Clear intermediate MSAA texture
        unsafe {
            self.devices.device_context.ClearRenderTargetView(
                self.resources.path_intermediate_msaa_view[0]
                    .as_ref()
                    .unwrap(),
                &[0.0; 4],
            );
            // Set intermediate MSAA texture as render target
            self.devices
                .device_context
                .OMSetRenderTargets(Some(&self.resources.path_intermediate_msaa_view), None);
        }

        // Collect all vertices and sprites for a single draw call
        let mut vertices = Vec::new();

        for path in paths {
            vertices.extend(path.vertices.iter().map(|v| PathRasterizationSprite {
                xy_position: v.xy_position,
                st_position: v.st_position,
                color: path.color,
                bounds: path.clipped_bounds(),
            }));
        }

        self.pipelines.path_rasterization_pipeline.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            &vertices,
        )?;
        self.pipelines.path_rasterization_pipeline.draw(
            &self.devices.device_context,
            &self.resources.viewport,
            &self.globals.global_params_buffer,
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLELIST,
            vertices.len() as u32,
            1,
        )?;

        // Resolve MSAA to non-MSAA intermediate texture
        unsafe {
            self.devices.device_context.ResolveSubresource(
                &self.resources.path_intermediate_texture,
                0,
                &self.resources.path_intermediate_msaa_texture,
                0,
                RENDER_TARGET_FORMAT,
            );
            // Restore the active render target (main frame, or the
            // fx capture target while capturing — PlainUI patch).
            self.devices
                .device_context
                .OMSetRenderTargets(Some(self.active_rt_view()), None);
        }

        Ok(())
    }

    fn draw_paths_from_intermediate(&mut self, paths: &[Path<ScaledPixels>]) -> Result<()> {
        let Some(first_path) = paths.first() else {
            return Ok(());
        };

        // When copying paths from the intermediate texture to the drawable,
        // each pixel must only be copied once, in case of transparent paths.
        //
        // If all paths have the same draw order, then their bounds are all
        // disjoint, so we can copy each path's bounds individually. If this
        // batch combines different draw orders, we perform a single copy
        // for a minimal spanning rect.
        let sprites = if paths.last().unwrap().order == first_path.order {
            paths
                .iter()
                .map(|path| PathSprite {
                    bounds: path.clipped_bounds(),
                })
                .collect::<Vec<_>>()
        } else {
            let mut bounds = first_path.clipped_bounds();
            for path in paths.iter().skip(1) {
                bounds = bounds.union(&path.clipped_bounds());
            }
            vec![PathSprite { bounds }]
        };

        self.pipelines.path_sprite_pipeline.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            &sprites,
        )?;

        // Draw the sprites with the path texture
        self.pipelines.path_sprite_pipeline.draw_with_texture(
            &self.devices.device_context,
            &self.resources.path_intermediate_srv,
            &self.resources.viewport,
            &self.globals.global_params_buffer,
            &self.globals.sampler,
            sprites.len() as u32,
        )
    }

    fn draw_underlines(&mut self, underlines: &[Underline]) -> Result<()> {
        if underlines.is_empty() {
            return Ok(());
        }
        self.pipelines.underline_pipeline.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            underlines,
        )?;
        self.pipelines.underline_pipeline.draw(
            &self.devices.device_context,
            &self.resources.viewport,
            &self.globals.global_params_buffer,
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            4,
            underlines.len() as u32,
        )
    }

    fn draw_monochrome_sprites(
        &mut self,
        texture_id: AtlasTextureId,
        sprites: &[MonochromeSprite],
    ) -> Result<()> {
        if sprites.is_empty() {
            return Ok(());
        }
        self.pipelines.mono_sprites.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            sprites,
        )?;
        let texture_view = self.atlas.get_texture_view(texture_id);
        self.pipelines.mono_sprites.draw_with_texture(
            &self.devices.device_context,
            &texture_view,
            &self.resources.viewport,
            &self.globals.global_params_buffer,
            &self.globals.sampler,
            sprites.len() as u32,
        )
    }

    fn draw_polychrome_sprites(
        &mut self,
        texture_id: AtlasTextureId,
        sprites: &[PolychromeSprite],
    ) -> Result<()> {
        if sprites.is_empty() {
            return Ok(());
        }
        self.pipelines.poly_sprites.update_buffer(
            &self.devices.device,
            &self.devices.device_context,
            sprites,
        )?;
        let texture_view = self.atlas.get_texture_view(texture_id);
        self.pipelines.poly_sprites.draw_with_texture(
            &self.devices.device_context,
            &texture_view,
            &self.resources.viewport,
            &self.globals.global_params_buffer,
            &self.globals.sampler,
            sprites.len() as u32,
        )
    }

    fn draw_surfaces(&mut self, surfaces: &[PaintSurface]) -> Result<()> {
        if surfaces.is_empty() {
            return Ok(());
        }
        Ok(())
    }

    pub(crate) fn gpu_specs(&self) -> Result<GpuSpecs> {
        let desc = unsafe { self.devices.adapter.GetDesc1() }?;
        let is_software_emulated = (desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32) != 0;
        let device_name = String::from_utf16_lossy(&desc.Description)
            .trim_matches(char::from(0))
            .to_string();
        let driver_name = match desc.VendorId {
            0x10DE => "NVIDIA Corporation".to_string(),
            0x1002 => "AMD Corporation".to_string(),
            0x8086 => "Intel Corporation".to_string(),
            id => format!("Unknown Vendor (ID: {:#X})", id),
        };
        let driver_version = match desc.VendorId {
            0x10DE => nvidia::get_driver_version(),
            0x1002 => amd::get_driver_version(),
            // For Intel and other vendors, we use the DXGI API to get the driver version.
            _ => dxgi::get_driver_version(&self.devices.adapter),
        }
        .context("Failed to get gpu driver info")
        .log_err()
        .unwrap_or("Unknown Driver".to_string());
        Ok(GpuSpecs {
            is_software_emulated,
            device_name,
            driver_name,
            driver_info: driver_version,
        })
    }

    pub(crate) fn get_font_info() -> &'static FontInfo {
        static CACHED_FONT_INFO: OnceLock<FontInfo> = OnceLock::new();
        CACHED_FONT_INFO.get_or_init(|| unsafe {
            let factory: IDWriteFactory5 = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).unwrap();
            let render_params: IDWriteRenderingParams1 =
                factory.CreateRenderingParams().unwrap().cast().unwrap();
            FontInfo {
                gamma_ratios: Self::get_gamma_ratios(render_params.GetGamma()),
                grayscale_enhanced_contrast: render_params.GetGrayscaleEnhancedContrast(),
            }
        })
    }

    // Gamma ratios for brightening/darkening edges for better contrast
    // https://github.com/microsoft/terminal/blob/1283c0f5b99a2961673249fa77c6b986efb5086c/src/renderer/atlas/dwrite.cpp#L50
    fn get_gamma_ratios(gamma: f32) -> [f32; 4] {
        const GAMMA_INCORRECT_TARGET_RATIOS: [[f32; 4]; 13] = [
            [0.0000 / 4.0, 0.0000 / 4.0, 0.0000 / 4.0, 0.0000 / 4.0], // gamma = 1.0
            [0.0166 / 4.0, -0.0807 / 4.0, 0.2227 / 4.0, -0.0751 / 4.0], // gamma = 1.1
            [0.0350 / 4.0, -0.1760 / 4.0, 0.4325 / 4.0, -0.1370 / 4.0], // gamma = 1.2
            [0.0543 / 4.0, -0.2821 / 4.0, 0.6302 / 4.0, -0.1876 / 4.0], // gamma = 1.3
            [0.0739 / 4.0, -0.3963 / 4.0, 0.8167 / 4.0, -0.2287 / 4.0], // gamma = 1.4
            [0.0933 / 4.0, -0.5161 / 4.0, 0.9926 / 4.0, -0.2616 / 4.0], // gamma = 1.5
            [0.1121 / 4.0, -0.6395 / 4.0, 1.1588 / 4.0, -0.2877 / 4.0], // gamma = 1.6
            [0.1300 / 4.0, -0.7649 / 4.0, 1.3159 / 4.0, -0.3080 / 4.0], // gamma = 1.7
            [0.1469 / 4.0, -0.8911 / 4.0, 1.4644 / 4.0, -0.3234 / 4.0], // gamma = 1.8
            [0.1627 / 4.0, -1.0170 / 4.0, 1.6051 / 4.0, -0.3347 / 4.0], // gamma = 1.9
            [0.1773 / 4.0, -1.1420 / 4.0, 1.7385 / 4.0, -0.3426 / 4.0], // gamma = 2.0
            [0.1908 / 4.0, -1.2652 / 4.0, 1.8650 / 4.0, -0.3476 / 4.0], // gamma = 2.1
            [0.2031 / 4.0, -1.3864 / 4.0, 1.9851 / 4.0, -0.3501 / 4.0], // gamma = 2.2
        ];

        const NORM13: f32 = ((0x10000 as f64) / (255.0 * 255.0) * 4.0) as f32;
        const NORM24: f32 = ((0x100 as f64) / (255.0) * 4.0) as f32;

        let index = ((gamma * 10.0).round() as usize).clamp(10, 22) - 10;
        let ratios = GAMMA_INCORRECT_TARGET_RATIOS[index];

        [
            ratios[0] * NORM13,
            ratios[1] * NORM24,
            ratios[2] * NORM13,
            ratios[3] * NORM24,
        ]
    }
}

impl DirectXResources {
    pub fn new(
        devices: &DirectXRendererDevices,
        width: u32,
        height: u32,
        hwnd: HWND,
        disable_direct_composition: bool,
    ) -> Result<ManuallyDrop<Self>> {
        let swap_chain = if disable_direct_composition {
            create_swap_chain(&devices.dxgi_factory, &devices.device, hwnd, width, height)?
        } else {
            create_swap_chain_for_composition(
                &devices.dxgi_factory,
                &devices.device,
                width,
                height,
            )?
        };

        let (
            render_target,
            render_target_view,
            path_intermediate_texture,
            path_intermediate_srv,
            path_intermediate_msaa_texture,
            path_intermediate_msaa_view,
            fx_capture_texture,
            fx_capture_srv,
            fx_capture_view,
            fx_blur_texture,
            fx_blur_srv,
            fx_blur_view,
            viewport,
            fx_capture_texture_1,
            fx_capture_srv_1,
            fx_capture_view_1,
            fx_blur_texture_1,
            fx_blur_srv_1,
            fx_blur_view_1,
        ) = create_resources(devices, &swap_chain, width, height)?;
        set_rasterizer_state(&devices.device, &devices.device_context)?;

        Ok(ManuallyDrop::new(Self {
            swap_chain,
            render_target,
            render_target_view,
            fx_capture_texture: [fx_capture_texture, fx_capture_texture_1],
            fx_capture_srv: [fx_capture_srv, fx_capture_srv_1],
            fx_capture_view: [fx_capture_view, fx_capture_view_1],
            fx_blur_texture: [fx_blur_texture, fx_blur_texture_1],
            fx_blur_srv: [fx_blur_srv, fx_blur_srv_1],
            fx_blur_view: [fx_blur_view, fx_blur_view_1],
            path_intermediate_texture,
            path_intermediate_msaa_texture,
            path_intermediate_msaa_view,
            path_intermediate_srv,
            viewport,
            width,
            height,
        }))
    }

    #[inline]
    fn recreate_resources(
        &mut self,
        devices: &DirectXRendererDevices,
        width: u32,
        height: u32,
    ) -> Result<()> {
        let (
            render_target,
            render_target_view,
            path_intermediate_texture,
            path_intermediate_srv,
            path_intermediate_msaa_texture,
            path_intermediate_msaa_view,
            fx_capture_texture,
            fx_capture_srv,
            fx_capture_view,
            fx_blur_texture,
            fx_blur_srv,
            fx_blur_view,
            viewport,
            fx_capture_texture_1,
            fx_capture_srv_1,
            fx_capture_view_1,
            fx_blur_texture_1,
            fx_blur_srv_1,
            fx_blur_view_1,
        ) = create_resources(devices, &self.swap_chain, width, height)?;
        self.render_target = render_target;
        self.render_target_view = render_target_view;
        self.fx_capture_texture = [fx_capture_texture, fx_capture_texture_1];
        self.fx_capture_srv = [fx_capture_srv, fx_capture_srv_1];
        self.fx_capture_view = [fx_capture_view, fx_capture_view_1];
        self.fx_blur_texture = [fx_blur_texture, fx_blur_texture_1];
        self.fx_blur_srv = [fx_blur_srv, fx_blur_srv_1];
        self.fx_blur_view = [fx_blur_view, fx_blur_view_1];
        self.path_intermediate_texture = path_intermediate_texture;
        self.path_intermediate_msaa_texture = path_intermediate_msaa_texture;
        self.path_intermediate_msaa_view = path_intermediate_msaa_view;
        self.path_intermediate_srv = path_intermediate_srv;
        self.viewport = viewport;
        Ok(())
    }
}

/// PlainUI patch: bounds grown by `grow` on every side (used to
/// clamp the separable-blur viewport to the tapped region).
fn fx_grown_bounds(bounds: &Bounds<ScaledPixels>, grow: f32) -> Bounds<ScaledPixels> {
    Bounds::new(
        Point::new(
            ScaledPixels(bounds.origin.x.0 - grow),
            ScaledPixels(bounds.origin.y.0 - grow),
        ),
        Size::new(
            ScaledPixels(bounds.size.width.0 + grow * 2.0),
            ScaledPixels(bounds.size.height.0 + grow * 2.0),
        ),
    )
}

/// PlainUI patch: minimum draw order in a batch (for ordered
/// fx-capture flushing in `draw_batches`).
fn fx_batch_min_order(batch: &PrimitiveBatch) -> u32 {
    match batch {
        PrimitiveBatch::Shadows(values) => values.first().map(|v| v.order),
        PrimitiveBatch::Quads(values) => values.first().map(|v| v.order),
        PrimitiveBatch::Paths(values) => values.first().map(|v| v.order),
        PrimitiveBatch::Underlines(values) => values.first().map(|v| v.order),
        PrimitiveBatch::MonochromeSprites { sprites, .. } => sprites.first().map(|v| v.order),
        PrimitiveBatch::PolychromeSprites { sprites, .. } => sprites.first().map(|v| v.order),
        PrimitiveBatch::Surfaces(values) => values.first().map(|v| v.order),
        PrimitiveBatch::FxQuads(values) => values.first().map(|v| v.order),
        PrimitiveBatch::GradientQuads(values) => values.first().map(|v| v.order),
        PrimitiveBatch::CustomQuads(values) => values.first().map(|v| v.order),
    }
    .unwrap_or(u32::MAX)
}

impl DirectXRenderPipelines {
    pub fn new(device: &ID3D11Device) -> Result<Self> {
        let shadow_pipeline = PipelineState::new(
            device,
            "shadow_pipeline",
            ShaderModule::Shadow,
            4,
            create_blend_state(device)?,
        )?;
        let quad_pipeline = PipelineState::new(
            device,
            "quad_pipeline",
            ShaderModule::Quad,
            64,
            create_blend_state(device)?,
        )?;
        let path_rasterization_pipeline = PipelineState::new(
            device,
            "path_rasterization_pipeline",
            ShaderModule::PathRasterization,
            32,
            create_blend_state_for_path_rasterization(device)?,
        )?;
        let path_sprite_pipeline = PipelineState::new(
            device,
            "path_sprite_pipeline",
            ShaderModule::PathSprite,
            4,
            create_blend_state_for_path_sprite(device)?,
        )?;
        let underline_pipeline = PipelineState::new(
            device,
            "underline_pipeline",
            ShaderModule::Underline,
            4,
            create_blend_state(device)?,
        )?;
        let mono_sprites = PipelineState::new(
            device,
            "monochrome_sprite_pipeline",
            ShaderModule::MonochromeSprite,
            512,
            create_blend_state(device)?,
        )?;
        let poly_sprites = PipelineState::new(
            device,
            "polychrome_sprite_pipeline",
            ShaderModule::PolychromeSprite,
            16,
            create_blend_state(device)?,
        )?;
        let fx_quad_pipeline = PipelineState::new(
            device,
            "fx_quad_pipeline",
            ShaderModule::FxQuad,
            16,
            create_blend_state(device)?,
        )?;
        let gradient_quad_pipeline = PipelineState::new(
            device,
            "gradient_quad_pipeline",
            ShaderModule::GradientQuad,
            16,
            create_blend_state(device)?,
        )?;

        Ok(Self {
            shadow_pipeline,
            quad_pipeline,
            path_rasterization_pipeline,
            path_sprite_pipeline,
            underline_pipeline,
            mono_sprites,
            poly_sprites,
            fx_quad_pipeline,
            gradient_quad_pipeline,
        })
    }
}

impl DirectComposition {
    pub fn new(dxgi_device: &IDXGIDevice, hwnd: HWND) -> Result<Self> {
        let comp_device = get_comp_device(dxgi_device)?;
        let comp_target = unsafe { comp_device.CreateTargetForHwnd(hwnd, true) }?;
        let comp_visual = unsafe { comp_device.CreateVisual() }?;

        Ok(Self {
            comp_device,
            comp_target,
            comp_visual,
        })
    }

    pub fn set_swap_chain(&self, swap_chain: &IDXGISwapChain1) -> Result<()> {
        unsafe {
            self.comp_visual.SetContent(swap_chain)?;
            self.comp_target.SetRoot(&self.comp_visual)?;
            self.comp_device.Commit()?;
        }
        Ok(())
    }
}

impl DirectXGlobalElements {
    pub fn new(device: &ID3D11Device) -> Result<Self> {
        let global_params_buffer = unsafe {
            let desc = D3D11_BUFFER_DESC {
                ByteWidth: std::mem::size_of::<GlobalParams>() as u32,
                Usage: D3D11_USAGE_DYNAMIC,
                BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
                CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
                ..Default::default()
            };
            let mut buffer = None;
            device.CreateBuffer(&desc, None, Some(&mut buffer))?;
            [buffer]
        };

        let sampler = unsafe {
            let desc = D3D11_SAMPLER_DESC {
                Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                AddressU: D3D11_TEXTURE_ADDRESS_WRAP,
                AddressV: D3D11_TEXTURE_ADDRESS_WRAP,
                AddressW: D3D11_TEXTURE_ADDRESS_WRAP,
                MipLODBias: 0.0,
                MaxAnisotropy: 1,
                ComparisonFunc: D3D11_COMPARISON_ALWAYS,
                BorderColor: [0.0; 4],
                MinLOD: 0.0,
                MaxLOD: D3D11_FLOAT32_MAX,
            };
            let mut output = None;
            device.CreateSamplerState(&desc, Some(&mut output))?;
            [output]
        };

        Ok(Self {
            global_params_buffer,
            sampler,
        })
    }
}

#[derive(Debug, Default)]
#[repr(C)]
struct GlobalParams {
    gamma_ratios: [f32; 4],
    viewport_size: [f32; 2],
    grayscale_enhanced_contrast: f32,
    _pad: u32,
}

struct PipelineState<T> {
    label: &'static str,
    vertex: ID3D11VertexShader,
    fragment: ID3D11PixelShader,
    buffer: ID3D11Buffer,
    buffer_size: usize,
    view: [Option<ID3D11ShaderResourceView>; 1],
    blend_state: ID3D11BlendState,
    _marker: std::marker::PhantomData<T>,
}

impl<T> PipelineState<T> {
    fn new(
        device: &ID3D11Device,
        label: &'static str,
        shader_module: ShaderModule,
        buffer_size: usize,
        blend_state: ID3D11BlendState,
    ) -> Result<Self> {
        let vertex = {
            let raw_shader = RawShaderBytes::new(shader_module, ShaderTarget::Vertex)?;
            create_vertex_shader(device, raw_shader.as_bytes())?
        };
        let fragment = {
            let raw_shader = RawShaderBytes::new(shader_module, ShaderTarget::Fragment)?;
            create_fragment_shader(device, raw_shader.as_bytes())?
        };
        let buffer = create_buffer(device, std::mem::size_of::<T>(), buffer_size)?;
        let view = create_buffer_view(device, &buffer)?;

        Ok(PipelineState {
            label,
            vertex,
            fragment,
            buffer,
            buffer_size,
            view,
            blend_state,
            _marker: std::marker::PhantomData,
        })
    }

    fn update_buffer(
        &mut self,
        device: &ID3D11Device,
        device_context: &ID3D11DeviceContext,
        data: &[T],
    ) -> Result<()> {
        if self.buffer_size < data.len() {
            let new_buffer_size = data.len().next_power_of_two();
            log::info!(
                "Updating {} buffer size from {} to {}",
                self.label,
                self.buffer_size,
                new_buffer_size
            );
            let buffer = create_buffer(device, std::mem::size_of::<T>(), new_buffer_size)?;
            let view = create_buffer_view(device, &buffer)?;
            self.buffer = buffer;
            self.view = view;
            self.buffer_size = new_buffer_size;
        }
        update_buffer(device_context, &self.buffer, data)
    }

    fn draw(
        &self,
        device_context: &ID3D11DeviceContext,
        viewport: &[D3D11_VIEWPORT],
        global_params: &[Option<ID3D11Buffer>],
        topology: D3D_PRIMITIVE_TOPOLOGY,
        vertex_count: u32,
        instance_count: u32,
    ) -> Result<()> {
        set_pipeline_state(
            device_context,
            &self.view,
            topology,
            viewport,
            &self.vertex,
            &self.fragment,
            global_params,
            &self.blend_state,
        );
        unsafe {
            device_context.DrawInstanced(vertex_count, instance_count, 0, 0);
        }
        Ok(())
    }

    fn draw_with_texture(
        &self,
        device_context: &ID3D11DeviceContext,
        texture: &[Option<ID3D11ShaderResourceView>],
        viewport: &[D3D11_VIEWPORT],
        global_params: &[Option<ID3D11Buffer>],
        sampler: &[Option<ID3D11SamplerState>],
        instance_count: u32,
    ) -> Result<()> {
        set_pipeline_state(
            device_context,
            &self.view,
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            viewport,
            &self.vertex,
            &self.fragment,
            global_params,
            &self.blend_state,
        );
        unsafe {
            device_context.PSSetSamplers(0, Some(sampler));
            device_context.VSSetShaderResources(0, Some(texture));
            device_context.PSSetShaderResources(0, Some(texture));

            device_context.DrawInstanced(4, instance_count, 0, 0);
        }
        Ok(())
    }
}

#[derive(Clone, Copy)]
#[repr(C)]
struct PathRasterizationSprite {
    xy_position: Point<ScaledPixels>,
    st_position: Point<f32>,
    color: Background,
    bounds: Bounds<ScaledPixels>,
}

#[derive(Clone, Copy)]
#[repr(C)]
struct PathSprite {
    bounds: Bounds<ScaledPixels>,
}

impl Drop for DirectXRenderer {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        report_live_objects(&self.devices.device).ok();
        unsafe {
            ManuallyDrop::drop(&mut self.devices);
            ManuallyDrop::drop(&mut self.resources);
        }
    }
}

impl Drop for DirectXResources {
    fn drop(&mut self) {
        unsafe {
            ManuallyDrop::drop(&mut self.render_target);
        }
    }
}

#[inline]
fn get_comp_device(dxgi_device: &IDXGIDevice) -> Result<IDCompositionDevice> {
    Ok(unsafe { DCompositionCreateDevice(dxgi_device)? })
}

fn create_swap_chain_for_composition(
    dxgi_factory: &IDXGIFactory6,
    device: &ID3D11Device,
    width: u32,
    height: u32,
) -> Result<IDXGISwapChain1> {
    let desc = DXGI_SWAP_CHAIN_DESC1 {
        Width: width,
        Height: height,
        Format: RENDER_TARGET_FORMAT,
        Stereo: false.into(),
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: BUFFER_COUNT as u32,
        // Composition SwapChains only support the DXGI_SCALING_STRETCH Scaling.
        Scaling: DXGI_SCALING_STRETCH,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
        AlphaMode: DXGI_ALPHA_MODE_PREMULTIPLIED,
        Flags: 0,
    };
    Ok(unsafe { dxgi_factory.CreateSwapChainForComposition(device, &desc, None)? })
}

fn create_swap_chain(
    dxgi_factory: &IDXGIFactory6,
    device: &ID3D11Device,
    hwnd: HWND,
    width: u32,
    height: u32,
) -> Result<IDXGISwapChain1> {
    use windows::Win32::Graphics::Dxgi::DXGI_MWA_NO_ALT_ENTER;

    let desc = DXGI_SWAP_CHAIN_DESC1 {
        Width: width,
        Height: height,
        Format: RENDER_TARGET_FORMAT,
        Stereo: false.into(),
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
        BufferCount: BUFFER_COUNT as u32,
        Scaling: DXGI_SCALING_NONE,
        SwapEffect: DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
        AlphaMode: DXGI_ALPHA_MODE_IGNORE,
        Flags: 0,
    };
    let swap_chain =
        unsafe { dxgi_factory.CreateSwapChainForHwnd(device, hwnd, &desc, None, None) }?;
    unsafe { dxgi_factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER) }?;
    Ok(swap_chain)
}

#[inline]
fn create_resources(
    devices: &DirectXRendererDevices,
    swap_chain: &IDXGISwapChain1,
    width: u32,
    height: u32,
) -> Result<(
    ManuallyDrop<ID3D11Texture2D>,
    [Option<ID3D11RenderTargetView>; 1],
    ID3D11Texture2D,
    [Option<ID3D11ShaderResourceView>; 1],
    ID3D11Texture2D,
    [Option<ID3D11RenderTargetView>; 1],
    ID3D11Texture2D,
    [Option<ID3D11ShaderResourceView>; 1],
    [Option<ID3D11RenderTargetView>; 1],
    ID3D11Texture2D,
    [Option<ID3D11ShaderResourceView>; 1],
    [Option<ID3D11RenderTargetView>; 1],
    [D3D11_VIEWPORT; 1],
    // PlainUI patch: nesting level 1 capture/blur pairs.
    ID3D11Texture2D,
    [Option<ID3D11ShaderResourceView>; 1],
    [Option<ID3D11RenderTargetView>; 1],
    ID3D11Texture2D,
    [Option<ID3D11ShaderResourceView>; 1],
    [Option<ID3D11RenderTargetView>; 1],
)> {
    let (render_target, render_target_view) =
        create_render_target_and_its_view(swap_chain, &devices.device)?;
    let (path_intermediate_texture, path_intermediate_srv) =
        create_path_intermediate_texture(&devices.device, width, height)?;
    let (path_intermediate_msaa_texture, path_intermediate_msaa_view) =
        create_path_intermediate_msaa_texture_and_view(&devices.device, width, height)?;
    // PlainUI patch: fx capture texture (window-sized RT + SRV).
    let (fx_capture_texture, fx_capture_srv, fx_capture_view) =
        create_fx_capture_texture(&devices.device, width, height)?;
    let (fx_blur_texture, fx_blur_srv, fx_blur_view) =
        create_fx_capture_texture(&devices.device, width, height)?;
    // PlainUI patch: nesting level 1 pairs (inner captures).
    let (fx_capture_texture_1, fx_capture_srv_1, fx_capture_view_1) =
        create_fx_capture_texture(&devices.device, width, height)?;
    let (fx_blur_texture_1, fx_blur_srv_1, fx_blur_view_1) =
        create_fx_capture_texture(&devices.device, width, height)?;
    let viewport = set_viewport(&devices.device_context, width as f32, height as f32);
    Ok((
        render_target,
        render_target_view,
        path_intermediate_texture,
        path_intermediate_srv,
        path_intermediate_msaa_texture,
        path_intermediate_msaa_view,
        fx_capture_texture,
        fx_capture_srv,
        fx_capture_view,
        fx_blur_texture,
        fx_blur_srv,
        fx_blur_view,
        viewport,
        fx_capture_texture_1,
        fx_capture_srv_1,
        fx_capture_view_1,
        fx_blur_texture_1,
        fx_blur_srv_1,
        fx_blur_view_1,
    ))
}

#[inline]
fn create_render_target_and_its_view(
    swap_chain: &IDXGISwapChain1,
    device: &ID3D11Device,
) -> Result<(
    ManuallyDrop<ID3D11Texture2D>,
    [Option<ID3D11RenderTargetView>; 1],
)> {
    let render_target: ID3D11Texture2D = unsafe { swap_chain.GetBuffer(0) }?;
    let mut render_target_view = None;
    unsafe { device.CreateRenderTargetView(&render_target, None, Some(&mut render_target_view))? };
    Ok((
        ManuallyDrop::new(render_target),
        [Some(render_target_view.unwrap())],
    ))
}

#[inline]
fn create_path_intermediate_texture(
    device: &ID3D11Device,
    width: u32,
    height: u32,
) -> Result<(ID3D11Texture2D, [Option<ID3D11ShaderResourceView>; 1])> {
    let texture = unsafe {
        let mut output = None;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: RENDER_TARGET_FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        device.CreateTexture2D(&desc, None, Some(&mut output))?;
        output.unwrap()
    };

    let mut shader_resource_view = None;
    unsafe { device.CreateShaderResourceView(&texture, None, Some(&mut shader_resource_view))? };

    Ok((texture, [Some(shader_resource_view.unwrap())]))
}

#[inline]
fn create_fx_capture_texture(
    device: &ID3D11Device,
    width: u32,
    height: u32,
) -> Result<(
    ID3D11Texture2D,
    [Option<ID3D11ShaderResourceView>; 1],
    [Option<ID3D11RenderTargetView>; 1],
)> {
    let texture = unsafe {
        let mut output = None;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: RENDER_TARGET_FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: (D3D11_BIND_RENDER_TARGET.0 | D3D11_BIND_SHADER_RESOURCE.0) as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        device.CreateTexture2D(&desc, None, Some(&mut output))?;
        output.unwrap()
    };
    let mut srv = None;
    unsafe { device.CreateShaderResourceView(&texture, None, Some(&mut srv))? };
    let mut rtv = None;
    unsafe { device.CreateRenderTargetView(&texture, None, Some(&mut rtv))? };
    Ok((texture, [Some(srv.unwrap())], [Some(rtv.unwrap())]))
}

#[inline]
fn create_path_intermediate_msaa_texture_and_view(
    device: &ID3D11Device,
    width: u32,
    height: u32,
) -> Result<(ID3D11Texture2D, [Option<ID3D11RenderTargetView>; 1])> {
    let msaa_texture = unsafe {
        let mut output = None;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: RENDER_TARGET_FORMAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: PATH_MULTISAMPLE_COUNT,
                Quality: D3D11_STANDARD_MULTISAMPLE_PATTERN.0 as u32,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_RENDER_TARGET.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        device.CreateTexture2D(&desc, None, Some(&mut output))?;
        output.unwrap()
    };
    let mut msaa_view = None;
    unsafe { device.CreateRenderTargetView(&msaa_texture, None, Some(&mut msaa_view))? };
    Ok((msaa_texture, [Some(msaa_view.unwrap())]))
}

#[inline]
fn set_viewport(
    device_context: &ID3D11DeviceContext,
    width: f32,
    height: f32,
) -> [D3D11_VIEWPORT; 1] {
    let viewport = [D3D11_VIEWPORT {
        TopLeftX: 0.0,
        TopLeftY: 0.0,
        Width: width,
        Height: height,
        MinDepth: 0.0,
        MaxDepth: 1.0,
    }];
    unsafe { device_context.RSSetViewports(Some(&viewport)) };
    viewport
}

#[inline]
fn set_rasterizer_state(device: &ID3D11Device, device_context: &ID3D11DeviceContext) -> Result<()> {
    let desc = D3D11_RASTERIZER_DESC {
        FillMode: D3D11_FILL_SOLID,
        CullMode: D3D11_CULL_NONE,
        FrontCounterClockwise: false.into(),
        DepthBias: 0,
        DepthBiasClamp: 0.0,
        SlopeScaledDepthBias: 0.0,
        DepthClipEnable: true.into(),
        ScissorEnable: false.into(),
        MultisampleEnable: true.into(),
        AntialiasedLineEnable: false.into(),
    };
    let rasterizer_state = unsafe {
        let mut state = None;
        device.CreateRasterizerState(&desc, Some(&mut state))?;
        state.unwrap()
    };
    unsafe { device_context.RSSetState(&rasterizer_state) };
    Ok(())
}

// https://learn.microsoft.com/en-us/windows/win32/api/d3d11/ns-d3d11-d3d11_blend_desc
#[inline]
fn create_blend_state(device: &ID3D11Device) -> Result<ID3D11BlendState> {
    // If the feature level is set to greater than D3D_FEATURE_LEVEL_9_3, the display
    // device performs the blend in linear space, which is ideal.
    let mut desc = D3D11_BLEND_DESC::default();
    desc.RenderTarget[0].BlendEnable = true.into();
    desc.RenderTarget[0].BlendOp = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].BlendOpAlpha = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].SrcBlend = D3D11_BLEND_SRC_ALPHA;
    desc.RenderTarget[0].SrcBlendAlpha = D3D11_BLEND_ONE;
    desc.RenderTarget[0].DestBlend = D3D11_BLEND_INV_SRC_ALPHA;
    desc.RenderTarget[0].DestBlendAlpha = D3D11_BLEND_ONE;
    desc.RenderTarget[0].RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8;
    unsafe {
        let mut state = None;
        device.CreateBlendState(&desc, Some(&mut state))?;
        Ok(state.unwrap())
    }
}

#[inline]
fn create_blend_state_for_path_rasterization(device: &ID3D11Device) -> Result<ID3D11BlendState> {
    // If the feature level is set to greater than D3D_FEATURE_LEVEL_9_3, the display
    // device performs the blend in linear space, which is ideal.
    let mut desc = D3D11_BLEND_DESC::default();
    desc.RenderTarget[0].BlendEnable = true.into();
    desc.RenderTarget[0].BlendOp = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].BlendOpAlpha = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].SrcBlend = D3D11_BLEND_ONE;
    desc.RenderTarget[0].SrcBlendAlpha = D3D11_BLEND_ONE;
    desc.RenderTarget[0].DestBlend = D3D11_BLEND_INV_SRC_ALPHA;
    desc.RenderTarget[0].DestBlendAlpha = D3D11_BLEND_INV_SRC_ALPHA;
    desc.RenderTarget[0].RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8;
    unsafe {
        let mut state = None;
        device.CreateBlendState(&desc, Some(&mut state))?;
        Ok(state.unwrap())
    }
}

#[inline]
fn create_blend_state_for_path_sprite(device: &ID3D11Device) -> Result<ID3D11BlendState> {
    // If the feature level is set to greater than D3D_FEATURE_LEVEL_9_3, the display
    // device performs the blend in linear space, which is ideal.
    let mut desc = D3D11_BLEND_DESC::default();
    desc.RenderTarget[0].BlendEnable = true.into();
    desc.RenderTarget[0].BlendOp = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].BlendOpAlpha = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].SrcBlend = D3D11_BLEND_ONE;
    desc.RenderTarget[0].SrcBlendAlpha = D3D11_BLEND_ONE;
    desc.RenderTarget[0].DestBlend = D3D11_BLEND_INV_SRC_ALPHA;
    desc.RenderTarget[0].DestBlendAlpha = D3D11_BLEND_ONE;
    desc.RenderTarget[0].RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8;
    unsafe {
        let mut state = None;
        device.CreateBlendState(&desc, Some(&mut state))?;
        Ok(state.unwrap())
    }
}

#[inline]
fn create_vertex_shader(device: &ID3D11Device, bytes: &[u8]) -> Result<ID3D11VertexShader> {
    unsafe {
        let mut shader = None;
        device.CreateVertexShader(bytes, None, Some(&mut shader))?;
        Ok(shader.unwrap())
    }
}

#[inline]
fn create_fragment_shader(device: &ID3D11Device, bytes: &[u8]) -> Result<ID3D11PixelShader> {
    unsafe {
        let mut shader = None;
        device.CreatePixelShader(bytes, None, Some(&mut shader))?;
        Ok(shader.unwrap())
    }
}

#[inline]
fn create_buffer(
    device: &ID3D11Device,
    element_size: usize,
    buffer_size: usize,
) -> Result<ID3D11Buffer> {
    let desc = D3D11_BUFFER_DESC {
        ByteWidth: (element_size * buffer_size) as u32,
        Usage: D3D11_USAGE_DYNAMIC,
        BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
        MiscFlags: D3D11_RESOURCE_MISC_BUFFER_STRUCTURED.0 as u32,
        StructureByteStride: element_size as u32,
    };
    let mut buffer = None;
    unsafe { device.CreateBuffer(&desc, None, Some(&mut buffer)) }?;
    Ok(buffer.unwrap())
}

#[inline]
fn create_buffer_view(
    device: &ID3D11Device,
    buffer: &ID3D11Buffer,
) -> Result<[Option<ID3D11ShaderResourceView>; 1]> {
    let mut view = None;
    unsafe { device.CreateShaderResourceView(buffer, None, Some(&mut view)) }?;
    Ok([view])
}

#[inline]
fn update_buffer<T>(
    device_context: &ID3D11DeviceContext,
    buffer: &ID3D11Buffer,
    data: &[T],
) -> Result<()> {
    unsafe {
        let mut dest = std::mem::zeroed();
        device_context.Map(buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, Some(&mut dest))?;
        std::ptr::copy_nonoverlapping(data.as_ptr(), dest.pData as _, data.len());
        device_context.Unmap(buffer, 0);
    }
    Ok(())
}

#[inline]

/// PlainUI patch: compile HLSL source in-memory via D3DCompile
/// (d3dcompiler.dll, linked through the Fxc windows feature).
pub(crate) fn compile_hlsl(
    source: &str,
    entry: &str,
    target: &str,
) -> Result<windows::Win32::Graphics::Direct3D::ID3DBlob> {
    use windows::Win32::Graphics::Direct3D::Fxc::D3DCompile;
    use windows::core::PCSTR;
    let entry_c = std::ffi::CString::new(entry)?;
    let target_c = std::ffi::CString::new(target)?;
    let name_c = std::ffi::CString::new("plainui-custom-shader")?;
    let mut blob: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
    let mut errors: Option<windows::Win32::Graphics::Direct3D::ID3DBlob> = None;
    let result = unsafe {
        D3DCompile(
            source.as_ptr() as *const std::ffi::c_void,
            source.len(),
            PCSTR::from_raw(name_c.as_ptr() as *const u8),
            None,
            None,
            PCSTR::from_raw(entry_c.as_ptr() as *const u8),
            PCSTR::from_raw(target_c.as_ptr() as *const u8),
            0,
            0,
            &mut blob,
            Some(&mut errors),
        )
    };
    if let Err(error) = result {
        let message = match &errors {
            Some(blob) => unsafe {
                std::ffi::CStr::from_ptr(blob.GetBufferPointer() as *const i8)
                    .to_string_lossy()
                    .into_owned()
            },
            None => format!("{error}"),
        };
        anyhow::bail!("HLSL compile failed ({entry}): {message}");
    }
    blob.ok_or_else(|| anyhow::anyhow!("HLSL compile produced no blob"))
}

/// PlainUI patch: fixed vertex shader for custom quads. Mirrors
/// the fx vertex transform math; user fragment shaders declare
/// the matching `CustomQuad` struct (see `plainui::shaders`).
const CUSTOM_VERTEX_SOURCE: &str = r#"
cbuffer GlobalParams : register(b0) {
    float4 gamma_ratios;
    float2 global_viewport_size;
    float grayscale_enhanced_contrast;
    uint _pad;
};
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
struct CustomVertexOutput {
    float4 position : SV_Position;
    float4 clip_distance : SV_ClipDistance;
    float2 src : TEXCOORD0;
    uint quad_id : TEXCOORD1;
};
float2 custom_apply(float2 p, TransformationMatrix m) {
    return float2(
        m.rotation_scale[0][0] * p.x + m.rotation_scale[0][1] * p.y,
        m.rotation_scale[1][0] * p.x + m.rotation_scale[1][1] * p.y
    ) + m.translation;
}
CustomVertexOutput custom_vertex(uint vertex_id : SV_VertexID, uint quad_id : SV_InstanceID) {
    float2 unit_vertex = float2(float(vertex_id & 1u), 0.5 * float(vertex_id & 2u));
    CustomQuad q = custom_quads[quad_id];
    float2 p = unit_vertex * q.bounds.size + q.bounds.origin;
    float2 transformed = custom_apply(p, q.transform);
    float2 screen = custom_apply(transformed, q.transform_inv);
    CustomVertexOutput output;
    output.position = float4(transformed / global_viewport_size * float2(2.0, -2.0) + float2(-1.0, 1.0), 0.0, 1.0);
    float2 tl = transformed - q.content_mask.origin;
    float2 br = q.content_mask.origin + q.content_mask.size - transformed;
    output.clip_distance = float4(tl.x, br.x, tl.y, br.y);
    output.src = screen;
    output.quad_id = quad_id;
    return output;
}
"#;

fn set_pipeline_state(
    device_context: &ID3D11DeviceContext,
    buffer_view: &[Option<ID3D11ShaderResourceView>],
    topology: D3D_PRIMITIVE_TOPOLOGY,
    viewport: &[D3D11_VIEWPORT],
    vertex_shader: &ID3D11VertexShader,
    fragment_shader: &ID3D11PixelShader,
    global_params: &[Option<ID3D11Buffer>],
    blend_state: &ID3D11BlendState,
) {
    unsafe {
        device_context.VSSetShaderResources(1, Some(buffer_view));
        device_context.PSSetShaderResources(1, Some(buffer_view));
        device_context.IASetPrimitiveTopology(topology);
        device_context.RSSetViewports(Some(viewport));
        device_context.VSSetShader(vertex_shader, None);
        device_context.PSSetShader(fragment_shader, None);
        device_context.VSSetConstantBuffers(0, Some(global_params));
        device_context.PSSetConstantBuffers(0, Some(global_params));
        device_context.OMSetBlendState(blend_state, None, 0xFFFFFFFF);
    }
}

#[cfg(debug_assertions)]
fn report_live_objects(device: &ID3D11Device) -> Result<()> {
    let debug_device: ID3D11Debug = device.cast()?;
    unsafe {
        debug_device.ReportLiveDeviceObjects(D3D11_RLDO_DETAIL)?;
    }
    Ok(())
}

const BUFFER_COUNT: usize = 3;

pub(crate) mod shader_resources {
    use anyhow::Result;

    #[cfg(debug_assertions)]
    use windows::{
        Win32::Graphics::Direct3D::{
            Fxc::{D3DCOMPILE_DEBUG, D3DCOMPILE_SKIP_OPTIMIZATION, D3DCompileFromFile},
            ID3DBlob,
        },
        core::{HSTRING, PCSTR},
    };

    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    pub(crate) enum ShaderModule {
        Quad,
        Shadow,
        Underline,
        PathRasterization,
        PathSprite,
        MonochromeSprite,
        PolychromeSprite,
        EmojiRasterization,
        FxQuad,
        GradientQuad,
    }

    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    pub(crate) enum ShaderTarget {
        Vertex,
        Fragment,
    }

    pub(crate) struct RawShaderBytes<'t> {
        inner: &'t [u8],

        #[cfg(debug_assertions)]
        _blob: ID3DBlob,
    }

    impl<'t> RawShaderBytes<'t> {
        pub(crate) fn new(module: ShaderModule, target: ShaderTarget) -> Result<Self> {
            #[cfg(not(debug_assertions))]
            {
                Ok(Self::from_bytes(module, target))
            }
            #[cfg(debug_assertions)]
            {
                let blob = build_shader_blob(module, target)?;
                let inner = unsafe {
                    std::slice::from_raw_parts(
                        blob.GetBufferPointer() as *const u8,
                        blob.GetBufferSize(),
                    )
                };
                Ok(Self { inner, _blob: blob })
            }
        }

        pub(crate) fn as_bytes(&'t self) -> &'t [u8] {
            self.inner
        }

        #[cfg(not(debug_assertions))]
        fn from_bytes(module: ShaderModule, target: ShaderTarget) -> Self {
            let bytes = match module {
                ShaderModule::Quad => match target {
                    ShaderTarget::Vertex => QUAD_VERTEX_BYTES,
                    ShaderTarget::Fragment => QUAD_FRAGMENT_BYTES,
                },
                ShaderModule::Shadow => match target {
                    ShaderTarget::Vertex => SHADOW_VERTEX_BYTES,
                    ShaderTarget::Fragment => SHADOW_FRAGMENT_BYTES,
                },
                ShaderModule::Underline => match target {
                    ShaderTarget::Vertex => UNDERLINE_VERTEX_BYTES,
                    ShaderTarget::Fragment => UNDERLINE_FRAGMENT_BYTES,
                },
                ShaderModule::PathRasterization => match target {
                    ShaderTarget::Vertex => PATH_RASTERIZATION_VERTEX_BYTES,
                    ShaderTarget::Fragment => PATH_RASTERIZATION_FRAGMENT_BYTES,
                },
                ShaderModule::PathSprite => match target {
                    ShaderTarget::Vertex => PATH_SPRITE_VERTEX_BYTES,
                    ShaderTarget::Fragment => PATH_SPRITE_FRAGMENT_BYTES,
                },
                ShaderModule::MonochromeSprite => match target {
                    ShaderTarget::Vertex => MONOCHROME_SPRITE_VERTEX_BYTES,
                    ShaderTarget::Fragment => MONOCHROME_SPRITE_FRAGMENT_BYTES,
                },
                ShaderModule::PolychromeSprite => match target {
                    ShaderTarget::Vertex => POLYCHROME_SPRITE_VERTEX_BYTES,
                    ShaderTarget::Fragment => POLYCHROME_SPRITE_FRAGMENT_BYTES,
                },
                ShaderModule::EmojiRasterization => match target {
                    ShaderTarget::Vertex => EMOJI_RASTERIZATION_VERTEX_BYTES,
                    ShaderTarget::Fragment => EMOJI_RASTERIZATION_FRAGMENT_BYTES,
                },
                ShaderModule::FxQuad => match target {
                    ShaderTarget::Vertex => FX_QUAD_VERTEX_BYTES,
                    ShaderTarget::Fragment => FX_QUAD_FRAGMENT_BYTES,
                },
                ShaderModule::GradientQuad => match target {
                    ShaderTarget::Vertex => GRADIENT_QUAD_VERTEX_BYTES,
                    ShaderTarget::Fragment => GRADIENT_QUAD_FRAGMENT_BYTES,
                },
            };
            Self { inner: bytes }
        }
    }

    #[cfg(debug_assertions)]
    pub(super) fn build_shader_blob(entry: ShaderModule, target: ShaderTarget) -> Result<ID3DBlob> {
        unsafe {
            use windows::Win32::Graphics::{
                Direct3D::ID3DInclude, Hlsl::D3D_COMPILE_STANDARD_FILE_INCLUDE,
            };

            let shader_name = if matches!(entry, ShaderModule::EmojiRasterization) {
                "color_text_raster.hlsl"
            } else {
                "shaders.hlsl"
            };

            let entry = format!(
                "{}_{}\0",
                entry.as_str(),
                match target {
                    ShaderTarget::Vertex => "vertex",
                    ShaderTarget::Fragment => "fragment",
                }
            );
            let target = match target {
                ShaderTarget::Vertex => "vs_4_1\0",
                ShaderTarget::Fragment => "ps_4_1\0",
            };

            let mut compile_blob = None;
            let mut error_blob = None;
            let shader_path = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join(&format!("src/platform/windows/{}", shader_name))
                .canonicalize()?;

            let entry_point = PCSTR::from_raw(entry.as_ptr());
            let target_cstr = PCSTR::from_raw(target.as_ptr());

            // really dirty trick because winapi bindings are unhappy otherwise
            let include_handler = &std::mem::transmute::<usize, ID3DInclude>(
                D3D_COMPILE_STANDARD_FILE_INCLUDE as usize,
            );

            let ret = D3DCompileFromFile(
                &HSTRING::from(shader_path.to_str().unwrap()),
                None,
                include_handler,
                entry_point,
                target_cstr,
                D3DCOMPILE_DEBUG | D3DCOMPILE_SKIP_OPTIMIZATION,
                0,
                &mut compile_blob,
                Some(&mut error_blob),
            );
            if ret.is_err() {
                let Some(error_blob) = error_blob else {
                    return Err(anyhow::anyhow!("{ret:?}"));
                };

                let error_string =
                    std::ffi::CStr::from_ptr(error_blob.GetBufferPointer() as *const i8)
                        .to_string_lossy();
                log::error!("Shader compile error: {}", error_string);
                return Err(anyhow::anyhow!("Compile error: {}", error_string));
            }
            Ok(compile_blob.unwrap())
        }
    }

    #[cfg(not(debug_assertions))]
    include!(concat!(env!("OUT_DIR"), "/shaders_bytes.rs"));

    #[cfg(debug_assertions)]
    impl ShaderModule {
        pub fn as_str(&self) -> &str {
            match self {
                ShaderModule::Quad => "quad",
                ShaderModule::Shadow => "shadow",
                ShaderModule::Underline => "underline",
                ShaderModule::PathRasterization => "path_rasterization",
                ShaderModule::PathSprite => "path_sprite",
                ShaderModule::MonochromeSprite => "monochrome_sprite",
                ShaderModule::PolychromeSprite => "polychrome_sprite",
                ShaderModule::EmojiRasterization => "emoji_rasterization",
                ShaderModule::FxQuad => "fx_quad",
                ShaderModule::GradientQuad => "gradient_quad",
            }
        }
    }
}

mod nvidia {
    use std::{
        ffi::CStr,
        os::raw::{c_char, c_int, c_uint},
    };

    use anyhow::Result;
    use windows::{Win32::System::LibraryLoader::GetProcAddress, core::s};

    use crate::with_dll_library;

    // https://github.com/NVIDIA/nvapi/blob/7cb76fce2f52de818b3da497af646af1ec16ce27/nvapi_lite_common.h#L180
    const NVAPI_SHORT_STRING_MAX: usize = 64;

    // https://github.com/NVIDIA/nvapi/blob/7cb76fce2f52de818b3da497af646af1ec16ce27/nvapi_lite_common.h#L235
    #[allow(non_camel_case_types)]
    type NvAPI_ShortString = [c_char; NVAPI_SHORT_STRING_MAX];

    // https://github.com/NVIDIA/nvapi/blob/7cb76fce2f52de818b3da497af646af1ec16ce27/nvapi_lite_common.h#L447
    #[allow(non_camel_case_types)]
    type NvAPI_SYS_GetDriverAndBranchVersion_t = unsafe extern "C" fn(
        driver_version: *mut c_uint,
        build_branch_string: *mut NvAPI_ShortString,
    ) -> c_int;

    pub(super) fn get_driver_version() -> Result<String> {
        #[cfg(target_pointer_width = "64")]
        let nvidia_dll_name = s!("nvapi64.dll");
        #[cfg(target_pointer_width = "32")]
        let nvidia_dll_name = s!("nvapi.dll");

        with_dll_library(nvidia_dll_name, |nvidia_dll| unsafe {
            let nvapi_query_addr = GetProcAddress(nvidia_dll, s!("nvapi_QueryInterface"))
                .ok_or_else(|| anyhow::anyhow!("Failed to get nvapi_QueryInterface address"))?;
            let nvapi_query: extern "C" fn(u32) -> *mut () = std::mem::transmute(nvapi_query_addr);

            // https://github.com/NVIDIA/nvapi/blob/7cb76fce2f52de818b3da497af646af1ec16ce27/nvapi_interface.h#L41
            let nvapi_get_driver_version_ptr = nvapi_query(0x2926aaad);
            if nvapi_get_driver_version_ptr.is_null() {
                anyhow::bail!("Failed to get NVIDIA driver version function pointer");
            }
            let nvapi_get_driver_version: NvAPI_SYS_GetDriverAndBranchVersion_t =
                std::mem::transmute(nvapi_get_driver_version_ptr);

            let mut driver_version: c_uint = 0;
            let mut build_branch_string: NvAPI_ShortString = [0; NVAPI_SHORT_STRING_MAX];
            let result = nvapi_get_driver_version(
                &mut driver_version as *mut c_uint,
                &mut build_branch_string as *mut NvAPI_ShortString,
            );

            if result != 0 {
                anyhow::bail!(
                    "Failed to get NVIDIA driver version, error code: {}",
                    result
                );
            }
            let major = driver_version / 100;
            let minor = driver_version % 100;
            let branch_string = CStr::from_ptr(build_branch_string.as_ptr());
            Ok(format!(
                "{}.{} {}",
                major,
                minor,
                branch_string.to_string_lossy()
            ))
        })
    }
}

mod amd {
    use std::os::raw::{c_char, c_int, c_void};

    use anyhow::Result;
    use windows::{Win32::System::LibraryLoader::GetProcAddress, core::s};

    use crate::with_dll_library;

    // https://github.com/GPUOpen-LibrariesAndSDKs/AGS_SDK/blob/5d8812d703d0335741b6f7ffc37838eeb8b967f7/ags_lib/inc/amd_ags.h#L145
    const AGS_CURRENT_VERSION: i32 = (6 << 22) | (3 << 12);

    // https://github.com/GPUOpen-LibrariesAndSDKs/AGS_SDK/blob/5d8812d703d0335741b6f7ffc37838eeb8b967f7/ags_lib/inc/amd_ags.h#L204
    // This is an opaque type, using struct to represent it properly for FFI
    #[repr(C)]
    struct AGSContext {
        _private: [u8; 0],
    }

    #[repr(C)]
    pub struct AGSGPUInfo {
        pub driver_version: *const c_char,
        pub radeon_software_version: *const c_char,
        pub num_devices: c_int,
        pub devices: *mut c_void,
    }

    // https://github.com/GPUOpen-LibrariesAndSDKs/AGS_SDK/blob/5d8812d703d0335741b6f7ffc37838eeb8b967f7/ags_lib/inc/amd_ags.h#L429
    #[allow(non_camel_case_types)]
    type agsInitialize_t = unsafe extern "C" fn(
        version: c_int,
        config: *const c_void,
        context: *mut *mut AGSContext,
        gpu_info: *mut AGSGPUInfo,
    ) -> c_int;

    // https://github.com/GPUOpen-LibrariesAndSDKs/AGS_SDK/blob/5d8812d703d0335741b6f7ffc37838eeb8b967f7/ags_lib/inc/amd_ags.h#L436
    #[allow(non_camel_case_types)]
    type agsDeInitialize_t = unsafe extern "C" fn(context: *mut AGSContext) -> c_int;

    pub(super) fn get_driver_version() -> Result<String> {
        #[cfg(target_pointer_width = "64")]
        let amd_dll_name = s!("amd_ags_x64.dll");
        #[cfg(target_pointer_width = "32")]
        let amd_dll_name = s!("amd_ags_x86.dll");

        with_dll_library(amd_dll_name, |amd_dll| unsafe {
            let ags_initialize_addr = GetProcAddress(amd_dll, s!("agsInitialize"))
                .ok_or_else(|| anyhow::anyhow!("Failed to get agsInitialize address"))?;
            let ags_deinitialize_addr = GetProcAddress(amd_dll, s!("agsDeInitialize"))
                .ok_or_else(|| anyhow::anyhow!("Failed to get agsDeInitialize address"))?;

            let ags_initialize: agsInitialize_t = std::mem::transmute(ags_initialize_addr);
            let ags_deinitialize: agsDeInitialize_t = std::mem::transmute(ags_deinitialize_addr);

            let mut context: *mut AGSContext = std::ptr::null_mut();
            let mut gpu_info: AGSGPUInfo = AGSGPUInfo {
                driver_version: std::ptr::null(),
                radeon_software_version: std::ptr::null(),
                num_devices: 0,
                devices: std::ptr::null_mut(),
            };

            let result = ags_initialize(
                AGS_CURRENT_VERSION,
                std::ptr::null(),
                &mut context,
                &mut gpu_info,
            );
            if result != 0 {
                anyhow::bail!("Failed to initialize AMD AGS, error code: {}", result);
            }

            // Vulkan actually returns this as the driver version
            let software_version = if !gpu_info.radeon_software_version.is_null() {
                std::ffi::CStr::from_ptr(gpu_info.radeon_software_version)
                    .to_string_lossy()
                    .into_owned()
            } else {
                "Unknown Radeon Software Version".to_string()
            };

            let driver_version = if !gpu_info.driver_version.is_null() {
                std::ffi::CStr::from_ptr(gpu_info.driver_version)
                    .to_string_lossy()
                    .into_owned()
            } else {
                "Unknown Radeon Driver Version".to_string()
            };

            ags_deinitialize(context);
            Ok(format!("{} ({})", software_version, driver_version))
        })
    }
}

mod dxgi {
    use windows::{
        Win32::Graphics::Dxgi::{IDXGIAdapter1, IDXGIDevice},
        core::Interface,
    };

    pub(super) fn get_driver_version(adapter: &IDXGIAdapter1) -> anyhow::Result<String> {
        let number = unsafe { adapter.CheckInterfaceSupport(&IDXGIDevice::IID as _) }?;
        Ok(format!(
            "{}.{}.{}.{}",
            number >> 48,
            (number >> 32) & 0xFFFF,
            (number >> 16) & 0xFFFF,
            number & 0xFFFF
        ))
    }
}
