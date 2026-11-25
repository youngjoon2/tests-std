//! Contract 53: metadata listing, verified immutable inputs and incremental record results.

use crate::read::{Lines, read_error};
use crate::{INPUTS_FOLDER, RECORD_FILE, StoreError};
use hbs_record::{EventBody, FoldError, Header, RecordFold, RunResult};
use hbs_schema::Digest;
use std::fs;
use std::path::{Path, PathBuf};

/// One run folder in filename order, not a claim that its record is complete or valid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RunEntry {
    pub folder: PathBuf,
    pub started_utc: String,
    pub run: String,
}

/// Result read incrementally with metadata from its own header. Only complete lines are folded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoldedRun {
    pub header: Header,
    pub result: RunResult,
    /// The last line when it ends without its LF (judgment D-11), only from
    /// [`fold_run_to_torn`]; [`fold_run`] and [`fold_run_with`] refuse such a record.
    pub torn: Option<TornLine>,
}

/// A last record line without its LF: it was being written when the writer stopped. Its bytes
/// are kept as read and are not decoded; `number` counts from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TornLine {
    pub number: u64,
    pub raw: Vec<u8>,
}

/// One folder of an output root as [`list_run_folders`] finds it: a run folder, or a folder
/// that cannot be read as one (judgment D-12) with the reason; the other runs stay listed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ListedRun {
    Run(RunEntry),
    Unreadable { folder: PathBuf, error: StoreError },
}

/// Lists run folders under the caller's output root in ascending filename order. A folder
/// whose name is not a run folder's fails the whole listing; [`list_run_folders`] lists it as
/// its own unreadable item instead.
pub fn list_runs(out: &Path) -> Result<Vec<RunEntry>, StoreError> {
    list_run_folders(out)?
        .into_iter()
        .map(|listed| match listed {
            ListedRun::Run(entry) => Ok(entry),
            ListedRun::Unreadable { error, .. } => Err(error),
        })
        .collect()
}

/// Lists every folder under the caller's output root except `inputs` and the deletion folder:
/// the run folders in ascending filename order (start, then run), then the folders whose name
/// or kind cannot be read as a run folder's, in the order of their names, each with its reason
/// (judgment D-12). Plain files are not runs and are left out. Only a failure to read the root
/// itself, or to go on reading its entries, fails the listing.
pub fn list_run_folders(out: &Path) -> Result<Vec<ListedRun>, StoreError> {
    let entries = fs::read_dir(out).map_err(|error| read_error(out, error))?;
    let mut runs = Vec::new();
    let mut unreadable = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| read_error(out, error))?;
        let folder = entry.path();
        let name = entry.file_name();
        let kind = match entry.file_type() {
            Ok(kind) => kind,
            Err(error) => {
                let error = read_error(&folder, error);
                unreadable.push((name, folder, error));
                continue;
            }
        };
        if !kind.is_dir() || name == INPUTS_FOLDER || name == crate::cleanup::DELETED_FOLDER {
            continue;
        }
        match run_name(&name) {
            Ok((started_utc, run)) => runs.push(RunEntry {
                folder,
                started_utc,
                run,
            }),
            Err(error) => unreadable.push((name, folder, error)),
        }
    }
    sort_runs(&mut runs);
    unreadable.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(runs
        .into_iter()
        .map(ListedRun::Run)
        .chain(
            unreadable
                .into_iter()
                .map(|(_, folder, error)| ListedRun::Unreadable { folder, error }),
        )
        .collect())
}

/// The start and the run id of a run folder's name `<started_utc>-<run>`.
fn run_name(name: &std::ffi::OsStr) -> Result<(String, String), StoreError> {
    let text = name.to_str().ok_or_else(|| StoreError::InvalidName {
        name: name.to_string_lossy().into_owned(),
    })?;
    let (started_utc, run) = text
        .split_once('-')
        .ok_or_else(|| StoreError::InvalidName { name: text.into() })?;
    crate::store::folder_name(started_utc, run)?;
    Ok((started_utc.into(), run.into()))
}

