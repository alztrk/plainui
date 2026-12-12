# Third-Party Icon Attribution & Provenance

PlainUI's own license is MIT (`LICENSE`). Optional icon packs are
third-party works redistributed under their own licenses below;
their texts are preserved verbatim in
`crates/plainui/assets/licenses/<pack>.txt` (plus `fluent-notice.txt`
for Fluent's third-party notices). Inclusion is feature-gated:
disabling a pack's feature excludes its assets and notices from
the binary (the license files remain in the repository).

| Pack | Upstream | Pinned commit | License | Icons (all styles) | Blob bytes |
| --- | --- | --- | --- | --- | --- |
| Lucide | https://github.com/lucide-icons/lucide | `e284334dbe0a2d4ec1d6656f829b9c86355b9d8a` | ISC | 2181 | 916941 |
| Tabler | https://github.com/tabler/tabler-icons | `bad6a483b1a7293061f2c9990fb4d5feb95025f2` | MIT | 6916 | 4269214 |
| Phosphor | https://github.com/phosphor-icons/core | `2b75f3ad12b420c9504ef05df8d2564a28f8500e` | MIT | 9072 | 4767507 |
| Fluent | https://github.com/microsoft/fluentui-system-icons | `01621fd8adfdf16355d997c5bb144d00a9fc6ce8` | MIT (+ NOTICE) | 4998 | 6736161 |
| Heroicons | https://github.com/tailwindlabs/heroicons | `616b7a4dbbf3d011760af8066262cd5c6b3868f3` | MIT | 972 | 535785 |
| Material Symbols | https://github.com/google/material-design-icons | `10ecc14790612ca8fd164e3f4ffe9c16fc50d5b7` | Apache-2.0 | 12471 | 6642324 |
| Iconoir | https://github.com/iconoir-icons/iconoir | `39834e3f193bc0cca2c36bebb6a650471977433d` | MIT | 1671 | 1343063 |
| Bootstrap | https://github.com/twbs/icons | `6cfbca3118744b2f112eec7620aaf6fd0ec11465` | MIT | 2078 | 1245329 |
| Radix | https://github.com/radix-ui/icons | `112af91ad275a63c3a29b0da2588342af74ef9bf` | MIT | 347 | 416254 |

Machine-readable copy: `crates/plainui/assets/icons/manifest.json`.

## Selection notes (documented deviations)

- **Fluent**: 24px regular/filled assets only across sizes
  (upstream ships many sizes; SVG scales, so one size per style
  keeps the blob bounded without losing styles).
- **Material Symbols**: static `wght400/grad0/fill0/24px` variants
  in outlined/rounded/sharp only. Variable-font axes (weight,
  fill, grade, optical size) are font capabilities, not static
  SVG styles, and are not represented as fake styles.
- **Heroicons**: `optimized/` 24 outline, 24 solid, 20 solid.
  The 16px solid family is not included.
- **Radix**: assets taken from the upstream `radix-icons.zip`
  distribution in the pinned tree.

## Maintainer update workflow

1. Update the pinned checkout:
   `git -C <upstream> fetch && git checkout <new-commit>` with a
   sparse checkout limited to the asset directories recorded in the
   manifest (`crates/plainui/assets/icons/manifest.json`).
2. Re-verify the license file at the new commit (diff it; record
   changes here and in the manifest).
3. Regenerate the affected pack snapshot (blob + index module) from
   the updated checkout with the maintainer-local generator; it is
   kept outside this public repository and is not shipped.
4. Verify semantic-mapping names still resolve
   (`pack_semantic_icon` in `crates/plainui/src/icons/lookup.rs` falls
   back to core when a name disappears — fix the table if so).
5. `cargo check` with the pack feature, no-default-features, and
   `icons-all`; commit blobs + index modules + manifest + license
   texts together.
