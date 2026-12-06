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
//!   <started_utc>-<run>\attachments\<handle>.jsonl     contract 29c: the lines of a capture
//! ```
//!
//! The store writes record lines through `hbs_wire::record` and reads them back the same way,
//! with the unit table of the record's own header. An attachment holds lines of the same shape,
//! numbered within its file, in the same table. The store does not look at what a line says
//! (the order of the kinds, and when reading `n` and the source: that is `hbs_record::fold`),
//! never reuses an existing run and leaves shared inputs intact. Only explicit selected-run cleanup
//! removes a run and its attachments. The caller chooses the run id and start time. A record's
//! export goes to a file the person chose, written by [`write_export`] (FX-RES).

// The artifacts of a run and the host's measure of them (contract change P3-C2, ADR 0061).
pub mod artifacts;
mod cleanup;
#[cfg(windows)]
pub use cleanup::delete_selected;
mod export_file;
mod input;
mod read;
mod stage_three;
mod store;
mod units;

use hbs_record::Event;
use hbs_schema::{Digest, Name};
use hbs_wire::WireError;
use std::path::{Path, PathBuf};

pub use cleanup::{CleanupError, RunSelection, select_run};
pub use export_file::{ExportStep, ExportVersion, ExportWriteError, write_export};
pub use read::{AttachmentLine, read_attachment, read_attachment_lines, read_run};
pub use stage_three::{
    FoldedRun, ListedRun, RunEntry, TornLine, fold_run, fold_run_to_torn, fold_run_with,
    list_run_folders, read_input,
};
pub use store::{RunStore, create_run};

/// Why the store could not create, write or read. Every variant names the path or the line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreError {
    /// Reading/folding a complete record line failed; no later line was skipped over it.
    Fold {
        error: hbs_record::FoldError,
    },
    /// Writing or reading another line would exceed the per-file record limit.
    TooManyLines {
        path: PathBuf,
        limit: u64,
    },
    LineTooLong {
        number: u64,
        limit: usize,
    },
    MissingLf {
        number: u64,
        raw: Vec<u8>,
    },
    /// A folder of `out`, the record file of a new run, the folder `attachments\` of a run or
    /// the attachment file of a handle could not be created. `detail` is the system's text.
    Create {
        path: PathBuf,
        detail: String,
    },
    /// The run folder, an input file with other bytes, or an attachment file this store did
    /// not create already exists. Nothing was reused or overwritten.
    Exists {
        path: PathBuf,
    },
    /// Creating, writing or flushing an input, a record line or an attachment line failed,
    /// or an earlier line of that file failed so and the file takes no more lines.
    Write {
        path: PathBuf,
        detail: String,
    },
    /// A record, an attachment or a stored input could not be read. `detail` is the system's
    /// text.
    Read {
        path: PathBuf,
        detail: String,
    },
    /// Line `number` (from 1) of a record or of an attachment is not a record line
    /// (reading), or the event that would be line `number` of its file cannot be written
    /// (writing).
    Line {
        number: u64,
        error: WireError,
    },
    /// Line `number` (from 1) of a record or of an attachment holds members this version
    /// does not know.
    UnknownFields {
        number: u64,
        fields: Vec<String>,
    },
    /// A header whose `target` is not the source the store was created with.
    SourceMismatch,
    /// `started_utc` or `run` is not of the form the folder name needs (`name` is the two
    /// joined as they were given), or a capture handle is a name Windows keeps for a device
    /// (`name` is the handle).
    InvalidName {
        name: String,
    },
    /// The bytes given to `store_input` do not have the digest given with them.
    DigestMismatch {
        expected: Digest,
        actual: Digest,
    },
}

/// All decoded lines of a complete byte stream. A run without a tail event may still be folded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunRecord {
    pub events: Vec<Event>,
}

/// The file name of the record in a run folder.
const RECORD_FILE: &str = "run.jsonl";

/// The name of the shared input folder in `out`.
const INPUTS_FOLDER: &str = "inputs";

/// The name of the folder of the attachment files in a run folder.
const ATTACHMENTS_FOLDER: &str = "attachments";

/// The names Windows keeps for devices, in lowercase. A file name that is one of them, with or
/// without an extension and in any case, names the device and not a file: `nul.jsonl` would
/// swallow the lines, `com1.jsonl` would open a serial port. `com` and `lpt` with one ASCII
/// digit are kept as well ([`is_device_name`]).
const DEVICE_NAMES: [&str; 4] = ["con", "prn", "aux", "nul"];

/// The stems Windows keeps for numbered devices: the stem and one ASCII digit is a device.
const NUMBERED_DEVICE_STEMS: [&str; 2] = ["com", "lpt"];

/// `<folder>\attachments\<handle>.jsonl` (`hbs_run_store.md` 14.2), or
/// [`StoreError::InvalidName`] with the handle when the handle is a device name: neither side
/// of the store opens a device for a capture.
fn attachment_path(folder: &Path, handle: &Name) -> Result<PathBuf, StoreError> {
    let text = handle.as_str();
    if is_device_name(text) {
        return Err(StoreError::InvalidName {
            name: text.to_owned(),
        });
    }
    Ok(folder
        .join(ATTACHMENTS_FOLDER)
        .join(format!("{text}.jsonl")))
}

/// Whether `text` is a device name of Windows in any case: one of [`DEVICE_NAMES`], or a stem
/// of [`NUMBERED_DEVICE_STEMS`] followed by one ASCII digit. A handle is an identifier, so it
/// holds no dot and the whole handle is the part of the file name Windows looks at.
fn is_device_name(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    let numbered = NUMBERED_DEVICE_STEMS.into_iter().any(|stem| {
        lower.strip_prefix(stem).is_some_and(|digit| {
            digit.len() == 1 && digit.bytes().all(|byte| byte.is_ascii_digit())
        })
    });
    numbered || DEVICE_NAMES.contains(&lower.as_str())
}

#[cfg(test)]
mod tests {
    use super::is_device_name;

    /// The whole list of device names, which the integration tests cannot try on a file system
    /// without opening a device when the check is wrong (`tests/attachments` tries `nul`).
    /// The slips it catches: a device name left out, a case not folded, a stem with two digits
    /// or none taken for a device, and a name that only begins like one refused.
    #[test]
    fn the_device_names_of_windows_in_any_case_and_nothing_else() {
        let mut devices: Vec<String> = ["con", "prn", "aux", "nul"]
            .into_iter()
            .map(str::to_owned)
            .collect();
        for stem in ["com", "lpt"] {
            devices.extend((0..10).map(|digit| format!("{stem}{digit}")));
        }
        assert_eq!(devices.len(), 24);
        for device in &devices {
            let upper = device.to_ascii_uppercase();
            let mixed: String = device
                .chars()
                .enumerate()
                .map(|(place, letter)| {
                    if place % 2 == 0 {
                        letter.to_ascii_uppercase()
                    } else {
                        letter
                    }
                })
                .collect();
            for text in [device.as_str(), upper.as_str(), mixed.as_str()] {
                assert!(is_device_name(text), "{text}");
            }
        }
        for text in [
            "", "co", "conx", "xcon", "nul_", "null", "console", "com", "lpt", "com10", "lpt00",
            "com_1", "auxx", "prn1", "trace",
        ] {
            assert!(!is_device_name(text), "{text}");
        }
    }
}
