# Multi-Design-System Roadmap

PlainUI's current shadcn-inspired modern look ("Plain Modern") is
the default theme, not the architecture. Component *behaviour*,
state, events, semantic actions, accessibility, motion and effects
engines are design-system independent; design systems supply
tokens, themes, radii/typography/density and visual variants on top.

Planned systems (implementation after Windows functional
completion; no visual redesign in the current package):

- **Plain Modern** — current default (delivered baseline).
- **Material-inspired**, **Fluent-inspired**, **Cupertino-inspired**,
  **Minimal**, **Retro** — token/theme/variant packages over the
  shared behaviour engines.
- **Headless mode** — behaviours + semantics with styling fully
  delegated to the consumer (existing config/style bridges already
  allow this; formalized later).
- **Community design systems** — the same public extension points
  (tokens, themes, variants, semantic colors) without forking
  components.

Rules:

- No per-system Button/Slider/Select behaviour engines. A design
  system that needs different *behaviour* contributes a general
  engine/PRIMITIVE to core and a theme to itself.
- Visual differences live in tokens/themes/variants
  (`CUSTOM_VARIANTS.md`), never in component forks.
- Every design system must pass the same accessibility contract
  (semantic tree + UIA patterns) — visuals never gate semantics.