fn sort_runs(runs: &mut [RunEntry]) {
    runs.sort_by(|left, right| {
        (&left.started_utc, &left.run).cmp(&(&right.started_utc, &right.run))
    });
}

/// Reads one content-addressed input and checks its digest before returning any bytes.
pub fn read_input(out: &Path, digest: &Digest) -> Result<Vec<u8>, StoreError> {
    let path = out.join(INPUTS_FOLDER).join(digest.hex());
    let bytes = fs::read(&path).map_err(|error| read_error(&path, error))?;
    let actual = hbs_files::digest(&bytes);
    if actual != *digest {
        return Err(StoreError::DigestMismatch {
            expected: digest.clone(),
            actual,
        });
    }
    Ok(bytes)
}

/// Streams run.jsonl through RecordFold using the header's unit table.
pub fn fold_run(folder: &Path) -> Result<FoldedRun, StoreError> {
    fold_run_with(folder, |_| {})
}

/// As fold_run proceeds, observes each validated line without retaining the complete record.
/// A last line without its LF is the error [`StoreError::MissingLf`].
pub fn fold_run_with(
    folder: &Path,
    observe: impl FnMut(&hbs_record::Event),
) -> Result<FoldedRun, StoreError> {
    let folded = fold_run_to_torn(folder, observe)?;
    match folded.torn {
        Some(TornLine { number, raw }) => Err(StoreError::MissingLf { number, raw }),
        None => Ok(folded),
    }
}

/// As [`fold_run_with`], except that a last line without its LF (judgment D-11) ends the fold
/// instead of failing it: the whole lines before it are folded, the record has no tail and so
/// is incomplete, and the torn line's number and bytes are in [`FoldedRun::torn`]. A torn first
/// line leaves no header to fold and is still [`StoreError::MissingLf`]. A bad whole line
/// anywhere is still the error of that line.
pub fn fold_run_to_torn(
    folder: &Path,
    mut observe: impl FnMut(&hbs_record::Event),
) -> Result<FoldedRun, StoreError> {
    let mut lines = Lines::open(folder.join(RECORD_FILE))?;
    let mut units = crate::units::LineUnits::new();
    let first = lines.next(units.table())?.ok_or(StoreError::Fold {
        error: FoldError::NoHeader,
    })?;
    let mut fold = RecordFold::new(&first).map_err(|error| StoreError::Fold { error })?;
    observe(&first);
    units.passed(&first.body);
    let EventBody::Header(header) = first.body else {
        return Err(StoreError::Fold {
            error: FoldError::NoHeader,
        });
    };
    let mut torn = None;
    loop {
        match lines.next(units.table()) {
            Ok(Some(event)) => {
                fold.push(&event)
                    .map_err(|error| StoreError::Fold { error })?;
                observe(&event);
            }
            Ok(None) => break,
            Err(StoreError::MissingLf { number, raw }) => {
                torn = Some(TornLine { number, raw });
                break;
            }
            Err(error) => return Err(error),
        }
    }
    let result = fold.finish().map_err(|error| StoreError::Fold { error })?;
    Ok(FoldedRun {
        header,
        result,
        torn,
    })
}

#[cfg(test)]
mod order {
    use super::*;
    #[test]
    fn sorts_an_unsorted_directory_stream_by_start_then_run() {
        let mut runs = [
            ("20261122T000000Z", "00000001"),
            ("20261121T000000Z", "00000002"),
            ("20261121T000000Z", "00000001"),
        ]
        .map(|(started_utc, run)| RunEntry {
            folder: PathBuf::from(run),
            started_utc: started_utc.into(),
            run: run.into(),
        });
        sort_runs(&mut runs);
        assert_eq!(
            runs.map(|r| (r.started_utc, r.run)),
            [
                ("20261121T000000Z", "00000001"),
                ("20261121T000000Z", "00000002"),
                ("20261122T000000Z", "00000001")
            ]
            .map(|(t, r)| (t.to_owned(), r.to_owned()))
        );
    }
}
