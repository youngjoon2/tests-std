//! Record lines (`run.jsonl`): one [`Event`] per line, members as `hbs_record.md` sections 4
//! and 18 state them, the unit table of a record, the simulator's units input, and the header
//! mask (contracts 18 and 19; plan 3.10; contract 29c).
//!
//! A line is one JSON object without white space: `k`, `n`, the members of its kind in the
//! order of the table, `source` last. A member marked `?` in that table is absent when there
//! is nothing to say; reading it written as `[]`, `{}` or `""` is [`WireError::WrongType`].
//! A value is a quantity, a word, or a value with `as` (`hbs_record.md` 4.5); a unit symbol is
//! looked up in the unit table the line is read or written with, and a quantity whose symbol
//! that table does not hold is kept as written (`hbs_record::UnknownUnit`, `hbs_wire.md` 8.1).
//!
//! The table is the record's own: [`unit_table`] builds it from the record's header, never
//! from a live registry (`hbs_wire.md` 8.1), so a record stays readable after the pack that
//! declared a unit changed or left.

use crate::common::{Received, WireError};
use crate::json::{self, Fields};
use crate::{line_read, line_write, mask};
pub use hbs_record::{ActionOutcome, EventBody, LineOutcome};
use hbs_record::{Event, Header, PackUnit};
use hbs_schema::{TypeName, UnitDecl, UnitProblem, UnitTable};

/// The header members that differ between runs, written [`MASK`] in the reference records
/// (TS-15). Nothing else is masked. An input's `path_kind` (record version 3, FX-CLI5) goes with
/// its path: both are what the folder the run was given and the place it was started from make
/// of the file, so a reference masks both.
pub const MASKED_HEADER_FIELDS: [&str; 5] = [
    "tool.version",
    "run",
    "started_utc",
    "inputs[].path",
    "inputs[].path_kind",
];

/// What a masked member holds in a reference record.
pub const MASK: &str = "*";

/// One record line without its line ending, its quantities in units of `units`: the table
/// [`unit_table`] gives for the record's header (the product table for a record whose header
/// declares no unit).
///
/// [`WireError::Unencodable`] when the event cannot be written so that [`decode_line`] with
/// the same table reads the same event back (`hbs_wire.md` 8, "쓰지 않는 것"): a unit that is
/// not the unit of its symbol in `units`, a quantity or a unit value kept as written whose
/// symbol is empty or one `units` holds, a time member without its clock or a clock without a
/// time member, values of a read that did not end `done`, a `detail` on a refused action or
/// read, a refusal without entries, two arguments or values of one name, an empty `detail`
/// text, a member that its line's outcome, scope, flow or op leaves out (`hbs_wire.md` 22), a
/// line kind, a value or a refusal this version does not know.
pub fn encode_line(event: &Event, units: &UnitTable) -> Result<String, WireError> {
    line_write::encode(event, units)
}

/// One record line (without its line ending) as an event, with the names of the members this
/// version does not know. A quantity is read in the unit of its symbol in `units`, the table
/// [`unit_table`] gives for the record's header; a quantity whose non-empty symbol the table
/// does not hold is a `hbs_record::LineValue::UnknownUnit` (or `LineQuantity::UnknownUnit`)
/// with its number and its symbol as written, and a unit value (`as` `unit`) whose non-empty
/// symbol it does not hold is a `hbs_record::LineValue::UnknownUnitValue` with its symbol as
/// written: never a line error and never a guess (`hbs_wire.md` 8.1).
///
/// A decimal is read in the standard spelling of [`hbs_schema::Decimal`] only (the text its
/// `Display` writes, `hbs_record.md` 4.1), and so is the number of an integer or an address;
/// another spelling of a number, such as `+12` or `-0`, is [`WireError::WrongType`] and is
/// never written back as other digits.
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
/// declarations of the run in the given order, in the spelling of the header's `units`
/// member (`{pack, symbol, dimension, factor}`, the factor in the standard spelling of its
/// decimal), as one JSON array without white space, and one line ending (`hbs_wire.md` 19.2).
/// No declaration is `[]`.
pub fn encode_units(units: &[PackUnit]) -> Result<String, WireError> {
    let mut text = json::array(|items| {
        units
            .iter()
            .try_for_each(|declared| items.object(|out| line_write::unit_decl(out, declared)))
    })?;
    text.push('\n');
    Ok(text)
}

/// The pack unit declarations of a units input, read back from the text [`encode_units`]
/// writes, in the order written. The text is one JSON array and one line ending; each element
/// is one declaration with the four members of the header's `units`. Kept as written: a
/// declaration `with_units` would leave out is read, so its problem shows where the table is
/// built.
///
/// [`WireError::WrongType`]: of `units` for a text that is not one JSON array followed by one
/// line ending, for an element that is no object and for a member this version does not
/// know (the input has no place to report one); of `pack` for a pack that is no type name; of
/// `factor` for a factor that is not a decimal in its standard spelling. A missing member is
/// [`WireError::Missing`], a key twice [`WireError::DuplicateKey`].
pub fn decode_units(text: &str) -> Result<Vec<PackUnit>, WireError> {
    let not_units = WireError::WrongType { field: "units" };
    let Some(body) = text.strip_suffix('\n') else {
        return Err(not_units);
    };
    // One line ending, no white space around the array (`hbs_wire.md` 19.2).
    if body.trim() != body {
        return Err(not_units);
    }
    let node = json::read_value(body).map_err(|error| match error {
        WireError::NotObject => WireError::WrongType { field: "units" },
        other => other,
    })?;
    let elements = node.items("units")?;
    let mut units = Vec::with_capacity(elements.len());
    for element in elements {
        let mut fields = Fields::of(element, "units")?;
        units.push(line_read::unit_decl(&mut fields)?);
        if !fields.finish().is_empty() {
            return Err(not_units);
        }
    }
    Ok(units)
}

/// A header line with the members of [`MASKED_HEADER_FIELDS`] written [`MASK`]; every other
/// byte stays as it is. Every other line comes back unchanged. A line that is not one JSON
/// object is [`WireError::NotObject`].
pub fn mask_header(line: &str) -> Result<String, WireError> {
    mask::header_line(line)
}
