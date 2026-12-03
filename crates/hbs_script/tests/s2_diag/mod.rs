//! The diagnostic corpus of contract 22 (`fixtures/s2/script/diag/`) and the script-layer
//! lines of the error corpus as data: the form of every `.diag` file, the position of every
//! entry against its byte offset, and the text every range covers, against a table written by
//! hand from the description document (`docs/interfaces/hbs_script.md`, sections 17 to 21).
//!
//! Nothing here parses a script. The module `reference` holds the diagnostics of `parse`
//! against these files.

use hbs_schema::{Layer, Severity};
use hbs_script::fixtures::{
    DiagCase, ERRORS_BOOT_SCRIPT_DIAG, ERRORS_CYCLE_SCRIPT_DIAG, S2_DIAG_CASES, TEXT_ERRORS_BOOT,
    TEXT_ERRORS_CYCLE, s2_diag_case,
};
use hbs_text::Position;
use hbs_text::fixtures::document_lf;

use crate::kind::NAMES;
use crate::support::{lines, range, written};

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
/// back from the parts and must come out the same.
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

fn entries(diag: &str) -> Vec<Entry<'_>> {
    lines(diag).into_iter().skip(1).map(entry).collect()
}

/// The cases in the order of the corpus: one per kind of the description document, section
/// 20 (the kinds of contract 15 first, the two of package FX-ASK1 last), then four cases that
/// hold several forms.
const CASE_NAMES: [&str; 35] = [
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
    "always_needs_window",
    "empty_window",
    "unit_not_ascii",
    "unit_on_radix",
    "escape_invalid",
    "then_reserved",
    "window_not_attached",
    "never_needs_window",
    "hold_needs_window",
    "hold_not_allowed",
    "empty_block",
    "step_in_step",
    "id_duplicate",
    "depth_limit",
    "ask_in_window",
    "operator_in_window",
    "broken_head",
    "number_forms",
    "forms_all",
    "keywords_as_names",
];

/// The layer and the severity of each kind (description document, section 20).
fn layer_and_severity(kind: &str) -> (Layer, Severity) {
    match kind {
        "version-unknown" | "unknown-keyword" | "number-invalid" | "line-invalid"
        | "tab-in-indent" | "tab-in-line" | "space-not-ascii" | "quote-not-ascii"
        | "conflict-marker" | "unit-not-ascii" | "unit-on-radix" | "escape-invalid"
        | "then-reserved" => (Layer::Syntax, Severity::Error),
        "title-duplicate"
        | "section-order"
        | "indent-not-multiple"
        | "indent-jump"
        | "orphan-indent"
        | "child-not-allowed"
        | "always-needs-window"
        | "empty-window"
        | "never-needs-window"
        | "hold-needs-window"
        | "hold-not-allowed"
        | "empty-block"
        | "step-in-step"
        | "id-duplicate"
        | "depth-limit"
        | "ask-in-window"
        | "operator-in-window" => (Layer::Structure, Severity::Error),
        "window-not-attached" => (Layer::Structure, Severity::Warning),
        other => panic!("`{other}` is not a kind a reference of contract 22 may hold"),
    }
}

