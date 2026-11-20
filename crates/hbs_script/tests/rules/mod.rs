//! The rules of contract 15, sections 3 to 5 and 7, one by one on small documents written
//! here, and the trees of the cases of the diagnostic corpus, whose references hold only the
//! findings. Each expectation is written by hand from the description document.

use hbs_schema::fixtures::{decimal, name};
use hbs_schema::{Diagnostic, Spanned};
use hbs_script::fixtures::{diag_case, document_primary_value};
use hbs_script::{Action, Keyword, Node, NodeKind, Script, UnsupportedKind, ValueExpr, parse};
use hbs_text::TextDocument;
use hbs_text::fixtures::document_lf;

use crate::support::{line_number, range, written};

fn read(text: &str) -> (TextDocument, Script) {
    let document = document_lf(text);
    let script = parse(&document);
    (document, script)
}

fn label(kind: &NodeKind) -> String {
    match kind {
        NodeKind::Version(_) => "version".to_owned(),
        NodeKind::Uses(_) => "uses".to_owned(),
        NodeKind::Test(_) => "test".to_owned(),
        NodeKind::About(_) => "about".to_owned(),
        NodeKind::Setup => "setup".to_owned(),
        NodeKind::Teardown => "teardown".to_owned(),
        NodeKind::Action(_) => "action".to_owned(),
        NodeKind::Within(_) => "within".to_owned(),
        NodeKind::Expect(_) => "expect".to_owned(),
        NodeKind::Always(_) => "always".to_owned(),
        NodeKind::Wait(_) => "wait".to_owned(),
        NodeKind::Unsupported(UnsupportedKind::Keyword(keyword)) => format!("{keyword:?}"),
        NodeKind::Unsupported(UnsupportedKind::ArgumentLine) => "argument line".to_owned(),
        NodeKind::Unsupported(UnsupportedKind::VendorAction) => "vendor action".to_owned(),
        NodeKind::Unsupported(UnsupportedKind::Form) => "later form".to_owned(),
        NodeKind::Broken => "broken".to_owned(),
        NodeKind::Uninterpreted => "uninterpreted".to_owned(),
        other => panic!("a kind this test does not know: {other:?}"),
    }
}

/// Line, depth in the tree and kind of every node, parents first.
fn outline(document: &TextDocument, script: &Script) -> Vec<(usize, usize, String)> {
    fn walk(
        document: &TextDocument,
        nodes: &[Node],
        depth: usize,
        into: &mut Vec<(usize, usize, String)>,
    ) {
        for node in nodes {
            into.push((line_number(document, node), depth, label(&node.kind)));
            walk(document, &node.children, depth + 1, into);
        }
    }
    let mut all = Vec::new();
    walk(document, &script.nodes, 0, &mut all);
    all
}

fn expected_outline(rows: &[(usize, usize, &str)]) -> Vec<(usize, usize, String)> {
    rows.iter()
        .map(|(line, depth, kind)| (*line, *depth, (*kind).to_owned()))
        .collect()
}

/// Line, kind and covered text of every finding.
fn findings<'d>(
    document: &'d TextDocument,
    findings: &[Diagnostic],
) -> Vec<(usize, &'static str, &'d str)> {
    findings
        .iter()
        .map(|finding| {
            let line = document
                .position(finding.range.start)
                .unwrap_or_else(|| panic!("{finding:?} starts outside the document"))
                .line;
            (line, finding.kind.0, written(document, finding.range))
        })
        .collect()
}

/// The node of line `number`.
fn node_of<'s>(document: &TextDocument, script: &'s Script, number: usize) -> &'s Node {
    fn find<'s>(document: &TextDocument, nodes: &'s [Node], number: usize) -> Option<&'s Node> {
        nodes.iter().find_map(|node| {
            (line_number(document, node) == number)
                .then_some(node)
                .or_else(|| find(document, &node.children, number))
        })
    }
    find(document, &script.nodes, number).unwrap_or_else(|| panic!("no node on line {number}"))
}

