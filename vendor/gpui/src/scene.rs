// todo("windows"): remove
#![cfg_attr(windows, allow(dead_code))]

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::{
    AtlasTextureId, AtlasTile, Background, Bounds, ContentMask, Corners, Edges, Hsla, Pixels,
    Point, Radians, ScaledPixels, Size, bounds_tree::BoundsTree, point,
};
use std::{
    fmt::Debug,
    iter::Peekable,
    ops::{Add, Range, Sub},
    slice,
};

#[allow(non_camel_case_types, unused)]
pub(crate) type PathVertex_ScaledPixels = PathVertex<ScaledPixels>;

pub(crate) type DrawOrder = u32;

#[derive(Default)]
pub(crate) struct Scene {
    pub(crate) paint_operations: Vec<PaintOperation>,
    primitive_bounds: BoundsTree<ScaledPixels>,
    layer_stack: Vec<DrawOrder>,
    pub(crate) shadows: Vec<Shadow>,
    pub(crate) quads: Vec<Quad>,
    pub(crate) paths: Vec<Path<ScaledPixels>>,
    pub(crate) underlines: Vec<Underline>,
    pub(crate) monochrome_sprites: Vec<MonochromeSprite>,
    pub(crate) polychrome_sprites: Vec<PolychromeSprite>,
    pub(crate) surfaces: Vec<PaintSurface>,
    // PlainUI patch: effect primitives and captured sub-scenes.
    pub(crate) fx_quads: Vec<FxQuad>,
    pub(crate) fx_captures: Vec<FxCapture>,
    pub(crate) gradient_quads: Vec<GradientQuad>,
    // PlainUI patch: custom-shader quads/captures + source registry
    // (hash -> HLSL source, populated on first paint per shader).
    pub(crate) custom_quads: Vec<CustomQuad>,
    pub(crate) custom_captures: Vec<CustomCapture>,
    pub(crate) custom_shader_sources: std::collections::HashMap<u64, String>,
    // PlainUI patch: user texture registry for custom shaders
    // (image id hash -> CPU image; GPU copies cached in renderer).
    // Bounded: cleared wholesale at 16 entries.
    pub(crate) custom_shader_textures:
        std::collections::HashMap<u64, std::sync::Arc<crate::RenderImage>>,
}

impl Scene {
    pub fn clear(&mut self) {
        self.paint_operations.clear();
        self.primitive_bounds.clear();
        self.layer_stack.clear();
        self.paths.clear();
        self.shadows.clear();
        self.quads.clear();
        self.underlines.clear();
        self.monochrome_sprites.clear();
        self.polychrome_sprites.clear();
        self.surfaces.clear();
        self.fx_quads.clear();
        self.fx_captures.clear();
        self.gradient_quads.clear();
        self.custom_quads.clear();
        self.custom_captures.clear();
    }

    pub fn len(&self) -> usize {
        self.paint_operations.len()
    }

    pub fn push_layer(&mut self, bounds: Bounds<ScaledPixels>) {
        let order = self.primitive_bounds.insert(bounds);
        self.layer_stack.push(order);
        self.paint_operations
            .push(PaintOperation::StartLayer(bounds));
    }

    pub fn pop_layer(&mut self) {
        self.layer_stack.pop();
        self.paint_operations.push(PaintOperation::EndLayer);
    }

    pub fn insert_primitive(&mut self, primitive: impl Into<Primitive>) {
        let mut primitive = primitive.into();
        let clipped_bounds = primitive
            .bounds()
            .intersect(&primitive.content_mask().bounds);

        if clipped_bounds.is_empty() {
            return;
        }

        let order = self
            .layer_stack
            .last()
            .copied()
            .unwrap_or_else(|| self.primitive_bounds.insert(clipped_bounds));
        match &mut primitive {
            Primitive::Shadow(shadow) => {
                shadow.order = order;
                self.shadows.push(shadow.clone());
            }
            Primitive::Quad(quad) => {
                quad.order = order;
                self.quads.push(quad.clone());
            }
            Primitive::Path(path) => {
                path.order = order;
                path.id = PathId(self.paths.len());
                self.paths.push(path.clone());
            }
            Primitive::Underline(underline) => {
                underline.order = order;
                self.underlines.push(underline.clone());
            }
            Primitive::MonochromeSprite(sprite) => {
                sprite.order = order;
                self.monochrome_sprites.push(sprite.clone());
            }
            Primitive::PolychromeSprite(sprite) => {
                sprite.order = order;
                self.polychrome_sprites.push(sprite.clone());
            }
            Primitive::Surface(surface) => {
                surface.order = order;
                self.surfaces.push(surface.clone());
            }
            Primitive::FxQuad(fx_quad) => {
                fx_quad.order = order;
                self.fx_quads.push(fx_quad.clone());
            }
            Primitive::GradientQuad(gradient_quad) => {
                gradient_quad.order = order;
                self.gradient_quads.push(gradient_quad.clone());
            }
            Primitive::CustomQuad(custom_quad) => {
                custom_quad.order = order;
                self.custom_quads.push(custom_quad.clone());
            }
        }
        self.paint_operations
            .push(PaintOperation::Primitive(primitive));
    }

