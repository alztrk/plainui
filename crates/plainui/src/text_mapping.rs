//! Source-to-rendered text index mapping.
//!
//! Editable components keep one authoritative source buffer
//! (see [`crate::text_engine::TextEditingEngine`]) while
//! painting, hit-testing, IME, and accessibility all speak
//! in rendered/display coordinates: password bullets (one
//! `•`, 3 bytes, per source char), shaped-line local indices,
//! and UTF-16 offsets for IME/UIA. This module is the single
//! place those coordinate systems are converted, so selection
//! rendering, mouse hit-testing, IME ranges, and accessibility
//! text ranges cannot drift apart.
//!
//! Conversions floor to the containing character boundary:
//! an offset inside a multi-byte source char maps to that
//! char's start in the other space (and likewise for rendered
//! offsets inside a multi-byte rendered char). Offsets past
//! the end clamp to the end.

use std::ops::Range;

/// UTF-16 offset for a UTF-8 byte offset in `text`
/// (floored to a char boundary, clamped to `text.len()`).
#[must_use]
pub fn utf16_offset_for_byte(text: &str, byte_offset: usize) -> usize {
    let end = floor_char_boundary(text, byte_offset);
    text[..end].chars().map(char::len_utf16).sum()
}

/// UTF-8 byte offset for a UTF-16 offset in `text`.
/// An offset falling inside a surrogate pair rounds up past
/// the containing char (matching the IME plumbing's
/// historical behaviour); past-the-end clamps to `text.len()`.
#[must_use]
pub fn byte_offset_for_utf16(text: &str, utf16_offset: usize) -> usize {
    let mut utf8_offset = 0;
    let mut utf16_count = 0;
    for ch in text.chars() {
        if utf16_count >= utf16_offset {
            break;
        }
        utf16_count += ch.len_utf16();
        utf8_offset += ch.len_utf8();
    }
    utf8_offset.min(text.len())
}

/// Convert a byte range in `text` to UTF-16 units.
#[must_use]
pub fn range_to_utf16(text: &str, range: &Range<usize>) -> Range<usize> {
    utf16_offset_for_byte(text, range.start)..utf16_offset_for_byte(text, range.end)
}

/// Convert a UTF-16 range in `text` to byte offsets.
#[must_use]
pub fn range_from_utf16(text: &str, utf16_range: &Range<usize>) -> Range<usize> {
    byte_offset_for_utf16(text, utf16_range.start)..byte_offset_for_utf16(text, utf16_range.end)
}

/// Largest char boundary `<= byte_offset` (clamped to len).
#[must_use]
pub fn floor_char_boundary(text: &str, byte_offset: usize) -> usize {
    let mut end = byte_offset.min(text.len());
    while end > 0 && !text.is_char_boundary(end) {
        end -= 1;
    }
    end
}

/// Bidirectional byte-offset map between a source buffer and
/// its rendered form, aligned per char. Built from the char
/// sequence once; conversions are binary searches.
#[derive(Clone, Debug, Default)]
pub struct TextIndexMap {
    source_offsets: Vec<usize>,
    rendered_offsets: Vec<usize>,
    source_utf16_offsets: Vec<usize>,
}

impl TextIndexMap {
    /// Identity map (rendered text == source text).
    #[must_use]
    pub fn identity(source: &str) -> TextIndexMap {
        TextIndexMap::from_rendered_lengths(source, |ch, _index| ch.len_utf8())
    }

    /// Password map: each source char renders as `•`
    /// (3 UTF-8 bytes), regardless of the source char width.
    #[must_use]
    pub fn password(source: &str) -> TextIndexMap {
        TextIndexMap::from_rendered_lengths(source, |_ch, _index| '•'.len_utf8())
    }

    /// Map built from a per-char rendered byte length
    /// (`char`, char index -> rendered bytes for that char).
    #[must_use]
    pub fn from_rendered_lengths(
        source: &str,
        rendered_len: impl Fn(char, usize) -> usize,
    ) -> TextIndexMap {
        let mut source_offsets = Vec::with_capacity(source.chars().count() + 1);
        let mut rendered_offsets = Vec::with_capacity(source_offsets.capacity());
        let mut source_utf16_offsets = Vec::with_capacity(source_offsets.capacity());
        source_offsets.push(0);
        rendered_offsets.push(0);
        source_utf16_offsets.push(0);
        for (index, ch) in source.chars().enumerate() {
            source_offsets.push(source_offsets[index] + ch.len_utf8());
            rendered_offsets.push(rendered_offsets[index] + rendered_len(ch, index));
            source_utf16_offsets.push(source_utf16_offsets[index] + ch.len_utf16());
        }
        TextIndexMap {
            source_offsets,
            rendered_offsets,
            source_utf16_offsets,
        }
    }

    /// Whether the map is empty (no chars).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.source_offsets.len() <= 1
    }

    /// Source character count.
    #[must_use]
    pub fn char_count(&self) -> usize {
        self.source_offsets.len().saturating_sub(1)
    }

    /// Source byte length.
    #[must_use]
    pub fn source_len(&self) -> usize {
        self.source_offsets.last().copied().unwrap_or(0)
    }

    /// Rendered byte length.
    #[must_use]
    pub fn rendered_len(&self) -> usize {
        self.rendered_offsets.last().copied().unwrap_or(0)
    }

    fn char_index_floor(offsets: &[usize], byte_offset: usize) -> usize {
        // offsets[0] == 0 always (built above), so partition
        // point is >= 1 for any input; result is a char index.
        offsets
            .partition_point(|&off| off <= byte_offset)
            .saturating_sub(1)
    }

    /// Source byte offset -> rendered byte offset.
    #[must_use]
    pub fn source_to_rendered(&self, source_byte: usize) -> usize {
        if self.source_offsets.is_empty() {
            return 0;
        }
        let index = Self::char_index_floor(&self.source_offsets, source_byte);
        self.rendered_offsets[index]
    }

    /// Rendered byte offset -> source byte offset.
    #[must_use]
    pub fn rendered_to_source(&self, rendered_byte: usize) -> usize {
        if self.rendered_offsets.is_empty() {
            return 0;
        }
        let index = Self::char_index_floor(&self.rendered_offsets, rendered_byte);
        self.source_offsets[index]
    }

    /// Source byte offset -> source UTF-16 offset.
    #[must_use]
    pub fn source_to_utf16(&self, source_byte: usize) -> usize {
        if self.source_offsets.is_empty() {
            return 0;
        }
        let index = Self::char_index_floor(&self.source_offsets, source_byte);
        self.source_utf16_offsets[index]
    }

    /// Source byte range -> rendered byte range.
    #[must_use]
    pub fn source_range_to_rendered(&self, range: &Range<usize>) -> Range<usize> {
        self.source_to_rendered(range.start)..self.source_to_rendered(range.end)
    }

    /// Rendered byte range -> source byte range.
    #[must_use]
    pub fn rendered_range_to_source(&self, range: &Range<usize>) -> Range<usize> {
        self.rendered_to_source(range.start)..self.rendered_to_source(range.end)
    }

    /// Rendered text for the password display of the given
    /// source (one `•` per char); helper for paint paths that
    /// build the display string from the same source.
    #[must_use]
    pub fn password_display(source: &str) -> String {
        source.chars().map(|_| '•').collect()
    }
}