fn action_of<'s>(document: &TextDocument, script: &'s Script, number: usize) -> &'s Action {
    match &node_of(document, script, number).kind {
        NodeKind::Action(action) => action,
        other => panic!("line {number} is not an action: {other:?}"),
    }
}

// The trees of the diagnostic corpus.

fn corpus_outline(case: &str) -> Vec<(usize, usize, String)> {
    let document = document_lf(diag_case(case).text);
    outline(&document, &parse(&document))
}

/// Design 6.2: the lines under a broken head line belong to it as they are.
#[test]
fn the_lines_under_a_broken_head_are_uninterpreted_side_by_side() {
    let expected = [
        (1, 0, "uses"),
        (3, 0, "broken"),
        (4, 1, "uninterpreted"),
        (5, 1, "uninterpreted"),
        (6, 1, "uninterpreted"),
        (7, 1, "uninterpreted"),
        (8, 1, "uninterpreted"),
        (10, 0, "test"),
        (11, 1, "action"),
    ];
    assert_eq!(corpus_outline("broken_head"), expected_outline(&expected));
}

/// Lines with a tab at their head are each broken and stand under the deepest open line;
/// the line under one of them is held by it.
#[test]
fn the_tree_of_tab_in_indent() {
    let expected = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (4, 1, "broken"),
        (5, 1, "broken"),
        (6, 2, "uninterpreted"),
        (7, 1, "action"),
    ];
    assert_eq!(corpus_outline("tab_in_indent"), expected_outline(&expected));
}

/// A conflict marker has no indentation: it stands in the file and holds the indented lines
/// after it.
#[test]
fn the_tree_of_conflict_marker() {
    let expected = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (4, 1, "setup"),
        (5, 0, "broken"),
        (6, 1, "uninterpreted"),
        (7, 0, "broken"),
        (8, 1, "uninterpreted"),
        (9, 0, "broken"),
        (10, 1, "uninterpreted"),
    ];
    assert_eq!(
        corpus_outline("conflict_marker"),
        expected_outline(&expected)
    );
}

/// A line whose depth is not known stands under the deepest open line and holds the lines
/// under it; the next line at a known depth is read as usual.
#[test]
fn the_trees_of_the_lines_without_a_depth() {
    let skipped = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (4, 1, "action"),
        (5, 2, "broken"),
        (6, 3, "uninterpreted"),
        (7, 1, "action"),
    ];
    assert_eq!(
        corpus_outline("indent_not_multiple"),
        expected_outline(&skipped)
    );
    assert_eq!(corpus_outline("indent_jump"), expected_outline(&skipped));
    let orphan = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (5, 1, "broken"),
        (6, 2, "uninterpreted"),
        (7, 1, "action"),
    ];
    assert_eq!(corpus_outline("orphan_indent"), expected_outline(&orphan));
}

/// A line in a place that does not take it is broken where it stands.
#[test]
fn the_tree_of_child_not_allowed() {
    let expected = [
        (1, 0, "uses"),
        (2, 1, "broken"),
        (4, 0, "test"),
        (5, 1, "about"),
        (6, 2, "broken"),
        (7, 1, "action"),
        (8, 2, "broken"),
        (9, 2, "within"),
        (10, 3, "broken"),
        (11, 3, "expect"),
        (12, 4, "broken"),
        (13, 1, "wait"),
        (14, 2, "broken"),
        (15, 1, "broken"),
        (16, 0, "broken"),
    ];
    assert_eq!(
        corpus_outline("child_not_allowed"),
        expected_outline(&expected)
    );
}

