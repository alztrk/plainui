# Contributing to PlainUI

PlainUI **1.0 is API-stabilized** (see the status section in `README.md`):
the design system, components, layout/responsive, motion/effects/
accessibility engines, overlays and the showcase ship in the single
`plainui` crate. The hard scope rules are in `AGENTS.md` (written for AI
agents, binding for humans too); the short version is below. Internal
architecture/policy/research documents referenced by basename in those
files are kept locally by the project owner and are not part of this
public repository — the public documentation is `README.md` and `docs/`.

Original work only: PlainUI is inspired by Tailwind CSS, shadcn/ui and
modern animation libraries, but code, palettes, themes and APIs must be
original. Do not copy code or design assets from other UI libraries.

## Prerequisites & setup

- Rust pinned by `rust-toolchain.toml` (**1.100.1**; workspace declares
  `rust-version = "1.100"`, edition 2024). Do not lower the MSRV without CI
  evidence across the claimed range.
- Windows is the primary platform. macOS/Linux contributions are welcome,
  but their CI jobs are best-effort until native dependencies are verified.

```sh
git clone https://github.com/alztrk/plainui.git
cd plainui
cargo test
```

The build uses the committed `Cargo.lock`; use `--locked` in CI-style
invocations so resolution failures surface immediately.

## Required checks

Run all of these before opening a change; CI runs the same commands
(Windows is the required gate):

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo check --locked --all-targets
cargo test --locked
```

Formatting is `rustfmt.toml`; lint policy lives in `[workspace.lints]`
(`unsafe_code` denied, `dbg_macro`/`todo` denied, Clippy pedantic on).
The tree is **clippy-warning-free** and CI promotes warnings to errors —
do not add new warnings, and do not sprinkle `#[allow(...)]` without a
comment explaining why the lint is wrong here.

If a machine-local `sccache` wrapper (`~/.cargo/config.toml`) makes every
compilation fail inside the wrapper, disable it for that invocation only
(`$env:RUSTC_WRAPPER = ""` in pwsh, `RUSTC_WRAPPER=""` in sh) — never
commit a per-project wrapper override.

## Scope guardrails

- **No placeholder code.** No empty modules, stub APIs or "coming soon"
  components; a module lands together with its working implementation.
- **GPUI pin discipline.** `gpui = "=0.3.0"` (vendored) — bumping it needs
  owner approval, updated source-verified research, a full green check
  run, and a commit message explaining what changed in GPUI. Never float
  GPUI as `"*"` or a bare caret; patches to vendored GPUI land as separate
  `gpui-patch:` commits (inventory in `vendor/gpui/README-PLAINUI.md`).
- **Reuse GPUI** (Taffy layout, text shaping, cursors, clipboard, IME,
  action/keymap dispatch, focus) instead of reimplementing it.
- **No new dependencies by default.** Propose additions with a
  justification (purpose, alternatives, direct + transitive cost).
- **One activation contract** (Semantic Action Engine for mouse/keyboard/
  accessibility/programmatic input, Pointer Capture Engine for drags) and
  **composition-first**: specialized designs are Recipes built from the
  public API, never core components or recipe-specific hacks.
- **Performance/idle behaviour** are review criteria: no render-path
  allocation without justification, no timers/frames at idle, no
  `unsafe` without a narrow written justification.
- **Documentation with code.** Behaviour changes update the relevant doc
  in the same change. Platform claims must say *verified* or *unverified*.

## Commits and pull requests

- Branch from `main`; keep changes logically scoped.
- Commit messages say what changed and why, especially for dependency
  pins, lint policy and CI changes.
- PR description: what changed, per-platform verification status, and the
  exact check commands you ran with their results.
- Do not create remotes, releases or a crates.io publication without
  explicit owner approval. The licence is MIT; do not change it without
  explicit owner approval.

## Reporting bugs

Include: OS and Rust version, GPUI version (from `Cargo.lock`), whether
`sccache`/wrapper overrides were involved, a minimal reproduction, and
the full output of the failing check. For GPUI-upstream issues, PlainUI
tracks them in `GPUI_CAPABILITIES.md` (maintainer-local) rather than
carrying local forks.
