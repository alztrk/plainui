# Advanced Text & Content

Styled text for documents and settings pages
(`plainui::richtext`), composed on GPUI's text system. The
editing engine (`text_engine`), index mapping
(`text_mapping`) and typography tokens remain the foundation;
this layer adds presentation composition. Runtime behaviour is
owner-verified in the Showcase **Advanced Text** page.

## Rich text spans

```rust
RichText::new()
    .theme(theme)
    .span("Plain text with ")
    .push(TextSpan::strong("strong"))
    .span(", ")
    .push(TextSpan::emphasis("emphasis"))
    .span_styled("code", SpanStyle::new().code())
    .span_styled("link look", SpanStyle::new()
        .color(StyleColor::Semantic(SemanticColor::Primary))
        .underline(true))
```

- One paragraph shaped by GPUI (`StyledText` highlights);
  base size/weight/line-height/color come from theme tokens
  or builders (`.size(..)`, `.weight(..)`, `.line_height(..)`,
  `.color(..)`).
- `SpanStyle` covers color, weight, italic, background,
  underline, strikethrough. GPUI highlights cannot change
  font size/family per span — use separate paragraphs for
  display sizes (documented GPUI contract).
- The accessible name defaults to the full paragraph text.

## Measurement

`measure_text(window, text, &style) -> Size<Pixels>` shapes a
single line via GPUI's text system (width + ascent/descent)
for custom layouts that need advance knowledge.

## Links, code, callouts

- `TextLink`: primary underlined text; click, Enter/Space
  (with a focus handle) and semantic `Invoke` run one handler.
- `CodeBlock`: muted panel with optional language label,
  line-number gutter and a Copy button (clipboard write +
  `on_copy` callback), horizontal scrolling, mono font
  (default `"Consolas"`, GPUI platform fallback).
- `Callout`: Info/Success/Warning/Destructive/Neutral accent
  bar + icon + title + body content at 10% accent tint.

## Limits (honest)

- No markdown/HTML parsing (no runtime parsers by policy);
  build spans in Rust code — recipes may map simple markup to
  spans explicitly.
- No syntax highlighting tokenization in v1 (`CodeBlock` is
  plain monochrome text); language labels are display-only.
