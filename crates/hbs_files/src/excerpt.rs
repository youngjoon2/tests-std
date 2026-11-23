//! The excerpt of a text file at one byte: the line and column of the byte and the text of
//! its line, cut around it (ACC-2.3: "오류에 발췌가 붙는다").

use hbs_text::ByteRange;

/// The most units (Unicode scalars, or bytes that are not UTF-8) an excerpt's text holds. The
/// same width as the excerpt line of `hbs_cli.md` (TOML syntax errors).
pub const EXCERPT_WIDTH: usize = 160;

const BOM: &[u8] = b"\xEF\xBB\xBF";

/// The excerpt of a text at one byte.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Excerpt {
    /// The line of the byte, from 1.
    pub line: usize,
    /// The column of the byte, from 1, counted in units of the line.
    pub column: usize,
    /// The content of the line without its line break, at most [`EXCERPT_WIDTH`] units
    /// around the column. A byte that is not part of UTF-8 is written `\xNN` (two upper-case
    /// hex digits).
    pub text: String,
    /// Units at the start of the line are not in `text`.
    pub cut_head: bool,
    /// Units at the end of the line are not in `text`.
    pub cut_tail: bool,
}

/// One unit of a line: a scalar, or a byte that is not part of UTF-8.
#[derive(Clone, Copy)]
enum Unit {
    Scalar(char),
    Byte(u8),
}

/// The excerpt of `bytes` at `at.start`.
///
/// The lines and columns are those of `hbs_text.md` (positions): a line ends at LF or CRLF, a
/// CR without LF is content, a byte order mark at the start is not counted, and the column is
/// the number of units from the start of the line to the byte, plus one (so the LF of a CRLF
/// is one column after the CR). A byte that is not part of UTF-8 is one unit. `None` when
/// `at.start` is past the end of `bytes`, or inside a UTF-8 sequence or the byte order mark:
/// no column names it.
pub fn excerpt(bytes: &[u8], at: ByteRange) -> Option<Excerpt> {
    excerpt_at(bytes, at.start)
}

/// The same excerpt at a byte offset, for IO callers that do not depend on hbs_text.
pub fn excerpt_at(bytes: &[u8], offset: usize) -> Option<Excerpt> {
    let first = if bytes.starts_with(BOM) { BOM.len() } else { 0 };
    // The front and the back of the byte order mark are both column 1; inside it is no place.
    let offset = match offset {
        0 => first,
        inside if inside < first => return None,
        offset => offset,
    };
    let before = bytes.get(..offset)?;
    let line = 1 + before.iter().filter(|byte| **byte == b'\n').count();
    let start = before
        .iter()
        .rposition(|byte| *byte == b'\n')
        .map_or(first, |feed| feed + 1);
    let rest = bytes.get(start..)?;
    // The line with its line break, and the end of its content.
    let (scanned, content) = match rest.iter().position(|byte| *byte == b'\n') {
        Some(feed) if feed > 0 && rest.get(feed - 1) == Some(&b'\r') => (feed + 1, feed - 1),
        Some(feed) => (feed + 1, feed),
        None => (rest.len(), rest.len()),
    };
    let units = units_of(rest.get(..scanned)?);
    let column = 1 + match units.iter().position(|(at, _)| start + at == offset) {
        Some(index) => index,
        None if offset == start + scanned => units.len(),
        None => return None,
    };
    let shown: Vec<Unit> = units
        .iter()
        .take_while(|(at, _)| *at < content)
        .map(|(_, unit)| *unit)
        .collect();
    let (from, to) = window(shown.len(), column - 1);
    let mut text = String::new();
    for unit in shown.get(from..to)? {
        match unit {
            Unit::Scalar(scalar) => text.push(*scalar),
            Unit::Byte(byte) => text.push_str(&format!("\\x{byte:02X}")),
        }
    }
    Some(Excerpt {
        line,
        column,
        text,
        cut_head: from > 0,
        cut_tail: to < shown.len(),
    })
}

/// The units of `bytes` with the offset each starts at, in order.
fn units_of(bytes: &[u8]) -> Vec<(usize, Unit)> {
    let mut units = Vec::new();
    let mut at = 0;
    for chunk in bytes.utf8_chunks() {
        for scalar in chunk.valid().chars() {
            units.push((at, Unit::Scalar(scalar)));
            at += scalar.len_utf8();
        }
        for byte in chunk.invalid() {
            units.push((at, Unit::Byte(*byte)));
            at += 1;
        }
    }
    units
}

/// The units `from..to` of a line of `length` units that an excerpt at unit index `at` shows:
/// the whole line when it fits, else [`EXCERPT_WIDTH`] units with `at` as near the middle as
/// the line allows.
fn window(length: usize, at: usize) -> (usize, usize) {
    if length <= EXCERPT_WIDTH {
        return (0, length);
    }
    let from = at
        .saturating_sub(EXCERPT_WIDTH / 2)
        .min(length - EXCERPT_WIDTH);
    (from, from + EXCERPT_WIDTH)
}
