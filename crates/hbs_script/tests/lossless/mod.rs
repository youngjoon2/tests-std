//! The byte cases (`fixtures/s1/script/lossless/`): each file has the byte property it is
//! named after (TS-8), and `parse` reads the real bytes of the two files with CRLF or a byte
//! order mark to their hand-built scripts. The two byte cases of contract 22
//! (`fixtures/s2/script/lossless/`) read from their real bytes too: S3 with a byte order mark
//! and CRLF gives the tokens of S3, and the examples of design 6.8 with mixed endings give
//! their script built here over the real document.
//!
//! These two files have no hand-built document: `hbs_text::fixtures::document_lf` builds LF
//! documents only. Their documents are read here from the real bytes with
//! `TextDocument::parse`, and their scripts are built over that document, so every range
//! below is a range of the real file: the byte order mark and the carriage returns lie
//! outside every node and every token. The three LF byte cases are read in `scripts_read`.

use hbs_schema::fixtures::name;
use hbs_script::fixtures::{
    ScriptBuilder, TEXT_ARGS_AND_IN_LINES, TEXT_BOM_CRLF, TEXT_COMMENTS_AND_BLANKS,
    TEXT_FULL_BOM_CRLF, TEXT_HANGUL_TITLE, TEXT_MIXED_ENDINGS, TEXT_NO_FINAL_NEWLINE, bytes,
    document_s3_cycle, dut, integer, quantity, reference, script_bom_crlf, script_mixed_endings,
    script_s3_cycle,
};
use hbs_script::{NodeKind, ParamType, Radix, Script, TokenClass, parse, tokens as classes};
use hbs_text::TextDocument;

use crate::support::{
    line_number, line_of, lines, lines_with_a_node, nodes, range, tokens, written,
};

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

/// The document of the real bytes of a byte case.
fn real(text: &str) -> TextDocument {
    TextDocument::parse(text.as_bytes())
        .unwrap_or_else(|error| panic!("a byte case is not a text document: {error:?}"))
}

fn check_names_every_line(document: &TextDocument, script: &Script) {
    let built: Vec<usize> = nodes(script)
        .into_iter()
        .map(|node| line_number(document, node))
        .collect();
    assert_eq!(built, lines_with_a_node(document));
    assert!(script.diagnostics.is_empty());
}

/// No node and no token holds a byte of the mark or of a line ending, and every token lies in
/// its node.
fn check_no_range_holds_a_mark_or_an_ending(document: &TextDocument, script: &Script) {
    for node in nodes(script) {
        let line = line_of(document, node);
        assert!(line.content.start <= node.range.start, "{node:?}");
        assert!(node.range.end <= line.content.end, "{node:?}");
        let text = written(document, node.range);
        assert!(!text.contains(['\r', '\n', '\u{feff}']), "{text:?}");
        for token in tokens(node) {
            assert!(node.range.start <= token.start && token.end <= node.range.end);
        }
    }
}

#[test]
fn bom_crlf_reads_from_its_real_bytes_as_its_script() {
    let document = real(TEXT_BOM_CRLF);
    assert_eq!(document.bom(), Some(range(0, 3)));
    let script = script_bom_crlf(&document);
    assert_eq!(parse(&document), script);
    check_no_range_holds_a_mark_or_an_ending(&document, &script);
}

#[test]
fn mixed_endings_reads_from_its_real_bytes_as_its_script() {
    let document = real(TEXT_MIXED_ENDINGS);
    assert_eq!(document.bom(), None);
    let script = script_mixed_endings(&document);
    assert_eq!(parse(&document), script);
    check_no_range_holds_a_mark_or_an_ending(&document, &script);
}

