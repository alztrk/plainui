//! Advanced Text & Content: styled-span rich text, text
//! measurement, links, code blocks and callouts on GPUI's
//! own text system.
//!
//! [`RichText`] builds one paragraph from [`TextSpan`]s via
//! `gpui::StyledText::with_default_highlights` — GPUI's run
//! engine does shaping/wrapping; PlainUI adds theme-resolved
//! span styles (color/weight/italic/background/underline/
//! strikethrough). Highlights cannot change font size or
//! family (GPUI contract) — use size/weight at the paragraph
//! level or separate `RichText` blocks. [`measure_text`]
//! exposes single-line measurement for custom layouts.

use crate::icons::{Icon, IconKind};
use crate::semantic::SemanticColor;
use crate::style::{Style, StyleColor, StyleProps};
use crate::styling::TokenStyleExt;
use crate::theme::{Theme, resolve_theme};
use crate::tokens::{LineHeight, TextSize, Weight};
use gpui::{
    AnyElement, App, ElementId, FontStyle, FontWeight, Hsla, InteractiveElement, IntoElement,
    KeyDownEvent, ParentElement, Pixels, SharedString, StatefulInteractiveElement,
    StrikethroughStyle, Styled, StyledText, TextStyle, UnderlineStyle, Window, div, px,
};
use std::rc::Rc;

/// Link-click / code-copy action handler.
pub(crate) type RichTextActionHandler = Rc<dyn Fn(&mut Window, &mut App) + 'static>;

/// Per-span highlight style (theme-resolved at render).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpanStyle {
    /// Text color.
    pub color: Option<StyleColor>,
    /// Font weight.
    pub weight: Option<Weight>,
    /// Italic.
    pub italic: bool,
    /// Background color (e.g. inline code chips).
    pub background: Option<StyleColor>,
    /// Underline decoration.
    pub underline: bool,
    /// Strikethrough decoration.
    pub strikethrough: bool,
}

impl SpanStyle {
    /// Plain style (inherits the paragraph base).
    #[must_use]
    pub const fn new() -> SpanStyle {
        SpanStyle {
            color: None,
            weight: None,
            italic: false,
            background: None,
            underline: false,
            strikethrough: false,
        }
    }

    /// Bold.
    #[must_use]
    pub const fn strong(mut self) -> SpanStyle {
        self.weight = Some(Weight::Bold);
        self
    }

    /// Italic.
    #[must_use]
    pub const fn emphasis(mut self) -> SpanStyle {
        self.italic = true;
        self
    }

    /// Inline-code look (muted background; font family is a
    /// paragraph-level property in GPUI highlights).
    #[must_use]
    pub const fn code(mut self) -> SpanStyle {
        self.background = Some(StyleColor::Semantic(SemanticColor::Muted));
        self
    }

    /// Text color.
    #[must_use]
    pub const fn color(mut self, color: StyleColor) -> SpanStyle {
        self.color = Some(color);
        self
    }

    /// Font weight.
    #[must_use]
    pub const fn weight(mut self, weight: Weight) -> SpanStyle {
        self.weight = Some(weight);
        self
    }

    /// Italic toggle.
    #[must_use]
    pub const fn italic(mut self, italic: bool) -> SpanStyle {
        self.italic = italic;
        self
    }

    /// Background color.
    #[must_use]
    pub const fn background(mut self, color: StyleColor) -> SpanStyle {
        self.background = Some(color);
        self
    }

    /// Underline toggle.
    #[must_use]
    pub const fn underline(mut self, underline: bool) -> SpanStyle {
        self.underline = underline;
        self
    }

    /// Strikethrough toggle.
    #[must_use]
    pub const fn strikethrough(mut self, strikethrough: bool) -> SpanStyle {
        self.strikethrough = strikethrough;
        self
    }

    fn is_default(&self) -> bool {
        self.color.is_none()
            && self.weight.is_none()
            && !self.italic
            && self.background.is_none()
            && !self.underline
            && !self.strikethrough
    }

