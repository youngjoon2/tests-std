//! Creating a run folder, storing inputs and appending record lines (`hbs_run_store.md` 3 to 5),
//! and the attachment files of contract 29c (`hbs_run_store.md` 14, stage stub).

use crate::{INPUTS_FOLDER, RECORD_FILE, StoreError};
use hbs_record::{Event, EventBody};
use hbs_schema::{Digest, Name, Source, UnitTable};
use hbs_wire::record::{encode_line, unit_table};
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// The form of `started_utc`: `#` is an ASCII digit, every other byte stands for itself.
const STARTED_UTC_FORM: &[u8; 16] = b"########T######Z";

/// The number of lowercase hex digits of a run id.
const RUN_DIGITS: usize = 8;

/// One run being written: its folder, its record file and the next line number. Created only
/// by [`create_run`]; not `Clone`.
#[derive(Debug)]
pub struct RunStore {
    folder: PathBuf,
    run: String,
    /// `<folder>\run.jsonl`.
    record: PathBuf,
    /// `<out>\inputs`.
    inputs: PathBuf,
    /// The record, opened for appending only.
    file: File,
    /// The source every line is stamped with.
    source: Source,
    /// The number of lines written, so the `n` of the next one.
    written: u64,
    /// The unit table the lines are written with: the product table until a header is
    /// written, then the table of the first header written (`hbs_run_store.md` 5).
    units: UnitTable,
    /// Whether a header line was written, so `units` is that header's.
    header_written: bool,
    /// The system's text of the write or flush of a line that failed. Once set, the record
    /// takes no more lines: nothing is written after a torn line.
    failed: Option<String>,
}

/// Creates `<out>\<started_utc>-<run>\` exclusively, with an empty `run.jsonl`, and the shared
/// input folder `<out>\inputs\` if it is not there. Every line the store writes carries
/// `source`.
///
/// `started_utc` must be `YYYYMMDDThhmmssZ` (only the form is checked, not the calendar) and
/// `run` eight lowercase hex digits; otherwise nothing is created and the error is
/// [`StoreError::InvalidName`]. So the folder name cannot point outside `out`. An existing run
/// folder is [`StoreError::Exists`] and is neither opened nor written.
pub fn create_run(
    out: &Path,
    started_utc: &str,
    run: &str,
    source: Source,
) -> Result<RunStore, StoreError> {
    let name = folder_name(started_utc, run)?;
    fs::create_dir_all(out).map_err(|error| create_error(out, &error))?;
    let inputs = out.join(INPUTS_FOLDER);
    fs::create_dir_all(&inputs).map_err(|error| create_error(&inputs, &error))?;
    let folder = out.join(name);
    match fs::create_dir(&folder) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {
            return Err(StoreError::Exists { path: folder });
        }
        Err(error) => return Err(create_error(&folder, &error)),
    }
    let record = folder.join(RECORD_FILE);
    let file = OpenOptions::new()
        .append(true)
        .create_new(true)
        .open(&record)
        .map_err(|error| create_error(&record, &error))?;
    Ok(RunStore {
        folder,
        run: run.to_owned(),
        record,
        inputs,
        file,
        source,
        written: 0,
        units: UnitTable::product(),
        header_written: false,
        failed: None,
    })
}

impl RunStore {
    /// The run folder `<out>\<started_utc>-<run>`.
    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// The run id the caller gave.
    pub fn run(&self) -> &str {
        &self.run
    }

