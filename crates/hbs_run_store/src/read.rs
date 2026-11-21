//! Reading a record back (`hbs_run_store.md` 6), and an attachment (`hbs_run_store.md` 14).

use crate::units::LineUnits;
use crate::{RECORD_FILE, RunRecord, StoreError, attachment_path};
use hbs_record::{Event, EventBody};
use hbs_schema::{Name, UnitTable};
use hbs_wire::WireError;
use hbs_wire::record::decode_line;
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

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
/// table `hbs_wire::record::unit_table` builds from that header, the rule
/// [`crate::RunStore::append`] writes with. The caller gives no table.
pub fn read_run(folder: &Path) -> Result<RunRecord, StoreError> {
    let path = folder.join(RECORD_FILE);
    let bytes = fs::read(&path).map_err(|error| read_error(path, &error))?;
    let mut events = Vec::new();
    let mut trailing = None;
    let mut number: u64 = 0;
    let mut units = LineUnits::new();
    for piece in bytes.split_inclusive(|byte| *byte == b'\n') {
        match piece.strip_suffix(b"\n") {
            Some(line) => {
                number += 1;
                let event = event(number, line, units.table())?;
                units.passed(&event.body);
                events.push(event);
            }
            // Only the last piece can lack its LF: a torn last line, kept as it is.
            None => trailing = Some(piece.to_vec()),
        }
    }
    Ok(RunRecord { events, trailing })
}

/// Reads the attachment of the capture `handle` in the run folder `folder`,
/// `<folder>\attachments\<handle>.jsonl`: the bodies of its lines, in file order
/// (`hbs_run_store.md` 14.2). The caller gives no table.
///
/// The lines are read with the unit table of the record's own header, as [`read_run`] reads
/// the lines after it: first the record's lines are read as `read_run` reads them, up to and
/// with its first header (the product table when the record holds none), and their problems
/// are `read_run`'s, numbered in the record. Then every line of the attachment that ends with
/// LF is one body, numbered from 1 in the attachment, with the errors `read_run` gives a line.
/// Bytes after the last LF are a torn line that the bodies have no place for: they are
/// [`StoreError::Line`] with [`WireError::NotObject`] at their number, never dropped. The `n`
/// and the source of the lines are not looked at.
///
/// A handle that is a device name of Windows is [`StoreError::InvalidName`] and nothing is
/// opened. A record or an attachment that is not there is [`StoreError::Read`] with its path.
pub fn read_attachment(folder: &Path, handle: &Name) -> Result<Vec<EventBody>, StoreError> {
    let path = attachment_path(folder, handle)?;
    let units = record_units(folder)?;
    let bytes = fs::read(&path).map_err(|error| read_error(path, &error))?;
    let mut bodies = Vec::new();
    for (number, piece) in (1u64..).zip(bytes.split_inclusive(|byte| *byte == b'\n')) {
        let Some(line) = piece.strip_suffix(b"\n") else {
            // Only the last piece can lack its LF.
            return Err(StoreError::Line {
                number,
                error: WireError::NotObject,
            });
        };
        bodies.push(event(number, line, &units)?.body);
    }
    Ok(bodies)
}

/// The unit table of the lines after the first header of `<folder>\run.jsonl`: its lines read
/// one after the other as [`read_run`] reads them, up to and with that header. The product
/// table when the whole lines hold no header (a torn last line is not read).
fn record_units(folder: &Path) -> Result<UnitTable, StoreError> {
    let path = folder.join(RECORD_FILE);
    let file = File::open(&path).map_err(|error| read_error(path.clone(), &error))?;
    let mut reader = BufReader::new(file);
    let mut units = LineUnits::new();
    let mut line = Vec::new();
    let mut number: u64 = 0;
    loop {
        line.clear();
        reader
            .read_until(b'\n', &mut line)
            .map_err(|error| read_error(path.clone(), &error))?;
        // The end of the record, or a torn last line: no header follows.
        let Some(whole) = line.strip_suffix(b"\n") else {
            return Ok(units.into_table());
        };
        number += 1;
        let event = event(number, whole, units.table())?;
        units.passed(&event.body);
        if let EventBody::Header(_) = event.body {
            return Ok(units.into_table());
        }
    }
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

fn read_error(path: PathBuf, error: &io::Error) -> StoreError {
    StoreError::Read {
        detail: error.to_string(),
        path,
    }
}
