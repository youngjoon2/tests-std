//! The slot forms (package SLOT-N1, ADR 0067; `hbs_script.md` 32): the hand fixture of every
//! form reads without a finding into the nodes of the contract, keeps its bytes and is in the
//! standard form; the hand fixture of the refused places gives exactly the findings of
//! `fixtures/s13/slot/syntax/refused.diag`; the words `at end` are read off the end of an
//! `expect` line only, so that the `at` before them may be a unit; the tokens, the outline and
//! the insertion rules know the new lines.

use hbs_script::slot::{AT_END, SLOT, THEN};
use hbs_script::{
    ConditionTest, EditOp, Keyword, Node, NodeKind, OutlineKind, Script, TokenClass, ValueExpr,
    WritePlace, edit, format, insert_at, insertion_rules, outline, parse, tokens,
};
use hbs_text::TextDocument;

use crate::support::{document_of, line_number, lines_with_a_node, nodes, patched, written};

const SLOT_HBT: &str = include_str!("../../../../fixtures/s13/slot/syntax/slot.hbt");
const REFUSED_HBT: &str = include_str!("../../../../fixtures/s13/slot/syntax/refused.hbt");
const REFUSED_DIAG: &str = include_str!("../../../../fixtures/s13/slot/syntax/refused.diag");

/// The diagnostics in the `hbs-diag 1` form of `hbs_script.md` 12.1.
fn diag_text(document: &TextDocument, script: &Script) -> String {
    let mut text = String::from("hbs-diag 1\n");
    for diagnostic in &script.diagnostics {
        let Some(position) = document.position(diagnostic.range.start) else {
            panic!("{:?} starts off a character", diagnostic.range);
        };
        text.push_str(&format!(
            "{}:{} {} {} {} {}..{}\n",
            position.line,
            position.column,
            diagnostic.severity.as_str(),
            diagnostic.layer.as_str(),
            diagnostic.kind.0,
            diagnostic.range.start,
            diagnostic.range.end,
        ));
    }
    text
}

/// The name of a node kind: the first word of its `Debug` form.
fn head(kind: &NodeKind) -> String {
    let label = format!("{kind:?}");
    label
        .split(|letter: char| !letter.is_ascii_alphanumeric())
        .next()
        .unwrap_or_default()
        .to_owned()
}

/// Every node as (its line, the line of its parent or 0, the name of its kind), in line order.
fn shape(document: &TextDocument, script: &Script) -> Vec<(usize, usize, String)> {
    fn walk(
        document: &TextDocument,
        nodes: &[Node],
        parent: usize,
        into: &mut Vec<(usize, usize, String)>,
    ) {
        for node in nodes {
            let line = line_number(document, node);
            into.push((line, parent, head(&node.kind)));
            walk(document, &node.children, line, into);
        }
    }
    let mut all = Vec::new();
    walk(document, &script.nodes, 0, &mut all);
    all
}

fn node_at<'s>(document: &TextDocument, script: &'s Script, line: usize) -> &'s Node {
    nodes(script)
        .into_iter()
        .find(|node| line_number(document, node) == line)
        .unwrap_or_else(|| panic!("no node on line {line}"))
}

/// Acceptance 1: the hand file keeps its bytes, has one node for every line that is neither
/// blank nor a comment and no finding, and `format` changes nothing. Catches a slot form read
/// as a broken line, a line left out, and a standard form that writes a slot line otherwise.
#[test]
fn the_slot_file_reads_back_without_a_finding_and_is_in_the_standard_form() {
    let document = document_of(SLOT_HBT);
    assert_eq!(document.as_str(), SLOT_HBT);
    let script = parse(&document);
    assert_eq!(script.diagnostics, Vec::new());
    let found: Vec<usize> = nodes(&script)
        .iter()
        .map(|node| line_number(&document, node))
        .collect();
    let mut sorted = found.clone();
    sorted.sort_unstable();
    assert_eq!(found, sorted);
    assert_eq!(found, lines_with_a_node(&document));
    assert_eq!(format(&document, &script), Ok(Vec::new()));
}

