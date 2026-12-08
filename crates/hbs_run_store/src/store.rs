//! Creating a run folder, storing inputs and appending record lines (`hbs_run_store.md` 3 to 5),
//! and appending to the attachment files of contract 29c (`hbs_run_store.md` 14).

use crate::units::LineUnits;
use crate::{ATTACHMENTS_FOLDER, INPUTS_FOLDER, RECORD_FILE, StoreError, attachment_path};
use hbs_record::{Event, EventBody, MAX_RECORD_LINE_BYTES, MAX_RECORD_LINES};
use hbs_schema::{Digest, Name, Source};
use hbs_wire::record::encode_line;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::fs::{self, File, OpenOptions};
use std::io::{self, ErrorKind, Write};
use std::path::{Path, PathBuf};

/// The form of `started_utc`: `#` is an ASCII digit, every other byte stands for itself.
const STARTED_UTC_FORM: &[u8; 16] = b"########T######Z";

/// The number of lowercase hex digits of a run id.
const RUN_DIGITS: usize = 8;

/// One run being written: its folder, its record file, the attachment files of its captures
/// and the unit table of the next line. Created only by [`create_run`]; not `Clone`.
#[derive(Debug)]
pub struct RunStore {
    folder: PathBuf,
    run: String,
    /// `<out>\inputs`.
    inputs: PathBuf,
    /// `<folder>\run.jsonl`.
    record: LineFile,
    /// The attachment files this store created, by handle.
    attachments: BTreeMap<Name, LineFile>,
    /// The source every line is stamped with.
    source: Source,
    /// The unit table of the next line (`hbs_run_store.md` 5): the rule `read_run` reads with.
    /// The record's lines move it; an attachment line is written with it as it stands.
    units: LineUnits,
}

/// A file of record lines this store created and appends to: the record or an attachment.
#[derive(Debug)]
struct LineFile {
    path: PathBuf,
    /// Opened for appending only.
    file: File,
    /// The number of lines written, so the `n` of the next one.
    written: u64,
    /// The system's text of the write or flush of a line that failed. Once set, the file
    /// takes no more lines: nothing is written after a torn line.
    failed: Option<String>,
}

impl LineFile {
    fn new(path: PathBuf, file: File) -> LineFile {
        LineFile {
            path,
            file,
            written: 0,
            failed: None,
        }
    }

    /// The `n` of the next line, or [`StoreError::Write`] again when a line of this file
    /// failed before.
    fn next(&self) -> Result<u64, StoreError> {
        match &self.failed {
            Some(detail) => Err(StoreError::Write {
                path: self.path.clone(),
                detail: detail.clone(),
            }),
            None if self.written >= MAX_RECORD_LINES => Err(StoreError::TooManyLines {
                path: self.path.clone(),
                limit: MAX_RECORD_LINES,
            }),
            None => Ok(self.written),
        }
    }

    /// Writes `line`, which ends with its LF, in one write and flushes it, then counts it and
    /// returns its `n`: a line this returned for is whole on disk. A failed write or flush is
    /// [`StoreError::Write`] and leaves the file taking no more lines.
    fn write(&mut self, line: &str) -> Result<u64, StoreError> {
        let done = self
            .file
            .write_all(line.as_bytes())
            .and_then(|()| self.file.sync_data());
        if let Err(error) = done {
            let detail = error.to_string();
            self.failed = Some(detail.clone());
            return Err(StoreError::Write {
                path: self.path.clone(),
                detail,
            });
        }
        let n = self.written;
        self.written = n + 1;
        Ok(n)
    }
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
        inputs,
        record: LineFile::new(record, file),
        attachments: BTreeMap::new(),
        source,
        units: LineUnits::new(),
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
    /// written. A file of that name with other bytes is [`StoreError::Exists`] and stays as
    /// it is. Publication exposes only a complete, flushed temporary file.
    pub fn store_input(&mut self, bytes: &[u8], digest: &Digest) -> Result<PathBuf, StoreError> {
        crate::input::store(&self.inputs, bytes, digest)
    }

    /// Writes one record line: assigns the next `n` (from 0), stamps the store's source,
    /// writes the line and its LF, and returns `n` after the line is on disk. The lines after
    /// the first header written are written with the unit table of that header
    /// (`hbs_wire::record::unit_table`); that header line and the lines before it with the
    /// product table, as [`crate::read_run`] reads them.
    ///
    /// Nothing is written, and the next line keeps this `n`, when the body is a header whose
    /// `target` is not the store's source ([`StoreError::SourceMismatch`]) or when the codec
    /// refuses the event ([`StoreError::Line`] with `n + 1`). When writing or flushing fails
    /// the error is [`StoreError::Write`], and so is every later call, which writes nothing.
    pub fn append(&mut self, body: &EventBody) -> Result<u64, StoreError> {
        let n = self.record.next()?;
        self.check_source(body)?;
        let line = self.line(n, body)?;
        let n = self.record.write(&line)?;
        // Only a line on disk passes: a refused header gives no table.
        self.units.passed(body);
        Ok(n)
    }