/// Each head keyword of a later contract makes an `Unsupported` line of its keyword, in any
/// place, and the lines under it are not read.
#[test]
fn the_tree_of_later_keywords() {
    let expected = [
        (1, 0, "uses"),
        (2, 0, "Import"),
        (3, 0, "Group"),
        (4, 1, "uninterpreted"),
        (5, 1, "uninterpreted"),
        (6, 0, "Param"),
        (8, 0, "test"),
        (9, 1, "Id"),
        (10, 1, "Tags"),
        (11, 1, "Duts"),
        (12, 1, "Needs"),
        (13, 1, "On"),
        (14, 1, "Watch"),
        (15, 1, "Step"),
        (16, 2, "uninterpreted"),
        (17, 1, "Let"),
        (18, 1, "Call"),
        (19, 1, "Start"),
        (20, 1, "Stop"),
        (21, 1, "Attach"),
        (22, 1, "Repeat"),
        (23, 2, "uninterpreted"),
        (24, 1, "For"),
        (25, 2, "uninterpreted"),
        (26, 1, "In"),
        (27, 1, "action"),
        (28, 2, "within"),
        (29, 3, "Never"),
    ];
    assert_eq!(
        corpus_outline("later_keywords"),
        expected_outline(&expected)
    );
}

#[test]
fn the_trees_of_vendor_action_and_bare_source() {
    let vendor = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (4, 1, "vendor action"),
        (5, 2, "uninterpreted"),
        (6, 2, "uninterpreted"),
        (7, 1, "action"),
    ];
    assert_eq!(corpus_outline("vendor_action"), expected_outline(&vendor));
    let bare = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (4, 1, "action"),
        (5, 2, "within"),
        (6, 3, "later form"),
        (7, 3, "later form"),
        (8, 1, "later form"),
    ];
    assert_eq!(corpus_outline("bare_source"), expected_outline(&bare));
}

/// Lines that start as a stage-1 form and go on as a later one, argument lines, and typed
/// lines that keep their type with a value of a later contract.
#[test]
fn the_tree_and_the_values_of_not_supported_yet() {
    let expected = [
        (1, 0, "uses"),
        (2, 0, "later form"),
        (4, 0, "test"),
        (5, 1, "action"),
        (6, 2, "argument line"),
        (7, 2, "argument line"),
        (8, 1, "action"),
        (9, 1, "action"),
        (10, 1, "wait"),
        (11, 1, "later form"),
        (12, 1, "action"),
        (13, 2, "within"),
        (14, 3, "later form"),
        (15, 3, "later form"),
        (16, 3, "later form"),
        (17, 3, "later form"),
        (18, 3, "later form"),
        (19, 3, "later form"),
        (20, 3, "later form"),
    ];
    assert_eq!(
        corpus_outline("not_supported_yet"),
        expected_outline(&expected)
    );
    let document = document_lf(diag_case("not_supported_yet").text);
    let script = parse(&document);
    // Line 8: the reference is a value of a later contract, `limit=2A` a quantity.
    let set = action_of(&document, &script, 8);
    assert_eq!(set.args[0].value.value, ValueExpr::Unsupported);
    assert_eq!(
        written(&document, set.args[0].value.range),
        "$dut.rail.vbat.nominal"
    );
    assert!(matches!(
        set.args[1].value.value,
        ValueExpr::Quantity { .. }
    ));
    // Line 9: three values of a later contract, each with its whole text.
    let say = action_of(&document, &script, 9);
    let texts: Vec<&str> = say
        .args
        .iter()
        .map(|argument| written(&document, argument.value.range))
        .collect();
    assert_eq!(
        texts,
        ["\"BOOT OK\"", "'scripts/reset.cmm'", "hex\"DE AD\""]
    );
    assert!(
        say.args
            .iter()
            .all(|argument| argument.value.value == ValueExpr::Unsupported)
    );
}

/// The lines that are wrong only among their siblings or in the file keep their type.
#[test]
fn lines_out_of_order_keep_their_type() {
    let order = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (4, 1, "setup"),
        (5, 2, "action"),
        (6, 1, "about"),
        (7, 1, "action"),
        (8, 1, "setup"),
        (9, 2, "action"),
        (10, 1, "teardown"),
        (11, 2, "action"),
        (12, 1, "action"),
        (13, 0, "uses"),
        (14, 0, "version"),
    ];
    assert_eq!(corpus_outline("section_order"), expected_outline(&order));
    let titles = corpus_outline("title_duplicate");
    assert!(
        titles
            .iter()
            .all(|(_, _, kind)| kind == "test" || kind == "action" || kind == "uses")
    );
    let document = document_lf(diag_case("version_unknown").text);
    let script = parse(&document);
    assert_eq!(
        script.nodes[0].kind,
        NodeKind::Version(Spanned {
            value: 2,
            range: range(4, 5),
        })
    );
}

