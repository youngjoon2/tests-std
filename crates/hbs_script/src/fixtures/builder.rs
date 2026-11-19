//! The hand builder of script fixtures.
//!
//! The builder is not a parser. The author of a fixture declares every token of a line, in
//! the order of the line; the builder walks the line once, checks that each declared token
//! stands where it was declared, and takes its byte range. What a token is (a name, a number
//! with its mantissa and scale, a unit) is what was declared: nothing is read from the text.
//!
//! A declaration that does not match the text stops with a `panic!` that names the fixture,
//! the place and the token, because a broken fixture is a broken test set-up and not a result.

use hbs_schema::{Decimal, Name, Spanned};
use hbs_text::{ByteRange, Line, LineId, TextDocument};

use crate::{
    Action, Argument, CompareOp, Condition, ConditionTest, Node, NodeKind, Operand, Script, Uses,
    ValueExpr, Within,
};

/// A value as it is written, with what it is read as.
#[derive(Clone, Debug)]
pub struct Written {
    text: String,
    expr: WrittenExpr,
}

#[derive(Clone, Debug)]
enum WrittenExpr {
    Number(Decimal),
    Quantity { number: Decimal, unit: String },
    Word,
}

/// A number without a unit: `number("12", 12, 0)`.
pub fn number(written: &str, mantissa: i128, scale: u8) -> Written {
    Written {
        text: written.to_owned(),
        expr: WrittenExpr::Number(decimal("number", written, mantissa, scale)),
    }
}

/// A number with its unit, written together or with one space: `quantity("12V", 12, 0, "V")`,
/// `quantity("0.1 A", 1, 1, "A")`. `written` ends with `unit`.
pub fn quantity(written: &str, mantissa: i128, scale: u8, unit: &str) -> Written {
    if unit.is_empty() || !written.ends_with(unit) || written.len() == unit.len() {
        panic!(
            "hbs_script::fixtures::quantity: `{written}` is not a number followed by the unit `{unit}`"
        );
    }
    Written {
        text: written.to_owned(),
        expr: WrittenExpr::Quantity {
            number: decimal("quantity", written, mantissa, scale),
            unit: unit.to_owned(),
        },
    }
}

/// A bare word: `word("on")`.
pub fn word(written: &str) -> Written {
    if Name::new(written).is_none() {
        panic!("hbs_script::fixtures::word: `{written}` is not a name");
    }
    Written {
        text: written.to_owned(),
        expr: WrittenExpr::Word,
    }
}

fn decimal(helper: &str, written: &str, mantissa: i128, scale: u8) -> Decimal {
    match Decimal::from_parts(mantissa, scale) {
        Some(decimal) => decimal,
        None => panic!(
            "hbs_script::fixtures::{helper}: `{written}`: scale {scale} is above Decimal::MAX_SCALE ({})",
            Decimal::MAX_SCALE
        ),
    }
}

/// The right side of a condition, as declared by [`compare`] or [`in_range`].
#[derive(Clone, Debug)]
pub struct Check {
    kind: CheckKind,
}

#[derive(Clone, Debug)]
enum CheckKind {
    Compare(CompareOp, Written),
    InRange(Written, Written),
}

/// `OP value`.
pub fn compare(op: CompareOp, value: Written) -> Check {
    Check {
        kind: CheckKind::Compare(op, value),
    }
}

/// `in low .. high`.
pub fn in_range(low: Written, high: Written) -> Check {
    Check {
        kind: CheckKind::InRange(low, high),
    }
}

/// How each operator is written. The fixtures need the spelling to find the operator in the
/// text; the product reads operators in the parser, not from this table.
fn operator_text(op: CompareOp) -> &'static str {
    match op {
        CompareOp::Eq => "==",
        CompareOp::Ne => "!=",
        CompareOp::Lt => "<",
        CompareOp::Le => "<=",
        CompareOp::Gt => ">",
        CompareOp::Ge => ">=",
    }
}

