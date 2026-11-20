//! The immutable document snapshot: owned text, physical lines and byte ranges.

/// Half-open UTF-8 byte offsets into one document snapshot (`start <= end`).
///
/// A range is valid only for the snapshot it was produced from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ByteRange {
    pub start: usize,
    pub end: usize,
}

/// Identity of one physical line inside one [`TextBuffer`](crate::TextBuffer).
///
/// An id is never derived from the content of its line and is never reused in a buffer. It
/// means nothing in another buffer or process. It has equality and hash and no order: the
/// order of lines is the order of [`TextDocument::lines`].
///
/// ```compile_fail,E0369
/// fn ordered(a: hbs_text::LineId, b: hbs_text::LineId) -> bool {
///     a < b
/// }
/// ```
///
/// There is no public constructor. Ids come from a parsed document or from an edit.
///
/// ```compile_fail,E0423
/// let _id = hbs_text::LineId(1);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LineId(u64);

impl LineId {
    /// Wraps a raw id. The fixture module, which implementation packages cannot edit, calls
    /// this with this signature.
    pub(crate) const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// The raw id, for the buffer that hands out ids no line of it has used.
    pub(crate) const fn raw(self) -> u64 {
        self.0
    }
}

/// How a physical line ends. A lone carriage return is content, not an ending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEnding {
    /// The last line of a document that does not end with a line ending.
    None,
    Lf,
    CrLf,
}

/// One physical line of a snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    pub id: LineId,
    /// 1-based position in the snapshot. It does not survive an edit.
    pub number: usize,
    /// The whole line: content, line ending and, on line 1, the byte order mark.
    pub range: ByteRange,
    /// The line without its ending and, on line 1, without the byte order mark.
    pub content: ByteRange,
    pub ending: LineEnding,
}

/// Human position. Both parts are 1-based; `column` counts Unicode scalar values.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}

/// Why bytes are not a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextError {
    /// The bytes are not UTF-8. The fields are those of `std::str::Utf8Error`.
    InvalidUtf8 {
        valid_up_to: usize,
        error_len: Option<usize>,
    },
}

/// Immutable snapshot of one text: the bytes, their physical lines and the byte order mark.
///
/// Invariants of every value: the line ranges cover the text without a gap or an overlap, in
/// line order; `Line::number` is the 1-based index; every range lies on character boundaries.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextDocument {
    text: String,
    bom: Option<ByteRange>,
    lines: Vec<Line>,
}

impl TextDocument {
    /// Reads UTF-8 bytes as a document. Not being UTF-8 is the only content error.
    ///
    /// The bytes are kept as they are. A line ends after each line feed; a carriage return
    /// that no line feed follows is content. The ids of the lines are 1..n in line order.
    pub fn parse(bytes: &[u8]) -> Result<TextDocument, TextError> {
        let text = std::str::from_utf8(bytes).map_err(|error| TextError::InvalidUtf8 {
            valid_up_to: error.valid_up_to(),
            error_len: error.error_len(),
        })?;
        let mut lines = Vec::new();
        let mut start = 0;
        for (piece, raw) in text.split_inclusive('\n').zip(1u64..) {
            lines.push(shape_line(
                piece,
                start,
                lines.len() + 1,
                LineId::from_raw(raw),
            ));
            start += piece.len();
        }
        Ok(TextDocument::from_parts(
            text.to_owned(),
            byte_order_mark(text),
            lines,
        ))
    }

    /// Stores parts that already satisfy the invariants of the type; nothing is checked or
    /// derived here. The fixture module, which implementation packages cannot edit, calls
    /// this with this signature.
    pub(crate) fn from_parts(
        text: String,
        bom: Option<ByteRange>,
        lines: Vec<Line>,
    ) -> TextDocument {
        TextDocument { text, bom, lines }
    }

