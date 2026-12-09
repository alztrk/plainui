# Developer Experience & DevTools

Diagnostics, bounded perf sampling and inspectors over the
shared registries (`plainui::devtools`). Everything reads at
call/render time — no background work, timers or polling.
Runtime behaviour is owner-verified in the Showcase
**DevTools** page and `cargo run --example devtools`.

## Diagnostics

```rust
for line in diagnostics_lines(window) {
    println!("{line}");
}
```

One snapshot aggregates: platform facts (OS/arch, reduced
motion, high contrast), renderer capabilities for the
window's renderer (fx/backdrop/blur/filter/shader/blend/
transform), estimated resource usage (gradient cache, shader
textures, fx target bytes — explicitly estimates), registry
counts (metadata components, accessibility nodes) and recent
perf samples.

`DiagnosticsPanel` renders the same facts as an in-app panel
(window-less facts + tree summary when given a `WindowId`).

## Perf sampling

```rust
measure("my.sort-10k", || data.sort_unstable());
let samples = perf_samples(); // Vec<PerfSample { name, micros }>, max 128
clear_perf_samples();
```

Wall-clock durations of the wrapped closure on this machine,
in a bounded ring (oldest evicted). Samples are per-call
durations for the named operation — never frame-rate, memory
or cross-machine claims. Wire it around suspect work in dev
builds; the panel shows the last samples.

## Inspectors

- `AccessibilityTreeView`: live semantic tree for a window
  (path-depth indentation, focused markers, bounded rows with
  a "+N more" remainder note).
- `tree_summary(window_id)` / `tree_node_count(window_id)`:
  per-role node counts for panels and tests.
- `metadata_lines()`: one line per registered component
  (name, role, flags, docs anchor, headless behaviour) — the
  same registry Showcase, docs generation and future Studio
  tooling consume.

## Honest limits

- Resource bytes are estimates from cache/counter state, not
  driver-measured VRAM.
- Perf samples measure closures you wrap — there is no global
  frame profiler (GPUI owns the frame loop).
- Inspectors read snapshots at render; live-refresh comes from
  the host view's ordinary notify cycle (bind signals/views as
  usual).