    fn to_highlight(self, theme: &Theme) -> gpui::HighlightStyle {
        gpui::HighlightStyle {
            color: self.color.map(|color| color.resolve(theme)),
            font_weight: self.weight.map(font_weight),
            font_style: self.italic.then_some(FontStyle::Italic),
            background_color: self.background.map(|color| color.resolve(theme)),
            underline: self.underline.then_some(UnderlineStyle {
                thickness: px(1.0),
                ..Default::default()
            }),
            strikethrough: self.strikethrough.then_some(StrikethroughStyle {
                thickness: px(1.0),
                color: None,
            }),
            fade_out: None,
        }
    }
}

fn font_weight(weight: Weight) -> FontWeight {
    match weight {
        Weight::Thin => FontWeight::THIN,
        Weight::ExtraLight => FontWeight::EXTRA_LIGHT,
        Weight::Light => FontWeight::LIGHT,
        Weight::Normal => FontWeight::NORMAL,
        Weight::Medium => FontWeight::MEDIUM,
        Weight::SemiBold => FontWeight::SEMIBOLD,
        Weight::Bold => FontWeight::BOLD,
        Weight::ExtraBold => FontWeight::EXTRA_BOLD,
        Weight::Black => FontWeight::BLACK,
    }
}

/// One styled run of text.
#[derive(Clone, Debug, PartialEq)]
pub struct TextSpan {
    /// Span text.
    pub text: String,
    /// Span style.
    pub style: SpanStyle,
}

impl TextSpan {
    /// Plain span.
    #[must_use]
    pub fn new(text: impl Into<String>) -> TextSpan {
        TextSpan {
            text: text.into(),
            style: SpanStyle::new(),
        }
    }

    /// Styled span.
    #[must_use]
    pub fn styled(text: impl Into<String>, style: SpanStyle) -> TextSpan {
        TextSpan {
            text: text.into(),
            style,
        }
    }

    /// Bold span.
    #[must_use]
    pub fn strong(text: impl Into<String>) -> TextSpan {
        TextSpan::styled(text, SpanStyle::new().strong())
    }

    /// Italic span.
    #[must_use]
    pub fn emphasis(text: impl Into<String>) -> TextSpan {
        TextSpan::styled(text, SpanStyle::new().emphasis())
    }
}

/// Base text style for a paragraph from theme tokens.
fn base_text_style(
    theme: &Theme,
    size: TextSize,
    weight: Weight,
    line_height: LineHeight,
    color: Hsla,
) -> TextStyle {
    let tokens = &theme.tokens.typography;
    let size_px = theme.tokens.font_size(size);
    let line_px = theme.tokens.line_height(line_height, size);
    let mut style = TextStyle {
        color,
        font_size: gpui::AbsoluteLength::Pixels(size_px),
        line_height: gpui::DefiniteLength::Absolute(gpui::AbsoluteLength::Pixels(line_px)),
        font_weight: font_weight(weight),
        ..TextStyle::default()
    };
    if let Some(family) = &tokens.font_family {
        style.font_family = family.clone();
    }
    style
}

/// One paragraph of styled spans.
pub struct RichText {
    spans: Vec<TextSpan>,
    size: TextSize,
    weight: Weight,
    line_height: LineHeight,
    color: Option<StyleColor>,
    theme: Option<Theme>,
    styles: StyleProps,
    accessibility: crate::accessibility::AccessibilityInfo,
    direction: crate::text_engine::ParagraphDirection,
}

impl std::fmt::Debug for RichText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RichText")
            .field("spans", &self.spans.len())
            .finish_non_exhaustive()
    }
}

impl Default for RichText {
    fn default() -> RichText {
        RichText::new()
    }
}

impl RichText {
    /// New empty paragraph (add spans with `span`/`push`).
    #[must_use]
    pub fn new() -> RichText {
        RichText {
            spans: Vec::new(),
            size: TextSize::Base,
            weight: Weight::Normal,
            line_height: LineHeight::Normal,
            color: None,
            theme: None,
            styles: StyleProps::default(),
            accessibility: crate::accessibility::AccessibilityInfo::for_role(
                crate::accessibility::SemanticRole::StaticText,
            ),
            direction: crate::text_engine::ParagraphDirection::Auto,
        }
    }

