use std::{
    ops::Range,
    slice,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
};

use anyhow::{Context, Result};
use gpui::{
    AtlasTextureId, Bounds, ContentMask, Corners, CustomCapture, CustomQuad, DevicePixels,
    FxCapture, FxQuad, GpuSpecs, GradientQuad, MonochromeSprite, PaintSurface, PaintedPath,
    PathCurve, PathPaint, PathTile, PlatformAtlas, Point, PolychromeSprite, PrimitiveBatch, Quad,
    RenderImage, ScaledPixels, Scene, Shadow, Size, SubpixelSprite, TransformationMatrix,
    Underline, WindowBackgroundAppearance, quad_depth, quad_depth_scale,
};
use gpui_util::ResultExt;
#[cfg(feature = "test-support")]
use windows::Win32::Graphics::Direct3D11::{
    D3D11_CPU_ACCESS_READ, D3D11_MAP_READ, D3D11_MAPPED_SUBRESOURCE, D3D11_USAGE_STAGING,
};
#[cfg(debug_assertions)]
use windows::Win32::Graphics::Direct3D11::{D3D11_RLDO_DETAIL, ID3D11Debug};
use windows::{
    Win32::{
        Foundation::HWND,
        Graphics::{
            // PlainUI patch: D3D11_SRV_DIMENSION_TEXTURE2D lives in the
            // Direct3D module (not Direct3D11) in windows 0.62.
            Direct3D::{
                D3D_PRIMITIVE_TOPOLOGY, D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
                D3D11_SRV_DIMENSION_TEXTURE2D,
            },
            Direct3D11::{
                D3D11_BIND_CONSTANT_BUFFER,
                D3D11_BIND_DEPTH_STENCIL,
                // PlainUI patch: fx capture textures bind as RT + SRV;
                // custom sampler/texture caches need the point/mirror
                // filter and wrap/mirror address modes.
                D3D11_BIND_RENDER_TARGET,
                D3D11_BIND_SHADER_RESOURCE,
                D3D11_BLEND_DESC,
                D3D11_BLEND_INV_SRC_ALPHA,
                D3D11_BLEND_INV_SRC1_COLOR,
                D3D11_BLEND_ONE,
                D3D11_BLEND_OP_ADD,
                D3D11_BLEND_SRC_ALPHA,
                D3D11_BLEND_SRC1_COLOR,
                D3D11_BLEND_ZERO,
                D3D11_BOX,
                D3D11_BUFFER_DESC,
                D3D11_CLEAR_DEPTH,
                D3D11_COLOR_WRITE_ENABLE_ALL,
                D3D11_COLOR_WRITE_ENABLE_ALPHA,
                D3D11_COMPARISON_ALWAYS,
                D3D11_COMPARISON_GREATER,
                D3D11_COMPARISON_NEVER,
                D3D11_CPU_ACCESS_WRITE,
                D3D11_CULL_NONE,
                D3D11_DEFAULT_STENCIL_READ_MASK,
                D3D11_DEFAULT_STENCIL_WRITE_MASK,
                D3D11_DEPTH_STENCIL_DESC,
                D3D11_DEPTH_STENCILOP_DESC,
                D3D11_DEPTH_WRITE_MASK,
                D3D11_DEPTH_WRITE_MASK_ALL,
                D3D11_DEPTH_WRITE_MASK_ZERO,
                D3D11_FILL_SOLID,
                D3D11_FILTER_MIN_MAG_LINEAR_MIP_POINT,
                D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                D3D11_FILTER_MIN_MAG_MIP_POINT,
                D3D11_FILTER_MIN_MAG_POINT_MIP_LINEAR,
                D3D11_FLOAT32_MAX,
                D3D11_MAP_WRITE_DISCARD,
                D3D11_RASTERIZER_DESC,
                D3D11_RESOURCE_MISC_BUFFER_STRUCTURED,
                D3D11_SAMPLER_DESC,
                D3D11_SHADER_RESOURCE_VIEW_DESC,
                D3D11_SHADER_RESOURCE_VIEW_DESC_0,
                D3D11_STENCIL_OP_KEEP,
                D3D11_SUBRESOURCE_DATA,
                D3D11_TEX2D_SRV,
                D3D11_TEXTURE_ADDRESS_CLAMP,
                D3D11_TEXTURE_ADDRESS_MIRROR,
                D3D11_TEXTURE_ADDRESS_WRAP,
                D3D11_TEXTURE2D_DESC,
                D3D11_USAGE_DEFAULT,
                D3D11_USAGE_DYNAMIC,
                D3D11_VIEWPORT,
                ID3D11BlendState,
                ID3D11Buffer,
                ID3D11DepthStencilState,
                ID3D11DepthStencilView,
                ID3D11Device,
                ID3D11DeviceContext,
                ID3D11DeviceContext1,
                ID3D11PixelShader,
                ID3D11RenderTargetView,
                ID3D11SamplerState,
                ID3D11ShaderResourceView,
                ID3D11Texture2D,
                ID3D11VertexShader,
                ID3DUserDefinedAnnotation,
            },
            DirectComposition::{
                DCompositionCreateDevice, IDCompositionDevice, IDCompositionTarget,
                IDCompositionVisual,
            },
            Dxgi::{
                Common::{
                    DXGI_ALPHA_MODE_IGNORE, DXGI_ALPHA_MODE_PREMULTIPLIED, DXGI_FORMAT,
                    DXGI_FORMAT_B8G8R8A8_UNORM, DXGI_FORMAT_D32_FLOAT, DXGI_SAMPLE_DESC,
                },
                DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_PRESENT, DXGI_SCALING_NONE, DXGI_SCALING_STRETCH,
                DXGI_SWAP_CHAIN_DESC1, DXGI_SWAP_CHAIN_FLAG, DXGI_SWAP_EFFECT_FLIP_SEQUENTIAL,
                DXGI_USAGE_RENDER_TARGET_OUTPUT, IDXGIAdapter1, IDXGIDevice, IDXGIFactory6,
                IDXGISwapChain1,
            },
        },
    },
    core::{HSTRING, Interface},
};

use crate::FontRenderingParams;
use crate::directx_atlas::DirectXAtlas;
use crate::directx_devices::{DirectXDevices, try_to_recover_from_device_lost};
use crate::directx_renderer::shader_resources::{ShaderModule, ShaderStage, shader_bytes};

const RENDER_TARGET_FORMAT: DXGI_FORMAT = DXGI_FORMAT_B8G8R8A8_UNORM;
const MAX_INSTANCE_BUFFER_SIZE: usize = 256 * 1024 * 1024;

/// PlainUI patch: fx capture/blur target nesting levels. Level 0
/// serves top-level captures; level 1 serves captures nested
/// inside a captured subtree (an outer capture keeps rendering
/// into level 0 while the inner one uses level 1, then composites
/// into it). Deeper nesting aliases level 1 (documented limit).
const FX_TARGET_LEVELS: usize = 2;

/// Renders GPUI scenes into a window using Direct3D 11.
pub struct D3D11Renderer {
    hwnd: HWND,
    atlas: Arc<DirectXAtlas>,
    devices: Option<DirectXRendererDevices>,
    resources: Option<DirectXResources>,
    globals: DirectXGlobalElements,
    pipelines: DirectXRenderPipelines,
    direct_composition: Option<DirectComposition>,
    font_rendering_params: FontRenderingParams,
    invalidate_devices: Arc<AtomicBool>,

    width: u32,
    height: u32,

    /// Whether we want to skip drwaing due to device lost events.
    ///
    /// In that case we want to discard the first frame that we draw as we got reset in the middle of a frame
    /// meaning we lost all the allocated gpu textures and scene resources.
    skip_draws: bool,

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
    // PlainUI patch: the viewport depth range currently in effect,
    // so the separable-blur passes can save/restore it around their
    // region-clamped viewports (0.3.0 depth mechanism).
    current_depth_range: (f32, f32),
}

/// Direct3D objects
#[derive(Clone)]
pub(crate) struct DirectXRendererDevices {
    pub(crate) adapter: IDXGIAdapter1,
    pub(crate) dxgi_factory: IDXGIFactory6,
    pub(crate) device: ID3D11Device,
    pub(crate) device_context: ID3D11DeviceContext,
    device_context1: Option<ID3D11DeviceContext1>,
    dxgi_device: Option<IDXGIDevice>,
    annotation: Option<ID3DUserDefinedAnnotation>,
    // PlainUI patch: capability facts copied from DirectXDevices.
    pub(crate) feature_level: u32,
    pub(crate) adapter_description: String,
}

struct DirectXResources {
    // Direct3D rendering objects
    swap_chain: IDXGISwapChain1,
    render_target: Option<ID3D11Texture2D>,
    render_target_view: Option<ID3D11RenderTargetView>,
    depth_stencil_texture: ID3D11Texture2D,
    depth_stencil_view: Option<ID3D11DepthStencilView>,

    // PlainUI patch: fx capture textures (window-sized RT + SRV),
    // one pair per nesting level in `FX_TARGET_LEVELS`.
    fx_capture_texture: [ID3D11Texture2D; FX_TARGET_LEVELS],
    fx_capture_srv: [Option<ID3D11ShaderResourceView>; FX_TARGET_LEVELS],
    fx_capture_view: [Option<ID3D11RenderTargetView>; FX_TARGET_LEVELS],
    // PlainUI patch: fx blur ping-pong textures (separable
    // high-quality blur), one per nesting level.
    fx_blur_texture: [ID3D11Texture2D; FX_TARGET_LEVELS],
    fx_blur_srv: [Option<ID3D11ShaderResourceView>; FX_TARGET_LEVELS],
    fx_blur_view: [Option<ID3D11RenderTargetView>; FX_TARGET_LEVELS],

    // Cached viewport
    viewport: D3D11_VIEWPORT,
}

struct DirectXRenderPipelines {
    shadow_pipeline: PipelineState<Shadow>,
    quad_pipeline: PipelineState<Quad>,
    opaque_quad_pipeline: OpaqueQuadPipeline,
    path_tile_pipeline: PipelineState<PathTile>,
    path_curves: StructuredBuffer<PathCurve>,
    path_paints: StructuredBuffer<PathPaint>,
    underline_pipeline: PipelineState<Underline>,
    mono_sprites: PipelineState<MonochromeSprite>,
    subpixel_sprites: PipelineState<SubpixelSprite>,
    poly_sprites: PipelineState<PolychromeSprite>,
    // PlainUI patch.
    fx_quad_pipeline: PipelineState<FxQuad>,
    gradient_quad_pipeline: PipelineState<GradientQuad>,
}

struct DirectXGlobalElements {
    global_params_buffer: Option<ID3D11Buffer>,
    batch_params_buffer: Option<ID3D11Buffer>,
    sampler: Option<ID3D11SamplerState>,
}

struct Annotation<'a>(&'a ID3DUserDefinedAnnotation);