    pub fn replay(&mut self, range: Range<usize>, prev_scene: &Scene) {
        for operation in &prev_scene.paint_operations[range] {
            match operation {
                PaintOperation::Primitive(primitive) => self.insert_primitive(primitive.clone()),
                PaintOperation::StartLayer(bounds) => self.push_layer(*bounds),
                PaintOperation::EndLayer => self.pop_layer(),
            }
        }
    }

    /// PlainUI patch: register a captured sub-scene for offscreen
    /// compositing (see `FxCapture`). Order follows the same
    /// layer-stack rule as ordinary primitives.
    pub fn push_fx_capture(&mut self, capture: FxCapture) {
        let mut capture = capture;
        capture.order = self
            .layer_stack
            .last()
            .copied()
            .unwrap_or_else(|| self.primitive_bounds.insert(capture.dest));
        self.fx_captures.push(capture);
    }

    /// PlainUI patch: register a custom-shader captured sub-scene.
    pub fn push_custom_capture(&mut self, capture: CustomCapture) {
        let mut capture = capture;
        capture.order = self
            .layer_stack
            .last()
            .copied()
            .unwrap_or_else(|| self.primitive_bounds.insert(capture.dest));
        self.custom_captures.push(capture);
    }

    /// PlainUI patch: remember a custom shader source by hash
    /// (first registration wins; sources live for the scene's
    /// reused lifetime across frames via the registry map).
    pub fn register_custom_shader_source(&mut self, hash: u64, source: &str) {
        // Bounded registry (PlainUI patch): paint paths re-register
        // every frame, so clearing at 64 distinct sources only
        // costs a recompile for evicted shaders.
        if self.custom_shader_sources.len() >= 64 && !self.custom_shader_sources.contains_key(&hash)
        {
            self.custom_shader_sources.clear();
        }
        self.custom_shader_sources
            .entry(hash)
            .or_insert_with(|| source.to_owned());
    }

    /// PlainUI patch: remember a user texture for custom shaders
    /// (bounded at 16 live entries; cleared wholesale beyond).
    pub fn register_custom_shader_texture(
        &mut self,
        hash: u64,
        image: std::sync::Arc<crate::RenderImage>,
    ) {
        if self.custom_shader_textures.len() >= 16
            && !self.custom_shader_textures.contains_key(&hash)
        {
            self.custom_shader_textures.clear();
        }
        self.custom_shader_textures.insert(hash, image);
    }

    pub fn finish(&mut self) {
        self.fx_quads.sort_by_key(|fx_quad| fx_quad.order);
        self.gradient_quads
            .sort_by_key(|gradient_quad| gradient_quad.order);
        self.custom_quads
            .sort_by_key(|custom_quad| custom_quad.order);
        self.fx_captures.sort_by_key(|capture| capture.order);
        self.custom_captures.sort_by_key(|capture| capture.order);
        self.shadows.sort_by_key(|shadow| shadow.order);
        self.quads.sort_by_key(|quad| quad.order);
        self.paths.sort_by_key(|path| path.order);
        self.underlines.sort_by_key(|underline| underline.order);
        self.monochrome_sprites
            .sort_by_key(|sprite| (sprite.order, sprite.tile.tile_id));
        self.polychrome_sprites
            .sort_by_key(|sprite| (sprite.order, sprite.tile.tile_id));
        self.surfaces.sort_by_key(|surface| surface.order);
    }

    #[cfg_attr(
        all(
            any(target_os = "linux", target_os = "freebsd"),
            not(any(feature = "x11", feature = "wayland"))
        ),
        allow(dead_code)
    )]
    pub(crate) fn batches(&self) -> impl Iterator<Item = PrimitiveBatch<'_>> {
        BatchIterator {
            shadows: &self.shadows,
            shadows_start: 0,
            shadows_iter: self.shadows.iter().peekable(),
            quads: &self.quads,
            quads_start: 0,
            quads_iter: self.quads.iter().peekable(),
            paths: &self.paths,
            paths_start: 0,
            paths_iter: self.paths.iter().peekable(),
            underlines: &self.underlines,
            underlines_start: 0,
            underlines_iter: self.underlines.iter().peekable(),
            monochrome_sprites: &self.monochrome_sprites,
            monochrome_sprites_start: 0,
            monochrome_sprites_iter: self.monochrome_sprites.iter().peekable(),
            polychrome_sprites: &self.polychrome_sprites,
            polychrome_sprites_start: 0,
            polychrome_sprites_iter: self.polychrome_sprites.iter().peekable(),
            surfaces: &self.surfaces,
            surfaces_start: 0,
            surfaces_iter: self.surfaces.iter().peekable(),
            fx_quads: &self.fx_quads,
            fx_quads_start: 0,
            fx_quads_iter: self.fx_quads.iter().peekable(),
            gradient_quads: &self.gradient_quads,
            gradient_quads_start: 0,
            gradient_quads_iter: self.gradient_quads.iter().peekable(),
            custom_quads: &self.custom_quads,
            custom_quads_start: 0,
            custom_quads_iter: self.custom_quads.iter().peekable(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Default)]