/// What each reference says, written by hand: the line, the kind, and the text the range
/// covers (the first place of that text in the line).
fn expected(name: &str) -> Vec<(usize, &'static str, &'static str)> {
    match name {
        "version_unknown" => vec![(1, "version-unknown", "2")],
        "title_duplicate" => vec![
            (9, "title-duplicate", "Output switches on"),
            (12, "title-duplicate", "Output switches off"),
        ],
        "section_order" => vec![
            (4, "section-order", "import 'lib.hbt'"),
            (8, "section-order", "param psu supply"),
            (13, "section-order", "tags late"),
            (17, "section-order", "limit=2A"),
            (20, "section-order", "in 1 V"),
            (23, "section-order", "main.off"),
            (24, "section-order", "teardown"),
            (26, "section-order", "hbt 1"),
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
            (9, "number-invalid", "-0x0C"),
            (10, "number-invalid", "0b102"),
            (11, "number-invalid", "0x100000000000000000000000000000000"),
        ],
        "line_invalid" => vec![
            (1, "line-invalid", "uses supply"),
            (2, "line-invalid", "uses supply main extra"),
            (3, "line-invalid", "import \"lib.hbt\""),
            (6, "line-invalid", "param psu"),
            (10, "line-invalid", "on fail maybe"),
            (11, "line-invalid", "tags"),
            (12, "line-invalid", "watch sometimes main.output == on"),
            (13, "line-invalid", "main.set voltage="),
            (14, "line-invalid", "main.set voltage=12V 2A"),
            (15, "line-invalid", "wait"),
            (16, "line-invalid", "wait until main.output == on"),
            (17, "line-invalid", "within 1 s 2 s"),
            (18, "line-invalid", "expect main.output =="),
            (19, "line-invalid", "let v main.voltage"),
            (20, "line-invalid", "start main.log trace"),
            (21, "line-invalid", "repeat"),
            (22, "line-invalid", "for each"),
            (23, "line-invalid", "stop"),
            (24, "line-invalid", "teardown now"),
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
            (7, "child-not-allowed", "group inner"),
            (11, "child-not-allowed", "main.on"),
            (13, "child-not-allowed", "step Not here"),
            (15, "child-not-allowed", "repeat 2"),
            (18, "child-not-allowed", "wait 100 ms"),
            (20, "child-not-allowed", "main.off"),
            (22, "child-not-allowed", "main.off"),
            (24, "child-not-allowed", "main.on"),
            (25, "child-not-allowed", "uses supply aux"),
            (26, "child-not-allowed", "in 1 V"),
            (27, "child-not-allowed", "import 'lib.hbt'"),
            (
                29,
                "child-not-allowed",
                "watch never main.output == tripped",
            ),
            (30, "child-not-allowed", "main.off"),
        ],
        "always_needs_window" => vec![
            (5, "always-needs-window", "always main.output == on"),
            (
                9,
                "always-needs-window",
                "always main.voltage in 11 V .. 13 V",
            ),
            (11, "always-needs-window", "always main.output == on"),
        ],
        "empty_window" => vec![
            (5, "empty-window", "within 1 s"),
            (9, "empty-window", "within 1 s"),
        ],
        "unit_not_ascii" => vec![
            (5, "unit-not-ascii", "\u{b5}A"),
            (7, "unit-not-ascii", "k\u{2126}"),
            (8, "unit-not-ascii", "\u{2103}"),
            (9, "unit-not-ascii", "\u{3bc}s"),
        ],
        "unit_on_radix" => vec![(5, "unit-on-radix", "V"), (6, "unit-on-radix", "ms")],
        "escape_invalid" => vec![(5, "escape-invalid", "\\p"), (6, "escape-invalid", "\\x80")],
        "then_reserved" => vec![(6, "then-reserved", "then")],
        "window_not_attached" => vec![(6, "window-not-attached", "within 3 s")],
        "never_needs_window" => vec![
            (7, "never-needs-window", "never main.output == tripped"),
            (9, "never-needs-window", "never main.voltage > 13 V"),
        ],
        "hold_needs_window" => vec![(7, "hold-needs-window", "for 200 ms")],
        "hold_not_allowed" => vec![
            (7, "hold-not-allowed", "for 200 ms"),
            (8, "hold-not-allowed", "for 1 s"),
        ],
        "empty_block" => vec![
            (4, "empty-block", "step Nothing here"),
            (7, "empty-block", "repeat 3"),
            (8, "empty-block", "for each v"),
        ],
        "step_in_step" => vec![
            (6, "step-in-step", "step Inner"),
            (9, "step-in-step", "step Repeated"),
        ],
        "id_duplicate" => vec![(8, "id-duplicate", "boot_check")],
        "depth_limit" => vec![(19, "depth-limit", "main.on")],
        "ask_in_window" => vec![(6, "ask-in-window", "ask \"Is the LED green?\"")],
        "operator_in_window" => vec![(6, "operator-in-window", "operator \"Press the button\"")],
        "broken_head" => vec![(3, "unknown-keyword", "tset")],
        "number_forms" | "forms_all" | "keywords_as_names" => Vec::new(),
        other => panic!("no expectation was written for the case `{other}`"),
    }
}

/// The script-layer lines of `fixtures/s2/errors/boot.hbt`, by hand: the three lines of
/// design 6.9 that this crate gives.
fn expected_errors_boot() -> Vec<(usize, &'static str, &'static str)> {
    vec![
        (14, "tab-in-line", "\t"),
        (16, "window-not-attached", "within 3 s"),
        (20, "orphan-indent", "expect uart.line contains \"READY\""),
    ]
}

/// The checks every reference passes: its form, the order of its entries, the layer and
/// severity of each kind, the position of each start, and the text each range covers.
fn check_reference(name: &str, text: &str, diag: &str, hand: Vec<(usize, &str, &str)>) {
    assert!(!diag.contains('\r'), "{name}");
    assert!(diag.ends_with('\n'), "{name}");
    assert_eq!(lines(diag)[0], "hbs-diag 1", "{name}");
    let entries = entries(diag);
    assert_eq!(entries.len(), lines(diag).len() - 1, "{name}");
    for pair in entries.windows(2) {
        assert!(pair[0].start < pair[1].start, "{name}: {pair:?}");
    }
    let document = document_lf(text);
    let mut listed = Vec::new();
    for entry in &entries {
        assert!(entry.start < entry.end, "{name}: {entry:?}");
        assert_eq!(
            (entry.layer, entry.severity),
            layer_and_severity(entry.kind),
            "{name}: {entry:?}"
        );
        assert_eq!(
            document.position(entry.start),
            Some(Position {
                line: entry.line,
                column: entry.column
            }),
            "{name}: {entry:?}"
        );
        let content = document.lines()[entry.line - 1].content;
        assert!(entry.end <= content.end, "{name}: {entry:?}");
        let covered = written(&document, range(entry.start, entry.end));
        let line_text = written(&document, content);
        let first = line_text
            .find(covered)
            .unwrap_or_else(|| panic!("{name}: {entry:?}"));
        assert_eq!(
            content.start + first,
            entry.start,
            "{name}: the range is not the first place of `{covered}` in its line"
        );
        listed.push((entry.line, entry.kind, covered));
    }
    assert_eq!(listed, hand, "{name}");
}