impl<'a> Annotation<'a> {
    fn new(annotation: &'a ID3DUserDefinedAnnotation, label: HSTRING) -> Self {
        unsafe { annotation.BeginEvent(&label) };
        Self(annotation)
    }
}

impl Drop for Annotation<'_> {
    fn drop(&mut self) {
        unsafe { self.0.EndEvent() };
    }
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
    ) -> Result<Self> {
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
        let annotation = device_context.cast().ok();
        let device_context1 = device_context.cast().ok();

        Ok(Self {
            adapter: adapter.clone(),
            dxgi_factory: dxgi_factory.clone(),
            device: device.clone(),
            device_context: device_context.clone(),
            device_context1,
            dxgi_device,
            annotation,
            feature_level: *feature_level,
            adapter_description: adapter_description.clone(),
        })
    }
}

impl D3D11Renderer {
    pub(crate) fn new(
        hwnd: HWND,
        directx_devices: &DirectXDevices,
        disable_direct_composition: bool,
        font_rendering_params: FontRenderingParams,
        invalidate_devices: Arc<AtomicBool>,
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

        Ok(Self {
            hwnd,
            atlas,
            devices: Some(devices),
            resources: Some(resources),
            globals,
            pipelines,
            direct_composition,
            font_rendering_params,
            invalidate_devices,
            width: 1,
            height: 1,
            skip_draws: false,
            // PlainUI patch.
            capture_depth: 0,
            device_generation: 0,
            custom_pipelines: std::collections::HashMap::new(),
            custom_textures: std::collections::HashMap::new(),
            custom_samplers: std::collections::HashMap::new(),
            custom_vertex_shader: None,
            custom_instance_buffer: None,
            custom_instance_view: [None],
            custom_instance_capacity: 0,
            current_depth_range: (0.0, 1.0),
        })
    }

    /// PlainUI patch: current device generation (increments on
    /// every successful device-loss recovery).
    pub fn device_generation(&self) -> u64 {
        self.device_generation
    }

    /// PlainUI patch: raw D3D_FEATURE_LEVEL of the live device.
    pub fn feature_level(&self) -> u32 {
        self.devices
            .as_ref()
            .map(|devices| devices.feature_level)
            .unwrap_or(0)
    }

    /// PlainUI patch: adapter description of the live device.
    pub fn adapter_description(&self) -> &str {
        self.devices
            .as_ref()
            .map(|devices| devices.adapter_description.as_str())
            .unwrap_or("")
    }

    /// PlainUI patch: compile-check a user HLSL fragment shader
    /// (entry `custom_fragment`, `ps_5_0`) without rendering. Used
    /// by `PlatformWindow::validate_custom_shader` so the platform
    /// layer can surface one diagnostic type.
    pub fn validate_custom_shader(&self, source: &str) -> std::result::Result<(), String> {
        compile_hlsl(source, "custom_fragment", "ps_5_0")
            .map(|_| ())
            .map_err(|error| error.to_string())
    }