    /// Append a plain span.
    #[must_use]
    pub fn span(mut self, text: impl Into<String>) -> RichText {
        self.spans.push(TextSpan::new(text));
        self
    }

    /// Append a styled span.
    #[must_use]
    pub fn span_styled(mut self, text: impl Into<String>, style: SpanStyle) -> RichText {
        self.spans.push(TextSpan::styled(text, style));
        self
    }

    /// Append a span struct.
    #[must_use]
    pub fn push(mut self, span: TextSpan) -> RichText {
        self.spans.push(span);
        self
    }

    /// Replace all spans.
    #[must_use]
    pub fn spans(mut self, spans: Vec<TextSpan>) -> RichText {
        self.spans = spans;
        self
    }

    /// Base font size token.
    #[must_use]
    pub fn size(mut self, size: TextSize) -> RichText {
        self.size = size;
        self
    }

    /// Base font weight.
    #[must_use]
    pub fn weight(mut self, weight: Weight) -> RichText {
        self.weight = weight;
        self
    }

    /// Base line-height token.
    #[must_use]
    pub fn line_height(mut self, line_height: LineHeight) -> RichText {
        self.line_height = line_height;
        self
    }

    /// Base text color (default: theme foreground).
    #[must_use]
    pub fn color(mut self, color: StyleColor) -> RichText {
        self.color = Some(color);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> RichText {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides for the paragraph container.
    #[must_use]
    pub fn style(mut self, style: Style) -> RichText {
        self.styles.style = self.styles.style.merge(style);
        self
    }

    /// Paragraph direction mode (explicit LTR/RTL, or `Auto`
    /// from the first strong character of the first
    /// paragraph). An explicit mode also sets the container's
    /// layout [`crate::style::StyleDirection`] so logical
    /// properties flip; glyph-level paragraph base direction
    /// inside GPUI shaping is not controllable from here
    /// (vendor limitation).
    #[must_use]
    pub fn direction(mut self, direction: crate::text_engine::ParagraphDirection) -> RichText {
        self.direction = direction;
        self
    }

    /// Requested paragraph direction mode.
    #[must_use]
    pub const fn paragraph_direction(&self) -> crate::text_engine::ParagraphDirection {
        self.direction
    }

    /// Resolved direction of the first paragraph (explicit
    /// mode wins; `Auto` = its first strong character, LTR
    /// when none).
    #[must_use]
    pub fn resolved_direction(&self) -> crate::text_engine::TextDirection {
        let mut first_paragraph = String::new();
        for span in &self.spans {
            match span.text.find(['\n', '\u{2029}']) {
                Some(end) => {
                    first_paragraph.push_str(&span.text[..end]);
                    break;
                }
                None => first_paragraph.push_str(&span.text),
            }
        }
        self.direction.resolved_with(&first_paragraph)
    }

    /// Accessible name (defaults to the paragraph text).
    #[must_use]
    pub fn accessible_label(mut self, label: impl Into<gpui::SharedString>) -> RichText {
        self.accessibility.name = Some(label.into());
        self
    }
}

impl IntoElement for RichText {
    type Element = AnyElement;

    fn into_element(mut self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let base_color = self.color.map_or_else(
            || theme.colors.get(SemanticColor::Foreground),
            |color| color.resolve(&theme),
        );
        let base = base_text_style(&theme, self.size, self.weight, self.line_height, base_color);
        let mut full = String::new();
        let mut highlights: Vec<(std::ops::Range<usize>, gpui::HighlightStyle)> = Vec::new();
        for span in &self.spans {
            let start = full.len();
            full.push_str(&span.text);
            if !span.text.is_empty() && !span.style.is_default() {
                highlights.push((start..full.len(), span.style.to_highlight(&theme)));
            }
        }
        let mut info = self.accessibility.clone();
        if info.name.is_none() {
            info.name = Some(full.clone().into());
        }
        if full.is_empty() {
            return crate::accessibility::wrap_accessible(div().into_any_element(), info, None);
        }
        if self.direction != crate::text_engine::ParagraphDirection::Auto {
            // Container logical layout flips with the explicit
            // direction; GPUI's StyledText has no paragraph
            // direction input (vendor limitation).
            let layout_direction: crate::style::StyleDirection = self.resolved_direction().into();
            self.styles.style = self.styles.style.direction(layout_direction);
        }
        // Direction-aware `start` alignment (CSS): an RTL
        // paragraph anchors its text block to the right
        // edge unless the owner set an explicit alignment.
        // Glyph order itself is content-derived (GPUI
        // shapes bidi runs natively; no base-direction
        // override — vendor limitation).
        if self.styles.style.text_align.is_none() && self.resolved_direction().is_rtl() {
            self.styles.style = self.styles.style.text_align(gpui::TextAlign::Right);
        }
        let styled = StyledText::new(full).with_default_highlights(&base, highlights);
        let element = div().child(styled).into_any_element();
        let element = self.styles.apply_all(div().child(element), &theme, false);
        crate::accessibility::wrap_accessible(element.into_any_element(), info, None)
    }
}

/// Measure a single line of text at paint-time style (no wrap).
/// Returns the shaped width and ascent+descent height.
#[must_use]
pub fn measure_text(window: &mut Window, text: &str, style: &TextStyle) -> gpui::Size<Pixels> {
    if text.is_empty() {
        return gpui::size(px(0.0), px(0.0));
    }
    let run = style.clone().to_run(text.len());
    let font_size_px = match style.font_size {
        gpui::AbsoluteLength::Pixels(pixels) => pixels,
        gpui::AbsoluteLength::Rems(rems) => rems.to_pixels(window.rem_size()),
    };
    let line = window
        .text_system()
        .layout_line(text, font_size_px, &[run], None);
    gpui::size(line.width, line.ascent + line.descent)
}

/// Inline link: primary-colored underlined text with click +
/// keyboard activation and Link semantics.
pub struct TextLink {
    id: ElementId,
    label: String,
    on_click: Option<RichTextActionHandler>,
    focus_handle: Option<gpui::FocusHandle>,
    theme: Option<Theme>,
}

impl std::fmt::Debug for TextLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TextLink")
            .field("label", &self.label)
            .finish_non_exhaustive()
    }
}

