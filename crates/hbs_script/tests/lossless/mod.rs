//! The byte cases (`fixtures/s1/script/lossless/`): each file has the byte property it is
//! named after (TS-8), and the hand-built script of each file names every line of it.
//!
//! The two files with CRLF or a byte order mark have no hand-built document in this stage:
//! `hbs_text::fixtures::document_lf` builds LF documents only and `TextDocument::parse` is a
//! stage stub. Their scripts are built here over the same text with the byte order mark and
//! the carriage returns taken out, which shows that every declared token stands on its
//! declared line; the byte offsets in the real file are checked by the implementation
//! package, which can parse the real bytes.

use hbs_script::fixtures::{
    TEXT_BOM_CRLF, TEXT_COMMENTS_AND_BLANKS, TEXT_HANGUL_TITLE, TEXT_MIXED_ENDINGS,
    TEXT_NO_FINAL_NEWLINE, script_bom_crlf, script_mixed_endings,
};
use hbs_script::{NodeKind, Script};
use hbs_text::TextDocument;
use hbs_text::fixtures::document_lf;

use crate::support::{line_number, lines, lines_with_a_node, nodes, written};

const BYTE_ORDER_MARK: &[u8] = b"\xEF\xBB\xBF";

/// For each line: whether it ends with CRLF (true) or with LF alone (false). A last line
/// without ending is not listed.
fn endings(text: &str) -> Vec<bool> {
    text.split_inclusive('\n')
        .filter(|line| line.ends_with('\n'))
        .map(|line| line.ends_with("\r\n"))
        .collect()
}

fn carriage_returns(text: &str) -> usize {
    text.bytes().filter(|byte| *byte == b'\r').count()
}

#[test]
fn bom_crlf_starts_with_a_byte_order_mark_and_ends_every_line_with_crlf() {
    let bytes = TEXT_BOM_CRLF.as_bytes();
    assert_eq!(bytes.len(), 137);
    assert!(bytes.starts_with(BYTE_ORDER_MARK));
    // One mark, at the start.
    assert_eq!(TEXT_BOM_CRLF.matches('\u{feff}').count(), 1);
    assert_eq!(endings(TEXT_BOM_CRLF), [true; 8]);
    // No carriage return outside a line ending, and the file ends with a line ending.
    assert_eq!(carriage_returns(TEXT_BOM_CRLF), 8);
    assert!(TEXT_BOM_CRLF.ends_with("\r\n"));
    // The first token follows the mark at once.
    assert_eq!(&bytes[3..10], b"hbt 1\r\n");
}

#[test]
fn mixed_endings_has_crlf_lines_and_lf_lines_and_no_byte_order_mark() {
    assert_eq!(TEXT_MIXED_ENDINGS.len(), 200);
    assert!(!TEXT_MIXED_ENDINGS.starts_with('\u{feff}'));
    // Written by hand, line by line.
    let crlf = [
        true, false, false, true, false, true, false, true, true, false,
    ];
    assert_eq!(endings(TEXT_MIXED_ENDINGS), crlf);
    assert_eq!(carriage_returns(TEXT_MIXED_ENDINGS), 5);
    assert!(TEXT_MIXED_ENDINGS.ends_with("main.off\n"));
}

#[test]
fn no_final_newline_ends_with_a_token_and_not_with_a_line_ending() {
    assert_eq!(TEXT_NO_FINAL_NEWLINE.len(), 88);
    assert!(TEXT_NO_FINAL_NEWLINE.ends_with("    main.off"));
    assert!(!TEXT_NO_FINAL_NEWLINE.contains('\r'));
    assert!(!TEXT_NO_FINAL_NEWLINE.starts_with('\u{feff}'));
    assert_eq!(endings(TEXT_NO_FINAL_NEWLINE), [false; 6]);
    assert_eq!(TEXT_NO_FINAL_NEWLINE.split('\n').count(), 7);
}

#[test]
fn hangul_title_holds_a_title_and_a_description_of_three_byte_characters() {
    let text = lines(TEXT_HANGUL_TITLE);
    // Eleven syllables and three spaces after `test `: 5 + 33 + 3 bytes, 19 characters.
    assert_eq!(text[2], "test 전원을 켜면 출력이 켜진다");
    assert_eq!(text[2].len(), 41);
    assert_eq!(text[2].chars().count(), 19);
    // Thirteen syllables and five spaces after `  about `: 8 + 39 + 5 bytes, 26 characters.
    assert_eq!(text[3], "  about 출력 상태를 한 번 읽어 확인한다");
    assert_eq!(text[3].len(), 52);
    assert_eq!(text[3].chars().count(), 26);
    assert!(!TEXT_HANGUL_TITLE.contains('\r'));
    assert!(TEXT_HANGUL_TITLE.ends_with('\n'));
    // Line 5 starts at byte 113 (17 + 1 + 42 + 53), and those bytes are 65 characters
    // (17 + 1 + 20 + 27): an offset that was counted in characters is wrong from here on.
    assert_eq!(TEXT_HANGUL_TITLE.find("  main.on"), Some(113));
    assert_eq!(TEXT_HANGUL_TITLE[..113].chars().count(), 65);
}