#[cfg_attr(
    all(
        any(target_os = "linux", target_os = "freebsd"),
        not(any(feature = "x11", feature = "wayland"))
    ),
    allow(dead_code)
)]
pub(crate) enum PrimitiveKind {
    Shadow,
    #[default]
    Quad,
    Path,
    Underline,
    MonochromeSprite,
    PolychromeSprite,
    Surface,
    FxQuad,
    GradientQuad,
    CustomQuad,
}

pub(crate) enum PaintOperation {
    Primitive(Primitive),
    StartLayer(Bounds<ScaledPixels>),
    EndLayer,
}

#[derive(Clone)]
pub(crate) enum Primitive {
    Shadow(Shadow),
    Quad(Quad),
    Path(Path<ScaledPixels>),
    Underline(Underline),
    MonochromeSprite(MonochromeSprite),
    PolychromeSprite(PolychromeSprite),
    Surface(PaintSurface),
    FxQuad(FxQuad),
    GradientQuad(GradientQuad),
    CustomQuad(CustomQuad),
}

impl Primitive {
    pub fn bounds(&self) -> &Bounds<ScaledPixels> {
        match self {
            Primitive::Shadow(shadow) => &shadow.bounds,
            Primitive::Quad(quad) => &quad.bounds,
            Primitive::Path(path) => &path.bounds,
            Primitive::Underline(underline) => &underline.bounds,
            Primitive::MonochromeSprite(sprite) => &sprite.bounds,
            Primitive::PolychromeSprite(sprite) => &sprite.bounds,
            Primitive::Surface(surface) => &surface.bounds,
            Primitive::FxQuad(fx_quad) => &fx_quad.bounds,
            Primitive::GradientQuad(gradient_quad) => &gradient_quad.bounds,
            Primitive::CustomQuad(custom_quad) => &custom_quad.bounds,
        }
    }

    pub fn content_mask(&self) -> &ContentMask<ScaledPixels> {
        match self {
            Primitive::Shadow(shadow) => &shadow.content_mask,
            Primitive::Quad(quad) => &quad.content_mask,
            Primitive::Path(path) => &path.content_mask,
            Primitive::Underline(underline) => &underline.content_mask,
            Primitive::MonochromeSprite(sprite) => &sprite.content_mask,
            Primitive::PolychromeSprite(sprite) => &sprite.content_mask,
            Primitive::Surface(surface) => &surface.content_mask,
            Primitive::FxQuad(fx_quad) => &fx_quad.content_mask,
            Primitive::GradientQuad(gradient_quad) => &gradient_quad.content_mask,
            Primitive::CustomQuad(custom_quad) => &custom_quad.content_mask,
        }
    }
}

#[cfg_attr(
    all(
        any(target_os = "linux", target_os = "freebsd"),
        not(any(feature = "x11", feature = "wayland"))
    ),
    allow(dead_code)
)]
struct BatchIterator<'a> {
    shadows: &'a [Shadow],
    shadows_start: usize,
    shadows_iter: Peekable<slice::Iter<'a, Shadow>>,
    quads: &'a [Quad],
    quads_start: usize,
    quads_iter: Peekable<slice::Iter<'a, Quad>>,
    paths: &'a [Path<ScaledPixels>],
    paths_start: usize,
    paths_iter: Peekable<slice::Iter<'a, Path<ScaledPixels>>>,
    underlines: &'a [Underline],
    underlines_start: usize,
    underlines_iter: Peekable<slice::Iter<'a, Underline>>,
    monochrome_sprites: &'a [MonochromeSprite],
    monochrome_sprites_start: usize,
    monochrome_sprites_iter: Peekable<slice::Iter<'a, MonochromeSprite>>,
    polychrome_sprites: &'a [PolychromeSprite],
    polychrome_sprites_start: usize,
    polychrome_sprites_iter: Peekable<slice::Iter<'a, PolychromeSprite>>,
    surfaces: &'a [PaintSurface],
    surfaces_start: usize,
    surfaces_iter: Peekable<slice::Iter<'a, PaintSurface>>,
    fx_quads: &'a [FxQuad],
    fx_quads_start: usize,
    fx_quads_iter: Peekable<slice::Iter<'a, FxQuad>>,
    gradient_quads: &'a [GradientQuad],
    gradient_quads_start: usize,
    gradient_quads_iter: Peekable<slice::Iter<'a, GradientQuad>>,
    custom_quads: &'a [CustomQuad],
    custom_quads_start: usize,
    custom_quads_iter: Peekable<slice::Iter<'a, CustomQuad>>,
}

