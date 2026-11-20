//! `TextDocument`: the accessors, `line` and `position` (4.6), on documents of LF text and,
//! at the end, on parsed documents with a byte order mark and CRLF. The cases with ids out of
//! file order need hand-built line tables and are unit tests in `src/document.rs`.

use hbs_text::fixtures::document_lf;
use hbs_text::{ByteRange, Position, TextDocument};

fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

fn position(line: usize, column: usize) -> Option<Position> {
    Some(Position { line, column })
}

/// `test `, two Hangul syllables, line feed, two spaces, `main.on`, line feed.
/// Bytes: `test ` 0..5, U+C804 5..8, U+C6D0 8..11, LF 11, spaces 12..14, `main.on` 14..21,
/// LF 21. Length 22.
const TITLE_AND_ACTION: &str = "test 전원\n  main.on\n";

#[test]
fn the_bytes_and_the_text_are_the_input() {
    let document = document_lf(TITLE_AND_ACTION);
    assert_eq!(document.as_bytes(), TITLE_AND_ACTION.as_bytes());
    assert_eq!(document.as_str(), TITLE_AND_ACTION);
    assert_eq!(document.as_bytes().len(), 22);
}

#[test]
fn text_reads_a_range_of_the_snapshot() {
    let document = document_lf(TITLE_AND_ACTION);
    assert_eq!(document.text(range(5, 11)), Some("전원"));
    assert_eq!(document.text(range(14, 18)), Some("main"));
    assert_eq!(document.text(range(11, 12)), Some("\n"));
    assert_eq!(document.text(range(22, 22)), Some(""));
    assert_eq!(document.text(range(0, 22)), Some(TITLE_AND_ACTION));
}

#[test]
fn text_has_nothing_for_a_range_that_is_not_one_of_the_snapshot() {
    let document = document_lf(TITLE_AND_ACTION);
    // Starts or ends inside the first syllable.
    assert_eq!(document.text(range(6, 8)), None);
    assert_eq!(document.text(range(5, 7)), None);
    // Reversed.
    assert_eq!(document.text(range(8, 5)), None);
    // Past the end.
    assert_eq!(document.text(range(20, 23)), None);
    assert_eq!(document.text(range(23, 23)), None);
}

#[test]
fn line_finds_each_line_by_its_id() {
    let document = document_lf("a\nb\nc\n");
    assert_eq!(document.lines().len(), 3);
    for line in document.lines() {
        assert_eq!(document.line(line.id), Some(line));
    }
}

#[test]
fn line_has_nothing_for_an_id_the_snapshot_does_not_hold() {
    let longer = document_lf("a\nb\nc\n");
    let shorter = document_lf("a\n");
    assert_eq!(shorter.line(longer.lines()[2].id), None);
    assert_eq!(document_lf("").line(longer.lines()[0].id), None);
}

#[test]
fn position_counts_scalar_values_and_not_bytes() {
    // `a` 0, U+C804 1..4, U+1F600 4..8, `b` 8, LF 9, `c` 10. Length 11, no final line feed.
    let document = document_lf("a전\u{1f600}b\nc");
    assert_eq!(document.position(0), position(1, 1));
    assert_eq!(document.position(1), position(1, 2));
    assert_eq!(document.position(4), position(1, 3));
    assert_eq!(document.position(8), position(1, 4));
    // At the line feed: the end of the content of line 1.
    assert_eq!(document.position(9), position(1, 5));
    assert_eq!(document.position(10), position(2, 1));
    // The end of the document is on the last line when that line has no ending.
    assert_eq!(document.position(11), position(2, 2));
}

#[test]
fn position_has_nothing_inside_a_character_or_past_the_end() {
    let document = document_lf("a전\u{1f600}b\nc");
    for offset in [2, 3, 5, 6, 7, 12, usize::MAX] {
        assert_eq!(document.position(offset), None, "offset {offset}");
    }
}

#[test]
fn the_end_after_a_final_line_feed_is_the_start_of_the_line_after_the_last() {
    let document = document_lf("a\nb\n");
    assert_eq!(document.lines().len(), 2);
    assert_eq!(document.position(3), position(2, 2));
    assert_eq!(document.position(4), position(3, 1));
}

#[test]
fn a_blank_line_has_one_position() {
    // `a` 0, LF 1, LF 2, `b` 3, LF 4.
    let document = document_lf("a\n\nb\n");
    assert_eq!(document.position(2), position(2, 1));
    assert_eq!(document.position(3), position(3, 1));
}

#[test]
fn an_empty_document_has_the_first_position_and_no_other() {
    let document = document_lf("");
    assert_eq!(document.position(0), position(1, 1));
    assert_eq!(document.position(1), None);
}

/// 4.6 numbers 3 to 5 on the bytes of a file: BOM, two Hangul syllables, CRLF, `b`, CRLF.
/// Bytes: BOM 0..3, U+AC00 3..6, U+B098 6..9, CR 9, LF 10, `b` 11, CR 12, LF 13.
#[test]
fn positions_of_a_parsed_document_with_a_byte_order_mark_and_crlf() {
    let bytes = b"\xEF\xBB\xBF\xEA\xB0\x80\xEB\x82\x98\r\nb\r\n";
    let Ok(document) = TextDocument::parse(bytes) else {
        panic!("the bytes are UTF-8");
    };
    // The mark is not a column, and its inside is no character boundary.
    assert_eq!(document.position(0), position(1, 1));
    assert_eq!(document.position(1), None);
    assert_eq!(document.position(3), position(1, 1));
    assert_eq!(document.position(6), position(1, 2));
    // Between CR and LF: one column after the end of the content.
    assert_eq!(document.position(9), position(1, 3));
    assert_eq!(document.position(10), position(1, 4));
    assert_eq!(document.position(11), position(2, 1));
    // After the final ending: the line after the last one.
    assert_eq!(document.position(14), position(3, 1));
    assert_eq!(document.position(15), None);
    assert_eq!(document.text(range(3, 9)), Some("가나"));
}
