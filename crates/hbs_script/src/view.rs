//! What an editor shows of a script without asking the registry: the class of each token and
//! the outline of tests, steps, sections and groups (contract 22, `hbs_script.md` 26).

use hbs_schema::{Name, Spanned};
use hbs_text::{ByteRange, Line, LineId, TextDocument};

use crate::condition::{Condition, ConditionTest, Operand};
use crate::node::{Argument, Node, NodeKind, Script, ValueExpr};
use crate::scan::Scan;

/// A run of bytes of one line and what the line's form says it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub range: ByteRange,
    pub class: TokenClass,
}

/// What a token is, by the form of its line. A token of a `Broken` line is `Broken`, never a
/// guess from its spelling.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenClass {
    /// A head keyword or an in-line word at its place.
    Keyword,
    /// The role of a `uses` line, of an action, of a source or of a `start` line.
    Role,
    /// A verb, a reading, a field, a vendor, the member of a `start` line, the name of a
    /// group on its `group` line and after `call`.
    Member,
    /// The name of an argument.
    Argument,
    /// A name the file declares or lists that is none of the above: a parameter, a loop
    /// variable, a `let` name, a handle, a tag, a profile, a feature, a group of `needs`,
    /// an `id`.
    Name,
    /// A device type or the type word of a `param` line.
    Type,
    /// A number, with its sign and prefix.
    Number,
    /// The unit of a quantity.
    Unit,
    /// A bare word in a value place: an enumeration word, a role or handle given as a value,
    /// `true`, `false`.
    Word,
    /// A quoted text, raw text or `hex"..."`, with its quotes.
    Text,
    /// A `$` reference.
    Reference,
    /// `.`, `=`, `..`, `+-`, `,` and the comparison operators.
    Operator,
    /// A comment: a comment line, or the trailing comment of a line.
    Comment,
    /// The title of a `test` or `step` line, the text of an `about` line.
    Title,
    /// A token of a `Broken` or `Uninterpreted` line.
    Broken,
}

/// The tokens of the document in document order, never overlapping (`hbs_script.md` 26.1).
///
/// The tokens of a typed line are the parts its node holds, each of the class its form gives
/// it, and between them the fixed pieces of the form: its keywords and its operators (`.`,
/// `=`, `..`, `+-`, `,`). Together they cover every byte of the line's code that is not a
/// space, once. A line that is not typed has one `Broken` token per token of its code. A
/// trailing comment and a comment line are one `Comment` token each.
///
/// The nodes are taken in the order of their lines; a node whose line is not the next line of
/// the document that holds a node is not read, and a range that is not a range of the
/// document gives no token.
pub fn tokens(document: &TextDocument, script: &Script) -> Vec<Token> {
    let source = document.as_str();
    let nodes = in_line_order(script);
    let mut next = nodes.iter().peekable();
    let mut found = Vec::new();
    for line in document.lines() {
        if let Some(node) = next.next_if(|node| node.line == line.id) {
            node_tokens(source, line, node, &mut found);
            continue;
        }
        let Some(content) = source.get(line.content.start..line.content.end) else {
            continue;
        };
        let rest = content.trim_start_matches([' ', '\t']);
        if rest.starts_with('#') {
            push(
                &mut found,
                ByteRange {
                    start: line.content.end - rest.len(),
                    end: line.content.end,
                },
                TokenClass::Comment,
            );
        }
    }
    found
}

/// Every node, parents before children and from top to bottom: the order of their lines.
fn in_line_order(script: &Script) -> Vec<&Node> {
    let mut all = Vec::new();
    let mut stack: Vec<&Node> = script.nodes.iter().rev().collect();
    while let Some(node) = stack.pop() {
        all.push(node);
        stack.extend(node.children.iter().rev());
    }
    all
}

fn push(into: &mut Vec<Token>, range: ByteRange, class: TokenClass) {
    if range.start < range.end {
        into.push(Token { range, class });
    }
}

