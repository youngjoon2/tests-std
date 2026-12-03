//! The condition grammar: a source, and what it is held against (`hbs_script.md` 21).
//!
//! ```text
//! cond    = source [ OP value | "in" value ".." value | "contains" value | "matches" value ]
//! source  = ROLE "." READING [ "." FIELD ] { NAME "=" value }
//!         | "call" QNAME [ value ] { NAME "=" value }
//!         | "$" NAME [ "." FIELD ]
//!         | NAME
//! ```
//!
//! The `.hbt` judging lines (`expect`, `always`, `never`, `watch`, `wait until`), the `when`
//! entries of a simulation model, and the `when` and `safe.confirm` entries of a type file are
//! all read by the same grammar. [`parse_condition`] reads one condition text; the `.hbt`
//! reader reads the pieces after the keyword with [`read`] and looks at what follows the
//! condition itself (`for`, `then`, `timeout`).

use hbs_schema::{Diagnostic, Name, Spanned, TypeName};
use hbs_text::ByteRange;

use crate::kind::{PlainKind, diagnostic};
use crate::node::{Argument, Call, Reference, ValueExpr};
use crate::scan::{OPERATORS, Pieces, Scan, dotted_names};
use crate::value::{self, Fault, Place};

/// One condition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    /// From the first byte of the source to the last byte of the test; for a source alone, to
    /// the last byte of the source with its arguments.
    pub range: ByteRange,
    pub left: Operand,
    pub test: ConditionTest,
}

/// What a condition reads.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operand {
    /// `role.reading` or `role.reading.field`, with the arguments of the reading
    /// (`probe.read32 addr=0x20000000`, `bus.frame id=0x123`).
    Reading {
        role: Spanned<Name>,
        reading: Spanned<Name>,
        field: Option<Spanned<Name>>,
        args: Vec<Argument>,
    },
    /// A name alone. Which context takes it is that context's question.
    Bare(Spanned<Name>),
    /// `call QNAME [value] [NAME=value ..]`: the output of a group or code command.
    Call(Call),
    /// `$name` or `$name.field`: a value of the file. The range is the `$` token.
    Reference(Spanned<Reference>),
}

/// What the read value is held against.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConditionTest {
    /// `OP value`.
    Compare {
        op: Spanned<CompareOp>,
        value: Spanned<ValueExpr>,
    },
    /// `in low .. high`. Both ends belong to the range.
    InRange {
        low: Spanned<ValueExpr>,
        high: Spanned<ValueExpr>,
    },
    /// The source alone: "it happens". Only an event is read this way (the plan's question).
    Occurs,
    /// `contains TEXT`.
    Contains(Spanned<ValueExpr>),
    /// `matches PATTERN`: `*` and `?` anchored at both ends, not a regular expression.
    Matches(Spanned<ValueExpr>),
}

/// `==`, `!=`, `<`, `<=`, `>`, `>=`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CompareOp {
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

impl CompareOp {
    /// The operator as design 6.4 writes it.
    pub fn as_str(&self) -> &'static str {
        match self {
            CompareOp::Eq => "==",
            CompareOp::Ne => "!=",
            CompareOp::Lt => "<",
            CompareOp::Le => "<=",
            CompareOp::Gt => ">",
            CompareOp::Ge => ">=",
        }
    }
}

/// The words of a condition that a unit after a number of its test cannot be (section 17.5,
/// rule 3).
pub(crate) const TEST_WORDS: [&str; 5] = ["in", "contains", "matches", "for", "then"];

/// The same words on a `wait until` line, where `timeout` follows the condition.
pub(crate) const UNTIL_WORDS: [&str; 6] = ["in", "contains", "matches", "for", "then", "timeout"];

/// The words that end a source (section 21): a value of an argument of a reading or of a
/// `call` source is followed by none of them as a unit, and a `call` source takes no leading
/// value that is one of them.
const SOURCE_WORDS: [&str; 6] = ["in", "contains", "matches", "for", "then", "timeout"];

