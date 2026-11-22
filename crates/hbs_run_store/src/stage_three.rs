//! Contract 53 storage surfaces. No filesystem operation precedes the stage boundary.

use crate::StoreError;
use hbs_record::{Header, RunResult};
use hbs_schema::Digest;
use std::path::{Path, PathBuf};

/// One run folder in filename order, not a claim that its record is complete or valid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunEntry {
    pub folder: PathBuf,
    pub started_utc: String,
    pub run: String,
}

/// Result read incrementally, with metadata from its own header and an unconsumed torn
/// final line. It does not retain a second in-memory copy of all events.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldedRun {
    pub header: Header,
    pub result: RunResult,
    pub trailing: Option<Vec<u8>>,
}

/// Lists run folders under the caller's output root in ascending filename order.
pub fn list_runs(_out: &Path) -> Result<Vec<RunEntry>, StoreError> {
    Err(StoreError::NotInThisStage)
}

/// Reads one content-addressed input and checks its digest before returning any bytes.
pub fn read_input(_out: &Path, _digest: &Digest) -> Result<Vec<u8>, StoreError> {
    Err(StoreError::NotInThisStage)
}

/// Streams run.jsonl through RecordFold using the header's unit table.
pub fn fold_run(_folder: &Path) -> Result<FoldedRun, StoreError> {
    Err(StoreError::NotInThisStage)
}
