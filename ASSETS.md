# Assets, Fonts & i18n

Asset sources (`plainui::assets`), font registration/stacks
(`plainui::fonts`) and locales/string tables
(`plainui::i18n`). Runtime behaviour is owner-verified in the
Showcase **Assets, Fonts & i18n** page.

## Asset sources

All implement GPUI's `AssetSource` (`load`/`list`) and compose
with `Application::with_assets`:

- `EmbeddedAssets::new(vec![("ui/icon.svg", include_bytes!("icon.svg"))])`
  — compile-time byte pairs, borrowed loads.
- `MemoryAssets` — shared, runtime-filled map
  (`insert`/`remove`).
- `DirectoryAssets::new(root)` — files under a root directory
  with traversal protection: only relative `Normal`/`CurDir`
  paths, canonicalized files must stay inside the
  canonicalized root; misses read as `None`.
- `ChainedAssets::new(vec![arc(source_a), arc(source_b)])` —
  first hit wins on `load` (per-source errors are misses in
  multi-source chains; single-source delegates its `Result`),
  `list` merges/dedupes/sorts. Append fallbacks with
  `.fallback(source)`.

## Fonts

```rust
register_font_bytes(window, include_bytes!("Inter-Regular.otf"))?;
register_fonts(window, vec![std::fs::read("ExtraBold.otf")?])?;

let mut style = gpui::TextStyle::default();
FontStack::from_typography(&theme.tokens.typography).apply(&mut style);
available_font_families(window); // discovered families
has_font_family(window, "Inter"); // case-insensitive
```

GPUI 0.2.2 has no font-file discovery — walk directories in
app code and pass bytes to `register_fonts`. `FontStack`
(family + ordered fallbacks) applies onto any `TextStyle` and
derives from theme typography tokens.

## i18n

```rust
let mut table = StringTable::new(Locale::language_only("en"));
table.extend(&Locale::language_only("en"),
    [("hello", "Hello"), ("items_one", "{count} item"), ("items_other", "{count} items")]);
table.extend(&Locale::language_only("tr"),
    [("hello", "Merhaba"), ("items_one", "{count} öğe"), ("items_other", "{count} öğe")]);

let translator = Translator::new_default(table);
translator.set_locale(&Locale::parse("tr-TR").unwrap(), cx);
translator.t("hello");                                   // fallback chain resolves
translator.tf("welcome", &[("name", "Ada".into())]);     // {placeholder} interpolation
translator.tp("items", 5, &[("count", "5".into())]);      // plural key convention
format_number(&locale, 1_234_567.89);                    // locale grouping
```

- Fallback: `lang-Script-REGION → lang-Script → lang-REGION →
  lang → default locale chain → the key itself`.
- `Translator` holds the current locale as a reactive signal:
  `locale_signal().bind_view(weak)` repaints bound views on
  switch; `t`/`tf`/`tp` read current state at render.
- Plurals are the `_one`/`_other` key convention (count == 1);
  this is a small dependency-free subset, not full ICU —
  complex plural rules (Slavic counts, gender, cases) belong in
  app code selecting keys before `tf`.
- `format_number`: `en` → `1,234,567.89`; `de`/`tr` →
  `1.234.567,89`; `fr` → `1 234 567,89`; others use `en` style.
  Scientific notation passes through unchanged.
