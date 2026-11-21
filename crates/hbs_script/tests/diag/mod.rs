//! The diagnostic corpus (`fixtures/s1/script/diag/`) as data: the form of every `.diag`
//! file, the position of every entry against its byte offset, and the text every range
//! covers, against a table written by hand from the description document
//! (`docs/interfaces/hbs_script.md`, sections 3 to 7).
//!
//! Nothing here parses a script. This corpus is retired from the package S2-N4a on
//! (description document, section 27.5): the parser of contract 22 reads its later forms as
//! typed lines, so the module `reference` holds the diagnostics of `parse` against the corpus
//! of contract 22. The files stay as a frozen stage-1 reference, and so does this check of
//! them as data: the cutover package S2-CX deleted neither, and no package does
//! (`fixtures/README.md` addendum 5, S2-C decisions 52).

use hbs_schema::{Layer, Severity};
use hbs_script::fixtures::{DIAG_CASES, DiagCase, diag_case};
use hbs_text::Position;
use hbs_text::fixtures::document_lf;

use crate::support::{lines, range, written};

/// The sixteen kinds of contract 15, `not-supported-yet` among them: the names this corpus
/// was written with (section 7).
const CONTRACT_15_KINDS: [&str; 16] = [
    "version-unknown",
    "title-duplicate",
    "section-order",
    "unknown-keyword",
    "number-invalid",
    "line-invalid",
    "tab-in-indent",
    "tab-in-line",
    "space-not-ascii",
    "quote-not-ascii",
    "conflict-marker",
    "indent-not-multiple",
    "indent-jump",
    "orphan-indent",
    "child-not-allowed",
    "not-supported-yet",
];

/// One line of a `.diag` file.
#[derive(Debug)]
struct Entry<'a> {
    line: usize,
    column: usize,
    severity: Severity,
    layer: Layer,
    kind: &'a str,
    start: usize,
    end: usize,
}

/// Reads `<line>:<column> <severity> <layer> <kind> <start>..<end>`. The line is written
/// back from the parts and must come out the same, so a second space, a leading zero or a
/// sign is not let through.
fn entry(text: &str) -> Entry<'_> {
    fn number(digits: &str, text: &str) -> usize {
        digits
            .parse()
            .unwrap_or_else(|_| panic!("`{digits}` in `{text}` is not a number"))
    }
    let fields: Vec<&str> = text.split(' ').collect();
    let [position, severity, layer, kind, bytes] = fields[..] else {
        panic!("`{text}` does not have five fields");
    };
    let (Some((line, column)), Some((start, end))) =
        (position.split_once(':'), bytes.split_once(".."))
    else {
        panic!("`{text}` has no `line:column` or no `start..end`");
    };
    let (Some(severity), Some(layer)) = (Severity::parse(severity), Layer::parse(layer)) else {
        panic!("`{text}` has a severity or a layer that is not a spelling of the contract");
    };
    let entry = Entry {
        line: number(line, text),
        column: number(column, text),
        severity,
        layer,
        kind,
        start: number(start, text),
        end: number(end, text),
    };
    let written_back = format!(
        "{}:{} {} {} {} {}..{}",
        entry.line,
        entry.column,
        entry.severity.as_str(),
        entry.layer.as_str(),
        entry.kind,
        entry.start,
        entry.end
    );
    assert_eq!(written_back, text);
    entry
}

fn entries(case: &DiagCase) -> Vec<Entry<'static>> {
    lines(case.diag).into_iter().skip(1).map(entry).collect()
}

/// The names of the cases, in the order of the corpus: one per kind, then the six cases the
/// plan names.
const CASE_NAMES: [&str; 22] = [
    "version_unknown",
    "title_duplicate",
    "section_order",
    "unknown_keyword",
    "number_invalid",
    "line_invalid",
    "tab_in_indent",
    "tab_in_line",
    "space_not_ascii",
    "quote_not_ascii",
    "conflict_marker",
    "indent_not_multiple",
    "indent_jump",
    "orphan_indent",
    "child_not_allowed",
    "not_supported_yet",
    "broken_head",
    "later_keywords",
    "vendor_action",
    "bare_source",
    "primary_value",
    "number_forms",
];