/// Acceptance 1: the nodes of the hand file are the contract's (`NodeKind::Slot`,
/// `NodeKind::Then`, `Judge::at_end`) and stand where section 32.3 puts them: written here
/// line by line from the file. Catches a `slot` line that is not the step's child, a `then`
/// line that is not the `expect` line's child, and a line read as another kind.
#[test]
fn the_nodes_of_the_slot_file_are_the_contracts() {
    let document = document_of(SLOT_HBT);
    let script = parse(&document);
    let expected: Vec<(usize, usize, &str)> = vec![
        (1, 0, "Version"),
        (3, 0, "Uses"),
        (4, 0, "Uses"),
        (5, 0, "Uses"),
        (6, 0, "Uses"),
        (8, 0, "Test"),
        (9, 8, "OnFail"),
        (10, 8, "Step"),
        (11, 10, "Slot"),
        (13, 11, "Expect"),
        (15, 11, "Expect"),
        (17, 10, "Action"),
        (18, 8, "Step"),
        (19, 18, "Slot"),
        (21, 18, "Action"),
        (23, 0, "Test"),
        (24, 23, "Step"),
        (25, 24, "Slot"),
        (26, 25, "Expect"),
        (27, 26, "Then"),
        (28, 26, "Then"),
        (29, 25, "Never"),
        (30, 25, "Let"),
        (31, 25, "Expect"),
        (32, 24, "Action"),
        (33, 24, "Action"),
        (34, 24, "Action"),
        (35, 23, "Step"),
        (36, 35, "Slot"),
        (37, 36, "Always"),
        (38, 36, "Expect"),
        (39, 23, "Step"),
        (40, 39, "Action"),
        (41, 40, "Within"),
        (42, 41, "Expect"),
        (43, 42, "Then"),
        (44, 23, "Teardown"),
        (45, 44, "Action"),
    ];
    let found = shape(&document, &script);
    let found: Vec<(usize, usize, &str)> = found
        .iter()
        .map(|(line, parent, kind)| (*line, *parent, kind.as_str()))
        .collect();
    assert_eq!(found, expected);
    // The ranges: the node range is the code of the line, the slot's length and the words
    // `at end` are their own bytes.
    for (line, length) in [(11, "10 ms"), (19, "500 ms"), (25, "20 ms"), (36, "100 ms")] {
        let node = node_at(&document, &script, line);
        assert_eq!(written(&document, node.range), format!("slot {length}"));
        let NodeKind::Slot(slot) = &node.kind else {
            panic!("line {line} is not a slot line");
        };
        assert_eq!(written(&document, slot.length.range), length);
        assert!(matches!(slot.length.value, ValueExpr::Quantity { .. }));
    }
    for (line, condition) in [
        (27, "BUS_B.frame id=0x100 == hex\"02\""),
        (28, "BUS_B.frame id=256 == hex\"03\""),
        (43, "BUS_B.frame id=0x200 == hex\"02\""),
    ] {
        let node = node_at(&document, &script, line);
        assert_eq!(written(&document, node.range), format!("then {condition}"));
        let NodeKind::Then(judge) = &node.kind else {
            panic!("line {line} is not a then line");
        };
        assert_eq!(written(&document, judge.condition.range), condition);
        assert_eq!((judge.hold.as_ref(), judge.at_end), (None, None));
    }
    let end_read = node_at(&document, &script, 31);
    let NodeKind::Expect(judge) = &end_read.kind else {
        panic!("line 31 is not an expect line");
    };
    let at_end = judge
        .at_end
        .unwrap_or_else(|| panic!("line 31 has no end read"));
    assert_eq!(written(&document, at_end), "at end");
    assert_eq!(
        written(&document, judge.condition.range),
        "main.output == on"
    );
    assert_eq!(
        written(&document, end_read.range),
        "expect main.output == on at end"
    );
    // No other line has the words.
    let ends = nodes(&script)
        .iter()
        .filter(|node| matches!(&node.kind, NodeKind::Expect(judge) if judge.at_end.is_some()))
        .count();
    assert_eq!(ends, 1);
}

/// Acceptance 2: the findings of the refused places are exactly `refused.diag`: the three
/// `slot-not-first` (a slot in a test body, a slot as the second line of a step, a second
/// slot), the action under a slot, the two `then-needs-expect` (under an `expect` with a hold,
/// under a step) and the end read in a `within`. Catches a missing finding, another kind, and
/// another range.
#[test]
fn the_refused_places_give_the_hand_findings() {
    let document = document_of(REFUSED_HBT);
    let script = parse(&document);
    assert_eq!(diag_text(&document, &script), REFUSED_DIAG);
}

