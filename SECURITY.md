# Security policy

## Reporting a vulnerability

Please report security vulnerabilities privately through GitHub's
**Report a vulnerability** feature (Security → Advisories) on this
repository. Do not open a public issue for a security problem.

## Supported versions

PlainUI 1.0 is API-stabilized in this repository but not yet published
to crates.io, and GPUI is pinned exactly. Security fixes land on
`main`; there are no supported release branches yet.

## Scope notes

- PlainUI is a native Rust UI library: no network access, no
  telemetry and no native code loading of its own. Applications built
  on it own their network and update behaviour.
- `unsafe` code is denied workspace-wide; any exception requires a
  narrow, written justification in the change itself.
- Icon packs under `crates/plainui/assets/` are pinned upstream
  snapshots with their own licences (see
  `docs/app-platform/THIRD_PARTY_ICONS.md`); report upstream asset
  issues to the respective upstream project as well.
- Vendored GPUI (`vendor/`) is Apache-2.0 upstream code with
  PlainUI-local patches; report GPUI-upstream issues upstream and
  patch-only issues here.
