//! `hbs_text::fixtures::document_lf`: the byte properties of the documents it builds. The
//! expected offsets are counted by hand from the UTF-8 bytes of each text.

use hbs_text::fixtures::document_lf;
use hbs_text::{ByteRange, LineEnding, TextDocument};

fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

/// Number, range, content and ending of every line, in line order.
fn shape(document: &TextDocument) -> Vec<(usize, ByteRange, ByteRange, LineEnding)> {
    document
        .lines()
        .iter()
        .map(|line| (line.number, line.range, line.content, line.ending))
        .collect()
}

#[test]
fn an_empty_text_has_no_line() {
    let document = document_lf("");
    assert!(document.lines().is_empty());
    assert_eq!(document.as_bytes(), b"");
    assert_eq!(document.bom(), None);
}

#[test]
fn lines_are_cut_after_each_line_feed() {
    // ASCII line, blank line, a title with two Hangul syllables (three bytes each), and a
    // last line without line feed.
    let text = "uses supply main\n\ntest 전원\n  main.on";
    assert_eq!(text.len(), 39);
    let document = document_lf(text);
    assert_eq!(
        shape(&document),
        [
            (1, range(0, 17), range(0, 16), LineEnding::Lf),
            (2, range(17, 18), range(17, 17), LineEnding::Lf),
            (3, range(18, 30), range(18, 29), LineEnding::Lf),
            (4, range(30, 39), range(30, 39), LineEnding::None),
        ]
    );
    assert_eq!(document.as_bytes(), text.as_bytes());
    assert_eq!(document.bom(), None);
}

#[test]
fn a_final_line_feed_does_not_start_another_line() {
    assert_eq!(
        shape(&document_lf("a\n")),
        [(1, range(0, 2), range(0, 1), LineEnding::Lf)]
    );
    assert_eq!(
        shape(&document_lf("\n")),
        [(1, range(0, 1), range(0, 0), LineEnding::Lf)]
    );
}

#[test]
fn a_character_outside_the_basic_plane_is_four_bytes_of_one_line() {
    // `a`, U+1F600, `b`, line feed.
    let document = document_lf("a\u{1f600}b\n");
    assert_eq!(
        shape(&document),
        [(1, range(0, 7), range(0, 6), LineEnding::Lf)]
    );
}

#[test]
fn ids_differ_within_a_document_and_depend_only_on_the_line_number() {
    let three = document_lf("a\nb\nc\n");
    let two = document_lf("x\ny\n");
    let ids: Vec<_> = three.lines().iter().map(|line| line.id).collect();
    assert_ne!(ids[0], ids[1]);
    assert_ne!(ids[0], ids[2]);
    assert_ne!(ids[1], ids[2]);
    let ids_of_two: Vec<_> = two.lines().iter().map(|line| line.id).collect();
    assert_eq!(ids_of_two, ids[..2]);
}

#[test]
fn the_same_text_gives_equal_documents_and_another_text_does_not() {
    assert_eq!(document_lf("a\nb\n"), document_lf("a\nb\n"));
    assert_ne!(document_lf("a\nb\n"), document_lf("a\nb"));
    assert_ne!(document_lf("a\nb\n"), document_lf("a\nc\n"));
}

#[test]
#[should_panic(expected = "document_lf: carriage return at byte 1")]
fn a_carriage_return_is_refused() {
    document_lf("a\r\nb\n");
}

#[test]
#[should_panic(expected = "document_lf: the text starts with a byte order mark")]
fn a_byte_order_mark_is_refused() {
    document_lf("\u{feff}a\n");
}
