# Recipes & Composition Gallery

Recipes are complete, specialized UI designs built **only**
from PlainUI's public API — the native equivalent of
"copy this into your project" galleries. They are not core
components and never need private APIs (composition-first
rule: if a recipe needs a shortcut, the core API is wrong).

Canonical source: the **Recipes Gallery** page in the native
Showcase (public API only, live rendering reference). This
document lists each recipe, what it uses, and its limits.

## Delivered recipes

| Recipe | Showcase demo | Built from |
| --- | --- | --- |
| **Color Picker** | HSL sliders → live swatch + hex | `Slider` (uncontrolled handles), theme colors |
| **Gradient Editor** | angle + midpoint sliders → live gradient | `EffectConfig::advanced_gradient`, `PlainBox.effect` |
| **Glass Editor** | blur/refraction/thickness/chromatic/Fresnel sliders → live glass over gradient | `GlassMaterial`, `GlassExt`, gradient backdrop |
| **Easing Editor** | cubic-Bézier control sliders → drawn curve | `Easing::cubic_bezier`, `CanvasView`/`CanvasPainter` |
| **Shadow Editor** | offset/blur/spread/opacity sliders → live card shadow | `ShadowConfig`, `EffectView` |
| **Theme Builder** | accent hue + radius scale → scoped preview | `DesignSystem` derivations + `with_scoped` |
| **Floating Dock** | glass pill + icon buttons over gradient | `GlassMaterial`, `IconButton`, `Icon` |

Standalone copyable files: [color-picker.md](color-picker.md) ·
[gradient-editor.md](gradient-editor.md) · [glass-editor.md](glass-editor.md) ·
[easing-editor.md](easing-editor.md) · [shadow-editor.md](shadow-editor.md) ·
[theme-builder.md](theme-builder.md) · [floating-dock.md](floating-dock.md) ·
[radial-menu.md](radial-menu.md) · [node-editor.md](node-editor.md)

Editor state pattern (all recipes): uncontrolled
`SliderHandle`s owned by the view, read at render; change
handlers notify the view so previews repaint. Real apps
typically persist editor state with signals/forms/persistence
(`REACTIVE.md`, `ROUTING.md`) and dispatch results through
the Command engine.

## Accessibility notes

- Sliders are keyboard-operable with focus handles in real
  apps (the gallery demos are pointer-dragged; wire
  `.focus_handle(..)` per slider as in the Slider page).
- Previews carry text readouts (hex values, Bézier tuples)
  so values are never color-only.
- Scoped theme previews keep the full semantic tree: roles,
  names and actions are identical across systems
  (`DESIGN_SYSTEMS.md` rules).

## Platform & feature notes

- Glass Editor optics need DirectX custom shaders; elsewhere
  the fx blur/tint composition renders (capability-reported,
  `GLASS.md`).
- No extra Cargo features required for the delivered
  recipes (core icons only). Icon-heavy recipes may opt into
  packs (`ICONS.md`).

## Candidates (not yet delivered)

- **Radial menu** and **node-editor surface** (Canvas +
  Pointer Capture multi-target drag sessions) — designed
  candidates; they need drag-session composition work beyond
  the single-payload v1 engine and are recorded here rather
  than faked.
- **Typography picker** — token sliders over a RichText
  preview (pattern established by the editors above).
- **Music player shell / dashboards** — compositions of
  existing engines (Slider transport, Charts, Canvas);
  gallery additions follow the same copyable pattern.

Recipes publish through the documentation site as source +
screenshots; the native Showcase remains the living,
rendering-accurate reference. Web previews are
illustrations, never claimed as live GPUI.
