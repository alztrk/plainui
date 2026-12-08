# Drag & Drop Engine

Typed drag sources and drop targets (`plainui::dragdrop`) on
GPUI's native drag sessions and the Pointer Capture Engine.
Runtime behaviour is owner-verified in the Showcase
**Drag & Drop** page.

## Model

GPUI owns the session: drag begins after a movement threshold,
the ghost view follows the cursor, `on_drag_move` fires inside
and outside the source, `can_drop` gates targets, and payloads
travel as `Arc<dyn Any>` downcast by type (one active drag per
app). PlainUI adds the coordination layer:

```rust
let session = DragSession::<String>::new(); // payload + hover signals

DragSource::new("chip-apple", "Apple".to_string())
    .session(session.clone())
    .ghost_text()                 // or .ghost_view(entity) / .ghost_fn(..)
    .child(chip)

DropTarget::new("basket", "basket", session.clone())
    .accept(|name| name.starts_with('C'))   // optional predicate
    .theme(theme)
    .child(target_body)
    .on_drop(|payload, _window, _cx| { /* record */ })
```

## Pieces

- **`DragSession<T>`** — reactive `payload` + `hover` signals.
  Sources set `payload` when the session begins; targets set
  `hover` while dragged over (accepted payloads only). Bind the
  owner view with `session.hover.bind_view(weak)` so target
  highlights repaint. `clear(cx)` resets both (done for you on
  drop); `cancel_drag(&session, window, cx)` stops the GPUI
  session (Escape-style) and clears.
- **`DragSource<T>`** — wraps a child element; pointer capture
  is acquired on mouse-down and released on mouse-up through
  the shared Pointer Capture Engine (lost-capture cleanup
  included). Ghosts: default invisible, `ghost_text()` for
  `Display` payloads, `ghost_view(entity)` /
  `ghost_fn(closure)` for rich ghosts. `on_drag_start` fires
  when the session truly begins.
- **`DropTarget<T>`** — `can_drop` combines payload type with
  the optional `accept` predicate; hover highlight resolves
  from the session signal against its `target_key` (theme
  `Muted` background). `on_drop` fires only for accepted
  payloads, then clears the session.

## Limits (honest)

- GPUI drag sessions are pointer-driven; there is no keyboard
  drag equivalent in GPUI 0.2.2. Equivalent outcomes belong in
  commands/semantic actions (recipes), not a parallel keyboard
  drag state machine.
- Payloads are cloned into the session (`T: Clone`); sources
  copy on drag — the source element itself never moves.
- One active drag per app (GPUI), so concurrent multi-touch
  style drags are out of scope by platform design.
