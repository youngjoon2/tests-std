//! The rules of the description document one by one, on small documents written here and on
//! the trees of the cases of the diagnostic corpus, whose references hold only the findings:
//! lines, structure and the unit (sections 3 and 4.1 to 4.3, which stay), and the vocabulary,
//! forms, places, order and text rules of contract 22 (sections 17 to 20). Each expectation is
//! written by hand from the description document.

use hbs_schema::fixtures::{decimal, name};
use hbs_schema::{Diagnostic, Spanned};
use hbs_script::fixtures::{
    ScriptBuilder, bare, bytes, call_source, compare, document_primary_value, dut, integer, number,
    occurs, quantity, raw, reading, reference, s2_diag_case, toleranced, word,
};
use hbs_script::{
    Action, CompareOp, MAX_DEPTH, Node, NodeKind, OnFail, ParamType, Radix, Script, ValueExpr,
    WatchMode, parse,
};
use hbs_text::TextDocument;
use hbs_text::fixtures::document_lf;

use crate::support::{line_number, range, written};

fn read(text: &str) -> (TextDocument, Script) {
    let document = document_lf(text);
    let script = parse(&document);
    (document, script)
}

fn label(kind: &NodeKind) -> &'static str {
    match kind {
        NodeKind::Version(_) => "version",
        NodeKind::Uses(_) => "uses",
        NodeKind::Import(_) => "import",
        NodeKind::Group(_) => "group",
        NodeKind::Param(_) => "param",
        NodeKind::Test(_) => "test",
        NodeKind::About(_) => "about",
        NodeKind::Id(_) => "id",
        NodeKind::Tags(_) => "tags",
        NodeKind::Duts(_) => "duts",
        NodeKind::Needs(_) => "needs",
        NodeKind::OnFail(_) => "on fail",
        NodeKind::Watch { .. } => "watch",
        NodeKind::Setup => "setup",
        NodeKind::Teardown => "teardown",
        NodeKind::Step(_) => "step",
        NodeKind::Action(Action {
            vendor: Some(_), ..
        }) => "vendor action",
        NodeKind::Action(_) => "action",
        NodeKind::Call(_) => "call",
        NodeKind::Start(_) => "start",
        NodeKind::Stop(_) => "stop",
        NodeKind::Attach(_) => "attach",
        NodeKind::Within(_) => "within",
        NodeKind::Wait(_) => "wait",
        NodeKind::WaitUntil { .. } => "wait until",
        NodeKind::Expect(_) => "expect",
        NodeKind::Always(_) => "always",
        NodeKind::Never(_) => "never",
        NodeKind::Let { .. } => "let",
        NodeKind::Repeat(_) => "repeat",
        NodeKind::ForEach { .. } => "for each",
        NodeKind::In(_) => "in",
        NodeKind::ArgumentLine(_) => "argument line",
        NodeKind::Broken => "broken",
        NodeKind::Uninterpreted => "uninterpreted",
        other => panic!("a kind this test does not know: {other:?}"),
    }
}

