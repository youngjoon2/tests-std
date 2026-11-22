//! `excerpt` (`hbs_files.md`, excerpts): the line, the column and the line's text at one
//! byte, the rules of `hbs_text.md` for lines and columns, bytes that are not UTF-8 written
//! `\xNN`, and the cut to `EXCERPT_WIDTH` units. Every expected value is counted by hand from
//! the bytes written in the test. A TOML syntax error carries the excerpt of its range.

use hbs_files::{EXCERPT_WIDTH, Excerpt, TomlError, excerpt, excerpt_at, parse_toml};
use hbs_text::ByteRange;

fn at(bytes: &[u8], offset: usize) -> Option<Excerpt> {
    excerpt(
        bytes,
        ByteRange {
            start: offset,
            end: offset,
        },
    )
}

fn shown(line: usize, column: usize, text: &str) -> Option<Excerpt> {
    Some(Excerpt {
        line,
        column,
        text: text.to_owned(),
        cut_head: false,
        cut_tail: false,
    })
}

/// Catches treating byte offsets as scalar columns or discarding invalid source bytes.
#[test]
fn an_offset_only_caller_gets_the_same_hand_counted_source_places() {
    let bytes = b"a\r\n\xEA\xB0\x80=\xFF\n";
    assert_eq!(excerpt_at(bytes, 3), shown(2, 1, "가=\\xFF"));
    assert_eq!(excerpt_at(bytes, 4), None);
    assert_eq!(excerpt_at(bytes, 6), shown(2, 2, "가=\\xFF"));
    assert_eq!(excerpt_at(bytes, 7), shown(2, 3, "가=\\xFF"));
    assert_eq!(excerpt_at(bytes, 9), shown(3, 1, ""));
    assert_eq!(excerpt_at(bytes, 10), None);
}

#[test]
fn the_line_and_column_are_counted_from_one_in_the_line_of_the_byte() {
    let bytes = b"a = 1\nb = 2\na = 3\n";
    assert_eq!(at(bytes, 0), shown(1, 1, "a = 1"));
    assert_eq!(at(bytes, 4), shown(1, 5, "a = 1"));
    assert_eq!(at(bytes, 12), shown(3, 1, "a = 3"));
    // The line feed itself is one column after the content; the byte after it starts the
    // next line; the end of a text that ends in a line feed is the empty line after it.
    assert_eq!(at(bytes, 5), shown(1, 6, "a = 1"));
    assert_eq!(at(bytes, 6), shown(2, 1, "b = 2"));
    assert_eq!(at(bytes, 18), shown(4, 1, ""));
    assert_eq!(at(bytes, 19), None);
    // A last line without a line feed.
    assert_eq!(at(b"a\nbc", 3), shown(2, 2, "bc"));
    assert_eq!(at(b"a\nbc", 4), shown(2, 3, "bc"));
}

/// CRLF ends a line and is not in the text; the LF of a CRLF is one column after the CR. A
/// column counts scalars, and a byte inside a scalar is no place.
#[test]
fn crlf_and_scalars_follow_the_rules_of_hbs_text() {
    // `x = 1` CRLF (bytes 0..7), then `y = "가"` CRLF from byte 7: the opening quote is byte
    // 11, `가` is EA B0 80 at bytes 12..15, the closing quote 15, CR 16, LF 17.
    let bytes = b"x = 1\r\ny = \"\xEA\xB0\x80\"\r\n";
    assert_eq!(at(bytes, 5), shown(1, 6, "x = 1"));
    assert_eq!(at(bytes, 6), shown(1, 7, "x = 1"));
    assert_eq!(at(bytes, 11), shown(2, 5, "y = \"가\""));
    assert_eq!(at(bytes, 12), shown(2, 6, "y = \"가\""));
    assert_eq!(at(bytes, 13), None);
    assert_eq!(at(bytes, 14), None);
    assert_eq!(at(bytes, 15), shown(2, 7, "y = \"가\""));
    assert_eq!(at(bytes, 16), shown(2, 8, "y = \"가\""));
    assert_eq!(at(bytes, 17), shown(2, 9, "y = \"가\""));
    assert_eq!(at(bytes, 18), shown(3, 1, ""));
    // A CR without LF is content.
    assert_eq!(at(b"a\rb\n", 2), shown(1, 3, "a\rb"));
}

