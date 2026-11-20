//! Properties of `parse` and `parse_condition` on any text (contract 15, sections 8 and 9):
//! no panic, every line that is neither blank nor a comment in exactly one node and in line
//! order, every range a range of the line as written, the findings in order with the number
//! section 7 gives each line, and one grammar for a condition alone and on a line.
//!
//! The texts are drawn from the words of HBT 1 and of the stage-1 subset, broken forms of
//! them, the letters section 5.2 refuses, quotes, comments, byte order marks, both line
//! endings and any character. The checks are written from the description document, not
//! from the parser: lines, indentation and comments are found here again by hand.

use hbs_schema::{Decimal, DiagnosticData, Layer, Name, Severity, Spanned};
use hbs_script::{
    Condition, ConditionTest, Node, NodeKind, Operand, Script, ScriptKind, UnsupportedKind,
    ValueExpr, parse, parse_condition,
};
use hbs_text::{ByteRange, TextDocument};
use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::TestCaseError;

use crate::kind::NAMES;
use crate::support::{
    line_number, line_of, lines_with_a_node, moved, moved_condition, range, unheld, written,
};

/// Words of conditions and of the rest of a line: forms of the subset, forms of later
/// contracts, and broken forms.
const WORDS: &[&str] = &[
    "main.output",
    "main.voltage",
    "main.setpoint.voltage",
    "output",
    "a.b.c.d",
    "main.",
    "call",
    "$v",
    "$a.b",
    "==",
    "!=",
    "<",
    "<=",
    ">",
    ">=",
    "=",
    "in",
    "..",
    "for",
    "contains",
    "matches",
    "id=1",
    "id",
    "=5",
    "1",
    "12V",
    "0.5",
    "-0.5V",
    "+12",
    "11.5",
    "V",
    "A",
    "ms",
    "s",
    "full",
    "until",
    "needs",
    "on",
    "off",
    "+-",
    "0x30",
    "0b10",
    "1_000",
    "012",
    ".5",
    "5.",
    "1..2",
    "\"BOOT OK\"",
    "'a b'",
    "'it''s'",
    "\"open",
    "'open",
    "\"a\\\" b\"",
    "hex\"DE AD\"",
    "x\ty",
    "\t",
    "\u{a0}",
    "\u{3000}",
    "\u{201c}q\u{201d}",
    "\u{2018}",
    "전원",
    "a#b",
    "voltage=12V",
    "limit=2A",
    "voltage",
    "4294967296",
    "99999999999999999999999999999999999999999",
    "1.0000000000000000000000000000001",
];

/// First words of a line: the keywords, actions, vendor actions, argument lines and broken
/// heads.
const HEADS: &[&str] = &[
    "hbt",
    "uses",
    "test",
    "about",
    "setup",
    "teardown",
    "within",
    "expect",
    "always",
    "wait",
    "main.set",
    "main.on",
    "main.off",
    "on.set",
    "step",
    "repeat",
    "group",
    "import",
    "in",
    "for",
    "never",
    "id",
    "main.acme.ramp",
    "voltage=12V",
    "voltage",
    "main",
    "Test",
    "<<<<<<<",
    "=======",
    ">>>>>>>",
    "x\ty",
    "\u{a0}main.on",
];

const GAPS: &[&str] = &[" ", " ", "  "];

const LINE_ENDS: &[&str] = &["", "", "", " # note", "  #", " #c", " "];

const ENDINGS: &[&str] = &["\n", "\n", "\r\n"];

const LETTERS: &[char] = &['\n', '\r', ' ', '\t', '"', '\'', '#', '=', '.', '\u{feff}'];

const PLAIN: &[char] = &['a', 'm', '1', '0', 'V'];

const INDENTATIONS: &[&str] = &[
    "", "", "", " ", "  ", "  ", "  ", "   ", "    ", "    ", "      ", "        ", "\t", " \t",
    "\t  ",
];

fn word() -> impl Strategy<Value = String> {
    prop_oneof![
        8 => select(WORDS).prop_map(str::to_owned),
        1 => any::<char>().prop_map(String::from),
    ]
}

