# Stacking & Z-Index

GPUI 0.3.0 has no z-index: paint order is tree paint order. PlainUI
adds a real stacking level on top of the vendored GPUI (see the
patch inventory in `vendor/gpui/README-PLAINUI.md`):

- `Style::z_index` exists in the vendored GPUI style model
  (`gpui::Style::z_index`, refinable), recorded per layout node
  during `request_layout` (`Window::z_index_for_layout`).
- `Div` prepaint/paint and PlainUI's responsive `Flex`/`Grid`
  elements iterate children in stable ascending z order (auto =
  0 = source order). Because hitboxes are inserted during
  prepaint and primitives during paint, **paint order, hit-test
  order, and hover all agree** — the topmost painted element is
  the pointer target, including for transformed/clipped subtrees
  (transformed hit-testing is unchanged and composes).
- Layout is never affected by z (sizes/positions identical);
  only sibling paint/prepaint iteration order changes. The
  zero-cost path (all siblings auto) keeps exact source order.

## Ordering model

Within one parent (one stacking context, below):

1. Negative levels, ascending (most negative first = furthest back).
2. Auto/0 in source order.
3. Positive levels, ascending.

Ties keep source order (stable): later siblings paint above
earlier ones at equal z, exactly like tree order. `Flex`'s
`child_ordered` composes underneath z: at equal z, order decides.

## Stacking contexts

Sorting is **sibling-local**, which gives context isolation for
free: a child's z can never escape its parent's paint sequence.
Contexts are formed by:

- the window root,
- every parent element (its children sort among themselves),
- positioned elements (`relative`/`absolute`/`fixed`/`sticky`),
- elements with opacity < 1 or a transform/effect capture
  (their subtree composites as one unit in the existing ordered
  GPU compositing; z only reorders siblings *inside* the unit).

Negative-z children follow CSS painting within their parent:
they paint after the parent's box shadows and **before the
parent's own background** (vendored split-phase paint,
`gpui-patch:` — `Style::paint_split` /
`Interactivity::paint_split`), but inside the parent's opacity,
content-mask, and text-style contexts, and below auto/positive
siblings. Hit-testing agrees: the parent's hitbox (recorded at
the parent's own stacking level) is above negative children on
overlap, matching the paint order. In PlainUI's custom
`Flex`/`Grid` elements, which paint no background of their own,
negative children simply paint first among siblings.

## Focus & accessibility order (independent)

Prepaint always runs in structural (source) order — z never
reorders it. Focus registration (tab stops) and accessibility
registration (PlainUI's semantic tree registers in prepaint)
therefore keep structural order regardless of z-index, focus
never jumps when stacking changes, and UIA runtime ids are
stable. Paint order is z-sorted; hit-test order is z-sorted at
frame finish (stable sort of pre-deferred hitboxes by recorded
z), so pointer targeting matches what's painted on top while
keyboard/accessibility traversal stays structural. Modal
scopes/focus traps operate on focus handles and are unaffected.
(Explicit `order`/dense placement affect *layout* order at
build time and are documented with `child_ordered`.)

## Layer policy

Shared constants — components must not invent private z numbers.
`Style::layer(StackingLayer::…)` / TOML `layer = "popover"`:

| Layer | z | Use |
| --- | --- | --- |
| Content | 0 | normal flow content |
| Raised | 10 | cards, sticky headers |
| Floating | 100 | docks, floating actions, fixed chrome |
| Popover | 200 | anchored popovers |
| Dropdown | 210 | dropdown/context menus |
| Tooltip | 300 | tooltips (above popovers, below modals) |
| ModalBackdrop | 400 | dialog/drawer backdrop |
| Modal | 410 | dialog/drawer content |
| Toast | 500 | notifications |
| Top | 1000 | top-level alerts |

The shared Overlay Engine keeps its own portal/deferred-draw
ordering on top of this (overlays are not reimplemented as
z-indexed content); the layer table is the policy normal content
must respect so it never paints over overlay surfaces by
accident. Negative z is for content-level layering only
(background decorations inside their context — they now paint
behind the parent's background, so a negative-z decoration
behind a card needs a transparent parent background or the
parent itself layered behind the card).

## GPU compositing

Z reordering happens at element iteration, before any primitive
reaches the scene, so fx captures, backdrop blur sampling, custom
shaders, and ordered compositing see subtrees exactly as before —
a backdrop-blur element samples whatever was painted before it in
the (now z-ordered) sequence, which is the correct behaviour.
No scene-level re-sorting is performed; batching is preserved
(the sort is a small stable index sort per parent, skipped
entirely when all children are auto).
