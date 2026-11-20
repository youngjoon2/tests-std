//! What a twin answers to one call.

use hbs_schema::{Name, Origin, Value};

/// One value a twin gives for one field of a reading.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwinValue {
    /// The field. A single-valued reading has one field with the reading's own name.
    pub name: Name,
    /// In the unit the field declares, when it declares one.
    pub value: Value,
    /// The origin the type declares for the reading. The twin neither raises nor lowers it.
    pub origin: Origin,
}

/// The answer of a twin to one call of a verb or a reading.
///
/// A later contract adds answers, so a caller outside this crate keeps a wildcard arm:
///
/// ```compile_fail,E0004
/// fn answered(reply: hbs_sim::TwinReply) -> bool {
///     match reply {
///         hbs_sim::TwinReply::Done { .. } => true,
///         hbs_sim::TwinReply::Unsupported => false,
///         hbs_sim::TwinReply::Rejected { .. } => false,
///     }
/// }
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TwinReply {
    /// The call was carried out. A verb gives no value; a reading gives its fields in the order
    /// the type declares them.
    Done { values: Vec<TwinValue> },
    /// The type has no such member, or the twin does not model it. Nothing changed.
    Unsupported,
    /// The twin refused the call: its arguments do not fit what the member declares, a rated
    /// argument is outside the twin's own rating, or a delay of a `later` block is not a
    /// duration above zero in whole nanoseconds. Nothing changed. `detail` is a text for
    /// people; its wording is not part of the contract.
    Rejected { detail: String },
}
