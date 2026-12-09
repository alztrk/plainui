//! Independent text-editing engine: buffer, caret/selection,
//! IME marked range, and undo/redo — with no GPUI entities,
//! focus, blink, or rendering concerns.
//!
//! [`crate::components::TextInputState`] (single-line `Input`
//! and multi-line `Textarea`, which are the same entity type)
//! is built on this engine: all editing operations delegate
//! here, and the entity adds only focus/blink/painting/IME
//! plumbing around the single authoritative buffer.
//! Read-only selectable text and custom headless editors
//! (see [`crate::interaction::EditableConfig`]) compose the
//! same engine or its boundary helpers.

use std::ops::Range;

/// All grapheme-cluster byte boundaries of `text`, via the
/// `unicode-segmentation` crate (full UAX #29 segmentation,
/// including Hangul Jamo, CRLF, extend, ZWJ/emoji, and
/// regional-indicator rules).
pub(crate) fn grapheme_boundaries(text: &str) -> Vec<usize> {
    use unicode_segmentation::UnicodeSegmentation;
    let mut boundaries: Vec<usize> = text.grapheme_indices(true).map(|(i, _)| i).collect();
    if boundaries.first() != Some(&0) {
        boundaries.insert(0, 0);
    }
    if boundaries.last() != Some(&text.len()) {
        boundaries.push(text.len());
    }
    boundaries
}

/// Byte offset of the start of the word ending at `offset` (skipping
/// trailing whitespace, then one character class: word or punctuation).
pub(crate) fn prev_word_boundary(text: &str, offset: usize) -> usize {
    fn class_of(ch: char) -> u8 {
        if ch.is_whitespace() {
            0
        } else if ch.is_alphanumeric() || ch == '_' {
            1
        } else {
            2
        }
    }
    let slice = &text[..offset.min(text.len())];
    let chars: Vec<(usize, char)> = slice.char_indices().collect();
    let mut pos = chars.len();
    while pos > 0 && chars[pos - 1].1.is_whitespace() {
        pos -= 1;
    }
    if pos == 0 {
        return 0;
    }
    let class = class_of(chars[pos - 1].1);
    while pos > 0 && class_of(chars[pos - 1].1) == class {
        pos -= 1;
    }
    chars.get(pos).map_or(0, |(index, _)| *index)
}

/// Byte offset just past the word starting at `offset` (skipping
/// leading whitespace, then one character class).
pub(crate) fn next_word_boundary(text: &str, offset: usize) -> usize {
    fn class_of(ch: char) -> u8 {
        if ch.is_whitespace() {
            0
        } else if ch.is_alphanumeric() || ch == '_' {
            1
        } else {
            2
        }
    }
    let start = offset.min(text.len());
    let mut chars = text[start..].char_indices();
    let mut class: Option<u8> = None;
    for (relative, ch) in &mut chars {
        let cls = class_of(ch);
        match class {
            None => {
                if cls != 0 {
                    class = Some(cls);
                }
            }
            Some(current) => {
                if cls != current {
                    return start + relative;
                }
            }
        }
    }
    text.len()
}

/// Resolved (concrete) text direction of a paragraph.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextDirection {
    /// Left-to-right (default).
    #[default]
    Ltr,
    /// Right-to-left.
    Rtl,
}

impl TextDirection {
    /// Whether this direction is right-to-left.
    #[must_use]
    pub const fn is_rtl(self) -> bool {
        matches!(self, TextDirection::Rtl)
    }
}

impl From<crate::style::StyleDirection> for TextDirection {
    fn from(direction: crate::style::StyleDirection) -> TextDirection {
        match direction {
            crate::style::StyleDirection::Ltr => TextDirection::Ltr,
            crate::style::StyleDirection::Rtl => TextDirection::Rtl,
        }
    }
}

impl From<TextDirection> for crate::style::StyleDirection {
    fn from(direction: TextDirection) -> crate::style::StyleDirection {
        match direction {
            TextDirection::Ltr => crate::style::StyleDirection::Ltr,
            TextDirection::Rtl => crate::style::StyleDirection::Rtl,
        }
    }
}

