# PlainUI Studio Roadmap (separate future project)

PlainUI Studio is a **separate future project** — a native visual
UI design tool built *with* PlainUI. It is not part of the library
crate and is not implemented in the current package.

Planned scope: visual UI editor with component palette, layer
tree, drag & drop (on the Pointer Capture Engine), layout/style/
property/theme/animation/effects/glass editors, responsive and
native preview, reusable components, asset management, project
persistence over a Shared UI Document Model, and code generation.

Export modes (planned contracts):

1. **PlainUI Export** — Rust code using the public PlainUI API.
2. **Pure GPUI Export** — GPUI-only Rust code where the feature set
   allows; unsupported capabilities are reported in a compatibility
   report, never silently dropped.
3. **Extended GPUI Export** — GPUI plus the vendored patch set and
   standalone helpers PlainUI relies on.

Round-tripping arbitrary Rust is explicitly *not* promised: import
supports a declarative subset; custom Rust code is preserved by
contract, with the boundary documented. The Component Metadata &
Reflection registry (Developer Experience phase) is a prerequisite
shared with Showcase/Pages.
