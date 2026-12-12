# Security policy

## Reporting a vulnerability

Please report security vulnerabilities privately through GitHub's
**Report a vulnerability** feature (Security → Advisories) on this
repository, once the public repository exists. Do not open a public
issue for a security problem.

If private reporting is unavailable for any reason, open a public
issue containing only a minimal, non-sensitive summary (for example,
"potential issue in `<module>` — details available privately") and the
maintainers will follow up with a private channel.

## Supported versions

PlainUI is pre-1.0 in ecosystem terms (GPUI is pinned exactly) and
has not been published to crates.io yet. Security fixes land on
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