#[test]
fn comments_and_blanks_holds_each_kind_of_line_that_is_not_a_node() {
    let text = lines(TEXT_COMMENTS_AND_BLANKS);
    assert_eq!(text.len(), 17);
    assert!(!TEXT_COMMENTS_AND_BLANKS.contains('\r'));
    assert!(!TEXT_COMMENTS_AND_BLANKS.contains('\t'));
    let comment_only = |number: usize| text[number - 1].trim_start_matches(' ').starts_with('#');
    // Comment lines: at the start of the file, indented by one level and by three levels, a
    // `#` alone, and at the end of the file.
    for number in [1, 4, 8, 12, 14, 17] {
        assert!(comment_only(number), "line {number}");
    }
    assert_eq!(text[13], "  #");
    // Empty lines, and one line of four spaces.
    assert_eq!(text[2], "");
    assert_eq!(text[6], "");
    assert_eq!(text[9], "    ");
    // Trailing comments after two spaces, four spaces and one space.
    assert!(text[1].starts_with("uses supply main  # "));
    assert!(text[8].starts_with("  main.on    # "));
    assert!(text[10].starts_with("    within 1 s # "));
    assert!(text[12].starts_with("      expect main.current < 0.5 A # "));
    // `#` after a space on the two lines whose text runs to the end of the line.
    assert_eq!(
        text[4],
        "test Comments and blank lines # in a title the mark is a letter"
    );
    assert_eq!(text[5], "  about first line # also a letter here");
    // The first indented line of the file is a comment line, with two spaces.
    let first_indented = text.iter().position(|line| line.starts_with(' '));
    assert_eq!(first_indented, Some(3));
    assert_eq!(text[3], "  # 들여쓴 주석 줄");
}

/// The text without its byte order mark and its carriage returns, as an LF document.
fn without_mark_and_carriage_returns(text: &str) -> TextDocument {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    document_lf(&text.replace("\r\n", "\n"))
}

fn check_names_every_line(document: &TextDocument, script: &Script) {
    let built: Vec<usize> = nodes(script)
        .into_iter()
        .map(|node| line_number(document, node))
        .collect();
    assert_eq!(built, lines_with_a_node(document));
    assert!(script.diagnostics.is_empty());
}

#[test]
fn the_script_of_bom_crlf_names_every_line_of_the_file() {
    let document = without_mark_and_carriage_returns(TEXT_BOM_CRLF);
    let script = script_bom_crlf(&document);
    check_names_every_line(&document, &script);
    assert_eq!(script.indent_unit, Some(2));
    // Line 1 is the version line, and its number is the token after `hbt `.
    let NodeKind::Version(version) = &script.nodes[0].kind else {
        panic!("line 1 is not a version line: {:?}", script.nodes[0]);
    };
    assert_eq!(version.value, 1);
    assert_eq!(written(&document, version.range), "1");
    assert_eq!(written(&document, script.nodes[0].range), "hbt 1");
    // Line 2 asks for one group.
    let NodeKind::Uses(uses) = &script.nodes[1].kind else {
        panic!("line 2 is not a uses line: {:?}", script.nodes[1]);
    };
    assert_eq!(uses.needs.len(), 1);
    assert_eq!(written(&document, uses.needs[0].range), "protection");
}

#[test]
fn the_script_of_mixed_endings_names_every_line_of_the_file() {
    let document = without_mark_and_carriage_returns(TEXT_MIXED_ENDINGS);
    let script = script_mixed_endings(&document);
    check_names_every_line(&document, &script);
    assert_eq!(script.indent_unit, Some(2));
    // Line 7 is the window with a delay, a length and `full`.
    let window = nodes(&script)
        .into_iter()
        .find(|node| line_number(&document, node) == 7)
        .unwrap();
    let NodeKind::Within(within) = &window.kind else {
        panic!("line 7 is not a window: {window:?}");
    };
    let delay = within.delay.as_ref().unwrap();
    assert_eq!(written(&document, delay.range), "100 ms");
    assert_eq!(written(&document, within.length.range), "1 s");
    assert_eq!(written(&document, within.full.unwrap()), "full");
    assert_eq!(
        written(&document, window.range),
        "within 100 ms .. 1 s full"
    );
}