/// Line, depth in the tree and kind of every node, parents first.
fn outline(document: &TextDocument, script: &Script) -> Vec<(usize, usize, &'static str)> {
    fn walk(
        document: &TextDocument,
        nodes: &[Node],
        depth: usize,
        into: &mut Vec<(usize, usize, &'static str)>,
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

/// The value of the only argument of the action on line 2 of `test t\n  main.set a=VALUE\n`.
fn argument_value(written_value: &str) -> (TextDocument, Script) {
    read(&format!("test t\n  main.set a={written_value}\n"))
}

/// `parse` of `text` is the script the builder makes of it, without a finding, with the
/// unit of two spaces.
fn reads_as(text: &str, build: impl FnOnce(&ScriptBuilder) -> Vec<Node>) {
    reads_as_with_unit(text, Some(2), build);
}

fn reads_as_with_unit(
    text: &str,
    unit: Option<usize>,
    build: impl FnOnce(&ScriptBuilder) -> Vec<Node>,
) {
    let document = document_lf(text);
    let builder = ScriptBuilder::new("rules", &document);
    let nodes = build(&builder);
    let expected = builder.finish(nodes, unit);
    assert_eq!(parse(&document), expected, "{text}");
}

fn corpus_outline(case: &str) -> Vec<(usize, usize, &'static str)> {
    let document = document_lf(s2_diag_case(case).text);
    outline(&document, &parse(&document))
}

// Section 4.2: the trees of the cases of the corpus.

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
    assert_eq!(corpus_outline("broken_head"), expected);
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
    assert_eq!(corpus_outline("tab_in_indent"), expected);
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
    assert_eq!(corpus_outline("conflict_marker"), expected);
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
    assert_eq!(corpus_outline("indent_not_multiple"), skipped);
    assert_eq!(corpus_outline("indent_jump"), skipped);
    let orphan = [
        (1, 0, "uses"),
        (3, 0, "test"),
        (5, 1, "broken"),
        (6, 2, "uninterpreted"),
        (7, 1, "action"),
    ];
    assert_eq!(corpus_outline("orphan_indent"), orphan);
}

/// Section 19.1: a line in a place that does not take it is broken where it stands, and the
/// lines under it are held by it.
#[test]
fn the_tree_of_child_not_allowed() {
    let expected = [
        (1, 0, "uses"),
        (2, 1, "broken"),
        (4, 0, "group"),
        (5, 1, "step"),
        (6, 2, "action"),
        (7, 1, "broken"),
        (9, 0, "test"),
        (10, 1, "about"),
        (11, 2, "broken"),
        (12, 1, "setup"),
        (13, 2, "broken"),
        (14, 3, "uninterpreted"),
        (15, 2, "broken"),
        (16, 3, "uninterpreted"),
        (17, 1, "action"),
        (18, 2, "broken"),
        (19, 2, "within"),
        (20, 3, "broken"),
        (21, 3, "expect"),
        (22, 4, "broken"),
        (23, 1, "wait"),
        (24, 2, "broken"),
        (25, 1, "broken"),
        (26, 1, "broken"),
        (27, 1, "broken"),
        (28, 1, "step"),
        (29, 2, "broken"),
        (30, 0, "broken"),
    ];
    assert_eq!(corpus_outline("child_not_allowed"), expected);
}

/// Sections 4.5 and 19.2: lines out of order keep their type, and so do the lines with a
/// finding of section 19.3.
#[test]
fn lines_out_of_order_keep_their_type() {
    let order = [
        (1, 0, "uses"),
        (2, 0, "setup"),
        (3, 1, "action"),
        (4, 0, "import"),
        (6, 0, "group"),
        (7, 1, "action"),
        (8, 1, "param"),
        (10, 0, "test"),
        (11, 1, "setup"),
        (12, 2, "action"),
        (13, 1, "tags"),
        (14, 1, "action"),
        (15, 2, "within"),
        (16, 3, "expect"),
        (17, 2, "argument line"),
        (18, 1, "for each"),
        (19, 2, "action"),
        (20, 2, "in"),
        (21, 1, "teardown"),
        (22, 2, "action"),
        (23, 1, "action"),
        (24, 0, "teardown"),
        (25, 1, "action"),
        (26, 0, "version"),
    ];
    assert_eq!(corpus_outline("section_order"), order);
    for case in [
        "always_needs_window",
        "never_needs_window",
        "empty_window",
        "window_not_attached",
        "hold_needs_window",
        "hold_not_allowed",
        "empty_block",
        "step_in_step",
        "id_duplicate",
        "title_duplicate",
        "version_unknown",
    ] {
        let untyped = corpus_outline(case)
            .into_iter()
            .filter(|(_, _, kind)| matches!(*kind, "broken" | "uninterpreted"))
            .count();
        assert_eq!(untyped, 0, "{case}");
    }
}

/// `forms_all`: every production of design 6.4 once, each typed, at its place.
#[test]
fn the_tree_of_forms_all() {
    let expected = [
        (1, 0, "version"),
        (2, 0, "import"),
        (3, 0, "uses"),
        (4, 0, "uses"),
        (5, 0, "uses"),
        (6, 0, "uses"),
        (7, 0, "uses"),
        (9, 0, "setup"),
        (10, 1, "action"),
        (11, 0, "teardown"),
        (12, 1, "action"),
        (14, 0, "group"),
        (15, 1, "about"),
        (16, 1, "param"),
        (17, 2, "about"),
        (18, 1, "param"),
        (19, 1, "param"),
        (20, 1, "param"),
        (21, 1, "step"),
        (22, 2, "action"),
        (23, 2, "wait"),
        (25, 0, "test"),
        (26, 1, "about"),
        (27, 1, "id"),
        (28, 1, "tags"),
        (29, 1, "duts"),
        (30, 1, "needs"),
        (31, 1, "on fail"),
        (32, 1, "watch"),
        (33, 1, "setup"),
        (34, 2, "vendor action"),
        (35, 1, "step"),
        (36, 2, "action"),
        (37, 2, "action"),
        (38, 3, "argument line"),
        (39, 3, "argument line"),
        (40, 2, "call"),
        (41, 3, "within"),
        (42, 4, "let"),
        (43, 4, "expect"),
        (44, 2, "start"),
        (45, 3, "within"),
        (46, 4, "expect"),
        (47, 4, "always"),
        (48, 4, "never"),
        (49, 4, "expect"),
        (50, 2, "wait until"),
        (51, 2, "within"),
        (52, 3, "never"),
        (53, 2, "expect"),
        (54, 2, "expect"),
        (55, 2, "expect"),
        (56, 2, "expect"),
        (57, 2, "let"),
        (58, 2, "stop"),
        (59, 2, "attach"),
        (60, 1, "repeat"),
        (61, 2, "action"),
        (62, 1, "for each"),
        (63, 2, "in"),
        (64, 2, "action"),
        (65, 1, "action"),
        (66, 1, "action"),
        (67, 1, "teardown"),
        (68, 2, "action"),
    ];
    assert_eq!(corpus_outline("forms_all"), expected);
}

/// `keywords_as_names`: the in-line words and the head keywords as role and argument names;
/// a keyword is one only at its place (section 18.1).
#[test]
fn the_tree_of_keywords_as_names() {
    let mut expected: Vec<(usize, usize, &str)> = (1..=6).map(|line| (line, 0, "uses")).collect();
    expected.extend([
        (8, 0, "test"),
        (9, 1, "action"),
        (10, 1, "action"),
        (11, 1, "action"),
        (12, 1, "action"),
        (13, 1, "action"),
        (14, 1, "action"),
        (15, 1, "action"),
        (16, 2, "within"),
        (17, 3, "expect"),
        (18, 3, "expect"),
        (19, 1, "call"),
    ]);
    assert_eq!(corpus_outline("keywords_as_names"), expected);
    let document = document_lf(s2_diag_case("keywords_as_names").text);
    let script = parse(&document);
    let names: Vec<&str> = action_of(&document, &script, 13)
        .args
        .iter()
        .map(|argument| argument.name.value.as_str())
        .collect();
    assert_eq!(
        names,
        [
            "text", "until", "timeout", "in", "as", "for", "full", "each", "fail", "contains",
            "matches", "then"
        ]
    );
    assert_eq!(action_of(&document, &script, 15).role.value, name("for"));
}

// Section 17.10: the bound of the depth.

/// `depth_limit`: a line at depth `MAX_DEPTH` is broken and holds the line under it; the
/// line at depth one after it is read as usual. The tree is no deeper than 17.
#[test]
fn the_tree_of_depth_limit() {
    let mut expected: Vec<(usize, usize, &str)> = vec![(1, 0, "uses"), (3, 0, "test")];
    expected.extend((4..=18).map(|line| (line, line - 3, "repeat")));
    expected.extend([
        (19, MAX_DEPTH, "broken"),
        (20, MAX_DEPTH + 1, "uninterpreted"),
        (21, 1, "action"),
    ]);
    assert_eq!(corpus_outline("depth_limit"), expected);
}

/// One less than the bound is read; a line of unknown depth or one past the bound under the
/// deepest line keeps the tree at most `MAX_DEPTH + 1` deep.
#[test]
fn a_line_at_the_bound_is_broken_and_one_under_it_is_read() {
    let nested = |depth: usize, last: &str| {
        let mut text = String::from("test t\n");
        for level in 1..depth {
            text.push_str(&format!("{}repeat 2\n", "  ".repeat(level)));
        }
        text.push_str(&format!("{}{last}\n", "  ".repeat(depth)));
        text
    };
    // Depth 15, the deepest a line is read at.
    let (document, script) = read(&nested(MAX_DEPTH - 1, "main.on"));
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    let deepest = outline(&document, &script).into_iter().last();
    assert_eq!(deepest, Some((MAX_DEPTH, MAX_DEPTH - 1, "action")));
    // Depth 16: `depth-limit` on the line, whatever it holds.
    let (document, script) = read(&nested(MAX_DEPTH, "tset whatever"));
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(MAX_DEPTH + 1, "depth-limit", "tset whatever")]
    );
    // Lines past it: held, or without a depth, never deeper than 17.
    let kinds = |text: &str| {
        let (document, script) = read(text);
        let deepest = outline(&document, &script)
            .into_iter()
            .map(|(_, depth, _)| depth)
            .max();
        assert_eq!(deepest, Some(MAX_DEPTH + 1), "{text}");
        let found: Vec<&'static str> = findings(&document, &script.diagnostics)
            .into_iter()
            .map(|(_, kind, _)| kind)
            .collect();
        (outline(&document, &script), found)
    };
    // A line without a depth under the deepest open line, and the line it holds.
    let mut text = nested(MAX_DEPTH, "main.on");
    text.push_str(&format!("{}main.off\n", "  ".repeat(MAX_DEPTH + 1)));
    text.push_str(&format!("{}main.x\n", "  ".repeat(MAX_DEPTH - 1)));
    text.push_str(&format!(" {}main.y\n", "  ".repeat(MAX_DEPTH - 1)));
    text.push_str(&format!(" {}main.z\n", "  ".repeat(MAX_DEPTH + 1)));
    let (_, found) = kinds(&text);
    assert_eq!(found, ["depth-limit", "indent-not-multiple"]);
    // A tab line right under the broken line is held by it (section 4.2, rule 1). It closes
    // the open lines (rule 4), so a line at a known depth after it has lost its parent.
    let mut text = nested(MAX_DEPTH, "main.on");
    text.push_str(&format!("{}main.off\n", "  ".repeat(MAX_DEPTH + 1)));
    text.push_str("\tmain.on\n");
    text.push_str(&format!("{}main.x\n", "  ".repeat(MAX_DEPTH - 1)));
    let (outline, found) = kinds(&text);
    let held = MAX_DEPTH + 3;
    assert_eq!(
        outline.iter().find(|(line, ..)| *line == held),
        Some(&(held, MAX_DEPTH + 1, "uninterpreted"))
    );
    assert_eq!(found, ["depth-limit", "orphan-indent"]);
}

