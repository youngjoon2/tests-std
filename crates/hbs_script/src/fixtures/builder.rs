//! The hand builder of script fixtures.
//!
//! The builder is not a parser. The author of a fixture declares every token of a line, in
//! the order of the line; the builder walks the line once, checks that each declared token
//! stands where it was declared, and takes its byte range. What a token is (a name, a number
//! with its mantissa and scale, a unit, a decoded text) is what was declared: nothing is read
//! from the text.
//!
//! A declaration that does not match the text stops with a `panic!` that names the fixture,
//! the place and the token, because a broken fixture is a broken test set-up and not a result.

use hbs_schema::{Decimal, Name, Spanned, TypeName};
use hbs_text::{ByteRange, Line, LineId, TextDocument};

use crate::{
    Action, Argument, Call, CompareOp, Condition, ConditionTest, Judge, Node, NodeKind, OnFail,
    Operand, Param, ParamType, Radix, Reference, Script, Start, Uses, ValueExpr, WatchMode, Within,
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
    Integer { value: i128, radix: Radix },
    Text(String),
    Raw(String),
    Bytes(Vec<u8>),
    Reference(Reference),
    Toleranced(Box<Written>, Box<Written>),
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

/// An integer written with a prefix: `integer("0x123", 0x123, Radix::Hex)`. `written` starts
/// with the prefix of `radix`.
pub fn integer(written: &str, value: i128, radix: Radix) -> Written {
    let prefix = match radix {
        Radix::Hex => "0x",
        Radix::Binary => "0b",
    };
    if !written.starts_with(prefix) || written.len() == prefix.len() {
        panic!(
            "hbs_script::fixtures::integer: `{written}` does not start with `{prefix}` and a digit"
        );
    }
    Written {
        text: written.to_owned(),
        expr: WrittenExpr::Integer { value, radix },
    }
}

/// A double-quoted text with its decoded value: `text("\"BOOT OK\"", "BOOT OK")`.
pub fn text(written: &str, value: &str) -> Written {
    if written.len() < 2 || !written.starts_with('"') || !written.ends_with('"') {
        panic!("hbs_script::fixtures::text: `{written}` is not one double-quoted text");
    }
    Written {
        text: written.to_owned(),
        expr: WrittenExpr::Text(value.to_owned()),
    }
}

/// A raw text with its value: `raw("'../commands/power.hbt'", "../commands/power.hbt")`.
pub fn raw(written: &str, value: &str) -> Written {
    if written.len() < 2 || !written.starts_with('\'') || !written.ends_with('\'') {
        panic!("hbs_script::fixtures::raw: `{written}` is not one single-quoted text");
    }
    Written {
        text: written.to_owned(),
        expr: WrittenExpr::Raw(value.to_owned()),
    }
}

/// Bytes: `bytes("hex\"DE AD\"", &[0xDE, 0xAD])`.
pub fn bytes(written: &str, value: &[u8]) -> Written {
    if !written.starts_with("hex\"") || !written.ends_with('"') || written.len() < 5 {
        panic!("hbs_script::fixtures::bytes: `{written}` is not `hex\"..\"`");
    }
    Written {
        text: written.to_owned(),
        expr: WrittenExpr::Bytes(value.to_vec()),
    }
}

/// A reference to a name of the file: `reference("$limit", "limit", None)`.
pub fn reference(written: &str, name: &str, field: Option<&str>) -> Written {
    if !written.starts_with('$') {
        panic!("hbs_script::fixtures::reference: `{written}` does not start with `$`");
    }
    let reference = Reference::Name {
        name: fixture_name("reference", name),
        field: field.map(|field| fixture_name("reference", field)),
    };
    Written {
        text: written.to_owned(),
        expr: WrittenExpr::Reference(reference),
    }
}

/// A reference to a value of the DUT profile: `dut("$dut.var.boot_banner", &["var",
/// "boot_banner"])`.
pub fn dut(written: &str, path: &[&str]) -> Written {
    if !written.starts_with("$dut.") || path.is_empty() {
        panic!("hbs_script::fixtures::dut: `{written}` is not `$dut.` and a path");
    }
    let reference = Reference::Dut {
        path: path.iter().map(|part| fixture_name("dut", part)).collect(),
    };
    Written {
        text: written.to_owned(),
        expr: WrittenExpr::Reference(reference),
    }
}

/// `center +- tolerance`, with one space or more on both sides of `+-`.
pub fn toleranced(center: Written, tolerance: Written) -> Written {
    Written {
        text: format!("{} +- {}", center.text, tolerance.text),
        expr: WrittenExpr::Toleranced(Box::new(center), Box::new(tolerance)),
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

fn fixture_name(helper: &str, text: &str) -> Name {
    match Name::new(text) {
        Some(name) => name,
        None => panic!("hbs_script::fixtures::{helper}: `{text}` is not a name"),
    }
}

/// The right side of a condition, as declared by [`compare`], [`in_range`], [`occurs`],
/// [`contains`] or [`matches`].
#[derive(Clone, Debug)]
pub struct Check {
    kind: CheckKind,
}

#[derive(Clone, Debug)]
enum CheckKind {
    Compare(CompareOp, Written),
    InRange(Written, Written),
    Occurs,
    Contains(Written),
    Matches(Written),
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

/// The source alone.
pub fn occurs() -> Check {
    Check {
        kind: CheckKind::Occurs,
    }
}

/// `contains value`.
pub fn contains(value: Written) -> Check {
    Check {
        kind: CheckKind::Contains(value),
    }
}

/// `matches value`.
pub fn matches(value: Written) -> Check {
    Check {
        kind: CheckKind::Matches(value),
    }
}

/// The left side of a condition, as declared by [`reading`], [`bare`], [`call_source`] or
/// [`reference_source`].
#[derive(Clone, Debug)]
pub struct Source {
    kind: SourceKind,
}

#[derive(Clone, Debug)]
enum SourceKind {
    Bare(String),
    Reading {
        names: Vec<String>,
        args: Vec<(String, Written)>,
    },
    Call {
        name: String,
        primary: Option<Written>,
        args: Vec<(String, Written)>,
    },
    Reference {
        written: String,
        name: String,
        field: Option<String>,
    },
}

/// `role.reading` or `role.reading.field` (two or three names) with its arguments.
pub fn reading(names: &[&str], args: Vec<(&str, Written)>) -> Source {
    if !(2..=3).contains(&names.len()) {
        panic!(
            "hbs_script::fixtures::reading: a reading has two or three names, not {}",
            names.len()
        );
    }
    Source {
        kind: SourceKind::Reading {
            names: names.iter().map(|name| (*name).to_owned()).collect(),
            args: owned_args(args),
        },
    }
}

/// A name alone.
pub fn bare(name: &str) -> Source {
    Source {
        kind: SourceKind::Bare(name.to_owned()),
    }
}

/// `call QNAME [value] [NAME=value ..]`.
pub fn call_source(name: &str, primary: Option<Written>, args: Vec<(&str, Written)>) -> Source {
    Source {
        kind: SourceKind::Call {
            name: name.to_owned(),
            primary,
            args: owned_args(args),
        },
    }
}

/// `$name` or `$name.field`.
pub fn reference_source(written: &str, name: &str, field: Option<&str>) -> Source {
    Source {
        kind: SourceKind::Reference {
            written: written.to_owned(),
            name: name.to_owned(),
            field: field.map(str::to_owned),
        },
    }
}

fn owned_args(args: Vec<(&str, Written)>) -> Vec<(String, Written)> {
    args.into_iter()
        .map(|(name, value)| (name.to_owned(), value))
        .collect()
}

/// The source of a stage-1 condition: one name for a bare name, two or three for a reading
/// without arguments.
fn names_source(left: &[&str]) -> Source {
    match left {
        [name] => bare(name),
        _ => reading(left, Vec::new()),
    }
}

/// The condition written in `text`, with ranges that are byte offsets into `text`: the value
/// `parse_condition(text)` gives for a condition of the stage-1 grammar.
///
/// `left` holds the names of the left operand: one name for a bare name, two for
/// `role.reading`, three for `role.reading.field`. `text` holds the condition and nothing
/// else but ASCII spaces around it.
pub fn condition(text: &str, left: &[&str], check: Check) -> Condition {
    condition_of(text, names_source(left), check)
}

/// The condition written in `text` with any source and test of contract 22. The ranges are
/// byte offsets into `text`.
pub fn condition_of(text: &str, source: Source, check: Check) -> Condition {
    let mut cursor = Cursor {
        fixture: "condition",
        place: format!("`{text}`"),
        text,
        at: 0,
        end: text.len(),
        first: None,
        last: 0,
    };
    let condition = cursor.condition(source, check);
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

/// The head of an action line: `ROLE.VERB` or `ROLE.VENDOR.VERB`.
struct Head<'h> {
    role: &'h str,
    vendor: Option<&'h str>,
    verb: &'h str,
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

    /// `uses TYPE ROLE`, and ` needs GROUP..` when `needs` is not empty. `type_name` may be
    /// names joined by dots.
    pub fn uses(&self, line: usize, type_name: &str, role: &str, needs: &[&str]) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("uses");
        let type_name = cursor.type_name(type_name);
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

    /// `import 'PATH'`: `written` is the quoted token, `path` its value.
    pub fn import(&self, line: usize, written: &str, path: &str) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("import");
        let range = cursor.take(written);
        let kind = NodeKind::Import(Spanned {
            value: path.to_owned(),
            range,
        });
        self.node(line, cursor, kind, Vec::new())
    }

    /// `group NAME`.
    pub fn group(&self, line: usize, name: &str, children: Vec<Node>) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("group");
        let name = cursor.name(name);
        self.node(line, cursor, NodeKind::Group(name), children)
    }

    /// `param NAME TYPE [in LOW .. HIGH] [= VALUE]`. The type word is written as `kind` says:
    /// the name, the dotted type name, or `(a|b)`.
    pub fn param(
        &self,
        line: usize,
        name: &str,
        kind: ParamType,
        range: Option<(Written, Written)>,
        default: Option<Written>,
        children: Vec<Node>,
    ) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("param");
        let name = cursor.name(name);
        let type_text = match &kind {
            ParamType::Word(word) => word.as_str().to_owned(),
            ParamType::TypeName(type_name) => type_name.as_str().to_owned(),
            ParamType::Enumeration(words) => {
                let words: Vec<&str> = words.iter().map(Name::as_str).collect();
                format!("({})", words.join("|"))
            }
        };
        let type_range = cursor.take(&type_text);
        let range = range.map(|(low, high)| {
            cursor.take_alone("in");
            let low = cursor.value(&low);
            cursor.take_alone("..");
            let high = cursor.value(&high);
            (low, high)
        });
        let default = default.map(|value| {
            cursor.take_alone("=");
            cursor.value(&value)
        });
        let param = Param {
            name,
            type_word: Spanned {
                value: kind,
                range: type_range,
            },
            range,
            default,
        };
        self.node(line, cursor, NodeKind::Param(param), children)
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

    /// `id NAME`.
    pub fn id(&self, line: usize, name: &str) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("id");
        let name = cursor.name(name);
        self.node(line, cursor, NodeKind::Id(name), Vec::new())
    }

    /// `tags NAME..`.
    pub fn tags(&self, line: usize, names: &[&str]) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("tags");
        let names = cursor.names(names);
        self.node(line, cursor, NodeKind::Tags(names), Vec::new())
    }

    /// `duts NAME..`.
    pub fn duts(&self, line: usize, names: &[&str]) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("duts");
        let names = cursor.names(names);
        self.node(line, cursor, NodeKind::Duts(names), Vec::new())
    }

    /// `needs FEATURE..` in a test head.
    pub fn needs(&self, line: usize, names: &[&str]) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("needs");
        let names = cursor.names(names);
        self.node(line, cursor, NodeKind::Needs(names), Vec::new())
    }

    /// `on fail stop` or `on fail continue`.
    pub fn on_fail(&self, line: usize, what: OnFail) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("on");
        cursor.take("fail");
        let word = match what {
            OnFail::Stop => "stop",
            OnFail::Continue => "continue",
        };
        let range = cursor.take(word);
        let kind = NodeKind::OnFail(Spanned { value: what, range });
        self.node(line, cursor, kind, Vec::new())
    }

    /// `watch always C` or `watch never C`.
    pub fn watch(&self, line: usize, mode: WatchMode, source: Source, check: Check) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("watch");
        let word = match mode {
            WatchMode::Always => "always",
            WatchMode::Never => "never",
        };
        let range = cursor.take(word);
        let condition = cursor.condition(source, check);
        let kind = NodeKind::Watch {
            mode: Spanned { value: mode, range },
            condition,
        };
        self.node(line, cursor, kind, Vec::new())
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

    /// `step [TITLE]`. The title is everything after the keyword, to the end of the line.
    pub fn step(&self, line: usize, title: Option<&str>, children: Vec<Node>) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("step");
        let title = title.map(|title| cursor.rest(title));
        self.node(line, cursor, NodeKind::Step(title), children)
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
        let head = Head {
            role,
            vendor: None,
            verb,
        };
        self.action_line(line, head, None, args, children)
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
        let head = Head {
            role,
            vendor: None,
            verb,
        };
        self.action_line(line, head, Some(primary), args, children)
    }

    /// `ROLE.VENDOR.VERB NAME=value ..`: a vendor action.
    pub fn action_vendor(
        &self,
        line: usize,
        role: &str,
        vendor: &str,
        verb: &str,
        args: Vec<(&str, Written)>,
        children: Vec<Node>,
    ) -> Node {
        let head = Head {
            role,
            vendor: Some(vendor),
            verb,
        };
        self.action_line(line, head, None, args, children)
    }

    fn action_line(
        &self,
        line: usize,
        head: Head<'_>,
        primary: Option<Written>,
        args: Vec<(&str, Written)>,
        children: Vec<Node>,
    ) -> Node {
        let mut cursor = self.cursor(line);
        let role = cursor.name(head.role);
        let vendor = head.vendor.map(|vendor| {
            cursor.take_here(".");
            cursor.name_here(vendor)
        });
        cursor.take_here(".");
        let verb = cursor.name_here(head.verb);
        let primary = primary.map(|written| cursor.value(&written));
        let args = cursor.arguments(owned_args(args));
        let kind = NodeKind::Action(Action {
            role,
            vendor,
            verb,
            primary,
            args,
        });
        self.node(line, cursor, kind, children)
    }

    /// `call QNAME [value] [NAME=value ..]` as a line.
    pub fn call(
        &self,
        line: usize,
        name: &str,
        primary: Option<Written>,
        args: Vec<(&str, Written)>,
        children: Vec<Node>,
    ) -> Node {
        let mut cursor = self.cursor(line);
        let call = cursor.call(name, primary.as_ref(), owned_args(args));
        self.node(line, cursor, NodeKind::Call(call), children)
    }

    /// `start ROLE.MEMBER [NAME=value ..] as HANDLE`.
    pub fn start(
        &self,
        line: usize,
        role: &str,
        member: &str,
        args: Vec<(&str, Written)>,
        handle: &str,
        children: Vec<Node>,
    ) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("start");
        let role = cursor.name(role);
        cursor.take_here(".");
        let member = cursor.name_here(member);
        let args = cursor.arguments(owned_args(args));
        cursor.take_alone("as");
        let handle = cursor.name(handle);
        let kind = NodeKind::Start(Start {
            role,
            member,
            primary: None,
            args,
            handle,
        });
        self.node(line, cursor, kind, children)
    }

    /// `stop NAME`.
    pub fn stop(&self, line: usize, handle: &str) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("stop");
        let handle = cursor.name(handle);
        self.node(line, cursor, NodeKind::Stop(handle), Vec::new())
    }

    /// `attach NAME`.
    pub fn attach(&self, line: usize, handle: &str) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("attach");
        let handle = cursor.name(handle);
        self.node(line, cursor, NodeKind::Attach(handle), Vec::new())
    }

    /// `repeat COUNT`.
    pub fn repeat(&self, line: usize, count: Written, children: Vec<Node>) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("repeat");
        let count = cursor.value(&count);
        self.node(line, cursor, NodeKind::Repeat(count), children)
    }

    /// `for each NAME [in VALUES]`: no `in` on the line when `values` is empty.
    pub fn for_each(
        &self,
        line: usize,
        variable: &str,
        values: Vec<Written>,
        children: Vec<Node>,
    ) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("for");
        cursor.take("each");
        let variable = cursor.name(variable);
        let values = if values.is_empty() {
            Vec::new()
        } else {
            cursor.take_alone("in");
            cursor.values(&values)
        };
        let kind = NodeKind::ForEach { variable, values };
        self.node(line, cursor, kind, children)
    }

    /// `in VALUES` under a `for each` line.
    pub fn in_line(&self, line: usize, values: Vec<Written>) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("in");
        let values = cursor.values(&values);
        self.node(line, cursor, NodeKind::In(values), Vec::new())
    }

    /// `NAME=value [NAME=value ..]` under an action, `call` or `start` line.
    pub fn argument_line(&self, line: usize, args: Vec<(&str, Written)>) -> Node {
        let mut cursor = self.cursor(line);
        let args = cursor.arguments(owned_args(args));
        self.node(line, cursor, NodeKind::ArgumentLine(args), Vec::new())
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
        self.expect_judge(line, names_source(left), check, None)
    }

    /// `always LEFT CHECK`. `left` is as in [`condition`].
    pub fn always_line(&self, line: usize, left: &[&str], check: Check) -> Node {
        self.always_judge(line, names_source(left), check, None)
    }

    /// `expect SOURCE CHECK [for HOLD]`.
    pub fn expect_judge(
        &self,
        line: usize,
        source: Source,
        check: Check,
        hold: Option<Written>,
    ) -> Node {
        let (cursor, judge) = self.judge(line, "expect", source, check, hold);
        self.node(line, cursor, NodeKind::Expect(judge), Vec::new())
    }

    /// `always SOURCE CHECK [for HOLD]`.
    pub fn always_judge(
        &self,
        line: usize,
        source: Source,
        check: Check,
        hold: Option<Written>,
    ) -> Node {
        let (cursor, judge) = self.judge(line, "always", source, check, hold);
        self.node(line, cursor, NodeKind::Always(judge), Vec::new())
    }

    /// `never SOURCE CHECK [for HOLD]`.
    pub fn never(&self, line: usize, source: Source, check: Check, hold: Option<Written>) -> Node {
        let (cursor, judge) = self.judge(line, "never", source, check, hold);
        self.node(line, cursor, NodeKind::Never(judge), Vec::new())
    }

    fn judge(
        &self,
        line: usize,
        keyword: &str,
        source: Source,
        check: Check,
        hold: Option<Written>,
    ) -> (Cursor<'a>, Judge) {
        let mut cursor = self.cursor(line);
        cursor.take(keyword);
        let condition = cursor.condition(source, check);
        let hold = hold.map(|hold| {
            cursor.take_alone("for");
            cursor.value(&hold)
        });
        (
            cursor,
            Judge {
                condition,
                hold,
                at_end: None,
            },
        )
    }

    /// `wait DURATION`.
    pub fn wait(&self, line: usize, duration: Written) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("wait");
        let duration = cursor.value(&duration);
        self.node(line, cursor, NodeKind::Wait(duration), Vec::new())
    }

    /// `wait until SOURCE CHECK timeout DURATION`.
    pub fn wait_until(&self, line: usize, source: Source, check: Check, timeout: Written) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("wait");
        cursor.take("until");
        let condition = cursor.condition(source, check);
        cursor.take_alone("timeout");
        let timeout = cursor.value(&timeout);
        let kind = NodeKind::WaitUntil { condition, timeout };
        self.node(line, cursor, kind, Vec::new())
    }

    /// `let NAME = SOURCE`.
    pub fn let_line(&self, line: usize, name: &str, source: Source) -> Node {
        let mut cursor = self.cursor(line);
        cursor.take("let");
        let name = cursor.name(name);
        cursor.take_alone("=");
        let source = cursor.operand(source);
        let kind = NodeKind::Let { name, source };
        self.node(line, cursor, kind, Vec::new())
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
    /// or by the end. For keywords inside a line, operators and `..`.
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
        let value = fixture_name("ScriptBuilder", text);
        let range = self.take_here(text);
        Spanned { value, range }
    }

    fn names(&mut self, texts: &[&str]) -> Vec<Spanned<Name>> {
        if texts.is_empty() {
            panic!(
                "{}: {}: a list of names has one name or more",
                self.fixture, self.place
            );
        }
        texts.iter().map(|text| self.name(text)).collect()
    }

    fn type_name(&mut self, text: &str) -> Spanned<TypeName> {
        let Some(value) = TypeName::new(text) else {
            panic!(
                "{}: {}: `{text}` is not a type name",
                self.fixture, self.place
            );
        };
        let range = self.take(text);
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
        if let WrittenExpr::Toleranced(center, tolerance) = &written.expr {
            let center = self.value(center);
            self.take_alone("+-");
            let tolerance = self.value(tolerance);
            let range = ByteRange {
                start: center.range.start,
                end: tolerance.range.end,
            };
            let value = ValueExpr::Toleranced {
                center: Box::new(center),
                tolerance: Box::new(tolerance),
            };
            return Spanned { value, range };
        }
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
            WrittenExpr::Word => ValueExpr::Word(fixture_name("ScriptBuilder", &written.text)),
            WrittenExpr::Integer { value, radix } => ValueExpr::Integer {
                value: *value,
                radix: *radix,
            },
            WrittenExpr::Text(value) => ValueExpr::Text(value.clone()),
            WrittenExpr::Raw(value) => ValueExpr::Raw(value.clone()),
            WrittenExpr::Bytes(value) => ValueExpr::Bytes(value.clone()),
            WrittenExpr::Reference(reference) => ValueExpr::Reference(reference.clone()),
            WrittenExpr::Toleranced(..) => {
                panic!(
                    "{}: {}: a tolerance inside a tolerance",
                    self.fixture, self.place
                )
            }
        };
        Spanned { value, range }
    }

    /// Values separated by `,`: the comma stands right after a value or after spaces.
    fn values(&mut self, values: &[Written]) -> Vec<Spanned<ValueExpr>> {
        let mut read = Vec::new();
        for (index, value) in values.iter().enumerate() {
            if index > 0 {
                self.take(",");
            }
            read.push(self.value(value));
        }
        read
    }

    /// `NAME=value` arguments, the `=` joined or spaced.
    fn arguments(&mut self, args: Vec<(String, Written)>) -> Vec<Argument> {
        let mut arguments = Vec::new();
        for (name, written) in args {
            let name = self.name(&name);
            self.take("=");
            let value = self.value(&written);
            arguments.push(Argument { name, value });
        }
        arguments
    }

    fn call(
        &mut self,
        name: &str,
        primary: Option<&Written>,
        args: Vec<(String, Written)>,
    ) -> Call {
        self.take("call");
        let name = self.type_name(name);
        let primary = primary.map(|written| self.value(written));
        let args = self.arguments(args);
        Call {
            name,
            primary,
            args,
        }
    }

    /// The left side of a condition, or the source of a `let` line.
    fn operand(&mut self, source: Source) -> Operand {
        match source.kind {
            SourceKind::Bare(name) => Operand::Bare(self.name(&name)),
            SourceKind::Reading { names, args } => {
                let role = self.name(&names[0]);
                self.take_here(".");
                let reading = self.name_here(&names[1]);
                let field = names.get(2).map(|field| {
                    self.take_here(".");
                    self.name_here(field)
                });
                let args = self.arguments(args);
                Operand::Reading {
                    role,
                    reading,
                    field,
                    args,
                }
            }
            SourceKind::Call {
                name,
                primary,
                args,
            } => Operand::Call(self.call(&name, primary.as_ref(), args)),
            SourceKind::Reference {
                written,
                name,
                field,
            } => {
                let range = self.take(&written);
                let value = Reference::Name {
                    name: fixture_name("ScriptBuilder", &name),
                    field: field.map(|field| fixture_name("ScriptBuilder", &field)),
                };
                Operand::Reference(Spanned { value, range })
            }
        }
    }

    fn condition(&mut self, source: Source, check: Check) -> Condition {
        self.skip_spaces();
        let start = self.at;
        let left = self.operand(source);
        let test = match check.kind {
            CheckKind::Compare(op, value) => {
                let range = self.take_alone(op.as_str());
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
            CheckKind::Occurs => ConditionTest::Occurs,
            CheckKind::Contains(value) => {
                self.take_alone("contains");
                ConditionTest::Contains(self.value(&value))
            }
            CheckKind::Matches(value) => {
                self.take_alone("matches");
                ConditionTest::Matches(self.value(&value))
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
