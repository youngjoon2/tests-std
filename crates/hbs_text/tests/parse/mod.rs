//! `TextDocument::parse`: the line table of section 3, the round trip and the one content
//! error of 4.1. The byte cases are byte literals (TS-8).

use hbs_text::fixtures::document_lf;
use hbs_text::{LineEnding, TextDocument, TextError};
use proptest::prelude::*;

use crate::support::{Shape, expected_shape, ids, parsed, range, shape, text};

fn line(
    number: usize,
    whole: (usize, usize),
    content: (usize, usize),
    ending: LineEnding,
) -> Shape {
    (
        number,
        range(whole.0, whole.1),
        range(content.0, content.1),
        ending,
    )
}

/// The table of section 3, row by row.
#[test]
fn the_lines_of_the_contract_table() {
    use LineEnding::{CrLf, Lf, None};
    let rows: [(&[u8], Vec<Shape>); 8] = [
        (b"", vec![]),
        (b"a\n", vec![line(1, (0, 2), (0, 1), Lf)]),
        (
            b"a\nb",
            vec![line(1, (0, 2), (0, 1), Lf), line(2, (2, 3), (2, 3), None)],
        ),
        (b"\n", vec![line(1, (0, 1), (0, 0), Lf)]),
        (
            b"a\r\nb\n",
            vec![line(1, (0, 3), (0, 1), CrLf), line(2, (3, 5), (3, 4), Lf)],
        ),
        (b"a\rb\n", vec![line(1, (0, 4), (0, 3), Lf)]),
        (b"\xEF\xBB\xBFa\n", vec![line(1, (0, 5), (3, 4), Lf)]),
        (b"\xEF\xBB\xBF", vec![line(1, (0, 3), (3, 3), None)]),
    ];
    for (bytes, lines) in rows {
        let document = parsed(bytes);
        assert_eq!(shape(&document), lines, "bytes {bytes:?}");
        assert_eq!(document.as_bytes(), bytes);
    }
}

#[test]
fn a_byte_order_mark_at_the_start_is_kept_and_reported() {
    let document = parsed(b"\xEF\xBB\xBFa\r\nb");
    assert_eq!(document.bom(), Some(range(0, 3)));
    assert_eq!(document.as_bytes(), b"\xEF\xBB\xBFa\r\nb");
    assert_eq!(parsed(b"a\n").bom(), None);
    assert_eq!(parsed(b"").bom(), None);
}

#[test]
fn a_byte_order_mark_after_the_start_is_content() {
    // `a`, LF, U+FEFF, `b`, LF: the mark is the first three bytes of the content of line 2.
    let document = parsed(b"a\n\xEF\xBB\xBFb\n");
    assert_eq!(document.bom(), None);
    assert_eq!(
        shape(&document),
        [
            line(1, (0, 2), (0, 1), LineEnding::Lf),
            line(2, (2, 7), (2, 6), LineEnding::Lf),
        ]
    );
}

#[test]
fn mixed_endings_stay_as_they_are_line_by_line() {
    // CRLF, LF, lone CR inside a line, CRLF, and a last line without ending.
    let bytes = b"a\r\nb\nc\rd\r\n\r\ne";
    let document = parsed(bytes);
    use LineEnding::{CrLf, Lf, None};
    assert_eq!(
        shape(&document),
        [
            line(1, (0, 3), (0, 1), CrLf),
            line(2, (3, 5), (3, 4), Lf),
            line(3, (5, 10), (5, 8), CrLf),
            line(4, (10, 12), (10, 10), CrLf),
            line(5, (12, 13), (12, 13), None),
        ]
    );
    assert_eq!(document.as_bytes(), bytes);
}

#[test]
fn hangul_and_a_character_outside_the_basic_plane_are_whole_characters() {
    // U+C804 U+C6D0 (three bytes each), LF, `x`, U+1F600 (four bytes), no final ending.
    let bytes = b"\xEC\xA0\x84\xEC\x9B\x90\nx\xF0\x9F\x98\x80";
    let document = parsed(bytes);
    assert_eq!(document.as_str(), "전원\nx\u{1f600}");
    assert_eq!(
        shape(&document),
        [
            line(1, (0, 7), (0, 6), LineEnding::Lf),
            line(2, (7, 12), (7, 12), LineEnding::None),
        ]
    );
    assert_eq!(document.text(range(8, 12)), Some("\u{1f600}"));
}