// Section 7 and 20: how many findings a line has, and their order.

#[test]
fn a_line_broken_in_several_ways_has_the_finding_of_the_first() {
    // The letters are looked at before the rest of the line.
    let (document, script) = read("test t\n  main.set voltage=012V\tlimit=2A\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "tab-in-line", "\t")]
    );
    // A reference that reads, on a line that then breaks: the one finding of the line.
    let (document, script) = read("test t\n  main.set voltage=$x 2A\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "line-invalid", "main.set voltage=$x 2A")]
    );
    // From left to right: the refused number comes before the missing value, the wrong
    // escape before the wrong unit.
    let (document, script) = read("test t\n  main.set voltage=012V limit=\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "number-invalid", "012V")]
    );
    let (document, script) = read("test t\n  main.set a=\"\\q\" b=0x1V\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "escape-invalid", "\\q")]
    );
    // The place comes before the rest of the line.
    let (document, script) = read("uses supply main\n  main.set voltage=012V\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "child-not-allowed", "main.set voltage=012V")]
    );
}

/// Section 20: a typed line has one finding of each kind that holds for it; two findings
/// that start at the same byte come in the order of the table.
#[test]
fn a_typed_line_has_one_finding_of_each_kind_that_holds() {
    let (document, script) = read("uses supply main\nhbt 2\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "section-order", "hbt 2"), (2, "version-unknown", "2")]
    );
    assert!(matches!(
        node_of(&document, &script, 2).kind,
        NodeKind::Version(_)
    ));
    // Outside a window, after the teardown: three findings on one typed line.
    let (document, script) = read("test t\n  teardown\n  always a.b == 1 for 1 s\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (3, "section-order", "always a.b == 1 for 1 s"),
            (3, "always-needs-window", "always a.b == 1 for 1 s"),
            (3, "hold-not-allowed", "for 1 s"),
        ]
    );
    assert!(matches!(
        node_of(&document, &script, 3).kind,
        NodeKind::Always(_)
    ));
    // An empty window right after an action at block position.
    let (document, script) = read("test t\n  main.on\n  within 1 s\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (3, "empty-window", "within 1 s"),
            (3, "window-not-attached", "within 1 s"),
        ]
    );
    assert_eq!(
        script.diagnostics[1].severity,
        hbs_schema::Severity::Warning
    );
}

/// Design 6.9 (`fixtures/s2/errors/boot.messages`, S2-C decisions 31 item 3 and 42): the
/// sentence of `window-not-attached` names the line above the window by its head as written,
/// from its first token to the end of the name of what it sends, without its arguments or its
/// comment: an action, a vendor action, a `call` and a `start`.
/// Catches: a sentence that names no line or another one (the window, the test), a head that
/// keeps the arguments, the comment or the handle, or one that drops the keyword of `call` and
/// `start`.
#[test]
fn a_window_not_attached_names_the_line_above_it() {
    let sentence = |above: &str| {
        format!(
            "이 `within`은 윗줄(`{above}`)이 끝난 뒤에 열린다. 그 사이에 온 줄은 세지 않는다. `{above}`에서 세려면 한 단계 들여 써라. (빠른 수정)"
        )
    };
    for (line, above) in [
        ("ign.close", "ign.close"),
        ("main.set voltage=12V limit=2A  # the setting", "main.set"),
        ("main.acme.ramp rate=1V", "main.acme.ramp"),
        ("call power_up psu=main limit=1.5A", "call power_up"),
        ("start uart.capture as log", "start uart.capture"),
    ] {
        let text = format!("test t\n  {line}\n  within 1 s\n    expect main.output == on\n");
        let (document, script) = read(&text);
        assert_eq!(
            findings(&document, &script.diagnostics),
            [(3, "window-not-attached", "within 1 s")],
            "{line}"
        );
        assert_eq!(
            script.diagnostics[0].message_in(hbs_schema::language::Language::Korean),
            sentence(above),
            "{line}"
        );
    }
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
    assert_eq!(outline(&document, &script), expected);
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

/// A line whose depth is not known stands under the deepest open line even when that line
/// is broken, and it keeps its own finding.
#[test]
fn a_line_without_a_depth_stands_under_the_deepest_open_line_even_a_broken_one() {
    let (document, script) = read("test t\n  tset 3\n main.on\n");
    let expected = [(1, 0, "test"), (2, 1, "broken"), (3, 2, "broken")];
    assert_eq!(outline(&document, &script), expected);
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (2, "unknown-keyword", "tset"),
            (3, "indent-not-multiple", "main.on")
        ]
    );
}

