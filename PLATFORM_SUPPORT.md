# Platform Support

Status is reported honestly per backend: **verified** = compiled
and exercised on that platform by the owner; **compile-verified** =
`cargo check` passes here (Windows host); **source-reviewed** =
code inspected, not compiled in this environment.

| Area | Windows (DirectX) | Linux (Blade/Wayland/X11) | macOS (Metal) |
| --- | --- | --- | --- |
| Core components/layout/motion | compile-verified; runtime owner-verified incrementally | source-reviewed (not compiled here — no Linux toolchain in the dev environment) | source-reviewed only |
| fx blur/filters/transforms | compile-verified (HLSL via `fxc.exe` at build) | source-reviewed (WGSL appended by patch; not compile-verified) | **Absent** — `fx_supported() == false`, skipped + reported |
| Procedural gradients | compile-verified | source-reviewed | texture fallback path |
| Custom shaders | compile-verified (runtime HLSL compile; runtime behaviour owner-verified) | Absent (capability-gated) | Absent |
| Transformed hit-testing | compile-verified (vendor patch) | source-reviewed (shared `Window` code) | shared `Window` code, renderer absent pieces gated |
| Accessibility (metadata/tree) | implemented (all platforms share the model) | implemented (model) | implemented (model) |
| Screen-reader bridge | compile-verified — UIA fragment provider + Invoke/Toggle/SelectionItem/ExpandCollapse/Value/RangeValue patterns (no UIA events; runtime owner-to-verify) | `MetadataOnly` (AT-SPI future) | `MetadataOnly` (future) |
| Reduced motion | native query implemented | env/config fallback | env/config fallback |
| High contrast | native query implemented | `None` (unknown) | `None` (unknown) |

Toolchain baseline: **rustc 1.95.0**, GPUI `=0.2.2` vendored at
`vendor/gpui` with minimal, separately-committed PlainUI patches
(grid templates; fx capture/composite + ordered compositing;
transformed hit-testing; procedural gradients + blur quality +
inner effects; structural generated element ids; input-modality
tracking; `FocusHandle::focus_id`; custom shaders; Windows UI
Automation provider; IME composition-position refresh). Upstream
licences preserved (`vendor/gpui/LICENSE-APACHE`,
`LICENSE-MIT`).

## GPUI dependency model (important)

PlainUI is consumed as a Cargo dependency and re-exports its GPUI
as `plainui::gpui`. The workspace pins
`gpui = { version = "=0.2.2", path = "vendor/gpui" }` so downstream
projects in this repository get the patched GPUI with the **same
crate identity**. Do **not** add a second `gpui` dependency from
crates.io to the same graph: two GPUI versions will produce type
mismatches (`plainui::gpui::Window` ≠ your `gpui::Window`). Always
name GPUI types through `plainui::gpui` (or `plainui::prelude::*`).

Publishing consequence (unchanged owner decision): crates.io
publication requires publishing the vendored GPUI as a fork crate
or switching to a git dependency; absolute local paths are never
used by the library itself. No git dependency is declared today.

## Backend notes

- **Windows first**: primary development/verification platform.
  DirectX 11 renderer, DirectWrite text, Win32 settings queries.
- **Linux/Blade**: fx/gradient WGSL and pipelines exist by patch
  but could not be compile-verified in the Windows dev
  environment (cross-check blocked on the missing Linux C
  toolchain before reaching GPUI code). Treat as
  source-reviewed until a Linux host verifies.
- **macOS/Metal**: fx and custom shaders are capability-gated off;
  gradients use the texture fallback. Metal compile status is
  source-reviewed only (ignore-arms added blind for the new
  primitive batches).