/// A line without its ending: code, a blank line, a comment line or spaces only.
fn line() -> impl Strategy<Value = String> {
    let code = (
        select(INDENTATIONS),
        prop_oneof![3 => select(HEADS).prop_map(str::to_owned), 1 => word()],
        proptest::collection::vec(word(), 0..6),
        select(GAPS),
        select(LINE_ENDS),
    )
        .prop_map(|(indentation, head, words, gap, end)| {
            let mut line = format!("{indentation}{head}");
            for word in words {
                line.push_str(gap);
                line.push_str(&word);
            }
            line.push_str(end);
            line
        });
    prop_oneof![
        10 => code,
        1 => Just(String::new()),
        1 => select(INDENTATIONS).prop_map(|indentation| format!("{indentation}# comment")),
        1 => Just("    ".to_owned()),
    ]
}

/// A document of such lines, with or without a byte order mark, with LF and CRLF endings,
/// and with or without an ending on the last line.
fn document_text() -> impl Strategy<Value = String> {
    (
        any::<bool>(),
        proptest::collection::vec((line(), select(ENDINGS)), 0..24),
        any::<bool>(),
    )
        .prop_map(|(mark, lines, last_ending)| {
            let mut text = if mark {
                "\u{feff}".to_owned()
            } else {
                String::new()
            };
            let count = lines.len();
            for (index, (line, ending)) in lines.into_iter().enumerate() {
                text.push_str(&line);
                if index + 1 < count || last_ending {
                    text.push_str(ending);
                }
            }
            text
        })
}

/// Any characters, with line feeds, carriage returns, tabs, quotes and `#` among them.
fn any_text() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        prop_oneof![
            4 => any::<char>(),
            2 => select(LETTERS),
            2 => select(PLAIN),
        ],
        0..160,
    )
    .prop_map(String::from_iter)
}

/// A condition text: words and characters, without line breaks and without `#`, which on a
/// line would start a comment.
fn condition_text() -> impl Strategy<Value = String> {
    let letter = any::<char>().prop_filter("no line break and no `#`", |letter| {
        !matches!(letter, '\n' | '\r' | '#')
    });
    proptest::collection::vec(
        prop_oneof![8 => select(WORDS).prop_map(str::to_owned), 1 => letter.prop_map(String::from)],
        0..7,
    )
    .prop_map(|words| words.join(" "))
}

fn document(text: &str) -> Result<TextDocument, TestCaseError> {
    TextDocument::parse(text.as_bytes())
        .map_err(|error| TestCaseError::fail(format!("not a text document: {error:?}")))
}

/// The layer of each kind (contract 15, section 7).
fn layer_of(kind: &str) -> Layer {
    match kind {
        "title-duplicate"
        | "section-order"
        | "indent-not-multiple"
        | "indent-jump"
        | "orphan-indent"
        | "child-not-allowed" => Layer::Structure,
        _ => Layer::Syntax,
    }
}

/// The indentation of the line of a node: the spaces and tabs at the start of its content.
fn indentation<'d>(document: &'d TextDocument, node: &Node) -> &'d str {
    let content = written(document, line_of(document, node).content);
    &content[..content.len() - content.trim_start_matches([' ', '\t']).len()]
}

/// Every node with the kind of its parent (`None` for a node in the file), parents first.
fn with_parents(script: &Script) -> Vec<(&Node, Option<&NodeKind>)> {
    let mut all = Vec::new();
    let mut stack: Vec<(&Node, Option<&NodeKind>)> =
        script.nodes.iter().rev().map(|node| (node, None)).collect();
    while let Some((node, parent)) = stack.pop() {
        all.push((node, parent));
        stack.extend(
            node.children
                .iter()
                .rev()
                .map(|child| (child, Some(&node.kind))),
        );
    }
    all
}

fn check_name(document: &TextDocument, name: &Spanned<Name>) -> Result<(), TestCaseError> {
    prop_assert_eq!(written(document, name.range), name.value.as_str());
    Ok(())
}