/// FR-FNA-32, D-6: the lines under a broken head line are held by its one finding, a tab
/// line among them too. A tab where the head has spaces may stand under the head, so the tab
/// line is held and the head keeps holding the lines after it. Before, the tab line took the
/// binding head and the last line had a finding of its own (`child-not-allowed`).
#[test]
fn a_tab_line_under_a_broken_head_is_held_with_the_lines_after_it() {
    let (document, script) = read("test t\n  tset 3\n\tmain.on\n    main.off\n");
    let expected = [
        (1, 0, "test"),
        (2, 1, "broken"),
        (3, 2, "uninterpreted"),
        (4, 2, "uninterpreted"),
    ];
    assert_eq!(outline(&document, &script), expected);
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "unknown-keyword", "tset")]
    );
    // A line as deep as the head is not held: it is read as usual.
    let (document, script) = read("test t\n  tset 3\n\tmain.on\n  main.off\n");
    let expected = [
        (1, 0, "test"),
        (2, 1, "broken"),
        (3, 2, "uninterpreted"),
        (4, 1, "action"),
    ];
    assert_eq!(outline(&document, &script), expected);
    // A head with a tab holds only the lines whose indentation runs on from its own.
    let (document, script) = read("test t\n\ttset 3\n\t\tmain.on\n  main.off\n");
    let expected = [
        (1, 0, "test"),
        (2, 1, "broken"),
        (3, 2, "uninterpreted"),
        (4, 1, "action"),
    ];
    assert_eq!(outline(&document, &script), expected);
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "tab-in-indent", "\t")]
    );
}

/// FR-FNA-12, D-6 (design 6.2, 6.9 `orphan-indent`): a line whose parent line became a
/// comment is an error and joins no block. Before, the line was read as a child of the open
/// line one level up, the earlier sibling of the commented line: the 2 s window's line was
/// judged in the 1 s window, and `main.off` ran in step A.
#[test]
fn a_line_whose_parent_became_a_comment_joins_no_block() {
    // A: the second window commented out.
    let text = "test T\n  probe.go\n    within 1 s\n      expect uart.line contains \"A\"\n    # within 2 s\n      expect uart.line contains \"B\"\n";
    let (document, script) = read(text);
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(6, "orphan-indent", "expect uart.line contains \"B\"")]
    );
    let within = node_of(&document, &script, 3);
    assert_eq!(within.children.len(), 1, "{within:?}");
    assert!(matches!(within.children[0].kind, NodeKind::Expect(_)));
    assert!(matches!(
        node_of(&document, &script, 6).kind,
        NodeKind::Broken
    ));
    // B: a step commented out; the lines under it are not in step A. Each stands under the
    // test, where the commented step stood, and holds the lines under it.
    let text = "test T\n  step A\n    main.on\n  # step B\n    main.off\n      x=1\n    main.on\n  step C\n    main.off\n";
    let (document, script) = read(text);
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (5, "orphan-indent", "main.off"),
            (7, "orphan-indent", "main.on")
        ]
    );
    let expected = [
        (1, 0, "test"),
        (2, 1, "step"),
        (3, 2, "action"),
        (5, 1, "broken"),
        (6, 2, "uninterpreted"),
        (7, 1, "broken"),
        (8, 1, "step"),
        (9, 2, "action"),
    ];
    assert_eq!(outline(&document, &script), expected);
    // A comment less deep than the parent stands for a line that would have closed it: a
    // header commented out at the head of the line, `test U` here.
    let text = "test T\n  main.on\n# test U\n  main.off\ntest V\n  main.on\n";
    let (document, script) = read(text);
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(4, "orphan-indent", "main.off")]
    );
    assert_eq!(
        outline(&document, &script),
        [
            (1, 0, "test"),
            (2, 1, "action"),
            (4, 0, "broken"),
            (5, 0, "test"),
            (6, 1, "action")
        ]
    );
    // A comment as deep as the line, or deeper, takes nothing from it.
    let text = "test T\n  step A\n    main.on\n    # note\n    main.off\n      # deeper\n  step B\n    main.off\n";
    let (_, script) = read(text);
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    // A comment before the parent line takes nothing from it, and nor does one less deep
    // than the line that stands between the parent's level and the line's.
    for text in [
        "test T\n  # step A\n  step B\n    main.off\n",
        "test t\n    step A\n      # three\n        main.off\n",
    ] {
        let (_, script) = read(text);
        assert!(
            script.diagnostics.is_empty(),
            "{text}: {:?}",
            script.diagnostics
        );
    }
}

/// FR-FNA-12, D-6: a broken header line indented by a tab is not the parent of the lines
/// after it, and the earlier block is not either. Before, the line under `\tstep B` was read
/// in step A.
#[test]
fn a_line_after_a_tab_header_joins_no_earlier_block() {
    let text = "test T\n  step A\n    main.on\n\tstep B\n    main.off\n  step C\n    main.on\n";
    let (document, script) = read(text);
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(4, "tab-in-indent", "\t"), (5, "orphan-indent", "main.off")]
    );
    let expected = [
        (1, 0, "test"),
        (2, 1, "step"),
        (3, 2, "action"),
        (4, 1, "broken"),
        (5, 1, "broken"),
        (6, 1, "step"),
        (7, 2, "action"),
    ];
    assert_eq!(outline(&document, &script), expected);
    // A tab line takes no parent one level under the file: it is indented.
    let (document, script) = read("test T\n  main.on\n\tmain.x\n  main.off\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(3, "tab-in-indent", "\t")]
    );
}

// Sections 3.2 and 17.2: tokens, comments and titles.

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
    for text in ["test\n", "test   \n", "about\n"] {
        let (document, script) = read(text);
        assert_eq!(script.nodes[0].kind, NodeKind::Broken, "{text:?}");
        assert_eq!(
            script.diagnostics.len(),
            1,
            "{text:?}: {:?}",
            findings(&document, &script.diagnostics)
        );
    }
    let (document, script) = read("test   \n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(1, "line-invalid", "test   ")]
    );
}

/// Section 17.2: `step` is a title line; without a title its range is the keyword.
#[test]
fn a_step_has_a_title_to_the_end_of_its_line_or_none() {
    let (document, script) =
        read("test t\n  step  Warm up # ok  \n    main.on\n  step   \n    main.off\n");
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    let titled = node_of(&document, &script, 2);
    let NodeKind::Step(Some(title)) = &titled.kind else {
        panic!("not a titled step: {titled:?}");
    };
    assert_eq!(title.value, "Warm up # ok  ");
    assert_eq!(written(&document, titled.range), "step  Warm up # ok  ");
    let untitled = node_of(&document, &script, 4);
    assert_eq!(untitled.kind, NodeKind::Step(None));
    assert_eq!(written(&document, untitled.range), "step");
}