/// Acceptance 6 (`hbs_script.md` 32.2): `at end` is the line's last two tokens, read before the
/// condition, so the `at` before them is the unit of the value (`== 1 at at end`); `== 1 at
/// end` compares with the number 1. Catches `at` read as the unit of 1 there (the line would
/// break on `end`) and the words read anywhere but at the end.
#[test]
fn the_at_before_the_end_read_is_a_unit() {
    let text = "hbt 1\nuses supply main\ntest t\n  step s\n    slot 10 ms\n      \
                expect main.voltage == 1 at at end\n      expect main.voltage == 1 at end\n    \
                main.on\n";
    let document = document_of(text);
    let script = parse(&document);
    assert_eq!(script.diagnostics, Vec::new());
    for (line, unit) in [(6, Some("at")), (7, None)] {
        let NodeKind::Expect(judge) = &node_at(&document, &script, line).kind else {
            panic!("line {line} is not an expect line");
        };
        let ConditionTest::Compare { value, .. } = &judge.condition.test else {
            panic!("line {line} has no comparison");
        };
        let found = match &value.value {
            ValueExpr::Quantity { unit, .. } => Some(unit.value.as_str()),
            ValueExpr::Number(_) => None,
            other => panic!("line {line}: {other:?}"),
        };
        assert_eq!(found, unit, "line {line}");
        let at_end = judge.at_end.unwrap_or_else(|| panic!("line {line}"));
        assert_eq!(written(&document, at_end), AT_END.join(" "));
    }
    assert_eq!(format(&document, &script), Ok(Vec::new()));
}

/// Section 32.2: the forms that are no form. `at end` after `always`, `never`, `watch` and
/// `wait until`, and with a hold, is `line-invalid` (not the unit of the value before it);
/// `then` with a hold and `slot` without a value or with more are `line-invalid`; a line under
/// a `then` line is `child-not-allowed`; `then` after a condition stays `then-reserved`; a step
/// with only its slot line is no empty block. Each line names the one finding it must give.
#[test]
fn the_slot_forms_refuse_what_is_no_form() {
    let text = "hbt 1\nuses supply main\nuses can BUS\ntest t\n  \
                watch never main.output == off at end\n  \
                step a\n    slot 10 ms\n      \
                always main.output == on at end\n      \
                never BUS.frame id=0x100 at end\n      \
                expect main.voltage == 1 V for 5 ms at end\n      \
                expect BUS.frame id=0x100\n        \
                then BUS.frame id=0x100 for 5 ms\n        \
                then BUS.frame id=0x100\n          \
                then BUS.frame id=0x100\n        \
                then BUS.frame id=0x100 then\n    \
                wait until main.output == on timeout 1 s at end\n  \
                step b\n    slot\n  \
                step c\n    slot 10 ms 5 ms\n  \
                step d\n    slot 10 ms\n";
    let document = document_of(text);
    let script = parse(&document);
    let found: Vec<(usize, &str)> = script
        .diagnostics
        .iter()
        .map(|diagnostic| {
            let line = document
                .position(diagnostic.range.start)
                .map_or(0, |position| position.line);
            (line, diagnostic.kind.0)
        })
        .collect();
    assert_eq!(
        found,
        [
            (5, "line-invalid"),
            (8, "line-invalid"),
            (9, "line-invalid"),
            (10, "line-invalid"),
            (12, "line-invalid"),
            (14, "child-not-allowed"),
            (15, "then-reserved"),
            (16, "line-invalid"),
            (18, "line-invalid"),
            (20, "line-invalid"),
        ]
    );
}