impl TextLink {
    /// New link with `id` and `label`.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, label: impl Into<String>) -> TextLink {
        TextLink {
            id: id.into(),
            label: label.into(),
            on_click: None,
            focus_handle: None,
            theme: None,
        }
    }

    /// Click/Enter/Space handler.
    #[must_use]
    pub fn on_click(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> TextLink {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Focus handle (keyboard activation + tab stop).
    #[must_use]
    pub fn focus_handle(mut self, handle: gpui::FocusHandle) -> TextLink {
        self.focus_handle = Some(handle);
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> TextLink {
        self.theme = Some(theme);
        self
    }
}

impl IntoElement for TextLink {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let handler = self.on_click.clone();
        let mut element = div()
            .id(self.id.clone())
            .cursor(gpui::CursorStyle::PointingHand);
        if let Some(focus) = &self.focus_handle {
            element = element.track_focus(focus).tab_stop(true);
            let ring = theme.colors.focus_ring;
            element = element.focus(move |style| style.border_color(ring));
            let key_handler = handler.clone();
            element = element.on_key_down(move |event: &KeyDownEvent, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space") {
                    if let Some(handler) = &key_handler {
                        handler(window, cx);
                    }
                    cx.stop_propagation();
                }
            });
        }
        if let Some(click_handler) = &handler {
            let click_handler = click_handler.clone();
            element = element.on_click(move |_event, window, cx| {
                click_handler(window, cx);
            });
        }
        let _ = handler;
        let text = RichText::new()
            .theme(theme.clone())
            .color(StyleColor::Semantic(SemanticColor::Primary))
            .span_styled(self.label.clone(), SpanStyle::new().underline(true));
        let element = element.child(text);
        let mut info = crate::accessibility::AccessibilityInfo::for_role(
            crate::accessibility::SemanticRole::Link,
        );
        info.name = Some(self.label.clone().into());
        let semantic_handler: crate::semantic_actions::SemanticActionHandler = {
            let handler = self.on_click.clone();
            Rc::new(move |action, _bounds, window, cx| {
                use crate::semantic_actions::SemanticAction;
                match action {
                    SemanticAction::Invoke => match &handler {
                        Some(handler) => {
                            handler(window, cx);
                            Ok(())
                        }
                        None => Err(crate::semantic_actions::ActionError::Unsupported),
                    },
                    _ => Err(crate::semantic_actions::ActionError::Unsupported),
                }
            })
        };
        crate::accessibility::wrap_accessible_with_actions(
            element.into_any_element(),
            info,
            self.focus_handle.clone(),
            semantic_handler,
        )
    }
}

