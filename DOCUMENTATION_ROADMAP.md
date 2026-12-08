# Documentation & GitHub Pages Roadmap (planned, not deployed)

No Pages deployment, remote, or push happens in the current
package — this is the plan. Publishing requires explicit owner
approval (separate gate, see `AGENTS.md`).

## Sections

Home · Getting Started · Installation · Components · Primitives ·
Utilities · Layout · Colors · Typography · Icons · Motion ·
Effects · Glass · Design Systems · Themes · Configuration ·
API Reference · Accessibility · Recipes · Playground · Native
Showcase · Performance · Roadmap · Changelog.

## Components vs Recipes

- **Components** lists only real public library components.
- **Recipes** shows specialized designs (color pickers, editors,
  docks, players…) built from public API, each with screenshot,
  used components/engines, Cargo features, full Rust source,
  copyable snippets, TOML examples, accessibility notes, platform
  support, and honest limitations (`RECIPES.md`).

## Honesty rules for web docs

- GitHub Pages is static hosting. It never runs GPUI; web previews
  are illustrations or token-driven simulations and must say so.
  The native Showcase binary is the rendering reference.
- Shared source of truth: the Component Metadata & API Registry
  (planned Developer Experience work) feeds Showcase pages, Pages
  content, and PlainUI Studio from one metadata source — no
  hand-duplicated component lists.

## Web performance budget

Static HTML/CSS, minimal/no JavaScript, no heavy frontend
frameworks, offline-capable assets, lazy-loaded media, responsive
layout, light/dark theme, client-side search over static indexes,
syntax highlighting from pre-rendered markup.