#[test]
fn keywords_count_letter_case_and_only_at_the_head_of_a_line() {
    let (document, script) = read("Test x\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(1, "unknown-keyword", "Test")]
    );
    let (document, script) = read("test t\n  on.set\n  for.on\n");
    assert_eq!(action_of(&document, &script, 2).role.value, name("on"));
    assert_eq!(action_of(&document, &script, 3).role.value, name("for"));
    // Unknown words at the head: the finding covers the first token.
    let (document, script) = read("test t\n  voltage=12V\n  main\n  a.b.c.d\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (2, "unknown-keyword", "voltage=12V"),
            (3, "unknown-keyword", "main"),
            (4, "unknown-keyword", "a.b.c.d"),
        ]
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
    reads_as_with_unit(
        "uses supply main needs a b\nuses acme.chamber.v2 box\n",
        None,
        |b| {
            vec![
                b.uses(1, "supply", "main", &["a", "b"]),
                b.uses(2, "acme.chamber.v2", "box", &[]),
            ]
        },
    );
    for text in [
        "uses supply main needs\n",
        "uses supply main extra\n",
        "uses supply 1\n",
        "uses acme. box\n",
    ] {
        let (_, script) = read(text);
        assert_eq!(script.nodes[0].kind, NodeKind::Broken, "{text:?}");
    }
}

// Section 17.3: the pieces.

/// `=` is a piece of its own on every line that is not a title line, unless it is part of
/// a comparison; `,` only in a list of values.
#[test]
fn equals_cuts_a_token_and_a_comma_cuts_only_a_list_of_values() {
    let (document, script) =
        read("group g\n  param x t=3\n  let v=a.b\n  for each v in 1,2 , 3\n    main.set a =1\n");
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    let NodeKind::Param(param) = &node_of(&document, &script, 2).kind else {
        panic!("line 2 is not a parameter");
    };
    assert_eq!(param.type_word.value, ParamType::Word(name("t")));
    assert_eq!(written(&document, param.type_word.range), "t");
    assert_eq!(
        param
            .default
            .as_ref()
            .map(|value| written(&document, value.range)),
        Some("3")
    );
    let NodeKind::Let {
        name: named,
        source,
    } = &node_of(&document, &script, 3).kind
    else {
        panic!("line 3 is not a `let` line");
    };
    assert_eq!(written(&document, named.range), "v");
    assert!(matches!(source, hbs_script::Operand::Reading { .. }));
    let NodeKind::ForEach { values, .. } = &node_of(&document, &script, 4).kind else {
        panic!("line 4 is not a loop");
    };
    let listed: Vec<&str> = values
        .iter()
        .map(|value| written(&document, value.range))
        .collect();
    assert_eq!(listed, ["1", "2", "3"]);
    assert_eq!(
        written(
            &document,
            action_of(&document, &script, 5).args[0].value.range
        ),
        "1"
    );
    // A comparison stays whole, and a comma elsewhere is a letter.
    let (document, script) = read("test t\n  main.set a==b\n  main.set a=x,y\n  expect a.b<=3\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (2, "line-invalid", "main.set a==b"),
            (3, "line-invalid", "main.set a=x,y"),
            (4, "line-invalid", "expect a.b<=3"),
        ]
    );
}

#[test]
fn spaces_around_equals_and_unnamed_values() {
    let (document, script) = read("test t\n  main.set voltage = 12V limit= 2 A\n");
    let set = action_of(&document, &script, 2);
    assert_eq!(set.args.len(), 2);
    assert_eq!(written(&document, set.args[1].value.range), "2 A");
    // A word after a number is no unit when `=` follows it in an argument list.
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

// Sections 17.4 to 17.6: numbers and units.

#[test]
fn numbers_with_a_prefix_and_digit_separators() {
    let cases: [(&str, ValueExpr); 6] = [
        (
            "0x1F",
            ValueExpr::Integer {
                value: 31,
                radix: Radix::Hex,
            },
        ),
        (
            "0xcafe_0001",
            ValueExpr::Integer {
                value: 0xCAFE_0001,
                radix: Radix::Hex,
            },
        ),
        (
            "0b101",
            ValueExpr::Integer {
                value: 5,
                radix: Radix::Binary,
            },
        ),
        (
            "0b1_0",
            ValueExpr::Integer {
                value: 2,
                radix: Radix::Binary,
            },
        ),
        ("12_000", ValueExpr::Number(decimal(12_000, 0))),
        ("1_2.5_0", ValueExpr::Number(decimal(1250, 2))),
    ];
    for (written_value, expected) in cases {
        let (document, script) = argument_value(written_value);
        assert!(script.diagnostics.is_empty(), "{written_value}");
        assert_eq!(
            action_of(&document, &script, 2).args[0].value.value,
            expected,
            "{written_value}"
        );
    }
    // The spelling stays in the token: `12_000mV` is a quantity, its unit after the digits.
    let (document, script) = argument_value("12_000mV");
    let value = &action_of(&document, &script, 2).args[0].value;
    assert_eq!(written(&document, value.range), "12_000mV");
    let ValueExpr::Quantity { number, unit } = &value.value else {
        panic!("not a quantity: {value:?}");
    };
    assert_eq!((*number, unit.value.as_str()), (decimal(12_000, 0), "mV"));
}

#[test]
fn a_number_the_format_refuses_is_number_invalid_on_its_piece() {
    for written_value in [
        "012V",
        "5.V",
        ".5V",
        "00",
        "0_1",
        "1._5",
        "-0x0C",
        "+0b1",
        "0b102",
        "0x1_",
        "0x1.5",
        "0x100000000000000000000000000000000",
    ] {
        let (document, script) = argument_value(written_value);
        assert_eq!(
            findings(&document, &script.diagnostics),
            [(2, "number-invalid", written_value)],
            "{written_value}"
        );
    }
    // The largest integer of `i128` is a value.
    let (document, script) = argument_value(&format!("0x7{}", "F".repeat(31)));
    assert_eq!(
        action_of(&document, &script, 2).args[0].value.value,
        ValueExpr::Integer {
            value: i128::MAX,
            radix: Radix::Hex
        }
    );
}

/// Section 17.4: a number with a prefix takes no unit, attached or spaced; a comparison or
/// an argument after it is no unit.
#[test]
fn a_unit_on_a_prefixed_number_is_unit_on_radix_on_the_unit() {
    let (document, script) = read(
        "test t\n  main.set voltage=0x0CV\n  wait 0x10 ms\n  main.set a=0x10 b=1\n  expect a.b mask=0xF0 == 0x30\n",
    );
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(2, "unit-on-radix", "V"), (3, "unit-on-radix", "ms")]
    );
}

