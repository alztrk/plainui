# Dependency Policy (permanent)

PlainUI keeps exactly one UI backend (vendored GPUI 0.2.2) and a
minimal dependency surface. Every new dependency must be justified
**before** it lands, in this order of preference:

1. Rust standard library.
2. Existing GPUI APIs (or a minimal vendored GPUI patch — see
   `vendor/gpui/README-PLAINUI.md`).
3. Existing PlainUI engines (rendering, motion, effects, config).
4. Dependencies already in the tree.
5. A small, safe, local implementation.
6. A new dependency — only with a written justification covering:
   purpose, license, alternatives considered, direct + transitive
   cost (crates, compile time, binary size), and feature-gating so
   unused capability costs nothing.

Current direct dependencies of `crates/plainui`: `gpui` (vendored),
`unicode-segmentation` (text shaping helpers), and — behind the
default `toml-config` feature — `toml` + `serde` for `plainui.toml`.
Icon packs add **no** dependencies: assets are generated blobs +
static indexes produced by `scripts/generate_icon_packs.py`
(no Node/npm tooling at build or runtime).

Optional/heavy capabilities belong behind Cargo features
(`toml-config`, icon packs). Windows is the primary target; Linux/
macOS backends are deferred without adding platform-abstraction
dependencies now.

Vendor patches to GPUI are preferred over new crates when the gap
is in GPUI itself; each lands as its own `gpui-patch:` commit with
upgrade notes in `GPUI_CAPABILITIES.md`.