/// Offsets counted by hand from the bytes: the mark is 0..3, and each line ends with two
/// bytes. Line 1 `hbt 1` is 3..8, line 2 starts at 10, line 4 at 47, line 6 at 83 and line 8
/// at 123.
#[test]
fn the_ranges_of_bom_crlf_are_those_of_the_real_bytes() {
    let document = real(TEXT_BOM_CRLF);
    let script = parse(&document);
    // Line 1: `hbt` is 3..6, after the mark; its number is 7..8, before the carriage return.
    let version = &script.nodes[0];
    assert_eq!(version.range, range(3, 8));
    assert_eq!(written(&document, range(3, 6)), "hbt");
    let NodeKind::Version(number) = &version.kind else {
        panic!("line 1 is not a version line: {version:?}");
    };
    assert_eq!((number.value, number.range), (1, range(7, 8)));
    // Line 2: `uses supply main needs protection` is 10..43; `protection` is 33..43.
    let uses = &script.nodes[1];
    assert_eq!(uses.range, range(10, 43));
    let NodeKind::Uses(declared) = &uses.kind else {
        panic!("line 2 is not a uses line: {uses:?}");
    };
    assert_eq!(declared.needs[0].range, range(33, 43));
    // Line 4: the title runs to 70, the byte before the carriage return.
    let test = &script.nodes[2];
    assert_eq!(test.range, range(47, 70));
    // Line 6: `  expect main.output == on` from 83; the condition is 92..109.
    let check = &test.children[1];
    assert_eq!(check.range, range(85, 109));
    let NodeKind::Expect(judge) = &check.kind else {
        panic!("line 6 is not an expect line: {check:?}");
    };
    assert_eq!(judge.condition.range, range(92, 109));
    // Line 8: `    main.off` from 123: `main.off` is 127..135, and the file ends at 137.
    assert_eq!(test.children[2].children[0].range, range(127, 135));
    assert_eq!(document.as_bytes().len(), 137);
}

/// Offsets counted by hand from the bytes. A line that ends with CRLF moves the later lines
/// by one byte more than a line that ends with LF: line 7 starts at 108 and line 8 at 138.
#[test]
fn the_ranges_of_mixed_endings_are_those_of_the_real_bytes() {
    let document = real(TEXT_MIXED_ENDINGS);
    let script = parse(&document);
    // Line 1 ends with CRLF: `uses supply main` is 0..16.
    assert_eq!(script.nodes[0].range, range(0, 16));
    // Line 3 ends with LF: the title is 24..53.
    let test = &script.nodes[1];
    let NodeKind::Test(title) = &test.kind else {
        panic!("line 3 is not a test: {test:?}");
    };
    assert_eq!(title.range, range(24, 53));
    // Line 7, `    within 100 ms .. 1 s full`, from 108.
    let window = &test.children[1].children[0];
    assert_eq!(window.range, range(112, 137));
    let NodeKind::Within(within) = &window.kind else {
        panic!("line 7 is not a window: {window:?}");
    };
    assert_eq!(within.delay.as_ref().unwrap().range, range(119, 125));
    assert_eq!(within.length.range, range(129, 132));
    assert_eq!(within.full, Some(range(133, 137)));
    // Line 8 ends with CRLF: the line is 144..173 and the carriage return is byte 173.
    assert_eq!(window.children[0].range, range(144, 173));
    assert_eq!(document.as_bytes()[173], b'\r');
    // Line 10, `    main.off` from 187, is the last line and ends with LF.
    assert_eq!(test.children[2].children[0].range, range(191, 199));
}

#[test]
fn the_script_of_bom_crlf_names_every_line_of_the_file() {
    let document = real(TEXT_BOM_CRLF);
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
    let document = real(TEXT_MIXED_ENDINGS);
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

/// The class and the text of every token of a document, in document order.
fn classed<'d>(document: &'d TextDocument, script: &Script) -> Vec<(TokenClass, &'d str)> {
    classes(document, script)
        .into_iter()
        .map(|token| (token.class, written(document, token.range)))
        .collect()
}

/// No node and no token of `tokens` holds a byte of the mark or of a line ending.
fn check_no_token_holds_a_mark_or_an_ending(document: &TextDocument, script: &Script) {
    for node in nodes(script) {
        let text = written(document, node.range);
        assert!(!text.contains(['\r', '\n', '\u{feff}']), "{text:?}");
    }
    for (_, text) in classed(document, script) {
        assert!(!text.contains(['\r', '\n', '\u{feff}']), "{text:?}");
    }
}

