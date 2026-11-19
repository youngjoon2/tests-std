//! Hand-made fixtures of contract 13 (plan C-2): values built by hand, behind the feature
//! `fixtures`. No product path calls them.

use crate::{ByteRange, Line, LineEnding, LineId, TextDocument};

/// The document of an LF-only text without byte order mark, built by hand.
///
/// The text is cut after every line feed. The lines have the numbers and ids 1..n in line
/// order; a text that does not end with a line feed has a last line without ending; an empty
/// text has no line. `TextDocument::parse` is not called: the value is the same as a freshly
/// parsed document of these bytes, by construction and not by running the parser.
///
/// Panics when the text holds a carriage return or starts with a byte order mark: such a
/// text is not this fixture's input, and its byte cases are written as byte literals in the
/// tests that need them.
pub fn document_lf(text: &str) -> TextDocument {
    if text.starts_with('\u{feff}') {
        panic!(
            "hbs_text::fixtures::document_lf: the text starts with a byte order mark; this builder takes LF-only text without one"
        );
    }
    if let Some(at) = text.find('\r') {
        panic!(
            "hbs_text::fixtures::document_lf: carriage return at byte {at}; this builder takes LF-only text"
        );
    }
    let mut lines = Vec::new();
    let mut start = 0usize;
    let pieces = text.split_inclusive('\n');
    for ((piece, number), raw_id) in pieces.zip(1usize..).zip(1u64..) {
        let end = start + piece.len();
        let (content_end, ending) = if piece.ends_with('\n') {
            (end - 1, LineEnding::Lf)
        } else {
            (end, LineEnding::None)
        };
        lines.push(Line {
            id: LineId::from_raw(raw_id),
            number,
            range: ByteRange { start, end },
            content: ByteRange {
                start,
                end: content_end,
            },
            ending,
        });
        start = end;
    }
    TextDocument::from_parts(text.to_owned(), None, lines)
}

#[cfg(test)]
mod tests {
    use super::document_lf;
    use crate::LineId;

    /// `LineId` shows its number to this crate only, so this property is checked here and
    /// not in the integration tests.
    #[test]
    fn ids_are_one_to_n_in_line_order() {
        let document = document_lf("a\nb\nc");
        let ids: Vec<LineId> = document.lines().iter().map(|line| line.id).collect();
        assert_eq!(
            ids,
            [
                LineId::from_raw(1),
                LineId::from_raw(2),
                LineId::from_raw(3)
            ]
        );
    }
}
