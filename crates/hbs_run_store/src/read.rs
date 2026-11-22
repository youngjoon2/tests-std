//! A common line reader for collected and incremental records and attachments.

use crate::units::LineUnits;
use crate::{RECORD_FILE, RunRecord, StoreError, attachment_path};
use hbs_record::{Event, EventBody, MAX_RECORD_LINES};
use hbs_schema::{Name, UnitTable};
use hbs_wire::WireError;
use hbs_wire::record::decode_line;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::path::{Path, PathBuf};

pub fn read_run(folder: &Path) -> Result<RunRecord, StoreError> {
    let mut lines = Lines::open(folder.join(RECORD_FILE))?;
    let mut units = LineUnits::new();
    let mut events = Vec::new();
    while let Some(event) = lines.next(units.table())? {
        units.passed(&event.body);
        events.push(event);
    }
    Ok(RunRecord {
        events,
        trailing: lines.trailing,
    })
}

pub fn read_attachment(folder: &Path, handle: &Name) -> Result<Vec<EventBody>, StoreError> {
    let path = attachment_path(folder, handle)?;
    let units = record_units(folder)?;
    let mut lines = Lines::open(path)?;
    let mut bodies = Vec::new();
    while let Some(event) = lines.next(&units)? {
        bodies.push(event.body);
    }
    if lines.trailing.is_some() {
        return Err(StoreError::Line {
            number: lines.number + 1,
            error: WireError::NotObject,
        });
    }
    Ok(bodies)
}

fn record_units(folder: &Path) -> Result<UnitTable, StoreError> {
    let mut lines = Lines::open(folder.join(RECORD_FILE))?;
    let mut units = LineUnits::new();
    while let Some(event) = lines.next(units.table())? {
        units.passed(&event.body);
        if matches!(event.body, EventBody::Header(_)) {
            break;
        }
    }
    Ok(units.into_table())
}

pub(crate) struct Lines {
    reader: BufReader<File>,
    path: PathBuf,
    buffer: Vec<u8>,
    number: u64,
    ended: bool,
    pub(crate) trailing: Option<Vec<u8>>,
}

impl Lines {
    pub(crate) fn open(path: PathBuf) -> Result<Self, StoreError> {
        let file = File::open(&path).map_err(|error| read_error(&path, error))?;
        Ok(Self {
            reader: BufReader::new(file),
            path,
            buffer: Vec::new(),
            number: 0,
            ended: false,
            trailing: None,
        })
    }

    pub(crate) fn next(&mut self, units: &UnitTable) -> Result<Option<Event>, StoreError> {
        if self.ended {
            return Ok(None);
        }
        self.buffer.clear();
        self.reader
            .read_until(b'\n', &mut self.buffer)
            .map_err(|error| read_error(&self.path, error))?;
        let Some(line) = self.buffer.strip_suffix(b"\n") else {
            self.ended = true;
            if !self.buffer.is_empty() {
                self.trailing = Some(std::mem::take(&mut self.buffer));
            }
            return Ok(None);
        };
        if self.number >= MAX_RECORD_LINES {
            return Err(StoreError::TooManyLines {
                path: self.path.clone(),
                limit: MAX_RECORD_LINES,
            });
        }
        self.number += 1;
        let text = std::str::from_utf8(line).map_err(|_| StoreError::Line {
            number: self.number,
            error: WireError::NotObject,
        })?;
        let received = decode_line(text, units).map_err(|error| StoreError::Line {
            number: self.number,
            error,
        })?;
        if !received.unknown_fields.is_empty() {
            return Err(StoreError::UnknownFields {
                number: self.number,
                fields: received.unknown_fields,
            });
        }
        Ok(Some(received.value))
    }
}

pub(crate) fn read_error(path: &Path, error: io::Error) -> StoreError {
    StoreError::Read {
        path: path.to_path_buf(),
        detail: error.to_string(),
    }
}

#[cfg(test)]
mod limits {
    use super::*;

    /// Catches decoding the line beyond the ceiling and treating a complete bad line as torn.
    #[test]
    fn reader_checks_the_last_slot_before_decoding_a_further_complete_line() {
        let root = hbs_testkit::scratch_dir("read-ceiling");
        let path = root.join("example.jsonl");
        // Independent hand bytes, not the writer's output.
        let cases = include_str!("../../../fixtures/s3/runs/storage-errors.lines");
        let last = cases.lines().nth(1).unwrap();
        std::fs::write(&path, format!("{last}\ninvalid\n")).unwrap();
        let mut reader = Lines::open(path.clone()).unwrap();
        reader.number = MAX_RECORD_LINES - 1;
        let event = reader.next(&UnitTable::product()).unwrap().unwrap();
        assert_eq!(event.n, MAX_RECORD_LINES - 1);
        assert_eq!(
            reader.next(&UnitTable::product()),
            Err(StoreError::TooManyLines {
                path,
                limit: MAX_RECORD_LINES
            })
        );
        drop(reader);
        std::fs::remove_dir_all(root).unwrap();
    }
}