/// Where a value of a source stands: in an argument list, before the words of a condition.
pub(crate) const SOURCE_PLACE: Place<'static> = Place {
    keywords: &SOURCE_WORDS,
    arguments: true,
};

/// Reads one condition. The ranges of the result, and of the diagnostic, are byte offsets
/// into `text`.
///
/// The text is split into pieces as a line is, with no comment: `#` is a letter. Spaces
/// around the condition are not part of it. A line's words after a condition (`for`, `then`,
/// `timeout`) are not read here: a piece left after the condition is `line-invalid`.
#[expect(
    clippy::result_large_err,
    reason = "contract 15 fixes the signature: the error is the diagnostic itself, which the caller stores as it is; a condition is read once per line or per key, so the size of the error is not a cost"
)]
pub fn parse_condition(text: &str) -> Result<Condition, Diagnostic> {
    let scan = Scan::read(text, 0, text.len(), false);
    if let Some((kind, range)) = scan.foreign_letter(text) {
        return Err(diagnostic(kind, range));
    }
    let ranges = scan.pieces(text, None);
    let pieces = Pieces {
        source: text,
        ranges: &ranges,
        scan: &scan,
    };
    // A text without a token has nothing to point at: its findings point at `0..0`.
    let tokens = scan.code().unwrap_or(ByteRange { start: 0, end: 0 });
    match read(&pieces, 0, &TEST_WORDS) {
        Ok((condition, next)) if next == pieces.len() => Ok(condition),
        Ok(_) | Err(Fault::Form) => Err(diagnostic(PlainKind::LineInvalid, tokens)),
        Err(Fault::At(kind, range)) => Err(diagnostic(kind, range)),
    }
}

/// Reads the condition that starts at piece `at`, from left to right; the first thing that
/// does not fit decides the fault. `words` are the words of the place that a unit of the
/// test's values cannot be. The index after the condition comes back with it.
pub(crate) fn read(
    pieces: &Pieces,
    at: usize,
    words: &[&str],
) -> Result<(Condition, usize), Fault> {
    let start = pieces.range(at).ok_or(Fault::Form)?.start;
    let (left, source_end, next) = source(pieces, at)?;
    let (test, test_end, after) = test(pieces, next, words)?;
    let range = ByteRange {
        start,
        end: test_end.unwrap_or(source_end),
    };
    Ok((Condition { range, left, test }, after))
}

/// Reads the source that starts at piece `at`: the operand, the end of its last byte, and the
/// index of the piece after it.
pub(crate) fn source(pieces: &Pieces, at: usize) -> Result<(Operand, usize, usize), Fault> {
    let (Some(range), Some(text)) = (pieces.range(at), pieces.text(at)) else {
        return Err(Fault::Form);
    };
    if !pieces.quoted_in(range).is_empty() {
        return Err(Fault::Form);
    }
    if text == "call" {
        let (call, end, next) = call_source(pieces, at + 1)?;
        return Ok((Operand::Call(call), end, next));
    }
    if let Some(path) = text.strip_prefix('$') {
        // Only a name of the file, with its field, is a source: `$dut.` is not (section 21). A
        // secret reference stands there by its form; the plan refuses it (`secret-flow`, 33.3).
        return match value::reference(path, range) {
            Some(reference @ (Reference::Name { .. } | Reference::Secret { .. })) => {
                let reference = Spanned {
                    value: reference,
                    range,
                };
                Ok((Operand::Reference(reference), range.end, at + 1))
            }
            _ => Err(Fault::Form),
        };
    }
    let mut names = dotted_names(text, range).ok_or(Fault::Form)?.into_iter();
    let (Some(role), second, field, None) =
        (names.next(), names.next(), names.next(), names.next())
    else {
        return Err(Fault::Form);
    };
    let Some(reading) = second else {
        return Ok((Operand::Bare(role), range.end, at + 1));
    };
    let (args, end, next) = arguments(pieces, at + 1, range.end)?;
    let left = Operand::Reading {
        role,
        reading,
        field,
        args,
    };
    Ok((left, end, next))
}