/// S3 with a byte order mark and CRLF on every line reads without a finding, every node line
/// once, and with the tokens of S3: the same classes over the same texts.
#[test]
fn full_bom_crlf_reads_from_its_real_bytes_as_s3() {
    let document = real(TEXT_FULL_BOM_CRLF);
    assert_eq!(document.bom(), Some(range(0, 3)));
    let script = parse(&document);
    check_names_every_line(&document, &script);
    check_no_token_holds_a_mark_or_an_ending(&document, &script);
    assert_eq!(script.indent_unit, Some(2));
    let s3 = document_s3_cycle();
    assert_eq!(
        classed(&document, &script),
        classed(&s3, &script_s3_cycle())
    );
}

/// The examples of design 6.8 with mixed line endings read to the script built here over the
/// real bytes: the ranges are those of the file, carriage returns outside them.
#[test]
fn args_and_in_lines_reads_from_its_real_bytes_as_its_script() {
    const ABOUT: &str = "\u{c815}\u{aca9} \u{c804}\u{c555}\u{acfc} \u{c804}\u{b958} \u{c81c}\u{d55c}\u{c744} \u{ac78}\u{ace0} \u{cd9c}\u{b825}\u{c744} \u{cf20}\u{b2e4}";
    const LIMIT: &str = "\u{c804}\u{b958} \u{c81c}\u{d55c}";
    let document = real(TEXT_ARGS_AND_IN_LINES);
    let b = ScriptBuilder::new("args_and_in_lines", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.uses(2, "can", "bus", &[]),
        b.group(
            4,
            "power_up",
            vec![
                b.about(5, ABOUT),
                b.param(
                    6,
                    "psu",
                    ParamType::Word(name("supply")),
                    None,
                    None,
                    Vec::new(),
                ),
                b.param(
                    7,
                    "limit",
                    ParamType::Word(name("current")),
                    Some((quantity("0.1 A", 1, 1, "A"), quantity("3 A", 3, 0, "A"))),
                    Some(quantity("2 A", 2, 0, "A")),
                    vec![b.about(8, LIMIT)],
                ),
                b.action(
                    9,
                    "psu",
                    "set",
                    vec![
                        (
                            "voltage",
                            dut("$dut.rail.vbat.nominal", &["rail", "vbat", "nominal"]),
                        ),
                        ("limit", reference("$limit", "limit", None)),
                    ],
                    Vec::new(),
                ),
                b.action(10, "psu", "on", Vec::new(), Vec::new()),
            ],
        ),
        b.test(
            12,
            "Argument lines and in lines",
            vec![
                b.action(
                    13,
                    "bus",
                    "send",
                    Vec::new(),
                    vec![
                        b.argument_line(
                            14,
                            vec![("id", integer("0x18FF50E5", 0x18FF_50E5, Radix::Hex))],
                        ),
                        b.argument_line(
                            15,
                            vec![(
                                "data",
                                bytes("hex\"01 02 03 04 05 06 07 08\"", &[1, 2, 3, 4, 5, 6, 7, 8]),
                            )],
                        ),
                    ],
                ),
                b.for_each(
                    17,
                    "v",
                    Vec::new(),
                    vec![
                        b.in_line(
                            18,
                            vec![quantity("9 V", 9, 0, "V"), quantity("12 V", 12, 0, "V")],
                        ),
                        b.in_line(19, vec![quantity("16 V", 16, 0, "V")]),
                        b.step(
                            20,
                            Some("Supply sweep"),
                            vec![b.action(
                                21,
                                "main",
                                "set",
                                vec![
                                    ("voltage", reference("$v", "v", None)),
                                    ("limit", quantity("2A", 2, 0, "A")),
                                ],
                                Vec::new(),
                            )],
                        ),
                    ],
                ),
            ],
        ),
    ];
    let expected = b.finish(nodes, Some(2));
    let script = parse(&document);
    assert_eq!(script, expected);
    check_no_token_holds_a_mark_or_an_ending(&document, &script);
}
