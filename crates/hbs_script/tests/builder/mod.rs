//! `hbs_script::fixtures::ScriptBuilder`, `token` and `line_id`: what they find, and that a
//! declaration the text does not hold stops with the name of the fixture. A script fixture
//! can therefore not name a token that is not in its file, and cannot leave a line out.

use hbs_script::fixtures::{ScriptBuilder, compare, document_pass, line_id, quantity, token, word};
use hbs_script::{CompareOp, NodeKind};
use hbs_text::fixtures::document_lf;

use crate::support::{range, written};

/// Five lines. Line 2 is blank, line 4 is a comment, line 5 has a trailing comment.
/// Bytes: line 1 at 0, line 2 at 17, line 3 at 18, line 4 at 30, line 5 at 44.
const SMALL: &str = "uses supply main\n\ntest Checks\n  # a comment\n  main.on  # switch\n";

#[test]
fn token_finds_an_occurrence_in_one_line() {
    let document = document_pass();
    // Line 9 of `pass.hbt` starts at byte 201: `      expect main.current in 0.1 A .. 0.5 A`.
    assert_eq!(token("t", &document, 9, "0.1 A", 1), range(230, 235));
    assert_eq!(token("t", &document, 9, "A", 1), range(234, 235));
    assert_eq!(token("t", &document, 9, "A", 2), range(243, 244));
    // The same text on another line is another range.
    assert_eq!(token("t", &document, 6, "main", 1), range(146, 150));
    assert_eq!(token("t", &document, 14, "main", 1), range(343, 347));
    assert_eq!(
        written(&document, token("t", &document, 14, "main.off", 1)),
        "main.off"
    );
}

#[test]
#[should_panic(expected = "plan_fixture: line 9 does not hold `A` 3 time(s)")]
fn token_refuses_an_occurrence_the_line_does_not_have() {
    token("plan_fixture", &document_pass(), 9, "A", 3);
}

#[test]
#[should_panic(expected = "plan_fixture: line 7 does not hold `main.off` 1 time(s)")]
fn token_does_not_look_at_other_lines() {
    token("plan_fixture", &document_pass(), 7, "main.off", 1);
}

#[test]
#[should_panic(expected = "plan_fixture: the document has no line 15 (it has 14 lines)")]
fn token_refuses_a_line_the_document_does_not_have() {
    token("plan_fixture", &document_pass(), 15, "main", 1);
}

#[test]
#[should_panic(
    expected = "plan_fixture: line 9: a token has a text, and occurrences are counted from 1"
)]
fn token_counts_occurrences_from_one() {
    token("plan_fixture", &document_pass(), 9, "A", 0);
}

#[test]
fn line_id_is_the_id_of_that_line() {
    let document = document_pass();
    for line in document.lines() {
        assert_eq!(line_id("t", &document, line.number), line.id);
    }
}

#[test]
#[should_panic(expected = "t: the document has no line 0 (it has 14 lines)")]
fn line_id_counts_lines_from_one() {
    line_id("t", &document_pass(), 0);
}

#[test]
fn a_built_script_holds_its_nodes_no_diagnostic_and_the_given_unit() {
    let document = document_lf(SMALL);
    let b = ScriptBuilder::new("small", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(
            3,
            "Checks",
            vec![b.action(5, "main", "on", Vec::new(), Vec::new())],
        ),
    ];
    let script = b.finish(nodes, Some(2));
    assert_eq!(script.nodes.len(), 2);
    assert!(script.diagnostics.is_empty());
    assert_eq!(script.indent_unit, Some(2));
    assert_eq!(script.nodes[0].line, document.lines()[0].id);
    assert_eq!(script.nodes[0].range, range(0, 16));
    assert_eq!(script.nodes[1].range, range(18, 29));
    // Line 5: two spaces, `main.on` at 46..53; the spaces and the comment after it are out.
    let action = &script.nodes[1].children[0];
    assert_eq!(action.line, document.lines()[4].id);
    assert_eq!(action.range, range(46, 53));
    assert!(matches!(action.kind, NodeKind::Action(_)));
}

#[test]
#[should_panic(
    expected = "small: the nodes are the lines [Some(1), Some(3)], and the lines that are neither blank nor a comment are [Some(1), Some(3), Some(5)]"
)]
fn finish_refuses_a_script_that_leaves_a_line_out() {
    let document = document_lf(SMALL);
    let b = ScriptBuilder::new("small", &document);
    let nodes = vec![
        b.uses(1, "supply", "main", &[]),
        b.test(3, "Checks", Vec::new()),
    ];
    b.finish(nodes, Some(2));
}

#[test]
#[should_panic(expected = "small: the nodes are the lines [Some(3), Some(5), Some(1)]")]
fn finish_refuses_nodes_that_are_not_in_line_order() {
    let document = document_lf(SMALL);
    let b = ScriptBuilder::new("small", &document);
    let nodes = vec![
        b.test(
            3,
            "Checks",
            vec![b.action(5, "main", "on", Vec::new(), Vec::new())],
        ),
        b.uses(1, "supply", "main", &[]),
    ];
    b.finish(nodes, Some(2));
}

#[test]
#[should_panic(expected = "small: line 5: `off` does not stand at byte 51 (there: `on  # switch`)")]
fn a_token_that_is_not_in_the_line_is_refused() {
    let document = document_lf(SMALL);
    ScriptBuilder::new("small", &document).action(5, "main", "off", Vec::new(), Vec::new());
}

#[test]
#[should_panic(expected = "small: line 1: `sup` at byte 5 is the start of a longer token")]
fn a_declared_name_that_is_the_start_of_a_longer_one_is_refused() {
    let document = document_lf(SMALL);
    ScriptBuilder::new("small", &document).uses(1, "sup", "main", &[]);
}

#[test]
#[should_panic(expected = "extra: line 1: ` extra` at byte 16 was not declared")]
fn a_token_of_the_line_that_was_not_declared_is_refused() {
    // After the declared tokens only spaces or a comment may be left.
    let document = document_lf("uses supply main extra\n");
    ScriptBuilder::new("extra", &document).uses(1, "supply", "main", &[]);
}

#[test]
#[should_panic(expected = "glued: line 1: `# note` at byte 16 was not declared")]
fn a_mark_that_no_space_precedes_does_not_start_a_comment() {
    let document = document_lf("uses supply main# note\n");
    ScriptBuilder::new("glued", &document).uses(1, "supply", "main", &[]);
}

#[test]
#[should_panic(expected = "small: line 3: the rest of the line is `Checks`, declared `Check`")]
fn a_title_is_the_whole_rest_of_its_line() {
    let document = document_lf(SMALL);
    ScriptBuilder::new("small", &document).test(3, "Check", Vec::new());
}

#[test]
#[should_panic(expected = "small: line 5: `voltage` does not stand at byte 55 (there: `# switch`)")]
fn an_argument_the_line_does_not_have_is_refused() {
    let document = document_lf(SMALL);
    ScriptBuilder::new("small", &document).action(
        5,
        "main",
        "on",
        vec![("voltage", quantity("12V", 12, 0, "V"))],
        Vec::new(),
    );
}

#[test]
#[should_panic(expected = "small: the document has no line 6 (it has 5 lines)")]
fn a_line_the_document_does_not_have_is_refused() {
    let document = document_lf(SMALL);
    ScriptBuilder::new("small", &document).expect_line(
        6,
        &["main", "output"],
        compare(CompareOp::Eq, word("on")),
    );
}