/// Requested paragraph direction: explicit, or inferred from
/// the paragraph's first strong character (UAX #9 P2/P3
/// approximation; see [`first_strong_direction`]). All caret
/// and selection offsets stay in logical (storage) order
/// regardless of this setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ParagraphDirection {
    /// Infer from the first strong character (default).
    #[default]
    Auto,
    /// Force left-to-right.
    Ltr,
    /// Force right-to-left.
    Rtl,
}

impl ParagraphDirection {
    /// Explicit variant for a layout [`crate::style::StyleDirection`].
    #[must_use]
    pub const fn from_style_direction(
        direction: crate::style::StyleDirection,
    ) -> ParagraphDirection {
        match direction {
            crate::style::StyleDirection::Ltr => ParagraphDirection::Ltr,
            crate::style::StyleDirection::Rtl => ParagraphDirection::Rtl,
        }
    }

    /// Resolve against `text` (first paragraph semantics are
    /// the caller's; see [`resolve_paragraph_direction`]).
    #[must_use]
    pub fn resolved_with(self, text: &str) -> TextDirection {
        resolve_paragraph_direction(text, self)
    }
}

/// Unicode ranges whose alphabetic characters have bidi class
/// R or AL (strong right-to-left): Hebrew, Arabic (incl.
/// presentation forms and extended blocks), Syriac, Thaana,
/// Nko, Samaritan, Mandaic, Adlam, Hanifi Rohingya, Mende
/// Kikakui, and Arabic mathematical alphabetic symbols. This
/// is the principal-script subset, not the full generated
/// `Bidi_Class` table.
const STRONG_RTL_RANGES: &[(u32, u32)] = &[
    (0x0590, 0x05FF),
    (0x0600, 0x06FF),
    (0x0700, 0x074F),
    (0x0750, 0x077F),
    (0x0780, 0x07BF),
    (0x07C0, 0x07FF),
    (0x0800, 0x083F),
    (0x0840, 0x085F),
    (0x08A0, 0x08FF),
    (0xFB1D, 0xFB4F),
    (0xFB50, 0xFDFF),
    (0xFE70, 0xFEFF),
    (0x10D00, 0x10D8F),
    (0x1E800, 0x1E8DF),
    (0x1E900, 0x1E95F),
    (0x1EE00, 0x1EEFF),
];

/// Strong direction of a single char, if any: explicit bidi
/// embedding/isolate initiators count as strong; weak
/// (digits, punctuation, spaces) and neutral chars return
/// `None`, as do non-alphabetic chars in RTL ranges (e.g.
/// Arabic-Indic digits, class AN, are weak, not strong).
fn strong_direction_of(ch: char) -> Option<TextDirection> {
    match ch {
        '\u{202A}' | '\u{202D}' | '\u{2066}' => return Some(TextDirection::Ltr),
        '\u{202B}' | '\u{202E}' | '\u{2067}' => return Some(TextDirection::Rtl),
        _ => {}
    }
    if !ch.is_alphabetic() {
        return None;
    }
    let cp = ch as u32;
    if STRONG_RTL_RANGES
        .iter()
        .any(|&(lo, hi)| (lo..=hi).contains(&cp))
    {
        Some(TextDirection::Rtl)
    } else {
        Some(TextDirection::Ltr)
    }
}

/// Direction of the first strong character in `text`
/// (UAX #9 P2), or `None` when there is none.
///
/// Approximation, deliberately dependency-free: strong LTR is
/// "alphabetic outside the strong-RTL ranges", strong RTL is
/// "alphabetic inside [`STRONG_RTL_RANGES`]", and explicit
/// bidi controls count as strong. It does not reproduce the
/// full generated `Bidi_Class` table (exact classification
/// needs a bidi crate such as `unicode-bidi`, which PlainUI
/// does not depend on directly today), so an exotic RTL
/// script outside the table resolves as LTR.
#[must_use]
pub fn first_strong_direction(text: &str) -> Option<TextDirection> {
    text.chars().find_map(strong_direction_of)
}

