# Glass Engine Roadmap (independent package)

Status: **planned** — placed after Advanced GPU Graphics and
before advanced components in `ROADMAP.md`. This document is the
backlog; no Glass Engine code exists yet beyond the current
`GlassConfig` effect preset (backdrop blur + tint + borders in the
Effects Engine, which is *not* the Glass Engine).

## Required upstream audit (before any implementation)

- OpenTaskbar Glass Engine: source review, pinned upstream commit,
  license compatibility (MIT goal), and a written provenance note.
  No code is copied before that audit; ideas are reimplemented
  against PlainUI contracts.

## Scope

- Reusable Glass Material API on top of Effects + Native GPU
  Renderer: Liquid, Frosted, Clear, Acrylic, Smoked, Prismatic.
- Real GPU backdrop capture (existing fx capture path), refraction
  shader (custom-shader pipeline + texture/sampler bindings),
  lens distortion, Fresnel reflection, specular highlights,
  chromatic aberration, thickness, edge lighting, surface noise,
  dynamic tint, adaptive contrast.
- Nested glass composition + layer ordering inside the shared
  overlay/paint order; animated material properties through the
  Motion Engine; pointer-responsive reflections via Pointer
  Capture semantics.
- Component-level glass vs OS-level window backdrop (native Mica/
  Acrylic) kept strictly separate.
- GPU texture pooling (shared capture targets), quality presets,
  reduced-transparency support, TOML glass presets, custom
  materials, Showcase Glass Playground, future PlainUI Studio
  Glass Editor integration (editor itself is a Recipe/Studio tool,
  not core).

A blur+opacity preset does not satisfy this roadmap item.