/// The condition written in `text`, with ranges that are byte offsets into `text`: the value
/// `parse_condition(text)` gives for a condition of the stage-1 grammar.
///
/// `left` holds the names of the left operand: one name for a bare name, two for
/// `role.reading`, three for `role.reading.field`. `text` holds the condition and nothing
/// else but ASCII spaces around it.
pub fn condition(text: &str, left: &[&str], check: Check) -> Condition {
    let mut cursor = Cursor {
        fixture: "condition",
        place: format!("`{text}`"),
        text,
        at: 0,
        end: text.len(),
        first: None,
        last: 0,
    };
    let condition = cursor.condition(left, check);
    cursor.nothing_left();
    condition
}

/// The range of the `occurrence`-th (from 1) place where `text` stands in line `line` (from
/// 1) of `document`. For the fixtures of other crates that point at a token of a corpus file.
pub fn token(
    fixture: &str,
    document: &TextDocument,
    line: usize,
    text: &str,
    occurrence: usize,
) -> ByteRange {
    let content = line_of(fixture, document, line).content;
    let Some(line_text) = document.text(content) else {
        panic!("{fixture}: line {line} has no readable content");
    };
    if text.is_empty() || occurrence == 0 {
        panic!("{fixture}: line {line}: a token has a text, and occurrences are counted from 1");
    }
    let Some((at, _)) = line_text.match_indices(text).nth(occurrence - 1) else {
        panic!("{fixture}: line {line} does not hold `{text}` {occurrence} time(s)");
    };
    ByteRange {
        start: content.start + at,
        end: content.start + at + text.len(),
    }
}

/// The id of line `line` (from 1) of `document`.
pub fn line_id(fixture: &str, document: &TextDocument, line: usize) -> LineId {
    line_of(fixture, document, line).id
}

fn line_of<'d>(fixture: &str, document: &'d TextDocument, line: usize) -> &'d Line {
    let found = line
        .checked_sub(1)
        .and_then(|index| document.lines().get(index));
    match found {
        Some(found) => found,
        None => panic!(
            "{fixture}: the document has no line {line} (it has {} lines)",
            document.lines().len()
        ),
    }
}

/// Builds the nodes of one document by hand. Line numbers are from 1.
pub struct ScriptBuilder<'a> {
    fixture: &'a str,
    document: &'a TextDocument,
}