#[test]
fn the_corpus_holds_the_thirty_five_cases_by_name_and_in_order() {
    let names: Vec<&str> = S2_DIAG_CASES.iter().map(|case| case.name).collect();
    assert_eq!(names, CASE_NAMES);
    for name in CASE_NAMES {
        assert_eq!(s2_diag_case(name).name, name);
    }
}

#[test]
#[should_panic(
    expected = "hbs_script::fixtures::s2_diag_case: the diagnostic corpus of contract 22 has no case `missing`"
)]
fn s2_diag_case_refuses_a_name_the_corpus_does_not_have() {
    s2_diag_case("missing");
}

#[test]
fn every_script_of_the_corpus_is_lf_text_without_byte_order_mark() {
    for case in S2_DIAG_CASES {
        assert!(!case.text.starts_with('\u{feff}'), "{}", case.name);
        assert!(!case.text.contains('\r'), "{}", case.name);
        assert!(case.text.ends_with('\n'), "{}", case.name);
    }
}

#[test]
fn every_reference_is_the_hand_table_at_the_right_positions() {
    for DiagCase { name, text, diag } in S2_DIAG_CASES {
        check_reference(name, text, diag, expected(name));
    }
}

/// Section 20: one case per kind of this crate, named after it.
#[test]
fn every_kind_of_contract_22_has_the_case_named_after_it() {
    // The three kinds of the slot forms (contract change SLOT-C, `hbs_script.md` 32.4) have one
    // hand file of their own, `fixtures/s13/slot/syntax/refused.hbt`, that `slot_forms` reads
    // against its `.diag`.
    let slot_forms = ["slot-not-first", "then-needs-expect", "at-end-needs-slot"];
    for (_, kind) in NAMES {
        if slot_forms.contains(&kind) {
            continue;
        }
        let case = s2_diag_case(&kind.replace('-', "_"));
        assert!(
            entries(case.diag).iter().any(|entry| entry.kind == kind),
            "the case {} holds no {kind}",
            case.name
        );
    }
}

/// A case has a line without the finding beside its lines with it: the reference does not
/// cover every node line of the case.
#[test]
fn every_case_has_a_node_line_without_a_finding() {
    for case in S2_DIAG_CASES {
        let document = document_lf(case.text);
        let found: Vec<usize> = entries(case.diag).iter().map(|entry| entry.line).collect();
        let quiet = crate::support::lines_with_a_node(&document)
            .into_iter()
            .any(|line| !found.contains(&line));
        assert!(quiet, "{}", case.name);
    }
}

/// The cases that the corpus copies from stage 1 have the stage-1 text: their forms read the
/// same under the whole grammar.
#[test]
fn the_cases_copied_from_stage_one_have_the_stage_one_text() {
    use hbs_script::fixtures::diag_case;
    for name in [
        "version_unknown",
        "title_duplicate",
        "unknown_keyword",
        "tab_in_indent",
        "tab_in_line",
        "space_not_ascii",
        "quote_not_ascii",
        "conflict_marker",
        "indent_not_multiple",
        "indent_jump",
        "orphan_indent",
        "broken_head",
        "number_forms",
    ] {
        assert_eq!(s2_diag_case(name).text, diag_case(name).text, "{name}");
    }
}

/// `depth_limit`: line 19 stands at depth 16 (`MAX_DEPTH`), every line before it in the
/// test one level deeper than the one before.
#[test]
fn depth_limit_holds_a_line_at_the_bound_and_one_under_it() {
    let text = lines(s2_diag_case("depth_limit").text);
    assert_eq!(text.len(), 21);
    for (number, line) in text.iter().enumerate().skip(3).take(15) {
        assert_eq!(*line, format!("{}repeat 2", "  ".repeat(number - 2)));
    }
    assert_eq!(
        text[18],
        format!("{}main.on", " ".repeat(2 * hbs_script::MAX_DEPTH))
    );
    assert_eq!(
        text[19],
        format!("{}within 1 s", " ".repeat(2 * hbs_script::MAX_DEPTH + 2))
    );
    assert_eq!(text[20], "  main.off");
}

#[test]
fn the_error_corpus_lines_of_this_crate_are_the_hand_table_at_the_right_positions() {
    check_reference(
        "errors/boot",
        TEXT_ERRORS_BOOT,
        ERRORS_BOOT_SCRIPT_DIAG,
        expected_errors_boot(),
    );
    check_reference(
        "errors/cycle",
        TEXT_ERRORS_CYCLE,
        ERRORS_CYCLE_SCRIPT_DIAG,
        Vec::new(),
    );
}
