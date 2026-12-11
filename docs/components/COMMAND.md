# Command & Interaction Engine

Named commands with one dispatch path for clicks, keyboard,
programmatic calls and semantic invocation
(`plainui::command`).

## Registering commands

```rust
register_command(
    Command::new("demo.increment", "Increment counter")
        .category("Demo")
        .keybinding("ctrl-i"),
    |_window, _cx| { /* act */ },
);

install_global_listener(cx);          // once, at app init
global_registry().bind_keys(cx);      // returns skipped bad specs
```

- `CommandRegistry` is a cheap `Rc` share; the free functions
  (`register_command`/`dispatch_command`/`global_registry`) use
  a lazily-created global instance. Prefer an owned registry in
  tests and scoped apps.
- Registration is upsert: re-registering an id replaces its
  metadata + handler (runtime enablement resets to the new
  default).
- `dispatch(id, window, cx)` returns typed errors:
  `UnknownCommand`, `Disabled`, or the handler's own
  `HandlerFailed` — never panics.
- `set_enabled(id, bool)` is runtime state (e.g. commands that
  only make sense with a selection); `is_enabled` folds the
  override over the registered default.

## Keybindings

Every command binds the single payload action
`InvokePlainUiCommand { id }` (GPUI derive, `no_json` — ids are
not a keymap-file format), so any number of dynamic commands
share one action type. `bind_keys` validates keystroke specs
(`gpui::Keystroke::parse` per token) and returns skipped specs
instead of panicking. GPUI 0.3.0 has no keybinding-removal API:
bind once after registration; changing a keybinding means
rebinding (later bindings are found first by the keymap).

Elements can also listen directly:
`.on_action::<InvokePlainUiCommand>(listener)`.

## Buttons & semantic invocation

`command_button(&registry, id, element_id)` builds a `Button`
that dispatches on click and through the Semantic Action Engine
(`Invoke`/`Custom` → dispatch; `Disabled`/`NotRegistered` map
to the matching `ActionError`). Element ids must be unique
among siblings. Unknown/disabled commands render disabled; the
effective keybinding (config override wins) shows in the tooltip.

## Palette queries

`registry.query(text)` fuzzy-matches (case-insensitive
subsequence) against title, id and category, ranked
prefix > word-boundary > subsequence. Empty query lists all
commands sorted by (category, title). Palette *UI* is a recipe
(search input + query + buttons — see the Showcase Command
page), keeping the engine headless.

## TOML overrides

`[commands.<id>]` tables override registered metadata
(`title`/`enabled`/`keybinding`); ids may contain dots
(`[commands."demo.increment"]` or nested `[commands.demo]`
tables both flatten to the same key — the parser strips known
field suffixes). Overrides apply at registration against the
active config; `registry.apply_overrides(&config)` applies a
whole config explicitly and returns unknown ids (sorted) so
callers can surface typos. Handlers always stay in Rust code.
