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
