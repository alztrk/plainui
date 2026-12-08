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
- `*.md` — copies of the public root guides, produced by the
  generator below (not committed by hand here; regenerate
  before deploying).

## Regenerate

```sh
python scripts/generate_pages.py          # copy guides + rebuild table
python scripts/generate_pages.py --check  # drift check only (CI-friendly)
```

The generator rewrites `.dev/docs/…` links (internal docs are
not published) and warns about them — review warnings before
deploying.

## Deployment (owner gate)

When the owner approves publication:

1. Run the generator and review the output.
2. Configure GitHub Pages to serve this `docs/` folder
   (repository Settings → Pages → branch `/docs`), or copy
   `docs/` to the publishing branch of a `.github.io`
   repository.
3. Verify every guide link resolves (the generator only
   copies root `*.md` guides; internal `.dev` docs stay out).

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