impl<'a> Iterator for BatchIterator<'a> {
    type Item = PrimitiveBatch<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let mut orders_and_kinds = [
            (
                self.shadows_iter.peek().map(|s| s.order),
                PrimitiveKind::Shadow,
            ),
            (self.quads_iter.peek().map(|q| q.order), PrimitiveKind::Quad),
            (self.paths_iter.peek().map(|q| q.order), PrimitiveKind::Path),
            (
                self.underlines_iter.peek().map(|u| u.order),
                PrimitiveKind::Underline,
            ),
            (
                self.monochrome_sprites_iter.peek().map(|s| s.order),
                PrimitiveKind::MonochromeSprite,
            ),
            (
                self.polychrome_sprites_iter.peek().map(|s| s.order),
                PrimitiveKind::PolychromeSprite,
            ),
            (
                self.surfaces_iter.peek().map(|s| s.order),
                PrimitiveKind::Surface,
            ),
            (
                self.fx_quads_iter.peek().map(|fx| fx.order),
                PrimitiveKind::FxQuad,
            ),
            (
                self.gradient_quads_iter.peek().map(|g| g.order),
                PrimitiveKind::GradientQuad,
            ),
            (
                self.custom_quads_iter.peek().map(|q| q.order),
                PrimitiveKind::CustomQuad,
            ),
        ];
        orders_and_kinds.sort_by_key(|(order, kind)| (order.unwrap_or(u32::MAX), *kind));

        let first = orders_and_kinds[0];
        let second = orders_and_kinds[1];
        let (batch_kind, max_order_and_kind) = if first.0.is_some() {
            (first.1, (second.0.unwrap_or(u32::MAX), second.1))
        } else {
            return None;
        };

