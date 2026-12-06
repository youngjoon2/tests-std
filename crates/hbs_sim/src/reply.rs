//! What a twin answers to one call.

use hbs_schema::{Name, Origin, Value, language::LocalizedText};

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
    /// The twin refused the call: its arguments do not fit what the member declares, or a
    /// delay of a `later` block is not a duration above zero in whole nanoseconds. Nothing
    /// changed. `detail` is a text for people in both languages (product text, `ux.md` 13.1);
    /// its wording is not part of the contract.
    Rejected { detail: LocalizedText },
    /// The twin, as the device, refused the call: a rated argument is outside the twin's own
    /// rating (`twin.rating`, description document 5.5, item 2). Nothing changed. Unlike
    /// `Rejected` the arguments fit what the member declares: this is the device's refusal,
    /// which a host carries as one (contract 29e: `outcome` `rejected`, the record's
    /// `device_rejected`). `detail` is a text for people in both languages; its wording is not
    /// part of the contract.
    OutsideRating { detail: LocalizedText },
    /// The twin, as the device, refused the call because a fault of the world's fault plan is
    /// at it ([`FaultKind::Reject`](crate::FaultKind::Reject), description document 28.4): the
    /// call was not carried out. A host carries it as the device's refusal, as it carries
    /// `OutsideRating`. A world without a fault plan never gives it. `detail` is the fault's
    /// text, for people.
    Refused { detail: String },
}