/// The tokens of one node line, its trailing comment last.
fn node_tokens(source: &str, line: &Line, node: &Node, into: &mut Vec<Token>) {
    let range = node.range;
    if source.get(range.start..range.end).is_none()
        || range.start < line.content.start
        || line.content.end < range.end
    {
        return;
    }
    match node.kind {
        NodeKind::Broken | NodeKind::Uninterpreted => {
            for token in Scan::read(source, range.start, range.end, false).tokens {
                push(into, token, TokenClass::Broken);
            }
        }
        _ => {
            let mut parts = Vec::new();
            parts_of_node(source, &node.kind, &mut parts);
            parts.sort_by_key(|token: &Token| token.range.start);
            let mut at = range.start;
            for part in parts {
                if part.range.start < at
                    || range.end < part.range.end
                    || source.get(part.range.start..part.range.end).is_none()
                {
                    continue;
                }
                fixed_pieces(source, at, part.range.start, into);
                push(into, part.range, part.class);
                at = part.range.end;
            }
            fixed_pieces(source, at, range.end, into);
        }
    }
    let after = source.get(range.end..line.content.end).unwrap_or_default();
    let comment = after.trim_start_matches(' ');
    if !comment.is_empty() {
        push(
            into,
            ByteRange {
                start: line.content.end - comment.len(),
                end: line.content.end,
            },
            TokenClass::Comment,
        );
    }
}

/// The fixed pieces of a typed line between two of its parts: its keywords, and the operators
/// `.`, `=`, `..`, `+-` and `,`.
fn fixed_pieces(source: &str, start: usize, end: usize, into: &mut Vec<Token>) {
    let Some(text) = source.get(start..end) else {
        return;
    };
    let mut offset = start;
    for piece in text.split(' ') {
        let class = if matches!(piece, "." | "=" | ".." | "+-" | ",") {
            TokenClass::Operator
        } else {
            TokenClass::Keyword
        };
        push(
            into,
            ByteRange {
                start: offset,
                end: offset + piece.len(),
            },
            class,
        );
        offset += piece.len() + 1;
    }
}

fn part(into: &mut Vec<Token>, range: ByteRange, class: TokenClass) {
    into.push(Token { range, class });
}

fn names(into: &mut Vec<Token>, names: &[Spanned<Name>], class: TokenClass) {
    for name in names {
        part(into, name.range, class);
    }
}

