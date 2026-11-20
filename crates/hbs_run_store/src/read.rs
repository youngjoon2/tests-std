//! Reading a record back (`hbs_run_store.md` 6).

use crate::{RECORD_FILE, RunRecord, StoreError};
use hbs_record::Event;
use hbs_wire::WireError;
use hbs_wire::record::decode_line;
use std::fs;
use std::path::Path;

/// Reads `<folder>\run.jsonl`.
///
/// Every line that ends with LF is one event; lines are numbered from 1. The first line that
/// is not UTF-8 ([`WireError::NotObject`]), that the codec refuses, or that holds members
/// this version does not know ends the reading with its error: nothing received is dropped or
/// skipped. The bytes after the last LF are kept as they are in `trailing`. The order of the
/// lines, their `n` and their source are not looked at (that is `hbs_record::fold`).
pub fn read_run(folder: &Path) -> Result<RunRecord, StoreError> {
    let path = folder.join(RECORD_FILE);
    let bytes = fs::read(&path).map_err(|error| StoreError::Read {
        detail: error.to_string(),
        path,
    })?;
    let mut events = Vec::new();
    let mut trailing = None;
    let mut number: u64 = 0;
    for piece in bytes.split_inclusive(|byte| *byte == b'\n') {
        match piece.strip_suffix(b"\n") {
            Some(line) => {
                number += 1;
                events.push(event(number, line)?);
            }
            // Only the last piece can lack its LF: a torn last line, kept as it is.
            None => trailing = Some(piece.to_vec()),
        }
    }
    Ok(RunRecord { events, trailing })
}

/// Line `number` (without its LF) as an event.
fn event(number: u64, line: &[u8]) -> Result<Event, StoreError> {
    let text = std::str::from_utf8(line).map_err(|_| StoreError::Line {
        number,
        error: WireError::NotObject,
    })?;
    let received = decode_line(text).map_err(|error| StoreError::Line { number, error })?;
    if received.unknown_fields.is_empty() {
        Ok(received.value)
    } else {
        Err(StoreError::UnknownFields {
            number,
            fields: received.unknown_fields,
        })
    }
}