    /// The exact bytes of the document.
    pub fn as_bytes(&self) -> &[u8] {
        self.text.as_bytes()
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The range of the byte order mark, when the document starts with one.
    pub fn bom(&self) -> Option<ByteRange> {
        self.bom
    }

    /// The physical lines in file order.
    pub fn lines(&self) -> &[Line] {
        &self.lines
    }

    /// The text of a range of this snapshot. `None` when the range is reversed, reaches past
    /// the end or does not lie on character boundaries.
    pub fn text(&self, range: ByteRange) -> Option<&str> {
        self.text.get(range.start..range.end)
    }

    /// The line with this id in this snapshot, if it has one.
    pub fn line(&self, id: LineId) -> Option<&Line> {
        self.lines.iter().find(|line| line.id == id)
    }

    /// The human position of a byte offset. `None` when the offset is past the end or not on
    /// a character boundary.
    ///
    /// The line is the one whose range holds the offset; the end of the document belongs to
    /// the last line when that line has no ending, and otherwise starts the line after the
    /// last one. The column is 1 plus the number of scalar values between the start of the
    /// line's content and the offset, so the byte order mark is not a column.
    pub fn position(&self, offset: usize) -> Option<Position> {
        if !self.text.is_char_boundary(offset) {
            return None;
        }
        let started = self
            .lines
            .partition_point(|line| line.range.start <= offset);
        let Some(line) = started.checked_sub(1).and_then(|at| self.lines.get(at)) else {
            return Some(Position { line: 1, column: 1 });
        };
        if offset >= line.range.end && line.ending != LineEnding::None {
            return Some(Position {
                line: line.number + 1,
                column: 1,
            });
        }
        let column = if offset <= line.content.start {
            1
        } else {
            1 + self.text.get(line.content.start..offset)?.chars().count()
        };
        Some(Position {
            line: line.number,
            column,
        })
    }
}

/// The range of the byte order mark when `text` starts with one.
pub(crate) fn byte_order_mark(text: &str) -> Option<ByteRange> {
    text.starts_with('\u{feff}')
        .then_some(ByteRange { start: 0, end: 3 })
}

/// The line whose bytes are `piece`, starting at byte `start` of its text. `piece` is one
/// physical line: it holds no line feed except as its last byte. On the line at the start of
/// the text, a byte order mark is part of the range and not of the content.
pub(crate) fn shape_line(piece: &str, start: usize, number: usize, id: LineId) -> Line {
    let end = start + piece.len();
    let (ending, ending_len) = if piece.ends_with("\r\n") {
        (LineEnding::CrLf, 2)
    } else if piece.ends_with('\n') {
        (LineEnding::Lf, 1)
    } else {
        (LineEnding::None, 0)
    };
    let mark_len = if start == 0 && piece.starts_with('\u{feff}') {
        3
    } else {
        0
    };
    Line {
        id,
        number,
        range: ByteRange { start, end },
        content: ByteRange {
            start: start + mark_len,
            end: end - ending_len,
        },
        ending,
    }
}

#[cfg(test)]
mod tests {
    //! The accessors on documents built by hand from byte offsets, independently of the
    //! parser: a byte order mark, CRLF, a lone carriage return and ids out of file order.

    use super::{ByteRange, Line, LineEnding, LineId, Position, TextDocument};

    fn range(start: usize, end: usize) -> ByteRange {
        ByteRange { start, end }
    }

    fn position(line: usize, column: usize) -> Option<Position> {
        Some(Position { line, column })
    }

    /// BOM, two Hangul syllables, CRLF, `b`, CRLF.
    /// Bytes: BOM 0..3, U+AC00 3..6, U+B098 6..9, CR 9, LF 10, `b` 11, CR 12, LF 13.
    fn bom_crlf() -> TextDocument {
        let text = "\u{feff}\u{ac00}\u{b098}\r\nb\r\n";
        assert_eq!(
            text.as_bytes(),
            b"\xEF\xBB\xBF\xEA\xB0\x80\xEB\x82\x98\r\nb\r\n"
        );
        TextDocument::from_parts(
            text.to_owned(),
            Some(range(0, 3)),
            vec![
                Line {
                    id: LineId::from_raw(1),
                    number: 1,
                    range: range(0, 11),
                    content: range(3, 9),
                    ending: LineEnding::CrLf,
                },
                Line {
                    id: LineId::from_raw(2),
                    number: 2,
                    range: range(11, 14),
                    content: range(11, 12),
                    ending: LineEnding::CrLf,
                },
            ],
        )
    }

