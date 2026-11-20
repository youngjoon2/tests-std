//! Record lines (`run.jsonl`): one [`Event`] per line, members as `hbs_record.md` section 4
//! states them, and the header mask (contracts 18 and 19; plan 3.10).
//!
//! A line is one JSON object without white space: `k`, `n`, the members of its kind in the
//! order of the table, `source` last. A member marked `?` in that table is absent when there
//! is nothing to say; reading it written as `[]`, `{}` or `""` is [`WireError::WrongType`].
//! Values are quantities and words only (`hbs_record.md` 4.5); a unit symbol is one of the
//! product unit table (`UnitTable::product()`).
//!
//! Contract 29c (row d3) widened the record types: a step path takes every segment of
//! `ScopeSeg`, and the labels read and write the spellings `hbs_record` added. The line kinds
//! and the members it added are S2-N12's: a member that holds something is refused by
//! [`encode_line`], and [`decode_line`] reports one on a line as an unknown member.

use crate::common::{Received, WireError};
use crate::{line_read, line_write, mask};
use hbs_record::Event;

/// The header members that differ between runs, written [`MASK`] in the reference records
/// (TS-15). Nothing else is masked.
pub const MASKED_HEADER_FIELDS: [&str; 4] = ["tool.version", "run", "started_utc", "inputs[].path"];

/// What a masked member holds in a reference record.
pub const MASK: &str = "*";

/// One record line without its line ending.
///
/// [`WireError::Unencodable`] when the event cannot be written so that [`decode_line`] reads
/// the same event back: an `Int`, `Bool` or `Text` value, a unit that is not the product
/// table's unit of its symbol, a time member without its clock or a clock without a time
/// member, values of a read that did not end `done`, a `detail` on a refused action, a refusal
/// without entries, two arguments or values of one name, an empty `detail` text, a line kind
/// or a member contract 29c added that this version does not write yet (a header with packs
/// or units, an `enter` without title or with a round, a `leave` with a reason, an action
/// released by the engine, a read with arguments, a `wait` without lateness or met, a verdict
/// with a hold, a watermark or notes).
pub fn encode_line(event: &Event) -> Result<String, WireError> {
    line_write::encode(event)
}

/// One record line (without its line ending) as an event, with the names of the members this
/// version does not know.
///
/// A decimal is read in the standard spelling of [`hbs_schema::Decimal`] only (the text its
/// `Display` writes, `hbs_record.md` 4.1); another spelling of a number, such as `+12` or
/// `-0`, is [`WireError::WrongType`] and is never written back as other digits.
pub fn decode_line(line: &str) -> Result<Received<Event>, WireError> {
    line_read::decode(line)
}

/// A header line with the members of [`MASKED_HEADER_FIELDS`] written [`MASK`]; every other
/// byte stays as it is. Every other line comes back unchanged. A line that is not one JSON
/// object is [`WireError::NotObject`].
pub fn mask_header(line: &str) -> Result<String, WireError> {
    mask::header_line(line)
}