impl<'a> ScriptBuilder<'a> {
    /// `fixture` is the name the `panic!` messages start with.
    pub fn new(fixture: &'a str, document: &'a TextDocument) -> ScriptBuilder<'a> {
        ScriptBuilder { fixture, document }
    }

    /// `hbt N`.
    pub fn version(&self, line: usize, number: u32) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("hbt");
        let range = cursor.take(&number.to_string());
        let kind = NodeKind::Version(Spanned {
            value: number,
            range,
        });
        self.node(line, cursor, kind, Vec::new())
    }

    /// `uses TYPE ROLE`, and ` needs GROUP..` when `needs` is not empty.
    pub fn uses(&self, line: usize, type_name: &str, role: &str, needs: &[&str]) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("uses");
        let type_name = cursor.name(type_name);
        let role = cursor.name(role);
        let mut groups = Vec::new();
        if !needs.is_empty() {
            cursor.take("needs");
            for group in needs {
                groups.push(cursor.name(group));
            }
        }
        let kind = NodeKind::Uses(Uses {
            type_name,
            role,
            needs: groups,
        });
        self.node(line, cursor, kind, Vec::new())
    }

    /// `test TITLE`. The title is everything after the keyword, to the end of the line.
    pub fn test(&self, line: usize, title: &str, children: Vec<Node>) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("test");
        let title = cursor.rest(title);
        self.node(line, cursor, NodeKind::Test(title), children)
    }

    /// `about TEXT`. The text is everything after the keyword, to the end of the line.
    pub fn about(&self, line: usize, text: &str) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("about");
        let text = cursor.rest(text);
        self.node(line, cursor, NodeKind::About(text), Vec::new())
    }

    /// `setup`.
    pub fn setup(&self, line: usize, children: Vec<Node>) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("setup");
        self.node(line, cursor, NodeKind::Setup, children)
    }

    /// `teardown`.
    pub fn teardown(&self, line: usize, children: Vec<Node>) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("teardown");
        self.node(line, cursor, NodeKind::Teardown, children)
    }

    /// `ROLE.VERB NAME=value ..`.
    pub fn action(
        &self,
        line: usize,
        role: &str,
        verb: &str,
        args: Vec<(&str, Written)>,
        children: Vec<Node>,
    ) -> Node {
        self.action_line(line, role, verb, None, args, children)
    }

    /// `ROLE.VERB value NAME=value ..`: an action with one unnamed leading value.
    pub fn action_primary(
        &self,
        line: usize,
        role: &str,
        verb: &str,
        primary: Written,
        args: Vec<(&str, Written)>,
        children: Vec<Node>,
    ) -> Node {
        self.action_line(line, role, verb, Some(primary), args, children)
    }

    fn action_line(
        &self,
        line: usize,
        role: &str,
        verb: &str,
        primary: Option<Written>,
        args: Vec<(&str, Written)>,
        children: Vec<Node>,
    ) -> Node {
        let mut cursor = self.cursor(line);
        let role = cursor.name(role);
        cursor.take_here(".");
        let verb = cursor.name_here(verb);
        let primary = primary.map(|written| cursor.value(&written));
        let mut arguments = Vec::new();
        for (name, written) in args {
            let name = cursor.name(name);
            cursor.take("=");
            let value = cursor.value(&written);
            arguments.push(Argument { name, value });
        }
        let kind = NodeKind::Action(Action {
            role,
            verb,
            primary,
            args: arguments,
        });
        self.node(line, cursor, kind, children)
    }

    /// `within LENGTH`.
    pub fn within(&self, line: usize, length: Written, children: Vec<Node>) -> Node {
        self.within_line(line, None, length, false, children)
    }

    /// `within DELAY .. LENGTH`, and ` full` when `full` is true. Without a delay this is
    /// `within LENGTH full`.
    pub fn within_forms(
        &self,
        line: usize,
        delay: Option<Written>,
        length: Written,
        full: bool,
        children: Vec<Node>,
    ) -> Node {
        self.within_line(line, delay, length, full, children)
    }

    fn within_line(
        &self,
        line: usize,
        delay: Option<Written>,
        length: Written,
        full: bool,
        children: Vec<Node>,
    ) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("within");
        let delay = delay.map(|written| {
            let delay = cursor.value(&written);
            cursor.take_alone("..");
            delay
        });
        let length = cursor.value(&length);
        let full = full.then(|| cursor.take("full"));
        let kind = NodeKind::Within(Within {
            delay,
            length,
            full,
        });
        self.node(line, cursor, kind, children)
    }

    /// `expect LEFT CHECK`. `left` is as in [`condition`].
    pub fn expect_line(&self, line: usize, left: &[&str], check: Check) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("expect");
        let condition = cursor.condition(left, check);
        self.node(line, cursor, NodeKind::Expect(condition), Vec::new())
    }

    /// `always LEFT CHECK`. `left` is as in [`condition`].
    pub fn always_line(&self, line: usize, left: &[&str], check: Check) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("always");
        let condition = cursor.condition(left, check);
        self.node(line, cursor, NodeKind::Always(condition), Vec::new())
    }

    /// `wait DURATION`.
    pub fn wait(&self, line: usize, duration: Written) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("wait");
        let duration = cursor.value(&duration);
        self.node(line, cursor, NodeKind::Wait(duration), Vec::new())
    }

    /// The script of these file-level nodes, without diagnostics. `indent_unit` is given by
    /// hand.
    ///
    /// Stops when the nodes, read from the outside in and from top to bottom, are not exactly
    /// the lines of the document that are neither blank nor only a comment, each once and in
    /// line order. So a script built here leaves no line of its document out.
    pub fn finish(self, nodes: Vec<Node>, indent_unit: Option<usize>) -> Script {
        let mut built = Vec::new();
        collect_lines(&nodes, &mut built);
        let expected: Vec<LineId> = self
            .document
            .lines()
            .iter()
            .filter(|line| self.holds_a_node(line))
            .map(|line| line.id)
            .collect();
        if built != expected {
            let numbers = |ids: &[LineId]| -> Vec<Option<usize>> {
                ids.iter()
                    .map(|id| self.document.line(*id).map(|line| line.number))
                    .collect()
            };
            panic!(
                "{}: the nodes are the lines {:?}, and the lines that are neither blank nor a comment are {:?}",
                self.fixture,
                numbers(&built),
                numbers(&expected)
            );
        }
        Script {
            nodes,
            diagnostics: Vec::new(),
            indent_unit,
        }
    }

    /// Whether the line is something other than blank or only a comment: after its leading
    /// spaces and tabs something stands that does not start with `#`.
    fn holds_a_node(&self, line: &Line) -> bool {
        let Some(content) = self.document.text(line.content) else {
            panic!(
                "{}: line {} has no readable content",
                self.fixture, line.number
            );
        };
        let rest = content.trim_start_matches([' ', '\t']);
        !rest.is_empty() && !rest.starts_with('#')
    }

    fn cursor(&self, line: usize) -> Cursor<'a> {
        let content = line_of(self.fixture, self.document, line).content;
        Cursor {
            fixture: self.fixture,
            place: format!("line {line}"),
            text: self.document.as_str(),
            at: content.start,
            end: content.end,
            first: None,
            last: content.start,
        }
    }

    /// Closes the line: what is left after the declared tokens must be nothing, spaces, or a
    /// comment after at least one space.
    fn node(&self, line: usize, cursor: Cursor<'a>, kind: NodeKind, children: Vec<Node>) -> Node {
        let range = cursor.close_line();
        Node {
            line: line_id(self.fixture, self.document, line),
            range,
            kind,
            children,
        }
    }
}

