# Recipe: Node Editor

Draggable nodes on a stage with canvas-drawn edges between node
centers. Built only from public API: absolutely-positioned node
divs, a `CanvasView` underlay for edges, and stage-level mouse
tracking. Live reference: Showcase Recipes page ("Recipe: Node
Editor").

```rust
use plainui::gpui::{div, prelude::*, px, MouseButton};
use plainui::prelude::*;

// State owned by the view:
struct Editor {
    nodes: Rc<RefCell<Vec<(f32, f32, String)>>>,      // (x, y, label)
    drag: Rc<RefCell<Option<(usize, f32, f32)>>>,     // (index, grab dx, dy)
}

fn stage(&self, cx: &mut Context<Self>) -> impl IntoElement {
    let weak = cx.entity().downgrade();
    let drag = self.drag.clone();
    let mut stage = div().relative().w(px(560.0)).h(px(300.0))
        .on_mouse_move(move |event, _w, app| {
            if let Some((ix, dx, dy)) = *drag.borrow() {
                let _ = weak.update(app, |this, cx| {
                    if let Some(node) = this.nodes.borrow_mut().get_mut(ix) {
                        node.0 = (f32::from(event.position.x) - dx).clamp(0.0, 450.0);
                        node.1 = (f32::from(event.position.y) - dy).clamp(0.0, 256.0);
                    }
                    cx.notify();
                });
            }
        })
        .on_mouse_up(MouseButton::Left, move |_, _, app| {
            let _ = weak.update(app, |this, cx| {
                *this.drag.borrow_mut() = None;
                cx.notify();
            });
        });
    // Edges: CanvasView underlay painting center-to-center lines.
    stage = stage.child(div().absolute().inset_0().child(
        CanvasView::new().height(300.0).paint(move |painter, _bounds, _cx| {
            painter.line(Vec2::new(px(a.0), px(a.1)), Vec2::new(px(b.0), px(b.1)), 2.0, color);
        }),
    ));
    stage
}
```

Notes:

- Node divs are absolutely positioned at `(x, y)`; edges read node
  centers (`x + width/2`, `y + height/2`) at render time.
- This recipe uses stage-level mouse tracking over public events.
  Multi-target Pointer Capture drag sessions (one per node, with
  capture-loss cleanup) are future core work — see
  `POINTER_CAPTURE.md`; the recipe does not fake them.
- Accessibility: nodes are plain divs in the demo; real editors
  should give nodes focus handles + arrow-key movement (the
  keyboard pattern from the Slider page) and role/name semantics.
