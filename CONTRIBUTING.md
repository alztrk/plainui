# Contributing to PlainUI

PlainUI **1.0 is API-stabilized** (see the status section in
`README.md`): the design system, components, layout/responsive
engines, motion/effects/accessibility engines, overlays and the
showcase all ship in the single `plainui` crate. Contributions should
respect the scope rules in `AGENTS.md` (the same rules written for AI
agents). Internal architecture, policy, research and roadmap documents
referenced by basename in this file are kept locally by the project
owner and are not part of this public repository; the public
documentation is `README.md` and the guides under `docs/`.

Original work only: PlainUI is inspired by Tailwind CSS, shadcn/ui, and
modern animation libraries, but code, colour palettes, themes, and APIs
must be original contributions to this project. Do not copy code or
design assets from other UI libraries.

## Prerequisites

- Stable Rust. The GPUI 0.3.0 migration is verified with **rustc 1.100.1**; the workspace
  declares `rust-version = "1.100"` (edition 2024). Do not lower the MSRV
  without CI evidence across the claimed range.
- Windows is the primary development platform. macOS/Linux contributions
  are welcome, but their CI jobs are best-effort until native
  dependencies are verified (see `GPUI_CAPABILITIES.md` §12).
- Git.

## Setup

```sh
git clone https://github.com/alztrk/plainui.git
cd plainui
cargo test
```

The build uses the committed `Cargo.lock`; use `--locked` in CI-style
invocations so resolution failures surface immediately instead of silently
regenerating the graph.

## Required checks

Run all of these before opening a change. CI runs the same commands.

```sh
cargo fmt --all --check
cargo clippy --locked --all-targets --all-features
cargo check --locked --all-targets
cargo test --locked
```

Formatting is `rustfmt.toml`; lint policy lives in the workspace manifest
(`[workspace.lints]`). Notable rules: `unsafe_code` is denied,
`dbg_macro`/`todo` are denied, Clippy pedantic is on. Clippy currently
runs advisory in CI (no `-D warnings`) while a pedantic-warning backlog
is cleared; do not add new warnings. Fix warnings in the code; do not
sprinkle `#[allow(...)]` without a comment explaining why the lint is
wrong here.

### Local toolchain trouble: `sccache`

If your machine configures `sccache` (or another compiler wrapper) in
`~/.cargo/config.toml` and compilations fail *inside the wrapper* with no
compiler diagnostics, disable the wrapper **for that invocation only** —
never commit a per-project wrapper override:

```sh
# pwsh (Windows)          # bash/sh (macOS/Linux)
$env:RUSTC_WRAPPER = ""   RUSTC_WRAPPER="" cargo test
```

## Working within the phase

- **No placeholder code.** Do not add empty modules, stub APIs, dummy
  components, or “coming soon” stubs. A module appears together with its
  working implementation and tests. (Phase 0's planned module map in
  `ARCHITECTURE.md` is documentation, not scaffolding.)
- **GPUI pin discipline.** GPUI is pinned exactly (`=0.3.0`, vendored) because it is
  pre-1.0. Bumping it requires: updating `GPUI_CAPABILITIES.md` with the
  new source evidence, re-running every check above, and a commit message
  explaining what changed in GPUI that PlainUI depends on. Never float
  GPUI as `"*"` or a bare caret in this workspace.
- **Reuse GPUI.** Before writing a subsystem, check
  `GPUI_CAPABILITIES.md`: layout (Taffy), text shaping, cursor kinds,
  clipboard, IME protocol, action/keymap dispatch, and event propagation
  already exist. Build on them; do not fork GPUI or reimplement them.
- **No new dependencies by default.** The library's only dependency is
  GPUI itself (the showcase depends only on `plainui`). Propose additions
  with a justification against the three bars in `ARCHITECTURE.md` §5.
- **Performance and idle behaviour** are review criteria: no render-path
  allocation/cloning without justification, no timers or frame requests
  at idle, no `unsafe` without a narrow written justification.
- **Documentation with code.** Behaviour changes update the relevant doc
  (`ARCHITECTURE.md`, `ROADMAP.md`, `GPUI_CAPABILITIES.md`, this file) in
  the same change. Claims about platform support must say *verified* or
  *unverified*.

## Commits and pull requests

- Branch from `main`; keep changes logically scoped (foundation, research,
  or a single subsystem slice).
- Commit messages should say what changed and why, especially for
  dependency pins, lint policy, and CI changes.
- PR description: what changed, per-platform verification status, and the
  exact check commands you ran with their results.
- Do not create remotes, releases, or a crates.io publication as part of
  a contribution without explicit owner approval. The project licence is
  MIT (selected by the owner; see `LICENSE`); do not change it without
  explicit owner approval.

## Reporting bugs

Include: OS and Rust version, GPUI version (from `Cargo.lock`), whether
`sccache`/wrapper overrides were involved, a minimal reproduction, and
the full command output of the failing check. For GPUI-upstream issues,
PlainUI tracks them in `GPUI_CAPABILITIES.md` rather than carrying local
forks.
