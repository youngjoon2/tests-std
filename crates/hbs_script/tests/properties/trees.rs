//! Section 29 (plan annex A 3.7 item 3, ACC-2.1): a generator of valid trees over the
//! productions of design 6.4, and a printer written here that shares no code with the parser.
//! The printer writes the text of a generated tree and, as it writes each token, the node the
//! parser must give for it, with the byte range of every part. `parse` of the text gives that
//! script and no finding.
//!
//! "Valid" is the grammar of sections 17 to 19 with the rules of section 19.3 kept: windows
//! only under an action, `call` or `start`, judging lines that need a window only inside one, a
//! hold only on `expect` in a window, a body in every `step`, `repeat` and `for each`, no `step`
//! inside a `step`, the sections in their order, distinct titles and ids.
//!
//! The generator is plain recursive code driven by rolls that proptest draws: a strategy
//! nested as deep as the tree would overflow the stack of a test thread.

use hbs_schema::{Decimal, Name, Spanned, TypeName};
use hbs_script::{
    Action, Argument, Call, CompareOp, Condition, ConditionTest, Judge, Node, NodeKind, OnFail,
    Operand, Param, ParamType, Radix, Reference, Script, Start, Uses, ValueExpr, WatchMode, Within,
    parse,
};
use hbs_text::fixtures::document_lf;
use hbs_text::{ByteRange, TextDocument};
use proptest::prelude::*;

/// The rolls the generator decides by. Past the last roll every roll is 0: the first choice,
/// the fewest lines.
struct Dice<'a> {
    rolls: &'a [u32],
    at: usize,
}

impl Dice<'_> {
    /// A number below `count`.
    fn roll(&mut self, count: usize) -> usize {
        let roll = self.rolls.get(self.at).copied().unwrap_or(0);
        self.at += 1;
        usize::try_from(roll).unwrap_or(0) % count.max(1)
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.roll(items.len())]
    }

    /// True once in `times`.
    fn once_in(&mut self, times: usize) -> bool {
        self.roll(times) == 0
    }

    /// A count from `least` to `most`.
    fn count(&mut self, least: usize, most: usize) -> usize {
        least + self.roll(most - least + 1)
    }
}

// Values, as written and as read.