        match batch_kind {
            PrimitiveKind::Shadow => {
                let shadows_start = self.shadows_start;
                let mut shadows_end = shadows_start + 1;
                self.shadows_iter.next();
                while self
                    .shadows_iter
                    .next_if(|shadow| (shadow.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    shadows_end += 1;
                }
                self.shadows_start = shadows_end;
                Some(PrimitiveBatch::Shadows(
                    &self.shadows[shadows_start..shadows_end],
                ))
            }
            PrimitiveKind::Quad => {
                let quads_start = self.quads_start;
                let mut quads_end = quads_start + 1;
                self.quads_iter.next();
                while self
                    .quads_iter
                    .next_if(|quad| (quad.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    quads_end += 1;
                }
                self.quads_start = quads_end;
                Some(PrimitiveBatch::Quads(&self.quads[quads_start..quads_end]))
            }
            PrimitiveKind::Path => {
                let paths_start = self.paths_start;
                let mut paths_end = paths_start + 1;
                self.paths_iter.next();
                while self
                    .paths_iter
                    .next_if(|path| (path.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    paths_end += 1;
                }
                self.paths_start = paths_end;
                Some(PrimitiveBatch::Paths(&self.paths[paths_start..paths_end]))
            }
            PrimitiveKind::Underline => {
                let underlines_start = self.underlines_start;
                let mut underlines_end = underlines_start + 1;
                self.underlines_iter.next();
                while self
                    .underlines_iter
                    .next_if(|underline| (underline.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    underlines_end += 1;
                }
                self.underlines_start = underlines_end;
                Some(PrimitiveBatch::Underlines(
                    &self.underlines[underlines_start..underlines_end],
                ))
            }
            PrimitiveKind::MonochromeSprite => {
                let texture_id = self.monochrome_sprites_iter.peek().unwrap().tile.texture_id;
                let sprites_start = self.monochrome_sprites_start;
                let mut sprites_end = sprites_start + 1;
                self.monochrome_sprites_iter.next();
                while self
                    .monochrome_sprites_iter
                    .next_if(|sprite| {
                        (sprite.order, batch_kind) < max_order_and_kind
                            && sprite.tile.texture_id == texture_id
                    })
                    .is_some()
                {
                    sprites_end += 1;
                }
                self.monochrome_sprites_start = sprites_end;
                Some(PrimitiveBatch::MonochromeSprites {
                    texture_id,
                    sprites: &self.monochrome_sprites[sprites_start..sprites_end],
                })
            }
            PrimitiveKind::PolychromeSprite => {
                let texture_id = self.polychrome_sprites_iter.peek().unwrap().tile.texture_id;
                let sprites_start = self.polychrome_sprites_start;
                let mut sprites_end = self.polychrome_sprites_start + 1;
                self.polychrome_sprites_iter.next();
                while self
                    .polychrome_sprites_iter
                    .next_if(|sprite| {
                        (sprite.order, batch_kind) < max_order_and_kind
                            && sprite.tile.texture_id == texture_id
                    })
                    .is_some()
                {
                    sprites_end += 1;
                }
                self.polychrome_sprites_start = sprites_end;
                Some(PrimitiveBatch::PolychromeSprites {
                    texture_id,
                    sprites: &self.polychrome_sprites[sprites_start..sprites_end],
                })
            }
            PrimitiveKind::Surface => {
                let surfaces_start = self.surfaces_start;
                let mut surfaces_end = surfaces_start + 1;
                self.surfaces_iter.next();
                while self
                    .surfaces_iter
                    .next_if(|surface| (surface.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    surfaces_end += 1;
                }
                self.surfaces_start = surfaces_end;
                Some(PrimitiveBatch::Surfaces(
                    &self.surfaces[surfaces_start..surfaces_end],
                ))
            }
            PrimitiveKind::FxQuad => {
                let fx_start = self.fx_quads_start;
                let mut fx_end = fx_start + 1;
                self.fx_quads_iter.next();
                while self
                    .fx_quads_iter
                    .next_if(|fx| (fx.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    fx_end += 1;
                }
                self.fx_quads_start = fx_end;
                Some(PrimitiveBatch::FxQuads(&self.fx_quads[fx_start..fx_end]))
            }
            PrimitiveKind::GradientQuad => {
                let grad_start = self.gradient_quads_start;
                let mut grad_end = grad_start + 1;
                self.gradient_quads_iter.next();
                while self
                    .gradient_quads_iter
                    .next_if(|g| (g.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    grad_end += 1;
                }
                self.gradient_quads_start = grad_end;
                Some(PrimitiveBatch::GradientQuads(
                    &self.gradient_quads[grad_start..grad_end],
                ))
            }
            PrimitiveKind::CustomQuad => {
                let custom_start = self.custom_quads_start;
                let mut custom_end = custom_start + 1;
                self.custom_quads_iter.next();
                while self
                    .custom_quads_iter
                    .next_if(|q| (q.order, batch_kind) < max_order_and_kind)
                    .is_some()
                {
                    custom_end += 1;
                }
                self.custom_quads_start = custom_end;
                Some(PrimitiveBatch::CustomQuads(
                    &self.custom_quads[custom_start..custom_end],
                ))
            }
        }
    }
}

#[derive(Debug)]
#[cfg_attr(
    all(
        any(target_os = "linux", target_os = "freebsd"),
        not(any(feature = "x11", feature = "wayland"))
    ),
    allow(dead_code)
)]
pub(crate) enum PrimitiveBatch<'a> {
    Shadows(&'a [Shadow]),
    Quads(&'a [Quad]),
    Paths(&'a [Path<ScaledPixels>]),
    Underlines(&'a [Underline]),
    MonochromeSprites {
        texture_id: AtlasTextureId,
        sprites: &'a [MonochromeSprite],
    },
    PolychromeSprites {
        texture_id: AtlasTextureId,
        sprites: &'a [PolychromeSprite],
    },
    Surfaces(&'a [PaintSurface]),
    FxQuads(&'a [FxQuad]),
    GradientQuads(&'a [GradientQuad]),
    CustomQuads(&'a [CustomQuad]),
}

#[derive(Default, Debug, Clone)]
#[repr(C)]
pub(crate) struct Quad {
    pub order: DrawOrder,
    pub border_style: BorderStyle,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub background: Background,
    pub border_color: Hsla,
    pub corner_radii: Corners<ScaledPixels>,
    pub border_widths: Edges<ScaledPixels>,
}

impl From<Quad> for Primitive {
    fn from(quad: Quad) -> Self {
        Primitive::Quad(quad)
    }
}

/// PlainUI patch: a textured quad composited from a captured
/// region of the current frame (backdrop sampling) or a captured
/// sub-scene. `transform` maps source (window) coordinates to
/// destination screen coordinates; `transform_inv` is its inverse
/// (used by shaders for sampling). `color_matrix` is a row-major
/// 4x4 colour transform applied to straight-alpha samples.
/// Layout is shared with the HLSL/WGSL `FxQuad` structs — keep in
/// sync with `platform/windows/shaders.hlsl` and
/// `platform/blade/shaders.wgsl`.
#[derive(Debug, Clone)]
#[repr(C)]
pub(crate) struct FxQuad {
    pub order: DrawOrder,
    pub pad: u32,
    pub blur_radius: f32,
    pub opacity: f32,
    /// 0 = low (5-tap), 1 = medium (13-tap), 2 = high (separable two-pass).
    pub blur_quality: u32,
    /// 0 = none, 1 = inner shadow, 2 = inner glow.
    pub inner_kind: u32,
    pub pad2: u32,
    pub pad3: u32,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub source_bounds: Bounds<ScaledPixels>,
    pub corner_radii: Corners<ScaledPixels>,
    pub transform: TransformationMatrix,
    pub transform_inv: TransformationMatrix,
    /// Row-major flattened 4x4 colour matrix (shared GPU layout).
    pub color_matrix: [f32; 16],
    /// Inner shadow/glow colour (straight alpha).
    pub inner_color: [f32; 4],
    /// Inner shadow/glow params: (blur px, offset x, offset y, intensity).
    pub inner_params: [f32; 4],
}

impl From<FxQuad> for Primitive {
    fn from(fx_quad: FxQuad) -> Self {
        Primitive::FxQuad(fx_quad)
    }
}

/// PlainUI patch: a sub-scene captured offscreen during paint
/// (see `Window::fx_begin_capture`) and composited with a
/// transform / blur / colour matrix when the frame is drawn.
pub(crate) struct FxCapture {
    pub order: DrawOrder,
    pub scene: Box<Scene>,
    pub dest: Bounds<ScaledPixels>,
    pub corner_radii: Corners<ScaledPixels>,
    pub transform: TransformationMatrix,
    pub transform_inv: TransformationMatrix,
    pub color_matrix: [f32; 16],
    pub blur_radius: f32,
    pub blur_quality: u32,
    pub inner_kind: u32,
    pub inner_color: [f32; 4],
    pub inner_params: [f32; 4],
    pub opacity: f32,
    /// PlainUI patch: CSS blend mode code for the composite
    /// pass (0 = normal). See `fx_quad_fragment` in shaders.hlsl.
    pub blend_mode: u32,
}

/// PlainUI patch: procedural GPU gradient quad. Shape kinds:
/// 0 linear (params.x = angle_deg), 1 radial (params = cx, cy,
/// radius, 0), 2 elliptical (cx, cy, rx, ry), 3 conic (cx, cy,
/// start_deg, 0). Stops are OKLCH (l, c, h_deg, a) + positions,
/// interpolated in-shader (shortest-path hue). Layout is shared
/// with the HLSL/WGSL `GradientQuad` structs.
#[derive(Debug, Clone)]
#[repr(C)]
pub(crate) struct GradientQuad {
    pub order: DrawOrder,
    pub pad: u32,
    pub shape_kind: u32,
    pub stop_count: u32,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub corner_radii: Corners<ScaledPixels>,
    pub params: [f32; 4],
    pub stops_color: [[f32; 4]; 8],
    pub stops_pos: [f32; 8],
    pub opacity: f32,
    pub repeating: u32,
    pub pad2: u32,
    pub pad3: u32,
}

impl From<GradientQuad> for Primitive {
    fn from(gradient_quad: GradientQuad) -> Self {
        Primitive::GradientQuad(gradient_quad)
    }
}

/// PlainUI patch: user custom-shader quad. GPU layout is shared
/// verbatim with the fixed custom vertex shader in the DirectX
/// renderer (see `CUSTOM_VERTEX_SOURCE`): user fragment shaders
/// read this struct via `StructuredBuffer<CustomQuad>` at t1 plus
/// up to 8 inline `float4` uniforms.
#[derive(Debug, Clone)]
#[repr(C)]
pub(crate) struct CustomQuad {
    pub order: DrawOrder,
    pub shader_hash_lo: u32,
    pub shader_hash_hi: u32,
    pub uniform_count: u32,
    pub uniform_offset: u32,
    pub pad0: u32,
    pub pad1: u32,
    pub pad2: u32,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub source_bounds: Bounds<ScaledPixels>,
    pub corner_radii: Corners<ScaledPixels>,
    pub transform: TransformationMatrix,
    pub transform_inv: TransformationMatrix,
    pub opacity: f32,
    pub pad3: u32,
    pub pad4: u32,
    pub pad5: u32,
    // PlainUI patch: extra user-texture bindings (t3/s2, t4/s3);
    // hash 0 = unbound. Mirrored in the HLSL prelude struct.
    pub texture2_hash_lo: u32,
    pub texture2_hash_hi: u32,
    pub sampler2_packed: u32,
    pub texture3_hash_lo: u32,
    pub texture3_hash_hi: u32,
    pub sampler3_packed: u32,
    pub uniforms: [[f32; 4]; 8],
}

impl From<CustomQuad> for Primitive {
    fn from(custom_quad: CustomQuad) -> Self {
        Primitive::CustomQuad(custom_quad)
    }
}

/// PlainUI patch: captured sub-scene composited through a user
/// custom fragment shader instead of the fx shader.
pub(crate) struct CustomCapture {
    pub order: DrawOrder,
    pub scene: Box<Scene>,
    pub dest: Bounds<ScaledPixels>,
    pub corner_radii: Corners<ScaledPixels>,
    pub transform: TransformationMatrix,
    pub transform_inv: TransformationMatrix,
    pub shader_hash_lo: u32,
    pub shader_hash_hi: u32,
    pub source: String,
    pub uniforms: Vec<[f32; 4]>,
    pub opacity: f32,
    // PlainUI patch: user texture binding (hash 0 = none) + packed sampler.
    pub texture_hash_lo: u32,
    pub texture_hash_hi: u32,
    pub sampler_packed: u32,
    pub texture: Option<std::sync::Arc<crate::RenderImage>>,
    // PlainUI patch: extra user-texture bindings (t3/s2, t4/s3).
    pub texture2_hash_lo: u32,
    pub texture2_hash_hi: u32,
    pub sampler2_packed: u32,
    pub texture2: Option<std::sync::Arc<crate::RenderImage>>,
    pub texture3_hash_lo: u32,
    pub texture3_hash_hi: u32,
    pub sampler3_packed: u32,
    pub texture3: Option<std::sync::Arc<crate::RenderImage>>,
}

#[derive(Debug, Clone)]
#[repr(C)]
pub(crate) struct Underline {
    pub order: DrawOrder,
    pub pad: u32, // align to 8 bytes
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub color: Hsla,
    pub thickness: ScaledPixels,
    pub wavy: u32,
}

impl From<Underline> for Primitive {
    fn from(underline: Underline) -> Self {
        Primitive::Underline(underline)
    }
}

#[derive(Debug, Clone)]
#[repr(C)]
pub(crate) struct Shadow {
    pub order: DrawOrder,
    pub blur_radius: ScaledPixels,
    pub bounds: Bounds<ScaledPixels>,
    pub corner_radii: Corners<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub color: Hsla,
}

impl From<Shadow> for Primitive {
    fn from(shadow: Shadow) -> Self {
        Primitive::Shadow(shadow)
    }
}

/// The style of a border.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, JsonSchema)]
#[repr(C)]
pub enum BorderStyle {
    /// A solid border.
    #[default]
    Solid = 0,
    /// A dashed border.
    Dashed = 1,
}

/// A data type representing a 2 dimensional transformation that can be applied to an element.
#[derive(Debug, Clone, Copy, PartialEq)]
#[repr(C)]
pub struct TransformationMatrix {
    /// 2x2 matrix containing rotation and scale,
    /// stored row-major
    pub rotation_scale: [[f32; 2]; 2],
    /// translation vector
    pub translation: [f32; 2],
}

impl Eq for TransformationMatrix {}

impl TransformationMatrix {
    /// The unit matrix, has no effect.
    pub fn unit() -> Self {
        Self {
            rotation_scale: [[1.0, 0.0], [0.0, 1.0]],
            translation: [0.0, 0.0],
        }
    }

    /// Move the origin by a given point
    pub fn translate(mut self, point: Point<ScaledPixels>) -> Self {
        self.compose(Self {
            rotation_scale: [[1.0, 0.0], [0.0, 1.0]],
            translation: [point.x.0, point.y.0],
        })
    }

    /// Clockwise rotation in radians around the origin
    pub fn rotate(self, angle: Radians) -> Self {
        self.compose(Self {
            rotation_scale: [
                [angle.0.cos(), -angle.0.sin()],
                [angle.0.sin(), angle.0.cos()],
            ],
            translation: [0.0, 0.0],
        })
    }

    /// Scale around the origin
    pub fn scale(self, size: Size<f32>) -> Self {
        self.compose(Self {
            rotation_scale: [[size.width, 0.0], [0.0, size.height]],
            translation: [0.0, 0.0],
        })
    }

    /// Perform matrix multiplication with another transformation
    /// to produce a new transformation that is the result of
    /// applying both transformations: first, `other`, then `self`.
    #[inline]
    pub fn compose(self, other: TransformationMatrix) -> TransformationMatrix {
        if other == Self::unit() {
            return self;
        }
        // Perform matrix multiplication
        TransformationMatrix {
            rotation_scale: [
                [
                    self.rotation_scale[0][0] * other.rotation_scale[0][0]
                        + self.rotation_scale[0][1] * other.rotation_scale[1][0],
                    self.rotation_scale[0][0] * other.rotation_scale[0][1]
                        + self.rotation_scale[0][1] * other.rotation_scale[1][1],
                ],
                [
                    self.rotation_scale[1][0] * other.rotation_scale[0][0]
                        + self.rotation_scale[1][1] * other.rotation_scale[1][0],
                    self.rotation_scale[1][0] * other.rotation_scale[0][1]
                        + self.rotation_scale[1][1] * other.rotation_scale[1][1],
                ],
            ],
            translation: [
                self.translation[0]
                    + self.rotation_scale[0][0] * other.translation[0]
                    + self.rotation_scale[0][1] * other.translation[1],
                self.translation[1]
                    + self.rotation_scale[1][0] * other.translation[0]
                    + self.rotation_scale[1][1] * other.translation[1],
            ],
        }
    }

    /// Apply transformation to a point, mainly useful for debugging
    pub fn apply(&self, point: Point<Pixels>) -> Point<Pixels> {
        let input = [point.x.0, point.y.0];
        let mut output = self.translation;
        for (i, output_cell) in output.iter_mut().enumerate() {
            for (k, input_cell) in input.iter().enumerate() {
                *output_cell += self.rotation_scale[i][k] * *input_cell;
            }
        }
        Point::new(output[0].into(), output[1].into())
    }
}

impl Default for TransformationMatrix {
    fn default() -> Self {
        Self::unit()
    }
}

#[derive(Clone, Debug)]
#[repr(C)]
pub(crate) struct MonochromeSprite {
    pub order: DrawOrder,
    pub pad: u32, // align to 8 bytes
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub color: Hsla,
    pub tile: AtlasTile,
    pub transformation: TransformationMatrix,
}

impl From<MonochromeSprite> for Primitive {
    fn from(sprite: MonochromeSprite) -> Self {
        Primitive::MonochromeSprite(sprite)
    }
}

#[derive(Clone, Debug)]
#[repr(C)]
pub(crate) struct PolychromeSprite {
    pub order: DrawOrder,
    pub pad: u32, // align to 8 bytes
    pub grayscale: bool,
    pub opacity: f32,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    pub corner_radii: Corners<ScaledPixels>,
    pub tile: AtlasTile,
}

impl From<PolychromeSprite> for Primitive {
    fn from(sprite: PolychromeSprite) -> Self {
        Primitive::PolychromeSprite(sprite)
    }
}

#[derive(Clone, Debug)]
pub(crate) struct PaintSurface {
    pub order: DrawOrder,
    pub bounds: Bounds<ScaledPixels>,
    pub content_mask: ContentMask<ScaledPixels>,
    #[cfg(target_os = "macos")]
    pub image_buffer: core_video::pixel_buffer::CVPixelBuffer,
}

impl From<PaintSurface> for Primitive {
    fn from(surface: PaintSurface) -> Self {
        Primitive::Surface(surface)
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct PathId(pub(crate) usize);

/// A line made up of a series of vertices and control points.
#[derive(Clone, Debug)]
pub struct Path<P: Clone + Debug + Default + PartialEq> {
    pub(crate) id: PathId,
    pub(crate) order: DrawOrder,
    pub(crate) bounds: Bounds<P>,
    pub(crate) content_mask: ContentMask<P>,
    pub(crate) vertices: Vec<PathVertex<P>>,
    pub(crate) color: Background,
    start: Point<P>,
    current: Point<P>,
    contour_count: usize,
}

impl Path<Pixels> {
    /// Create a new path with the given starting point.
    pub fn new(start: Point<Pixels>) -> Self {
        Self {
            id: PathId(0),
            order: DrawOrder::default(),
            vertices: Vec::new(),
            start,
            current: start,
            bounds: Bounds {
                origin: start,
                size: Default::default(),
            },
            content_mask: Default::default(),
            color: Default::default(),
            contour_count: 0,
        }
    }

    /// Scale this path by the given factor.
    pub fn scale(&self, factor: f32) -> Path<ScaledPixels> {
        Path {
            id: self.id,
            order: self.order,
            bounds: self.bounds.scale(factor),
            content_mask: self.content_mask.scale(factor),
            vertices: self
                .vertices
                .iter()
                .map(|vertex| vertex.scale(factor))
                .collect(),
            start: self.start.map(|start| start.scale(factor)),
            current: self.current.scale(factor),
            contour_count: self.contour_count,
            color: self.color,
        }
    }

    /// Move the start, current point to the given point.
    pub fn move_to(&mut self, to: Point<Pixels>) {
        self.contour_count += 1;
        self.start = to;
        self.current = to;
    }

    /// Draw a straight line from the current point to the given point.
    pub fn line_to(&mut self, to: Point<Pixels>) {
        self.contour_count += 1;
        if self.contour_count > 1 {
            self.push_triangle(
                (self.start, self.current, to),
                (point(0., 1.), point(0., 1.), point(0., 1.)),
            );
        }
        self.current = to;
    }

    /// Draw a curve from the current point to the given point, using the given control point.
    pub fn curve_to(&mut self, to: Point<Pixels>, ctrl: Point<Pixels>) {
        self.contour_count += 1;
        if self.contour_count > 1 {
            self.push_triangle(
                (self.start, self.current, to),
                (point(0., 1.), point(0., 1.), point(0., 1.)),
            );
        }

        self.push_triangle(
            (self.current, ctrl, to),
            (point(0., 0.), point(0.5, 0.), point(1., 1.)),
        );
        self.current = to;
    }

    /// Push a triangle to the Path.
    pub fn push_triangle(
        &mut self,
        xy: (Point<Pixels>, Point<Pixels>, Point<Pixels>),
        st: (Point<f32>, Point<f32>, Point<f32>),
    ) {
        self.bounds = self
            .bounds
            .union(&Bounds {
                origin: xy.0,
                size: Default::default(),
            })
            .union(&Bounds {
                origin: xy.1,
                size: Default::default(),
            })
            .union(&Bounds {
                origin: xy.2,
                size: Default::default(),
            });

        self.vertices.push(PathVertex {
            xy_position: xy.0,
            st_position: st.0,
            content_mask: Default::default(),
        });
        self.vertices.push(PathVertex {
            xy_position: xy.1,
            st_position: st.1,
            content_mask: Default::default(),
        });
        self.vertices.push(PathVertex {
            xy_position: xy.2,
            st_position: st.2,
            content_mask: Default::default(),
        });
    }
}

impl<T> Path<T>
where
    T: Clone + Debug + Default + PartialEq + PartialOrd + Add<T, Output = T> + Sub<Output = T>,
{
    #[allow(unused)]
    pub(crate) fn clipped_bounds(&self) -> Bounds<T> {
        self.bounds.intersect(&self.content_mask.bounds)
    }
}

impl From<Path<ScaledPixels>> for Primitive {
    fn from(path: Path<ScaledPixels>) -> Self {
        Primitive::Path(path)
    }
}

#[derive(Clone, Debug)]
#[repr(C)]
pub(crate) struct PathVertex<P: Clone + Debug + Default + PartialEq> {
    pub(crate) xy_position: Point<P>,
    pub(crate) st_position: Point<f32>,
    pub(crate) content_mask: ContentMask<P>,
}

impl PathVertex<Pixels> {
    pub fn scale(&self, factor: f32) -> PathVertex<ScaledPixels> {
        PathVertex {
            xy_position: self.xy_position.scale(factor),
            st_position: self.st_position,
            content_mask: self.content_mask.scale(factor),
        }
    }
}
