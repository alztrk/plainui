# Recipes & Composition Gallery (roadmap)

Recipes are complete, specialized UI designs built **only** from
PlainUI's public API — the native equivalent of "copy this
component into your project" galleries. They are not core
components and must never need private APIs.

Each recipe ships with:

- Full, copyable Rust source (single-file where feasible).
- The list of PlainUI components/engines it uses.
- Required Cargo features (e.g. an icon in a recipe may need
  `features = ["lucide"]`).
- A live Native Showcase demonstration (the rendering reference).
- Accessibility behaviour notes (roles, semantic actions, focus),
  platform support, and honest technical limitations.
- Optional TOML examples where configuration applies.

Candidate first recipes (planned, after the general-purpose
engines they need): custom color picker (Canvas + Gradient +
Slider + Input + Popover), gradient editor, glass material playground
(after Glass Engine), easing/motion-curve editor, shadow editor,
typography picker, icon picker (the Showcase Icon Browser is the
pattern), theme builder, floating dock, radial menu, music player
shell, node-editor surface (Canvas + Pointer Capture).

## Documentation hosting

Recipes will be published through GitHub Pages (see
`DOCUMENTATION_ROADMAP.md`) as source + screenshots; the living,
rendering-accurate reference is the native Showcase binary.
Web previews are illustrations, never claimed as live GPUI.