/// The numbers of `number_forms` are the numbers as written.
#[test]
fn the_numbers_of_number_forms() {
    let document = document_lf(diag_case("number_forms").text);
    let script = parse(&document);
    let quantity = |number: usize, argument: usize| match &action_of(&document, &script, number)
        .args[argument]
        .value
        .value
    {
        ValueExpr::Quantity { number, unit } => (*number, unit.value.clone()),
        other => panic!("line {number}: not a quantity: {other:?}"),
    };
    assert_eq!(quantity(5, 0), (decimal(120, 1), "V".to_owned()));
    assert_eq!(quantity(6, 0), (decimal(12, 0), "V".to_owned()));
    assert_eq!(quantity(6, 1), (decimal(2, 0), "A".to_owned()));
    assert_eq!(quantity(7, 0), (decimal(-5, 1), "V".to_owned()));
    assert_eq!(quantity(7, 1), (decimal(250, 0), "mA".to_owned()));
    assert_eq!(quantity(8, 1), (decimal(0, 1), "A".to_owned()));
    let plain = action_of(&document, &script, 9);
    assert_eq!(plain.args[0].value.value, ValueExpr::Number(decimal(12, 0)));
    assert_eq!(plain.args[1].value.value, ValueExpr::Number(decimal(2, 0)));
    for number in [10, 11, 12] {
        let later = action_of(&document, &script, number);
        assert_eq!(
            later.args[0].value.value,
            ValueExpr::Unsupported,
            "line {number}"
        );
    }
}

// Section 7: how many findings a line has.

#[test]
fn a_line_broken_in_several_ways_has_the_finding_of_the_first() {
    // The letters are looked at before the rest of the line.
    let (document, script) = read("test t\n  main.set voltage=012V\tlimit=2A\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "tab-in-line", "\t")]
    );
    // A value of a later contract on a line that then breaks gives no finding of its own.
    let (document, script) = read("test t\n  main.set voltage=$x 2A\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "line-invalid", "main.set voltage=$x 2A")]
    );
    // From left to right: the refused number comes before the missing value.
    let (document, script) = read("test t\n  main.set voltage=012V limit=\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "number-invalid", "012V")]
    );
}

#[test]
fn a_typed_line_with_later_values_keeps_its_type_and_has_one_finding_on_the_first() {
    let (document, script) = read("test t\n  main.set a=$x b=\"y\"\n  wait $settle\n");
    assert!(matches!(
        node_of(&document, &script, 2).kind,
        NodeKind::Action(_)
    ));
    assert!(matches!(
        node_of(&document, &script, 3).kind,
        NodeKind::Wait(_)
    ));
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (2, "not-supported-yet", "$x"),
            (3, "not-supported-yet", "$settle")
        ]
    );
}

#[test]
fn a_typed_line_has_at_most_one_finding_of_each_kind() {
    let (document, script) = read("uses supply main\nhbt 2\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "section-order", "hbt 2"), (2, "version-unknown", "2")]
    );
    assert!(matches!(
        node_of(&document, &script, 2).kind,
        NodeKind::Version(_)
    ));
}

/// Design 6.2: a tab at the head of a line is one finding per file, wherever the lines are.
#[test]
fn a_tab_at_the_head_of_lines_is_one_finding_per_file() {
    let text = "uses supply main\n\ttest a\ntest b\n  main.on\n \tmain.off\n  main.on\n\t\tx\n";
    let (document, script) = read(text);
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "tab-in-indent", "\t")]
    );
    // Line 2 has no known depth: it stands under the deepest open line, `uses`.
    let expected = [
        (1, 0, "uses"),
        (2, 1, "broken"),
        (3, 0, "test"),
        (4, 1, "action"),
        (5, 2, "broken"),
        (6, 1, "action"),
        (7, 2, "broken"),
    ];
    assert_eq!(outline(&document, &script), expected_outline(&expected));
}

