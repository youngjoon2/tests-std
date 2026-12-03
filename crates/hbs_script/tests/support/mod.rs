//! Helpers of the tests: reading a script back from its document, and the byte facts of a
//! corpus text. Nothing here is the code under test.

use hbs_schema::{Name, Spanned};
use hbs_script::{
    Argument, Call, Condition, ConditionTest, Judge, Node, NodeKind, Operand, Script, ValueExpr,
};
use hbs_text::{ByteRange, Line, Patch, TextBuffer, TextDocument};

pub fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

/// The range moved later by `by` bytes.
pub fn moved(range: ByteRange, by: usize) -> ByteRange {
    ByteRange {
        start: range.start + by,
        end: range.end + by,
    }
}

/// The judging-line payload of a condition without a hold: what an `expect` or `always`
/// line without `for` holds.
pub fn unheld(condition: Condition) -> Judge {
    Judge {
        condition,
        hold: None,
        at_end: None,
    }
}

fn moved_name(name: &Spanned<Name>, by: usize) -> Spanned<Name> {
    Spanned {
        value: name.value.clone(),
        range: moved(name.range, by),
    }
}

/// The value with every range in it moved later by `by` bytes.
pub fn moved_value(value: &Spanned<ValueExpr>, by: usize) -> Spanned<ValueExpr> {
    let moved_value = match &value.value {
        ValueExpr::Quantity { number, unit } => ValueExpr::Quantity {
            number: *number,
            unit: Spanned {
                value: unit.value.clone(),
                range: moved(unit.range, by),
            },
        },
        ValueExpr::Toleranced { center, tolerance } => ValueExpr::Toleranced {
            center: Box::new(moved_value(center, by)),
            tolerance: Box::new(moved_value(tolerance, by)),
        },
        other => other.clone(),
    };
    Spanned {
        value: moved_value,
        range: moved(value.range, by),
    }
}

fn moved_arguments(args: &[Argument], by: usize) -> Vec<Argument> {
    args.iter()
        .map(|argument| Argument {
            name: moved_name(&argument.name, by),
            value: moved_value(&argument.value, by),
        })
        .collect()
}

/// The source with every range in it moved later by `by` bytes.
pub fn moved_operand(operand: &Operand, by: usize) -> Operand {
    match operand {
        Operand::Reading {
            role,
            reading,
            field,
            args,
        } => Operand::Reading {
            role: moved_name(role, by),
            reading: moved_name(reading, by),
            field: field.as_ref().map(|field| moved_name(field, by)),
            args: moved_arguments(args, by),
        },
        Operand::Bare(bare) => Operand::Bare(moved_name(bare, by)),
        Operand::Call(call) => Operand::Call(Call {
            name: Spanned {
                value: call.name.value.clone(),
                range: moved(call.name.range, by),
            },
            primary: call.primary.as_ref().map(|value| moved_value(value, by)),
            args: moved_arguments(&call.args, by),
        }),
        Operand::Reference(reference) => Operand::Reference(Spanned {
            value: reference.value.clone(),
            range: moved(reference.range, by),
        }),
        other => panic!("an operand this helper does not know: {other:?}"),
    }
}

/// The condition with every range in it moved later by `by` bytes: a condition read from a
/// string, placed where that string stands in a document.
pub fn moved_condition(condition: &Condition, by: usize) -> Condition {
    let test = match &condition.test {
        ConditionTest::Compare { op, value } => ConditionTest::Compare {
            op: Spanned {
                value: op.value,
                range: moved(op.range, by),
            },
            value: moved_value(value, by),
        },
        ConditionTest::InRange { low, high } => ConditionTest::InRange {
            low: moved_value(low, by),
            high: moved_value(high, by),
        },
        ConditionTest::Occurs => ConditionTest::Occurs,
        ConditionTest::Contains(value) => ConditionTest::Contains(moved_value(value, by)),
        ConditionTest::Matches(value) => ConditionTest::Matches(moved_value(value, by)),
        other => panic!("a test this helper does not know: {other:?}"),
    };
    Condition {
        range: moved(condition.range, by),
        left: moved_operand(&condition.left, by),
        test,
    }
}

