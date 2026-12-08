# Routing & Persistence

Headless navigation and storage (`plainui::routing`,
`plainui::persistence`) designed to compose with signals and
the component layer. Runtime behaviour is owner-verified in
the Showcase **Routing & Persistence** page.

## Routing

```rust
let router = Router::new("/");
router.add_guard(|_from, to| to != "/admin"); // all guards must allow

router.navigate("/users/42?tab=posts", cx)?;
let matched = router.match_current("/users/:id");
// matched.param("id") == Some("42"), matched.query_value("tab") == Some("posts")

router.back(cx);
router.forward(cx);
router.replace("/users/7", cx)?;
```

- Patterns: literal segments, `:param` captures, trailing `*`
  wildcard (captures the rest, possibly empty). Query strings
  parse in order with `%XX` decoding (`+` = space in query
  values only). `match_route(pattern, path)` is also a free
  function for pure matching (tests, link interception).
- `Router` owns a back/forward history stack (navigate
  truncates forward entries) and publishes the current path as
  a `Signal<String>` (`current_signal()`): bind views with
  `bind_view`, derive view-models with `derive`, persist with
  `persist_router`.
- Guards run on navigate/replace only (history traversal is
  always allowed — entries in the stack were admitted when
  pushed). Rejection is `RouteError::GuardRejected { from, to }`.
- This is an in-app navigation model, not a window manager:
  multiple windows each own a `Router`; the Application Shell
  page documents composing them.

## Persistence

```rust
let store: Rc<dyn PersistStore> = Rc::new(MemoryStore::new());
// or: Rc::new(FileStore::new("app-data"))
let binding = persist_signal(
    &signal, store, "counter", cx,
    |value: &i32| value.to_string(),
    |raw: &str| raw.parse().ok(),
);
// binding.last_error() -> Option<String> (last save failure)
```

- `PersistStore` is a string key/value contract:
  `MemoryStore` (shared-clear state) and `FileStore`
  (one file per key under a root directory, atomic
  temp-file + rename writes; keys restricted to
  `[A-Za-z0-9._-]`, no separators or `..`).
- `persist_signal` loads the stored value at bind time (when
  it parses) and saves on every committed change. Dropping
  the returned `PersistBinding` unbinds. Save errors are
  retained on the binding, never panicked or swallowed.
- `persist_router(&router, store, key, cx)` loads the stored
  path through `Router::replace` (guards apply) and then
  saves every navigation.
- Typed values without serde: `save_typed`/`load_typed` with
  explicit codec closures. With the `toml-config` feature,
  `save_toml`/`load_toml` serialize any
  `Serialize`/`Deserialize` type as TOML.
- `FileStore::load` is best-effort (`None` on unreadable
  files); `load_result` exposes the fallible form.
