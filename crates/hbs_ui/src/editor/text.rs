//! Reading an [`EditorSource`] by rows, caret places, characters and words (`hbs_ui.md` 46.5).
//!
//! Every function here works on the read-only source the widget holds and on byte offsets of
//! the whole text. None of them scans the text: each looks at the rows it needs through
//! `line_at` and `line`, so its cost follows the rows it touches.
use super::{EditorOptions, EditorSource, LineBreak, TextEdit};
use std::ops::Range;

/// The first caret place: after a byte order mark, 0 for an empty text.
pub(super) fn first_offset(source: &dyn EditorSource) -> usize {
    source.line(0).map_or(0, |line| line.start)
}

/// Whether the widget shows an end row after the last line: the text is empty or its last
/// line has an ending.
pub(super) fn has_end_row(source: &dyn EditorSource) -> bool {
    let count = source.line_count();
    count == 0
        || source
            .line(count - 1)
            .is_some_and(|line| !line.ending.is_empty())
}

/// The rows the widget shows: the lines and the end row.
pub(super) fn total_rows(source: &dyn EditorSource) -> usize {
    source.line_count() + usize::from(has_end_row(source))
}

/// The row an offset belongs to (`line_at`); offsets above the text are on the last row.
pub(super) fn row_of(source: &dyn EditorSource, offset: usize) -> usize {
    source
        .line_at(offset)
        .unwrap_or_else(|| total_rows(source).saturating_sub(1))
}

/// The offset of the first content byte of a row; the end row starts at the end of the text.
pub(super) fn row_start(source: &dyn EditorSource, row: usize) -> usize {
    source.line(row).map_or(source.len(), |line| line.start)
}

/// The content of a row, without its ending; the end row has none.
pub(super) fn row_text(source: &dyn EditorSource, row: usize) -> &str {
    source.line(row).map_or("", |line| line.text)
}

/// The ending of a row: `""`, `"\n"` or `"\r\n"`.
pub(super) fn row_ending(source: &dyn EditorSource, row: usize) -> &str {
    source.line(row).map_or("", |line| line.ending)
}

/// The offset after the last content byte of a row.
pub(super) fn row_end(source: &dyn EditorSource, row: usize) -> usize {
    row_start(source, row) + row_text(source, row).len()
}

/// Whether `offset` is a caret place (46.5): inside the text, not before the first content
/// byte, on a scalar boundary and not between the two bytes of a CRLF ending.
pub(super) fn is_caret_place(source: &dyn EditorSource, offset: usize) -> bool {
    if offset > source.len() || offset < first_offset(source) {
        return false;
    }
    let row = row_of(source, offset);
    let Some(line) = source.line(row) else {
        return offset == source.len();
    };
    if offset < line.start {
        return false;
    }
    let local = offset - line.start;
    if local <= line.text.len() {
        line.text.is_char_boundary(local)
    } else {
        // Inside the ending: only the place after a whole ending belongs to the next row.
        false
    }
}

/// Whether `offset` lies on a scalar boundary of the whole text (a byte order mark is one
/// scalar; the two bytes of a CRLF ending are two).
pub(super) fn is_char_boundary(source: &dyn EditorSource, offset: usize) -> bool {
    if offset > source.len() {
        return false;
    }
    let row = row_of(source, offset);
    let Some(line) = source.line(row) else {
        return offset == source.len();
    };
    if offset < line.start {
        return offset == 0;
    }
    let local = offset - line.start;
    local > line.text.len() || line.text.is_char_boundary(local)
}

/// The caret place before `offset`: one scalar back, a whole ending at a row start, nothing
/// at the first offset.
pub(super) fn previous_place(source: &dyn EditorSource, offset: usize) -> usize {
    if offset <= first_offset(source) {
        return offset;
    }
    let row = row_of(source, offset);
    let start = row_start(source, row);
    if offset == start {
        return if row == 0 {
            offset
        } else {
            row_end(source, row - 1)
        };
    }
    let text = row_text(source, row);
    text[..offset - start]
        .char_indices()
        .next_back()
        .map_or(start, |(at, _)| start + at)
}

/// The caret place after `offset`: one scalar on, a whole ending at a row end, nothing at the
/// end of the text.
pub(super) fn next_place(source: &dyn EditorSource, offset: usize) -> usize {
    let row = row_of(source, offset);
    let start = row_start(source, row);
    let text = row_text(source, row);
    let local = offset.saturating_sub(start);
    if local >= text.len() {
        let ending = row_ending(source, row);
        return if ending.is_empty() {
            offset
        } else {
            start + text.len() + ending.len()
        };
    }
    text[local..]
        .chars()
        .next()
        .map_or(offset, |c| offset + c.len_utf8())
}

/// The classes of characters for word rules (46.5): white space, word characters, others.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Class {
    Space,
    Word,
    Other,
}

pub(super) fn class(c: char) -> Class {
    if c.is_whitespace() {
        Class::Space
    } else if c.is_alphanumeric() || c == '_' {
        Class::Word
    } else {
        Class::Other
    }
}

