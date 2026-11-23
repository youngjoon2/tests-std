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
}

/// Lists run folders under the caller's output root in ascending filename order.
pub fn list_runs(out: &Path) -> Result<Vec<RunEntry>, StoreError> {
    let entries = fs::read_dir(out).map_err(|error| read_error(out, error))?;
    let mut runs = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|error| read_error(out, error))?;
        let folder = entry.path();
        if !entry
            .file_type()
            .map_err(|error| read_error(&folder, error))?
            .is_dir()
        {
            continue;
        }
        let name = entry.file_name();
        if name == INPUTS_FOLDER || name == crate::cleanup::DELETED_FOLDER {
            continue;
        }
        let text = name.to_str().ok_or_else(|| StoreError::InvalidName {
            name: name.to_string_lossy().into_owned(),
        })?;
        let (started_utc, run) = text
            .split_once('-')
            .ok_or_else(|| StoreError::InvalidName { name: text.into() })?;
        crate::store::folder_name(started_utc, run)?;
        runs.push(RunEntry {
            folder,
            started_utc: started_utc.into(),
            run: run.into(),
        });
    }
    sort_runs(&mut runs);
    Ok(runs)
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
pub fn fold_run_with(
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
    while let Some(event) = lines.next(units.table())? {
        fold.push(&event)
            .map_err(|error| StoreError::Fold { error })?;
        observe(&event);
    }
    let result = fold.finish().map_err(|error| StoreError::Fold { error })?;
    Ok(FoldedRun { header, result })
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