/// Lightweight syntax highlighting for [`CodeBlock`]: comments,
/// strings, numbers and common keywords (Rust/TS/Python/C-like
/// sharedvocabulary) get theme-colored runs. Deliberately not a
/// full grammar — boundaries are ASCII delimiters, so ranges are
/// always char-boundary safe.
#[allow(clippy::too_many_lines)] // keyword/number/string scanning in one pass
fn code_highlights(
    code: &str,
    language: Option<&str>,
    theme: &Theme,
) -> Vec<(std::ops::Range<usize>, gpui::HighlightStyle)> {
    const KEYWORDS: &[&str] = &[
        "fn",
        "let",
        "mut",
        "pub",
        "struct",
        "enum",
        "impl",
        "trait",
        "const",
        "static",
        "ref",
        "move",
        "for",
        "if",
        "else",
        "match",
        "return",
        "loop",
        "while",
        "break",
        "continue",
        "in",
        "use",
        "mod",
        "type",
        "where",
        "as",
        "dyn",
        "async",
        "await",
        "true",
        "false",
        "null",
        "self",
        "Self",
        "super",
        "crate",
        "unsafe",
        "extern",
        "from",
        "import",
        "class",
        "def",
        "lambda",
        "pass",
        "raise",
        "try",
        "except",
        "finally",
        "with",
        "is",
        "and",
        "or",
        "not",
        "None",
        "True",
        "False",
        "public",
        "private",
        "protected",
        "void",
        "new",
        "typeof",
        "instanceof",
        "throw",
        "throws",
        "extends",
        "interface",
        "package",
        "var",
        "function",
    ];
    let hash_comments = matches!(
        language,
        Some("python" | "py" | "sh" | "bash" | "ruby" | "rb" | "toml" | "yaml" | "yml" | "shell")
    );
    let hl =
        |color: SemanticColor, weight: Option<FontWeight>, italic: bool| gpui::HighlightStyle {
            color: Some(theme.colors.get(color)),
            font_weight: weight,
            font_style: italic.then_some(FontStyle::Italic),
            ..Default::default()
        };
    let keyword_hl = hl(SemanticColor::Primary, Some(FontWeight::SEMIBOLD), false);
    let string_hl = hl(SemanticColor::Success, None, false);
    let comment_hl = hl(SemanticColor::MutedForeground, None, true);
    let number_hl = hl(SemanticColor::Warning, None, false);

    let bytes = code.as_bytes();
    let mut highlights = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let b = bytes[i];
        let rest = &code[i..];
        if rest.starts_with("//") || (hash_comments && b == b'#') {
            let end = rest.find('\n').map_or(code.len(), |p| i + p);
            highlights.push((i..end, comment_hl));
            i = end;
            continue;
        }
        if let Some(stripped) = rest.strip_prefix("/*") {
            let end = stripped.find("*/").map_or(code.len(), |p| i + 2 + p + 2);
            highlights.push((i..end, comment_hl));
            i = end;
            continue;
        }
        if b == b'"' || b == b'\'' || b == b'`' {
            let quote = b;
            let mut j = i + 1;
            while j < bytes.len() {
                match bytes[j] {
                    b'\\' => j += 2,
                    c if c == quote => {
                        j += 1;
                        break;
                    }
                    b'\n' if quote != b'`' => break,
                    _ => j += 1,
                }
            }
            highlights.push((i..j.min(code.len()), string_hl));
            i = j;
            continue;
        }
        if b.is_ascii_digit() {
            let mut j = i + 1;
            while j < bytes.len()
                && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'.' || bytes[j] == b'_')
            {
                j += 1;
            }
            highlights.push((i..j, number_hl));
            i = j;
            continue;
        }
        if b.is_ascii_alphabetic() || b == b'_' {
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                j += 1;
            }
            if KEYWORDS.contains(&&code[i..j]) {
                highlights.push((i..j, keyword_hl));
            }
            i = j;
            continue;
        }
        i += 1;
    }
    highlights
}