    /// Returns the atlas used to store sprites for this renderer.
    pub fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        self.atlas.clone()
    }

    fn pre_draw(&self, clear_color: &[f32; 4], depth_scale: f32) -> Result<()> {
        let resources = self.resources.as_ref().expect("resources missing");
        let device_context = &self
            .devices
            .as_ref()
            .expect("devices missing")
            .device_context;
        let FontRenderingParams {
            gamma_ratios,
            grayscale_enhanced_contrast,
            subpixel_enhanced_contrast,
            is_bgr,
        } = self.font_rendering_params;
        update_buffer(
            device_context,
            self.globals.global_params_buffer.as_ref().unwrap(),
            &[GlobalParams {
                gamma_ratios,
                viewport_size: [resources.viewport.Width, resources.viewport.Height],
                grayscale_enhanced_contrast,
                subpixel_enhanced_contrast,
                is_bgr: is_bgr as u32,
                depth_scale,
                _pad: [0; 2],
            }],
        )?;
        unsafe {
            device_context.ClearRenderTargetView(
                resources
                    .render_target_view
                    .as_ref()
                    .context("missing render target view")?,
                clear_color,
            );
            device_context.ClearDepthStencilView(
                resources
                    .depth_stencil_view
                    .as_ref()
                    .context("missing depth stencil view")?,
                D3D11_CLEAR_DEPTH.0,
                0.0,
                0,
            );
            device_context.OMSetRenderTargets(
                Some(slice::from_ref(&resources.render_target_view)),
                resources.depth_stencil_view.as_ref(),
            );
            device_context.RSSetViewports(Some(slice::from_ref(&resources.viewport)));
            device_context
                .VSSetConstantBuffers(0, Some(slice::from_ref(&self.globals.global_params_buffer)));
            device_context
                .VSSetConstantBuffers(1, Some(slice::from_ref(&self.globals.batch_params_buffer)));
            device_context
                .PSSetConstantBuffers(0, Some(slice::from_ref(&self.globals.global_params_buffer)));
        }
        Ok(())
    }

    fn discard_depth_buffer(&self) -> Option<()> {
        let context1 = self.devices.as_ref()?.device_context1.as_ref()?;
        let depth_stencil_view = self.resources.as_ref()?.depth_stencil_view.as_ref()?;
        unsafe { context1.DiscardView(depth_stencil_view) };
        Some(())
    }

    #[inline]
    fn present(&mut self) -> Result<()> {
        let result = unsafe {
            self.resources
                .as_ref()
                .expect("resources missing")
                .swap_chain
                .Present(0, DXGI_PRESENT(0))
        };
        result.ok().context("Presenting swap chain failed")
    }

    pub(crate) fn handle_device_lost(&mut self, directx_devices: &DirectXDevices) -> Result<()> {
        try_to_recover_from_device_lost(|| {
            self.handle_device_lost_impl(directx_devices)
                .context("D3D11Renderer handling device lost")
        })
    }

    fn handle_device_lost_impl(&mut self, directx_devices: &DirectXDevices) -> Result<()> {
        let disable_direct_composition = self.direct_composition.is_none();

        unsafe {
            #[cfg(debug_assertions)]
            if let Some(devices) = &self.devices {
                report_live_objects(&devices.device)
                    .context("Failed to report live objects after device lost")
                    .log_err();
            }

            self.resources.take();
            if let Some(devices) = &self.devices {
                devices.device_context.OMSetRenderTargets(None, None);
                devices.device_context.ClearState();
                devices.device_context.Flush();
                #[cfg(debug_assertions)]
                report_live_objects(&devices.device)
                    .context("Failed to report live objects after device lost")
                    .log_err();
            }

            self.direct_composition.take();
            self.devices.take();
        }

        let devices = DirectXRendererDevices::new(directx_devices, disable_direct_composition)
            .context("Recreating DirectX devices")?;
        let resources = DirectXResources::new(
            &devices,
            self.width,
            self.height,
            self.hwnd,
            disable_direct_composition,
        )
        .context("Creating DirectX resources")?;
        let globals = DirectXGlobalElements::new(&devices.device)
            .context("Creating DirectXGlobalElements")?;
        let pipelines = DirectXRenderPipelines::new(&devices.device)
            .context("Creating DirectXRenderPipelines")?;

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
        self.current_depth_range = (0.0, 1.0);

        unsafe {
            devices.device_context.OMSetRenderTargets(
                Some(slice::from_ref(&resources.render_target_view)),
                resources.depth_stencil_view.as_ref(),
            );
        }
        self.devices = Some(devices);
        self.resources = Some(resources);
        self.globals = globals;
        self.pipelines = pipelines;
        self.direct_composition = direct_composition;
        self.skip_draws = true;
        Ok(())
    }

    /// Renders and presents a scene unless drawing is paused after device recovery.
    pub fn draw(
        &mut self,
        scene: &Scene,
        background_appearance: WindowBackgroundAppearance,
    ) -> Result<()> {
        if self.skip_draws {
            // skip drawing this frame, we just recovered from a device lost event
            // and so likely do not have the textures anymore that are required for drawing
            return Ok(());
        }
        self.render(scene, background_appearance)?;
        self.present()
    }

    /// Clear the render target for `background_appearance` and encode every
    /// primitive batch of `scene` into it, without presenting. Shared by
    /// [`draw`](Self::draw) (which then presents) and
    /// [`render_to_image`](Self::render_to_image) (which reads the target back
    /// instead), so the two cannot drift.
    fn render(
        &mut self,
        scene: &Scene,
        background_appearance: WindowBackgroundAppearance,
    ) -> Result<()> {
        let depth_scale = quad_depth_scale(scene.quads.len());
        self.pre_draw(
            &match background_appearance {
                WindowBackgroundAppearance::Opaque => [1.0f32; 4],
                _ => [0.0f32; 4],
            },
            depth_scale,
        )?;
        self.upload_scene_buffers(scene)?;

        let annotation = self
            .devices
            .as_ref()
            .and_then(|devices| devices.annotation.clone())
            .filter(|annotation| unsafe { annotation.GetStatus().as_bool() });

        if !scene.quads.is_empty() {
            let _annotation = annotation.as_ref().map(|annotation| {
                Annotation::new(
                    annotation,
                    HSTRING::from(format!("opaque quads ({})", scene.quads.len())),
                )
            });
            self.draw_opaque_quads(scene.quads.len())?;
        }

        self.draw_batches(scene, depth_scale, annotation.as_ref())?;
        self.discard_depth_buffer();
        Ok(())
    }

    /// PlainUI patch: the batch loop, extracted so captured
    /// sub-scenes can be drawn into the fx capture target with the
    /// exact same pipeline code as the main frame. Captures flush in
    /// paint order (before the first batch with a strictly greater
    /// order), so effects composite at their true stacking position
    /// instead of all at frame end. Nested captures flush
    /// recursively via draw_fx_capture -> draw_batches.
    ///
    /// 0.3.0 adaptation: every capture flush sets the viewport depth
    /// range to `quad_depth(quad_cursor)` — the same convention the
    /// per-batch depth setup uses for non-quad batches — so fx
    /// composites occlude against the opaque-quad prepass depth
    /// exactly like ordinary primitives (0.2.2 had no depth buffer).
    fn draw_batches(
        &mut self,
        scene: &Scene,
        depth_scale: f32,
        annotation: Option<&ID3DUserDefinedAnnotation>,
    ) -> Result<()> {
        let mut quad_cursor: u32 = 0;
        let mut path_tile_cursor = 0;
        // PlainUI patch: flush captured sub-scenes in paint order
        // (before the first batch with a strictly greater order).
        let mut capture_idx = 0usize;
        let mut custom_capture_idx = 0usize;
        for batch in scene.batches() {
            let _annotation = annotation
                .map(|annotation| Annotation::new(annotation, HSTRING::from(batch.label())));

            let batch_order = fx_batch_min_order(&batch, scene);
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
                            let depth = quad_depth(quad_cursor, depth_scale);
                            self.set_viewport_depth_range(depth, depth)?;
                            self.draw_fx_capture(capture, depth, depth_scale)?;
                        } else {
                            let capture = &scene.custom_captures[custom_capture_idx];
                            custom_capture_idx += 1;
                            let depth = quad_depth(quad_cursor, depth_scale);
                            self.set_viewport_depth_range(depth, depth)?;
                            self.draw_custom_capture(capture, depth, depth_scale)?;
                        }
                    }
                    (Some(fx_order), None) if fx_order < batch_order => {
                        let capture = &scene.fx_captures[capture_idx];
                        capture_idx += 1;
                        let depth = quad_depth(quad_cursor, depth_scale);
                        self.set_viewport_depth_range(depth, depth)?;
                        self.draw_fx_capture(capture, depth, depth_scale)?;
                    }
                    (None, Some(custom_order)) if custom_order < batch_order => {
                        let capture = &scene.custom_captures[custom_capture_idx];
                        custom_capture_idx += 1;
                        let depth = quad_depth(quad_cursor, depth_scale);
                        self.set_viewport_depth_range(depth, depth)?;
                        self.draw_custom_capture(capture, depth, depth_scale)?;
                    }
                    _ => break,
                }
            }

            // Quad shaders assign each quad its own depth.
            // In every other batch type, the depth is fixed to the position of the quad cursor.
            if matches!(&batch, PrimitiveBatch::Quads(_)) {
                self.set_viewport_depth_range(0.0, 1.0)?;
            } else {
                let depth = quad_depth(quad_cursor, depth_scale);
                self.set_viewport_depth_range(depth, depth)?;
            }

            match batch {
                PrimitiveBatch::Shadows(range) => self.draw_shadows(range.start, range.len()),
                PrimitiveBatch::Quads(range) => {
                    quad_cursor += range.len() as u32;
                    self.draw_quads(range.start, range.len())
                }
                PrimitiveBatch::Paths(range) => {
                    let tiles_start = path_tile_cursor;
                    path_tile_cursor += scene.paths[range]
                        .iter()
                        .map(PaintedPath::tile_count)
                        .sum::<usize>();
                    self.draw_paths(tiles_start..path_tile_cursor)
                }
                PrimitiveBatch::Underlines(range) => self.draw_underlines(range.start, range.len()),
                PrimitiveBatch::MonochromeSprites { texture_id, range } => {
                    self.draw_monochrome_sprites(texture_id, range.start, range.len())
                }
                PrimitiveBatch::SubpixelSprites { texture_id, range } => {
                    self.draw_subpixel_sprites(texture_id, range.start, range.len())
                }
                PrimitiveBatch::PolychromeSprites { texture_id, range } => {
                    self.draw_polychrome_sprites(texture_id, range.start, range.len())
                }
                PrimitiveBatch::Surfaces(range) => self.draw_surfaces(&scene.surfaces[range]),
                // Native views are only composited on macOS.
                PrimitiveBatch::NativeViews(_) => Ok(()),
                // PlainUI patch: effect/composite batches.
                PrimitiveBatch::FxQuads(range) => self.draw_fx_quads(&scene.fx_quads[range]),
                PrimitiveBatch::GradientQuads(range) => self.draw_gradient_quads(
                    range.start as u32,
                    range.len() as u32,
                ),
                PrimitiveBatch::CustomQuads(range) => self.draw_custom_quads(
                    &scene.custom_quads[range],
                    &scene.custom_shader_sources,
                    &scene.custom_shader_textures,
                ),
            }
            .with_context(|| {
                format!(
                    "scene too large:\
                    {} paths, {} shadows, {} quads, {} underlines, {} mono, {} subpixel, {} poly, {} surfaces",
                    scene.paths.len(),
                    scene.shadows.len(),
                    scene.quads.len(),
                    scene.underlines.len(),
                    scene.monochrome_sprites.len(),
                    scene.subpixel_sprites.len(),
                    scene.polychrome_sprites.len(),
                    scene.surfaces.len(),
                )
            })?;
        }
        // PlainUI patch: trailing captures (order >= every batch).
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
            let depth = quad_depth(quad_cursor, depth_scale);
            self.set_viewport_depth_range(depth, depth)?;
            match (fx_order, custom_order) {
                (Some(fx_order), Some(custom_order)) if fx_order <= custom_order => {
                    let capture = &scene.fx_captures[capture_idx];
                    capture_idx += 1;
                    self.draw_fx_capture(capture, depth, depth_scale)?;
                }
                (Some(_), None) => {
                    let capture = &scene.fx_captures[capture_idx];
                    capture_idx += 1;
                    self.draw_fx_capture(capture, depth, depth_scale)?;
                }
                _ => {
                    let capture = &scene.custom_captures[custom_capture_idx];
                    custom_capture_idx += 1;
                    self.draw_custom_capture(capture, depth, depth_scale)?;
                }
            }
        }
        Ok(())
    }

    /// PlainUI patch: active render target (main or the capture
    /// level for the current nesting depth).
    fn active_rt_view(&self) -> &[Option<ID3D11RenderTargetView>] {
        let resources = self.resources.as_ref().expect("resources missing");
        if self.capture_depth == 0 {
            slice::from_ref(&resources.render_target_view)
        } else {
            slice::from_ref(&resources.fx_capture_view[self.fx_active_level()])
        }
    }

    /// PlainUI patch: rebind the active render target after a
    /// capture/blur/copy pass. 0.3.0 adaptation: the main target also
    /// rebinds its depth stencil view (capture targets have none), so
    /// the opaque-quad prepass depth survives the capture.
    fn bind_active_targets(&self) {
        let depth_stencil_view = if self.capture_depth == 0 {
            self.resources
                .as_ref()
                .and_then(|resources| resources.depth_stencil_view.as_ref())
        } else {
            None
        };
        unsafe {
            self.devices
                .as_ref()
                .expect("devices missing")
                .device_context
                .OMSetRenderTargets(Some(self.active_rt_view()), depth_stencil_view);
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
                .as_ref()
                .expect("devices missing")
                .device_context
                .PSSetShaderResources(0, Some(&unbound));
            self.devices
                .as_ref()
                .expect("devices missing")
                .device_context
                .VSSetShaderResources(0, Some(&unbound));
        }
    }

    /// PlainUI patch: draw one captured sub-scene into the fx
    /// capture texture, then composite it with its transform /
    /// blur / colour matrix. `composite_depth` is the viewport depth
    /// range the caller (draw_batches) established for this flush.
    fn draw_fx_capture(
        &mut self,
        capture: &FxCapture,
        composite_depth: f32,
        depth_scale: f32,
    ) -> Result<()> {
        // PlainUI patch: render into this depth's capture level so
        // nested captures do not clear the outer capture's target.
        let level = self.fx_level();
        self.unbind_sprite_srv();
        let resources = self.resources.as_ref().context("resources missing")?;
        unsafe {
            self.devices
                .as_ref()
                .context("devices missing")?
                .device_context
                .ClearRenderTargetView(resources.fx_capture_view[level].as_ref(), &[0.0; 4]);
            self.devices
                .as_ref()
                .context("devices missing")?
                .device_context
                .OMSetRenderTargets(
                    Some(slice::from_ref(&resources.fx_capture_view[level])),
                    None,
                );
        }
        self.capture_depth += 1;
        let result = self.draw_batches(&capture.scene, depth_scale, None);
        self.capture_depth = self.capture_depth.saturating_sub(1);
        self.unbind_sprite_srv();
        self.bind_active_targets();
        self.set_viewport_depth_range(composite_depth, composite_depth)?;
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
        let width = self.width as f32;
        let height = self.height as f32;
        let quad = FxQuad {
            order: 0,
            pad: 0,
            blur_radius: capture.blur_radius,
            opacity: capture.opacity,
            blur_quality: capture.blur_quality,
            inner_kind: capture.inner_kind,
            pad2: capture.blend_mode,
            pad3: 0,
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
        let Some(devices) = self.devices.as_ref() else {
            return None;
        };
        let device = &devices.device;
        let compiled = (|| -> Result<ID3D11PixelShader> {
            let source = source.ok_or_else(|| anyhow::anyhow!("custom shader source missing"))?;
            let blob = compile_hlsl(source, "custom_fragment", "ps_5_0")?;
            let bytes = unsafe {
                std::slice::from_raw_parts(
                    blob.GetBufferPointer() as *const u8,
                    blob.GetBufferSize(),
                )
            };
            create_fragment_shader(device, bytes)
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
        let device = &self.devices.as_ref().context("devices missing")?.device;
        let blob = compile_hlsl(CUSTOM_VERTEX_SOURCE, "custom_vertex", "vs_5_0")?;
        let bytes = unsafe {
            std::slice::from_raw_parts(blob.GetBufferPointer() as *const u8, blob.GetBufferSize())
        };
        let shader = create_vertex_shader(device, bytes)?;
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
        textures: &std::collections::HashMap<u64, Arc<RenderImage>>,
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
        image: &RenderImage,
    ) -> Option<ID3D11ShaderResourceView> {
        if let Some(srv) = self.custom_textures.get(&hash) {
            return Some(srv.clone());
        }
        let Some(devices) = self.devices.as_ref() else {
            return None;
        };
        let device = &devices.device;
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
            pSysMem: bytes.as_ptr() as *const std::ffi::c_void,
            SysMemPitch: width * 4,
            SysMemSlicePitch: width * height * 4,
        };
        let mut texture: Option<ID3D11Texture2D> = None;
        let created =
            unsafe { device.CreateTexture2D(&desc, Some(&subresource), Some(&mut texture)) };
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
        let created =
            unsafe { device.CreateShaderResourceView(&texture, Some(&srv_desc), Some(&mut srv)) };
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
        let Some(devices) = self.devices.as_ref() else {
            return None;
        };
        let device = &devices.device;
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
        let created = unsafe { device.CreateSamplerState(&desc, Some(&mut sampler)) };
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
        texture_image: Option<&RenderImage>,
        extras: &[(Option<&RenderImage>, u32, u64); 2],
        level: usize,
    ) -> Result<()> {
        let Some(pixel) = self.custom_pixel_shader(hash, source) else {
            return Ok(());
        };
        let vertex = self.custom_vertex()?;
        if self.custom_instance_capacity < 1 {
            let device = &self.devices.as_ref().context("devices missing")?.device;
            let buffer = create_buffer(device, std::mem::size_of::<CustomQuad>(), 16)?;
            let view = create_buffer_view(device, &buffer)?;
            self.custom_instance_buffer = Some(buffer);
            // PlainUI patch: 0.3.0 `create_buffer_view` returns a bare
            // `Option` (0.2.2 returned the one-element array directly).
            self.custom_instance_view = [view];
            self.custom_instance_capacity = 16;
        }
        // PlainUI patch: resolve all cached GPU resources up front
        // (these take &mut self to mutate the caches), before
        // borrowing device_context for the draw.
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
        let mut extra_srvs: [Option<ID3D11ShaderResourceView>; 2] = [None, None];
        let mut extra_samplers: [Option<ID3D11SamplerState>; 2] = [None, None];
        for (slot, (extra_image, packed, extra_hash)) in extras.iter().enumerate() {
            if *extra_hash != 0 {
                if let Some(image) = extra_image {
                    if let Some(srv) = self.custom_texture_srv(*extra_hash, image) {
                        extra_srvs[slot] = Some(srv.clone());
                        if let Some(sampler) = self.custom_sampler(*packed) {
                            extra_samplers[slot] = Some(sampler);
                        }
                    }
                }
            }
        }

        let buffer = self.custom_instance_buffer.as_ref().unwrap();
        let device_context = &self
            .devices
            .as_ref()
            .context("devices missing")?
            .device_context;
        update_buffer(device_context, buffer, std::slice::from_ref(quad))?;
        let blend = self.pipelines.fx_quad_pipeline.blend_state.clone();
        set_pipeline_state(
            device_context,
            &self.custom_instance_view,
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &vertex,
            &pixel,
            &blend,
            &self.pipelines.fx_quad_pipeline.depth_stencil_state,
        );
        let fx_capture_srv = &self
            .resources
            .as_ref()
            .context("resources missing")?
            .fx_capture_srv[level];
        unsafe {
            device_context.PSSetSamplers(0, Some(slice::from_ref(&self.globals.sampler)));
            device_context.VSSetShaderResources(0, Some(slice::from_ref(fx_capture_srv)));
            device_context.PSSetShaderResources(0, Some(slice::from_ref(fx_capture_srv)));
            // PlainUI patch: user texture binds at PS slot 2
            // (`t_user : register(t2)` in the prelude). Slot 1
            // holds the `custom_quads` structured buffer set by
            // `set_pipeline_state` and must not be overwritten.
            if let Some(srv) = &user_srv {
                let views = [Some(srv.clone())];
                device_context.PSSetShaderResources(2, Some(&views));
                if let Some(sampler) = &user_sampler {
                    let samplers = [Some(sampler.clone())];
                    device_context.PSSetSamplers(1, Some(&samplers));
                }
            } else {
                let unbound: [Option<ID3D11ShaderResourceView>; 1] = [None];
                device_context.PSSetShaderResources(2, Some(&unbound));
            }
            // PlainUI patch: extra user textures at t3/s2 and
            // t4/s3 (slots 3/4 SRV, 2/3 samplers), unbound after.
            for slot in 0..2usize {
                let srv_slot = 3 + slot as u32;
                let sampler_slot = 2 + slot as u32;
                if let Some(srv) = &extra_srvs[slot] {
                    let views = [Some(srv.clone())];
                    device_context.PSSetShaderResources(srv_slot, Some(&views));
                    if let Some(sampler) = &extra_samplers[slot] {
                        let samplers = [Some(sampler.clone())];
                        device_context.PSSetSamplers(sampler_slot, Some(&samplers));
                    }
                }
            }
            device_context.DrawInstanced(4, 1, 0, 0);
            for slot in 0..2u32 {
                let unbound: [Option<ID3D11ShaderResourceView>; 1] = [None];
                device_context.PSSetShaderResources(3 + slot, Some(&unbound));
                let unbound_sampler: [Option<ID3D11SamplerState>; 1] = [None];
                device_context.PSSetSamplers(2 + slot, Some(&unbound_sampler));
            }
            let unbound_srv: [Option<ID3D11ShaderResourceView>; 1] = [None];
            device_context.PSSetShaderResources(2, Some(&unbound_srv));
            let unbound_sampler: [Option<ID3D11SamplerState>; 1] = [None];
            device_context.PSSetSamplers(1, Some(&unbound_sampler));
            // PlainUI patch: unbind the captured-sprite slot too —
            // the capture texture must be free to become a render
            // target for the next capture (no SRV+RT hazard).
            device_context.PSSetShaderResources(0, Some(&unbound_srv));
            device_context.PSSetSamplers(0, Some(&unbound_sampler));
        }
        Ok(())
    }

    /// PlainUI patch: render a captured sub-scene into the fx
    /// capture texture, then composite it through a user custom
    /// fragment shader.
    fn draw_custom_capture(
        &mut self,
        capture: &CustomCapture,
        composite_depth: f32,
        depth_scale: f32,
    ) -> Result<()> {
        // PlainUI patch: per-depth capture level (see draw_fx_capture).
        let level = self.fx_level();
        self.unbind_sprite_srv();
        let resources = self.resources.as_ref().context("resources missing")?;
        unsafe {
            self.devices
                .as_ref()
                .context("devices missing")?
                .device_context
                .ClearRenderTargetView(resources.fx_capture_view[level].as_ref(), &[0.0; 4]);
            self.devices
                .as_ref()
                .context("devices missing")?
                .device_context
                .OMSetRenderTargets(
                    Some(slice::from_ref(&resources.fx_capture_view[level])),
                    None,
                );
        }
        self.capture_depth += 1;
        let result = self.draw_batches(&capture.scene, depth_scale, None);
        self.capture_depth = self.capture_depth.saturating_sub(1);
        self.unbind_sprite_srv();
        self.bind_active_targets();
        self.set_viewport_depth_range(composite_depth, composite_depth)?;
        result?;
        let width = self.width as f32;
        let height = self.height as f32;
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
        let width = self.width as f32;
        let height = self.height as f32;
        let left = region.origin.x.0.max(0.0);
        let top = region.origin.y.0.max(0.0);
        let right = (region.origin.x.0 + region.size.width.0).clamp(0.0, width);
        let bottom = (region.origin.y.0 + region.size.height.0).clamp(0.0, height);
        let (view_x, view_y, view_w, view_h) = if right > left && bottom > top {
            (left, top, right - left, bottom - top)
        } else {
            (0.0, 0.0, width, height)
        };
        // PlainUI patch (0.3.0 adaptation): save the caller's depth
        // range, clamp the viewport to the tapped region for the two
        // passes, then restore (the passes draw into capture targets
        // without a depth buffer, so their depth range is moot).
        let saved_depth_range = self.current_depth_range;
        let viewport = D3D11_VIEWPORT {
            TopLeftX: view_x,
            TopLeftY: view_y,
            Width: view_w,
            Height: view_h,
            MinDepth: 0.0,
            MaxDepth: 1.0,
        };
        unsafe {
            self.devices
                .as_ref()
                .context("devices missing")?
                .device_context
                .RSSetViewports(Some(slice::from_ref(&viewport)));
        }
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
        {
            let resources = self.resources.as_ref().context("resources missing")?;
            unsafe {
                self.devices
                    .as_ref()
                    .context("devices missing")?
                    .device_context
                    .ClearRenderTargetView(resources.fx_blur_view[level].as_ref(), &[0.0; 4]);
                self.devices
                    .as_ref()
                    .context("devices missing")?
                    .device_context
                    .OMSetRenderTargets(
                        Some(slice::from_ref(&resources.fx_blur_view[level])),
                        None,
                    );
            }
        }
        {
            let devices = self.devices.as_ref().context("devices missing")?;
            self.pipelines.fx_quad_pipeline.update_buffer(
                &devices.device,
                &devices.device_context,
                std::slice::from_ref(&make_pass_quad(1)),
            )?;
            let resources = self.resources.as_ref().context("resources missing")?;
            self.pipelines.fx_quad_pipeline.draw_uploaded(
                &devices.device_context,
                &resources.fx_capture_srv[level],
                &self.globals.sampler,
                1,
            )?;
        }
        // Vertical: blur -> capture.
        self.unbind_sprite_srv();
        {
            let resources = self.resources.as_ref().context("resources missing")?;
            unsafe {
                self.devices
                    .as_ref()
                    .context("devices missing")?
                    .device_context
                    .ClearRenderTargetView(resources.fx_capture_view[level].as_ref(), &[0.0; 4]);
                self.devices
                    .as_ref()
                    .context("devices missing")?
                    .device_context
                    .OMSetRenderTargets(
                        Some(slice::from_ref(&resources.fx_capture_view[level])),
                        None,
                    );
            }
        }
        {
            let devices = self.devices.as_ref().context("devices missing")?;
            self.pipelines.fx_quad_pipeline.update_buffer(
                &devices.device,
                &devices.device_context,
                std::slice::from_ref(&make_pass_quad(2)),
            )?;
            let resources = self.resources.as_ref().context("resources missing")?;
            self.pipelines.fx_quad_pipeline.draw_uploaded(
                &devices.device_context,
                &resources.fx_blur_srv[level],
                &self.globals.sampler,
                1,
            )?;
        }
        self.bind_active_targets();
        self.set_viewport_depth_range(saved_depth_range.0, saved_depth_range.1)?;
        Ok(())
    }

    /// PlainUI patch: procedural gradient quads (batch mechanism:
    /// the whole-scene buffer is uploaded in `upload_scene_buffers`,
    /// the range draws through `draw_range`).
    fn draw_gradient_quads(&mut self, start: u32, len: u32) -> Result<()> {
        if len == 0 {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        self.pipelines.gradient_quad_pipeline.draw_range(
            &devices.device_context,
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params buffer missing")?,
            start,
            len,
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
                .clamp(0.0, self.width as f32)) as u32,
            bottom: ((source_bounds.origin.y.0 + source_bounds.size.height.0)
                .clamp(0.0, self.height as f32)) as u32,
            back: 1,
        };
        if src_box.right <= src_box.left || src_box.bottom <= src_box.top {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        let resources = self.resources.as_ref().context("resources missing")?;
        let render_target = resources
            .render_target
            .as_ref()
            .context("render target missing")?;
        unsafe {
            devices.device_context.OMSetRenderTargets(None, None);
            devices.device_context.CopySubresourceRegion(
                &resources.fx_capture_texture[level],
                0,
                src_box.left,
                src_box.top,
                0,
                render_target,
                0,
                Some(&src_box),
            );
        }
        self.bind_active_targets();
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
                .clamp(0.0, self.width as f32)) as u32,
            bottom: ((source_bounds.origin.y.0 + source_bounds.size.height.0)
                .clamp(0.0, self.height as f32)) as u32,
            back: 1,
        };
        if src_box.right <= src_box.left || src_box.bottom <= src_box.top {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        let resources = self.resources.as_ref().context("resources missing")?;
        let render_target = resources
            .render_target
            .as_ref()
            .context("render target missing")?;
        unsafe {
            devices.device_context.OMSetRenderTargets(None, None);
            devices.device_context.CopySubresourceRegion(
                &resources.fx_blur_texture[level],
                0,
                src_box.left,
                src_box.top,
                0,
                render_target,
                0,
                Some(&src_box),
            );
        }
        self.bind_active_targets();
        Ok(())
    }

    fn draw_fx_quad_instances(&mut self, quads: &[FxQuad], level: usize) -> Result<()> {
        if quads.is_empty() {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        self.pipelines.fx_quad_pipeline.update_buffer(
            &devices.device,
            &devices.device_context,
            quads,
        )?;
        // PlainUI patch: blend-mode quads additionally sample
        // the backdrop copy at PS t2/s2 (unbound after draw).
        let needs_blend = quads.iter().any(|quad| quad.pad2 != 0);
        let resources = self.resources.as_ref().context("resources missing")?;
        if needs_blend {
            unsafe {
                devices
                    .device_context
                    .PSSetShaderResources(2, Some(slice::from_ref(&resources.fx_blur_srv[level])));
                devices
                    .device_context
                    .PSSetSamplers(2, Some(slice::from_ref(&self.globals.sampler)));
            }
        }
        let result = self.pipelines.fx_quad_pipeline.draw_uploaded(
            &devices.device_context,
            &resources.fx_capture_srv[level],
            &self.globals.sampler,
            quads.len() as u32,
        );
        if needs_blend {
            unsafe {
                let unbound: [Option<ID3D11ShaderResourceView>; 1] = [None];
                devices
                    .device_context
                    .PSSetShaderResources(2, Some(&unbound));
                let unbound_sampler: [Option<ID3D11SamplerState>; 1] = [None];
                devices
                    .device_context
                    .PSSetSamplers(2, Some(&unbound_sampler));
            }
        }
        result
    }

    /// Render `scene` to an offscreen CPU image **without presenting** so
    /// the window need never be shown or visible (the macOS headless path
    /// goes through MetalRenderer; this is the Windows analogue). Draws into
    /// the existing render target, copies it into a `D3D11_USAGE_STAGING`
    /// texture, maps it, and converts BGRA to RGBA.
    #[cfg(feature = "test-support")]
    pub fn render_to_image(
        &mut self,
        scene: &Scene,
        background_appearance: WindowBackgroundAppearance,
    ) -> Result<image::RgbaImage> {
        // A pending device-lost recovery (`skip_draws`) leaves the atlas holding
        // tile references from the previous device; drawing before the forced
        // re-render rebuilds them panics in `DirectXAtlasTextures::texture`.
        anyhow::ensure!(
            !self.skip_draws,
            "render_to_image unavailable while recovering from a lost device"
        );
        self.render(scene, background_appearance)?;

        let devices = self.devices.as_ref().context("devices missing")?;
        let device = &devices.device;
        let context = &devices.device_context;
        let resources = self.resources.as_ref().context("resources missing")?;
        let render_target = resources
            .render_target
            .as_ref()
            .context("render target missing")?;

        // A CPU-readable copy of the render target.
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        unsafe { render_target.GetDesc(&mut desc) };
        let width = desc.Width;
        let height = desc.Height;
        let staging_desc = D3D11_TEXTURE2D_DESC {
            Usage: D3D11_USAGE_STAGING,
            BindFlags: 0,
            CPUAccessFlags: D3D11_CPU_ACCESS_READ.0 as u32,
            MiscFlags: 0,
            MipLevels: 1,
            ArraySize: 1,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            ..desc
        };
        let mut staging: Option<ID3D11Texture2D> = None;
        unsafe { device.CreateTexture2D(&staging_desc, None, Some(&mut staging))? };
        let staging = staging.context("creating staging texture")?;
        unsafe { context.CopyResource(&staging, render_target) };

        let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
        unsafe { context.Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))? };
        let row_bytes = (width as usize) * 4;
        let mut pixels = vec![0u8; row_bytes * height as usize];
        // SAFETY: `Map` succeeded, so `pData` points at `RowPitch * height`
        // readable bytes for as long as the mapping is held, and `RowPitch >=
        // row_bytes` (it only ever adds trailing padding). `pixels` is sized
        // `row_bytes * height`, so every copy stays in bounds on both sides,
        // and the regions cannot overlap (`pixels` is a fresh allocation).
        unsafe {
            let src = mapped.pData as *const u8;
            for row in 0..height as usize {
                let s = src.add(row * mapped.RowPitch as usize);
                let d = pixels.as_mut_ptr().add(row * row_bytes);
                std::ptr::copy_nonoverlapping(s, d, row_bytes);
            }
            context.Unmap(&staging, 0);
        }
        // The render target is BGRA; image::RgbaImage expects RGBA.
        for px in pixels.chunks_exact_mut(4) {
            px.swap(0, 2);
        }
        image::RgbaImage::from_raw(width, height, pixels)
            .context("Failed to build RgbaImage from staging readback")
    }

    fn set_viewport_depth_range(&mut self, minimum_depth: f32, maximum_depth: f32) -> Result<()> {
        let devices = self.devices.as_ref().context("devices missing")?;
        let resources = self.resources.as_ref().context("resources missing")?;
        // Equal endpoints collapse every shader depth to the same value.
        let viewport = D3D11_VIEWPORT {
            MinDepth: minimum_depth,
            MaxDepth: maximum_depth,
            ..resources.viewport
        };
        unsafe {
            devices
                .device_context
                .RSSetViewports(Some(slice::from_ref(&viewport)))
        };
        // PlainUI patch: remember the range so the separable-blur
        // passes can save/restore it around their region viewports.
        self.current_depth_range = (minimum_depth, maximum_depth);
        Ok(())
    }

    fn draw_opaque_quads(&self, quad_count: usize) -> Result<()> {
        let devices = self.devices.as_ref().context("devices missing")?;
        self.pipelines.opaque_quad_pipeline.draw(
            &devices.device_context,
            &self.pipelines.quad_pipeline,
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params buffer missing")?,
            quad_count as u32,
        )
    }

    /// Resizes the render target, requesting device recovery if the resize fails.
    pub fn resize(&mut self, new_size: Size<DevicePixels>) {
        if let Err(error) = self.try_resize(new_size) {
            log::error!("Failed to resize renderer, invalidating devices: {error}");
            // The vsync thread must recreate the devices because the window lost its render target.
            self.invalidate_devices.store(true, Ordering::Release);
        }
    }

    fn try_resize(&mut self, new_size: Size<DevicePixels>) -> Result<()> {
        let width = new_size.width.0.max(1) as u32;
        let height = new_size.height.0.max(1) as u32;
        if self.width == width && self.height == height {
            return Ok(());
        }
        self.width = width;
        self.height = height;

        // Clear the render target before resizing
        let devices = self.devices.as_ref().context("devices missing")?;
        unsafe { devices.device_context.OMSetRenderTargets(None, None) };
        let resources = self.resources.as_mut().context("resources missing")?;
        resources.render_target.take();
        resources.render_target_view.take();

        // Resizing the swap chain requires a call to the underlying DXGI adapter, which can return the device removed error.
        // The app might have moved to a monitor that's attached to a different graphics device.
        // When a graphics device is removed or reset, the desktop resolution often changes, resulting in a window size change.
        // But here we just return the error, because we are handling device lost scenarios elsewhere.
        unsafe {
            resources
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

        resources.recreate_resources(devices, width, height)?;

        unsafe {
            devices.device_context.OMSetRenderTargets(
                Some(slice::from_ref(&resources.render_target_view)),
                resources.depth_stencil_view.as_ref(),
            );
        }

        Ok(())
    }

    fn upload_scene_buffers(&mut self, scene: &Scene) -> Result<()> {
        let devices = self.devices.as_ref().context("devices missing")?;

        if !scene.shadows.is_empty() {
            self.pipelines.shadow_pipeline.update_buffer(
                &devices.device,
                &devices.device_context,
                &scene.shadows,
            )?;
        }

        if !scene.quads.is_empty() {
            self.pipelines.quad_pipeline.update_buffer(
                &devices.device,
                &devices.device_context,
                &scene.quads,
            )?;
        }

        if !scene.paths.is_empty() {
            let mut paints = Vec::with_capacity(scene.paths.len());
            let mut curves = Vec::new();
            let mut tiles = Vec::new();
            for path in &scene.paths {
                path.append_to(&mut paints, &mut curves, &mut tiles);
            }

            self.pipelines.path_tile_pipeline.update_buffer(
                &devices.device,
                &devices.device_context,
                &tiles,
            )?;
            self.pipelines
                .path_curves
                .write(&devices.device, &devices.device_context, &curves)?;
            self.pipelines
                .path_paints
                .write(&devices.device, &devices.device_context, &paints)?;
            let buffers = [
                self.pipelines.path_curves.view.clone(),
                self.pipelines.path_paints.view.clone(),
            ];
            unsafe {
                devices
                    .device_context
                    .VSSetShaderResources(2, Some(&buffers));
                devices
                    .device_context
                    .PSSetShaderResources(2, Some(&buffers));
            }
        }

        if !scene.underlines.is_empty() {
            self.pipelines.underline_pipeline.update_buffer(
                &devices.device,
                &devices.device_context,
                &scene.underlines,
            )?;
        }

        if !scene.monochrome_sprites.is_empty() {
            self.pipelines.mono_sprites.update_buffer(
                &devices.device,
                &devices.device_context,
                &scene.monochrome_sprites,
            )?;
        }

        if !scene.subpixel_sprites.is_empty() {
            self.pipelines.subpixel_sprites.update_buffer(
                &devices.device,
                &devices.device_context,
                &scene.subpixel_sprites,
            )?;
        }

        if !scene.polychrome_sprites.is_empty() {
            self.pipelines.poly_sprites.update_buffer(
                &devices.device,
                &devices.device_context,
                &scene.polychrome_sprites,
            )?;
        }

        // PlainUI patch: gradient quads draw through the batch
        // mechanism (whole-scene upload + range draws). The fx and
        // custom-shader paths upload per draw instead (composite
        // quads are synthetic / per-quad backdrop copies).
        if !scene.gradient_quads.is_empty() {
            self.pipelines.gradient_quad_pipeline.update_buffer(
                &devices.device,
                &devices.device_context,
                &scene.gradient_quads,
            )?;
        }

        Ok(())
    }

    fn draw_shadows(&mut self, start: usize, len: usize) -> Result<()> {
        if len == 0 {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        self.pipelines.shadow_pipeline.draw_range(
            &devices.device_context,
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params buffer missing")?,
            start as u32,
            len as u32,
        )
    }

    fn draw_quads(&mut self, start: usize, len: usize) -> Result<()> {
        if len == 0 {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        self.pipelines.quad_pipeline.draw_range(
            &devices.device_context,
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params buffer missing")?,
            start as u32,
            len as u32,
        )
    }

    fn draw_paths(&mut self, tile_range: Range<usize>) -> Result<()> {
        if tile_range.is_empty() {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        self.pipelines.path_tile_pipeline.draw_range(
            &devices.device_context,
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params buffer missing")?,
            tile_range.start as u32,
            tile_range.len() as u32,
        )
    }

    fn draw_underlines(&mut self, start: usize, len: usize) -> Result<()> {
        if len == 0 {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        self.pipelines.underline_pipeline.draw_range(
            &devices.device_context,
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params buffer missing")?,
            start as u32,
            len as u32,
        )
    }

    fn draw_monochrome_sprites(
        &mut self,
        texture_id: AtlasTextureId,
        start: usize,
        len: usize,
    ) -> Result<()> {
        if len == 0 {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        let Some(texture_view) = self.atlas.get_texture_view(texture_id) else {
            return Ok(());
        };
        self.pipelines.mono_sprites.draw_range_with_texture(
            &devices.device_context,
            &texture_view,
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params buffer missing")?,
            slice::from_ref(&self.globals.sampler),
            start as u32,
            len as u32,
        )
    }

    fn draw_subpixel_sprites(
        &mut self,
        texture_id: AtlasTextureId,
        start: usize,
        len: usize,
    ) -> Result<()> {
        if len == 0 {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        let Some(texture_view) = self.atlas.get_texture_view(texture_id) else {
            return Ok(());
        };
        self.pipelines.subpixel_sprites.draw_range_with_texture(
            &devices.device_context,
            &texture_view,
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params buffer missing")?,
            slice::from_ref(&self.globals.sampler),
            start as u32,
            len as u32,
        )
    }

    fn draw_polychrome_sprites(
        &mut self,
        texture_id: AtlasTextureId,
        start: usize,
        len: usize,
    ) -> Result<()> {
        if len == 0 {
            return Ok(());
        }
        let devices = self.devices.as_ref().context("devices missing")?;
        let Some(texture_view) = self.atlas.get_texture_view(texture_id) else {
            return Ok(());
        };
        self.pipelines.poly_sprites.draw_range_with_texture(
            &devices.device_context,
            &texture_view,
            self.globals
                .batch_params_buffer
                .as_ref()
                .context("batch params buffer missing")?,
            slice::from_ref(&self.globals.sampler),
            start as u32,
            len as u32,
        )
    }

    fn draw_surfaces(&mut self, surfaces: &[PaintSurface]) -> Result<()> {
        if surfaces.is_empty() {
            return Ok(());
        }
        Ok(())
    }

    /// Returns the specifications of the GPU used by this renderer.
    pub fn gpu_specs(&self) -> Result<GpuSpecs> {
        let devices = self.devices.as_ref().context("devices missing")?;
        let desc = unsafe { devices.adapter.GetDesc1() }?;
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
        let driver_version = unsafe { devices.adapter.CheckInterfaceSupport(&IDXGIDevice::IID) }
            .map(|version| {
                format!(
                    "{}.{}.{}.{}",
                    version >> 48,
                    (version >> 32) & 0xFFFF,
                    (version >> 16) & 0xFFFF,
                    version & 0xFFFF
                )
            })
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

    /// Resumes drawing after the scene has been rebuilt with the recovered device.
    pub fn mark_drawable(&mut self) {
        self.skip_draws = false;
    }
}

impl DirectXResources {
    pub fn new(
        devices: &DirectXRendererDevices,
        width: u32,
        height: u32,
        hwnd: HWND,
        disable_direct_composition: bool,
    ) -> Result<Self> {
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
            depth_stencil_texture,
            depth_stencil_view,
            viewport,
            fx_capture_texture,
            fx_capture_srv,
            fx_capture_view,
            fx_blur_texture,
            fx_blur_srv,
            fx_blur_view,
        ) = create_resources(devices, &swap_chain, width, height)?;
        set_rasterizer_state(&devices.device, &devices.device_context)?;

        Ok(Self {
            swap_chain,
            render_target: Some(render_target),
            render_target_view,
            depth_stencil_texture,
            depth_stencil_view,
            // PlainUI patch.
            fx_capture_texture,
            fx_capture_srv,
            fx_capture_view,
            fx_blur_texture,
            fx_blur_srv,
            fx_blur_view,
            viewport,
        })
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
            depth_stencil_texture,
            depth_stencil_view,
            viewport,
            fx_capture_texture,
            fx_capture_srv,
            fx_capture_view,
            fx_blur_texture,
            fx_blur_srv,
            fx_blur_view,
        ) = create_resources(devices, &self.swap_chain, width, height)?;
        self.render_target = Some(render_target);
        self.render_target_view = render_target_view;
        self.depth_stencil_texture = depth_stencil_texture;
        self.depth_stencil_view = depth_stencil_view;
        // PlainUI patch: fx capture/blur targets are window-sized
        // and must track the resize.
        self.fx_capture_texture = fx_capture_texture;
        self.fx_capture_srv = fx_capture_srv;
        self.fx_capture_view = fx_capture_view;
        self.fx_blur_texture = fx_blur_texture;
        self.fx_blur_srv = fx_blur_srv;
        self.fx_blur_view = fx_blur_view;
        self.viewport = viewport;
        Ok(())
    }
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
        let path_tile_pipeline = PipelineState::new(
            device,
            "path_tile_pipeline",
            ShaderModule::PathTile,
            64,
            create_blend_state(device)?,
        )?;
        let path_curves = StructuredBuffer::new(device, "path_curves", 256)?;
        let path_paints = StructuredBuffer::new(device, "path_paints", 64)?;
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
        let subpixel_sprites = PipelineState::new(
            device,
            "subpixel_sprite_pipeline",
            ShaderModule::SubpixelSprite,
            512,
            create_blend_state_for_subpixel_rendering(device)?,
        )?;
        let poly_sprites = PipelineState::new(
            device,
            "polychrome_sprite_pipeline",
            ShaderModule::PolychromeSprite,
            16,
            create_blend_state(device)?,
        )?;
        let opaque_quad_pipeline = OpaqueQuadPipeline::new(device)?;
        // PlainUI patch.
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
            opaque_quad_pipeline,
            path_tile_pipeline,
            path_curves,
            path_paints,
            underline_pipeline,
            mono_sprites,
            subpixel_sprites,
            poly_sprites,
            fx_quad_pipeline,
            gradient_quad_pipeline,
        })
    }
}

impl DirectComposition {
    pub fn new(dxgi_device: &IDXGIDevice, hwnd: HWND) -> Result<Self> {
        let comp_device = get_comp_device(dxgi_device)?;
        // PlainUI patch: scene goes in the topmost slot, as in stock gpui 0.2.2 (upstream
        // 0.3.0 passes false). This leaves the HWND's non-topmost slot to a glass host.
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
        let global_params_buffer = create_constant_buffer::<GlobalParams>(device)?;
        let batch_params_buffer = create_constant_buffer::<BatchParams>(device)?;

        let sampler = unsafe {
            let desc = D3D11_SAMPLER_DESC {
                Filter: D3D11_FILTER_MIN_MAG_MIP_LINEAR,
                AddressU: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressV: D3D11_TEXTURE_ADDRESS_CLAMP,
                AddressW: D3D11_TEXTURE_ADDRESS_CLAMP,
                MipLODBias: 0.0,
                MaxAnisotropy: 1,
                ComparisonFunc: D3D11_COMPARISON_ALWAYS,
                BorderColor: [0.0; 4],
                MinLOD: 0.0,
                MaxLOD: D3D11_FLOAT32_MAX,
            };
            let mut output = None;
            device.CreateSamplerState(&desc, Some(&mut output))?;
            output
        };

        Ok(Self {
            global_params_buffer,
            batch_params_buffer,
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
    subpixel_enhanced_contrast: f32,
    is_bgr: u32,
    depth_scale: f32,
    _pad: [u32; 2],
}

#[derive(Clone, Copy, Debug, Default)]
#[repr(C, align(16))]
struct BatchParams {
    start_index: u32,
    _padding: [u32; 3],
}

struct StructuredBuffer<T> {
    label: &'static str,
    buffer: ID3D11Buffer,
    capacity: usize,
    view: Option<ID3D11ShaderResourceView>,
    _marker: std::marker::PhantomData<T>,
}

impl<T> StructuredBuffer<T> {
    fn new(device: &ID3D11Device, label: &'static str, capacity: usize) -> Result<Self> {
        let buffer = create_buffer(device, std::mem::size_of::<T>(), capacity)?;
        let view = create_buffer_view(device, &buffer)?;
        Ok(StructuredBuffer {
            label,
            buffer,
            capacity,
            view,
            _marker: std::marker::PhantomData,
        })
    }

    fn write(
        &mut self,
        device: &ID3D11Device,
        device_context: &ID3D11DeviceContext,
        data: &[T],
    ) -> Result<()> {
        self.ensure_capacity(device, data.len())?;
        update_buffer(device_context, &self.buffer, data)
    }

    fn ensure_capacity(&mut self, device: &ID3D11Device, len: usize) -> Result<()> {
        if self.capacity < len {
            let element_size = std::mem::size_of::<T>().max(1);
            let required_size = len.checked_mul(element_size);
            anyhow::ensure!(
                required_size.is_some_and(|size| size <= MAX_INSTANCE_BUFFER_SIZE),
                "{} buffer needs {len} elements of {element_size} bytes, above the maximum of {MAX_INSTANCE_BUFFER_SIZE} bytes",
                self.label
            );
            let new_capacity = len
                .next_power_of_two()
                .min(MAX_INSTANCE_BUFFER_SIZE / element_size);
            log::debug!(
                "Updating {} buffer size from {} to {}",
                self.label,
                self.capacity,
                new_capacity
            );
            let buffer = create_buffer(device, std::mem::size_of::<T>(), new_capacity)?;
            let view = create_buffer_view(device, &buffer)?;
            self.buffer = buffer;
            self.view = view;
            self.capacity = new_capacity;
        }
        Ok(())
    }
}

struct PipelineState<T> {
    vertex: ID3D11VertexShader,
    fragment: ID3D11PixelShader,
    instances: StructuredBuffer<T>,
    blend_state: ID3D11BlendState,
    depth_stencil_state: ID3D11DepthStencilState,
}

impl<T> PipelineState<T> {
    fn new(
        device: &ID3D11Device,
        label: &'static str,
        shader_module: ShaderModule,
        buffer_size: usize,
        blend_state: ID3D11BlendState,
    ) -> Result<Self> {
        let vertex =
            create_vertex_shader(device, shader_bytes(shader_module, ShaderStage::Vertex)?)?;
        let fragment =
            create_fragment_shader(device, shader_bytes(shader_module, ShaderStage::Fragment)?)?;

        Ok(PipelineState {
            vertex,
            fragment,
            instances: StructuredBuffer::new(device, label, buffer_size)?,
            blend_state,
            depth_stencil_state: create_depth_stencil_state(device, D3D11_DEPTH_WRITE_MASK_ZERO)?,
        })
    }

    fn update_buffer(
        &mut self,
        device: &ID3D11Device,
        device_context: &ID3D11DeviceContext,
        data: &[T],
    ) -> Result<()> {
        self.instances.write(device, device_context, data)
    }

    fn draw_range(
        &self,
        device_context: &ID3D11DeviceContext,
        batch_params_buffer: &ID3D11Buffer,
        first_instance: u32,
        instance_count: u32,
    ) -> Result<()> {
        self.ensure_range(first_instance, instance_count)?;
        update_batch_start(device_context, batch_params_buffer, first_instance)?;
        set_pipeline_state(
            device_context,
            slice::from_ref(&self.instances.view),
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &self.vertex,
            &self.fragment,
            &self.blend_state,
            &self.depth_stencil_state,
        );
        unsafe {
            device_context.DrawInstanced(4, instance_count, 0, 0);
        }
        Ok(())
    }

    fn draw_range_with_texture(
        &self,
        device_context: &ID3D11DeviceContext,
        texture: &[Option<ID3D11ShaderResourceView>],
        batch_params_buffer: &ID3D11Buffer,
        sampler: &[Option<ID3D11SamplerState>],
        first_instance: u32,
        instance_count: u32,
    ) -> Result<()> {
        self.ensure_range(first_instance, instance_count)?;
        update_batch_start(device_context, batch_params_buffer, first_instance)?;
        set_pipeline_state(
            device_context,
            slice::from_ref(&self.instances.view),
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &self.vertex,
            &self.fragment,
            &self.blend_state,
            &self.depth_stencil_state,
        );
        unsafe {
            device_context.PSSetSamplers(0, Some(sampler));
            device_context.VSSetShaderResources(0, Some(texture));
            device_context.PSSetShaderResources(0, Some(texture));
            device_context.DrawInstanced(4, instance_count, 0, 0);
            let unbound = [None];
            device_context.VSSetShaderResources(0, Some(&unbound));
            device_context.PSSetShaderResources(0, Some(&unbound));
        }
        Ok(())
    }

    /// PlainUI patch: draw `instance_count` instances from the
    /// structured buffer, which the caller has just uploaded with
    /// exactly the quads to draw (fx/custom composite paths: single
    /// synthetic capture quads, per-quad backdrop draws, blur pass
    /// quads). Instances index the buffer directly via
    /// SV_InstanceID — the `batch_start_index` offset does not apply
    /// — and `texture` binds at slot 0 (t_sprite) for VS + PS.
    fn draw_uploaded(
        &self,
        device_context: &ID3D11DeviceContext,
        texture: &Option<ID3D11ShaderResourceView>,
        sampler: &Option<ID3D11SamplerState>,
        instance_count: u32,
    ) -> Result<()> {
        self.ensure_range(0, instance_count)?;
        set_pipeline_state(
            device_context,
            slice::from_ref(&self.instances.view),
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &self.vertex,
            &self.fragment,
            &self.blend_state,
            &self.depth_stencil_state,
        );
        unsafe {
            device_context.PSSetSamplers(0, Some(slice::from_ref(sampler)));
            device_context.VSSetShaderResources(0, Some(slice::from_ref(texture)));
            device_context.PSSetShaderResources(0, Some(slice::from_ref(texture)));
            device_context.DrawInstanced(4, instance_count, 0, 0);
            let unbound = [None];
            device_context.VSSetShaderResources(0, Some(&unbound));
            device_context.PSSetShaderResources(0, Some(&unbound));
        }
        Ok(())
    }

    fn ensure_range(&self, first_instance: u32, instance_count: u32) -> Result<()> {
        anyhow::ensure!(
            first_instance as usize + instance_count as usize <= self.instances.capacity,
            "DirectX instance range exceeds the {} buffer",
            self.instances.label
        );
        Ok(())
    }
}

/// Draws opaque rectangles ahead of everything else, writing depth so that
/// later passes skip the pixels they cover.
struct OpaqueQuadPipeline {
    vertex: ID3D11VertexShader,
    fragment: ID3D11PixelShader,
    blend_state: ID3D11BlendState,
    depth_stencil_state: ID3D11DepthStencilState,
}

impl OpaqueQuadPipeline {
    fn new(device: &ID3D11Device) -> Result<Self> {
        let vertex = create_vertex_shader(
            device,
            shader_bytes(ShaderModule::OpaqueQuad, ShaderStage::Vertex)?,
        )?;
        let fragment = create_fragment_shader(
            device,
            shader_bytes(ShaderModule::OpaqueQuad, ShaderStage::Fragment)?,
        )?;
        Ok(OpaqueQuadPipeline {
            vertex,
            fragment,
            blend_state: create_opaque_blend_state(device)?,
            depth_stencil_state: create_depth_stencil_state(device, D3D11_DEPTH_WRITE_MASK_ALL)?,
        })
    }

    /// Draws every quad, last first. The vertex shader drops all but opaque
    /// rectangles.
    fn draw(
        &self,
        device_context: &ID3D11DeviceContext,
        quad_pipeline: &PipelineState<Quad>,
        batch_params_buffer: &ID3D11Buffer,
        quad_count: u32,
    ) -> Result<()> {
        if quad_count == 0 {
            return Ok(());
        }
        quad_pipeline.ensure_range(0, quad_count)?;
        // Drawing front to back lets the depth test skip pixels that a later
        // quad already covers.
        update_batch_start(device_context, batch_params_buffer, quad_count - 1)?;
        set_pipeline_state(
            device_context,
            slice::from_ref(&quad_pipeline.instances.view),
            D3D_PRIMITIVE_TOPOLOGY_TRIANGLESTRIP,
            &self.vertex,
            &self.fragment,
            &self.blend_state,
            &self.depth_stencil_state,
        );
        unsafe { device_context.DrawInstanced(4, quad_count, 0, 0) };
        Ok(())
    }
}

impl Drop for D3D11Renderer {
    fn drop(&mut self) {
        #[cfg(debug_assertions)]
        if let Some(devices) = &self.devices {
            report_live_objects(&devices.device).ok();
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
    ID3D11Texture2D,
    Option<ID3D11RenderTargetView>,
    ID3D11Texture2D,
    Option<ID3D11DepthStencilView>,
    D3D11_VIEWPORT,
    // PlainUI patch: nesting level 0 capture/blur pairs, then
    // nesting level 1 pairs (inner captures).
    [ID3D11Texture2D; FX_TARGET_LEVELS],
    [Option<ID3D11ShaderResourceView>; FX_TARGET_LEVELS],
    [Option<ID3D11RenderTargetView>; FX_TARGET_LEVELS],
    [ID3D11Texture2D; FX_TARGET_LEVELS],
    [Option<ID3D11ShaderResourceView>; FX_TARGET_LEVELS],
    [Option<ID3D11RenderTargetView>; FX_TARGET_LEVELS],
)> {
    let (render_target, render_target_view) =
        create_render_target_and_its_view(swap_chain, &devices.device)?;
    let (depth_stencil_texture, depth_stencil_view) =
        create_depth_stencil_texture_and_view(&devices.device, width, height)?;
    // PlainUI patch: fx capture texture (window-sized RT + SRV) and
    // blur ping-pong texture, one pair per nesting level.
    let (fx_capture_texture_0, fx_capture_srv_0, fx_capture_view_0) =
        create_fx_capture_texture(&devices.device, width, height)?;
    let (fx_blur_texture_0, fx_blur_srv_0, fx_blur_view_0) =
        create_fx_capture_texture(&devices.device, width, height)?;
    let (fx_capture_texture_1, fx_capture_srv_1, fx_capture_view_1) =
        create_fx_capture_texture(&devices.device, width, height)?;
    let (fx_blur_texture_1, fx_blur_srv_1, fx_blur_view_1) =
        create_fx_capture_texture(&devices.device, width, height)?;
    let viewport = set_viewport(&devices.device_context, width as f32, height as f32);
    Ok((
        render_target,
        render_target_view,
        depth_stencil_texture,
        depth_stencil_view,
        viewport,
        [fx_capture_texture_0, fx_capture_texture_1],
        [fx_capture_srv_0, fx_capture_srv_1],
        [fx_capture_view_0, fx_capture_view_1],
        [fx_blur_texture_0, fx_blur_texture_1],
        [fx_blur_srv_0, fx_blur_srv_1],
        [fx_blur_view_0, fx_blur_view_1],
    ))
}

/// PlainUI patch: window-sized fx capture/blur target (render target
/// + shader resource view) for one nesting level.
#[inline]
fn create_fx_capture_texture(
    device: &ID3D11Device,
    width: u32,
    height: u32,
) -> Result<(
    ID3D11Texture2D,
    Option<ID3D11ShaderResourceView>,
    Option<ID3D11RenderTargetView>,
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
    Ok((texture, srv, rtv))
}

#[inline]
fn create_render_target_and_its_view(
    swap_chain: &IDXGISwapChain1,
    device: &ID3D11Device,
) -> Result<(ID3D11Texture2D, Option<ID3D11RenderTargetView>)> {
    let render_target: ID3D11Texture2D = unsafe { swap_chain.GetBuffer(0) }?;
    let mut render_target_view = None;
    unsafe { device.CreateRenderTargetView(&render_target, None, Some(&mut render_target_view))? };
    Ok((render_target, render_target_view))
}

#[inline]
fn set_viewport(device_context: &ID3D11DeviceContext, width: f32, height: f32) -> D3D11_VIEWPORT {
    let viewport = [D3D11_VIEWPORT {
        TopLeftX: 0.0,
        TopLeftY: 0.0,
        Width: width,
        Height: height,
        MinDepth: 0.0,
        MaxDepth: 1.0,
    }];
    unsafe { device_context.RSSetViewports(Some(&viewport)) };
    viewport[0]
}

#[inline]
fn create_depth_stencil_texture_and_view(
    device: &ID3D11Device,
    width: u32,
    height: u32,
) -> Result<(ID3D11Texture2D, Option<ID3D11DepthStencilView>)> {
    let texture = unsafe {
        let mut output = None;
        let desc = D3D11_TEXTURE2D_DESC {
            Width: width,
            Height: height,
            MipLevels: 1,
            ArraySize: 1,
            Format: DXGI_FORMAT_D32_FLOAT,
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            Usage: D3D11_USAGE_DEFAULT,
            BindFlags: D3D11_BIND_DEPTH_STENCIL.0 as u32,
            CPUAccessFlags: 0,
            MiscFlags: 0,
        };
        device.CreateTexture2D(&desc, None, Some(&mut output))?;
        output.unwrap()
    };
    let mut view = None;
    unsafe { device.CreateDepthStencilView(&texture, None, Some(&mut view))? };
    Ok((texture, view))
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
    let mut desc = D3D11_BLEND_DESC::default();
    desc.RenderTarget[0].BlendEnable = true.into();
    desc.RenderTarget[0].BlendOp = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].BlendOpAlpha = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].SrcBlend = D3D11_BLEND_SRC_ALPHA;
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
fn create_opaque_blend_state(device: &ID3D11Device) -> Result<ID3D11BlendState> {
    let mut desc = D3D11_BLEND_DESC::default();
    desc.RenderTarget[0].BlendEnable = false.into();
    desc.RenderTarget[0].BlendOp = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].BlendOpAlpha = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].SrcBlend = D3D11_BLEND_ONE;
    desc.RenderTarget[0].SrcBlendAlpha = D3D11_BLEND_ONE;
    desc.RenderTarget[0].DestBlend = D3D11_BLEND_ZERO;
    desc.RenderTarget[0].DestBlendAlpha = D3D11_BLEND_ZERO;
    desc.RenderTarget[0].RenderTargetWriteMask = D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8;
    unsafe {
        let mut state = None;
        device.CreateBlendState(&desc, Some(&mut state))?;
        Ok(state.unwrap())
    }
}

#[inline]
fn create_depth_stencil_state(
    device: &ID3D11Device,
    write_mask: D3D11_DEPTH_WRITE_MASK,
) -> Result<ID3D11DepthStencilState> {
    let stencil_op = D3D11_DEPTH_STENCILOP_DESC {
        StencilFailOp: D3D11_STENCIL_OP_KEEP,
        StencilDepthFailOp: D3D11_STENCIL_OP_KEEP,
        StencilPassOp: D3D11_STENCIL_OP_KEEP,
        StencilFunc: D3D11_COMPARISON_ALWAYS,
    };
    let desc = D3D11_DEPTH_STENCIL_DESC {
        DepthEnable: true.into(),
        DepthWriteMask: write_mask,
        DepthFunc: D3D11_COMPARISON_GREATER,
        StencilEnable: false.into(),
        StencilReadMask: D3D11_DEFAULT_STENCIL_READ_MASK as u8,
        StencilWriteMask: D3D11_DEFAULT_STENCIL_WRITE_MASK as u8,
        FrontFace: stencil_op,
        BackFace: stencil_op,
    };
    unsafe {
        let mut state = None;
        device.CreateDepthStencilState(&desc, Some(&mut state))?;
        Ok(state.unwrap())
    }
}

#[inline]
fn create_blend_state_for_subpixel_rendering(device: &ID3D11Device) -> Result<ID3D11BlendState> {
    let mut desc = D3D11_BLEND_DESC::default();
    desc.RenderTarget[0].BlendEnable = true.into();
    desc.RenderTarget[0].BlendOp = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].BlendOpAlpha = D3D11_BLEND_OP_ADD;
    desc.RenderTarget[0].SrcBlend = D3D11_BLEND_SRC1_COLOR;
    desc.RenderTarget[0].DestBlend = D3D11_BLEND_INV_SRC1_COLOR;
    // It does not make sense to draw transparent subpixel-rendered text, since it cannot be meaningfully alpha-blended onto anything else.
    desc.RenderTarget[0].SrcBlendAlpha = D3D11_BLEND_ONE;
    desc.RenderTarget[0].DestBlendAlpha = D3D11_BLEND_ZERO;
    desc.RenderTarget[0].RenderTargetWriteMask =
        D3D11_COLOR_WRITE_ENABLE_ALL.0 as u8 & !D3D11_COLOR_WRITE_ENABLE_ALPHA.0 as u8;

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
fn create_constant_buffer<T>(device: &ID3D11Device) -> Result<Option<ID3D11Buffer>> {
    const { assert!(std::mem::size_of::<T>() != 0 && std::mem::size_of::<T>().is_multiple_of(16)) };
    let desc = D3D11_BUFFER_DESC {
        ByteWidth: std::mem::size_of::<T>() as u32,
        Usage: D3D11_USAGE_DYNAMIC,
        BindFlags: D3D11_BIND_CONSTANT_BUFFER.0 as u32,
        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
        MiscFlags: 0,
        StructureByteStride: 0,
    };
    let mut buffer = None;
    unsafe { device.CreateBuffer(&desc, None, Some(&mut buffer)) }?;
    Ok(buffer)
}

#[inline]
fn create_buffer(
    device: &ID3D11Device,
    element_size: usize,
    buffer_size: usize,
) -> Result<ID3D11Buffer> {
    let byte_width = element_size
        .checked_mul(buffer_size)
        .and_then(|size| u32::try_from(size).ok())
        .context("structured buffer size overflows u32")?;
    let desc = D3D11_BUFFER_DESC {
        ByteWidth: byte_width,
        Usage: D3D11_USAGE_DYNAMIC,
        BindFlags: D3D11_BIND_SHADER_RESOURCE.0 as u32,
        CPUAccessFlags: D3D11_CPU_ACCESS_WRITE.0 as u32,
        MiscFlags: D3D11_RESOURCE_MISC_BUFFER_STRUCTURED.0 as u32,
        StructureByteStride: u32::try_from(element_size)
            .context("structured buffer stride overflows u32")?,
    };
    let mut buffer = None;
    unsafe { device.CreateBuffer(&desc, None, Some(&mut buffer)) }?;
    Ok(buffer.unwrap())
}

#[inline]
fn create_buffer_view(
    device: &ID3D11Device,
    buffer: &ID3D11Buffer,
) -> Result<Option<ID3D11ShaderResourceView>> {
    let mut view = None;
    unsafe { device.CreateShaderResourceView(buffer, None, Some(&mut view)) }?;
    Ok(view)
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
fn update_batch_start(
    device_context: &ID3D11DeviceContext,
    buffer: &ID3D11Buffer,
    first_instance: u32,
) -> Result<()> {
    update_buffer(
        device_context,
        buffer,
        &[BatchParams {
            start_index: first_instance,
            _padding: [0; 3],
        }],
    )
}

#[inline]
fn set_pipeline_state(
    device_context: &ID3D11DeviceContext,
    buffer_view: &[Option<ID3D11ShaderResourceView>],
    topology: D3D_PRIMITIVE_TOPOLOGY,
    vertex_shader: &ID3D11VertexShader,
    fragment_shader: &ID3D11PixelShader,
    blend_state: &ID3D11BlendState,
    depth_stencil_state: &ID3D11DepthStencilState,
) {
    unsafe {
        device_context.VSSetShaderResources(1, Some(buffer_view));
        device_context.PSSetShaderResources(1, Some(buffer_view));
        device_context.IASetPrimitiveTopology(topology);
        device_context.VSSetShader(vertex_shader, None);
        device_context.PSSetShader(fragment_shader, None);
        device_context.OMSetBlendState(blend_state, None, 0xFFFFFFFF);
        device_context.OMSetDepthStencilState(depth_stencil_state, 0);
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
/// fx-capture flushing in `draw_batches`). 0.3.0 adaptation: batches
/// carry ranges, so the first element's order is read from the scene.
fn fx_batch_min_order(batch: &PrimitiveBatch, scene: &Scene) -> u32 {
    match batch {
        PrimitiveBatch::Shadows(range) => scene.shadows.get(range.start).map(|v| v.order),
        PrimitiveBatch::Quads(range) => scene.quads.get(range.start).map(|v| v.order),
        PrimitiveBatch::Paths(range) => scene.paths.get(range.start).map(|v| v.order),
        PrimitiveBatch::Underlines(range) => scene.underlines.get(range.start).map(|v| v.order),
        PrimitiveBatch::MonochromeSprites { range, .. } => {
            scene.monochrome_sprites.get(range.start).map(|v| v.order)
        }
        PrimitiveBatch::SubpixelSprites { range, .. } => {
            scene.subpixel_sprites.get(range.start).map(|v| v.order)
        }
        PrimitiveBatch::PolychromeSprites { range, .. } => {
            scene.polychrome_sprites.get(range.start).map(|v| v.order)
        }
        PrimitiveBatch::Surfaces(range) => scene.surfaces.get(range.start).map(|v| v.order),
        PrimitiveBatch::NativeViews(range) => scene.native_views.get(range.start).map(|v| v.order),
        PrimitiveBatch::FxQuads(range) => scene.fx_quads.get(range.start).map(|v| v.order),
        PrimitiveBatch::GradientQuads(range) => {
            scene.gradient_quads.get(range.start).map(|v| v.order)
        }
        PrimitiveBatch::CustomQuads(range) => scene.custom_quads.get(range.start).map(|v| v.order),
    }
    .unwrap_or(u32::MAX)
}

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

    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    pub(crate) enum ShaderModule {
        Quad,
        OpaqueQuad,
        Shadow,
        Underline,
        PathTile,
        MonochromeSprite,
        SubpixelSprite,
        PolychromeSprite,
        // PlainUI patch.
        FxQuad,
        GradientQuad,
    }

    #[derive(Copy, Clone, Debug, Eq, PartialEq)]
    pub(crate) enum ShaderStage {
        Vertex,
        Fragment,
    }

    macro_rules! compiled_shader {
        ($name:literal) => {
            include_bytes!(concat!(env!("OUT_DIR"), "/", $name, ".cso"))
        };
    }

    pub(crate) fn shader_bytes(module: ShaderModule, stage: ShaderStage) -> Result<&'static [u8]> {
        let bytes: &'static [u8] = match (module, stage) {
            (ShaderModule::Quad, ShaderStage::Vertex) => compiled_shader!("quad_vs"),
            (ShaderModule::Quad, ShaderStage::Fragment) => compiled_shader!("quad_ps"),
            (ShaderModule::OpaqueQuad, ShaderStage::Vertex) => compiled_shader!("opaque_quad_vs"),
            (ShaderModule::OpaqueQuad, ShaderStage::Fragment) => compiled_shader!("opaque_quad_ps"),
            (ShaderModule::Shadow, ShaderStage::Vertex) => compiled_shader!("shadow_vs"),
            (ShaderModule::Shadow, ShaderStage::Fragment) => compiled_shader!("shadow_ps"),
            (ShaderModule::Underline, ShaderStage::Vertex) => compiled_shader!("underline_vs"),
            (ShaderModule::Underline, ShaderStage::Fragment) => compiled_shader!("underline_ps"),
            (ShaderModule::PathTile, ShaderStage::Vertex) => compiled_shader!("path_tile_vs"),
            (ShaderModule::PathTile, ShaderStage::Fragment) => compiled_shader!("path_tile_ps"),
            (ShaderModule::MonochromeSprite, ShaderStage::Vertex) => {
                compiled_shader!("monochrome_sprite_vs")
            }
            (ShaderModule::MonochromeSprite, ShaderStage::Fragment) => {
                compiled_shader!("monochrome_sprite_ps")
            }
            (ShaderModule::SubpixelSprite, ShaderStage::Vertex) => {
                compiled_shader!("subpixel_sprite_vs")
            }
            (ShaderModule::SubpixelSprite, ShaderStage::Fragment) => {
                compiled_shader!("subpixel_sprite_ps")
            }
            (ShaderModule::PolychromeSprite, ShaderStage::Vertex) => {
                compiled_shader!("polychrome_sprite_vs")
            }
            (ShaderModule::PolychromeSprite, ShaderStage::Fragment) => {
                compiled_shader!("polychrome_sprite_ps")
            }
            // PlainUI patch.
            (ShaderModule::FxQuad, ShaderStage::Vertex) => compiled_shader!("fx_quad_vs"),
            (ShaderModule::FxQuad, ShaderStage::Fragment) => compiled_shader!("fx_quad_ps"),
            (ShaderModule::GradientQuad, ShaderStage::Vertex) => {
                compiled_shader!("gradient_quad_vs")
            }
            (ShaderModule::GradientQuad, ShaderStage::Fragment) => {
                compiled_shader!("gradient_quad_ps")
            }
        };
        // The build script emits empty placeholders when it cannot run fxc.exe.
        anyhow::ensure!(
            !bytes.is_empty(),
            "gpui_renderer_d3d11 was built without compiled shaders; see build.rs"
        );
        Ok(bytes)
    }
}
