# Composition-First Architecture (permanent rule)

PlainUI's job is not to embed as many bespoke components as
possible. Its job is to provide the **general-purpose native
infrastructure** — primitives, layout, styling, state, events,
semantic actions, accessibility, motion, effects, glass, GPU
rendering, canvas, text, data, interaction, platform integration,
composition primitives, and design-system plumbing — so users can
build the same interfaces they would build in HTML/CSS ecosystems,
natively in Rust on GPUI.

Consequences:

- **Core** holds reusable primitives, standard components shared by
  many apps, and every general engine. If a specialized design
  needs a missing *general* capability (e.g. a new gradient, a
  canvas primitive, pointer capture), the capability lands in core.
- **Specialized designs** (custom color/gradient/glass/easing/
  shadow editors, typography/icon pickers, theme builders, dynamic
  islands, floating docks, radial menus, music players, dashboards,
  node/timeline/waveform editors) are **Recipes**, not core
  components. They must be buildable from public API alone, with
  full source, shown in the Showcase and publishable in the
  Recipes gallery (`RECIPES.md`).
- No recipe-specific rendering/event/layout/state hacks: when a
  recipe needs a private shortcut, the core API is wrong — fix core.
- Existing public APIs are not removed merely because the roadmap
  reclassifies them; migrations are documented when they happen.

The Showcase is the reference composition surface: it uses only the
public API exactly as a user would, and doubles as the owner's
manual verification environment.