#[test]
fn whitespace_and_a_final_ending_are_not_touched() {
    let bytes = b"  \t \n\n \r\n";
    let document = parsed(bytes);
    assert_eq!(document.as_bytes(), bytes);
    assert_eq!(document.lines().len(), 3);
    assert_eq!(document.lines()[2].ending, LineEnding::CrLf);
}

#[test]
fn bytes_that_are_not_utf8_are_the_one_error_with_the_fields_of_std() {
    // An invalid byte after one valid byte.
    assert_eq!(
        TextDocument::parse(b"a\xFFb\n"),
        Err(TextError::InvalidUtf8 {
            valid_up_to: 1,
            error_len: Some(1),
        })
    );
    // A sequence cut off by the end of the input.
    assert_eq!(
        TextDocument::parse(b"ab\n\xEC\xA0"),
        Err(TextError::InvalidUtf8 {
            valid_up_to: 3,
            error_len: None,
        })
    );
    // A surrogate encoded in three bytes is not UTF-8.
    assert_eq!(
        TextDocument::parse(b"\xED\xA0\x80"),
        Err(TextError::InvalidUtf8 {
            valid_up_to: 0,
            error_len: Some(1),
        })
    );
}

#[test]
fn a_parsed_document_finds_each_line_by_its_id_and_the_ids_differ() {
    let document = parsed(b"a\r\nb\n\nc");
    let all = ids(&document);
    for (at, line) in document.lines().iter().enumerate() {
        assert!(!all[..at].contains(&line.id));
        assert_eq!(document.line(line.id), Some(line));
    }
}

#[test]
fn a_parsed_lf_text_is_the_hand_built_fixture() {
    for text in [
        "",
        "\n",
        "a",
        "a\n",
        "a\nb",
        "uses supply main\n\ntest 전원\n  main.on\n",
    ] {
        assert_eq!(
            TextDocument::parse(text.as_bytes()),
            Ok(document_lf(text)),
            "text {text:?}"
        );
    }
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// 4.1 numbers 1 and 2. Std's UTF-8 check is the oracle for the error.
    #[test]
    fn any_bytes_parse_exactly_when_they_are_utf8(bytes in proptest::collection::vec(any::<u8>(), 0..512)) {
        match (std::str::from_utf8(&bytes), TextDocument::parse(&bytes)) {
            (Ok(_), Ok(document)) => {
                prop_assert_eq!(document.as_bytes(), bytes.as_slice());
                prop_assert_eq!(shape(&document), expected_shape(&bytes));
            }
            (Err(expected), Err(TextError::InvalidUtf8 { valid_up_to, error_len })) => {
                prop_assert_eq!(valid_up_to, expected.valid_up_to());
                prop_assert_eq!(error_len, expected.error_len());
            }
            (expected, actual) => prop_assert!(false, "std says {:?}, parse says {:?}", expected, actual),
        }
    }

    /// 4.1 number 1 and section 3 on texts rich in endings, marks and wide characters.
    #[test]
    fn any_text_round_trips_with_the_lines_of_section_3(source in text(64)) {
        let document = TextDocument::parse(source.as_bytes());
        prop_assert!(document.is_ok());
        if let Ok(document) = document {
            prop_assert_eq!(document.as_bytes(), source.as_bytes());
            prop_assert_eq!(document.as_str(), source.as_str());
            prop_assert_eq!(shape(&document), expected_shape(source.as_bytes()));
            let mark = source.starts_with('\u{feff}').then_some(range(0, 3));
            prop_assert_eq!(document.bom(), mark);
        }
    }

    /// 4.1 number 3.
    #[test]
    fn any_lf_text_parses_to_its_fixture(source in text(64)) {
        let without_cr: String = source.chars().filter(|c| *c != '\r').collect();
        let lf = without_cr.trim_start_matches('\u{feff}');
        prop_assert_eq!(TextDocument::parse(lf.as_bytes()), Ok(document_lf(lf)));
    }
}