/// The lines of a text, cut after each line feed, without the line feed. A carriage return
/// before the line feed stays in the line.
pub fn lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

/// Every node of a script, parents before children and top to bottom.
pub fn nodes(script: &Script) -> Vec<&Node> {
    fn collect<'s>(nodes: &'s [Node], into: &mut Vec<&'s Node>) {
        for node in nodes {
            into.push(node);
            collect(&node.children, into);
        }
    }
    let mut all = Vec::new();
    collect(&script.nodes, &mut all);
    all
}

/// The 1-based number of the line of a node.
pub fn line_number(document: &TextDocument, node: &Node) -> usize {
    line_of(document, node).number
}

/// The line of a node.
pub fn line_of<'d>(document: &'d TextDocument, node: &Node) -> &'d Line {
    document
        .line(node.line)
        .unwrap_or_else(|| panic!("the document has no line with the id of {node:?}"))
}

/// The 1-based numbers of the lines that are neither blank nor only a comment: after the
/// leading spaces and tabs something stands that does not start with `#`.
pub fn lines_with_a_node(document: &TextDocument) -> Vec<usize> {
    document
        .lines()
        .iter()
        .filter(|line| {
            let content = written(document, line.content);
            let rest = content.trim_start_matches([' ', '\t']);
            !rest.is_empty() && !rest.starts_with('#')
        })
        .map(|line| line.number)
        .collect()
}

pub fn written(document: &TextDocument, range: ByteRange) -> &str {
    document
        .text(range)
        .unwrap_or_else(|| panic!("{range:?} is not a range of the document"))
}

/// The token ranges of one node, in the order of the line. A quantity is one token here; its
/// unit lies inside it and is listed by [`units`].
pub fn tokens(node: &Node) -> Vec<ByteRange> {
    fn condition(condition: &Condition, into: &mut Vec<ByteRange>) {
        match &condition.left {
            Operand::Reading {
                role,
                reading,
                field,
                args,
            } if args.is_empty() => {
                into.push(role.range);
                into.push(reading.range);
                into.extend(field.iter().map(|field| field.range));
            }
            Operand::Bare(name) => into.push(name.range),
            other => panic!("an operand the stage-1 fixtures do not build: {other:?}"),
        }
        match &condition.test {
            ConditionTest::Compare { op, value } => {
                into.push(op.range);
                into.push(value.range);
            }
            ConditionTest::InRange { low, high } => {
                into.push(low.range);
                into.push(high.range);
            }
            other => panic!("a test the stage-1 fixtures do not build: {other:?}"),
        }
    }
    let mut all = Vec::new();
    match &node.kind {
        NodeKind::Version(number) => all.push(number.range),
        NodeKind::Uses(uses) => {
            all.push(uses.type_name.range);
            all.push(uses.role.range);
            all.extend(uses.needs.iter().map(|group| group.range));
        }
        NodeKind::Test(text) | NodeKind::About(text) => all.push(text.range),
        NodeKind::Setup | NodeKind::Teardown => {}
        NodeKind::Action(action) => {
            all.push(action.role.range);
            all.push(action.verb.range);
            all.extend(action.primary.iter().map(|value| value.range));
            for argument in &action.args {
                all.push(argument.name.range);
                all.push(argument.value.range);
            }
        }
        NodeKind::Within(within) => {
            all.extend(within.delay.iter().map(|value| value.range));
            all.push(within.length.range);
            all.extend(within.full);
        }
        NodeKind::Expect(expected) | NodeKind::Always(expected) => {
            condition(&expected.condition, &mut all)
        }
        NodeKind::Wait(duration) => all.push(duration.range),
        other => panic!("a node the stage-1 fixtures do not build: {other:?}"),
    }
    all
}