/// Resolve `mode` against `text`: explicit modes win; `Auto`
/// uses [`first_strong_direction`], defaulting to LTR when
/// the text has no strong character (the UAX #9 P3 default
/// outer embedding level).
#[must_use]
pub fn resolve_paragraph_direction(text: &str, mode: ParagraphDirection) -> TextDirection {
    match mode {
        ParagraphDirection::Ltr => TextDirection::Ltr,
        ParagraphDirection::Rtl => TextDirection::Rtl,
        ParagraphDirection::Auto => first_strong_direction(text).unwrap_or_default(),
    }
}

/// Byte range of the paragraph containing `offset` (paragraphs
/// split on `'\n'` and U+2029 PARAGRAPH SEPARATOR; the break
/// characters themselves belong to the preceding paragraph).
#[must_use]
pub fn paragraph_range_at(text: &str, offset: usize) -> Range<usize> {
    let mut offset = offset.min(text.len());
    while offset > 0 && !text.is_char_boundary(offset) {
        offset -= 1;
    }
    let start = text[..offset]
        .char_indices()
        .rev()
        .find_map(|(i, ch)| (ch == '\n' || ch == '\u{2029}').then_some(i + ch.len_utf8()))
        .unwrap_or(0);
    let end = text[offset..]
        .char_indices()
        .find_map(|(i, ch)| (ch == '\n' || ch == '\u{2029}').then_some(offset + i))
        .unwrap_or(text.len());
    start..end
}

/// Maximum retained undo snapshots (bounded history).
const MAX_UNDO_ENTRIES: usize = 200;

/// Render-independent text editing state: content buffer,
/// selection (with reversed-direction caret), IME marked
/// range, and bounded undo/redo stacks.
#[derive(Clone, Debug, Default)]
pub struct TextEditingEngine {
    pub(crate) content: String,
    pub(crate) selected_range: Range<usize>,
    pub(crate) selection_reversed: bool,
    pub(crate) marked_range: Option<Range<usize>>,
    pub(crate) undo_stack: Vec<(String, Range<usize>, bool)>,
    pub(crate) redo_stack: Vec<(String, Range<usize>, bool)>,
    pub(crate) paragraph_direction: ParagraphDirection,
}

impl TextEditingEngine {
    /// Empty engine (empty buffer, caret at 0).
    #[must_use]
    pub fn new() -> TextEditingEngine {
        TextEditingEngine::default()
    }

    /// Engine over an existing buffer (caret at 0).
    #[must_use]
    pub fn with_content(content: impl Into<String>) -> TextEditingEngine {
        TextEditingEngine {
            content: content.into(),
            ..TextEditingEngine::default()
        }
    }

    /// Current buffer.
    #[must_use]
    pub fn content(&self) -> &str {
        &self.content
    }

    /// Selection byte range (start..end, caret at one edge).
    #[must_use]
    pub fn selected_range(&self) -> Range<usize> {
        self.selected_range.clone()
    }

    /// Whether the caret is at the selection start (reversed).
    #[must_use]
    pub const fn selection_reversed(&self) -> bool {
        self.selection_reversed
    }

    /// Requested paragraph direction mode (explicit or `Auto`).
    #[must_use]
    pub const fn paragraph_direction(&self) -> ParagraphDirection {
        self.paragraph_direction
    }

    /// Set the paragraph direction mode. Logical caret and
    /// selection offsets are unaffected; only resolved
    /// direction (and visual navigation helpers) change.
    pub fn set_paragraph_direction(&mut self, direction: ParagraphDirection) {
        self.paragraph_direction = direction;
    }

    /// Builder form of [`Self::set_paragraph_direction`].
    #[must_use]
    pub fn with_paragraph_direction(mut self, direction: ParagraphDirection) -> TextEditingEngine {
        self.paragraph_direction = direction;
        self
    }

    /// Resolved direction of the paragraph containing
    /// `offset` (explicit mode wins; `Auto` = first strong
    /// char of that paragraph, LTR when none).
    #[must_use]
    pub fn resolved_direction_at(&self, offset: usize) -> TextDirection {
        match self.paragraph_direction {
            ParagraphDirection::Auto => {
                let range = paragraph_range_at(&self.content, offset);
                resolve_paragraph_direction(&self.content[range], ParagraphDirection::Auto)
            }
            mode => mode.resolved_with(""),
        }
    }