    /// Appends one record line to the attachment of the capture `handle`,
    /// `<run folder>\attachments\<handle>.jsonl`, and returns its `n` after the line is on disk
    /// (`hbs_run_store.md` 14.2). Each attachment counts its own lines from 0; the record's
    /// numbers are not used. The first call for a handle creates `attachments\` when it is not
    /// there, and the file, exclusively; a later call with the same handle (a name used again
    /// after its `stop`) appends to that file and goes on counting.
    ///
    /// The rules of [`RunStore::append`] hold for each attachment file: the store's source;
    /// the record's unit table as it stands (that of the record's first header once that line
    /// is on disk; a header in an attachment gives no table); nothing written, and this `n`
    /// kept, for [`StoreError::SourceMismatch`] and for a line the codec refuses
    /// ([`StoreError::Line`] with `n + 1` of the file); and after a failed write or flush the
    /// file takes no more lines ([`StoreError::Write`]) while the record and the other
    /// attachments go on.
    ///
    /// A handle that is a device name of Windows is [`StoreError::InvalidName`] and nothing is
    /// opened. A file of the handle's name that this store did not create (on a file system
    /// that does not tell case apart, also the file of the same handle in another case) is
    /// [`StoreError::Exists`] and stays as it is. A folder or file that cannot be created is
    /// [`StoreError::Create`].
    pub fn append_attachment(
        &mut self,
        handle: &Name,
        body: &EventBody,
    ) -> Result<u64, StoreError> {
        let path = attachment_path(&self.folder, handle)?;
        let n = match self.attachments.get(handle) {
            Some(attachment) => attachment.next()?,
            None => 0,
        };
        self.check_source(body)?;
        let line = self.line(n, body)?;
        let attachment = match self.attachments.entry(handle.clone()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => entry.insert(create_attachment(&self.folder, path)?),
        };
        attachment.write(&line)
    }

    /// [`StoreError::SourceMismatch`] when `body` is a header whose `target` is not the store's
    /// source.
    fn check_source(&self, body: &EventBody) -> Result<(), StoreError> {
        match body {
            EventBody::Header(header) if header.target != self.source => {
                Err(StoreError::SourceMismatch)
            }
            _ => Ok(()),
        }
    }

    /// The line of `body` as the `n`-th line of its file, with its LF: the store's source, the
    /// unit table of the next line. A refused event is [`StoreError::Line`] with `n + 1`.
    fn line(&self, n: u64, body: &EventBody) -> Result<String, StoreError> {
        let event = Event {
            n,
            source: self.source,
            body: body.clone(),
            redacted: None,
        };
        let mut line =
            encode_line(&event, self.units.table()).map_err(|error| StoreError::Line {
                number: n + 1,
                error,
            })?;
        line.push('\n');
        if line.len() > MAX_RECORD_LINE_BYTES {
            return Err(StoreError::LineTooLong {
                number: n + 1,
                limit: MAX_RECORD_LINE_BYTES,
            });
        }
        Ok(line)
    }
}

/// Creates the attachment file `path` of a run folder exclusively, and the folder
/// `attachments\` first when it is not there.
fn create_attachment(folder: &Path, path: PathBuf) -> Result<LineFile, StoreError> {
    let attachments = folder.join(ATTACHMENTS_FOLDER);
    match fs::create_dir(&attachments) {
        Ok(()) => {}
        // Made for an earlier handle of this run. The files in it are created exclusively, so
        // whatever else is there is neither opened nor written.
        Err(error) if error.kind() == ErrorKind::AlreadyExists && attachments.is_dir() => {}
        Err(error) => return Err(create_error(&attachments, &error)),
    }
    match OpenOptions::new().append(true).create_new(true).open(&path) {
        Ok(file) => Ok(LineFile::new(path, file)),
        Err(error) if error.kind() == ErrorKind::AlreadyExists => Err(StoreError::Exists { path }),
        Err(error) => Err(create_error(&path, &error)),
    }
}

/// `<started_utc>-<run>`, or [`StoreError::InvalidName`] when either is not of its form.
pub(crate) fn folder_name(started_utc: &str, run: &str) -> Result<String, StoreError> {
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

#[cfg(test)]
mod limits {
    use super::*;

    /// Catches checking the ceiling after write, rejecting the last slot, or sharing counts.
    #[test]
    fn each_file_accepts_its_last_slot_and_never_writes_after_the_ceiling() {
        let root = hbs_testkit::scratch_dir("record-ceiling");
        let mut store =
            create_run(&root, "20261120T010203Z", "00000001", Source::Simulated).unwrap();
        // Inject the existing prefix's count; a million sync_data calls would test the disk.
        store.record.written = MAX_RECORD_LINES - 1;
        assert_eq!(store.append(&EventBody::Tail), Ok(MAX_RECORD_LINES - 1));
        let record_path = store.folder().join(RECORD_FILE);
        let before = fs::read(&record_path).unwrap();
        for _ in 0..2 {
            assert_eq!(
                store.append(&EventBody::Tail),
                Err(StoreError::TooManyLines {
                    path: record_path.clone(),
                    limit: MAX_RECORD_LINES
                })
            );
            assert_eq!(fs::read(&record_path).unwrap(), before);
        }
        let handle = Name::new("example").unwrap();
        assert_eq!(store.append_attachment(&handle, &EventBody::Tail), Ok(0));
        store.attachments.get_mut(&handle).unwrap().written = MAX_RECORD_LINES - 1;
        assert_eq!(
            store.append_attachment(&handle, &EventBody::Tail),
            Ok(MAX_RECORD_LINES - 1)
        );
        let path = attachment_path(store.folder(), &handle).unwrap();
        let before = fs::read(&path).unwrap();
        assert_eq!(
            store.append_attachment(&handle, &EventBody::Tail),
            Err(StoreError::TooManyLines {
                path: path.clone(),
                limit: MAX_RECORD_LINES
            })
        );
        assert_eq!(fs::read(path).unwrap(), before);
        drop(store);
        fs::remove_dir_all(root).unwrap();
    }
}