/// The values of one node, in the order of the line.
pub fn values(node: &Node) -> Vec<&Spanned<ValueExpr>> {
    fn condition(condition: &Condition) -> Vec<&Spanned<ValueExpr>> {
        match &condition.test {
            ConditionTest::Compare { value, .. } => vec![value],
            ConditionTest::InRange { low, high } => vec![low, high],
            other => panic!("a test the stage-1 fixtures do not build: {other:?}"),
        }
    }
    match &node.kind {
        NodeKind::Action(action) => action
            .primary
            .iter()
            .chain(action.args.iter().map(|argument| &argument.value))
            .collect(),
        NodeKind::Within(within) => within.delay.iter().chain([&within.length]).collect(),
        NodeKind::Expect(expected) | NodeKind::Always(expected) => condition(&expected.condition),
        NodeKind::Wait(duration) => vec![duration],
        _ => Vec::new(),
    }
}

/// How the decimal `mantissa / 10^scale` is written in its one plain way (the output that
/// `docs/interfaces/hbs_schema.md` 3.2 fixes): written here again, by hand, so that the
/// numbers of the fixtures can be held against the corpus text.
pub fn spell(mantissa: i128, scale: u8) -> String {
    let scale = usize::from(scale);
    let mut digits = mantissa.unsigned_abs().to_string();
    if digits.len() <= scale {
        digits = format!("{}{digits}", "0".repeat(scale + 1 - digits.len()));
    }
    let (whole, fraction) = digits.split_at(digits.len() - scale);
    let sign = if mantissa < 0 { "-" } else { "" };
    if scale == 0 {
        format!("{sign}{whole}")
    } else {
        format!("{sign}{whole}.{fraction}")
    }
}

/// The document the patches give, applied by the buffer of `hbs_text` as an editor applies
/// them.
pub fn patched(document: &TextDocument, patches: &[Patch]) -> TextDocument {
    let mut buffer = TextBuffer::new(document.clone());
    buffer
        .apply(patches)
        .unwrap_or_else(|error| panic!("the patches do not apply: {error:?} {patches:?}"));
    (*buffer.snapshot()).clone()
}

/// A document of these bytes, which may hold a byte order mark and carriage returns.
pub fn document_of(text: &str) -> TextDocument {
    TextDocument::parse(text.as_bytes()).unwrap_or_else(|error| panic!("{error:?}"))
}

/// What a script says its nodes are, without where they stand: the `Debug` form of the tree
/// with every byte range and line id taken out. Two scripts with the same text here have the
/// same node kinds with the same values in the same order and the same nesting.
pub fn without_places(script: &Script) -> String {
    let mut text = format!("{:#?}", script.nodes);
    for (open, close) in [("ByteRange {", '}'), ("LineId(", ')')] {
        while let Some(start) = text.find(open) {
            let end = text[start..]
                .find(close)
                .map(|offset| start + offset + 1)
                .unwrap_or_else(|| panic!("no `{close}` after `{open}`"));
            text.replace_range(start..end, "_");
        }
    }
    text
}

#[test]
fn without_places_keeps_the_kinds_and_values_and_drops_the_places() {
    let one = hbs_text::fixtures::document_lf(
        "test t
  main.set voltage=12V
",
    );
    let two = hbs_text::fixtures::document_lf(
        "test t
    main.set   voltage = 12V
",
    );
    let three = hbs_text::fixtures::document_lf(
        "test t
  main.set voltage=13V
",
    );
    let shape = |document: &TextDocument| without_places(&hbs_script::parse(document));
    assert_eq!(shape(&one), shape(&two));
    assert_ne!(shape(&one), shape(&three));
    assert!(!shape(&one).contains("start:"));
}

#[test]
fn spell_writes_the_plain_form() {
    assert_eq!(spell(12, 0), "12");
    assert_eq!(spell(120, 1), "12.0");
    assert_eq!(spell(25, 2), "0.25");
    assert_eq!(spell(-5, 3), "-0.005");
    assert_eq!(spell(0, 2), "0.00");
}
