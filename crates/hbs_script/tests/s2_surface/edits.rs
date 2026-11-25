//! Sections 22 and 23 (plan annex A 3.7 item 6): the lines that belong to a node, and every
//! structure edit. Each edit is planned on a small document written here, its patches are
//! applied by the buffer of `hbs_text`, and the test holds the bytes the edit gives, that every
//! line the edit does not touch keeps its id and its bytes (edit locality), and that the edited
//! document parses with no finding it did not have.

use hbs_schema::fixtures::name;
use hbs_schema::{Diagnostic, TypeName};
use hbs_script::fixtures::TEXT_FULL_BOM_CRLF;
use hbs_script::{
    Block, ChildPlace, EditOp, EditPlan, EditRefusal, Node, NodeKind, Script, block_of, edit, parse,
};
use hbs_text::fixtures::document_lf;
use hbs_text::{ByteRange, LineId, TextDocument};

use crate::support::{document_of, nodes, patched, range};

/// The id of the line of this number (from 1).
fn id(document: &TextDocument, number: usize) -> LineId {
    document.lines()[number - 1].id
}

/// The node of the line of this number.
fn node_at<'s>(document: &TextDocument, script: &'s Script, number: usize) -> &'s Node {
    nodes(script)
        .into_iter()
        .find(|node| node.line == id(document, number))
        .unwrap_or_else(|| panic!("no node on line {number}"))
}