/// Code block with optional language label, line numbers and
/// copy button.
pub struct CodeBlock {
    id: ElementId,
    code: String,
    language: Option<String>,
    show_line_numbers: bool,
    show_copy: bool,
    font_family: SharedString,
    on_copy: Option<RichTextActionHandler>,
    theme: Option<Theme>,
    dark_chrome: bool,
    styles: StyleProps,
}

impl std::fmt::Debug for CodeBlock {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CodeBlock")
            .field("language", &self.language)
            .field("lines", &self.code.lines().count())
            .finish_non_exhaustive()
    }
}

impl CodeBlock {
    /// New code block with `code` text.
    #[must_use]
    pub fn new(id: impl Into<ElementId>, code: impl Into<String>) -> CodeBlock {
        CodeBlock {
            id: id.into(),
            code: code.into(),
            language: None,
            show_line_numbers: false,
            show_copy: true,
            font_family: "Consolas".into(),
            on_copy: None,
            theme: None,
            dark_chrome: false,
            styles: StyleProps::default(),
        }
    }

    /// Language label shown in the header.
    #[must_use]
    pub fn language(mut self, language: impl Into<String>) -> CodeBlock {
        self.language = Some(language.into());
        self
    }

    /// Line numbers gutter.
    #[must_use]
    pub const fn show_line_numbers(mut self, show: bool) -> CodeBlock {
        self.show_line_numbers = show;
        self
    }

    /// Copy button in the header.
    #[must_use]
    pub const fn show_copy(mut self, show: bool) -> CodeBlock {
        self.show_copy = show;
        self
    }

    /// Monospace font family (default `"Consolas"`; GPUI falls
    /// back per platform when missing).
    #[must_use]
    pub fn font_family(mut self, family: impl Into<SharedString>) -> CodeBlock {
        self.font_family = family.into();
        self
    }