/// A number as written, its mantissa and scale.
type Num = (&'static str, i128, u8);

const NUMBERS: &[Num] = &[
    ("12", 12, 0),
    ("0", 0, 0),
    ("-0.5", -5, 1),
    ("+3", 3, 0),
    ("12_000", 12_000, 0),
    ("1.25", 125, 2),
    ("0.1", 1, 1),
];

const UNITS: &[&str] = &["V", "mA", "ms", "s", "kHz", "%", "degC"];

/// Names that are no keyword of any place a value stands.
const WORDS: &[&str] = &["on", "off", "fast", "true", "level_2", "Idle"];

const INTEGERS: &[(&str, i128, Radix)] = &[
    ("0x1F", 31, Radix::Hex),
    ("0xCAFE_0001", 0xCAFE_0001, Radix::Hex),
    ("0b101", 5, Radix::Binary),
    ("0b1_0", 2, Radix::Binary),
];

const TEXTS: &[(&str, &str)] = &[
    ("\"BOOT OK\"", "BOOT OK"),
    ("\"a\\\"b\"", "a\"b"),
    ("\"\\x41\\n\"", "A\n"),
    ("\"\"", ""),
    ("\"x = y, z # w\"", "x = y, z # w"),
];

const RAWS: &[(&str, &str)] = &[
    ("'it''s'", "it's"),
    ("'C:\\path'", "C:\\path"),
    ("'a b'", "a b"),
];

const BYTES: &[(&str, &[u8])] = &[
    ("hex\"DE AD\"", &[0xDE, 0xAD]),
    ("hex\"0D0A\"", &[0x0D, 0x0A]),
    ("hex\"\"", &[]),
];

/// A reference as written, its names, and whether it is a path of the DUT.
const REFERENCES: &[(&str, &[&str], bool)] = &[
    ("$x", &["x"], false),
    ("$limit.max", &["limit", "max"], false),
    ("$dut.var.boot", &["var", "boot"], true),
    ("$dut.rail", &["rail"], true),
];

#[derive(Clone, Debug)]
enum GValue {
    Number(Num),
    Quantity {
        number: Num,
        unit: &'static str,
        spaced: bool,
    },
    Word(&'static str),
    Integer(&'static str, i128, Radix),
    Text(&'static str, &'static str),
    Raw(&'static str, &'static str),
    Bytes(&'static str, &'static [u8]),
    Reference(&'static str, &'static [&'static str], bool),
    Tolerance(Box<GValue>, Box<GValue>),
}

fn simple_value(dice: &mut Dice) -> GValue {
    match dice.roll(11) {
        0 | 1 => GValue::Number(dice.pick(NUMBERS)),
        2..=4 => GValue::Quantity {
            number: dice.pick(NUMBERS),
            unit: dice.pick(UNITS),
            spaced: dice.once_in(2),
        },
        5 | 6 => GValue::Word(dice.pick(WORDS)),
        7 => {
            let (text, value, radix) = dice.pick(INTEGERS);
            GValue::Integer(text, value, radix)
        }
        8 => {
            let (text, value) = dice.pick(TEXTS);
            GValue::Text(text, value)
        }
        9 => match dice.roll(2) {
            0 => {
                let (text, value) = dice.pick(RAWS);
                GValue::Raw(text, value)
            }
            _ => {
                let (text, value) = dice.pick(BYTES);
                GValue::Bytes(text, value)
            }
        },
        _ => {
            let (text, names, dut) = dice.pick(REFERENCES);
            GValue::Reference(text, names, dut)
        }
    }
}

fn value(dice: &mut Dice) -> GValue {
    if dice.once_in(6) {
        let center = simple_value(dice);
        let tolerance = simple_value(dice);
        return GValue::Tolerance(Box::new(center), Box::new(tolerance));
    }
    simple_value(dice)
}

fn values(dice: &mut Dice, least: usize, most: usize) -> Vec<GValue> {
    (0..dice.count(least, most)).map(|_| value(dice)).collect()
}

// Conditions.

const ROLES: &[&str] = &["main", "bus", "probe", "on", "for"];
const MEMBERS: &[&str] = &["voltage", "output", "frame", "read32", "line"];
const ARGUMENTS: &[&str] = &["rate", "limit", "id", "x", "mask"];
const QNAMES: &[&str] = &["power_up", "dut.reset", "acme.adc_read"];
const BARE: &[&str] = &["output", "state", "ready"];

#[derive(Clone, Debug)]
enum GSource {
    Reading {
        names: Vec<&'static str>,
        args: Vec<(&'static str, GValue, bool)>,
    },
    Bare(&'static str),
    Call {
        name: &'static str,
        primary: Option<GValue>,
        args: Vec<(&'static str, GValue, bool)>,
    },
    Reference(&'static str, &'static str, Option<&'static str>),
}

#[derive(Clone, Debug)]
enum GTest {
    Compare(CompareOp, GValue),
    InRange(GValue, GValue),
    Contains(GValue),
    Matches(GValue),
    Occurs,
}

const OPS: &[CompareOp] = &[
    CompareOp::Eq,
    CompareOp::Ne,
    CompareOp::Lt,
    CompareOp::Le,
    CompareOp::Gt,
    CompareOp::Ge,
];

/// Arguments `NAME=value`, the `=` joined or spaced.
fn arguments(dice: &mut Dice, most: usize) -> Vec<(&'static str, GValue, bool)> {
    (0..dice.count(0, most))
        .map(|_| (dice.pick(ARGUMENTS), value(dice), dice.once_in(2)))
        .collect()
}

fn maybe_value(dice: &mut Dice) -> Option<GValue> {
    dice.once_in(2).then(|| value(dice))
}

fn source(dice: &mut Dice) -> GSource {
    match dice.roll(7) {
        0..=3 => {
            let mut names = vec![dice.pick(ROLES), dice.pick(MEMBERS)];
            if dice.once_in(3) {
                names.push(dice.pick(MEMBERS));
            }
            GSource::Reading {
                names,
                args: arguments(dice, 2),
            }
        }
        4 => GSource::Bare(dice.pick(BARE)),
        5 => GSource::Call {
            name: dice.pick(QNAMES),
            primary: maybe_value(dice),
            args: arguments(dice, 1),
        },
        _ => match dice.roll(2) {
            0 => GSource::Reference("$v", "v", None),
            _ => GSource::Reference("$limit.max", "limit", Some("max")),
        },
    }
}

fn test(dice: &mut Dice) -> GTest {
    match dice.roll(9) {
        0..=3 => GTest::Compare(dice.pick(OPS), value(dice)),
        4 | 5 => GTest::InRange(value(dice), value(dice)),
        6 => GTest::Contains(value(dice)),
        7 => GTest::Matches(value(dice)),
        _ => GTest::Occurs,
    }
}

fn condition(dice: &mut Dice) -> (GSource, GTest) {
    (source(dice), test(dice))
}

// Lines.

#[derive(Clone, Debug)]
enum GParamType {
    Word(&'static str),
    Dotted(&'static str),
    Enumeration(Vec<&'static str>),
}

#[derive(Clone, Debug)]
enum GLine {
    Version,
    Uses(&'static str, &'static str, Vec<&'static str>),
    Import(&'static str, &'static str),
    Group(&'static str, Vec<GLine>),
    Param {
        name: &'static str,
        type_word: GParamType,
        range: Option<(GValue, GValue)>,
        default: Option<GValue>,
        about: Option<&'static str>,
    },
    Test(&'static str, Vec<GLine>),
    About(&'static str),
    Id,
    Names(&'static str, Vec<&'static str>),
    OnFail(OnFail),
    Watch(WatchMode, (GSource, GTest)),
    Setup(Vec<GLine>),
    Teardown(Vec<GLine>),
    Step(Option<&'static str>, Vec<GLine>),
    Action {
        role: &'static str,
        vendor: Option<&'static str>,
        verb: &'static str,
        primary: Option<GValue>,
        args: Vec<(&'static str, GValue, bool)>,
        children: Vec<GLine>,
    },
    Call {
        name: &'static str,
        primary: Option<GValue>,
        args: Vec<(&'static str, GValue, bool)>,
        children: Vec<GLine>,
    },
    Start {
        role: &'static str,
        member: &'static str,
        primary: Option<GValue>,
        args: Vec<(&'static str, GValue, bool)>,
        handle: &'static str,
        children: Vec<GLine>,
    },
    Handle(&'static str, &'static str),
    Within {
        delay: Option<GValue>,
        length: GValue,
        full: bool,
        children: Vec<GLine>,
    },
    Wait(GValue),
    WaitUntil((GSource, GTest), GValue),
    Expect((GSource, GTest), Option<GValue>),
    Always((GSource, GTest)),
    Never((GSource, GTest)),
    Let(&'static str, GSource),
    Repeat(GValue, Vec<GLine>),
    ForEach(&'static str, Vec<GValue>, Vec<GLine>),
    In(Vec<GValue>),
    ArgumentLine(Vec<(&'static str, GValue, bool)>),
}

const TITLES: &[&str] = &["Boot", "Power on # 1", "전원 확인", "a  b"];
const HANDLES: &[&str] = &["trace", "log"];
const VARIABLES: &[&str] = &["v", "level"];
const GROUPS: &[&str] = &["soak", "power_cycle"];

/// The judging lines and `let` lines of a window: one or more.
fn window_lines(dice: &mut Dice) -> Vec<GLine> {
    (0..dice.count(1, 2))
        .map(|_| match dice.roll(6) {
            0..=2 => GLine::Expect(condition(dice), maybe_value(dice)),
            3 => GLine::Always(condition(dice)),
            4 => GLine::Never(condition(dice)),
            _ => GLine::Let(dice.pick(VARIABLES), source(dice)),
        })
        .collect()
}

fn window(dice: &mut Dice) -> GLine {
    GLine::Within {
        delay: maybe_value(dice),
        length: value(dice),
        full: dice.once_in(2),
        children: window_lines(dice),
    }
}

/// The lines under an action, `call` or `start` line: argument lines, then windows.
fn under_a_send(dice: &mut Dice) -> Vec<GLine> {
    let mut lines: Vec<GLine> = (0..dice.count(0, 1))
        .map(|_| {
            let mut args = arguments(dice, 2);
            if args.is_empty() {
                args.push((dice.pick(ARGUMENTS), value(dice), false));
            }
            GLine::ArgumentLine(args)
        })
        .collect();
    lines.extend((0..dice.count(0, 1)).map(|_| window(dice)));
    lines
}

/// An item line that is not a loop (section 19.1): what a `setup` and a `teardown` hold.
fn item(dice: &mut Dice) -> GLine {
    match dice.roll(11) {
        0..=3 => GLine::Action {
            role: dice.pick(ROLES),
            vendor: dice.once_in(4).then_some("acme"),
            verb: dice.pick(MEMBERS),
            primary: maybe_value(dice),
            args: arguments(dice, 2),
            children: under_a_send(dice),
        },
        4 => GLine::Call {
            name: dice.pick(QNAMES),
            primary: maybe_value(dice),
            args: arguments(dice, 2),
            children: under_a_send(dice),
        },
        5 => GLine::Start {
            role: dice.pick(ROLES),
            member: dice.pick(MEMBERS),
            primary: maybe_value(dice),
            args: arguments(dice, 1),
            handle: dice.pick(HANDLES),
            children: under_a_send(dice),
        },
        6 => GLine::Handle(dice.pick(&["stop", "attach"]), dice.pick(HANDLES)),
        7 => GLine::Wait(value(dice)),
        8 => GLine::WaitUntil(condition(dice), value(dice)),
        9 => GLine::Expect(condition(dice), None),
        _ => GLine::Let(dice.pick(VARIABLES), source(dice)),
    }
}

/// The body lines of a test, a group, a `step`, a `repeat` or a `for each`: items, loops and,
/// outside a step, steps. `depth` bounds the nesting.
fn body(dice: &mut Dice, depth: u32, in_step: bool, least: usize) -> Vec<GLine> {
    (0..dice.count(least, 2))
        .map(|_| {
            if depth == 0 {
                return item(dice);
            }
            match dice.roll(8) {
                0..=4 => item(dice),
                5 => GLine::Repeat(value(dice), body(dice, depth - 1, in_step, 1)),
                6 => {
                    let variable = dice.pick(VARIABLES);
                    let listed = values(dice, 0, 2);
                    let mut children: Vec<GLine> = (0..dice.count(0, 1))
                        .map(|_| GLine::In(values(dice, 1, 2)))
                        .collect();
                    children.extend(body(dice, depth - 1, in_step, 1));
                    GLine::ForEach(variable, listed, children)
                }
                _ if in_step => item(dice),
                _ => {
                    let title = dice.once_in(2).then(|| dice.pick(TITLES));
                    GLine::Step(title, body(dice, depth - 1, true, 1))
                }
            }
        })
        .collect()
}

/// The items of a `setup` or a `teardown`.
fn section(dice: &mut Dice) -> Vec<GLine> {
    (0..dice.count(0, 2)).map(|_| item(dice)).collect()
}

fn test_line(dice: &mut Dice) -> GLine {
    let mut children = Vec::new();
    if dice.once_in(2) {
        children.push(GLine::About(dice.pick(TITLES)));
    }
    if dice.once_in(2) {
        children.push(GLine::Id);
    }
    for _ in 0..dice.count(0, 1) {
        let keyword = dice.pick(&["tags", "duts", "needs"]);
        let names = (0..dice.count(1, 2))
            .map(|_| dice.pick(&["smoke", "ecu_a", "sleep_mode"]))
            .collect();
        children.push(GLine::Names(keyword, names));
    }
    if dice.once_in(3) {
        children.push(GLine::OnFail(dice.pick(&[OnFail::Stop, OnFail::Continue])));
    }
    if dice.once_in(3) {
        let mode = dice.pick(&[WatchMode::Always, WatchMode::Never]);
        children.push(GLine::Watch(mode, condition(dice)));
    }
    if dice.once_in(2) {
        children.push(GLine::Setup(section(dice)));
    }
    children.extend(body(dice, 2, false, 0));
    if dice.once_in(2) {
        children.push(GLine::Teardown(section(dice)));
    }
    GLine::Test(dice.pick(TITLES), children)
}

fn param_line(dice: &mut Dice) -> GLine {
    let type_word = match dice.roll(3) {
        0 => GParamType::Word(dice.pick(&["supply", "voltage", "int"])),
        1 => GParamType::Dotted("acme.chamber"),
        _ => GParamType::Enumeration(
            (0..dice.count(1, 2))
                .map(|_| dice.pick(&["fast", "slow", "off"]))
                .collect(),
        ),
    };
    GLine::Param {
        name: dice.pick(VARIABLES),
        type_word,
        range: dice.once_in(2).then(|| (value(dice), value(dice))),
        default: maybe_value(dice),
        about: dice.once_in(2).then(|| dice.pick(TITLES)),
    }
}

fn group_line(dice: &mut Dice) -> GLine {
    let mut children = Vec::new();
    if dice.once_in(2) {
        children.push(GLine::About(dice.pick(TITLES)));
    }
    children.extend((0..dice.count(0, 2)).map(|_| param_line(dice)));
    children.extend(body(dice, 1, false, 0));
    GLine::Group(dice.pick(GROUPS), children)
}

/// A whole file in the order of section 19.2.
fn file(dice: &mut Dice) -> Vec<GLine> {
    let mut lines = Vec::new();
    if dice.once_in(2) {
        lines.push(GLine::Version);
    }
    for _ in 0..dice.count(0, 2) {
        let line = if dice.once_in(4) {
            let (written, path) =
                dice.pick(&[("'lib.hbt'", "lib.hbt"), ("'it''s.hbt'", "it's.hbt")]);
            GLine::Import(written, path)
        } else {
            let needs = (0..dice.count(0, 1))
                .map(|_| dice.pick(&["protection", "bus_a"]))
                .collect();
            GLine::Uses(
                dice.pick(&["supply", "acme.chamber", "can"]),
                dice.pick(ROLES),
                needs,
            )
        };
        lines.push(line);
    }
    if dice.once_in(2) {
        lines.push(GLine::Setup(section(dice)));
    }
    if dice.once_in(2) {
        lines.push(GLine::Teardown(section(dice)));
    }
    for _ in 0..dice.count(0, 2) {
        let block = if dice.once_in(3) {
            group_line(dice)
        } else {
            test_line(dice)
        };
        lines.push(block);
    }
    lines
}

// The printer.

/// A node of the expected tree before the document gives its line ids: its line number.
struct Printed {
    number: usize,
    range: ByteRange,
    kind: NodeKind,
    children: Vec<Printed>,
}

struct Printer {
    text: String,
    line: usize,
    /// Counters that make every title and id of the file distinct.
    titles: usize,
    ids: usize,
    /// The ranges of the current line's first and last token.
    first: Option<usize>,
    last: usize,
    indented: bool,
    comments: bool,
    /// The next token stands right after the last one, without a space.
    glue: bool,
}

fn decimal(mantissa: i128, scale: u8) -> Decimal {
    Decimal::from_parts(mantissa, scale).unwrap_or_else(|| panic!("scale {scale}"))
}

fn name(text: &str) -> Name {
    Name::new(text).unwrap_or_else(|| panic!("`{text}` is not a name"))
}

impl Printer {
    /// Writes `token` right here and gives its range.
    fn here(&mut self, token: &str) -> ByteRange {
        let start = self.text.len();
        self.text.push_str(token);
        self.first.get_or_insert(start);
        self.last = self.text.len();
        ByteRange {
            start,
            end: self.text.len(),
        }
    }

    /// Writes a space, then `token`; no space right after a glued `=`.
    fn token(&mut self, token: &str) -> ByteRange {
        if self.first.is_some() && !std::mem::take(&mut self.glue) {
            self.text.push(' ');
        }
        self.here(token)
    }

    fn name(&mut self, text: &str) -> Spanned<Name> {
        let range = self.token(text);
        Spanned {
            value: name(text),
            range,
        }
    }

    fn value(&mut self, value: &GValue) -> Spanned<ValueExpr> {
        match value {
            GValue::Number((text, mantissa, scale)) => Spanned {
                range: self.token(text),
                value: ValueExpr::Number(decimal(*mantissa, *scale)),
            },
            GValue::Quantity {
                number: (text, mantissa, scale),
                unit,
                spaced,
            } => {
                let number_range = self.token(text);
                let unit_range = if *spaced {
                    self.token(unit)
                } else {
                    self.here(unit)
                };
                Spanned {
                    value: ValueExpr::Quantity {
                        number: decimal(*mantissa, *scale),
                        unit: Spanned {
                            value: (*unit).to_owned(),
                            range: unit_range,
                        },
                    },
                    range: ByteRange {
                        start: number_range.start,
                        end: unit_range.end,
                    },
                }
            }
            GValue::Word(word) => Spanned {
                range: self.token(word),
                value: ValueExpr::Word(name(word)),
            },
            GValue::Integer(text, value, radix) => Spanned {
                range: self.token(text),
                value: ValueExpr::Integer {
                    value: *value,
                    radix: *radix,
                },
            },
            GValue::Text(text, value) => Spanned {
                range: self.token(text),
                value: ValueExpr::Text((*value).to_owned()),
            },
            GValue::Raw(text, value) => Spanned {
                range: self.token(text),
                value: ValueExpr::Raw((*value).to_owned()),
            },
            GValue::Bytes(text, value) => Spanned {
                range: self.token(text),
                value: ValueExpr::Bytes(value.to_vec()),
            },
            GValue::Reference(text, names, dut) => {
                let reference = if *dut {
                    Reference::Dut {
                        path: names.iter().map(|part| name(part)).collect(),
                    }
                } else {
                    Reference::Name {
                        name: name(names[0]),
                        field: names.get(1).map(|field| name(field)),
                    }
                };
                Spanned {
                    range: self.token(text),
                    value: ValueExpr::Reference(reference),
                }
            }
            GValue::Tolerance(center, tolerance) => {
                let center = self.value(center);
                self.token("+-");
                let tolerance = self.value(tolerance);
                Spanned {
                    range: ByteRange {
                        start: center.range.start,
                        end: tolerance.range.end,
                    },
                    value: ValueExpr::Toleranced {
                        center: Box::new(center),
                        tolerance: Box::new(tolerance),
                    },
                }
            }
        }
    }

    fn values(&mut self, values: &[GValue]) -> Vec<Spanned<ValueExpr>> {
        let mut read = Vec::new();
        for (index, value) in values.iter().enumerate() {
            if index > 0 {
                // `,` joined to the value before it, then a space (or none: it is a piece of
                // its own either way).
                if index.is_multiple_of(2) {
                    self.here(",");
                } else {
                    self.token(",");
                }
            }
            read.push(self.value(value));
        }
        read
    }

    fn arguments(&mut self, args: &[(&'static str, GValue, bool)]) -> Vec<Argument> {
        args.iter()
            .map(|(argument, value, spaced)| {
                let name = self.name(argument);
                if *spaced {
                    self.token("=");
                } else {
                    self.here("=");
                    self.glue = true;
                }
                let value = self.value(value);
                Argument { name, value }
            })
            .collect()
    }

    fn type_name(&mut self, text: &str) -> Spanned<TypeName> {
        let range = self.token(text);
        Spanned {
            value: TypeName::new(text).unwrap_or_else(|| panic!("`{text}` is no type name")),
            range,
        }
    }

    fn source(&mut self, source: &GSource) -> Operand {
        match source {
            GSource::Reading { names, args } => {
                let role = self.name(names[0]);
                self.here(".");
                let reading = {
                    let range = self.here(names[1]);
                    Spanned {
                        value: name(names[1]),
                        range,
                    }
                };
                let field = names.get(2).map(|field| {
                    self.here(".");
                    let range = self.here(field);
                    Spanned {
                        value: name(field),
                        range,
                    }
                });
                let args = self.arguments(args);
                Operand::Reading {
                    role,
                    reading,
                    field,
                    args,
                }
            }
            GSource::Bare(bare) => Operand::Bare(self.name(bare)),
            GSource::Call {
                name: called,
                primary,
                args,
            } => {
                self.token("call");
                let name = self.type_name(called);
                let primary = primary.as_ref().map(|value| self.value(value));
                let args = self.arguments(args);
                Operand::Call(Call {
                    name,
                    primary,
                    args,
                })
            }
            GSource::Reference(written, reference, field) => {
                let range = self.token(written);
                Operand::Reference(Spanned {
                    value: Reference::Name {
                        name: name(reference),
                        field: field.map(name),
                    },
                    range,
                })
            }
        }
    }

    fn condition(&mut self, (source, test): &(GSource, GTest)) -> Condition {
        let start = self.text.len() + usize::from(self.first.is_some());
        let left = self.source(source);
        let test = match test {
            GTest::Compare(op, value) => {
                let range = self.token(op.as_str());
                ConditionTest::Compare {
                    op: Spanned { value: *op, range },
                    value: self.value(value),
                }
            }
            GTest::InRange(low, high) => {
                self.token("in");
                let low = self.value(low);
                self.token("..");
                let high = self.value(high);
                ConditionTest::InRange { low, high }
            }
            GTest::Contains(value) => {
                self.token("contains");
                ConditionTest::Contains(self.value(value))
            }
            GTest::Matches(value) => {
                self.token("matches");
                ConditionTest::Matches(self.value(value))
            }
            GTest::Occurs => ConditionTest::Occurs,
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

    /// Starts a line at `depth`.
    fn open(&mut self, depth: usize) {
        self.text.push_str(&"  ".repeat(depth));
        self.indented |= depth > 0;
        self.first = None;
    }

    /// Ends a line; with `comments`, every third line that is not a title line gets a
    /// trailing comment, and a blank line or a comment line at the start of a line follows now
    /// and then. A title runs to the end of its line, and a line that starts with a title
    /// keyword has no comment: a `step` without a title would take it as its title.
    fn close(&mut self, title: bool, title_keyword: bool) -> ByteRange {
        let range = ByteRange {
            start: self.first.unwrap_or(self.text.len()),
            end: if title { self.text.len() } else { self.last },
        };
        if self.comments && !title_keyword && self.line.is_multiple_of(3) {
            self.text.push_str("  # note");
        }
        self.text.push('\n');
        self.line += 1;
        if self.comments && self.line.is_multiple_of(4) {
            self.text.push_str(if self.line.is_multiple_of(8) {
                "\n"
            } else {
                "# between\n"
            });
            self.line += 1;
        }
        range
    }

    fn title(&mut self, base: &str) -> String {
        self.titles += 1;
        format!("{base} {}", self.titles)
    }

    fn line(&mut self, line: &GLine, depth: usize) -> Printed {
        self.open(depth);
        let number = self.line;
        let mut title_line = false;
        let mut children: &[GLine] = &[];
        let kind = match line {
            GLine::Version => {
                self.token("hbt");
                NodeKind::Version(Spanned {
                    value: 1,
                    range: self.token("1"),
                })
            }
            GLine::Uses(type_name, role, needs) => {
                self.token("uses");
                let type_name = self.type_name(type_name);
                let role = self.name(role);
                let needs = if needs.is_empty() {
                    Vec::new()
                } else {
                    self.token("needs");
                    needs.iter().map(|group| self.name(group)).collect()
                };
                NodeKind::Uses(Uses {
                    type_name,
                    role,
                    needs,
                })
            }
            GLine::Import(written, path) => {
                self.token("import");
                NodeKind::Import(Spanned {
                    value: (*path).to_owned(),
                    range: self.token(written),
                })
            }
            GLine::Group(group, lines) => {
                self.token("group");
                children = lines;
                NodeKind::Group(self.name(group))
            }
            GLine::Param {
                name: param,
                type_word,
                range,
                default,
                about: _,
            } => {
                self.token("param");
                let name = self.name(param);
                let (written, value) = match type_word {
                    GParamType::Word(word) => {
                        ((*word).to_owned(), ParamType::Word(self::name(word)))
                    }
                    GParamType::Dotted(dotted) => (
                        (*dotted).to_owned(),
                        ParamType::TypeName(
                            TypeName::new(dotted).unwrap_or_else(|| panic!("{dotted}")),
                        ),
                    ),
                    GParamType::Enumeration(words) => (
                        format!("({})", words.join("|")),
                        ParamType::Enumeration(words.iter().map(|word| self::name(word)).collect()),
                    ),
                };
                let type_range = self.token(&written);
                let range = range.as_ref().map(|(low, high)| {
                    self.token("in");
                    let low = self.value(low);
                    self.token("..");
                    (low, self.value(high))
                });
                let default = default.as_ref().map(|value| {
                    self.token("=");
                    self.value(value)
                });
                NodeKind::Param(Param {
                    name,
                    type_word: Spanned {
                        value,
                        range: type_range,
                    },
                    range,
                    default,
                })
            }
            GLine::Test(base, lines) => {
                self.token("test");
                let title = self.title(base);
                let range = self.token(&title);
                title_line = true;
                children = lines;
                NodeKind::Test(Spanned {
                    value: title,
                    range,
                })
            }
            GLine::About(base) => {
                self.token("about");
                let text = self.title(base);
                let range = self.token(&text);
                title_line = true;
                NodeKind::About(Spanned { value: text, range })
            }
            GLine::Id => {
                self.token("id");
                self.ids += 1;
                let id = format!("id_{}", self.ids);
                NodeKind::Id(self.name(&id))
            }
            GLine::Names(keyword, names) => {
                self.token(keyword);
                let names: Vec<Spanned<Name>> =
                    names.iter().map(|listed| self.name(listed)).collect();
                match *keyword {
                    "tags" => NodeKind::Tags(names),
                    "duts" => NodeKind::Duts(names),
                    _ => NodeKind::Needs(names),
                }
            }
            GLine::OnFail(what) => {
                self.token("on");
                self.token("fail");
                let word = match what {
                    OnFail::Stop => "stop",
                    OnFail::Continue => "continue",
                };
                NodeKind::OnFail(Spanned {
                    value: *what,
                    range: self.token(word),
                })
            }
            GLine::Watch(mode, condition) => {
                self.token("watch");
                let word = match mode {
                    WatchMode::Always => "always",
                    WatchMode::Never => "never",
                };
                let mode = Spanned {
                    value: *mode,
                    range: self.token(word),
                };
                NodeKind::Watch {
                    mode,
                    condition: self.condition(condition),
                }
            }
            GLine::Setup(lines) => {
                self.token("setup");
                children = lines;
                NodeKind::Setup
            }
            GLine::Teardown(lines) => {
                self.token("teardown");
                children = lines;
                NodeKind::Teardown
            }
            GLine::Step(base, lines) => {
                self.token("step");
                children = lines;
                let title = base.map(|base| {
                    let title = self.title(base);
                    let range = self.token(&title);
                    Spanned {
                        value: title,
                        range,
                    }
                });
                title_line = title.is_some();
                NodeKind::Step(title)
            }
            GLine::Action {
                role,
                vendor,
                verb,
                primary,
                args,
                children: lines,
            } => {
                let role = self.name(role);
                let vendor = vendor.map(|vendor| {
                    self.here(".");
                    let range = self.here(vendor);
                    Spanned {
                        value: name(vendor),
                        range,
                    }
                });
                self.here(".");
                let verb = Spanned {
                    range: self.here(verb),
                    value: name(verb),
                };
                let primary = primary.as_ref().map(|value| self.value(value));
                let args = self.arguments(args);
                children = lines;
                NodeKind::Action(Action {
                    role,
                    vendor,
                    verb,
                    primary,
                    args,
                })
            }
            GLine::Call {
                name: called,
                primary,
                args,
                children: lines,
            } => {
                self.token("call");
                let name = self.type_name(called);
                let primary = primary.as_ref().map(|value| self.value(value));
                let args = self.arguments(args);
                children = lines;
                NodeKind::Call(Call {
                    name,
                    primary,
                    args,
                })
            }
            GLine::Start {
                role,
                member,
                primary,
                args,
                handle,
                children: lines,
            } => {
                self.token("start");
                let role = self.name(role);
                self.here(".");
                let member = Spanned {
                    range: self.here(member),
                    value: name(member),
                };
                let primary = primary.as_ref().map(|value| self.value(value));
                let args = self.arguments(args);
                self.token("as");
                let handle = self.name(handle);
                children = lines;
                NodeKind::Start(Start {
                    role,
                    member,
                    primary,
                    args,
                    handle,
                })
            }
            GLine::Handle(keyword, handle) => {
                self.token(keyword);
                let handle = self.name(handle);
                if *keyword == "stop" {
                    NodeKind::Stop(handle)
                } else {
                    NodeKind::Attach(handle)
                }
            }
            GLine::Within {
                delay,
                length,
                full,
                children: lines,
            } => {
                self.token("within");
                let delay = delay.as_ref().map(|value| {
                    let delay = self.value(value);
                    self.token("..");
                    delay
                });
                let length = self.value(length);
                let full = full.then(|| self.token("full"));
                children = lines;
                NodeKind::Within(Within {
                    delay,
                    length,
                    full,
                })
            }
            GLine::Wait(value) => {
                self.token("wait");
                NodeKind::Wait(self.value(value))
            }
            GLine::WaitUntil(condition, timeout) => {
                self.token("wait");
                self.token("until");
                let condition = self.condition(condition);
                self.token("timeout");
                NodeKind::WaitUntil {
                    condition,
                    timeout: self.value(timeout),
                }
            }
            GLine::Expect(condition, hold) => {
                self.token("expect");
                let condition = self.condition(condition);
                let hold = hold.as_ref().map(|value| {
                    self.token("for");
                    self.value(value)
                });
                NodeKind::Expect(Judge { condition, hold })
            }
            GLine::Always(condition) => {
                self.token("always");
                NodeKind::Always(Judge {
                    condition: self.condition(condition),
                    hold: None,
                })
            }
            GLine::Never(condition) => {
                self.token("never");
                NodeKind::Never(Judge {
                    condition: self.condition(condition),
                    hold: None,
                })
            }
            GLine::Let(variable, source) => {
                self.token("let");
                let name = self.name(variable);
                self.token("=");
                NodeKind::Let {
                    name,
                    source: self.source(source),
                }
            }
            GLine::Repeat(count, lines) => {
                self.token("repeat");
                children = lines;
                NodeKind::Repeat(self.value(count))
            }
            GLine::ForEach(variable, values, lines) => {
                self.token("for");
                self.token("each");
                let variable = self.name(variable);
                let values = if values.is_empty() {
                    Vec::new()
                } else {
                    self.token("in");
                    self.values(values)
                };
                children = lines;
                NodeKind::ForEach { variable, values }
            }
            GLine::In(values) => {
                self.token("in");
                NodeKind::In(self.values(values))
            }
            GLine::ArgumentLine(args) => NodeKind::ArgumentLine(self.arguments(args)),
        };
        let title_keyword = matches!(line, GLine::Test(..) | GLine::About(_) | GLine::Step(..));
        let range = self.close(title_line, title_keyword);
        let mut printed: Vec<Printed> = Vec::new();
        if let GLine::Param {
            about: Some(about), ..
        } = line
        {
            printed.push(self.line(&GLine::About(about), depth + 1));
        }
        for child in children {
            printed.push(self.line(child, depth + 1));
        }
        Printed {
            number,
            range,
            kind,
            children: printed,
        }
    }
}

/// The text of a generated file and the script `parse` must give for it.
fn print(lines: &[GLine], comments: bool) -> (String, impl Fn(&TextDocument) -> Script) {
    let mut printer = Printer {
        text: String::new(),
        line: 1,
        titles: 0,
        ids: 0,
        first: None,
        last: 0,
        indented: false,
        comments,
        glue: false,
    };
    let printed: Vec<Printed> = lines.iter().map(|line| printer.line(line, 0)).collect();
    let unit = printer.indented.then_some(2);
    let text = printer.text;
    let expected = move |document: &TextDocument| {
        fn node(document: &TextDocument, printed: &Printed) -> Node {
            Node {
                line: document.lines()[printed.number - 1].id,
                range: printed.range,
                kind: printed.kind.clone(),
                children: printed
                    .children
                    .iter()
                    .map(|child| node(document, child))
                    .collect(),
            }
        }
        Script {
            nodes: printed.iter().map(|line| node(document, line)).collect(),
            diagnostics: Vec::new(),
            indent_unit: unit,
        }
    };
    (text, expected)
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, cases: 256, ..ProptestConfig::default() })]

    #[test]
    fn a_generated_valid_tree_reads_back_as_itself_without_a_finding(
        rolls in proptest::collection::vec(any::<u32>(), 0..400),
        comments in any::<bool>(),
    ) {
        let lines = file(&mut Dice { rolls: &rolls, at: 0 });
        let (text, expected) = print(&lines, comments);
        let document = document_lf(&text);
        let script = parse(&document);
        prop_assert!(script.diagnostics.is_empty(), "{}
{:?}", text, script.diagnostics);
        prop_assert_eq!(script, expected(&document), "{}", text);
    }
}

/// The generator reaches every typed line form of section 18.2 and every value form of
/// section 17: rolls of a fixed sequence for two hundred files, each read back as itself.
#[test]
fn the_generator_writes_every_line_form_and_every_value_form() {
    fn kinds(nodes: &[Node], into: &mut Vec<String>) {
        for node in nodes {
            let label = format!("{:?}", node.kind);
            let head = label
                .split(|letter: char| !letter.is_ascii_alphanumeric())
                .next()
                .unwrap_or_default()
                .to_owned();
            into.push(head);
            kinds(&node.children, into);
        }
    }
    let mut seen = Vec::new();
    let mut texts = String::new();
    let mut state: u64 = 0x2545_F491_4F6C_DD1D;
    for _ in 0..200 {
        let rolls: Vec<u32> = (0..400)
            .map(|_| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                u32::try_from(state >> 33).unwrap_or(0)
            })
            .collect();
        let lines = file(&mut Dice {
            rolls: &rolls,
            at: 0,
        });
        let (text, expected) = print(&lines, true);
        let document = document_lf(&text);
        let script = parse(&document);
        assert_eq!(script, expected(&document), "{text}");
        kinds(&script.nodes, &mut seen);
        texts.push_str(&text);
    }
    for kind in [
        "Version",
        "Uses",
        "Import",
        "Group",
        "Param",
        "Test",
        "About",
        "Id",
        "Tags",
        "Duts",
        "Needs",
        "OnFail",
        "Watch",
        "Setup",
        "Teardown",
        "Step",
        "Action",
        "Call",
        "Start",
        "Stop",
        "Attach",
        "Within",
        "Wait",
        "WaitUntil",
        "Expect",
        "Always",
        "Never",
        "Let",
        "Repeat",
        "ForEach",
        "In",
        "ArgumentLine",
    ] {
        assert!(
            seen.iter().any(|head| head == kind),
            "no {kind} was written"
        );
    }
    for form in [
        "0x",
        "0b",
        "_",
        "\"",
        "'",
        "hex\"",
        "$dut.",
        "+-",
        " in ",
        " .. ",
        " contains ",
        " matches ",
        "call ",
        " for ",
        " timeout ",
        " full",
        " as ",
        "acme.",
        "(",
    ] {
        assert!(texts.contains(form), "no `{form}` was written");
    }
}