/// The kinds and the line of each finding: what "no new finding" is held against.
fn findings(document: &TextDocument, diagnostics: &[Diagnostic]) -> Vec<(&'static str, String)> {
    let lines = document.lines();
    let mut found: Vec<(&'static str, String)> = diagnostics
        .iter()
        .map(|diagnostic| {
            let at = lines.partition_point(|line| line.range.start <= diagnostic.range.start);
            let line = &lines[at - 1];
            let text = document.text(line.content).unwrap_or_default().trim();
            (diagnostic.kind.0, text.to_owned())
        })
        .collect();
    found.sort();
    found
}

/// Applies a plan and holds what every edit promises: the result is `expected`; the lines of
/// the snapshot whose numbers are not in `touched` are in the result with their id and their
/// content (bytes outside the patches stay); the result parses with no finding beyond those the
/// snapshot had (by kind and the line's text).
fn applies(
    document: &TextDocument,
    plan: &EditPlan,
    touched: &[usize],
    expected: &str,
) -> TextDocument {
    let after = patched(document, &plan.patches);
    assert_eq!(after.as_str(), expected);
    for line in document.lines() {
        if touched.contains(&line.number) {
            continue;
        }
        let kept = after
            .line(line.id)
            .unwrap_or_else(|| panic!("line {} lost its id", line.number));
        assert_eq!(
            after.text(kept.content),
            document.text(line.content),
            "line {}",
            line.number
        );
    }
    let before = findings(document, &parse(document).diagnostics);
    let mut left = before.clone();
    for finding in findings(&after, &parse(&after).diagnostics) {
        let at = left
            .iter()
            .position(|had| *had == finding)
            .unwrap_or_else(|| panic!("a new finding {finding:?}; before {before:?}"));
        left.remove(at);
    }
    after
}

fn planned(document: &TextDocument, op: EditOp) -> EditPlan {
    let script = parse(document);
    edit(document, &script, &op).unwrap_or_else(|refusal| panic!("{op:?}: {refusal:?}"))
}

fn refused(document: &TextDocument, op: EditOp) -> EditRefusal {
    let script = parse(document);
    match edit(document, &script, &op) {
        Ok(plan) => panic!("{op:?} was planned: {plan:?}"),
        Err(refusal) => refusal,
    }
}

const OWNED: &str = "\
test t
  # one
  # two
  main.on
  # not owned: a blank line follows

  main.off
    # deeper than the line under it
  wait 2 s
  within 1 s
    # inside the subtree
    expect main.output == on
  # after the subtree, owned by the line under it
  wait 1 s
";

/// Section 22: the comment lines right above a node at its indentation belong to it, a blank
/// line or another indentation ends the run, and the block runs to the last line of the
/// subtree with the comment lines inside it.
#[test]
fn a_block_is_the_owned_comments_the_node_and_its_subtree() {
    let document = document_lf(OWNED);
    let script = parse(&document);
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    let block = |number: usize| block_of(&document, &script, id(&document, number));
    let lines = |first: usize, last: usize| {
        Ok(Block {
            first: id(&document, first),
            last: id(&document, last),
        })
    };
    assert_eq!(block(4), lines(2, 4));
    assert_eq!(block(7), lines(7, 7));
    assert_eq!(block(9), lines(9, 9));
    assert_eq!(block(10), lines(10, 12));
    assert_eq!(block(14), lines(13, 14));
    assert_eq!(block(1), lines(1, 14));
}

#[test]
fn a_block_is_asked_for_a_node_line_of_the_snapshot() {
    let document = document_lf(OWNED);
    let script = parse(&document);
    let longer = document_lf(&format!("{OWNED}wait 2 s\nwait 3 s\n"));
    let foreign = id(&longer, 16);
    assert_eq!(
        block_of(&document, &script, foreign),
        Err(EditRefusal::UnknownLine)
    );
    assert_eq!(
        block_of(&document, &script, id(&document, 2)),
        Err(EditRefusal::NotANode)
    );
    assert_eq!(
        block_of(&document, &script, id(&document, 6)),
        Err(EditRefusal::NotANode)
    );
}

const ACTIONS: &str = "\
uses supply main
uses relay ign

test Actions
  main.set voltage=12V  # setpoint
  ign.close
    within 3 s
      expect main.output == on
  wait 1 s
  start main.log as trace
  stop trace
";

/// `ReplaceToken`: the bytes of the range become the text and nothing else changes.
#[test]
fn a_token_is_replaced_in_place() {
    let document = document_lf(ACTIONS);
    let start = ACTIONS.find("12V").unwrap();
    let plan = planned(
        &document,
        EditOp::ReplaceToken {
            range: range(start, start + 3),
            text: "13.5V".to_owned(),
        },
    );
    assert_eq!(plan.patches.len(), 1);
    assert_eq!(plan.patches[0].range, range(start, start + 3));
    assert!(plan.reparented.is_empty() && plan.reindented.is_empty());
    applies(
        &document,
        &plan,
        &[5],
        &ACTIONS.replace("voltage=12V", "voltage=13.5V"),
    );
}

#[test]
fn a_token_replacement_that_breaks_its_line_or_spans_lines_is_refused() {
    let document = document_lf(ACTIONS);
    let start = ACTIONS.find("12V").unwrap();
    let token = range(start, start + 3);
    let replace = |range: ByteRange, text: &str| EditOp::ReplaceToken {
        range,
        text: text.to_owned(),
    };
    assert_eq!(
        refused(&document, replace(token, "012V")),
        EditRefusal::PlaceNotAllowed
    );
    assert_eq!(
        refused(&document, replace(token, "12V\nmain.on")),
        EditRefusal::NotOneLine
    );
    let across = range(0, ACTIONS.len());
    assert_eq!(
        refused(&document, replace(range(start, start + 40), "x")),
        EditRefusal::NotOneLine
    );
    assert_eq!(
        refused(&document, replace(across, "x")),
        EditRefusal::NotOneLine
    );
    assert_eq!(
        refused(&document, replace(range(start, ACTIONS.len() + 5), "x")),
        EditRefusal::NotOneLine
    );
    let broken = document_lf("test t\n  main.set voltage=12V nonsense\n");
    let at = "test t\n  main.set voltage=".len();
    assert_eq!(
        refused(&broken, replace(range(at, at + 3), "13V")),
        EditRefusal::BrokenContext
    );
}

/// FR-FNA-29: a CR in the text of `ReplaceToken`, `AddArgument` or `InsertChild` is refused
/// as `NotOneLine`, as `InsertRoot` already refuses it. Before, the three took it: `1\r` at
/// the end of a line turned its ending into CRLF, and a CR inside a value became a letter no
/// one sees.
#[test]
fn a_carriage_return_in_the_text_of_an_edit_is_refused() {
    let document = document_lf("test t\n  main.on\n  main.set voltage=12V\n");
    let at = "test t\n  main.on\n  main.set voltage=".len();
    for text in ["12V\r", "1\r2V"] {
        assert_eq!(
            refused(
                &document,
                EditOp::ReplaceToken {
                    range: range(at, at + 3),
                    text: text.to_owned(),
                }
            ),
            EditRefusal::NotOneLine,
            "{text:?}"
        );
    }
    for value in ["1\r", "1\r2"] {
        assert_eq!(
            refused(
                &document,
                EditOp::AddArgument {
                    line: id(&document, 2),
                    name: name("x"),
                    value: value.to_owned(),
                }
            ),
            EditRefusal::NotOneLine,
            "{value:?}"
        );
    }
    for text in ["main.off\r", "main.off x=1\r2"] {
        assert_eq!(
            refused(
                &document,
                EditOp::InsertChild {
                    parent: id(&document, 1),
                    at: ChildPlace::Last,
                    text: text.to_owned(),
                }
            ),
            EditRefusal::NotOneLine,
            "{text:?}"
        );
    }
    // Without the CR, the same edits are planned: the refusal is the CR's.
    let plan = planned(
        &document,
        EditOp::AddArgument {
            line: id(&document, 2),
            name: name("x"),
            value: "1".to_owned(),
        },
    );
    applies(
        &document,
        &plan,
        &[2],
        "test t\n  main.on x=1\n  main.set voltage=12V\n",
    );
}

/// `AddArgument` on a line with a trailing comment: ` name=value` after the last code token,
/// before the space run of the comment (design 6.10).
#[test]
fn an_argument_goes_before_the_space_run_of_a_trailing_comment() {
    let document = document_lf(ACTIONS);
    let plan = planned(
        &document,
        EditOp::AddArgument {
            line: id(&document, 5),
            name: name("limit"),
            value: "2A".to_owned(),
        },
    );
    let at = ACTIONS.find("12V").unwrap() + 3;
    assert_eq!(plan.patches.len(), 1);
    assert_eq!(plan.patches[0].range, range(at, at));
    assert_eq!(plan.patches[0].text, " limit=2A");
    applies(
        &document,
        &plan,
        &[5],
        &ACTIONS.replace("voltage=12V  #", "voltage=12V limit=2A  #"),
    );
}

/// The argument of a reading: an event with a filter takes one more.
#[test]
fn an_argument_is_added_to_the_reading_of_an_event() {
    let text = "test t\n  bus.send\n    within 1 s\n      expect bus.frame id=0x123\n";
    let document = document_lf(text);
    let plan = planned(
        &document,
        EditOp::AddArgument {
            line: id(&document, 4),
            name: name("dlc"),
            value: "8".to_owned(),
        },
    );
    applies(
        &document,
        &plan,
        &[4],
        &text.replace("id=0x123", "id=0x123 dlc=8"),
    );
}

#[test]
fn an_argument_where_the_line_takes_none_at_its_end_is_refused() {
    let document = document_lf(ACTIONS);
    let add = |line: usize, value: &str| EditOp::AddArgument {
        line: id(&document, line),
        name: name("rate"),
        value: value.to_owned(),
    };
    // `wait` takes no argument, a judging line with a test takes none after it, and a `start`
    // line ends with `as HANDLE`.
    assert_eq!(
        refused(&document, add(9, "1")),
        EditRefusal::PlaceNotAllowed
    );
    assert_eq!(
        refused(&document, add(8, "1")),
        EditRefusal::PlaceNotAllowed
    );
    assert_eq!(
        refused(&document, add(10, "1")),
        EditRefusal::PlaceNotAllowed
    );
    // A value that is two arguments, or none.
    assert_eq!(
        refused(&document, add(6, "1 x=2")),
        EditRefusal::PlaceNotAllowed
    );
    assert_eq!(refused(&document, add(6, "")), EditRefusal::PlaceNotAllowed);
    assert_eq!(refused(&document, add(6, "1\n")), EditRefusal::NotOneLine);
    assert_eq!(refused(&document, add(3, "1")), EditRefusal::NotANode);
    let broken = document_lf("test t\n  main.set =\n");
    assert_eq!(
        refused(
            &broken,
            EditOp::AddArgument {
                line: id(&broken, 2),
                name: name("rate"),
                value: "1".to_owned(),
            }
        ),
        EditRefusal::BrokenContext
    );
}

/// `InsertChild` at each place: the parent's indentation and one unit, the ending of the
/// neighbouring line, and no line between an owned comment and its node.
#[test]
fn a_child_is_inserted_at_each_place() {
    let text = "\
test t
  # owned by main.on
  main.on
    within 1 s
      expect main.output == on
  main.off
";
    let document = document_lf(text);
    let insert = |parent: usize, at: ChildPlace, text: &str| EditOp::InsertChild {
        parent: id(&document, parent),
        at,
        text: text.to_owned(),
    };
    let first = planned(&document, insert(1, ChildPlace::First, "about first"));
    assert_eq!(first.patches[0].range, range(7, 7));
    applies(
        &document,
        &first,
        &[],
        &text.replace("test t\n", "test t\n  about first\n"),
    );
    let before = planned(
        &document,
        insert(1, ChildPlace::Before(id(&document, 3)), "wait 1 s"),
    );
    applies(
        &document,
        &before,
        &[],
        &text.replace("test t\n", "test t\n  wait 1 s\n"),
    );
    let after = planned(
        &document,
        insert(1, ChildPlace::After(id(&document, 3)), "wait 1 s"),
    );
    applies(
        &document,
        &after,
        &[],
        &text.replace("  main.off", "  wait 1 s\n  main.off"),
    );
    let last = planned(
        &document,
        insert(4, ChildPlace::Last, "always main.current < 1 A"),
    );
    applies(
        &document,
        &last,
        &[],
        &text.replace("== on\n", "== on\n      always main.current < 1 A\n"),
    );
    assert!(first.reparented.is_empty() && before.reparented.is_empty());
}

#[test]
fn a_child_takes_the_ending_of_its_neighbour_and_the_end_stays_open() {
    let text = "test t\r\n  main.on\r\n  main.off";
    let document = document_of(text);
    let plan = planned(
        &document,
        EditOp::InsertChild {
            parent: id(&document, 1),
            at: ChildPlace::First,
            text: "wait 1 s".to_owned(),
        },
    );
    applies(
        &document,
        &plan,
        &[],
        "test t\r\n  wait 1 s\r\n  main.on\r\n  main.off",
    );
    let plan = planned(
        &document,
        EditOp::InsertChild {
            parent: id(&document, 1),
            at: ChildPlace::Last,
            text: "wait 1 s".to_owned(),
        },
    );
    applies(
        &document,
        &plan,
        &[],
        "test t\r\n  main.on\r\n  main.off\r\n  wait 1 s",
    );
}

/// A file without an indented line indents by two spaces; a file of four by four.
#[test]
fn a_child_is_indented_by_the_unit_of_the_file() {
    let document = document_lf("uses supply main\ntest t\n");
    let plan = planned(
        &document,
        EditOp::InsertChild {
            parent: id(&document, 2),
            at: ChildPlace::Last,
            text: "main.on".to_owned(),
        },
    );
    applies(
        &document,
        &plan,
        &[],
        "uses supply main\ntest t\n  main.on\n",
    );
    // A window without a line under it is a finding of its own, so it is refused; with a line
    // under it the window is taken, one unit of the file deeper.
    let document = document_lf("test t\n    main.on\n");
    assert_eq!(
        refused(
            &document,
            EditOp::InsertChild {
                parent: id(&document, 2),
                at: ChildPlace::First,
                text: "within 1 s".to_owned(),
            }
        ),
        EditRefusal::PlaceNotAllowed
    );
    let document = document_lf("test t\n    main.on\n        within 1 s\n");
    assert!(!parse(&document).diagnostics.is_empty());
    let plan = planned(
        &document,
        EditOp::InsertChild {
            parent: id(&document, 3),
            at: ChildPlace::First,
            text: "expect main.output == on".to_owned(),
        },
    );
    applies(
        &document,
        &plan,
        &[],
        "test t\n    main.on\n        within 1 s\n            expect main.output == on\n",
    );
}

#[test]
fn a_child_the_grammar_does_not_take_there_is_refused() {
    let document = document_lf(ACTIONS);
    let insert = |parent: usize, at: ChildPlace, text: &str| EditOp::InsertChild {
        parent: id(&document, parent),
        at,
        text: text.to_owned(),
    };
    // A `uses` line under a test, a test head line after the body, an empty window, a line that
    // is not HBT, a comment where a line was asked for, a line two levels deeper.
    for text in [
        "uses supply aux",
        "about late",
        "within 1 s",
        "nonsense here",
        "# a comment",
        "",
        "  main.on",
    ] {
        assert_eq!(
            refused(&document, insert(4, ChildPlace::Last, text)),
            EditRefusal::PlaceNotAllowed,
            "{text}"
        );
    }
    assert_eq!(
        refused(
            &document,
            insert(4, ChildPlace::Before(id(&document, 8)), "wait 1 s")
        ),
        EditRefusal::PlaceNotAllowed
    );
    assert_eq!(
        refused(&document, insert(4, ChildPlace::Last, "wait 1 s\nwait 2 s")),
        EditRefusal::NotOneLine
    );
    assert_eq!(
        refused(&document, insert(3, ChildPlace::Last, "wait 1 s")),
        EditRefusal::NotANode
    );
    let broken = document_lf("test t\n  main.set =\n");
    assert_eq!(
        refused(
            &broken,
            EditOp::InsertChild {
                parent: id(&broken, 2),
                at: ChildPlace::Last,
                text: "within 1 s".to_owned(),
            }
        ),
        EditRefusal::BrokenContext
    );
}

/// A line put after a broken line of unknown depth, deeper than it, would stand under it.
#[test]
fn a_child_that_a_broken_line_would_bind_is_refused() {
    let text = "test t\n  main.on\n   main.off\n";
    let document = document_lf(text);
    assert!(matches!(
        node_at(&document, &parse(&document), 3).kind,
        NodeKind::Broken
    ));
    assert_eq!(
        refused(
            &document,
            EditOp::InsertChild {
                parent: id(&document, 2),
                at: ChildPlace::Last,
                text: "within 1 s".to_owned(),
            }
        ),
        EditRefusal::BrokenContext
    );
}

/// `InsertUses`: after the last `uses` or `import` line, or after `hbt` and the comment lines
/// that follow it at the top; a byte order mark stays first.
#[test]
fn a_uses_line_goes_after_the_last_uses_line_or_at_the_top() {
    let uses = |document: &TextDocument| {
        planned(
            document,
            EditOp::InsertUses {
                type_name: TypeName::new("acme.chamber").unwrap(),
                role: name("box"),
            },
        )
    };
    let document = document_lf(ACTIONS);
    applies(
        &document,
        &uses(&document),
        &[],
        &ACTIONS.replace(
            "uses relay ign\n",
            "uses relay ign\nuses acme.chamber box\n",
        ),
    );
    let text = "import 'lib.hbt'\n\ntest t\n  main.on\n";
    let document = document_lf(text);
    applies(
        &document,
        &uses(&document),
        &[],
        "import 'lib.hbt'\nuses acme.chamber box\n\ntest t\n  main.on\n",
    );
    let text = "hbt 1\n# header\n\ntest t\n  main.on\n";
    let document = document_lf(text);
    let plan = uses(&document);
    applies(
        &document,
        &plan,
        &[],
        "hbt 1\n# header\nuses acme.chamber box\n\ntest t\n  main.on\n",
    );
    // The header stood above a blank line and belonged to no node; now it stands right above
    // the new line.
    assert_eq!(plan.reparented, [id(&document, 2)]);
    let text = "\u{feff}test t\r\n  main.on\r\n";
    let document = document_of(text);
    applies(
        &document,
        &uses(&document),
        &[1],
        "\u{feff}uses acme.chamber box\r\ntest t\r\n  main.on\r\n",
    );
}

/// `RemoveBlock`: the owned comments, the node and its subtree go; the blank lines around stay.
#[test]
fn a_block_is_removed_with_its_owned_comments() {
    let text = "\
test t
  main.on

  # the window
  ign.close
    within 1 s
      expect main.output == on

  main.off
";
    let document = document_lf(text);
    let plan = planned(
        &document,
        EditOp::RemoveBlock {
            node: id(&document, 5),
        },
    );
    assert_eq!(plan.patches.len(), 1);
    applies(
        &document,
        &plan,
        &[4, 5, 6, 7],
        "test t\n  main.on\n\n\n  main.off\n",
    );
}

#[test]
fn removing_the_last_line_keeps_the_end_open_and_the_mark_first() {
    let document = document_of("\u{feff}test t\r\n  main.on\r\n  main.off");
    let plan = planned(
        &document,
        EditOp::RemoveBlock {
            node: id(&document, 3),
        },
    );
    applies(&document, &plan, &[3], "\u{feff}test t\r\n  main.on");
    let document = document_of("\u{feff}uses supply main\r\ntest t\r\n");
    let plan = planned(
        &document,
        EditOp::RemoveBlock {
            node: id(&document, 1),
        },
    );
    // The mark stays first, so the line after the removed one joins it and takes its id.
    applies(&document, &plan, &[1, 2], "\u{feff}test t\r\n");
}

#[test]
fn a_removal_that_leaves_a_finding_or_touches_a_broken_line_is_refused() {
    let document = document_lf(ACTIONS);
    // The window would be empty.
    assert_eq!(
        refused(
            &document,
            EditOp::RemoveBlock {
                node: id(&document, 8),
            }
        ),
        EditRefusal::PlaceNotAllowed
    );
    let broken = document_lf("test t\n  main.set =\n    main.on\n  main.off\n");
    for line in [2, 3] {
        assert_eq!(
            refused(
                &broken,
                EditOp::RemoveBlock {
                    node: id(&broken, line),
                }
            ),
            EditRefusal::BrokenContext,
            "line {line}"
        );
    }
    assert_eq!(
        refused(
            &broken,
            EditOp::RemoveBlock {
                node: id(&broken, 1),
            }
        ),
        EditRefusal::BrokenContext
    );
}

const SWEEP: &str = "\
test Sweep
  for each v in 9 V, 12 V
    main.set voltage=$v limit=2A
  # runs after every setting
  step Check
    expect main.output == on
  main.off
";

/// `MoveBlock` of a `step` into a `for each`: the step, its owned comment and its subtree move
/// one level deeper, and only their leading spaces change (design 6.10). Here the step stays
/// where it is in the file and becomes the last child of the loop.
#[test]
fn a_step_moved_into_a_loop_reports_its_lines_as_reindented() {
    let document = document_lf(SWEEP);
    let plan = planned(
        &document,
        EditOp::MoveBlock {
            node: id(&document, 5),
            parent: Some(id(&document, 2)),
            before: None,
        },
    );
    assert_eq!(
        plan.reindented,
        [id(&document, 4), id(&document, 5), id(&document, 6)]
    );
    assert!(plan.reparented.is_empty(), "{:?}", plan.reparented);
    applies(
        &document,
        &plan,
        &[4, 5, 6],
        "\
test Sweep
  for each v in 9 V, 12 V
    main.set voltage=$v limit=2A
    # runs after every setting
    step Check
      expect main.output == on
  main.off
",
    );
}

/// The same move to another place: before the first line of the loop's body.
#[test]
fn a_step_moved_to_the_front_of_a_loop_reports_its_lines_as_reindented() {
    let document = document_lf(SWEEP);
    let plan = planned(
        &document,
        EditOp::MoveBlock {
            node: id(&document, 5),
            parent: Some(id(&document, 2)),
            before: Some(id(&document, 3)),
        },
    );
    assert_eq!(
        plan.reindented,
        [id(&document, 4), id(&document, 5), id(&document, 6)]
    );
    assert!(plan.reparented.is_empty(), "{:?}", plan.reparented);
    assert_eq!(plan.patches.len(), 2);
    applies(
        &document,
        &plan,
        &[4, 5, 6],
        "\
test Sweep
  for each v in 9 V, 12 V
    # runs after every setting
    step Check
      expect main.output == on
    main.set voltage=$v limit=2A
  main.off
",
    );
}

const SWEEP_IN: &str = "\
test Sweep
  for each v in 9 V, 12 V
    main.set voltage=$v limit=2A
      # runs once, after the sweep
    step Check
      expect main.output == on
  main.off
";

/// `MoveBlock` of a `step` out of a `for each`: the moved lines are reindented, and the comment
/// that stood above the step at another indentation stays behind; it belongs to no node before
/// the move and after it, so nothing is `reparented`.
///
/// D-6 (FR-FNA-12): the comment can no longer stand at the loop's own indentation above the
/// step. A comment less deep than the step, between it and the loop, stands for a parent the
/// step lost: the step is `orphan-indent`, joins no block, and the move is refused.
#[test]
fn a_step_moved_out_of_a_loop_leaves_the_comment_behind() {
    let document = document_lf(SWEEP_IN);
    let script = parse(&document);
    assert!(script.diagnostics.is_empty(), "{:?}", script.diagnostics);
    assert_eq!(
        block_of(&document, &script, id(&document, 5)),
        Ok(Block {
            first: id(&document, 5),
            last: id(&document, 6),
        })
    );
    let plan = planned(
        &document,
        EditOp::MoveBlock {
            node: id(&document, 5),
            parent: Some(id(&document, 1)),
            before: Some(id(&document, 7)),
        },
    );
    assert_eq!(plan.reindented, [id(&document, 5), id(&document, 6)]);
    assert!(plan.reparented.is_empty(), "{:?}", plan.reparented);
    applies(
        &document,
        &plan,
        &[5, 6],
        "\
test Sweep
  for each v in 9 V, 12 V
    main.set voltage=$v limit=2A
      # runs once, after the sweep
  step Check
    expect main.output == on
  main.off
",
    );
    let lost = SWEEP_IN.replace("      # runs", "  # runs");
    let document = document_lf(&lost);
    let script = parse(&document);
    let kinds: Vec<&str> = script.diagnostics.iter().map(|d| d.kind.0).collect();
    assert_eq!(kinds, ["orphan-indent"]);
    assert_eq!(
        refused(
            &document,
            EditOp::MoveBlock {
                node: id(&document, 5),
                parent: Some(id(&document, 1)),
                before: Some(id(&document, 7)),
            },
        ),
        EditRefusal::BrokenContext
    );
}

/// A move to another place among siblings: the block leaves its place and the lines between
/// keep their ids.
#[test]
fn a_block_moves_among_its_siblings() {
    let text = "\
test t
  main.on
  # the window
  ign.close
    within 1 s
      expect main.output == on
  wait 1 s
  main.off
";
    let document = document_lf(text);
    let plan = planned(
        &document,
        EditOp::MoveBlock {
            node: id(&document, 4),
            parent: Some(id(&document, 1)),
            before: None,
        },
    );
    assert!(plan.reindented.is_empty());
    assert_eq!(plan.patches.len(), 2);
    applies(
        &document,
        &plan,
        &[3, 4, 5, 6],
        "\
test t
  main.on
  wait 1 s
  main.off
  # the window
  ign.close
    within 1 s
      expect main.output == on
",
    );
    let plan = planned(
        &document,
        EditOp::MoveBlock {
            node: id(&document, 8),
            parent: Some(id(&document, 1)),
            before: Some(id(&document, 4)),
        },
    );
    applies(
        &document,
        &plan,
        &[8],
        "\
test t
  main.on
  main.off
  # the window
  ign.close
    within 1 s
      expect main.output == on
  wait 1 s
",
    );
}

/// A block that stays where it is but changes its parent changes only its leading spaces.
#[test]
fn a_block_that_keeps_its_place_is_reindented_in_place() {
    let text = "test t\n  repeat 3\n    main.on\n    main.off\n";
    let document = document_lf(text);
    let plan = planned(
        &document,
        EditOp::MoveBlock {
            node: id(&document, 4),
            parent: Some(id(&document, 1)),
            before: None,
        },
    );
    assert_eq!(plan.reindented, [id(&document, 4)]);
    assert_eq!(plan.patches.len(), 1);
    assert_eq!(plan.patches[0].range, range(30, 34));
    applies(
        &document,
        &plan,
        &[4],
        "test t\n  repeat 3\n    main.on\n  main.off\n",
    );
}

/// A move to the end of a document without a final line ending, and a move of its last line.
#[test]
fn a_move_at_the_open_end_of_a_document() {
    let text = "test t\r\n  main.on\r\n  wait 1 s\r\n  main.off";
    let document = document_of(text);
    let plan = planned(
        &document,
        EditOp::MoveBlock {
            node: id(&document, 2),
            parent: Some(id(&document, 1)),
            before: None,
        },
    );
    applies(
        &document,
        &plan,
        &[2],
        "test t\r\n  wait 1 s\r\n  main.off\r\n  main.on",
    );
    let plan = planned(
        &document,
        EditOp::MoveBlock {
            node: id(&document, 4),
            parent: Some(id(&document, 1)),
            before: Some(id(&document, 2)),
        },
    );
    applies(
        &document,
        &plan,
        &[3, 4],
        "test t\r\n  main.off\r\n  main.on\r\n  wait 1 s",
    );
}

#[test]
fn a_move_the_grammar_does_not_take_or_into_a_broken_context_is_refused() {
    let text = "\
test t
  setup
    main.on
  step Check
    expect main.output == on
  main.set =
  main.off
";
    let document = document_lf(text);
    let mv = |node: usize, parent: Option<usize>, before: Option<usize>| EditOp::MoveBlock {
        node: id(&document, node),
        parent: parent.map(|line| id(&document, line)),
        before: before.map(|line| id(&document, line)),
    };
    // A step in a setup, a step at file level, a move under its own line.
    assert_eq!(
        refused(&document, mv(4, Some(2), None)),
        EditRefusal::PlaceNotAllowed
    );
    assert_eq!(
        refused(&document, mv(4, None, None)),
        EditRefusal::PlaceNotAllowed
    );
    assert_eq!(
        refused(&document, mv(4, Some(5), None)),
        EditRefusal::PlaceNotAllowed
    );
    assert_eq!(
        refused(&document, mv(4, Some(4), None)),
        EditRefusal::PlaceNotAllowed
    );
    // `before` that is not a child of the parent.
    assert_eq!(
        refused(&document, mv(7, Some(1), Some(3))),
        EditRefusal::PlaceNotAllowed
    );
    // The broken line, and a parent that is broken.
    assert_eq!(
        refused(&document, mv(6, Some(4), None)),
        EditRefusal::BrokenContext
    );
    assert_eq!(
        refused(&document, mv(7, Some(6), None)),
        EditRefusal::BrokenContext
    );
    let longer = document_lf(&format!("{text}wait 1 s\n"));
    assert_eq!(
        refused(
            &document,
            EditOp::MoveBlock {
                node: id(&longer, 8),
                parent: None,
                before: None,
            }
        ),
        EditRefusal::UnknownLine
    );
}

/// A block moved right after a broken line of unknown depth, deeper than it, would be bound
/// by it.
#[test]
fn a_move_under_a_broken_line_is_refused() {
    let text = "\
test t
  main.on
   main.set =
  ign.close
    within 1 s
      expect main.output == on
";
    let document = document_lf(text);
    let script = parse(&document);
    assert!(matches!(
        node_at(&document, &script, 3).kind,
        NodeKind::Broken
    ));
    assert_eq!(
        refused(
            &document,
            EditOp::MoveBlock {
                node: id(&document, 5),
                parent: Some(id(&document, 2)),
                before: None,
            }
        ),
        EditRefusal::BrokenContext
    );
}

/// The byte cases of contract 22 keep their byte order mark and their line endings under each
/// edit (plan 3.5).
#[test]
fn every_edit_keeps_the_mark_and_the_crlf_endings_of_the_full_case() {
    let document = document_of(TEXT_FULL_BOM_CRLF);
    let script = parse(&document);
    assert!(script.diagnostics.is_empty());
    // The lines are those of S3 (`hbs_script.md` 27.1): 12 the test, 13 to 15 its head, 17 to
    // 20 its setup, 22 to 26 the loop, 28 to 31 its teardown.
    let line = |number: usize| id(&document, number);
    let ops = [
        EditOp::InsertUses {
            type_name: TypeName::new("relay").unwrap(),
            role: name("ign"),
        },
        EditOp::InsertChild {
            parent: line(12),
            at: ChildPlace::First,
            text: "on fail continue".to_owned(),
        },
        EditOp::InsertChild {
            parent: line(25),
            at: ChildPlace::Last,
            text: "never bus.error".to_owned(),
        },
        EditOp::AddArgument {
            line: line(18),
            name: name("rate"),
            value: "1kHz".to_owned(),
        },
        EditOp::RemoveBlock { node: line(30) },
        EditOp::MoveBlock {
            node: line(19),
            parent: Some(line(17)),
            before: Some(line(18)),
        },
        EditOp::MoveBlock {
            node: line(20),
            parent: Some(line(28)),
            before: Some(line(29)),
        },
        EditOp::MoveBlock {
            node: line(14),
            parent: Some(line(12)),
            before: Some(line(13)),
        },
    ];
    for op in &ops {
        let plan = edit(&document, &script, op).unwrap_or_else(|refusal| {
            panic!("{op:?}: {refusal:?}");
        });
        let after = patched(&document, &plan.patches);
        let text = after.as_str();
        assert!(text.starts_with('\u{feff}'), "{op:?}");
        assert!(!text[3..].contains('\u{feff}'), "{op:?}");
        let lf = text.matches('\n').count();
        let crlf = text.matches("\r\n").count();
        assert_eq!(lf, crlf, "{op:?}: every ending is CRLF");
        assert!(text.ends_with("\r\n"), "{op:?}");
        assert!(parse(&after).diagnostics.is_empty(), "{op:?}\n{text}");
    }
}

#[test]
fn root_positions_and_duplication_preserve_comments_bom_endings_and_one_undo() {
    use hbs_text::TextBuffer;
    let original = "\u{feff}# block\r\ntest First\n  step S\r\n    wait 1 ms";
    let mut text = TextBuffer::new(TextDocument::parse(original.as_bytes()).unwrap());
    let source = text.snapshot();
    let first = id(&source, 2);
    let add = edit(
        &source,
        &parse(&source),
        &EditOp::InsertRoot {
            at: ChildPlace::Before(first),
            text: "test Before".into(),
        },
    )
    .unwrap();
    text.apply(&add.patches).unwrap();
    assert_eq!(
        text.snapshot().as_str(),
        "\u{feff}test Before\r\n# block\r\ntest First\n  step S\r\n    wait 1 ms"
    );
    text.undo().unwrap();
    assert_eq!(text.snapshot().as_str(), original);
    assert_eq!(
        edit(
            &source,
            &parse(&source),
            &EditOp::DuplicateBlock { node: first }
        ),
        Err(EditRefusal::PlaceNotAllowed)
    );
    let copy = edit(
        &source,
        &parse(&source),
        &EditOp::DuplicateNamed {
            node: first,
            name: "Second".into(),
            id: None,
        },
    )
    .unwrap();
    text.apply(&copy.patches).unwrap();
    assert_eq!(
        text.snapshot().as_str(),
        concat!(
            "\u{feff}# block\r\ntest First\n  step S\r\n    wait 1 ms",
            "\r\n# block\r\ntest Second\n  step S\r\n    wait 1 ms"
        )
    );
    text.undo().unwrap();
    assert_eq!(text.snapshot().as_str(), original);
    assert_eq!(
        edit(
            &source,
            &parse(&source),
            &EditOp::InsertRoot {
                at: ChildPlace::Before(id(&source, 3)),
                text: "test Invalid".into()
            }
        ),
        Err(EditRefusal::PlaceNotAllowed)
    );
}

#[test]
fn an_authored_empty_step_keeps_its_diagnostic_until_its_first_child() {
    use hbs_script::{WritePlace, insert_at};
    let a = TextDocument::parse(b"test Draft\n").unwrap();
    let patch = insert_at(
        &a,
        &parse(&a),
        WritePlace::Inside(id(&a, 1)),
        "step Add".into(),
    )
    .unwrap();
    let b = patched(&a, &patch.patches);
    assert_eq!(
        parse(&b)
            .diagnostics
            .iter()
            .map(|d| d.kind.0)
            .collect::<Vec<_>>(),
        ["empty-block"]
    );
    let patch = insert_at(
        &b,
        &parse(&b),
        WritePlace::Inside(id(&b, 2)),
        "wait 5 ms".into(),
    )
    .unwrap();
    let c = patched(&b, &patch.patches);
    assert!(parse(&c).diagnostics.is_empty());
    assert_eq!(c.as_bytes(), b"test Draft\n  step Add\n    wait 5 ms\n");
}

#[test]
fn a_bom_only_root_has_the_same_inserted_line_and_undo_as_an_empty_document() {
    for position in [ChildPlace::First, ChildPlace::Last] {
        let source = TextDocument::parse(b"\xef\xbb\xbf").unwrap();
        let addition = edit(
            &source,
            &parse(&source),
            &EditOp::InsertRoot {
                at: position,
                text: "uses supply main".into(),
            },
        )
        .unwrap();
        let mut buffer = hbs_text::TextBuffer::new(source);
        buffer.apply(&addition.patches).unwrap();
        assert_eq!(
            buffer.snapshot().as_bytes(),
            b"\xef\xbb\xbfuses supply main\n"
        );
        buffer.undo().unwrap();
        assert_eq!(buffer.snapshot().as_bytes(), b"\xef\xbb\xbf");
    }
}
#[test]
fn moving_a_middle_sibling_down_preserves_every_other_byte() {
    let doc = TextDocument::parse(
        b"test T\r\n  wait 1 ms\r\n  wait 2 ms\r\n  wait 3 ms\r\n  wait 4 ms\r\n",
    )
    .unwrap();
    let change = hbs_script::move_sibling(&doc, &parse(&doc), id(&doc, 3), false).unwrap();
    let mut buffer = hbs_text::TextBuffer::new(doc);
    buffer.apply(&change.patches).unwrap();
    assert_eq!(
        buffer.snapshot().as_bytes(),
        b"test T\r\n  wait 1 ms\r\n  wait 3 ms\r\n  wait 2 ms\r\n  wait 4 ms\r\n"
    );
}
