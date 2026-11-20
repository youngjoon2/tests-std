//! The condition grammar: one comparison of one source with a value or a range (contract 15,
//! section 6).
//!
//! The `.hbt` lines `expect` and `always`, the `when` entries of a simulation model, and the
//! `when` and `safe.confirm` entries of a type file are all read by [`parse_condition`]. The
//! `.hbt` reader reads the tokens after the keyword with the same [`read`].

use hbs_schema::{Diagnostic, Name, Spanned};
use hbs_text::ByteRange;

use crate::kind::{ScriptKind, diagnostic};
use crate::node::{Argument, Call, Reference, ValueExpr};
use crate::scan::{Pieces, Scan, dotted_names, starts_with_name_and_equals};
use crate::value;

/// One condition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    /// From the first byte of the left operand to the last byte of the last value.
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

/// Reads one condition. The ranges of the result, and of the diagnostic, are byte offsets
/// into `text`.
///
/// The text is split into tokens as a line is, with no comment: `#` is a letter. Spaces
/// around the condition are not part of it.
#[expect(
    clippy::result_large_err,
    reason = "contract 15 fixes the signature: the error is the diagnostic itself, which the caller stores as it is; a condition is read once per line or per key, so the size of the error is not a cost"
)]
pub fn parse_condition(text: &str) -> Result<Condition, Diagnostic> {
    let scan = Scan::read(text, 0, text.len(), false);
    if let Some((kind, range)) = scan.foreign_letter(text) {
        return Err(diagnostic(kind, range));
    }
    let pieces = Pieces {
        source: text,
        ranges: &scan.tokens,
        scan: &scan,
    };
    // A text without a token has nothing to point at: its findings point at `0..0`.
    let tokens = scan.code().unwrap_or(ByteRange { start: 0, end: 0 });
    read(&pieces).map_err(|fault| match fault {
        Fault::NotSupportedYet => diagnostic(ScriptKind::NotSupportedYet, tokens),
        Fault::NumberInvalid(range) => diagnostic(ScriptKind::NumberInvalid, range),
        Fault::LineInvalid => diagnostic(ScriptKind::LineInvalid, tokens),
    })
}

/// Why tokens are not a condition of the stage-1 grammar.
pub(crate) enum Fault {
    /// A condition form of a later contract.
    NotSupportedYet,
    /// A number the format refuses, with the range of its piece.
    NumberInvalid(ByteRange),
    /// Anything else.
    LineInvalid,
}

/// Reads the condition that the pieces are, from left to right; the first thing that does
/// not fit decides the fault, and nothing after it is looked at.
pub(crate) fn read(pieces: &Pieces) -> Result<Condition, Fault> {
    let (Some(first), Some(source)) = (pieces.range(0), pieces.text(0)) else {
        return Err(Fault::LineInvalid);
    };
    if source == "call" || source.starts_with('$') {
        return Err(Fault::NotSupportedYet);
    }
    let left = operand(source, first).ok_or(Fault::LineInvalid)?;
    let (Some(next_range), Some(next)) = (pieces.range(1), pieces.text(1)) else {
        // A source without a comparison: "it happens".
        return Err(Fault::NotSupportedYet);
    };
    if matches!(next, "contains" | "matches") || has_reading_argument(pieces, next) {
        return Err(Fault::NotSupportedYet);
    }
    let (test, end, after) = if next == "in" {
        let (low, at) = value(pieces, 2)?;
        if !pieces.is(at, "..") {
            return Err(Fault::LineInvalid);
        }
        let (high, after) = value(pieces, at + 1)?;
        let end = high.range.end;
        (ConditionTest::InRange { low, high }, end, after)
    } else {
        let op = compare_op(next).ok_or(Fault::LineInvalid)?;
        let (value, after) = value(pieces, 2)?;
        let op = Spanned {
            value: op,
            range: next_range,
        };
        let end = value.range.end;
        (ConditionTest::Compare { op, value }, end, after)
    };
    if after < pieces.len() {
        return Err(if pieces.is(after, "for") {
            Fault::NotSupportedYet
        } else {
            Fault::LineInvalid
        });
    }
    Ok(Condition {
        range: ByteRange {
            start: first.start,
            end,
        },
        left,
        test,
    })
}

/// One name, or two or three names joined by dots.
fn operand(source: &str, range: ByteRange) -> Option<Operand> {
    let mut names = dotted_names(source, range)?.into_iter();
    match (names.next(), names.next(), names.next(), names.next()) {
        (Some(name), None, None, None) => Some(Operand::Bare(name)),
        (Some(role), Some(reading), field, None) => Some(Operand::Reading {
            role,
            reading,
            field,
            args: Vec::new(),
        }),
        _ => None,
    }
}

/// An argument of the reading: the token after the source starts with `NAME=`, or it is a
/// name and the token after it starts with `=` without being `==`.
fn has_reading_argument(pieces: &Pieces, next: &str) -> bool {
    starts_with_name_and_equals(next)
        || (Name::new(next).is_some()
            && pieces
                .text(2)
                .is_some_and(|after| after.starts_with('=') && after != "=="))
}

fn compare_op(token: &str) -> Option<CompareOp> {
    match token {
        "==" => Some(CompareOp::Eq),
        "!=" => Some(CompareOp::Ne),
        "<" => Some(CompareOp::Lt),
        "<=" => Some(CompareOp::Le),
        ">" => Some(CompareOp::Gt),
        ">=" => Some(CompareOp::Ge),
        _ => None,
    }
}

/// A value of the stage-1 grammar: a value form of a later contract ends the reading.
fn value(pieces: &Pieces, at: usize) -> Result<(Spanned<ValueExpr>, usize), Fault> {
    match value::read(pieces, at, Some("for")) {
        Ok((value, _)) if value.value == ValueExpr::Unsupported => Err(Fault::NotSupportedYet),
        Ok(read) => Ok(read),
        Err(value::Fault::NumberInvalid(range)) => Err(Fault::NumberInvalid(range)),
        Err(value::Fault::NotAValue) => Err(Fault::LineInvalid),
    }
}
