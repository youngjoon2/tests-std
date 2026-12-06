//! The session forms (package P3-N1, ADR 0061 and ADR 0062; `hbs_script.md` 33): the hand corpus
//! `fixtures/s15/session/syntax/session.hbt` reads without a finding into the nodes of the
//! contract, keeps its bytes and is in the standard form; the refused file gives exactly the
//! findings of `refused.diag`; a secret reference is `Reference::Secret` and only `$secret` with
//! exactly one name is one; the tokens, the outline and the insertion rules know `update`.

use hbs_script::session::{SECRET, UPDATE};
use hbs_script::{
    EditOp, Keyword, Node, NodeKind, Operand, OutlineKind, Reference, Script, TokenClass,
    ValueExpr, WritePlace, edit, format, insertion_rules, outline, parse, tokens,
};
use hbs_text::TextDocument;

use crate::support::{document_of, line_number, lines_with_a_node, nodes, patched, written};

const SESSION_HBT: &str = include_str!("../../../../fixtures/s15/session/syntax/session.hbt");
const REFUSED_HBT: &str = include_str!("../../../../fixtures/s15/session/syntax/refused.hbt");
const REFUSED_DIAG: &str = include_str!("../../../../fixtures/s15/session/syntax/refused.diag");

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

/// Acceptance (`hbs_script.md` 33.7): the corpus keeps its bytes, has one node for every line that
/// is neither blank nor a comment and no finding, and `format` changes nothing. Catches an
/// `update` line or a `$secret.` value read as a broken line, a line left out, and a standard
/// form that writes an `update` line otherwise.
#[test]
fn the_session_file_reads_back_without_a_finding_and_is_in_the_standard_form() {
    let document = document_of(SESSION_HBT);
    assert_eq!(document.as_str(), SESSION_HBT);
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

/// The nodes of the corpus are the contract's (`NodeKind::Update` with its argument line and
/// windows as children, the handle reads as sources of `ROLE.READING`), written here line by
/// line from the file. Catches an `update` line under another parent, its argument line or
/// window not taken as its children, and a line read as another kind.
#[test]
fn the_nodes_of_the_session_file_are_the_contracts() {
    let document = document_of(SESSION_HBT);
    let script = parse(&document);
    let expected: Vec<(usize, usize, &str)> = vec![
        (1, 0, "Version"),
        (2, 0, "Uses"),
        (4, 0, "Group"),
        (5, 4, "About"),
        (6, 4, "Param"),
        (7, 4, "Param"),
        (8, 4, "Action"),
        (10, 0, "Test"),
        (11, 10, "Setup"),
        (12, 11, "Start"),
        (13, 11, "Start"),
        (14, 10, "Step"),
        (15, 14, "Update"),
        (16, 15, "Within"),
        (17, 16, "Expect"),
        (18, 14, "Expect"),
        (19, 14, "Expect"),
        (20, 10, "Step"),
        (21, 20, "Update"),
        (22, 21, "ArgumentLine"),
        (23, 21, "Within"),
        (24, 23, "Always"),
        (25, 23, "Let"),
        (26, 10, "Step"),
        (27, 26, "Wait"),
        (28, 26, "Expect"),
        (29, 26, "Expect"),
        (30, 10, "Step"),
        (31, 30, "Slot"),
        (32, 31, "Expect"),
        (33, 31, "Expect"),
        (34, 30, "Update"),
        (35, 10, "Teardown"),
        (36, 35, "Stop"),
        (37, 35, "Stop"),
        (38, 35, "Attach"),
        (40, 0, "Test"),
        (41, 40, "Start"),
        (42, 40, "WaitUntil"),
        (43, 40, "Stop"),
        (44, 40, "Start"),
        (45, 44, "Within"),
        (46, 45, "Expect"),
        (47, 40, "WaitUntil"),
        (48, 40, "Expect"),
        (49, 40, "Stop"),
        (50, 40, "Attach"),
        (52, 0, "Test"),
        (53, 52, "Action"),
        (54, 52, "Call"),
        (55, 52, "Let"),
        (56, 52, "Action"),
    ];
    let found = shape(&document, &script);
    let found: Vec<(usize, usize, &str)> = found
        .iter()
        .map(|(line, parent, kind)| (*line, *parent, kind.as_str()))
        .collect();
    assert_eq!(found, expected);
    // The update lines: the handle, then the arguments of the line as an action's.
    for (line, handle, args) in [
        (15, "hb", vec![("data", "hex\"00 02\"")]),
        (21, "hb", vec![]),
        (34, "hb", vec![("data", "hex\"00 03\"")]),
    ] {
        let node = node_at(&document, &script, line);
        let NodeKind::Update(update) = &node.kind else {
            panic!("line {line} is not an update line");
        };
        assert_eq!(written(&document, update.handle.range), handle);
        assert_eq!(update.primary, None);
        let written_args: Vec<(&str, &str)> = update
            .args
            .iter()
            .map(|argument| {
                (
                    written(&document, argument.name.range),
                    written(&document, argument.value.range),
                )
            })
            .collect();
        assert_eq!(written_args, args, "line {line}");
    }
    // A handle read is the source of a reading: the first name is the handle as written.
    let NodeKind::Expect(judge) = &node_at(&document, &script, 18).kind else {
        panic!("line 18 is not an expect line");
    };
    let Operand::Reading { role, reading, .. } = &judge.condition.left else {
        panic!("line 18 reads no `ROLE.READING`");
    };
    assert_eq!(
        (role.value.as_str(), reading.value.as_str()),
        ("hb", "state")
    );
}

/// The secret references of the corpus are `Reference::Secret` of their one name, and a `$key`
/// of the group is a name (`hbs_script.md` 33.2). Catches `$secret.diag_key` read as a name and a
/// field, which the plan would look up as a `let`.
#[test]
fn a_secret_reference_is_its_own_reference() {
    let document = document_of(SESSION_HBT);
    let script = parse(&document);
    // The value of the line's `key` argument (the call names its role `port` first).
    let value_of = |line: usize| -> ValueExpr {
        let node = node_at(&document, &script, line);
        let args = match &node.kind {
            NodeKind::Action(action) => &action.args,
            NodeKind::Call(call) => &call.args,
            other => panic!("line {line}: {other:?}"),
        };
        args.iter()
            .find(|argument| written(&document, argument.name.range) == "key")
            .unwrap_or_else(|| panic!("line {line}: no `key` argument"))
            .value
            .value
            .clone()
    };
    let secret = ValueExpr::Reference(Reference::Secret {
        name: hbs_schema::fixtures::name("diag_key"),
    });
    assert_eq!(value_of(53), secret);
    assert_eq!(value_of(54), secret);
    assert_eq!(
        value_of(8),
        ValueExpr::Reference(Reference::Name {
            name: hbs_schema::fixtures::name("key"),
            field: None,
        })
    );
    // `$secret` alone, and with two names after it, is no value: `line-invalid`. A source
    // `$secret.<name>` stands by its form (the plan refuses it).
    for text in [
        format!("${SECRET}"),
        format!("${SECRET}.a.b"),
        format!("${SECRET}."),
    ] {
        let corpus = format!("hbt 1\nuses supply main\ntest t\n  main.set voltage={text}\n");
        let found: Vec<&str> = parse(&document_of(&corpus))
            .diagnostics
            .iter()
            .map(|diagnostic| diagnostic.kind.0)
            .collect();
        assert_eq!(found, ["line-invalid"], "{text}");
    }
    let source = "hbt 1\nuses supply main\ntest t\n  let k = $secret.key\n";
    assert_eq!(parse(&document_of(source)).diagnostics, Vec::new());
}

/// Acceptance: the findings of the refused file are exactly `refused.diag`: the four
/// `line-invalid` of `update` (no handle, a number, a dotted name, a piece left after the
/// arguments), `update` under a `within` and under a `slot` (`child-not-allowed`), and `$secret`
/// alone and with two names (`line-invalid`). Catches a missing finding, another kind, another
/// range.
#[test]
fn the_refused_places_give_the_hand_findings() {
    let document = document_of(REFUSED_HBT);
    let script = parse(&document);
    assert_eq!(diag_text(&document, &script), REFUSED_DIAG);
}

/// Section 33.5: `update` is a keyword and its handle a name, as the handle of `stop`; an update
/// line is no outline entry. Catches the keyword classed as an action's role (the line read as
/// `ROLE.VERB`) and an update line listed in the outline.
#[test]
fn the_tokens_and_the_outline_know_the_update_line() {
    let document = document_of(SESSION_HBT);
    let script = parse(&document);
    let found = tokens(&document, &script);
    let class_at = |line: usize, word: &str| {
        let content = document.lines()[line - 1].content;
        let offset = written(&document, content)
            .find(word)
            .unwrap_or_else(|| panic!("no `{word}` on line {line}"));
        let at = content.start + offset;
        found
            .iter()
            .find(|token| token.range.start == at)
            .map(|token| (written(&document, token.range), token.class))
    };
    assert_eq!(class_at(15, UPDATE), Some((UPDATE, TokenClass::Keyword)));
    assert_eq!(class_at(15, "hb"), Some(("hb", TokenClass::Name)));
    assert_eq!(class_at(37, "hb"), Some(("hb", TokenClass::Name)));
    let kinds: Vec<OutlineKind> = outline(&script).iter().map(|item| item.kind).collect();
    assert!(
        !kinds.is_empty()
            && kinds.iter().all(|kind| matches!(
                kind,
                OutlineKind::Test
                    | OutlineKind::Step
                    | OutlineKind::Setup
                    | OutlineKind::Teardown
                    | OutlineKind::Group
            )),
        "{kinds:?}"
    );
    let steps = kinds
        .iter()
        .filter(|kind| **kind == OutlineKind::Step)
        .count();
    assert_eq!(steps, 4);
}

/// Section 33.5: the insertion rules take `update` where an action stands and not in a window or
/// under a slot; `AddArgument` adds to an `update` line. Catches a menu that offers `update` in
/// a window (the edit would be `child-not-allowed`) and an update line that takes no argument.
#[test]
fn the_insertion_rules_and_the_arguments_take_the_update_line() {
    let document = document_of(SESSION_HBT);
    let script = parse(&document);
    let id = |line: usize| document.lines()[line - 1].id;
    let accepts = |place: WritePlace, keyword: Keyword| {
        insertion_rules(&document, &script, place)
            .unwrap_or_else(|refusal| panic!("{place:?}: {refusal:?}"))
            .accepts(Some(keyword))
    };
    assert!(accepts(WritePlace::After(id(19)), Keyword::Update));
    assert!(accepts(WritePlace::After(id(12)), Keyword::Update));
    assert!(!accepts(WritePlace::Inside(id(16)), Keyword::Update));
    assert!(!accepts(WritePlace::Inside(id(31)), Keyword::Update));
    let plan = edit(
        &document,
        &script,
        &EditOp::AddArgument {
            line: id(15),
            name: hbs_schema::fixtures::name("period"),
            value: "20ms".to_owned(),
        },
    )
    .unwrap_or_else(|refusal| panic!("{refusal:?}"));
    let after = patched(&document, &plan.patches);
    let line = after.lines()[14].content;
    assert_eq!(
        written(&after, line).trim_start(),
        "update hb data=hex\"00 02\" period=20ms"
    );
    assert_eq!(parse(&after).diagnostics, Vec::new());
}