/// The characters before `offset`, nearest first, with their offsets; line endings are
/// characters too. Stops at the first offset.
pub(super) fn chars_before(
    source: &dyn EditorSource,
    offset: usize,
) -> impl Iterator<Item = (usize, char)> + '_ {
    let mut row = row_of(source, offset);
    let mut chunk = row_chunk_before(source, row, offset);
    std::iter::from_fn(move || {
        loop {
            if let Some(item) = chunk.pop() {
                return Some(item);
            }
            if row == 0 {
                return None;
            }
            row -= 1;
            let end = row_end(source, row) + row_ending(source, row).len();
            chunk = row_chunk_before(source, row, end);
        }
    })
}

/// The characters of one row before `offset` (content and ending), in text order.
fn row_chunk_before(source: &dyn EditorSource, row: usize, offset: usize) -> Vec<(usize, char)> {
    let start = row_start(source, row);
    let text = row_text(source, row);
    let ending = row_ending(source, row);
    let mut chunk: Vec<(usize, char)> = Vec::new();
    for (at, c) in text
        .char_indices()
        .chain(ending.char_indices().map(|(at, c)| (at + text.len(), c)))
    {
        if start + at >= offset {
            break;
        }
        chunk.push((start + at, c));
    }
    chunk
}

/// The characters from `offset` on, nearest first, with their offsets; line endings are
/// characters too.
pub(super) fn chars_after(
    source: &dyn EditorSource,
    offset: usize,
) -> impl Iterator<Item = (usize, char)> + '_ {
    let rows = total_rows(source);
    let mut row = row_of(source, offset);
    let mut chunk = row_chunk_after(source, row, offset);
    std::iter::from_fn(move || {
        loop {
            if let Some(item) = chunk.pop() {
                return Some(item);
            }
            row += 1;
            if row >= rows {
                return None;
            }
            chunk = row_chunk_after(source, row, row_start(source, row));
        }
    })
}

/// The characters of one row from `offset` on, last first (so that `pop` gives the next).
fn row_chunk_after(source: &dyn EditorSource, row: usize, offset: usize) -> Vec<(usize, char)> {
    let start = row_start(source, row);
    let text = row_text(source, row);
    let ending = row_ending(source, row);
    let mut chunk: Vec<(usize, char)> = text
        .char_indices()
        .chain(ending.char_indices().map(|(at, c)| (at + text.len(), c)))
        .map(|(at, c)| (start + at, c))
        .filter(|(at, _)| *at >= offset)
        .collect();
    chunk.reverse();
    chunk
}

/// `Move(PreviousWordStart)`: skip white space to the left, then one run of one class, and
/// stop at its start.
pub(super) fn previous_word_start(source: &dyn EditorSource, offset: usize) -> usize {
    let mut chars = chars_before(source, offset).peekable();
    let mut at = offset;
    while let Some(&(start, c)) = chars.peek() {
        if class(c) != Class::Space {
            break;
        }
        at = start;
        chars.next();
    }
    if let Some(&(_, c)) = chars.peek() {
        let run = class(c);
        while let Some(&(start, c)) = chars.peek() {
            if class(c) != run {
                break;
            }
            at = start;
            chars.next();
        }
    }
    at
}

/// `Move(NextWordEnd)`: skip white space to the right, then one run of one class, and stop at
/// its end.
pub(super) fn next_word_end(source: &dyn EditorSource, offset: usize) -> usize {
    let mut chars = chars_after(source, offset).peekable();
    let mut at = offset;
    while let Some(&(start, c)) = chars.peek() {
        if class(c) != Class::Space {
            break;
        }
        at = start + c.len_utf8();
        chars.next();
    }
    if let Some(&(_, c)) = chars.peek() {
        let run = class(c);
        while let Some(&(start, c)) = chars.peek() {
            if class(c) != run {
                break;
            }
            at = start + c.len_utf8();
            chars.next();
        }
    }
    at
}

/// The run of characters of one class inside a row around a pointer offset: the class of the
/// character after the offset, or before it at the row end (46.8).
pub(super) fn run_at(source: &dyn EditorSource, offset: usize) -> Range<usize> {
    let row = row_of(source, offset);
    let start = row_start(source, row);
    let text = row_text(source, row);
    let local = offset.saturating_sub(start).min(text.len());
    let Some(c) = text[local..]
        .chars()
        .next()
        .or_else(|| text[..local].chars().next_back())
    else {
        return offset..offset;
    };
    let run = class(c);
    let begin = text[..local]
        .char_indices()
        .rev()
        .take_while(|(_, c)| class(*c) == run)
        .last()
        .map_or(local, |(at, _)| at);
    let end = text[local..]
        .char_indices()
        .take_while(|(_, c)| class(*c) == run)
        .last()
        .map_or(local, |(at, c)| local + at + c.len_utf8());
    start + begin..start + end
}