/// `call QNAME [value] {NAME = value}` as a source, from the piece after `call`.
fn call_source(pieces: &Pieces, at: usize) -> Result<(Call, usize, usize), Fault> {
    let (Some(range), Some(text)) = (pieces.range(at), pieces.text(at)) else {
        return Err(Fault::Form);
    };
    let value = TypeName::new(text).ok_or(Fault::Form)?;
    let name = Spanned { value, range };
    let mut end = range.end;
    let mut next = at + 1;
    let mut primary = None;
    let leading = next < pieces.len()
        && !pieces.is_any(next, &OPERATORS)
        && !pieces.is_any(next, &SOURCE_WORDS)
        && !pieces.argument_at(next);
    if leading {
        let (value, after) = value::read(pieces, next, SOURCE_PLACE)?;
        end = value.range.end;
        primary = Some(value);
        next = after;
    }
    let (args, end, next) = arguments(pieces, next, end)?;
    let call = Call {
        name,
        primary,
        args,
    };
    Ok((call, end, next))
}

/// The arguments of a source: `NAME = value` while a name and `=` come next. `end` is the end
/// of what was read before them.
fn arguments(
    pieces: &Pieces,
    mut at: usize,
    mut end: usize,
) -> Result<(Vec<Argument>, usize, usize), Fault> {
    let mut args = Vec::new();
    while pieces.argument_at(at) {
        let name = pieces.name(at).ok_or(Fault::Form)?;
        let (value, after) = value::read(pieces, at + 2, SOURCE_PLACE)?;
        end = value.range.end;
        args.push(Argument { name, value });
        at = after;
    }
    Ok((args, end, at))
}

/// What the source is held against, from piece `at`: the test, the end of its last byte (none
/// for a source alone), and the index of the piece after it. A piece that starts no test is
/// left to the line.
fn test(
    pieces: &Pieces,
    at: usize,
    words: &[&str],
) -> Result<(ConditionTest, Option<usize>, usize), Fault> {
    let place = Place {
        keywords: words,
        arguments: false,
    };
    let (Some(range), Some(text)) = (pieces.range(at), pieces.text(at)) else {
        return Ok((ConditionTest::Occurs, None, at));
    };
    if let Some(op) = compare_op(text) {
        let (value, next) = value::read(pieces, at + 1, place)?;
        let end = value.range.end;
        let op = Spanned { value: op, range };
        return Ok((ConditionTest::Compare { op, value }, Some(end), next));
    }
    match text {
        "in" => {
            let (low, at) = value::read(pieces, at + 1, place)?;
            if !pieces.is(at, "..") {
                return Err(Fault::Form);
            }
            let (high, next) = value::read(pieces, at + 1, place)?;
            let end = high.range.end;
            Ok((ConditionTest::InRange { low, high }, Some(end), next))
        }
        "contains" => {
            let (value, next) = value::read(pieces, at + 1, place)?;
            let end = value.range.end;
            Ok((ConditionTest::Contains(value), Some(end), next))
        }
        "matches" => {
            let (value, next) = value::read(pieces, at + 1, place)?;
            let end = value.range.end;
            Ok((ConditionTest::Matches(value), Some(end), next))
        }
        _ => Ok((ConditionTest::Occurs, None, at)),
    }
}

fn compare_op(piece: &str) -> Option<CompareOp> {
    match piece {
        "==" => Some(CompareOp::Eq),
        "!=" => Some(CompareOp::Ne),
        "<" => Some(CompareOp::Lt),
        "<=" => Some(CompareOp::Le),
        ">" => Some(CompareOp::Gt),
        ">=" => Some(CompareOp::Ge),
        _ => None,
    }
}