/// The parts a typed node holds, each with its class (`hbs_script.md` 26.1).
fn parts_of_node(source: &str, kind: &NodeKind, into: &mut Vec<Token>) {
    match kind {
        NodeKind::Version(number) => part(into, number.range, TokenClass::Number),
        NodeKind::Uses(uses) => {
            part(into, uses.type_name.range, TokenClass::Type);
            part(into, uses.role.range, TokenClass::Role);
            names(into, &uses.needs, TokenClass::Name);
        }
        NodeKind::Import(path) => part(into, path.range, TokenClass::Text),
        NodeKind::Group(name) => part(into, name.range, TokenClass::Member),
        NodeKind::Param(param) => {
            part(into, param.name.range, TokenClass::Name);
            part(into, param.type_word.range, TokenClass::Type);
            if let Some((low, high)) = &param.range {
                parts_of_value(source, low, into);
                parts_of_value(source, high, into);
            }
            if let Some(default) = &param.default {
                parts_of_value(source, default, into);
            }
        }
        NodeKind::Test(title) | NodeKind::About(title) | NodeKind::Step(Some(title)) => {
            part(into, title.range, TokenClass::Title);
        }
        NodeKind::Id(name) | NodeKind::Stop(name) | NodeKind::Attach(name) => {
            part(into, name.range, TokenClass::Name);
        }
        NodeKind::Tags(list) | NodeKind::Duts(list) | NodeKind::Needs(list) => {
            names(into, list, TokenClass::Name);
        }
        NodeKind::OnFail(what) => part(into, what.range, TokenClass::Keyword),
        NodeKind::Watch { mode, condition } => {
            part(into, mode.range, TokenClass::Keyword);
            parts_of_condition(source, condition, into);
        }
        NodeKind::Action(action) => {
            part(into, action.role.range, TokenClass::Role);
            if let Some(vendor) = &action.vendor {
                part(into, vendor.range, TokenClass::Member);
            }
            part(into, action.verb.range, TokenClass::Member);
            if let Some(primary) = &action.primary {
                parts_of_value(source, primary, into);
            }
            parts_of_arguments(source, &action.args, into);
        }
        NodeKind::Call(call) => {
            part(into, call.name.range, TokenClass::Member);
            if let Some(primary) = &call.primary {
                parts_of_value(source, primary, into);
            }
            parts_of_arguments(source, &call.args, into);
        }
        NodeKind::Start(start) => {
            part(into, start.role.range, TokenClass::Role);
            part(into, start.member.range, TokenClass::Member);
            if let Some(primary) = &start.primary {
                parts_of_value(source, primary, into);
            }
            parts_of_arguments(source, &start.args, into);
            part(into, start.handle.range, TokenClass::Name);
        }
        NodeKind::Update(update) => {
            part(into, update.handle.range, TokenClass::Name);
            if let Some(primary) = &update.primary {
                parts_of_value(source, primary, into);
            }
            parts_of_arguments(source, &update.args, into);
        }
        NodeKind::Within(within) => {
            if let Some(delay) = &within.delay {
                parts_of_value(source, delay, into);
            }
            parts_of_value(source, &within.length, into);
            if let Some(full) = within.full {
                part(into, full, TokenClass::Keyword);
            }
        }
        NodeKind::Wait(value)
        | NodeKind::Repeat(value)
        | NodeKind::Ask(value)
        | NodeKind::Operator(value) => parts_of_value(source, value, into),
        NodeKind::WaitUntil { condition, timeout } => {
            parts_of_condition(source, condition, into);
            parts_of_value(source, timeout, into);
        }
        // The words `at end` of an end read are fixed pieces (`Keyword`) like `for`.
        NodeKind::Expect(judge)
        | NodeKind::Always(judge)
        | NodeKind::Never(judge)
        | NodeKind::Then(judge) => {
            parts_of_condition(source, &judge.condition, into);
            if let Some(hold) = &judge.hold {
                parts_of_value(source, hold, into);
            }
        }
        NodeKind::Slot(slot) => parts_of_value(source, &slot.length, into),
        NodeKind::Let { name, source: from } => {
            part(into, name.range, TokenClass::Name);
            parts_of_operand(source, from, into);
        }
        NodeKind::ForEach { variable, values } => {
            part(into, variable.range, TokenClass::Name);
            for value in values {
                parts_of_value(source, value, into);
            }
        }
        NodeKind::In(values) => {
            for value in values {
                parts_of_value(source, value, into);
            }
        }
        NodeKind::ArgumentLine(args) => parts_of_arguments(source, args, into),
        // `unconverted` is a fixed piece (`Keyword`), the reason a word of the line's place
        // like the word after `on fail`, and the row a raw text.
        NodeKind::Unconverted(line) => {
            part(into, line.reason.range, TokenClass::Keyword);
            part(into, line.original.range, TokenClass::Text);
        }
        // The keyword alone, or a line that is not typed (read by `node_tokens`).
        NodeKind::Setup
        | NodeKind::Teardown
        | NodeKind::Step(None)
        | NodeKind::Broken
        | NodeKind::Uninterpreted => {}
    }
}

fn parts_of_arguments(source: &str, args: &[Argument], into: &mut Vec<Token>) {
    for argument in args {
        part(into, argument.name.range, TokenClass::Argument);
        parts_of_value(source, &argument.value, into);
    }
}