/// The layer of each kind (description document, section 7).
fn layer_of(kind: &str) -> Layer {
    match kind {
        "version-unknown" | "unknown-keyword" | "number-invalid" | "line-invalid"
        | "tab-in-indent" | "tab-in-line" | "space-not-ascii" | "quote-not-ascii"
        | "conflict-marker" | "not-supported-yet" => Layer::Syntax,
        "title-duplicate"
        | "section-order"
        | "indent-not-multiple"
        | "indent-jump"
        | "orphan-indent"
        | "child-not-allowed" => Layer::Structure,
        other => panic!("`{other}` is not a kind of this crate that a reference may hold"),
    }
}

/// What each reference says, written by hand: the line, the kind, and the text the range
/// covers. `S` is `not-supported-yet`.
fn expected(name: &str) -> Vec<(usize, &'static str, &'static str)> {
    const S: &str = "not-supported-yet";
    match name {
        "version_unknown" => vec![(1, "version-unknown", "2")],
        "title_duplicate" => vec![
            (9, "title-duplicate", "Output switches on"),
            (12, "title-duplicate", "Output switches off"),
        ],
        "section_order" => vec![
            (6, "section-order", "about 준비 뒤에 온 설명"),
            (8, "section-order", "setup"),
            (12, "section-order", "main.off"),
            (13, "section-order", "uses supply aux"),
            (14, "section-order", "hbt 1"),
        ],
        "unknown_keyword" => vec![
            (3, "unknown-keyword", "tset"),
            (7, "unknown-keyword", "expext"),
            (8, "unknown-keyword", "main"),
            (9, "unknown-keyword", "Main.On."),
            (10, "unknown-keyword", "voltage=12V"),
        ],
        "number_invalid" => vec![
            (4, "number-invalid", "012V"),
            (5, "number-invalid", "5.V"),
            (6, "number-invalid", ".5V"),
            (7, "number-invalid", "00"),
            (8, "number-invalid", "1."),
        ],
        "line_invalid" => vec![
            (1, "line-invalid", "uses supply"),
            (2, "line-invalid", "uses supply main extra"),
            (5, "line-invalid", "main.set voltage="),
            (6, "line-invalid", "main.set voltage=12V 2A"),
            (7, "line-invalid", "wait"),
            (8, "line-invalid", "wait 100 ms 200 ms"),
            (9, "line-invalid", "within 1 s 2 s"),
            (10, "line-invalid", "expect main.output =="),
            (11, "line-invalid", "expect main.current in 0.1 A"),
            (12, "line-invalid", "teardown now"),
        ],
        "tab_in_indent" => vec![(4, "tab-in-indent", "\t")],
        "tab_in_line" => vec![(5, "tab-in-line", "\t"), (7, "tab-in-line", "\t")],
        "space_not_ascii" => vec![
            (5, "space-not-ascii", "\u{a0}"),
            (6, "space-not-ascii", "\u{3000}"),
        ],
        "quote_not_ascii" => vec![
            (6, "quote-not-ascii", "\u{201c}"),
            (7, "quote-not-ascii", "\u{2018}"),
            (8, S, "\"따옴표 안의 \u{201c}둥근 따옴표\u{201d}는 글자다\""),
        ],
        "conflict_marker" => vec![
            (5, "conflict-marker", "<<<<<<<"),
            (7, "conflict-marker", "======="),
            (9, "conflict-marker", ">>>>>>>"),
        ],
        "indent_not_multiple" => vec![(5, "indent-not-multiple", "main.on")],
        "indent_jump" => vec![(5, "indent-jump", "within 1 s")],
        "orphan_indent" => vec![(5, "orphan-indent", "within 1 s")],
        "child_not_allowed" => vec![
            (2, "child-not-allowed", "main.on"),
            (6, "child-not-allowed", "main.on"),
            (8, "child-not-allowed", "wait 100 ms"),
            (10, "child-not-allowed", "main.off"),
            (12, "child-not-allowed", "main.off"),
            (14, "child-not-allowed", "main.on"),
            (15, "child-not-allowed", "uses supply aux"),
            (16, "child-not-allowed", "main.off"),
        ],
        "not_supported_yet" => vec![
            (2, S, "uses acme.chamber box"),
            (6, S, "voltage=12V"),
            (7, S, "limit=2A"),
            (8, S, "$dut.rail.vbat.nominal"),
            (9, S, "\"BOOT OK\""),
            (10, S, "$settle"),
            (11, S, "wait until main.output == on timeout 1 s"),
            (14, S, "expect main.current in 0.1 A .. 0.5 A for 200 ms"),
            (15, S, "expect main.voltage == 12 V +- 100 mV"),
            (16, S, "expect box.line contains \"BOOT OK\""),
            (17, S, "expect box.line matches 'BOOT*'"),
            (18, S, "expect box.frame id=0x123"),
            (19, S, "expect call acme.adc_read ch=1 in 1.1 V .. 1.3 V"),
            (20, S, "expect $v_fw == 3300 mV"),
        ],
        "broken_head" => vec![(3, "unknown-keyword", "tset")],
        "later_keywords" => vec![
            (2, S, "import 'groups/power.hbt'"),
            (3, S, "group power_up"),
            (6, S, "param psu supply"),
            (9, S, "id later_keywords"),
            (10, S, "tags smoke power"),
            (11, S, "duts board_a board_b"),
            (12, S, "needs sleep_mode"),
            (13, S, "on fail continue"),
            (14, S, "watch never main.output == tripped"),
            (15, S, "step Apply power"),
            (17, S, "let v = main.voltage"),
            (18, S, "call power_up psu=main"),
            (19, S, "start main.log as trace"),
            (20, S, "stop trace"),
            (21, S, "attach trace"),
            (22, S, "repeat 3"),
            (24, S, "for each v"),
            (26, S, "in 9 V, 12 V"),
            (29, S, "never main.output == off"),
        ],
        "vendor_action" => vec![(4, S, "main.acme.ramp rate=1V")],
        "bare_source" => vec![
            (6, S, "expect main.output"),
            (7, S, "always main.output"),
            (8, S, "expect main.output"),
        ],
        "primary_value" => Vec::new(),
        "number_forms" => vec![(10, S, "0x0C"), (11, S, "0b1100"), (12, S, "12_000mV")],
        other => panic!("no expectation was written for the case `{other}`"),
    }
}

