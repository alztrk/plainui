# Glass Engine (optical glass materials)

The Glass Engine (`plainui::glass`) renders **real optical
glass** over the already-painted backdrop: a built-in HLSL
fragment computes the rounded-rect SDF of the element, displaces
the backdrop UV at the edges (lens refraction), blurs it with a
multi-tap gaussian, splits RGB radially (chromatic aberration),
grades saturation/contrast, mixes a tint, adds procedural grain,
and layers a Fresnel-style edge light, a specular sheen and
thickness edge occlusion. It is not a blur+opacity preset, and
where the optics cannot run it degrades honestly (below) instead
of faking them.

> Status: implementation-complete, compile-verified. Runtime
> visuals are owner-verified in the Showcase **Glass Engine**
> page (agents compile only).

## Quick start

```rust
use plainui::prelude::*;

let panel = GlassMaterial::liquid()
    .tint(StyleColor::Semantic(SemanticColor::Surface))
    .thickness(22.0)
    .quality(GlassQuality::High);

div()
    .px(px(16.0)).py(px(10.0))
    .child("Panel")
    .glass("panel", panel, &theme);
```

Named materials from config (`[glass.<name>]` in
`plainui.toml`, or `PlainUIConfig::glass_material_preset`):

```rust
chip.glass_preset("brand-chip", "brand", &theme); // unknown names fall back to frosted
```

## Presets

| Preset | Read |
| --- | --- |
| `GlassMaterial::liquid()` | near-clear lens: tiny blur, strong refraction/speculars |
| `GlassMaterial::frosted()` (default) | classic frosted glass |
| `GlassMaterial::clear()` | almost-clear, crisp edges |
| `GlassMaterial::acrylic()` | heavy blur, desaturated, grainy, mostly opaque |
| `GlassMaterial::smoked()` | dark smoked glass |
| `GlassMaterial::prismatic()` | strong chromatic aberration + saturated grading |
| `GlassMaterial::new()` | frosted values retagged `Custom` |
| `GlassMaterial::preset(kind)` | dispatch by `GlassMaterialKind` |
| `GlassMaterial::from_legacy(&GlassConfig)` | converts the legacy effects preset |

Every field is builder-overridable: `tint`, `blur`, `saturation`,
`contrast`, `opacity`, `radius`, `border`, `refraction`,
`thickness`, `chromatic`, `noise`, `fresnel`, `specular`,
`sheen`, `specular_dir`, `quality`, `shadow`,
`reduced_transparency`. `GlassMaterial::validate()` reports
non-finite/negative/out-of-range values; resolving sanitizes
(defense in depth, never garbage pixels).

## Capability truth

`glass_capabilities(window)` reports what actually renders:

- **DirectX** (`custom_optics`): the full optical fragment
  runs on the backdrop custom-quad path (see `GPU_ARCHITECTURE.md`
  pipeline notes in `.dev/docs/`).
- **Blade** (`backdrop_blur` only): the fx backdrop-blur
  composition renders (real blur + tint/border/shadow); the
  optics terms (refraction/dispersion/Fresnel) do not — custom
  shaders are unsupported there, never faked.
- **Metal** (`tint_only`): the translucent tint composition
  renders over the sharp backdrop.

Reduced transparency (`material.reduced_transparency(true)`,
`resolve(theme, true)`, or `glass_resolved(..., true)`) always
resolves to an opaque tinted surface with border/radius/shadow
and **no backdrop sampling** — the correct behaviour for
system reduced-transparency preferences. Component-level glass
stays strictly separate from OS window backdrops (native
Mica/Acrylic), which PlainUI does not manage.

## TOML

```toml
[glass.brand]
kind = "liquid"            # liquid|frosted|clear|acrylic|smoked|prismatic|custom
tint = "surface"           # hex or semantic role
blur_radius = 6.0
saturation = 1.3
contrast = 1.05
opacity = 0.92
radius = 14.0
border_color = "#FFFFFF"
border_width = 1.0
refraction_px = 10.0
thickness_px = 16.0
chromatic_px = 1.2
noise = 0.004
fresnel = 0.7
specular = 0.6
sheen = 0.2
edge_width_px = 6.0
specular_dir_x = -0.6
specular_dir_y = -0.8
quality = "high"           # low|medium|high (5/13/21 taps)
reduced_transparency = false
```

## Animation, nesting, editors

- **Animated materials**: `GlassMaterial::lerp` /
  `Interpolate` animates every numeric/colour field through the
  Motion engine; the compiled pipeline never changes (only
  uniforms). Pointer-responsive reflections are expressed by
  animating `specular_dir` from a recipe's pointer tracking —
  there is no per-component pointer state machine in core.
- **Nested glass** composites in paint order: an inner glass
  layer samples the already-painted outer glass as its
  backdrop (the fx capture levels nest two deep; see the GPU
  closure notes).
- **Glass Editor / Theme Builder are Recipes, not core
  components** (composition-first policy): build editors from
  the public `GlassMaterial` API, `ShaderMaterial` instances
  and Motion — the future PlainUI Studio remains a separate
  project.

## Provenance (OpenTaskbar audit)

Before implementation, the OpenTaskbar Glass Engine was audited
(web, 2026-12-08): repository `alztrk/opentaskbar`, MIT licensed
(compatible), latest stable `v0.3.5-stable` at
`c061e779c59e301e8a51d0e4cd9f3fbd1228b7c5`. Findings: OpenTaskbar
has no separate Rust/WGPU glass engine and depends on GPUI
0.2.2; its glass is OS acrylic backdrops (Windows 11,
`DWMSBT_TRANSIENTWINDOW`) for settings chrome plus
DirectComposition/Direct2D layered surfaces (1px optical bevel
borders, top sheen, soft shadows, motion-coupled highlights) for
the dock — no evidence of Snell refraction, Fresnel equations,
chromatic dispersion, blur pyramids, or slab-thickness tracing
(search-based, not a line-by-line source audit). PlainUI takes
only that design language (bevel/sheen/shadow layering); the
optical fragment above is an original implementation against
PlainUI's fx contracts. No upstream code was copied.
