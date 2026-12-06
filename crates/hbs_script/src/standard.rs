//! The standard form of design 6.3 (`hbs_script.md` 25): two spaces per level, one space
//! between code tokens, argument values joined to their names with their units attached, every
//! other quantity with one space before its unit. Titles, comments, the space run before a
//! trailing comment, blank lines, quoted text, the spelling of numbers, the byte order mark and
//! the line endings stay as they are.

use hbs_schema::{Layer, Severity, Spanned};
use hbs_text::{ByteRange, Patch, TextDocument};

use crate::condition::{Condition, ConditionTest, Operand, SOURCE_PLACE, TEST_WORDS, UNTIL_WORDS};
use crate::form::{ARGUMENTS, FULL, HOLD, START_ARGUMENTS};
use crate::lines::{Shape, entries, indentation, shape};
use crate::node::{Argument, Call, Node, NodeKind, Script, ValueExpr};
use crate::scan::{Pieces, Scan};
use crate::value::{self, Place};

/// Why a document was not put into the standard form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatRefusal {
    /// The script has an error of layer `syntax` or `structure`. Nothing is changed.
    HasErrors,
}

/// The patches that put the document into the standard form of design 6.3
/// (`hbs_script.md` 25).
///
/// `script` is the script of `document`. A script with an error of layer `syntax` or
/// `structure`, or with a line the parser could not read, is refused whole; a warning is not
/// an error. The patches rewrite the indentation of the lines and the code of the node lines
/// and nothing else, in document order, one patch per changed part; a document already in the
/// standard form gives none. A quantity keeps the spacing it is written with where the
/// standard spelling would read as another value (`limit=0 x1` is not `0x1`, `within 3full`
/// is not `3 full`). A node whose line is not the next node line of the document is left as it
/// is.
pub fn format(document: &TextDocument, script: &Script) -> Result<Vec<Patch>, FormatRefusal> {
    let refused = script.diagnostics.iter().any(|diagnostic| {
        diagnostic.severity == Severity::Error
            && matches!(diagnostic.layer, Layer::Syntax | Layer::Structure)
    });
    let all = entries(script, document);
    if refused
        || all
            .iter()
            .any(|entry| matches!(entry.node.kind, NodeKind::Broken | NodeKind::Uninterpreted))
    {
        return Err(FormatRefusal::HasErrors);
    }
    let source = document.as_str();
    let unit = script.indent_unit;
    let mut next = all.iter().peekable();
    let mut patches = Vec::new();
    for line in document.lines() {
        let head = indentation(document, line);
        let width = head.end - head.start;
        let spaces_only = source[head.start..head.end]
            .bytes()
            .all(|byte| byte == b' ');
        match shape(document, line) {
            Shape::Blank => {}
            Shape::Comment => {
                // A comment line at a multiple of the file's unit goes to its level.
                if let Some(unit) = unit.filter(|unit| *unit > 0)
                    && spaces_only
                    && width.is_multiple_of(unit)
                {
                    reindent(&mut patches, head, width / unit * 2);
                }
            }
            Shape::Node => {
                let Some(entry) = next.next_if(|entry| entry.node.line == line.id) else {
                    continue;
                };
                let node = entry.node;
                if source.get(node.range.start..node.range.end).is_none()
                    || node.range.start < head.end
                    || line.content.end < node.range.end
                {
                    continue;
                }
                reindent(&mut patches, head, entry.depth * 2);
                if let Some(code) = standard_code(source, node)
                    && source[node.range.start..node.range.end] != code
                {
                    patches.push(Patch {
                        range: node.range,
                        text: code,
                    });
                }
            }
        }
    }
    Ok(patches)
}

/// A patch for the indentation `head` when it is not `width` spaces.
fn reindent(patches: &mut Vec<Patch>, head: ByteRange, width: usize) {
    if head.end - head.start != width {
        patches.push(Patch {
            range: head,
            text: " ".repeat(width),
        });
    }
}