#[test]
fn the_corpus_holds_the_twenty_two_cases_by_name_and_in_order() {
    let names: Vec<&str> = DIAG_CASES.iter().map(|case| case.name).collect();
    assert_eq!(names, CASE_NAMES);
    for name in CASE_NAMES {
        assert_eq!(diag_case(name).name, name);
    }
}

#[test]
#[should_panic(
    expected = "hbs_script::fixtures::diag_case: the diagnostic corpus has no case `missing`"
)]
fn diag_case_refuses_a_name_the_corpus_does_not_have() {
    diag_case("missing");
}

#[test]
fn every_script_of_the_corpus_is_lf_text_without_byte_order_mark() {
    for case in DIAG_CASES {
        assert!(!case.text.starts_with('\u{feff}'), "{}", case.name);
        assert!(!case.text.contains('\r'), "{}", case.name);
        assert!(case.text.ends_with('\n'), "{}", case.name);
    }
}

#[test]
fn every_reference_starts_with_the_version_line_and_has_one_entry_per_line() {
    for case in DIAG_CASES {
        assert!(!case.diag.contains('\r'), "{}", case.name);
        assert!(case.diag.ends_with('\n'), "{}", case.name);
        let text = lines(case.diag);
        assert_eq!(text[0], "hbs-diag 1", "{}", case.name);
        // `entry` stops on a line that is not exactly of the form.
        assert_eq!(entries(&case).len(), text.len() - 1, "{}", case.name);
    }
}