/// Section 17.5: which piece after a number is its unit.
#[test]
fn the_piece_after_a_number_is_its_unit_where_the_place_allows() {
    reads_as(
        "group g\n  param limit current in 0.1 A .. 3 A = 2 A\n  wait until a.b == 1 timeout 2 s\n  main.set x=5 y=3\n",
        |b| {
            vec![b.group(
                1,
                "g",
                vec![
                    b.param(
                        2,
                        "limit",
                        ParamType::Word(name("current")),
                        Some((quantity("0.1 A", 1, 1, "A"), quantity("3 A", 3, 0, "A"))),
                        Some(quantity("2 A", 2, 0, "A")),
                        Vec::new(),
                    ),
                    b.wait_until(
                        3,
                        reading(&["a", "b"], Vec::new()),
                        compare(CompareOp::Eq, number("1", 1, 0)),
                        quantity("2 s", 2, 0, "s"),
                    ),
                    b.action(
                        4,
                        "main",
                        "set",
                        vec![("x", number("5", 5, 0)), ("y", number("3", 3, 0))],
                        Vec::new(),
                    ),
                ],
            )]
        },
    );
    // On a `start` line `as` is no unit.
    let (document, script) = read("test t\n  start x.log 5 s as h\n");
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    let NodeKind::Start(start) = &node_of(&document, &script, 2).kind else {
        panic!("line 2 is not a `start` line");
    };
    assert_eq!(
        start
            .primary
            .as_ref()
            .map(|value| written(&document, value.range)),
        Some("5 s")
    );
    assert_eq!(written(&document, start.handle.range), "h");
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
fn a_unit_outside_ascii_is_unit_not_ascii_over_the_unit() {
    let (document, script) = read(
        "test t\n  main.set limit=500\u{b5}A\n  wait 100 \u{3bc}s\n  expect dmm.temperature < 40 \u{2103}\n",
    );
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (2, "unit-not-ascii", "\u{b5}A"),
            (3, "unit-not-ascii", "\u{3bc}s"),
            (4, "unit-not-ascii", "\u{2103}"),
        ]
    );
}

// Sections 17.7 to 17.9: texts, bytes, references and tolerances.

#[test]
fn a_text_is_decoded_and_a_raw_text_is_not() {
    let cases = [
        ("\"x # y\"", ValueExpr::Text("x # y".to_owned())),
        ("\"q\\\" r\"", ValueExpr::Text("q\" r".to_owned())),
        (
            "\"\\\\\\n\\r\\t\\x7F\"",
            ValueExpr::Text("\\\n\r\t\u{7f}".to_owned()),
        ),
        ("\"\"", ValueExpr::Text(String::new())),
        ("'it''s'", ValueExpr::Raw("it's".to_owned())),
        ("'C:\\path'", ValueExpr::Raw("C:\\path".to_owned())),
        (
            "hex\"DEADBEEF\"",
            ValueExpr::Bytes(vec![0xDE, 0xAD, 0xBE, 0xEF]),
        ),
        (
            "hex\"de ad be ef\"",
            ValueExpr::Bytes(vec![0xDE, 0xAD, 0xBE, 0xEF]),
        ),
        (
            "hex\"DEAD BEEF\"",
            ValueExpr::Bytes(vec![0xDE, 0xAD, 0xBE, 0xEF]),
        ),
        ("hex\"\"", ValueExpr::Bytes(Vec::new())),
    ];
    for (written_value, expected) in cases {
        let (document, script) = argument_value(written_value);
        assert!(script.diagnostics.is_empty(), "{written_value}");
        let value = &action_of(&document, &script, 2).args[0].value;
        assert_eq!(value.value, expected, "{written_value}");
        assert_eq!(written(&document, value.range), written_value);
    }
}

#[test]
fn a_wrong_escape_is_escape_invalid_and_a_wrong_text_is_line_invalid() {
    for (written_value, escape) in [
        ("\"C:\\path\"", "\\p"),
        ("\"\\x80\"", "\\x80"),
        ("\"\\xFF\"", "\\xFF"),
        ("\"\\x4\"", "\\x"),
        ("\"\\xg1\"", "\\x"),
        ("\"\\\u{e9}\"", "\\\u{e9}"),
    ] {
        let (document, script) = argument_value(written_value);
        assert_eq!(
            findings(&document, &script.diagnostics),
            [(2, "escape-invalid", escape)],
            "{written_value}"
        );
    }
    for written_value in [
        "a\"b\"",
        "\"a\"b",
        "\"open",
        "'open",
        "hex\"ABC\"",
        "hex\"AB  CD\"",
        "hex\" AB\"",
        "hex\"AB \"",
        "hex\"GG\"",
        "hex'AB'",
    ] {
        let (document, script) = argument_value(written_value);
        assert_eq!(
            findings(&document, &script.diagnostics)
                .into_iter()
                .map(|(line, kind, _)| (line, kind))
                .collect::<Vec<_>>(),
            [(2, "line-invalid")],
            "{written_value}"
        );
    }
}

#[test]
fn a_reference_is_a_name_of_the_file_or_a_path_of_the_dut() {
    reads_as(
        "test t\n  main.set a=$x b=$limit.max c=$dut.var.boot_banner d=$dut.x\n",
        |b| {
            vec![b.test(
                1,
                "t",
                vec![b.action(
                    2,
                    "main",
                    "set",
                    vec![
                        ("a", reference("$x", "x", None)),
                        ("b", reference("$limit.max", "limit", Some("max"))),
                        ("c", dut("$dut.var.boot_banner", &["var", "boot_banner"])),
                        ("d", dut("$dut.x", &["x"])),
                    ],
                    Vec::new(),
                )],
            )]
        },
    );
    for written_value in ["$dut", "$a.b.c", "$", "$1", "$a..b", "$a."] {
        let (document, script) = argument_value(written_value);
        assert_eq!(
            findings(&document, &script.diagnostics)
                .into_iter()
                .map(|(_, kind, _)| kind)
                .collect::<Vec<_>>(),
            ["line-invalid"],
            "{written_value}"
        );
    }
}

#[test]
fn a_tolerance_is_two_simple_values() {
    reads_as(
        "test t\n  main.set voltage=12 V +- 100 mV limit=2A +- 5%\n",
        |b| {
            vec![b.test(
                1,
                "t",
                vec![b.action(
                    2,
                    "main",
                    "set",
                    vec![
                        (
                            "voltage",
                            toleranced(
                                quantity("12 V", 12, 0, "V"),
                                quantity("100 mV", 100, 0, "mV"),
                            ),
                        ),
                        (
                            "limit",
                            toleranced(quantity("2A", 2, 0, "A"), quantity("5%", 5, 0, "%")),
                        ),
                    ],
                    Vec::new(),
                )],
            )]
        },
    );
    for written_value in ["1 +-", "1 +- 2 +- 3", "+- 1", "1 +-2"] {
        let (document, script) = argument_value(written_value);
        assert_eq!(
            findings(&document, &script.diagnostics)
                .into_iter()
                .map(|(_, kind, _)| kind)
                .collect::<Vec<_>>(),
            ["line-invalid"],
            "{written_value}"
        );
    }
}