/// A value: its text is the number as written, with its unit, or the word.
fn check_value(document: &TextDocument, value: &Spanned<ValueExpr>) -> Result<(), TestCaseError> {
    let text = written(document, value.range);
    match &value.value {
        ValueExpr::Number(number) => prop_assert_eq!(Decimal::parse(text), Ok(*number)),
        ValueExpr::Quantity { number, unit } => {
            prop_assert_eq!(unit.range.end, value.range.end);
            prop_assert!(value.range.start < unit.range.start);
            prop_assert_eq!(written(document, unit.range), unit.value.as_str());
            let before = written(document, range(value.range.start, unit.range.start));
            prop_assert_eq!(Decimal::parse(before.trim_end_matches(' ')), Ok(*number));
        }
        ValueExpr::Word(word) => prop_assert_eq!(text, word.as_str()),
        ValueExpr::Unsupported => {}
        other => prop_assert!(false, "a value this test does not know: {:?}", other),
    }
    Ok(())
}

/// The parts of a condition, in the order of the line, after checking each.
fn condition_parts(
    document: &TextDocument,
    condition: &Condition,
) -> Result<Vec<ByteRange>, TestCaseError> {
    let mut parts = Vec::new();
    match &condition.left {
        Operand::Reading {
            role,
            reading,
            field,
            ..
        } => {
            for name in [Some(role), Some(reading), field.as_ref()]
                .into_iter()
                .flatten()
            {
                check_name(document, name)?;
                parts.push(name.range);
            }
        }
        Operand::Bare(name) => {
            check_name(document, name)?;
            parts.push(name.range);
        }
        other => prop_assert!(false, "an operand this test does not know: {:?}", other),
    }
    let values = match &condition.test {
        ConditionTest::Compare { op, value } => {
            parts.push(op.range);
            vec![value]
        }
        ConditionTest::InRange { low, high } => vec![low, high],
        other => {
            return Err(TestCaseError::fail(format!(
                "a test this test does not know: {other:?}"
            )));
        }
    };
    for value in values {
        prop_assert!(value.value != ValueExpr::Unsupported, "{:?}", condition);
        check_value(document, value)?;
        parts.push(value.range);
    }
    prop_assert_eq!(condition.range.start, parts[0].start);
    prop_assert_eq!(condition.range.end, parts[parts.len() - 1].end);
    Ok(parts)
}

/// The token ranges of a typed node, in the order of the line, after checking what each
/// holds. A node that is not typed has none.
fn parts(document: &TextDocument, node: &Node) -> Result<Vec<ByteRange>, TestCaseError> {
    let mut parts = Vec::new();
    match &node.kind {
        NodeKind::Version(number) => {
            prop_assert_eq!(
                written(document, number.range).parse::<u32>(),
                Ok(number.value)
            );
            parts.push(number.range);
        }
        NodeKind::Uses(uses) => {
            prop_assert_eq!(
                written(document, uses.type_name.range),
                uses.type_name.value.as_str()
            );
            parts.push(uses.type_name.range);
            for name in [&uses.role].into_iter().chain(&uses.needs) {
                check_name(document, name)?;
                parts.push(name.range);
            }
        }
        NodeKind::Test(title) | NodeKind::About(title) => {
            prop_assert_eq!(written(document, title.range), title.value.as_str());
            prop_assert_eq!(title.range.end, node.range.end);
            parts.push(title.range);
        }
        NodeKind::Action(action) => {
            for name in [&action.role, &action.verb] {
                check_name(document, name)?;
                parts.push(name.range);
            }
            if let Some(primary) = &action.primary {
                check_value(document, primary)?;
                parts.push(primary.range);
            }
            for argument in &action.args {
                check_name(document, &argument.name)?;
                check_value(document, &argument.value)?;
                parts.push(argument.name.range);
                parts.push(argument.value.range);
            }
        }
        NodeKind::Within(within) => {
            for value in within.delay.iter().chain([&within.length]) {
                check_value(document, value)?;
                parts.push(value.range);
            }
            if let Some(full) = within.full {
                prop_assert_eq!(written(document, full), "full");
                parts.push(full);
            }
        }
        NodeKind::Expect(judge) | NodeKind::Always(judge) => {
            parts.extend(condition_parts(document, &judge.condition)?);
        }
        NodeKind::Wait(duration) => {
            check_value(document, duration)?;
            parts.push(duration.range);
        }
        _ => {}
    }
    Ok(parts)
}

