# Typography Engine

PlainUI typography is GPUI's shaping/layout (DirectWrite on
Windows) extended by a minimal vendored patch — there is no
second text engine. Properties flow:

`Style` / `TypographyConfig` / tokens → `TextStyle` (vendored
GPUI) → `TextRun`s → shaped `LineLayout` (cache shared with
GPUI) → paint.

Editable text (`TextInput`, `Textarea`, `SelectableText`) keeps
its own buffer/selection/IME machinery and consumes the same
spacing fields when building runs; whitespace *collapsing* is a
display mode of GPUI text elements and never mutates editable
buffers.

## Letter & word spacing

- `Style::letter_spacing(px)` / `word_spacing(px)` (negative
  allowed), also on `TypographyConfig` and TOML
  `letter_spacing`/`word_spacing` keys.
- Applied during shaping in the vendored line-layout cache:
  glyph positions are shifted cluster-by-cluster (one advance
  per grapheme/shaping cluster — ligatures, combining marks,
  ZWJ emoji sequences stay intact), plus word spacing after
  space clusters. Measurement, wrapping, alignment, caret,
  selection hit-testing (`index_for_x`/`x_for_index`), and IME
  candidate anchoring all read the adjusted positions, so
  visible text and caret never diverge.
- Spacing is part of the shaping cache key (per-run), so
  differently-spaced text never collides. Zero spacing (the
  default everywhere) takes the exact upstream path.

## Whitespace & wrapping

`Style::white_space` / TOML `whitespace`:

| Mode | Collapsing | Wrapping |
| --- | --- | --- |
| `Normal` | space/tab/newline runs → one space, ends trimmed per paragraph | soft (UAX #14-ish opportunities) |
| `NoWrap` | none | none (newlines still break paragraphs) |
| `Pre` | none | none (newlines break) |
| `PreWrap` | none | soft; breaks at spaces (not inside runs) |
| `PreLine` | horizontal runs → one space; newlines kept & break | soft |
| `BreakSpaces` | none | soft + breaks inside space runs |

Collapsing happens in `shape_text` before shaping with run
attribution preserved (a collapsed space takes its first
source run's style). Consequence, documented honestly: for
GPUI `Text`/div text in collapsing modes, selection indices
refer to the collapsed text. PlainUI editable components do
not collapse, so editing indices are always source indices.

`word_break` (`Normal`/`BreakAll`/`KeepAll`/`BreakWord`, TOML
`word_break`): BreakAll offers every glyph as a break
candidate; KeepAll never breaks mid-word unless a single glyph
exceeds the line; BreakWord behaves as Normal with overlong
words broken (the existing fallback).

Overflow: `text_overflow` (clip = hard clip, ellipsis measured
through the same truncation machinery as upstream, grapheme
safe) and `line_clamp` compose with spacing and modes above.
Clamped-away text remains in the accessibility text value;
visual truncation does not delete source text.

## Decorations & shadow

- Underline/strikethrough: `underline(bool)` shorthand plus
  explicit `underline_style(StyleUnderline)` /
  `strikethrough_style(...)` (thickness, theme colour, kind).
  Overline: `overline(StyleUnderline)`.
- Kinds: Solid (GPU underline primitive), Wavy (GPU primitive
  wavy flag), Double (two primitive lines), Dotted/Dashed
  (segmented quads in the text painter — backend-independent).
- `text_shadow(StyleTextShadow)`: crisp offset shadow by
  default; `blur > 0` uses a bounded 9-tap sampled softening
  (no extra render target, no window-sized capture). Shadows
  paint per glyph under their own glyph; a later glyph's shadow
  may paint over earlier text (documented simplification vs.
  CSS's all-shadows-below-all-text).

## Fonts & fallback

- `font_family`, `font_fallbacks(&["Noto Sans", "Segoe UI"…])`:
  ordered families are passed to GPUI's font resolution
  (`FontFallbacks`) before platform/system/emoji fallback,
  which GPUI/DirectWrite already performs per-cluster
  (CJK, Arabic, emoji, combining marks). PlainUI embeds no
  font packs.
- Tokens: `TypographyTokens.word_spacing` and
  `font_fallbacks` carry design-system defaults for consumers
  that build styles from tokens.

## Unicode behaviour (audited, preserved)

UTF-8 source indexing everywhere in PlainUI; UTF-16 only at
the platform/IME/UIA edges (existing conversions). Grapheme
boundaries come from `unicode-segmentation` (already a GPUI
dependency tree member via PlainUI text editing) and GPUI's
shaping clusters for paint/hit mapping. Word navigation,
selection, caret movement, and hit-testing operate on
grapheme boundaries in editable components. Full bidi
*embedding* is GPUI/DirectWrite's shaping responsibility;
PlainUI adds no text-direction reshaping beyond the layout
direction scope for logical properties.

## Source-to-rendered index mapping

Editable text keeps one authoritative source buffer
(`TextEditingEngine`); painting, hit-testing, IME, and
accessibility speak rendered coordinates (password bullets:
one `•` per source char; shaped-line local indices; UTF-16
for IME/UIA). All conversions go through `text_mapping`:
`TextIndexMap::identity/password` built per source text, with
`source_to_rendered` / `rendered_to_source` / `source_to_utf16`
(floor to char boundary, clamped) plus free-standing
`utf16_offset_for_byte` / `byte_offset_for_utf16` helpers.
TextInput's mouse hit-testing, IME `bounds_for_range` /
`character_index_for_point`, selection painting, and the
accessibility bridge's UTF-16 selection conversion all route
through it, so the paths cannot drift apart. (GPUI Text
elements in collapsing whitespace modes still use
collapsed-text indices for selection — see the whitespace
section; editable components never collapse.) The map also
covers whitespace collapsing (`whitespace_collapsed`,
mirroring the vendored GPUI collapse for Normal/PreLine with
leading affinity), Unicode case transforms
(`case_transformed`, per-char expansion aware; locale-
insensitive default casing), and ellipsis truncation
(`ellipsis`, hidden chars resolve to the truncation
boundary), composable via `compose`. SelectableText applies
collapse + transform to its display while selection indices
stay source-based through the map; TextInput applies the
case transform (password display is unaffected). Clipboard
always copies source text; accessibility text ranges are
source ranges (password content is never exposed).

## Performance notes

- Shaping results are cached by GPUI's line-layout cache keyed
  by (text, size, runs incl. spacing, wrap constraints).
- Spacing adjustment is a single linear pass over glyphs only
  when a run actually sets spacing; zero-spacing text is
  byte-identical to upstream.
- Collapse transformation runs once per `shape_text` call for
  collapsing modes (build-time layout), proportional to text
  length; no per-frame re-shaping beyond GPUI's cache.
- Text shadow multiplies glyph paints by ≤9 only for runs
  that set a shadow; blur taps are fixed-count (no allocation
  beyond the tap table).