// Section 18: the head and the forms of the lines.

/// Section 18.1: under an action, `call` or `start` line, an argument line is read before the
/// keywords.
#[test]
fn an_argument_line_comes_before_the_keywords() {
    reads_as(
        "test t\n  bus.send\n    id=0x18FF50E5\n    data=hex\"01\" in = 3\n  call check\n    in = 3\n  start a.b as h\n    rate=1\n",
        |b| {
            vec![b.test(
                1,
                "t",
                vec![
                    b.action(
                        2,
                        "bus",
                        "send",
                        Vec::new(),
                        vec![
                            b.argument_line(
                                3,
                                vec![("id", integer("0x18FF50E5", 0x18FF_50E5, Radix::Hex))],
                            ),
                            b.argument_line(
                                4,
                                vec![
                                    ("data", bytes("hex\"01\"", &[1])),
                                    ("in", number("3", 3, 0)),
                                ],
                            ),
                        ],
                    ),
                    b.call(
                        5,
                        "check",
                        None,
                        Vec::new(),
                        vec![b.argument_line(6, vec![("in", number("3", 3, 0))])],
                    ),
                    b.start(
                        7,
                        "a",
                        "b",
                        Vec::new(),
                        "h",
                        vec![b.argument_line(8, vec![("rate", number("1", 1, 0))])],
                    ),
                ],
            )]
        },
    );
    // Elsewhere `NAME=value` is no head.
    let (document, script) = read("test t\n  main.on\n    within 1 s\n      voltage=1\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(4, "unknown-keyword", "voltage=1")]
    );
}

/// FR-FNA-31 (design 6.4: spaces around `=` are taken): under an action, `call` or `start`,
/// an argument named `step`, `test` or `about` with spaces around its `=` is an argument line,
/// as it is without them. Before, the line was a title line and `child-not-allowed`.
#[test]
fn an_argument_named_as_a_title_keyword_takes_spaces_around_its_equals() {
    reads_as(
        "test t\n  main.sweep\n    step = 0.1V\n    test = 1  # n\n  call g\n    about =2\n",
        |b| {
            vec![b.test(
                1,
                "t",
                vec![
                    b.action(
                        2,
                        "main",
                        "sweep",
                        Vec::new(),
                        vec![
                            b.argument_line(3, vec![("step", quantity("0.1V", 1, 1, "V"))]),
                            b.argument_line(4, vec![("test", number("1", 1, 0))]),
                        ],
                    ),
                    b.call(
                        5,
                        "g",
                        None,
                        Vec::new(),
                        vec![b.argument_line(6, vec![("about", number("2", 2, 0))])],
                    ),
                ],
            )]
        },
    );
    // Under any other line it is still a title line: a step titled `= 0.1V` in a test.
    let (document, script) = read("test t\n  step = 0.1V\n    main.on\n");
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    match &node_of(&document, &script, 2).kind {
        NodeKind::Step(Some(title)) => assert_eq!(title.value, "= 0.1V"),
        other => panic!("{other:?}"),
    }
    // And a title keyword not followed by `=` stays a title line under an action.
    let (document, script) = read("test t\n  main.on\n    step two\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [(3, "child-not-allowed", "step two")]
    );
}

/// FR-FNA-33 (design 6.3: a path is written `'...'` only): `import "lib/x.hbt"` is
/// `line-invalid` over the line, and its sentence says to write the path in single quotes.
/// Before, the sentence was the one of every `line-invalid`, which names no cause.
#[test]
fn an_import_path_in_double_quotes_names_its_cause() {
    let (document, script) = read("import \"lib/x.hbt\"\nimport 'a' 'b'\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (1, "line-invalid", "import \"lib/x.hbt\""),
            (2, "line-invalid", "import 'a' 'b'"),
        ]
    );
    let [quoted, other] = &script.diagnostics[..] else {
        panic!("{:?}", script.diagnostics);
    };
    use hbs_schema::language::Language::{English, Korean};
    let korean = quoted.message_in(Korean);
    assert!(korean.contains("작은따옴표"), "{korean}");
    let english = quoted.message_in(English);
    assert!(english.contains("single quotes"), "{english}");
    assert_ne!(korean, other.message_in(Korean));
    assert!(
        !other.message_in(Korean).contains("작은따옴표"),
        "{}",
        other.message_in(Korean)
    );
}

#[test]
fn the_head_lines_of_a_test_and_its_judging_lines() {
    reads_as(
        "test t\n  id boot_check\n  tags a b\n  duts x\n  needs sleep\n  on fail continue\n  watch always uart.line matches 'OK*'\n  main.on\n    within 1 s\n      never main.output == tripped\n      let v = call acme.read 3 ch=1\n  expect $v >= 11.5 V\n  repeat 2\n    wait until bare_state timeout 1 s\n",
        |b| {
            vec![b.test(
                1,
                "t",
                vec![
                    b.id(2, "boot_check"),
                    b.tags(3, &["a", "b"]),
                    b.duts(4, &["x"]),
                    b.needs(5, &["sleep"]),
                    b.on_fail(6, OnFail::Continue),
                    b.watch(
                        7,
                        WatchMode::Always,
                        reading(&["uart", "line"], Vec::new()),
                        hbs_script::fixtures::matches(raw("'OK*'", "OK*")),
                    ),
                    b.action(
                        8,
                        "main",
                        "on",
                        Vec::new(),
                        vec![b.within(
                            9,
                            quantity("1 s", 1, 0, "s"),
                            vec![
                                b.never(
                                    10,
                                    reading(&["main", "output"], Vec::new()),
                                    compare(CompareOp::Eq, word("tripped")),
                                    None,
                                ),
                                b.let_line(
                                    11,
                                    "v",
                                    call_source(
                                        "acme.read",
                                        Some(number("3", 3, 0)),
                                        vec![("ch", number("1", 1, 0))],
                                    ),
                                ),
                            ],
                        )],
                    ),
                    b.expect_judge(
                        12,
                        hbs_script::fixtures::reference_source("$v", "v", None),
                        compare(CompareOp::Ge, quantity("11.5 V", 115, 1, "V")),
                        None,
                    ),
                    b.repeat(
                        13,
                        number("2", 2, 0),
                        vec![b.wait_until(
                            14,
                            bare("bare_state"),
                            occurs(),
                            quantity("1 s", 1, 0, "s"),
                        )],
                    ),
                ],
            )]
        },
    );
}

