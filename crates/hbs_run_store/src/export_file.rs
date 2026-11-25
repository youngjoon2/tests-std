//! The file a person chose for a record's export (FX-RES, judgment 97; FR-UXB-34). The bytes are
//! `hbs_record::export`'s and come from the caller; this writes them in one atomic save beside
//! the chosen name and never over a file nobody was asked about (`hbs_run_store.md`, "FX-RES").
use hbs_files::{SaveBaseline, SaveFailure, SaveStep, SaveVersion, prepare_save, save_file};
use std::path::{Path, PathBuf};

/// The bytes a file held at the chosen path when the export found it there (an opaque version
/// of all its bytes, not an input digest). Handing it back to [`write_export`] replaces exactly
/// those bytes: a file that changed since is found again, not overwritten.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExportVersion(SaveVersion);

/// The step of the save that failed: reading the file already at the name to compare it, writing
/// and syncing the temporary file beside it, or putting that file in the name's place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportStep {
    Compare,
    WriteTemporary,
    Replace,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExportWriteError {
    /// A file is at the path, or appeared there, or changed since its version was seen: nothing
    /// was written. `version` is its bytes now.
    Exists { version: ExportVersion },
    /// The save failed at `step`; `detail` is the system's text. `leftover` is a temporary file
    /// the save made and could not remove, with the system's text of that failure.
    Write {
        path: PathBuf,
        step: ExportStep,
        detail: String,
        leftover: Option<(PathBuf, String)>,
    },
}

/// Writes `bytes` at `path` as one file. Without `replace` a file already at the path is not
/// touched: the answer is [`ExportWriteError::Exists`] with its version, for the caller to ask
/// the person. With the version the person agreed to replace, those bytes are replaced; a file
/// that changed since is `Exists` again with its new version. A file that was seen and is gone
/// by now is no file to replace: the export is written as a new one. The folder must exist.
pub fn write_export(
    path: &Path,
    bytes: &[u8],
    replace: Option<&ExportVersion>,
) -> Result<(), ExportWriteError> {
    let save = |baseline: SaveBaseline<'_>| {
        prepare_save(path)
            .and_then(|target| save_file(target, bytes, baseline))
            .map_err(|failure| answer(path, failure))
    };
    match replace {
        None => save(SaveBaseline::Absent),
        Some(seen) => match save(SaveBaseline::Seen(&seen.0)) {
            Err(ExportWriteError::Exists { version }) if version.0.is_missing() => {
                save(SaveBaseline::Absent)
            }
            other => other,
        },
    }
}

fn answer(path: &Path, failure: SaveFailure) -> ExportWriteError {
    match failure {
        SaveFailure::ChangedOnDisk { disk } => ExportWriteError::Exists {
            version: ExportVersion(disk),
        },
        SaveFailure::Step {
            step,
            failure,
            leftover,
        } => ExportWriteError::Write {
            path: path.to_path_buf(),
            step: match step {
                SaveStep::Compare => ExportStep::Compare,
                SaveStep::WriteTemporary => ExportStep::WriteTemporary,
                SaveStep::Replace => ExportStep::Replace,
            },
            detail: failure.detail,
            leftover: leftover.map(|left| (left.path, left.failure.detail)),
        },
    }
}