#[test]
fn entries_are_sorted_by_start_and_no_two_start_at_the_same_byte() {
    for case in DIAG_CASES {
        let entries = entries(&case);
        for pair in entries.windows(2) {
            assert!(pair[0].start < pair[1].start, "{}: {pair:?}", case.name);
        }
        for entry in &entries {
            assert!(entry.start < entry.end, "{}: {entry:?}", case.name);
        }
    }
}

#[test]
fn every_entry_is_an_error_of_a_kind_of_contract_15_in_the_layer_of_that_kind() {
    for case in DIAG_CASES {
        for entry in entries(&case) {
            assert_eq!(entry.severity, Severity::Error, "{}: {entry:?}", case.name);
            assert!(
                CONTRACT_15_KINDS.contains(&entry.kind),
                "{}: {entry:?}",
                case.name
            );
            assert_eq!(
                entry.layer,
                layer_of(entry.kind),
                "{}: {entry:?}",
                case.name
            );
        }
    }
}

/// The line and the column are those of the start of the range: the column counts
/// characters, the range counts bytes.
#[test]
fn the_position_of_every_entry_is_the_position_of_its_first_byte() {
    for case in DIAG_CASES {
        let document = document_lf(case.text);
        for entry in entries(&case) {
            assert_eq!(
                document.position(entry.start),
                Some(Position {
                    line: entry.line,
                    column: entry.column
                }),
                "{}: {entry:?}",
                case.name
            );
            let content = document.lines()[entry.line - 1].content;
            assert!(entry.end <= content.end, "{}: {entry:?}", case.name);
        }
    }
}

#[test]
fn every_range_covers_the_text_written_for_it_by_hand() {
    for case in DIAG_CASES {
        let document = document_lf(case.text);
        let listed: Vec<(usize, &str, &str)> = entries(&case)
            .iter()
            .map(|entry| {
                (
                    entry.line,
                    entry.kind,
                    written(&document, range(entry.start, entry.end)),
                )
            })
            .collect();
        assert_eq!(listed, expected(case.name), "{}", case.name);
    }
}

/// Plan, contract 15: one case per kind of contract 15.
#[test]
fn every_kind_has_the_case_named_after_it() {
    for name in CONTRACT_15_KINDS {
        let case = diag_case(&name.replace('-', "_"));
        assert!(
            entries(&case).iter().any(|entry| entry.kind == name),
            "the case {} holds no {name}",
            case.name
        );
    }
}

#[test]
fn a_column_counts_characters_where_a_range_counts_bytes() {
    // `  about 준비 뒤에 온 설명`, line 6 of `section_order`: the range is the 30 bytes
    // from `about` to the end of the line, which are 16 characters.
    let section = entries(&diag_case("section_order"));
    assert_eq!((section[0].start, section[0].end), (89, 119));
    assert_eq!((section[0].line, section[0].column), (6, 3));
    // `  expect uart.line contains ‘BOOT OK’`, line 7 of `quote_not_ascii`: the lines
    // before it hold characters of three bytes, and the mark itself is three bytes.
    let quotes = entries(&diag_case("quote_not_ascii"));
    assert_eq!((quotes[1].line, quotes[1].column), (7, 29));
    assert_eq!(quotes[1].end - quotes[1].start, 3);
    // The no-break space is two bytes and the ideographic space is three.
    let spaces = entries(&diag_case("space_not_ascii"));
    assert_eq!(spaces[0].end - spaces[0].start, 2);
    assert_eq!(spaces[1].end - spaces[1].start, 3);
}

