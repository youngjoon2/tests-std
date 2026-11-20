//! Run folders: the input store and the record files of a run (contract 19, store part).
//!
//! The description document is `docs/interfaces/hbs_run_store.md`. This is the contract
//! skeleton: the types and the two accessors are real. Creating a run, storing an input,
//! appending a line and reading a record answer with [`StoreError::NotInThisStage`] until the
//! stage-1 implementation package fills them.
//!
//! The store writes lines through `hbs_wire::record` and never rewrites or deletes a run.

use hbs_record::{Event, EventBody};
use hbs_schema::{Digest, Source};
use hbs_wire::WireError;
use std::path::{Path, PathBuf};

/// Why the store could not create, write or read. Every variant names the path or the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreError {
    /// A folder or file could not be created. `detail` is the system's text.
    Create { path: PathBuf, detail: String },
    /// The run folder, or an input file with other bytes, already exists. Nothing was
    /// reused or overwritten.
    Exists { path: PathBuf },
    /// A write or flush failed, or an earlier one did and the record takes no more lines.
    Write { path: PathBuf, detail: String },
    /// A record could not be read. `detail` is the system's text.
    Read { path: PathBuf, detail: String },
    /// Line `number` (from 1) of a record is not a record line.
    Line { number: u64, error: WireError },
    /// Line `number` (from 1) of a record holds members this version does not know.
    UnknownFields { number: u64, fields: Vec<String> },
    /// A header whose `target` is not the source the store was created with.
    SourceMismatch,
    /// `started_utc` or `run` is not of the form the folder name needs; `name` is the two
    /// joined as they were given.
    InvalidName { name: String },
    /// The bytes given to `store_input` do not have the digest given with them.
    DigestMismatch { expected: Digest, actual: Digest },
    /// Skeleton only. Removed by the stage-1 implementation package of this crate.
    NotInThisStage,
}

/// One run being written: its folder, its record file and the next line number. Created only
/// by [`create_run`]; not `Clone`.
#[derive(Debug)]
pub struct RunStore {
    folder: PathBuf,
    run: String,
}

/// Creates `<out>\<started_utc>-<run>\` exclusively, with an empty `run.jsonl`, and the shared
/// input folder `<out>\inputs\` if it is not there. Every line the store writes carries
/// `source`.
pub fn create_run(
    out: &Path,
    started_utc: &str,
    run: &str,
    source: Source,
) -> Result<RunStore, StoreError> {
    let _ = (out, started_utc, run, source);
    Err(StoreError::NotInThisStage)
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
    pub fn store_input(&mut self, bytes: &[u8], digest: &Digest) -> Result<PathBuf, StoreError> {
        let _ = (bytes, digest);
        Err(StoreError::NotInThisStage)
    }

    /// Writes one record line: assigns the next `n` (from 0), stamps the store's source,
    /// writes the line and its LF, and returns `n` after the line is on disk.
    pub fn append(&mut self, body: &EventBody) -> Result<u64, StoreError> {
        let _ = body;
        Err(StoreError::NotInThisStage)
    }
}

/// A record as read back: every complete line as an event, and the bytes after the last LF
/// as they are (a torn last line), `None` when the file ends with LF or is empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRecord {
    pub events: Vec<Event>,
    pub trailing: Option<Vec<u8>>,
}

/// Reads `<folder>\run.jsonl`.
pub fn read_run(folder: &Path) -> Result<RunRecord, StoreError> {
    let _ = folder;
    Err(StoreError::NotInThisStage)
}