    /// Resolved direction of the paragraph containing the caret.
    #[must_use]
    pub fn resolved_direction(&self) -> TextDirection {
        self.resolved_direction_at(self.cursor_offset())
    }

    /// IME marked (composing) range, if any.
    #[must_use]
    pub fn marked_range(&self) -> Option<Range<usize>> {
        self.marked_range.clone()
    }

    /// Selected text (`""` for a caret).
    #[must_use]
    pub fn selected_text(&self) -> &str {
        &self.content[self.selected_range.clone()]
    }

    /// Caret byte offset (selection end, or start when reversed).
    #[must_use]
    pub fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    fn push_undo(&mut self, entry: (String, Range<usize>, bool)) {
        self.undo_stack.push(entry);
        if self.undo_stack.len() > MAX_UNDO_ENTRIES {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    /// Programmatic content replacement: selection moves to
    /// the end and the marked range clears; NOT recorded on
    /// the undo stack. Returns whether the content changed.
    pub fn set_programmatic(&mut self, value: impl Into<String>) -> bool {
        let value = value.into();
        if value == self.content {
            return false;
        }
        self.content = value;
        let end = self.content.len();
        self.selected_range = end..end;
        self.selection_reversed = false;
        self.marked_range = None;
        true
    }

    /// Collapse the selection to a caret at `offset`
    /// (clamped to the buffer length).
    pub fn move_to(&mut self, offset: usize) {
        let offset = offset.min(self.content.len());
        self.selected_range = offset..offset;
        self.selection_reversed = false;
    }

    /// Extend/shrink the selection to `offset` from the
    /// caret edge. No-op when `enabled` is false
    /// (`user-select: none` on the host entity).
    pub fn select_to(&mut self, offset: usize, enabled: bool) {
        if !enabled {
            return;
        }
        let offset = offset.min(self.content.len());
        if self.selection_reversed {
            self.selected_range.start = offset;
        } else {
            self.selected_range.end = offset;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
    }

    /// Select the whole buffer.
    pub fn select_all(&mut self) {
        self.selected_range = 0..self.content.len();
        self.selection_reversed = false;
    }

    /// Previous grapheme boundary before `offset`.
    #[must_use]
    pub fn previous_boundary(&self, offset: usize) -> usize {
        grapheme_boundaries(&self.content)
            .iter()
            .rev()
            .find_map(|&index| (index < offset).then_some(index))
            .unwrap_or(0)
    }

    /// Next grapheme boundary after `offset`.
    #[must_use]
    pub fn next_boundary(&self, offset: usize) -> usize {
        grapheme_boundaries(&self.content)
            .iter()
            .find_map(|&index| (index > offset).then_some(index))
            .unwrap_or(self.content.len())
    }

    /// Grapheme boundary one step visually left of `offset`
    /// in the resolved direction of its paragraph: the
    /// previous logical grapheme under LTR, the next logical
    /// grapheme under RTL.
    ///
    /// Paragraph-level semantics: exact for a single-direction
    /// paragraph. Inside a mixed-direction paragraph the
    /// truly visual neighbour depends on the shaped run's
    /// embedding level (UAX #9 L2 visual order), which only
    /// the GPUI text system knows; this helper does not fake
    /// that. All returned offsets stay logical.
    #[must_use]
    pub fn visual_left_boundary(&self, offset: usize) -> usize {
        match self.resolved_direction_at(offset) {
            TextDirection::Ltr => self.previous_boundary(offset),
            TextDirection::Rtl => self.next_boundary(offset),
        }
    }

    /// Grapheme boundary one step visually right of `offset`
    /// (inverse of [`Self::visual_left_boundary`]).
    #[must_use]
    pub fn visual_right_boundary(&self, offset: usize) -> usize {
        match self.resolved_direction_at(offset) {
            TextDirection::Ltr => self.next_boundary(offset),
            TextDirection::Rtl => self.previous_boundary(offset),
        }
    }

    /// Start of the word before `offset`.
    #[must_use]
    pub fn word_boundaries_prev(&self, offset: usize) -> usize {
        prev_word_boundary(&self.content, offset)
    }

    /// End of the word starting at `offset`.
    #[must_use]
    pub fn word_boundaries_next(&self, offset: usize) -> usize {
        next_word_boundary(&self.content, offset)
    }

    /// Word range containing `offset`.
    #[must_use]
    pub fn word_range_at(&self, offset: usize) -> Range<usize> {
        let start = self.word_boundaries_prev(offset.min(self.content.len()));
        let end = self.word_boundaries_next(start);
        start..end.max(start)
    }

    /// Replace `range` with `new_text` (single-line mode
    /// flattens newlines to spaces), recording undo state and
    /// collapsing the caret after the inserted text. Returns
    /// the new full content when an edit was applied, `None`
    /// for a no-op replacement. Read-only/disabled policy is
    /// the caller's (`EditableConfig` at the entity layer).
    pub fn replace_range(
        &mut self,
        range: Range<usize>,
        new_text: &str,
        multiline: bool,
    ) -> Option<String> {
        let range = range.start.min(self.content.len())..range.end.min(self.content.len());
        if range.start > range.end {
            return None;
        }
        let sanitised: String = if multiline {
            new_text.to_string()
        } else {
            new_text
                .chars()
                .map(|ch| if ch == '\n' || ch == '\r' { ' ' } else { ch })
                .collect()
        };
        let mut next =
            String::with_capacity(self.content.len() - (range.end - range.start) + sanitised.len());
        next.push_str(&self.content[..range.start]);
        next.push_str(&sanitised);
        next.push_str(&self.content[range.end..]);
        if next == self.content && range.is_empty() {
            return None;
        }
        let previous_content = std::mem::replace(&mut self.content, next);
        let previous_selection = self.selected_range.clone();
        let previous_reversed = self.selection_reversed;
        self.push_undo((previous_content, previous_selection, previous_reversed));
        let cursor = range.start + sanitised.len();
        self.selected_range = cursor..cursor;
        self.selection_reversed = false;
        self.marked_range = None;
        Some(self.content.clone())
    }

    /// Undo the last edit. Returns the restored content.
    pub fn undo(&mut self) -> Option<String> {
        let (previous, range, reversed) = self.undo_stack.pop()?;
        self.redo_stack.push((
            std::mem::replace(&mut self.content, previous),
            self.selected_range.clone(),
            self.selection_reversed,
        ));
        self.selected_range = range;
        self.selection_reversed = reversed;
        self.marked_range = None;
        Some(self.content.clone())
    }

    /// Redo the last undone edit. Returns the restored content.
    pub fn redo(&mut self) -> Option<String> {
        let (next, range, reversed) = self.redo_stack.pop()?;
        let previous_content = std::mem::replace(&mut self.content, next);
        let previous_selection = self.selected_range.clone();
        let previous_reversed = self.selection_reversed;
        self.push_undo_keep_redo((previous_content, previous_selection, previous_reversed));
        self.selected_range = range;
        self.selection_reversed = reversed;
        self.marked_range = None;
        Some(self.content.clone())
    }

    fn push_undo_keep_redo(&mut self, entry: (String, Range<usize>, bool)) {
        self.undo_stack.push(entry);
        if self.undo_stack.len() > MAX_UNDO_ENTRIES {
            self.undo_stack.remove(0);
        }
    }

    /// Set the IME marked (composing) range (clamped to the
    /// buffer; `None` clears it). Public for custom editor
    /// entities implementing their own IME handler on top of
    /// this engine.
    pub fn set_marked_range(&mut self, range: Option<Range<usize>>) {
        self.marked_range = range.map(|range| {
            let start = range.start.min(self.content.len());
            let end = range.end.min(self.content.len()).max(start);
            start..end
        });
    }

    /// Set the selection directly (clamped, ordered; the
    /// caret edge follows `reversed`). For custom editors
    /// whose hit-testing/selection gestures compute ranges
    /// themselves.
    pub fn set_selection(&mut self, range: Range<usize>, reversed: bool) {
        let start = range.start.min(self.content.len());
        let end = range.end.min(self.content.len()).max(start);
        self.selected_range = start..end;
        self.selection_reversed = reversed;
    }

    /// Whether undo is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Whether redo is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}