#[test]
fn the_lines_of_a_group_its_parameters_and_an_import() {
    reads_as(
        "import 'it''s.hbt'\ngroup g\n  param mode (fast|slow) = slow\n    about which\n  param box acme.chamber\n  param n int\n  step\n    main.acme.ramp rate=1\n    in_case.on\n",
        |b| {
            vec![
                b.import(1, "'it''s.hbt'", "it's.hbt"),
                b.group(
                    2,
                    "g",
                    vec![
                        b.param(
                            3,
                            "mode",
                            ParamType::Enumeration(vec![name("fast"), name("slow")]),
                            None,
                            Some(word("slow")),
                            vec![b.about(4, "which")],
                        ),
                        b.param(
                            5,
                            "box",
                            ParamType::TypeName(hbs_schema::TypeName::new("acme.chamber").unwrap()),
                            None,
                            None,
                            Vec::new(),
                        ),
                        b.param(6, "n", ParamType::Word(name("int")), None, None, Vec::new()),
                        b.step(
                            7,
                            None,
                            vec![
                                b.action_vendor(
                                    8,
                                    "main",
                                    "acme",
                                    "ramp",
                                    vec![("rate", number("1", 1, 0))],
                                    Vec::new(),
                                ),
                                b.action(9, "in_case", "on", Vec::new(), Vec::new()),
                            ],
                        ),
                    ],
                ),
            ]
        },
    );
}

/// A vendor action takes an argument list as an action does: a leading value, then named
/// arguments.
#[test]
fn a_vendor_action_has_a_leading_value_and_arguments() {
    let (document, script) = read("test t\n  main.acme.ramp 2 V rate=1\n");
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    let ramp = action_of(&document, &script, 2);
    let parts = [
        written(&document, ramp.role.range),
        ramp.vendor
            .as_ref()
            .map_or("", |vendor| written(&document, vendor.range)),
        written(&document, ramp.verb.range),
        ramp.primary
            .as_ref()
            .map_or("", |value| written(&document, value.range)),
        written(&document, ramp.args[0].name.range),
    ];
    assert_eq!(parts, ["main", "acme", "ramp", "2 V", "rate"]);
}

#[test]
fn a_line_that_does_not_fit_its_form_is_line_invalid_over_the_line() {
    let lines = [
        "  import \"lib.hbt\"",
        "  import 'a' 'b'",
        "  param p",
        "  param p (a|) = 1",
        "  param p t in 1 V",
        "  on fail",
        "  on stop",
        "  watch always",
        "  watch never a.b == 1 for 1 s",
        "  tags",
        "  id a b",
        "  wait until a.b == 1",
        "  wait until a.b == 1 timeout",
        "  let v",
        "  let v = a.b == 1",
        "  start a.b",
        "  start a as h",
        "  stop",
        "  attach a b",
        "  repeat",
        "  repeat 1 2",
        "  for each",
        "  for x v",
        "  for each v in",
        "  for each v in 1,",
        "  in",
        "  setup now",
        "  call",
        "  call 1",
        "  expect a.b == 1 for",
        "  expect a.b == 1 for 1 s 2",
    ];
    let mut text = String::from("test t\n");
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    // Under a test; the place is looked at before the form, so `import`, `param` and `in`
    // are refused there, and are read below in places that take them.
    let (document, script) = read(&text);
    let kinds: Vec<(usize, &str)> = findings(&document, &script.diagnostics)
        .into_iter()
        .map(|(line, kind, _)| (line, kind))
        .collect();
    let mut expected: Vec<(usize, &str)> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        let kind = if line.starts_with("  import") || line.starts_with("  param") || line == &"  in"
        {
            "child-not-allowed"
        } else {
            "line-invalid"
        };
        expected.push((index + 2, kind));
    }
    assert_eq!(kinds, expected);
    let (document, script) =
        read("import \"lib.hbt\"\ngroup g\n  param p\n  for each v in 1\n    in\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (1, "line-invalid", "import \"lib.hbt\""),
            (3, "line-invalid", "param p"),
            (5, "line-invalid", "in"),
        ]
    );
}

/// Section 18.2: `then` after a condition is reserved, on a judging line and a `watch` line.
#[test]
fn then_after_a_condition_is_then_reserved_on_the_word() {
    let (document, script) = read(
        "test t\n  watch always a.b == 1 then c.d == 2\n  main.on\n    within 1 s\n      expect a.b contains \"A\" then a.b contains \"B\"\n      expect a.b == 1 for 1 s then\n      expect a.b == then\n",
    );
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (2, "then-reserved", "then"),
            (5, "then-reserved", "then"),
            (6, "then-reserved", "then"),
        ]
    );
    // `then` in a value place is a word.
    let NodeKind::Expect(judge) = &node_of(&document, &script, 7).kind else {
        panic!("line 7 is not an expectation");
    };
    let hbs_script::ConditionTest::Compare { value, .. } = &judge.condition.test else {
        panic!("not a comparison");
    };
    assert_eq!(value.value, ValueExpr::Word(name("then")));
}

// Section 19: places and order.

#[test]
fn the_places_of_the_lines_of_contract_22() {
    let (document, script) = read(
        "test t\n  setup\n    step S\n    repeat 2\n    for each v in 1\n    wait until a.b timeout 1 s\n  in 1\n  step S\n    in 1\n    watch always a.b\n    step T\n      main.on\n  for each v\n    in 1\n    main.on\n  main.on\n    within 1 s\n      let v = a.b\n      wait 1 s\n",
    );
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (3, "child-not-allowed", "step S"),
            (4, "child-not-allowed", "repeat 2"),
            (5, "child-not-allowed", "for each v in 1"),
            (7, "child-not-allowed", "in 1"),
            (9, "child-not-allowed", "in 1"),
            (10, "child-not-allowed", "watch always a.b"),
            (11, "step-in-step", "step T"),
            (19, "child-not-allowed", "wait 1 s"),
        ]
    );
}

#[test]
fn the_order_of_the_children_of_a_group_a_loop_and_an_action() {
    let (_, script) = read(
        "group g\n  param a t\n  about x\n  param b t\n  main.on\n    rate=1\n    within 1 s\n      expect a.b == 1\n  for each v\n    in 1\n    in 2\n    main.on\n",
    );
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    let (document, script) = read("uses s m\ntest t\nimport 'a'\ngroup g\nsetup\n");
    assert_eq!(
        findings(&document, &script.diagnostics),
        [
            (3, "section-order", "import 'a'"),
            (5, "section-order", "setup")
        ]
    );
}
