# Native Pointer Capture Engine

General-purpose pointer-capture ownership for drag interactions —
drawer drag/resize, slider and scrollbar drags today; drag-and-drop,
canvas and docking compositions tomorrow.

## Model

GPUI's Windows platform already captures the mouse on every
mouse-down (so moves outside the window keep arriving), but it had
no ownership or loss signalling. The vendored patch adds:

- `Window::request_pointer_capture()` / `release_pointer_capture()`
  (Windows `SetCapture`/`ReleaseCapture`; no-op elsewhere today).
- `WM_CAPTURECHANGED` handling: *expected* releases (normal
  mouse-up, explicit release) are swallowed via an armed flag;
  unexpected loss (capture stolen, window deactivated/destroyed)
  dispatches `PlatformInput::PointerCaptureLost`, which also ends
  any active GPUI drag session.

On top of that, PlainUI's `pointer_capture` module tracks one owner
per window:

```rust
let acquired = plainui::pointer_capture::acquire(
    window,
    "my-drag",
    |window, cx| { /* cleanup: clear drag state */ },
);
plainui::pointer_capture::release(window, "my-drag");          // normal end
plainui::pointer_capture::cancel(window, cx, "my-drag");       // Escape etc.
```

Guarantees:

- Exactly one owner holds capture per window; competing acquires fail.
- The lost closure runs exactly once on unexpected loss or cancel;
  normal release never calls it.
- Window destruction/deactivation mid-drag cannot stick drag state:
  loss routes through the same cleanup path.
- Coordinates stay in GPUI's normal pipeline (window-logical,
  DPI-scaled by the platform layer, possibly outside the viewport);
  transformed components keep localizing via their paint transforms.

## Integrated components

- **Overlay edge panels (Drawer/Sheet)**: drag-to-dismiss and
  inner-edge resize acquire on drag start; Escape during a drag
  cancels the drag (and releases) instead of dismissing the panel;
  loss snaps the panel back (offset reset, resize size kept).
- **Slider**: GPUI drag session owns move routing; the engine
  tracks ownership and GPUI ends the session on capture loss.
- **Scrollbar thumb**: same GPUI-session integration.

`Split` has no drag/resize behaviour, so there is nothing to
capture there yet (noted honestly rather than faked).

## Platform limits

Windows is the implemented backend. Other platforms keep GPUI's
default behaviour (no explicit capture API yet); the PlainUI
engine's bookkeeping still applies, but `request_pointer_capture`
is a no-op there today.
