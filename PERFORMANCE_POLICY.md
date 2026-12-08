# Performance & Memory Policy (permanent)

Performance is a design-time criterion for every change, not a
later phase. No measured numbers are claimed without owner-run
measurement; compile-only verification never presents size/timing
as performance proof.

## Rendering & CPU

- Event-driven rendering only: no idle timers, polling, background
  tasks, or per-engine render loops. Motion/Effects/Glass ride the
  shared coalesced frame scheduler (`request_frame_coalesced`).
- Dirty tracking over recomputation: accessibility snapshots are
  published only when the tree changed; UIA events are diffed per
  publish (bounded at 256) instead of re-raised.
- No full-surface effects without justification; reuse pooled
  render targets (fx capture/blur are two window-sized textures,
  recreated on resize, never per-frame allocations).
- Wrapper elements must preserve hover/hit-testing/event
  propagation — optimizations must not change paint order or
  behaviour to save work.

## Memory

- Borrowed/static data first (`&'static str` icon indexes, blob
  slices); allocations only at real boundaries (GPUI's own caches).
- Every cache is bounded: gradient LRU (entries + bytes +
  `texture_budget_mb`), shader pipelines (32), shader sources (64),
  user textures/SRVs/samplers (16 each), embedded-SVG registry
  (rendered icons only), semantic-action entries (generation-swept).
- Lazy initialization: icon packs, textures and shader pipelines
  load/compile on first use, never at startup registration.
- Window/component lifecycle cleanup is generation-swept; GPU
  resources die with their window/renderer.

## Dependencies

See `DEPENDENCY_POLICY.md`. In short: stdlib → GPUI → PlainUI
engines → existing deps → small local implementation → justified
new dependency, with direct + transitive cost reported per addition.