    /// The hand-built table is the one the parser gives the same bytes, ids included.
    #[test]
    fn the_parser_gives_the_hand_built_table() {
        let document = bom_crlf();
        assert_eq!(TextDocument::parse(document.as_bytes()), Ok(document));
    }

    #[test]
    fn the_byte_order_mark_is_not_a_column() {
        let document = bom_crlf();
        assert_eq!(document.position(0), position(1, 1));
        assert_eq!(document.position(3), position(1, 1));
        assert_eq!(document.position(6), position(1, 2));
        assert_eq!(document.position(9), position(1, 3));
    }

    #[test]
    fn offsets_inside_the_byte_order_mark_or_a_character_have_no_position() {
        let document = bom_crlf();
        for offset in [1, 2, 4, 5, 7, 8] {
            assert_eq!(document.position(offset), None, "offset {offset}");
        }
    }

    #[test]
    fn a_crlf_ending_belongs_to_its_line_and_the_next_line_starts_after_it() {
        let document = bom_crlf();
        // Between CR and LF: the CR is one scalar value after the two syllables.
        assert_eq!(document.position(10), position(1, 4));
        assert_eq!(document.position(11), position(2, 1));
        assert_eq!(document.position(12), position(2, 2));
        // The end of the document, after a final ending: the line after the last one.
        assert_eq!(document.position(14), position(3, 1));
        assert_eq!(document.position(15), None);
    }

    #[test]
    fn the_byte_order_mark_is_kept_and_readable_as_a_range() {
        let document = bom_crlf();
        assert_eq!(document.bom(), Some(range(0, 3)));
        assert_eq!(document.text(range(0, 3)), Some("\u{feff}"));
        assert_eq!(document.text(range(3, 9)), Some("\u{ac00}\u{b098}"));
        assert_eq!(document.as_bytes().len(), 14);
    }

    #[test]
    fn a_document_that_is_only_a_byte_order_mark_is_one_line_without_content() {
        let document = TextDocument::from_parts(
            "\u{feff}".to_owned(),
            Some(range(0, 3)),
            vec![Line {
                id: LineId::from_raw(1),
                number: 1,
                range: range(0, 3),
                content: range(3, 3),
                ending: LineEnding::None,
            }],
        );
        assert_eq!(document.position(0), position(1, 1));
        // The end of a last line without ending is on that line.
        assert_eq!(document.position(3), position(1, 1));
        assert_eq!(document.position(4), None);
    }

    #[test]
    fn a_lone_carriage_return_is_content_and_counts_as_a_column() {
        // `a`, CR, `b`, LF: one line whose content is the first three bytes.
        let document = TextDocument::from_parts(
            "a\rb\n".to_owned(),
            None,
            vec![Line {
                id: LineId::from_raw(1),
                number: 1,
                range: range(0, 4),
                content: range(0, 3),
                ending: LineEnding::Lf,
            }],
        );
        assert_eq!(document.position(1), position(1, 2));
        assert_eq!(document.position(2), position(1, 3));
        assert_eq!(document.position(3), position(1, 4));
        assert_eq!(document.position(4), position(2, 1));
    }

    #[test]
    fn a_line_is_found_by_id_also_when_ids_are_not_in_file_order() {
        // The ids of an edited document: not 1..n and not ascending.
        let ids = [7, 3, 9];
        let lines = ids
            .iter()
            .zip(1usize..)
            .map(|(&raw, number)| {
                let start = (number - 1) * 2;
                Line {
                    id: LineId::from_raw(raw),
                    number,
                    range: range(start, start + 2),
                    content: range(start, start + 1),
                    ending: LineEnding::Lf,
                }
            })
            .collect();
        let document = TextDocument::from_parts("a\nb\nc\n".to_owned(), None, lines);
        let numbers: Vec<Option<usize>> = [7, 3, 9, 1, 2]
            .iter()
            .map(|&raw| document.line(LineId::from_raw(raw)).map(|line| line.number))
            .collect();
        assert_eq!(numbers, [Some(1), Some(2), Some(3), None, None]);
        let second = document.line(LineId::from_raw(3));
        assert_eq!(second.map(|line| line.content), Some(range(2, 3)));
    }
}