/// The run of word characters at `offset` inside its row, for seeding the find query.
pub(super) fn word_at(source: &dyn EditorSource, offset: usize) -> Range<usize> {
    let row = row_of(source, offset);
    let start = row_start(source, row);
    let text = row_text(source, row);
    let local = offset.saturating_sub(start).min(text.len());
    let begin = text[..local]
        .char_indices()
        .rev()
        .take_while(|(_, c)| class(*c) == Class::Word)
        .last()
        .map_or(local, |(at, _)| at);
    let end = text[local..]
        .char_indices()
        .take_while(|(_, c)| class(*c) == Class::Word)
        .last()
        .map_or(local, |(at, c)| local + at + c.len_utf8());
    start + begin..start + end
}

/// The line break of the document at an insertion offset (46.7): the ending of the row that
/// holds it; when that row has none, the ending of the row above; else the owner's value. In
/// the end row it is the last line's ending.
pub(super) fn line_break_at(
    source: &dyn EditorSource,
    options: &EditorOptions,
    offset: usize,
) -> &'static str {
    let row = row_of(source, offset);
    let count = source.line_count();
    let own = if row >= count {
        count
            .checked_sub(1)
            .map_or("", |last| row_ending(source, last))
    } else {
        let ending = row_ending(source, row);
        if ending.is_empty() && row > 0 {
            row_ending(source, row - 1)
        } else {
            ending
        }
    };
    match own {
        "\r\n" => "\r\n",
        "\n" => "\n",
        _ => match options.line_break() {
            LineBreak::Lf => "\n",
            LineBreak::CrLf => "\r\n",
        },
    }
}

/// The bytes of `range` (caret places), endings included.
pub(super) fn text_of(source: &dyn EditorSource, range: Range<usize>) -> String {
    let mut text = String::with_capacity(range.len());
    let mut row = row_of(source, range.start);
    while let Some(line) = source.line(row) {
        if line.start >= range.end && !text.is_empty() {
            break;
        }
        let content = line.text.len();
        let line_end = line.start + content + line.ending.len();
        let from = range.start.max(line.start) - line.start;
        let to = range.end.min(line_end).max(line.start) - line.start;
        if from < to {
            if from < content {
                text.push_str(&line.text[from..to.min(content)]);
            }
            if to > content {
                text.push_str(&line.ending[from.saturating_sub(content)..to - content]);
            }
        }
        if line_end >= range.end {
            break;
        }
        row += 1;
    }
    text
}

/// The text after a set of edits, read without building it: where an offset of the new text
/// falls, which byte is there, and whether it is a caret place there. Used to check the
/// selection an owner gives with its edits, and the selection after the widget's own edits.
pub(super) struct NewText<'a> {
    pub source: &'a dyn EditorSource,
    pub edits: &'a [TextEdit],
}

enum Place<'a> {
    Old(usize),
    Inserted(&'a str, usize),
}

impl NewText<'_> {
    pub fn len(&self) -> usize {
        self.edits.iter().fold(self.source.len(), |len, edit| {
            len + edit.text.len() - edit.range.len()
        })
    }

    fn place(&self, offset: usize) -> Place<'_> {
        let mut shift = 0isize;
        for edit in self.edits {
            let start = edit.range.start.saturating_add_signed(shift);
            if offset < start {
                break;
            }
            if offset < start + edit.text.len() {
                return Place::Inserted(&edit.text, offset - start);
            }
            shift += edit.text.len() as isize - edit.range.len() as isize;
        }
        Place::Old(offset.saturating_add_signed(-shift))
    }

    fn byte(&self, offset: usize) -> Option<u8> {
        match self.place(offset) {
            Place::Inserted(text, at) => text.as_bytes().get(at).copied(),
            Place::Old(at) => source_byte(self.source, at),
        }
    }

    /// Whether `offset` is a caret place of the new text (46.5).
    pub fn is_caret_place(&self, offset: usize) -> bool {
        if offset > self.len() || offset < first_offset(self.source) {
            return false;
        }
        let boundary = match self.place(offset) {
            Place::Inserted(text, at) => text.is_char_boundary(at),
            Place::Old(at) => at == self.source.len() || is_char_boundary(self.source, at),
        };
        boundary
            && !(offset > 0
                && self.byte(offset - 1) == Some(b'\r')
                && self.byte(offset) == Some(b'\n'))
    }

    /// `offset` when it is a caret place; between the two bytes of a CRLF ending that the edits
    /// made (a lone carriage return put before a line feed), the place before the CR.
    pub fn caret_place_near(&self, offset: usize) -> usize {
        if offset > 0 && self.byte(offset - 1) == Some(b'\r') && self.byte(offset) == Some(b'\n') {
            offset - 1
        } else {
            offset
        }
    }
}

/// The byte at `offset` of the whole text, byte order mark included.
fn source_byte(source: &dyn EditorSource, offset: usize) -> Option<u8> {
    let row = source.line_at(offset)?;
    let line = source.line(row)?;
    if offset < line.start {
        return "\u{feff}".as_bytes().get(offset).copied();
    }
    let local = offset - line.start;
    let text = line.text.as_bytes();
    if local < text.len() {
        Some(text[local])
    } else {
        line.ending.as_bytes().get(local - text.len()).copied()
    }
}
