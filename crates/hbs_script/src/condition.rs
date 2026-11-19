//! The condition grammar: one comparison of one source with a value or a range.
//!
//! The `.hbt` lines `expect` and `always`, the `when` entries of a simulation model, and the
//! `when` and `safe.confirm` entries of a type file are all read by [`parse_condition`].

use hbs_schema::{Diagnostic, Name, Spanned};
use hbs_text::ByteRange;

use crate::kind::stage_stub;
use crate::node::ValueExpr;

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
    /// `role.reading` or `role.reading.field`.
    Reading {
        role: Spanned<Name>,
        reading: Spanned<Name>,
        field: Option<Spanned<Name>>,
    },
    /// A name alone. Which context takes it is that context's question.
    Bare(Spanned<Name>),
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

/// Reads one condition. The ranges of the result, and of the diagnostic, are byte offsets
/// into `text`.
#[expect(
    clippy::result_large_err,
    reason = "contract 15 fixes the signature: the error is the diagnostic itself, which the caller stores as it is; a condition is read once per line or per key, so the size of the error is not a cost"
)]
pub fn parse_condition(_text: &str) -> Result<Condition, Diagnostic> {
    Err(stage_stub("hbs_script::parse_condition"))
}