/// The byte order mark is not counted: its front and its back are both column 1, and the
/// bytes inside it are no place.
#[test]
fn the_byte_order_mark_is_not_counted() {
    let bytes = b"\xEF\xBB\xBFname = 1\n";
    assert_eq!(at(bytes, 0), shown(1, 1, "name = 1"));
    assert_eq!(at(bytes, 3), shown(1, 1, "name = 1"));
    assert_eq!(at(bytes, 1), None);
    assert_eq!(at(bytes, 2), None);
    assert_eq!(at(bytes, 8), shown(1, 6, "name = 1"));
}

/// A byte that is not part of UTF-8 is one unit and is written `\xNN`.
#[test]
fn bytes_that_are_not_utf8_are_one_unit_each() {
    let bytes = b"k = \xFF\xFEx\n";
    assert_eq!(at(bytes, 4), shown(1, 5, "k = \\xFF\\xFEx"));
    assert_eq!(at(bytes, 5), shown(1, 6, "k = \\xFF\\xFEx"));
    assert_eq!(at(bytes, 6), shown(1, 7, "k = \\xFF\\xFEx"));
}

/// A line longer than the width is cut to `EXCERPT_WIDTH` units with the column as near the
/// middle as the line allows; the flags say which end was cut. The column stays the column of
/// the whole line.
#[test]
fn a_long_line_is_cut_around_the_column() {
    assert_eq!(EXCERPT_WIDTH, 160);
    let mut bytes = vec![b'x'; 300];
    bytes.push(b'\n');
    let width = "x".repeat(160);
    assert_eq!(
        at(&bytes, 250),
        Some(Excerpt {
            line: 1,
            column: 251,
            text: width.clone(),
            cut_head: true,
            cut_tail: false,
        })
    );
    assert_eq!(
        at(&bytes, 10),
        Some(Excerpt {
            line: 1,
            column: 11,
            text: width.clone(),
            cut_head: false,
            cut_tail: true,
        })
    );
    // 120 is 80 units into a window that starts at 40.
    let mut marked = vec![b'x'; 300];
    marked[40] = b'<';
    marked[199] = b'>';
    let Some(middle) = at(&marked, 120) else {
        panic!("no excerpt");
    };
    assert_eq!(middle.column, 121);
    assert!(middle.cut_head && middle.cut_tail);
    assert!(middle.text.starts_with('<') && middle.text.ends_with('>'));
    assert_eq!(middle.text.chars().count(), 160);
    // Exactly the width: nothing is cut.
    let fits = vec![b'x'; 160];
    assert_eq!(at(&fits, 159), shown(1, 160, &width));
}

/// `parse_toml` gives the excerpt of the start of the parser's range (`hbs_files.md` 3.4: the
/// second `a` of a key written twice).
#[test]
fn a_toml_syntax_error_carries_the_excerpt_of_its_range() {
    let Err(TomlError::Syntax { range, excerpt, .. }) = parse_toml(b"a = 1\nb = 2\na = 3\n") else {
        panic!("a key written twice is a syntax error");
    };
    assert_eq!(range, Some(ByteRange { start: 12, end: 13 }));
    assert_eq!(excerpt.map(|excerpt| *excerpt), shown(3, 1, "a = 3"));
}

/// On UTF-8 text the line and column are those of `hbs_text::TextDocument::position` at every
/// byte, and the places it refuses are the places `excerpt` refuses.
#[test]
fn the_place_of_every_byte_is_the_place_of_hbs_text() {
    let texts: [&[u8]; 6] = [
        b"a = 1\nb = 2\n",
        b"\xEF\xBB\xBFname = \"\xEA\xB0\x80\"\r\nx = 1",
        b"a\rb\r\n\r\nc\n",
        b"",
        b"\n\n",
        b"\xF0\x9F\x98\x80 = 1\r\n",
    ];
    for bytes in texts {
        let document = hbs_text::TextDocument::parse(bytes).unwrap();
        for offset in 0..=bytes.len() + 1 {
            let place = document.position(offset);
            let shown = at(bytes, offset);
            match (place, shown) {
                (Some(place), Some(shown)) => assert_eq!(
                    (place.line, place.column),
                    (shown.line, shown.column),
                    "{bytes:?} at {offset}"
                ),
                (None, None) => {}
                (place, shown) => panic!("{bytes:?} at {offset}: {place:?} and {shown:?}"),
            }
        }
    }
}
