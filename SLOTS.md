# Slot Factory API

`Slot` (`plainui::slots`) is PlainUI's one content-slot type. The
crucial distinction it preserves: **one-shot elements** vs
**reproducible content** (factories/views rebuilt fresh each frame).

## Kinds

| Kind | Constructor | Semantics |
| --- | --- | --- |
| `Element(AnyElement)` | `Slot::element(el)` | one-shot; consumed by `resolve` (becomes `Empty`). Resolve at most once per build. |
| `View(AnyView)` | `Slot::view(entity)` / `From<Entity<V>>` | entity rendered fresh per frame; reusable. |
| `Factory` | `Slot::factory(|theme| …)` | theme-aware; new element per resolve. |
| `ContextFactory` | `Slot::context_factory(|ctx| …)` | overlay layer context (close/open/menu actions) for Dialog/Popover/Menu content. |
| `Empty` | `Slot::empty()` (default) | no content; owners skip rendering. |

Closures and views are runtime values and never enter const configs
(const configs carry only static choices like placements/effects).
Owners resolve slots under their own theme/config scope
(`slot.resolve(&theme)` / `slot.resolve_ctx(&ctx)`), so scoped theme,
motion (`AnimatedView`), effects, and accessibility wrappers compose
exactly as for direct elements.

## Slot coverage

| Component | Slots |
| --- | --- |
| Button family | leading/trailing icons (`Button::leading/trailing`), loading indicator, custom content |
| Card | header, body (`child`), footer |
| Avatar | content (replaces initials) |
| Input/Textarea | leading/trailing slot views (entities) |
| Select | leading/trailing slots |
| Checkbox/Switch/RadioButton | label text, leading/trailing slots |
| Tabs | tab entries (id+label), panel |
| Popover | trigger, content, header, footer |
| Dialog/AlertDialog | header, body, footer, actions (+ built-in close button) |
| Drawer/Sheet | header, body, footer (+ close button) |
| HoverCard | trigger, rich content |
| DropdownMenu/ContextMenu | trigger; per-item icon slot |
| Toast | action (label+handler in data), icon glyph by variant |

Simple content never needs a factory: `.content(Label::new("…"))`
just works. Factories are for stateful/theme-reactive/dynamic
content (e.g. content that reads a live value each frame).