fn collect_lines(nodes: &[Node], into: &mut Vec<LineId>) {
    for node in nodes {
        into.push(node.line);
        collect_lines(&node.children, into);
    }
}

/// A position in one line (or in one condition text) that only moves forward.
struct Cursor<'a> {
    fixture: &'a str,
    /// Where the cursor is, for messages: `line 6`, or the condition text.
    place: String,
    /// The text the offsets refer to.
    text: &'a str,
    at: usize,
    /// The end of the line content (or of the condition text).
    end: usize,
    /// The start of the first token taken.
    first: Option<usize>,
    /// The end of the last token taken.
    last: usize,
}

impl Cursor<'_> {
    fn rest_text(&self) -> &str {
        match self.text.get(self.at..self.end) {
            Some(rest) => rest,
            None => panic!(
                "{}: {}: byte {} is not a place in the text",
                self.fixture, self.place, self.at
            ),
        }
    }

    fn skip_spaces(&mut self) {
        let spaces = self.rest_text().len() - self.rest_text().trim_start_matches(' ').len();
        self.at += spaces;
    }

    /// The declared token, after any ASCII spaces.
    fn take(&mut self, token: &str) -> ByteRange {
        self.skip_spaces();
        self.take_here(token)
    }

    /// The declared token, exactly at the cursor.
    fn take_here(&mut self, token: &str) -> ByteRange {
        let rest = self.rest_text();
        if token.is_empty() || !rest.starts_with(token) {
            panic!(
                "{}: {}: `{token}` does not stand at byte {} (there: `{rest}`)",
                self.fixture, self.place, self.at
            );
        }
        let after = rest[token.len()..].chars().next();
        let word_goes_on =
            token.chars().next_back().is_some_and(is_word_char) && after.is_some_and(is_word_char);
        if word_goes_on {
            panic!(
                "{}: {}: `{token}` at byte {} is the start of a longer token (there: `{rest}`)",
                self.fixture, self.place, self.at
            );
        }
        let range = ByteRange {
            start: self.at,
            end: self.at + token.len(),
        };
        self.first.get_or_insert(range.start);
        self.last = range.end;
        self.at = range.end;
        range
    }

    /// The declared token as a token of its own: after ASCII spaces, and followed by a space
    /// or by the end. For operators and `..`.
    fn take_alone(&mut self, token: &str) -> ByteRange {
        let range = self.take(token);
        let after = self.rest_text().chars().next();
        if after.is_some_and(|next| next != ' ') {
            panic!(
                "{}: {}: `{token}` at byte {} is not a token of its own",
                self.fixture, self.place, range.start
            );
        }
        range
    }

    fn name(&mut self, text: &str) -> Spanned<Name> {
        self.skip_spaces();
        self.name_here(text)
    }

    fn name_here(&mut self, text: &str) -> Spanned<Name> {
        let Some(value) = Name::new(text) else {
            panic!("{}: {}: `{text}` is not a name", self.fixture, self.place);
        };
        let range = self.take_here(text);
        Spanned { value, range }
    }

    /// The rest of the line, which must be exactly `expected`: a title or a description.
    fn rest(&mut self, expected: &str) -> Spanned<String> {
        self.skip_spaces();
        let rest = self.rest_text();
        if expected.is_empty() || rest != expected {
            panic!(
                "{}: {}: the rest of the line is `{rest}`, declared `{expected}`",
                self.fixture, self.place
            );
        }
        let range = ByteRange {
            start: self.at,
            end: self.end,
        };
        self.first.get_or_insert(range.start);
        self.last = range.end;
        self.at = range.end;
        Spanned {
            value: expected.to_owned(),
            range,
        }
    }

    fn value(&mut self, written: &Written) -> Spanned<ValueExpr> {
        let range = self.take(&written.text);
        let value = match &written.expr {
            WrittenExpr::Number(number) => ValueExpr::Number(*number),
            WrittenExpr::Quantity { number, unit } => ValueExpr::Quantity {
                number: *number,
                unit: Spanned {
                    value: unit.clone(),
                    range: ByteRange {
                        start: range.end - unit.len(),
                        end: range.end,
                    },
                },
            },
            WrittenExpr::Word => match Name::new(&written.text) {
                Some(name) => ValueExpr::Word(name),
                None => panic!(
                    "{}: {}: `{}` is not a name",
                    self.fixture, self.place, written.text
                ),
            },
        };
        Spanned { value, range }
    }

    fn condition(&mut self, left: &[&str], check: Check) -> Condition {
        let left = match left {
            [name] => Operand::Bare(self.name(name)),
            [role, reading] => {
                let role = self.name(role);
                self.take_here(".");
                let reading = self.name_here(reading);
                Operand::Reading {
                    role,
                    reading,
                    field: None,
                }
            }
            [role, reading, field] => {
                let role = self.name(role);
                self.take_here(".");
                let reading = self.name_here(reading);
                self.take_here(".");
                let field = self.name_here(field);
                Operand::Reading {
                    role,
                    reading,
                    field: Some(field),
                }
            }
            _ => panic!(
                "{}: {}: a left operand has one, two or three names, not {}",
                self.fixture,
                self.place,
                left.len()
            ),
        };
        let start = match &left {
            Operand::Bare(name) => name.range.start,
            Operand::Reading { role, .. } => role.range.start,
        };
        let test = match check.kind {
            CheckKind::Compare(op, value) => {
                let range = self.take_alone(operator_text(op));
                ConditionTest::Compare {
                    op: Spanned { value: op, range },
                    value: self.value(&value),
                }
            }
            CheckKind::InRange(low, high) => {
                self.take_alone("in");
                let low = self.value(&low);
                self.take_alone("..");
                let high = self.value(&high);
                ConditionTest::InRange { low, high }
            }
        };
        Condition {
            range: ByteRange {
                start,
                end: self.last,
            },
            left,
            test,
        }
    }

    /// Ends a line: only spaces, or a comment after at least one space, may be left. The
    /// result is the range from the first token to the last one.
    fn close_line(self) -> ByteRange {
        let rest = self.rest_text();
        let after_spaces = rest.trim_start_matches(' ');
        let comment_after_space = after_spaces.starts_with('#') && after_spaces.len() < rest.len();
        if !(after_spaces.is_empty() || comment_after_space) {
            panic!(
                "{}: {}: `{rest}` at byte {} was not declared",
                self.fixture, self.place, self.at
            );
        }
        let Some(start) = self.first else {
            panic!("{}: {}: no token was declared", self.fixture, self.place);
        };
        ByteRange {
            start,
            end: self.last,
        }
    }

    /// Ends a condition text: only spaces may be left.
    fn nothing_left(&self) {
        let rest = self.rest_text();
        if !rest.trim_start_matches(' ').is_empty() {
            panic!(
                "{}: {}: `{rest}` at byte {} was not declared",
                self.fixture, self.place, self.at
            );
        }
    }
}

fn is_word_char(character: char) -> bool {
    character.is_ascii_alphanumeric() || character == '_'
}
