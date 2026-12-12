# gpui_platform_apple — PlainUI vendoring notes

Upstream snapshot: `gpui_platform_apple 0.3.0` from crates.io
(Apache-2.0, see `LICENSE-APACHE`), vendored the same way as
`gpui_platform_windows` so the `[patch.crates-io]` graph keeps exactly
one `gpui` (the vendored, patched core in `../gpui`).

## PlainUI patch

One patch on top of the pristine snapshot, in `src/metal_renderer.rs`
(draw loop): the vendored `gpui` core adds `PrimitiveBatch::FxQuads`,
`GradientQuads` and `CustomQuads` variants that upstream's exhaustive
match does not cover. The added arms skip those batches — fx/gradient/
custom-shader rendering is capability-reported unavailable on Metal —
mirroring how the D3D11 renderer skips `NativeViews`.

Everything else is upstream 0.3.0 unchanged.