// Section 4.1: the unit.

#[test]
fn the_first_indented_line_sets_the_unit_a_comment_or_a_held_line_too() {
    assert_eq!(read("uses supply main\n").1.indent_unit, None);
    assert_eq!(read("test t\n   main.on\n").1.indent_unit, Some(3));
    // A comment line of four spaces sets it, so a line of two is not a multiple.
    let (document, script) = read("test t\n    # four\n  main.on\n");
    assert_eq!(script.indent_unit, Some(4));
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(3, "indent-not-multiple", "main.on")]
    );
    // A line held by a broken head sets it too; a line of spaces only does not.
    let (document, script) = read("tset x\n     y\n \ntest t\n  main.on\n");
    assert_eq!(script.indent_unit, Some(5));
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (1, "unknown-keyword", "tset"),
            (5, "indent-not-multiple", "main.on")
        ]
    );
    // A tab in the indentation does not set it.
    assert_eq!(read("\tx\n").1.indent_unit, None);
}

// Section 4.3.

#[test]
fn an_indented_first_line_has_no_parent() {
    let (document, script) = read("  main.on\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(1, "indent-jump", "main.on")]
    );
    // The line it would have belonged to became a comment.
    let (document, script) = read("# main.set\n  main.on\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "orphan-indent", "main.on")]
    );
}

/// Only a comment of the indentation of the missing parent, after the deepest open line,
/// makes the line an orphan.
#[test]
fn an_orphan_needs_its_parent_comment_after_the_deepest_open_line() {
    let (document, script) = read("test t\n  main.on\n    # c\n      expect a.b == 1\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(4, "orphan-indent", "expect a.b == 1")]
    );
    // A comment of another indentation.
    let (document, script) = read("test t\n  main.on\n  # c\n      expect a.b == 1\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(4, "indent-jump", "expect a.b == 1")]
    );
    // The comment stands before the deepest open line (line 4).
    let (document, script) = read("test t\n  setup\n    # c\n  main.on\n      within 1 s\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(5, "indent-jump", "within 1 s")]
    );
}

// Section 4.4 and 4.5.

#[test]
fn setup_and_teardown_stand_once_under_a_parent() {
    let (document, script) = read("test t\n  setup\n  setup\n  teardown\n  teardown\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (3, "section-order", "setup"),
            (5, "section-order", "teardown")
        ]
    );
    // In the file: `uses`, `setup`, `teardown`, `test`.
    let (_, script) = read("uses supply main\nsetup\nteardown\ntest t\n");
    assert!(script.diagnostics.is_empty());
    let (document, script) = read("test t\nsetup\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "section-order", "setup")]
    );
    // Under a setup there is no order.
    let (_, script) = read("test t\n  setup\n    wait 1 s\n    main.on\n    expect a.b == 1\n");
    assert!(script.diagnostics.is_empty());
}

/// `hbt` is in its place only as the first node line of the file; comments and blank lines
/// are not node lines, a broken line is.
#[test]
fn the_version_line_stands_first() {
    let (_, script) = read("# file\n\nhbt 1\nuses supply main\n");
    assert!(script.diagnostics.is_empty());
    let (document, script) = read("tset x\nhbt 1\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (1, "unknown-keyword", "tset"),
            (2, "section-order", "hbt 1")
        ]
    );
}

#[test]
fn an_argument_line_stands_under_a_typed_action() {
    let (document, script) = read("test t\n  main.set\n    voltage = 12V\n");
    assert_eq!(
        node_of(&document, &script, 3).kind,
        NodeKind::Unsupported(UnsupportedKind::ArgumentLine)
    );
    let (document, script) = read("test t\n  main.on\n    within 1 s\n      voltage=1\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(4, "unknown-keyword", "voltage=1")]
    );
}