/// Design 6.2: a tab at the start of lines is one diagnostic per file.
#[test]
fn tab_in_indent_has_three_lines_that_start_with_a_tab_and_one_entry() {
    let case = diag_case("tab_in_indent");
    let with_tab = lines(case.text)
        .into_iter()
        .filter(|line| line.starts_with('\t'))
        .count();
    assert_eq!(with_tab, 3);
    let entries = entries(&case);
    assert_eq!(entries.len(), 1);
    // The range is the indentation of the first of them: the one tab at the start of line 4.
    assert_eq!((entries[0].line, entries[0].column), (4, 1));
    assert_eq!(entries[0].end - entries[0].start, 1);
}

/// Design 6.2: the lines under a broken head line are held by the one diagnostic of the
/// head line. Each of these lines would have a diagnostic of its own anywhere else.
#[test]
fn broken_head_has_one_entry_for_a_block_whose_lines_are_broken_too() {
    let case = diag_case("broken_head");
    let text = lines(case.text);
    assert_eq!(text[2], "tset Misspelled keyword on a head line");
    assert_eq!(text[4], "    main.set voltage=012V limit=2A");
    assert_eq!(text[5], "     main.on");
    assert_eq!(text[6], "  repeat 3");
    assert_eq!(text[7], "    exqect main.output == on");
    assert_eq!(entries(&case).len(), 1);
}

/// Plan, contract 15: `later_keywords` holds every head keyword outside the subset once.
#[test]
fn later_keywords_starts_one_line_with_each_keyword_outside_the_subset() {
    let later = [
        "import", "group", "param", "id", "tags", "duts", "needs", "on", "watch", "step", "let",
        "call", "start", "stop", "attach", "repeat", "for", "in", "never",
    ];
    let case = diag_case("later_keywords");
    let document = document_lf(case.text);
    let mut heads: Vec<&str> = entries(&case)
        .iter()
        .map(|entry| {
            let text = written(&document, range(entry.start, entry.end));
            text.split(' ').next().unwrap()
        })
        .collect();
    let mut expected = later.to_vec();
    heads.sort_unstable();
    expected.sort_unstable();
    assert_eq!(heads, expected);
    assert_eq!(later.len(), 19);
}

#[test]
fn primary_value_has_no_entry() {
    assert_eq!(diag_case("primary_value").diag, "hbs-diag 1\n");
}

#[test]
fn the_cases_of_bytes_hold_the_bytes_they_are_named_after() {
    let text = |name: &str| diag_case(name).text;
    assert!(text("tab_in_indent").contains("\n\tmain.set"));
    assert!(text("tab_in_line").contains("main.set\tvoltage"));
    assert!(text("tab_in_line").contains("wait 100\tms"));
    assert!(text("space_not_ascii").contains("main.set\u{a0}voltage"));
    assert!(text("space_not_ascii").contains("wait 100\u{3000}ms"));
    assert!(text("quote_not_ascii").contains("text=\u{201c}BOOT\u{201d}"));
    assert!(text("quote_not_ascii").contains("contains \u{2018}BOOT OK\u{2019}"));
    let markers: Vec<&str> = lines(text("conflict_marker"))
        .into_iter()
        .filter(|line| !line.starts_with([' ', 'u', 't']) && !line.is_empty())
        .collect();
    assert_eq!(markers, ["<<<<<<< HEAD", "=======", ">>>>>>> feature"]);
    // The lines that hold such a byte inside a title, a quoted text or a comment have no
    // entry: the references list the lines 5 and 7, 5 and 6, and 6 to 8.
    assert!(text("tab_in_line").contains("about 설명\t안의"));
    assert!(text("tab_in_line").contains("# 주석\t안의"));
    assert!(text("space_not_ascii").contains("안의\u{3000}전각"));
    assert!(text("space_not_ascii").contains("# 주석 안의\u{a0}공백"));
    assert!(text("quote_not_ascii").contains("about 제목 안의 \u{201c}둥근"));
}
