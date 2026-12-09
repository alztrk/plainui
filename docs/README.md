# GitHub Pages sources (local preparation — not deployed)

Static site sources for a future GitHub Pages deployment.
**No deployment, remote or push happens without explicit
owner approval** (separate gate — see `AGENTS.md`). This
folder is prepared locally only.

## Layout

- `index.html` — landing page (hand-maintained).
- `components.html` — component index generated from
  `crates/plainui/src/platform/metadata.rs` (single source of truth;
  regenerate, don't hand-edit the table).
- `assets/style.css` — shared stylesheet (system fonts,
  light/dark via `prefers-color-scheme`, no frameworks).
- `<category>/*.md` — canonical public topic guides grouped by
  responsibility (`foundation`, `layout`, `components`, `engines`,
  `data-text`, `app-platform`, `recipes`). The generator copies
  the repository-root project files (`ROADMAP.md`, `CHANGELOG.md`,
  `AGENTS.md`, `CONTRIBUTING.md`, `MIGRATION.md`) into this folder
  and checks the category guides in place; regenerate before
  deploying.

## Regenerate

```sh
python scripts/generate_pages.py          # copy guides + rebuild table
python scripts/generate_pages.py --check  # drift check only (CI-friendly)
```

The generator rewrites `.dev/docs/<category>/…` links (internal docs are
not published) and warns about them — review warnings before
deploying.

## Deployment (owner gate)

When the owner approves publication:

1. Run the generator and review the output.
2. Configure GitHub Pages to serve this `docs/` folder
   (repository Settings → Pages → branch `/docs`), or copy
   `docs/` to the publishing branch of a `.github.io`
   repository.
3. Verify every guide link resolves (the generator copies the
   root project files and checks the category guides; internal
   `.dev` docs stay out).

## Honesty rules

- Pages are static hosting: they never run GPUI. Web
  previews are illustrations; the native Showcase binary is
  the rendering reference and must be described as such.
- No heavy frontend frameworks, minimal JavaScript (a small
  filter on the components page), offline-capable assets,
  responsive layout, light/dark via system preference.
- PlainUI is not yet published to crates.io: the site must
  not claim a crates.io dependency works until the owner
  publishes.