    /// Handler fired after a successful copy (e.g. toast/log).
    #[must_use]
    pub fn on_copy(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> CodeBlock {
        self.on_copy = Some(Rc::new(handler));
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> CodeBlock {
        self.theme = Some(theme);
        self
    }

    /// Force the built-in dark-theme colour set inside the block
    /// (elevated surface, border, foreground and comment/keyword/
    /// string/number highlights) regardless of the surrounding
    /// theme — the always-dark code card used on light pages.
    /// Typography/spacing tokens still come from the resolved
    /// theme; only the colour palette (and mode) is replaced by
    /// [`Theme::dark`]'s. Default is off; builder order does not
    /// matter.
    #[must_use]
    pub const fn dark_chrome(mut self) -> CodeBlock {
        self.dark_chrome = true;
        self
    }

    /// Reusable style overrides for the container.
    #[must_use]
    pub fn style(mut self, style: Style) -> CodeBlock {
        self.styles.style = self.styles.style.merge(style);
        self
    }
}

impl IntoElement for CodeBlock {
    type Element = AnyElement;

    #[allow(clippy::too_many_lines)] // header + per-line rows assembly in one pass
    fn into_element(self) -> AnyElement {
        let mut theme = resolve_theme(self.theme.clone());
        if self.dark_chrome {
            let dark = Theme::dark();
            theme.colors = dark.colors;
            theme.mode = dark.mode;
        }
        let tokens = theme.tokens.clone();
        let mut column = div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .gap(tokens.spacing(2.0))
            .p(tokens.spacing(4.0))
            .rounded_token(&tokens, crate::tokens::Radius::Lg)
            .border_1()
            .border_color(theme.colors.get(SemanticColor::Border))
            .bg(theme.colors.get(SemanticColor::SurfaceElevated))
            .overflow_x_scroll();
        if self.language.is_some() || self.show_copy {
            let mut header = div().flex().flex_row().items_center().justify_between();
            if let Some(language) = &self.language {
                header = header.child(
                    div()
                        .typography_token(
                            &tokens,
                            TextSize::Sm,
                            Weight::SemiBold,
                            LineHeight::Normal,
                        )
                        .text_color(theme.colors.get(SemanticColor::MutedForeground))
                        .child(language.clone()),
                );
            }
            if self.show_copy {
                let code = self.code.clone();
                let on_copy = self.on_copy.clone();
                header = header.child(
                    crate::components::button::Button::with_id((self.id.clone(), "copy"), "Copy")
                        .theme(theme.clone())
                        .variant(crate::components::button::ButtonVariant::Ghost)
                        .size(crate::components::button::ButtonSize::Sm)
                        .on_click(move |_event, window, cx| {
                            cx.write_to_clipboard(gpui::ClipboardItem::new_string(code.clone()));
                            if let Some(handler) = &on_copy {
                                handler(window, cx);
                            }
                        }),
                );
            }
            column = column.child(header);
        }
        // Render one row per logical line: a single StyledText paragraph
        // treats '\n' as a space and wraps the whole snippet as flowing
        // text, which desynchronizes any separate line-number gutter.
        let code_highlights = code_highlights(&self.code, self.language.as_deref(), &theme);
        let mut code_base = base_text_style(
            &theme,
            TextSize::Sm,
            Weight::Normal,
            LineHeight::Normal,
            theme.colors.get(SemanticColor::Foreground),
        );
        code_base.font_family = self.font_family.clone();
        let line_height_px = tokens.line_height(LineHeight::Normal, TextSize::Sm);
        let mut chunks: Vec<&str> = self.code.split_inclusive('\n').collect();
        if chunks.is_empty() {
            chunks.push("");
        }
        let digits = chunks.len().to_string().len().max(1);
        let mut rows = div().flex().flex_col();
        let mut offset = 0usize;
        for (index, chunk) in chunks.iter().enumerate() {
            let line_text = chunk.trim_end_matches(['\n', '\r']);
            let line_start = offset;
            let line_end = offset + line_text.len();
            offset += chunk.len();
            let mut row = div()
                .flex()
                .flex_row()
                .items_start()
                .gap(tokens.spacing(3.0));
            if self.show_line_numbers {
                row = row.child(
                    div()
                        .flex_none()
                        .w(px(digits as f32 * 8.0 + 8.0))
                        .border_r_1()
                        .border_color(theme.colors.get(SemanticColor::Border))
                        .pr(tokens.spacing(2.0))
                        .typography_token(&tokens, TextSize::Sm, Weight::Normal, LineHeight::Normal)
                        .text_color(theme.colors.get(SemanticColor::MutedForeground))
                        .font_family(self.font_family.clone())
                        .child((index + 1).to_string()),
                );
            }
            if line_text.is_empty() {
                row = row.child(div().flex_1().min_w_0().h(line_height_px));
            } else {
                let line_highlights: Vec<(std::ops::Range<usize>, gpui::HighlightStyle)> =
                    code_highlights
                        .iter()
                        .filter_map(|(range, style)| {
                            let start = range.start.max(line_start);
                            let end = range.end.min(line_end);
                            (start < end).then_some((start - line_start..end - line_start, *style))
                        })
                        .collect();
                let styled = StyledText::new(line_text.to_string())
                    .with_default_highlights(&code_base, line_highlights);
                row = row.child(div().flex_1().min_w_0().child(styled));
            }
            rows = rows.child(row);
        }
        column = column.child(rows);
        let element = self.styles.apply_all(column, &theme, false);
        let mut info = crate::accessibility::AccessibilityInfo::for_role(
            crate::accessibility::SemanticRole::StaticText,
        );
        info.name = Some("code block".into());
        crate::accessibility::wrap_accessible(element.into_any_element(), info, None)
    }
}

/// Callout variant (accent color + default icon).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CalloutVariant {
    /// Informational (default).
    #[default]
    Info,
    /// Success confirmation.
    Success,
    /// Warning.
    Warning,
    /// Destructive/error.
    Destructive,
    /// Neutral notice.
    Neutral,
}

impl CalloutVariant {
    fn color(self, theme: &Theme) -> Hsla {
        match self {
            CalloutVariant::Info => theme.colors.get(SemanticColor::Info),
            CalloutVariant::Success => theme.colors.get(SemanticColor::Success),
            CalloutVariant::Warning => theme.colors.get(SemanticColor::Warning),
            CalloutVariant::Destructive => theme.colors.get(SemanticColor::Destructive),
            CalloutVariant::Neutral => theme.colors.get(SemanticColor::MutedForeground),
        }
    }