// Section 5.1 and 3.2.

#[test]
fn keywords_count_letter_case_and_only_at_the_head_of_a_line() {
    let (document, script) = read("Test x\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(1, "unknown-keyword", "Test")]
    );
    let (document, script) = read("test t\n  on.set\n");
    assert_eq!(action_of(&document, &script, 2).role.value, name("on"));
}

#[test]
fn a_mark_starts_a_comment_only_as_the_first_byte_of_a_token() {
    let (document, script) = read("uses supply main#x\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(1, "line-invalid", "uses supply main#x")]
    );
    let (document, script) = read("uses supply main #x\n");
    assert!(script.diagnostics.is_empty());
    assert_eq!(
        written(&document, script.nodes[0].range),
        "uses supply main"
    );
}

#[test]
fn a_title_runs_to_the_end_of_its_line() {
    let (document, script) = read("test  t # \t\u{a0}  \n");
    let NodeKind::Test(title) = &script.nodes[0].kind else {
        panic!("not a test: {:?}", script.nodes[0]);
    };
    assert_eq!(title.value, "t # \t\u{a0}  ");
    assert_eq!(
        written(&document, script.nodes[0].range),
        "test  t # \t\u{a0}  "
    );
    assert!(script.diagnostics.is_empty());
    for text in ["test\n", "test   \n"] {
        let (document, script) = read(text);
        assert_eq!(
            findings(&document, &script.diagnostics),
            [(1, "line-invalid", text.trim_end_matches('\n'))],
            "{text:?}"
        );
    }
}

#[test]
fn quotes_hold_spaces_and_marks() {
    let (document, script) = read("test t\n  main.say a=\"x # y\" b='it''s' c=\"q\\\" r\"\n");
    let say = action_of(&document, &script, 2);
    let texts: Vec<&str> = say
        .args
        .iter()
        .map(|argument| written(&document, argument.value.range))
        .collect();
    assert_eq!(texts, ["\"x # y\"", "'it''s'", "\"q\\\" r\""]);
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "not-supported-yet", "\"x # y\"")]
    );
    // A quote that nothing closes runs to the end of the line, comment mark and all.
    let (document, script) = read("test t\n  main.say a=\"x # y\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "line-invalid", "main.say a=\"x # y")]
    );
}

#[test]
fn spaces_around_equals_and_unnamed_values() {
    let (document, script) = read("test t\n  main.set voltage = 12V limit= 2 A\n");
    let set = action_of(&document, &script, 2);
    assert_eq!(set.args.len(), 2);
    assert_eq!(written(&document, set.args[1].value.range), "2 A");
    // A word after a number is no unit when `=` follows it.
    let (document, script) = read("test t\n  main.set 12 V=5\n");
    let set = action_of(&document, &script, 2);
    assert_eq!(
        set.primary.as_ref().map(|primary| &primary.value),
        Some(&ValueExpr::Number(decimal(12, 0)))
    );
    assert_eq!(set.args[0].name.value, name("V"));
    // `primary_value` holds the three forms of the unnamed value.
    let document = document_primary_value();
    assert!(parse(&document).diagnostics.is_empty());
}

#[test]
fn the_keyword_full_is_not_a_unit() {
    let (document, script) = read("test t\n  main.on\n    within 1 full\n");
    let NodeKind::Within(within) = &node_of(&document, &script, 3).kind else {
        panic!("line 3 is not a window");
    };
    assert_eq!(within.length.value, ValueExpr::Number(decimal(1, 0)));
    assert_eq!(
        within.full.map(|full| written(&document, full)),
        Some("full")
    );
}

