//! Record lines (`run.jsonl`): one [`Event`] per line, members as `hbs_record.md` section 4
//! states them, the unit table of a record, and the header mask (contracts 18 and 19; plan
//! 3.10; contract 29c).
//!
//! A line is one JSON object without white space: `k`, `n`, the members of its kind in the
//! order of the table, `source` last. A member marked `?` in that table is absent when there
//! is nothing to say; reading it written as `[]`, `{}` or `""` is [`WireError::WrongType`].
//! Values are quantities and words only (`hbs_record.md` 4.5); a unit symbol is one of the
//! unit table the line is read or written with.
//!
//! Contract 29c widened the record types (row d3): a step path takes every segment of
//! `ScopeSeg`, and the labels read and write the spellings `hbs_record` added. Its store part
//! (row e2) gave the two line functions the unit table of the record, which [`unit_table`]
//! builds from the record's own header, never from a live registry (`hbs_wire.md` 8). Its
//! S2-C3 unit made every value of a line a `hbs_record::LineValue` (or a `LineQuantity`), so
//! that a quantity whose unit symbol that table does not hold can be kept as written
//! (`hbs_record::UnknownUnit`, `hbs_wire.md` 8.1), and added the header's selection and image
//! hashes and the `as` spellings `path` and `role`. The line kinds and the members contract
//! 29c added are S2-N12's: a member that holds something is refused by [`encode_line`], and
//! [`decode_line`] reports one on a line as an unknown member.

use crate::common::{Received, WireError};
use crate::{line_read, line_write, mask};
use hbs_record::{Event, Header, PackUnit};
use hbs_schema::{TypeName, UnitDecl, UnitProblem, UnitTable};

/// The header members that differ between runs, written [`MASK`] in the reference records
/// (TS-15). Nothing else is masked.
pub const MASKED_HEADER_FIELDS: [&str; 4] = ["tool.version", "run", "started_utc", "inputs[].path"];

/// What a masked member holds in a reference record.
pub const MASK: &str = "*";

/// One record line without its line ending, its quantities in units of `units`: the table
/// [`unit_table`] gives for the record's header (the product table for a record whose header
/// declares no unit).
///
/// [`WireError::Unencodable`] when the event cannot be written so that [`decode_line`] with
/// the same table reads the same event back: an `Int`, `Bool` or `Text` value, a unit that is
/// not the unit of its symbol in `units`, a time member without its clock or a clock without
/// a time member, values of a read that did not end `done`, a `detail` on a refused action, a
/// refusal without entries, two arguments or values of one name, an empty `detail` text, a
/// line kind or a member contract 29c added that this version does not write yet (a header
/// with packs, units, a selection or image hashes, an `enter` without title or with a round,
/// a `leave` with a reason, an action released by the engine, a read with arguments, a `wait`
/// without lateness or met, a verdict with a hold, a watermark or notes, a value with `as`, a
/// quantity in a unit the table does not hold).
pub fn encode_line(event: &Event, units: &UnitTable) -> Result<String, WireError> {
    line_write::encode(event, units)
}

/// One record line (without its line ending) as an event, with the names of the members this
/// version does not know. A quantity is read in the unit of its symbol in `units`, the table
/// [`unit_table`] gives for the record's header, and every value is a
/// `hbs_record::LineValue::Known`. A symbol the table does not hold is [`WireError::WrongType`]
/// in this version; S2-N12 reads it as a value that keeps its text (`hbs_wire.md` 8.1).
///
/// A decimal is read in the standard spelling of [`hbs_schema::Decimal`] only (the text its
/// `Display` writes, `hbs_record.md` 4.1); another spelling of a number, such as `+12` or
/// `-0`, is [`WireError::WrongType`] and is never written back as other digits.
pub fn decode_line(line: &str, units: &UnitTable) -> Result<Received<Event>, WireError> {
    line_read::decode(line, units)
}

/// The unit table a record is read and written with (contract 29c, plan section 2 item 18):
/// [`pack_unit_table`] of the header's `units`. A header without `units` gives the product
/// table and no problem.
pub fn unit_table(header: &Header) -> (UnitTable, Vec<UnitProblem>) {
    pack_unit_table(&header.units)
}

/// The product table with these pack unit declarations, given to [`UnitTable::with_units`]
/// in one call, one entry per declaring pack in the order the list first names it, each with
/// its declarations in list order. The problems are those `with_units` gives; a declaration
/// it leaves out is not in the table. An empty list gives the product table and no problem.
///
/// The record reader builds a record's table with it ([`unit_table`]), and the simulator its
/// table from the units input `hbs.exe` gives it (contract 29e, `hbs_sim.md` 18.1): both
/// from the list the registry's `pack_units` gives, so both read the same bytes in the same
/// units as the registry.
pub fn pack_unit_table(units: &[PackUnit]) -> (UnitTable, Vec<UnitProblem>) {
    let product = UnitTable::product();
    if units.is_empty() {
        return (product, Vec::new());
    }
    let mut packs: Vec<(&TypeName, Vec<UnitDecl>)> = Vec::new();
    for declared in units {
        match packs.iter_mut().find(|(pack, _)| **pack == declared.pack) {
            Some((_, units)) => units.push(declared.unit.clone()),
            None => packs.push((&declared.pack, vec![declared.unit.clone()])),
        }
    }
    let declared: Vec<(&TypeName, &[UnitDecl])> = packs
        .iter()
        .map(|(pack, units)| (*pack, units.as_slice()))
        .collect();
    product.with_units(&declared)
}

/// The text of the simulator's units input (contract 29e, `hbs_sim.md` 18.1): the pack unit
/// declarations of the run, in the spelling of the header's `units` member, one JSON array
/// and one line ending (`hbs_wire.md` 19).
///
/// Stage stub (plan C-1): `Err(WireError::NotInThisStage)`; S2-N12 writes it with the
/// header's `units` member.
pub fn encode_units(units: &[PackUnit]) -> Result<String, WireError> {
    let _ = units;
    Err(WireError::NotInThisStage)
}

/// The pack unit declarations of a units input, read back from the text [`encode_units`]
/// writes, in the order written.
///
/// Stage stub (plan C-1): `Err(WireError::NotInThisStage)`; S2-N12 reads it with the
/// header's `units` member.
pub fn decode_units(text: &str) -> Result<Vec<PackUnit>, WireError> {
    let _ = text;
    Err(WireError::NotInThisStage)
}

/// A header line with the members of [`MASKED_HEADER_FIELDS`] written [`MASK`]; every other
/// byte stays as it is. Every other line comes back unchanged. A line that is not one JSON
/// object is [`WireError::NotObject`].
pub fn mask_header(line: &str) -> Result<String, WireError> {
    mask::header_line(line)
}
