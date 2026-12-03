//! Properties of `parse`, `parse_condition` and `tokens` on any text (sections 8, 9, 17.10,
//! 20 and 26.1): no panic, every line that is neither blank nor a comment in exactly one node
//! and in line order, every range a range of the line as written, the findings in order with
//! the number section 20 gives each line and none of the subset of contract 15, the tree no
//! deeper than the bound, the code of every typed line covered once by its tokens, and one
//! grammar for a condition alone and on a line. The submodule `trees` reads generated valid
//! trees back and puts them into the standard form; the submodule `tools` runs the edit
//! functions on any text.
//!
//! The texts are drawn from the words of HBT 1, broken forms of them, the letters section 5.2
//! refuses, quotes, comments, byte order marks, both line endings and any character. The
//! checks are written from the description document, not from the parser: lines, indentation
//! and comments are found here again by hand.

mod tools;
mod trees;

use hbs_schema::{Decimal, DiagnosticData, Layer, Name, Severity, Spanned};
use hbs_script::{
    Condition, ConditionTest, MAX_DEPTH, Node, NodeKind, Operand, Radix, Reference, Script,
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

/// Words of conditions and of the rest of a line: forms of HBT 1 and broken forms.
const WORDS: &[&str] = &[
    "main.output",
    "main.voltage",
    "main.setpoint.voltage",
    "output",
    "a.b.c.d",
    "main.",
    "call",
    "acme.adc_read",
    "$v",
    "$a.b",
    "$a.b.c",
    "$dut",
    "$dut.var.x",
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
    "then",
    "at",
    "end",
    "timeout",
    "until",
    "each",
    "as",
    "fail",
    "stop",
    "continue",
    "always",
    "never",
    "contains",
    "matches",
    ",",
    "1,2",
    "id=1",
    "id",
    "=5",
    "x==1",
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
    "needs",
    "on",
    "off",
    "+-",
    "0x30",
    "0x0CV",
    "-0x1",
    "0b10",
    "0b102",
    "1_000",
    "1__0",
    "012",
    ".5",
    "5.",
    "1..2",
    "500\u{b5}A",
    "k\u{2126}",
    "\"BOOT OK\"",
    "\"a\\pb\"",
    "\"\\x80\"",
    "'a b'",
    "'it''s'",
    "\"open",
    "'open",
    "\"a\\\" b\"",
    "hex\"DE AD\"",
    "hex\"ABC\"",
    "a\"b\"",
    "(a|b)",
    "acme.chamber",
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

/// First words of a line: the 29 head keywords, the two person keywords, the two of the slot
/// forms (ADR 0067), actions, vendor actions, argument lines and broken heads.
const HEADS: &[&str] = &[
    "ask",
    "operator",
    "slot",
    "then",
    "hbt",
    "uses",
    "import",
    "group",
    "param",
    "test",
    "about",
    "id",
    "tags",
    "duts",
    "needs",
    "on",
    "watch",
    "setup",
    "teardown",
    "step",
    "within",
    "expect",
    "always",
    "never",
    "wait",
    "let",
    "call",
    "start",
    "stop",
    "attach",
    "repeat",
    "for",
    "in",
    "main.set",
    "main.on",
    "main.off",
    "on.set",
    "main.acme.ramp",
    "voltage=12V",
    "id=1",
    "in",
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

const LETTERS: &[char] = &[
    '\n', '\r', ' ', '\t', '"', '\'', '#', '=', '.', ',', '$', '\u{feff}',
];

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

/// A document of lines nested one level each, deeper than the bound, with a few lines of no
/// known depth among them.
fn deep_text() -> impl Strategy<Value = String> {
    proptest::collection::vec(
        (
            0..(MAX_DEPTH + 4),
            prop_oneof![
                3 => Just("repeat 2"),
                1 => Just("main.on"),
                1 => Just("tset x"),
                1 => Just("\tmain.on"),
                1 => Just(" main.on"),
            ],
        ),
        0..40,
    )
    .prop_map(|lines| {
        let mut text = String::from("test t\n");
        for (depth, line) in lines {
            text.push_str(&"  ".repeat(depth + 1));
            text.push_str(line);
            text.push('\n');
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

/// The layer and severity of each kind (section 20).
fn layer_and_severity(kind: &str) -> (Layer, Severity) {
    match kind {
        "window-not-attached" => (Layer::Structure, Severity::Warning),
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
        | "operator-in-window"
        | "slot-not-first"
        | "then-needs-expect"
        | "at-end-needs-slot" => (Layer::Structure, Severity::Error),
        _ => (Layer::Syntax, Severity::Error),
    }
}

/// The place of a kind in the table of section 20.
fn table_place(kind: &str) -> Option<usize> {
    NAMES.iter().position(|(_, name)| *name == kind)
}

/// The indentation of the line of a node: the spaces and tabs at the start of its content.
fn indentation<'d>(document: &'d TextDocument, node: &Node) -> &'d str {
    let content = written(document, line_of(document, node).content);
    &content[..content.len() - content.trim_start_matches([' ', '\t']).len()]
}

/// Every node with the kind of its parent (`None` for a node in the file) and its depth,
/// parents first.
fn with_parents(script: &Script) -> Vec<(&Node, Option<&NodeKind>, usize)> {
    let mut all = Vec::new();
    let mut stack: Vec<(&Node, Option<&NodeKind>, usize)> = script
        .nodes
        .iter()
        .rev()
        .map(|node| (node, None, 0))
        .collect();
    while let Some((node, parent, depth)) = stack.pop() {
        all.push((node, parent, depth));
        stack.extend(
            node.children
                .iter()
                .rev()
                .map(|child| (child, Some(&node.kind), depth + 1)),
        );
    }
    all
}

fn check_name(document: &TextDocument, name: &Spanned<Name>) -> Result<(), TestCaseError> {
    prop_assert_eq!(written(document, name.range), name.value.as_str());
    Ok(())
}

/// The digits of a written number without its `_`.
fn without_separators(text: &str) -> String {
    text.chars().filter(|letter| *letter != '_').collect()
}

/// A value: its text is the value as written.
fn check_value(document: &TextDocument, value: &Spanned<ValueExpr>) -> Result<(), TestCaseError> {
    let text = written(document, value.range);
    match &value.value {
        ValueExpr::Number(number) => {
            prop_assert_eq!(Decimal::parse(&without_separators(text)), Ok(*number));
        }
        ValueExpr::Quantity { number, unit } => {
            prop_assert_eq!(unit.range.end, value.range.end);
            prop_assert!(value.range.start < unit.range.start);
            prop_assert_eq!(written(document, unit.range), unit.value.as_str());
            prop_assert!(unit.value.is_ascii(), "{:?}", unit);
            let before = written(document, range(value.range.start, unit.range.start));
            let digits = without_separators(before.trim_end_matches(' '));
            prop_assert_eq!(Decimal::parse(&digits), Ok(*number));
        }
        ValueExpr::Word(word) => prop_assert_eq!(text, word.as_str()),
        ValueExpr::Integer {
            value: integer,
            radix,
        } => {
            let prefix = match radix {
                Radix::Hex => "0x",
                Radix::Binary => "0b",
            };
            let base = match radix {
                Radix::Hex => 16,
                Radix::Binary => 2,
            };
            let digits = text.strip_prefix(prefix);
            prop_assert!(digits.is_some(), "{:?}", text);
            let digits = without_separators(digits.unwrap_or_default());
            prop_assert_eq!(i128::from_str_radix(&digits, base).ok(), Some(*integer));
        }
        ValueExpr::Text(_) => {
            prop_assert!(text.len() >= 2 && text.starts_with('"') && text.ends_with('"'));
        }
        ValueExpr::Raw(raw) => {
            let inner = text
                .strip_prefix('\'')
                .and_then(|rest| rest.strip_suffix('\''));
            prop_assert_eq!(
                inner.map(|inner| inner.replace("''", "'")),
                Some(raw.clone())
            );
        }
        ValueExpr::Bytes(bytes) => {
            let inner = text
                .strip_prefix("hex\"")
                .and_then(|rest| rest.strip_suffix('"'));
            prop_assert!(inner.is_some(), "{:?}", text);
            let digits = inner.unwrap_or_default().replace(' ', "");
            prop_assert_eq!(digits.len(), 2 * bytes.len());
        }
        ValueExpr::Reference(reference) => {
            let spelled = match reference {
                Reference::Name { name, field } => match field {
                    Some(field) => format!("${}.{}", name.as_str(), field.as_str()),
                    None => format!("${}", name.as_str()),
                },
                Reference::Dut { path } => {
                    let path: Vec<&str> = path.iter().map(Name::as_str).collect();
                    format!("$dut.{}", path.join("."))
                }
                Reference::Secret { name } => format!("$secret.{}", name.as_str()),
            };
            prop_assert_eq!(text, spelled);
        }
        ValueExpr::Toleranced { center, tolerance } => {
            prop_assert_eq!(center.range.start, value.range.start);
            prop_assert_eq!(tolerance.range.end, value.range.end);
            prop_assert!(center.range.end < tolerance.range.start);
            check_value(document, center)?;
            check_value(document, tolerance)?;
        }
        other => prop_assert!(false, "a value this test does not know: {:?}", other),
    }
    Ok(())
}

fn argument_parts(
    document: &TextDocument,
    args: &[hbs_script::Argument],
    parts: &mut Vec<ByteRange>,
) -> Result<(), TestCaseError> {
    for argument in args {
        check_name(document, &argument.name)?;
        check_value(document, &argument.value)?;
        parts.push(argument.name.range);
        parts.push(argument.value.range);
    }
    Ok(())
}

fn operand_parts(
    document: &TextDocument,
    operand: &Operand,
    parts: &mut Vec<ByteRange>,
) -> Result<(), TestCaseError> {
    match operand {
        Operand::Reading {
            role,
            reading,
            field,
            args,
        } => {
            for name in [Some(role), Some(reading), field.as_ref()]
                .into_iter()
                .flatten()
            {
                check_name(document, name)?;
                parts.push(name.range);
            }
            argument_parts(document, args, parts)?;
        }
        Operand::Bare(name) => {
            check_name(document, name)?;
            parts.push(name.range);
        }
        Operand::Call(call) => {
            prop_assert_eq!(written(document, call.name.range), call.name.value.as_str());
            parts.push(call.name.range);
            if let Some(primary) = &call.primary {
                check_value(document, primary)?;
                parts.push(primary.range);
            }
            argument_parts(document, &call.args, parts)?;
        }
        Operand::Reference(reference) => {
            let named = matches!(reference.value, Reference::Name { .. });
            prop_assert!(named, "{:?}", reference);
            parts.push(reference.range);
        }
        other => prop_assert!(false, "an operand this test does not know: {:?}", other),
    }
    Ok(())
}

/// The parts of a condition, in the order of the line, after checking each.
fn condition_parts(
    document: &TextDocument,
    condition: &Condition,
) -> Result<Vec<ByteRange>, TestCaseError> {
    let mut parts = Vec::new();
    operand_parts(document, &condition.left, &mut parts)?;
    let values = match &condition.test {
        ConditionTest::Compare { op, value } => {
            prop_assert_eq!(written(document, op.range), op.value.as_str());
            parts.push(op.range);
            vec![value]
        }
        ConditionTest::InRange { low, high } => vec![low, high],
        ConditionTest::Contains(value) | ConditionTest::Matches(value) => vec![value],
        ConditionTest::Occurs => Vec::new(),
        other => {
            return Err(TestCaseError::fail(format!(
                "a test this test does not know: {other:?}"
            )));
        }
    };
    for value in values {
        check_value(document, value)?;
        parts.push(value.range);
    }
    // Section 21: the range starts at the first byte of the source, which for a `call` source
    // is the word `call` before the name.
    if let Operand::Call(call) = &condition.left {
        let before_name = range(condition.range.start, call.name.range.start);
        prop_assert_eq!(written(document, before_name).trim_end_matches(' '), "call");
    } else {
        prop_assert_eq!(condition.range.start, parts[0].start);
    }
    prop_assert_eq!(condition.range.end, parts[parts.len() - 1].end);
    Ok(parts)
}

/// The token ranges of a typed node, in the order of the line, after checking what each
/// holds. A node that is not typed has none.
fn parts(document: &TextDocument, node: &Node) -> Result<Vec<ByteRange>, TestCaseError> {
    let mut parts = Vec::new();
    let value = |value: &Spanned<ValueExpr>, parts: &mut Vec<ByteRange>| {
        check_value(document, value)?;
        parts.push(value.range);
        Ok::<(), TestCaseError>(())
    };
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
        NodeKind::Import(path) => {
            let text = written(document, path.range);
            prop_assert!(text.starts_with('\'') && text.ends_with('\''));
            parts.push(path.range);
        }
        NodeKind::Group(name)
        | NodeKind::Id(name)
        | NodeKind::Stop(name)
        | NodeKind::Attach(name) => {
            check_name(document, name)?;
            parts.push(name.range);
        }
        NodeKind::Param(param) => {
            check_name(document, &param.name)?;
            parts.push(param.name.range);
            parts.push(param.type_word.range);
            if let Some((low, high)) = &param.range {
                value(low, &mut parts)?;
                value(high, &mut parts)?;
            }
            if let Some(default) = &param.default {
                value(default, &mut parts)?;
            }
        }
        NodeKind::Test(title) | NodeKind::About(title) | NodeKind::Step(Some(title)) => {
            prop_assert_eq!(written(document, title.range), title.value.as_str());
            prop_assert_eq!(title.range.end, node.range.end);
            prop_assert!(!title.value.is_empty());
            parts.push(title.range);
        }
        NodeKind::Step(None) => prop_assert_eq!(written(document, node.range), "step"),
        NodeKind::Tags(names) | NodeKind::Duts(names) | NodeKind::Needs(names) => {
            prop_assert!(!names.is_empty());
            for name in names {
                check_name(document, name)?;
                parts.push(name.range);
            }
        }
        NodeKind::OnFail(what) => parts.push(what.range),
        NodeKind::Watch { mode, condition } => {
            parts.push(mode.range);
            parts.extend(condition_parts(document, condition)?);
        }
        NodeKind::Action(action) => {
            for name in [
                Some(&action.role),
                action.vendor.as_ref(),
                Some(&action.verb),
            ]
            .into_iter()
            .flatten()
            {
                check_name(document, name)?;
                parts.push(name.range);
            }
            if let Some(primary) = &action.primary {
                value(primary, &mut parts)?;
            }
            argument_parts(document, &action.args, &mut parts)?;
        }
        NodeKind::Call(call) => {
            parts.push(call.name.range);
            if let Some(primary) = &call.primary {
                value(primary, &mut parts)?;
            }
            argument_parts(document, &call.args, &mut parts)?;
        }
        NodeKind::Start(start) => {
            check_name(document, &start.role)?;
            check_name(document, &start.member)?;
            parts.push(start.role.range);
            parts.push(start.member.range);
            if let Some(primary) = &start.primary {
                value(primary, &mut parts)?;
            }
            argument_parts(document, &start.args, &mut parts)?;
            check_name(document, &start.handle)?;
            parts.push(start.handle.range);
        }
        NodeKind::Update(update) => {
            check_name(document, &update.handle)?;
            parts.push(update.handle.range);
            if let Some(primary) = &update.primary {
                value(primary, &mut parts)?;
            }
            argument_parts(document, &update.args, &mut parts)?;
        }
        NodeKind::Within(within) => {
            for duration in within.delay.iter().chain([&within.length]) {
                value(duration, &mut parts)?;
            }
            if let Some(full) = within.full {
                prop_assert_eq!(written(document, full), "full");
                parts.push(full);
            }
        }
        NodeKind::Wait(duration)
        | NodeKind::Repeat(duration)
        | NodeKind::Ask(duration)
        | NodeKind::Operator(duration) => value(duration, &mut parts)?,
        NodeKind::WaitUntil { condition, timeout } => {
            parts.extend(condition_parts(document, condition)?);
            value(timeout, &mut parts)?;
        }
        NodeKind::Expect(judge) | NodeKind::Always(judge) | NodeKind::Never(judge) => {
            parts.extend(condition_parts(document, &judge.condition)?);
            if let Some(hold) = &judge.hold {
                value(hold, &mut parts)?;
            }
        }
        NodeKind::Let { name, source } => {
            check_name(document, name)?;
            parts.push(name.range);
            operand_parts(document, source, &mut parts)?;
        }
        NodeKind::ForEach { variable, values } => {
            check_name(document, variable)?;
            parts.push(variable.range);
            for listed in values {
                value(listed, &mut parts)?;
            }
        }
        NodeKind::In(values) => {
            prop_assert!(!values.is_empty());
            for listed in values {
                value(listed, &mut parts)?;
            }
        }
        NodeKind::ArgumentLine(args) => {
            prop_assert!(!args.is_empty());
            argument_parts(document, args, &mut parts)?;
        }
        NodeKind::Setup | NodeKind::Teardown | NodeKind::Broken | NodeKind::Uninterpreted => {}
        other => prop_assert!(false, "a node this test does not know: {:?}", other),
    }
    Ok(parts)
}

/// Sections 3.3, 8 numbers 2 to 4, 9 and 17.10: every line in one node, in line order; the
/// node range is the line without indentation, comment and ending; the token ranges are the
/// text as written, in order, without overlap, inside the node; the tree is no deeper than
/// the bound allows.
fn check_nodes(document: &TextDocument, script: &Script) -> Result<(), TestCaseError> {
    let all = with_parents(script);
    let numbers: Vec<usize> = all
        .iter()
        .map(|(node, ..)| line_number(document, node))
        .collect();
    prop_assert_eq!(numbers, lines_with_a_node(document));
    for (node, parent, depth) in all {
        prop_assert!(depth <= MAX_DEPTH + 1, "{:?} at depth {}", node, depth);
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
        } else if first == "step" {
            // A step's title runs to the end of the line; without one, spaces may be left.
            prop_assert!(after.trim_start_matches(' ').is_empty(), "{:?}", text);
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
        // Section 4.2: an uninterpreted line stands under a broken line, side by side with
        // its siblings.
        if node.kind == NodeKind::Uninterpreted {
            prop_assert!(node.children.is_empty());
            prop_assert_eq!(parent, Some(&NodeKind::Broken));
        }
    }
    Ok(())
}

/// The kinds a typed line of this kind may have (section 20): at most one of each.
fn kinds_of_a_typed_line(kind: &NodeKind) -> Vec<&'static str> {
    let mut kinds = vec!["section-order"];
    kinds.extend(match kind {
        NodeKind::Version(_) => vec!["version-unknown"],
        NodeKind::Test(_) => vec!["title-duplicate"],
        NodeKind::Id(_) => vec!["id-duplicate"],
        NodeKind::Step(_) => vec!["step-in-step", "empty-block"],
        NodeKind::Repeat(_) | NodeKind::ForEach { .. } => vec!["empty-block"],
        NodeKind::Within(_) => vec!["empty-window", "window-not-attached"],
        NodeKind::Expect(_) => vec!["hold-needs-window"],
        NodeKind::Always(_) => vec!["always-needs-window", "hold-not-allowed"],
        NodeKind::Never(_) => vec!["never-needs-window", "hold-not-allowed"],
        _ => Vec::new(),
    });
    kinds
}

/// Section 20 and section 8 numbers 5 and 6: the findings in the order of their start and
/// then of the table, each of a fixed kind in its layer with its severity; a broken line has
/// one, an uninterpreted line none, the lines broken by a tab at their head share one, a
/// typed line one of each kind that holds for it.
fn check_findings(document: &TextDocument, script: &Script) -> Result<(), TestCaseError> {
    let findings = &script.diagnostics;
    for pair in findings.windows(2) {
        let ordered = pair[0].range.start < pair[1].range.start
            || (pair[0].range.start == pair[1].range.start
                && table_place(pair[0].kind.0) < table_place(pair[1].kind.0));
        prop_assert!(ordered, "{:?}", pair);
    }
    for finding in findings {
        prop_assert!(table_place(finding.kind.0).is_some(), "{:?}", finding);
        prop_assert!(finding.kind.0 != "not-supported-yet");
        prop_assert_eq!(&finding.data, &DiagnosticData::None);
        prop_assert_eq!(
            (finding.layer, finding.severity),
            layer_and_severity(finding.kind.0)
        );
        prop_assert!(document.text(finding.range).is_some());
    }
    let line_at = |offset: usize| document.position(offset).map(|position| position.line);
    let mut counted = 0;
    let mut tab_lines = 0;
    for (node, ..) in with_parents(script) {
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
            typed => {
                let allowed = kinds_of_a_typed_line(typed);
                for (index, kind) in kinds.iter().enumerate() {
                    prop_assert!(allowed.contains(kind), "{:?} on {:?}", kinds, typed);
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
    check_findings(&document, &script)?;
    crate::s2_surface::tokens::check_tokens("generated", &document, &script);
    Ok(())
}

/// Section 8 number 9: any text reads without panic. A condition that reads ranges into the
/// text; a refusal is one finding of a fixed kind in the syntax layer, inside the text.
fn check_condition_alone(text: &str) -> Result<(), TestCaseError> {
    match parse_condition(text) {
        Ok(read) => {
            let document = document(text)?;
            condition_parts(&document, &read)?;
        }
        Err(finding) => {
            prop_assert!(table_place(finding.kind.0).is_some(), "{:?}", finding);
            prop_assert_eq!(finding.layer, Layer::Syntax);
            prop_assert_eq!(finding.severity, Severity::Error);
            prop_assert!(text.get(finding.range.start..finding.range.end).is_some());
        }
    }
    Ok(())
}

/// Section 8 number 10: the condition of an `expect` line in a window reads as the same text
/// alone. A text that holds a word the line reads after its condition (`for`, `then`) is no
/// condition text, and is left out.
fn check_condition_on_a_line(text: &str) -> Result<(), TestCaseError> {
    if text.split(' ').any(|word| word == "for" || word == "then") {
        return Ok(());
    }
    let head = "test t\n  main.on\n    within 1 s\n      expect ";
    let document = document(&format!("{head}{text}\n"))?;
    let script = parse(&document);
    let line = &script.nodes[0].children[0].children[0].children[0];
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
            prop_assert_eq!(&line.kind, &NodeKind::Broken);
            if alone.kind.0 == "line-invalid" {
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
    fn a_deep_document_reads_no_deeper_than_the_bound(text in deep_text()) {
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