/// Section 32.5: `slot` and `then` are keywords, `at` and `end` words of the line like `for`;
/// the slot line is no outline entry. Catches the new words classed as names or broken, and a
/// slot line listed in the outline.
#[test]
fn the_tokens_and_the_outline_know_the_slot_forms() {
    let document = document_of(SLOT_HBT);
    let script = parse(&document);
    let found = tokens(&document, &script);
    let class_of = |word_at: usize| {
        found
            .iter()
            .find(|token| token.range.start == word_at)
            .map(|token| (written(&document, token.range), token.class))
    };
    let at = |line: usize, word: &str| {
        let content = document.lines()[line - 1].content;
        let offset = written(&document, content)
            .find(word)
            .unwrap_or_else(|| panic!("no `{word}` on line {line}"));
        content.start + offset
    };
    assert_eq!(class_of(at(11, SLOT)), Some((SLOT, TokenClass::Keyword)));
    assert_eq!(class_of(at(11, "10")), Some(("10", TokenClass::Number)));
    assert_eq!(class_of(at(11, "ms")), Some(("ms", TokenClass::Unit)));
    assert_eq!(class_of(at(27, THEN)), Some((THEN, TokenClass::Keyword)));
    assert_eq!(
        class_of(at(31, " at ") + 1),
        Some(("at", TokenClass::Keyword))
    );
    assert_eq!(
        class_of(at(31, " end") + 1),
        Some(("end", TokenClass::Keyword))
    );
    let kinds: Vec<OutlineKind> = outline(&script).iter().map(|item| item.kind).collect();
    assert_eq!(
        kinds,
        [
            OutlineKind::Test,
            OutlineKind::Step,
            OutlineKind::Step,
            OutlineKind::Test,
            OutlineKind::Step,
            OutlineKind::Step,
            OutlineKind::Step,
            OutlineKind::Teardown,
        ]
    );
}

/// Section 32.5: the insertion rules take `slot` at the first child place of a step without a
/// slot only, and `then` under an `expect` of a window without a hold and without an end read
/// only; an insertion there gives a document without a finding. Catches a menu that offers
/// `slot` elsewhere (the edit would make `slot-not-first`) or `then` under any `expect`.
#[test]
fn the_insertion_rules_place_slot_and_then() {
    let document = document_of(SLOT_HBT);
    let script = parse(&document);
    let id = |line: usize| document.lines()[line - 1].id;
    let accepts = |place: WritePlace, keyword: Keyword| {
        insertion_rules(&document, &script, place)
            .unwrap_or_else(|refusal| panic!("{place:?}: {refusal:?}"))
            .accepts(Some(keyword))
    };
    // A step without a slot, before its first line.
    assert!(accepts(WritePlace::Before(id(40)), Keyword::Slot));
    // After its first line, inside it (the last place), in a step with a slot, under a slot.
    assert!(!accepts(WritePlace::After(id(40)), Keyword::Slot));
    assert!(!accepts(WritePlace::Inside(id(39)), Keyword::Slot));
    assert!(!accepts(WritePlace::Before(id(17)), Keyword::Slot));
    assert!(!accepts(WritePlace::Before(id(11)), Keyword::Slot));
    assert!(!accepts(WritePlace::Inside(id(11)), Keyword::Slot));
    // `then` under an `expect` of a `within` and of a `slot`; not under one with a hold, an
    // end read, outside a window, nor under a slot or a `then`.
    assert!(accepts(WritePlace::Inside(id(42)), Keyword::Then));
    assert!(accepts(WritePlace::Inside(id(26)), Keyword::Then));
    assert!(accepts(WritePlace::Inside(id(13)), Keyword::Then));
    assert!(!accepts(WritePlace::Inside(id(38)), Keyword::Then));
    assert!(!accepts(WritePlace::Inside(id(31)), Keyword::Then));
    assert!(!accepts(WritePlace::Inside(id(25)), Keyword::Then));
    assert!(!accepts(WritePlace::Inside(id(27)), Keyword::Then));
    // The edits the rules offer are planned and leave no finding.
    for (place, text) in [
        (WritePlace::Before(id(40)), "slot 50 ms"),
        (
            WritePlace::Inside(id(42)),
            "then BUS_B.frame id=0x200 == hex\"03\"",
        ),
    ] {
        let plan = insert_at(&document, &script, place, text.to_owned())
            .unwrap_or_else(|refusal| panic!("{text}: {refusal:?}"));
        let after = patched(&document, &plan.patches);
        assert_eq!(parse(&after).diagnostics, Vec::new(), "{}", after.as_str());
    }
    // A slot inserted elsewhere is refused by the check of the edited text.
    let refused = edit(
        &document,
        &script,
        &EditOp::InsertChild {
            parent: id(39),
            at: hbs_script::ChildPlace::Last,
            text: "slot 50 ms".to_owned(),
        },
    );
    assert!(refused.is_err());
}