/// Sections 3.3, 8 numbers 2 to 4 and 9: every line in one node, in line order; the node
/// range is the line without indentation, comment and ending; the token ranges are the text
/// as written, in order, without overlap, inside the node.
fn check_nodes(document: &TextDocument, script: &Script) -> Result<(), TestCaseError> {
    let all = with_parents(script);
    let numbers: Vec<usize> = all
        .iter()
        .map(|(node, _)| line_number(document, node))
        .collect();
    prop_assert_eq!(numbers, lines_with_a_node(document));
    for (node, parent) in all {
        let line = line_of(document, node);
        let indented = indentation(document, node);
        prop_assert_eq!(node.range.start, line.content.start + indented.len());
        prop_assert!(node.range.start < node.range.end);
        prop_assert!(node.range.end <= line.content.end);
        let text = written(document, node.range);
        let after = written(document, range(node.range.end, line.content.end));
        let first = text.split(' ').next().unwrap_or(text);
        if first == "test" || first == "about" {
            // A title runs to the end of the line, spaces at its end included.
            prop_assert!(after.is_empty(), "{:?}", text);
        } else {
            // Spaces, then a comment that a space comes before, may be left of the line.
            let comment = after.trim_start_matches(' ');
            let comment_or_nothing =
                comment.is_empty() || (comment.starts_with('#') && comment.len() < after.len());
            prop_assert!(comment_or_nothing, "{:?} then {:?}", text, after);
            // A space ends the node only inside a quote that no quote closes.
            if text.ends_with(' ') {
                prop_assert!(after.is_empty() && text.contains(['"', '\'']), "{:?}", text);
            }
        }
        let mut end_of_previous = node.range.start;
        for part in parts(document, node)? {
            prop_assert!(end_of_previous <= part.start, "{:?} in {:?}", part, text);
            prop_assert!(part.start < part.end);
            prop_assert!(part.end <= node.range.end);
            end_of_previous = part.end;
        }
        // Section 4.2: an uninterpreted line stands under a line that is not typed, side by
        // side with its siblings.
        if node.kind == NodeKind::Uninterpreted {
            prop_assert!(node.children.is_empty());
            prop_assert!(matches!(
                parent,
                Some(NodeKind::Unsupported(_) | NodeKind::Broken)
            ));
        }
    }
    Ok(())
}

/// Sections 7 and 8 numbers 5 and 6: the findings in the order of their start, each of a
/// fixed kind in its layer; `Unsupported` and `Broken` lines have one, uninterpreted lines
/// none, and the lines broken by a tab at their head share one.
fn check_findings(document: &TextDocument, script: &Script) -> Result<(), TestCaseError> {
    let findings = &script.diagnostics;
    for pair in findings.windows(2) {
        prop_assert!(pair[0].range.start < pair[1].range.start, "{:?}", pair);
    }
    for finding in findings {
        prop_assert_eq!(finding.severity, Severity::Error);
        prop_assert_eq!(&finding.data, &DiagnosticData::None);
        prop_assert!(NAMES.iter().any(|(_, name)| *name == finding.kind.0));
        prop_assert_eq!(finding.layer, layer_of(finding.kind.0));
        prop_assert!(document.text(finding.range).is_some());
    }
    let line_at = |offset: usize| document.position(offset).map(|position| position.line);
    let mut counted = 0;
    let mut tab_lines = 0;
    for (node, _) in with_parents(script) {
        let number = line_number(document, node);
        let content = line_of(document, node).content;
        let here: Vec<_> = findings
            .iter()
            .filter(|finding| line_at(finding.range.start) == Some(number))
            .collect();
        counted += here.len();
        for finding in &here {
            prop_assert!(content.start <= finding.range.start);
            prop_assert!(finding.range.end <= content.end);
        }
        let kinds: Vec<&str> = here.iter().map(|finding| finding.kind.0).collect();
        match &node.kind {
            NodeKind::Unsupported(_) => {
                prop_assert_eq!(kinds, vec![ScriptKind::NotSupportedYet.as_str()]);
                prop_assert_eq!(here[0].range, node.range);
            }
            NodeKind::Broken if indentation(document, node).contains('\t') => {
                tab_lines += 1;
                let expected: &[&str] = if tab_lines == 1 {
                    &["tab-in-indent"]
                } else {
                    &[]
                };
                prop_assert_eq!(kinds, expected);
            }
            NodeKind::Broken => {
                prop_assert_eq!(kinds.len(), 1);
                prop_assert!(kinds[0] != "tab-in-indent");
            }
            NodeKind::Uninterpreted => prop_assert!(kinds.is_empty()),
            _ => {
                let allowed = [
                    "version-unknown",
                    "not-supported-yet",
                    "section-order",
                    "title-duplicate",
                ];
                prop_assert!(kinds.len() <= 3, "{:?}", kinds);
                for (index, kind) in kinds.iter().enumerate() {
                    prop_assert!(allowed.contains(kind), "{:?}", kinds);
                    prop_assert!(!kinds[index + 1..].contains(kind), "{:?}", kinds);
                }
            }
        }
    }
    prop_assert_eq!(counted, findings.len());
    Ok(())
}