fn parts_of_operand(source: &str, operand: &Operand, into: &mut Vec<Token>) {
    match operand {
        Operand::Reading {
            role,
            reading,
            field,
            args,
        } => {
            part(into, role.range, TokenClass::Role);
            part(into, reading.range, TokenClass::Member);
            if let Some(field) = field {
                part(into, field.range, TokenClass::Member);
            }
            parts_of_arguments(source, args, into);
        }
        // A name alone reads a member of what the context reads from: a reading or a field.
        Operand::Bare(name) => part(into, name.range, TokenClass::Member),
        Operand::Call(call) => {
            part(into, call.name.range, TokenClass::Member);
            if let Some(primary) = &call.primary {
                parts_of_value(source, primary, into);
            }
            parts_of_arguments(source, &call.args, into);
        }
        Operand::Reference(reference) => part(into, reference.range, TokenClass::Reference),
    }
}

fn parts_of_condition(source: &str, condition: &Condition, into: &mut Vec<Token>) {
    parts_of_operand(source, &condition.left, into);
    match &condition.test {
        ConditionTest::Compare { op, value } => {
            part(into, op.range, TokenClass::Operator);
            parts_of_value(source, value, into);
        }
        ConditionTest::InRange { low, high } => {
            parts_of_value(source, low, into);
            parts_of_value(source, high, into);
        }
        ConditionTest::Contains(value) | ConditionTest::Matches(value) => {
            parts_of_value(source, value, into);
        }
        ConditionTest::Occurs => {}
    }
}

fn parts_of_value(source: &str, value: &Spanned<ValueExpr>, into: &mut Vec<Token>) {
    let range = value.range;
    match &value.value {
        ValueExpr::Number(_) | ValueExpr::Integer { .. } => part(into, range, TokenClass::Number),
        ValueExpr::Quantity { unit, .. } => {
            // The number runs to the unit, or to the spaces before a spaced unit.
            let between = source
                .get(range.start..unit.range.start)
                .unwrap_or_default();
            let number = ByteRange {
                start: range.start,
                end: range.start + between.trim_end_matches(' ').len(),
            };
            part(into, number, TokenClass::Number);
            part(into, unit.range, TokenClass::Unit);
        }
        ValueExpr::Word(_) => part(into, range, TokenClass::Word),
        ValueExpr::Text(_) | ValueExpr::Raw(_) | ValueExpr::Bytes(_) => {
            part(into, range, TokenClass::Text);
        }
        ValueExpr::Reference(_) => part(into, range, TokenClass::Reference),
        ValueExpr::Toleranced { center, tolerance } => {
            parts_of_value(source, center, into);
            parts_of_value(source, tolerance, into);
        }
    }
}

/// One entry of the outline.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlineItem {
    pub line: LineId,
    pub kind: OutlineKind,
    /// The title of a test, the title of a step when it has one, the name of a group. A
    /// `setup` and a `teardown` have none.
    pub title: Option<String>,
    /// The number of outline entries that hold this one: 0 at file level.
    pub depth: u32,
}

/// The lines the outline lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutlineKind {
    Test,
    Step,
    Setup,
    Teardown,
    Group,
}

/// The `test`, `step`, `setup`, `teardown` and `group` lines of the script, in line order
/// (`hbs_script.md` 26).
pub fn outline(script: &Script) -> Vec<OutlineItem> {
    let mut items = Vec::new();
    outline_of(&script.nodes, 0, &mut items);
    items
}

fn outline_of(nodes: &[Node], depth: u32, into: &mut Vec<OutlineItem>) {
    for node in nodes {
        let entry = match &node.kind {
            NodeKind::Test(title) => Some((OutlineKind::Test, Some(title.value.clone()))),
            NodeKind::Step(title) => Some((
                OutlineKind::Step,
                title.as_ref().map(|title| title.value.clone()),
            )),
            NodeKind::Setup => Some((OutlineKind::Setup, None)),
            NodeKind::Teardown => Some((OutlineKind::Teardown, None)),
            NodeKind::Group(name) => {
                Some((OutlineKind::Group, Some(name.value.as_str().to_owned())))
            }
            _ => None,
        };
        match entry {
            Some((kind, title)) => {
                into.push(OutlineItem {
                    line: node.line,
                    kind,
                    title,
                    depth,
                });
                outline_of(&node.children, depth + 1, into);
            }
            None => outline_of(&node.children, depth, into),
        }
    }
}