    fn default_icon(self) -> IconKind {
        match self {
            CalloutVariant::Info => IconKind::Info,
            CalloutVariant::Success => IconKind::Check,
            CalloutVariant::Warning => IconKind::AlertTriangle,
            CalloutVariant::Destructive => IconKind::X,
            CalloutVariant::Neutral => IconKind::Bell,
        }
    }
}

/// Tinted notice panel with accent bar, icon and title.
pub struct Callout {
    variant: CalloutVariant,
    title: Option<String>,
    content: Option<AnyElement>,
    icon: Option<IconKind>,
    theme: Option<Theme>,
    styles: StyleProps,
}

impl std::fmt::Debug for Callout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Callout")
            .field("variant", &self.variant)
            .field("title", &self.title)
            .finish_non_exhaustive()
    }
}

impl Callout {
    /// New callout of `variant`.
    #[must_use]
    pub fn new(variant: CalloutVariant) -> Callout {
        Callout {
            variant,
            title: None,
            content: None,
            icon: None,
            theme: None,
            styles: StyleProps::default(),
        }
    }

    /// Title line.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Callout {
        self.title = Some(title.into());
        self
    }

    /// Override the variant icon.
    #[must_use]
    pub fn icon(mut self, icon: IconKind) -> Callout {
        self.icon = Some(icon);
        self
    }

    /// Body content.
    #[must_use]
    pub fn child(mut self, content: impl IntoElement) -> Callout {
        self.content = Some(content.into_any_element());
        self
    }

    /// Theme.
    #[must_use]
    pub fn theme(mut self, theme: Theme) -> Callout {
        self.theme = Some(theme);
        self
    }

    /// Reusable style overrides for the container.
    #[must_use]
    pub fn style(mut self, style: Style) -> Callout {
        self.styles.style = self.styles.style.merge(style);
        self
    }
}

impl IntoElement for Callout {
    type Element = AnyElement;

    fn into_element(self) -> AnyElement {
        let theme = resolve_theme(self.theme.clone());
        let tokens = theme.tokens.clone();
        let accent = self.variant.color(&theme);
        let mut bg = accent;
        bg.a *= 0.10;
        let mut row = div()
            .flex()
            .flex_row()
            .gap(tokens.spacing(3.0))
            .p(tokens.spacing(3.0))
            .rounded_token(&tokens, crate::tokens::Radius::Md)
            .bg(bg);
        row = row.child(div().w(px(3.0)).flex_none().rounded(px(2.0)).bg(accent));
        let mut body = div().flex().flex_col().gap(tokens.spacing(1.0)).flex_1();
        {
            let icon = self.icon.unwrap_or_else(|| self.variant.default_icon());
            let mut title_row = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(tokens.spacing(2.0));
            title_row = title_row.child(Icon::new(icon).size(16.0));
            if let Some(title) = &self.title {
                title_row = title_row.child(div().font_weight_title().child(title.clone()));
            }
            body = body.child(title_row);
        }
        if let Some(content) = self.content {
            body = body.child(content);
        }
        row = row.child(body);
        let element = self.styles.apply_all(row, &theme, false);
        let mut info = crate::accessibility::AccessibilityInfo::for_role(
            crate::accessibility::SemanticRole::Status,
        );
        if let Some(title) = &self.title {
            info.name = Some(title.clone().into());
        }
        crate::accessibility::wrap_accessible(element.into_any_element(), info, None)
    }
}

/// `font-weight` helper for callout titles (keeps the call
/// site readable without a direct Styled dependency).
trait FontWeightTitle {
    fn font_weight_title(self) -> Self;
}

impl FontWeightTitle for gpui::Div {
    fn font_weight_title(self) -> Self {
        self.font_weight(FontWeight::SEMIBOLD)
    }
}