fn check(text: &str) -> Result<(), TestCaseError> {
    let document = document(text)?;
    let script = parse(&document);
    // Section 8 number 8: the same bytes give the same script.
    prop_assert_eq!(&parse(&document), &script);
    check_nodes(&document, &script)?;
    check_findings(&document, &script)
}

/// Section 8 number 9: any text reads without panic. A condition that reads holds no value
/// of a later contract and ranges into the text; a refusal is one finding of a fixed kind in
/// the syntax layer, inside the text.
fn check_condition_alone(text: &str) -> Result<(), TestCaseError> {
    match parse_condition(text) {
        Ok(read) => {
            let document = document(text)?;
            condition_parts(&document, &read)?;
        }
        Err(finding) => {
            prop_assert!(NAMES.iter().any(|(_, name)| *name == finding.kind.0));
            prop_assert_eq!(finding.layer, Layer::Syntax);
            prop_assert_eq!(finding.severity, Severity::Error);
            prop_assert!(text.get(finding.range.start..finding.range.end).is_some());
        }
    }
    Ok(())
}

/// Section 8 number 10: the condition of an `expect` line reads as the same text alone.
fn check_condition_on_a_line(text: &str) -> Result<(), TestCaseError> {
    let head = "test t\n  expect ";
    let document = document(&format!("{head}{text}\n"))?;
    let script = parse(&document);
    let line = &script.nodes[0].children[0];
    let at = head.len();
    match parse_condition(text) {
        Ok(alone) => {
            prop_assert_eq!(
                &line.kind,
                &NodeKind::Expect(unheld(moved_condition(&alone, at)))
            );
            prop_assert!(script.diagnostics.is_empty());
        }
        Err(alone) => {
            prop_assert_eq!(script.diagnostics.len(), 1);
            let on_line = &script.diagnostics[0];
            prop_assert_eq!(on_line.kind, alone.kind);
            let kind = alone.kind.0;
            if kind == ScriptKind::NotSupportedYet.as_str() {
                prop_assert_eq!(&line.kind, &NodeKind::Unsupported(UnsupportedKind::Form));
            } else {
                prop_assert_eq!(&line.kind, &NodeKind::Broken);
            }
            if kind == ScriptKind::NotSupportedYet.as_str()
                || kind == ScriptKind::LineInvalid.as_str()
            {
                prop_assert_eq!(on_line.range, line.range);
            } else {
                prop_assert_eq!(on_line.range, moved(alone.range, at));
            }
        }
    }
    Ok(())
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 512, ..ProptestConfig::default() })]

    #[test]
    fn a_document_of_hbt_words_reads_with_every_line_once_and_exact_ranges(text in document_text()) {
        check(&text)?;
    }

    #[test]
    fn any_text_reads_with_every_line_once_and_exact_ranges(text in any_text()) {
        check(&text)?;
    }

    #[test]
    fn any_condition_text_reads_or_is_refused_with_one_finding(text in condition_text()) {
        check_condition_alone(&text)?;
    }

    #[test]
    fn any_text_as_a_condition_reads_or_is_refused_with_one_finding(text in any_text()) {
        check_condition_alone(&text)?;
    }

    #[test]
    fn a_condition_reads_the_same_alone_and_on_a_line(text in condition_text()) {
        check_condition_on_a_line(&text)?;
    }
}