/// Where a value stands, for the spacing of a quantity.
#[derive(Clone, Copy)]
enum At {
    /// A value of an argument list (an action, `call`, `start`, argument line or the source
    /// of a condition): the unit is attached.
    Argument(Place<'static>),
    /// Any other value: one space before the unit. The place is that of the value's line.
    Spaced(Place<'static>),
}

/// The standard code of a typed line: its node range written again.
fn standard_code(source: &str, node: &Node) -> Option<String> {
    let mut writer = Writer {
        source,
        out: String::new(),
        glued: false,
    };
    writer.node(&node.kind, node.range)?;
    Some(writer.out)
}

/// The places of the values of a condition's test (section 17.5, rule 3).
const PLAIN: Place<'static> = Place::PLAIN;
const TEST: Place<'static> = Place {
    keywords: &TEST_WORDS,
    arguments: false,
};
const UNTIL: Place<'static> = Place {
    keywords: &UNTIL_WORDS,
    arguments: false,
};

struct Writer<'s> {
    source: &'s str,
    out: String,
    /// The next word follows the text before it without a space (after the `=` of an
    /// argument).
    glued: bool,
}

impl Writer<'_> {
    /// The written text of a range of the line.
    fn text(&self, range: ByteRange) -> Option<&str> {
        self.source.get(range.start..range.end)
    }

    /// A word after one space: none at the start of the code, and none right after a glued
    /// `=`.
    fn word(&mut self, word: &str) {
        let glued = std::mem::take(&mut self.glued);
        if !self.out.is_empty() && !glued {
            self.out.push(' ');
        }
        self.out.push_str(word);
    }

    /// The written text of a range, after one space.
    fn written(&mut self, range: ByteRange) -> Option<()> {
        let source = self.source;
        self.word(source.get(range.start..range.end)?);
        Some(())
    }

    /// The written text from the start of one range to the end of another: a token of names
    /// joined by dots (`main.acme.ramp`, `main.voltage.max`).
    fn joined(&mut self, from: ByteRange, to: ByteRange) -> Option<()> {
        self.written(ByteRange {
            start: from.start,
            end: to.end,
        })
    }

    fn node(&mut self, kind: &NodeKind, range: ByteRange) -> Option<()> {
        match kind {
            NodeKind::Version(number) => {
                self.word("hbt");
                self.written(number.range)?;
            }
            NodeKind::Uses(uses) => {
                self.word("uses");
                self.written(uses.type_name.range)?;
                self.written(uses.role.range)?;
                if !uses.needs.is_empty() {
                    self.word("needs");
                    self.names(&uses.needs)?;
                }
            }
            NodeKind::Import(path) => {
                self.word("import");
                self.written(path.range)?;
            }
            NodeKind::Group(name) => {
                self.word("group");
                self.written(name.range)?;
            }
            NodeKind::Param(param) => {
                self.word("param");
                self.written(param.name.range)?;
                self.written(param.type_word.range)?;
                if let Some((low, high)) = &param.range {
                    self.word("in");
                    self.value(low, At::Spaced(PLAIN))?;
                    self.word("..");
                    self.value(high, At::Spaced(PLAIN))?;
                }
                if let Some(default) = &param.default {
                    self.word("=");
                    self.value(default, At::Spaced(PLAIN))?;
                }
            }
            // A title line keeps its bytes: the title runs to the end of the line.
            NodeKind::Test(_) | NodeKind::About(_) | NodeKind::Step(_) => {
                self.written(range)?;
            }
            NodeKind::Id(name) => {
                self.word("id");
                self.written(name.range)?;
            }
            NodeKind::Tags(names) => {
                self.word("tags");
                self.names(names)?;
            }
            NodeKind::Duts(names) => {
                self.word("duts");
                self.names(names)?;
            }
            NodeKind::Needs(names) => {
                self.word("needs");
                self.names(names)?;
            }
            NodeKind::OnFail(what) => {
                self.word("on");
                self.word("fail");
                self.written(what.range)?;
            }
            NodeKind::Watch { mode, condition } => {
                self.word("watch");
                self.written(mode.range)?;
                self.condition(condition, TEST)?;
            }
            NodeKind::Setup => self.word("setup"),
            NodeKind::Teardown => self.word("teardown"),
            NodeKind::Action(action) => {
                let verb = action.verb.range;
                self.joined(action.role.range, verb)?;
                self.arguments(action.primary.as_ref(), &action.args, ARGUMENTS)?;
            }
            NodeKind::Call(call) => {
                self.word("call");
                self.call(call, ARGUMENTS)?;
            }
            NodeKind::Start(start) => {
                self.word("start");
                self.joined(start.role.range, start.member.range)?;
                self.arguments(start.primary.as_ref(), &start.args, START_ARGUMENTS)?;
                self.word("as");
                self.written(start.handle.range)?;
            }
            NodeKind::Update(update) => {
                self.word(crate::session::UPDATE);
                self.written(update.handle.range)?;
                self.arguments(update.primary.as_ref(), &update.args, ARGUMENTS)?;
            }
            NodeKind::Stop(name) => {
                self.word("stop");
                self.written(name.range)?;
            }
            NodeKind::Attach(name) => {
                self.word("attach");
                self.written(name.range)?;
            }
            NodeKind::Within(within) => {
                self.word("within");
                if let Some(delay) = &within.delay {
                    self.value(delay, At::Spaced(FULL))?;
                    self.word("..");
                }
                self.value(&within.length, At::Spaced(FULL))?;
                if within.full.is_some() {
                    self.word("full");
                }
            }
            NodeKind::Wait(duration) => {
                self.word("wait");
                self.value(duration, At::Spaced(PLAIN))?;
            }
            NodeKind::WaitUntil { condition, timeout } => {
                self.word("wait");
                self.word("until");
                self.condition(condition, UNTIL)?;
                self.word("timeout");
                self.value(timeout, At::Spaced(PLAIN))?;
            }
            NodeKind::Expect(judge)
            | NodeKind::Always(judge)
            | NodeKind::Never(judge)
            | NodeKind::Then(judge) => {
                self.word(match kind {
                    NodeKind::Expect(_) => "expect",
                    NodeKind::Always(_) => "always",
                    NodeKind::Then(_) => crate::slot::THEN,
                    _ => "never",
                });
                self.condition(&judge.condition, TEST)?;
                if let Some(hold) = &judge.hold {
                    self.word("for");
                    self.value(hold, At::Spaced(HOLD))?;
                }
                // Section 32.5: `at end` after the condition, one space before each word.
                if judge.at_end.is_some() {
                    for word in crate::slot::AT_END {
                        self.word(word);
                    }
                }
            }
            NodeKind::Slot(slot) => {
                self.word(crate::slot::SLOT);
                self.value(&slot.length, At::Spaced(PLAIN))?;
            }
            NodeKind::Let { name, source } => {
                self.word("let");
                self.written(name.range)?;
                self.word("=");
                self.source(source)?;
            }
            NodeKind::Repeat(count) => {
                self.word("repeat");
                self.value(count, At::Spaced(PLAIN))?;
            }
            NodeKind::ForEach { variable, values } => {
                self.word("for");
                self.word("each");
                self.written(variable.range)?;
                if !values.is_empty() {
                    self.word("in");
                    self.values(values)?;
                }
            }
            NodeKind::In(values) => {
                self.word("in");
                self.values(values)?;
            }
            NodeKind::ArgumentLine(args) => self.named(args, ARGUMENTS)?,
            NodeKind::Ask(text) => {
                self.word("ask");
                self.value(text, At::Spaced(PLAIN))?;
            }
            NodeKind::Operator(text) => {
                self.word("operator");
                self.value(text, At::Spaced(PLAIN))?;
            }
            // The row stays as written: only the spaces between the three tokens change.
            NodeKind::Unconverted(line) => {
                self.word(crate::node::UNCONVERTED);
                self.written(line.reason.range)?;
                self.written(line.original.range)?;
            }
            NodeKind::Broken | NodeKind::Uninterpreted => return None,
        }
        Some(())
    }

    fn names(&mut self, names: &[Spanned<hbs_schema::Name>]) -> Option<()> {
        for name in names {
            self.written(name.range)?;
        }
        Some(())
    }

    /// A value list: `,` joined to the value before it, one space after it.
    fn values(&mut self, values: &[Spanned<ValueExpr>]) -> Option<()> {
        for (index, value) in values.iter().enumerate() {
            if index > 0 {
                self.out.push(',');
            }
            self.value(value, At::Spaced(PLAIN))?;
        }
        Some(())
    }

    /// An argument list: the leading value, then `NAME=value` for each argument.
    fn arguments(
        &mut self,
        primary: Option<&Spanned<ValueExpr>>,
        args: &[Argument],
        place: Place<'static>,
    ) -> Option<()> {
        if let Some(primary) = primary {
            self.value(primary, At::Argument(place))?;
        }
        self.named(args, place)
    }

    fn named(&mut self, args: &[Argument], place: Place<'static>) -> Option<()> {
        for argument in args {
            self.written(argument.name.range)?;
            self.out.push('=');
            self.glued = true;
            self.value(&argument.value, At::Argument(place))?;
        }
        Some(())
    }

    fn call(&mut self, call: &Call, place: Place<'static>) -> Option<()> {
        self.written(call.name.range)?;
        self.arguments(call.primary.as_ref(), &call.args, place)
    }

    fn source(&mut self, source: &Operand) -> Option<()> {
        match source {
            Operand::Reading {
                role,
                reading,
                field,
                args,
            } => {
                let end = field.as_ref().map_or(reading.range, |field| field.range);
                self.joined(role.range, end)?;
                self.named(args, SOURCE_PLACE)
            }
            Operand::Bare(name) => self.written(name.range),
            Operand::Call(call) => {
                self.word("call");
                self.call(call, SOURCE_PLACE)
            }
            Operand::Reference(reference) => self.written(reference.range),
        }
    }

    fn condition(&mut self, condition: &Condition, place: Place<'static>) -> Option<()> {
        self.source(&condition.left)?;
        match &condition.test {
            ConditionTest::Compare { op, value } => {
                self.written(op.range)?;
                self.value(value, At::Spaced(place))
            }
            ConditionTest::InRange { low, high } => {
                self.word("in");
                self.value(low, At::Spaced(place))?;
                self.word("..");
                self.value(high, At::Spaced(place))
            }
            ConditionTest::Contains(value) => {
                self.word("contains");
                self.value(value, At::Spaced(place))
            }
            ConditionTest::Matches(value) => {
                self.word("matches");
                self.value(value, At::Spaced(place))
            }
            ConditionTest::Occurs => Some(()),
        }
    }

    fn value(&mut self, value: &Spanned<ValueExpr>, at: At) -> Option<()> {
        match &value.value {
            ValueExpr::Quantity { unit, .. } => {
                let between = self.text(ByteRange {
                    start: value.range.start,
                    end: unit.range.start,
                })?;
                let number = between.trim_end_matches(' ');
                let joined = number.len() == between.len();
                let unit_text = self.text(unit.range)?;
                let attach = match at {
                    At::Argument(_) => {
                        joined || reads_alike(&format!("{number}{unit_text}"), at, &value.value)
                    }
                    At::Spaced(_) => {
                        joined && !reads_alike(&format!("{number} {unit_text}"), at, &value.value)
                    }
                };
                let (number, unit_text) = (number.to_owned(), unit_text.to_owned());
                self.word(&number);
                if !attach {
                    self.out.push(' ');
                }
                self.out.push_str(&unit_text);
                Some(())
            }
            ValueExpr::Toleranced { center, tolerance } => {
                self.value(center, at)?;
                self.word("+-");
                self.value(tolerance, at)
            }
            _ => self.written(value.range),
        }
    }
}

/// Whether `written`, read alone at the place, is the same quantity: the same number as
/// written and the same unit.
fn reads_alike(written: &str, at: At, quantity: &ValueExpr) -> bool {
    let place = match at {
        At::Argument(place) | At::Spaced(place) => place,
    };
    let scan = Scan::read(written, 0, written.len(), true);
    let ranges = scan.pieces(written, None);
    let pieces = Pieces {
        source: written,
        ranges: &ranges,
        scan: &scan,
    };
    let Ok((read, next)) = value::read(&pieces, 0, place) else {
        return false;
    };
    if next != pieces.len() {
        return false;
    }
    match (&read.value, quantity) {
        (
            ValueExpr::Quantity { number, unit },
            ValueExpr::Quantity {
                number: was,
                unit: was_unit,
            },
        ) => number == was && unit.value == was_unit.value,
        _ => false,
    }
}
