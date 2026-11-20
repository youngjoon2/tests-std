//! Reading a record back (`hbs_run_store.md` 6), and an attachment (`hbs_run_store.md` 14,
//! stage stub).

use crate::{RECORD_FILE, RunRecord, StoreError};
use hbs_record::{Event, EventBody};
use hbs_schema::{Name, UnitTable};
use hbs_wire::WireError;
use hbs_wire::record::{decode_line, unit_table};
use std::fs;
use std::path::Path;

/// Reads `<folder>\run.jsonl`.
///
/// Every line that ends with LF is one event; lines are numbered from 1. The first line that
/// is not UTF-8 ([`WireError::NotObject`]), that the codec refuses, or that holds members
/// this version does not know ends the reading with its error: nothing received is dropped or
/// skipped. The bytes after the last LF are kept as they are in `trailing`. The order of the
/// lines, their `n` and their source are not looked at (that is `hbs_record::fold`).
///
/// The record is read with its own unit table, never with a live registry: the lines up to
/// and with its first header are read with the product table, the lines after it with the
/// table `hbs_wire::record::unit_table` builds from that header. The caller gives no table.
pub fn read_run(folder: &Path) -> Result<RunRecord, StoreError> {
    let path = folder.join(RECORD_FILE);
    let bytes = fs::read(&path).map_err(|error| StoreError::Read {
        detail: error.to_string(),
        path,
    })?;
    let mut events = Vec::new();
    let mut trailing = None;
    let mut number: u64 = 0;
    let mut units = UnitTable::product();
    let mut header_read = false;
    for piece in bytes.split_inclusive(|byte| *byte == b'\n') {
        match piece.strip_suffix(b"\n") {
            Some(line) => {
                number += 1;
                let event = event(number, line, &units)?;
                if let EventBody::Header(header) = &event.body
                    && !header_read
                {
                    // A declaration the table leaves out is refused on the line that uses
                    // it; the problems themselves need no place here.
                    units = unit_table(header).0;
                    header_read = true;
                }
                events.push(event);
            }
            // Only the last piece can lack its LF: a torn last line, kept as it is.
            None => trailing = Some(piece.to_vec()),
        }
    }
    Ok(RunRecord { events, trailing })
}

/// Line `number` (without its LF) as an event, its quantities in units of `units`.
fn event(number: u64, line: &[u8], units: &UnitTable) -> Result<Event, StoreError> {
    let text = std::str::from_utf8(line).map_err(|_| StoreError::Line {
        number,
        error: WireError::NotObject,
    })?;
    let received = decode_line(text, units).map_err(|error| StoreError::Line { number, error })?;
    if received.unknown_fields.is_empty() {
        Ok(received.value)
    } else {
        Err(StoreError::UnknownFields {
            number,
            fields: received.unknown_fields,
        })
    }
}

/// Reads the attachment of the capture `handle` in the run folder `folder`,
/// `<folder>\attachments\<handle>.jsonl`: its lines as bodies, in file order, read with the
/// unit table of the record's own header as [`read_run`] reads the record
/// (`hbs_run_store.md` 14). The caller gives no table.
///
/// Stage stub (plan C-1): [`StoreError::NotInThisStage`]; nothing is read. S2-N13 gives the
/// body.
pub fn read_attachment(_folder: &Path, _handle: &Name) -> Result<Vec<EventBody>, StoreError> {
    Err(StoreError::NotInThisStage)
}
