//! Record lines (`run.jsonl`): one [`Event`] per line, members as `hbs_record.md` section 4
//! states them, and the header mask (contracts 18 and 19; plan 3.10).

use crate::common::{Received, WireError};
use hbs_record::Event;

/// The header members that differ between runs, written [`MASK`] in the reference records
/// (TS-15). Nothing else is masked.
pub const MASKED_HEADER_FIELDS: [&str; 4] = ["tool.version", "run", "started_utc", "inputs[].path"];

/// What a masked member holds in a reference record.
pub const MASK: &str = "*";

/// One record line without its line ending.
pub fn encode_line(event: &Event) -> Result<String, WireError> {
    let _ = event;
    Err(WireError::NotInThisStage)
}

/// One record line (without its line ending) as an event, with the names of the members this
/// version does not know.
pub fn decode_line(line: &str) -> Result<Received<Event>, WireError> {
    let _ = line;
    Err(WireError::NotInThisStage)
}

/// A header line with the members of [`MASKED_HEADER_FIELDS`] written [`MASK`]. Every other
/// line comes back unchanged.
pub fn mask_header(line: &str) -> Result<String, WireError> {
    let _ = line;
    Err(WireError::NotInThisStage)
}
