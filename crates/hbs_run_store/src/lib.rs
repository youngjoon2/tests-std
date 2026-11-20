//! Run folders: the input store and the record files of a run (contract 19, store part).
//!
//! The description document is `docs/interfaces/hbs_run_store.md`. Under the parent folder
//! `out` the store creates one run folder per run, exclusively, with its record `run.jsonl`;
//! beside the run folders it keeps the shared input folder `inputs\`, where every input file
//! is stored once under the hex digits of its digest:
//!
//! ```text
//! <out>\
//!   inputs\<64 hex>
//!   <started_utc>-<run>\run.jsonl
//!   <started_utc>-<run>\attachments\<handle>.jsonl     contract 29c, stage stub
//! ```
//!
//! The store writes record lines through `hbs_wire::record` and reads them back the same way.
//! It does not look at what a line says (the order of the kinds, and when reading `n` and the
//! source: that is `hbs_record::fold`), never rewrites or deletes a run folder or an input,
//! and does not choose the run id or the start time (the caller does).

mod read;
mod store;
mod units;

use hbs_record::Event;
use hbs_schema::Digest;
use hbs_wire::WireError;
use std::path::PathBuf;

pub use read::{read_attachment, read_run};
pub use store::{RunStore, create_run};

/// Why the store could not create, write or read. Every variant names the path or the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreError {
    /// A folder of `out` or the record file of a new run could not be created. `detail` is
    /// the system's text.
    Create { path: PathBuf, detail: String },
    /// The run folder, or an input file with other bytes, already exists. Nothing was
    /// reused or overwritten.
    Exists { path: PathBuf },
    /// Creating, writing or flushing an input or a record line failed, or an earlier record
    /// line failed so and the record takes no more lines.
    Write { path: PathBuf, detail: String },
    /// A record or a stored input could not be read. `detail` is the system's text.
    Read { path: PathBuf, detail: String },
    /// Line `number` (from 1) of a record is not a record line (reading), or the event that
    /// would be line `number` cannot be written (writing).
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
    /// The stage stub (plan C-1) of the attachment functions of contract 29c
    /// (`hbs_run_store.md` 14): nothing was created, written or read.
    NotInThisStage,
}

/// A record as read back: every complete line as an event, and the bytes after the last LF
/// as they are (a torn last line), `None` when the file ends with LF or is empty.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRecord {
    pub events: Vec<Event>,
    pub trailing: Option<Vec<u8>>,
}

/// The file name of the record in a run folder.
const RECORD_FILE: &str = "run.jsonl";

/// The name of the shared input folder in `out`.
const INPUTS_FOLDER: &str = "inputs";