#[test]
fn the_forms_of_the_version_line() {
    for (text, kind, covered) in [
        ("hbt 01\n", "number-invalid", "01"),
        ("hbt 4294967296\n", "number-invalid", "4294967296"),
        ("hbt x\n", "line-invalid", "hbt x"),
        ("hbt 1.0\n", "line-invalid", "hbt 1.0"),
        ("hbt 1 2\n", "line-invalid", "hbt 1 2"),
        ("hbt\n", "line-invalid", "hbt"),
    ] {
        let (document, script) = read(text);
        assert_eq!(script.nodes[0].kind, NodeKind::Broken, "{text:?}");
        assert_eq!(
            findings(&document, &script.diagnostics),
            [(1, kind, covered)],
            "{text:?}"
        );
    }
    let (document, script) = read("hbt 4294967295\n");
    assert_eq!(
        script.nodes[0].kind,
        NodeKind::Version(Spanned {
            value: u32::MAX,
            range: range(4, 14),
        })
    );
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(1, "version-unknown", "4294967295")]
    );
}

#[test]
fn the_forms_of_the_uses_line() {
    let (document, script) = read("uses supply main needs a b\n");
    let NodeKind::Uses(uses) = &script.nodes[0].kind else {
        panic!("not a uses line");
    };
    let groups: Vec<&str> = uses
        .needs
        .iter()
        .map(|group| written(&document, group.range))
        .collect();
    assert_eq!(groups, ["a", "b"]);
    for text in [
        "uses supply main needs\n",
        "uses supply main extra\n",
        "uses supply 1\n",
    ] {
        let (_, script) = read(text);
        assert_eq!(script.nodes[0].kind, NodeKind::Broken, "{text:?}");
    }
    let (_, script) = read("uses acme.chamber.v2 box\n");
    assert_eq!(
        script.nodes[0].kind,
        NodeKind::Unsupported(UnsupportedKind::Form)
    );
}

/// `hbs_text.md` section 3: a carriage return that no line feed follows is content.
#[test]
fn a_lone_carriage_return_is_part_of_its_token() {
    let document = TextDocument::parse(b"uses supply\rmain\n").unwrap();
    let script = parse(&document);
    assert_eq!(script.nodes.len(), 1);
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(1, "line-invalid", "uses supply\rmain")]
    );
}

#[test]
fn an_empty_document_has_no_node_and_no_finding() {
    let (_, script) = read("");
    assert_eq!(
        script,
        Script {
            nodes: Vec::new(),
            diagnostics: Vec::new(),
            indent_unit: None,
        }
    );
}

// Readings of section 4.2 where the description document gives a rule and, next to it, a
// consequence the rule does not always have. The rule is followed; the report of S1-4 names
// both cases.

/// A line whose depth is not known stands under the deepest open line even when that line
/// is `Unsupported` (rule "깊이를 모르는 줄"), and it keeps its own finding.
#[test]
fn a_line_without_a_depth_stands_under_the_deepest_open_line_even_an_unsupported_one() {
    let (document, script) = read("test t\n  repeat 3\n main.on\n");
    let expected = [(1, 0, "test"), (2, 1, "Repeat"), (3, 2, "broken")];
    assert_eq!(outline(&document, &script), expected_outline(&expected));
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (2, "not-supported-yet", "repeat 3"),
            (3, "indent-not-multiple", "main.on")
        ]
    );
}

/// When a line without a depth has taken the binding head, a later line one level under an
/// `Unsupported` open line has that line as its parent, and a line that is not typed takes
/// no line (section 4.4).
#[test]
fn a_line_under_an_unsupported_open_line_is_not_taken() {
    let (document, script) = read("test t\n  repeat 3\n\tmain.on\n    main.off\n");
    let expected = [
        (1, 0, "test"),
        (2, 1, "Repeat"),
        (3, 2, "broken"),
        (4, 2, "broken"),
    ];
    assert_eq!(outline(&document, &script), expected_outline(&expected));
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (2, "not-supported-yet", "repeat 3"),
            (3, "tab-in-indent", "\t"),
            (4, "child-not-allowed", "main.off"),
        ]
    );
    assert_eq!(
        node_of(&document, &script, 2).kind,
        NodeKind::Unsupported(UnsupportedKind::Keyword(Keyword::Repeat))
    );
}