    /// Stores the exact bytes of one input at `<out>\inputs\<64 hex of digest>` and returns that
    /// path. Equal bytes already there: nothing is written.
    ///
    /// Bytes whose digest is not `digest` are [`StoreError::DigestMismatch`] and nothing is
    /// written. A file of that name with other bytes (another run's input written halfway, for
    /// one) is [`StoreError::Exists`] and stays as it is.
    pub fn store_input(&mut self, bytes: &[u8], digest: &Digest) -> Result<PathBuf, StoreError> {
        let actual = hbs_files::digest(bytes);
        if actual != *digest {
            return Err(StoreError::DigestMismatch {
                expected: digest.clone(),
                actual,
            });
        }
        let path = self.inputs.join(digest.hex());
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => match file.write_all(bytes).and_then(|()| file.sync_data()) {
                Ok(()) => Ok(path),
                Err(error) => Err(write_error(path, &error)),
            },
            Err(error) if error.kind() == ErrorKind::AlreadyExists => match fs::read(&path) {
                Ok(held) if held == bytes => Ok(path),
                Ok(_) => Err(StoreError::Exists { path }),
                Err(error) => Err(StoreError::Read {
                    detail: error.to_string(),
                    path,
                }),
            },
            Err(error) => Err(write_error(path, &error)),
        }
    }

    /// Writes one record line: assigns the next `n` (from 0), stamps the store's source,
    /// writes the line and its LF, and returns `n` after the line is on disk. The line is
    /// written with the unit table of the first header written, the product table before it
    /// (`hbs_wire::record::unit_table`); that header line is written with its own table.
    ///
    /// Nothing is written, and the next line keeps this `n`, when the body is a header whose
    /// `target` is not the store's source ([`StoreError::SourceMismatch`]) or when the codec
    /// refuses the event ([`StoreError::Line`] with `n + 1`). When writing or flushing fails
    /// the error is [`StoreError::Write`], and so is every later call, which writes nothing.
    pub fn append(&mut self, body: &EventBody) -> Result<u64, StoreError> {
        if let Some(detail) = &self.failed {
            return Err(StoreError::Write {
                path: self.record.clone(),
                detail: detail.clone(),
            });
        }
        if let EventBody::Header(header) = body
            && header.target != self.source
        {
            return Err(StoreError::SourceMismatch);
        }
        let n = self.written;
        let event = Event {
            n,
            source: self.source,
            body: body.clone(),
        };
        // The first header gives the table. The problems of its declarations need no place
        // here: a symbol the table leaves out is refused on the line that uses it.
        let header_units = match body {
            EventBody::Header(header) if !self.header_written => Some(unit_table(header).0),
            _ => None,
        };
        let units = header_units.as_ref().unwrap_or(&self.units);
        let mut line = encode_line(&event, units).map_err(|error| StoreError::Line {
            number: n + 1,
            error,
        })?;
        line.push('\n');
        // The line and its LF in one write, then flushed: a line `append` returned for is
        // whole on disk.
        let done = self
            .file
            .write_all(line.as_bytes())
            .and_then(|()| self.file.sync_data());
        if let Err(error) = done {
            let detail = error.to_string();
            self.failed = Some(detail.clone());
            return Err(StoreError::Write {
                path: self.record.clone(),
                detail,
            });
        }
        self.written = n + 1;
        if let Some(units) = header_units {
            self.units = units;
            self.header_written = true;
        }
        Ok(n)
    }

    /// Appends one record-shaped line to the attachment of the capture `handle`,
    /// `<run folder>\attachments\<handle>.jsonl`, creating the file on the first call, and
    /// returns its `n`, counted within the file from 0 (`hbs_run_store.md` 14).
    ///
    /// Stage stub (plan C-1): [`StoreError::NotInThisStage`]; nothing is created or written.
    /// S2-N13 gives the body.
    pub fn append_attachment(
        &mut self,
        _handle: &Name,
        _body: &EventBody,
    ) -> Result<u64, StoreError> {
        Err(StoreError::NotInThisStage)
    }
}

/// `<started_utc>-<run>`, or [`StoreError::InvalidName`] when either is not of its form.
fn folder_name(started_utc: &str, run: &str) -> Result<String, StoreError> {
    let name = format!("{started_utc}-{run}");
    let utc = started_utc.len() == STARTED_UTC_FORM.len()
        && started_utc
            .bytes()
            .zip(STARTED_UTC_FORM)
            .all(|(byte, form)| match form {
                b'#' => byte.is_ascii_digit(),
                _ => byte == *form,
            });
    let id = run.len() == RUN_DIGITS
        && run
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte));
    if utc && id {
        Ok(name)
    } else {
        Err(StoreError::InvalidName { name })
    }
}

fn create_error(path: &Path, error: &io::Error) -> StoreError {
    StoreError::Create {
        path: path.to_owned(),
        detail: error.to_string(),
    }
}

fn write_error(path: PathBuf, error: &io::Error) -> StoreError {
    StoreError::Write {
        path,
        detail: error.to_string(),
    }
}
