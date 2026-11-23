//! Selection for an explicit deletion. An unvalidated folder path cannot be confirmed.
use crate::{RECORD_FILE, RunEntry, StoreError, read::Lines, store::folder_name};
use hbs_record::EventBody;
use std::path::{Path, PathBuf};
use std::{fs, io};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CleanupError {
    Record(Box<StoreError>),
    OutsideSelection,
    UnexpectedEntry(PathBuf),
    IdentityChanged(PathBuf),
    Access { path: PathBuf, detail: String },
}
impl From<StoreError> for CleanupError {
    fn from(error: StoreError) -> Self {
        Self::Record(Box::new(error))
    }
}
fn access(path: &Path, error: io::Error) -> CleanupError {
    CleanupError::Access {
        path: path.into(),
        detail: error.to_string(),
    }
}
/// The metadata shown for confirmation. Holding this token alone removes nothing.
#[derive(Debug)]
pub struct RunSelection {
    entry: RunEntry,
}
impl RunSelection {
    pub fn entry(&self) -> &RunEntry {
        &self.entry
    }
}
fn plain(path: &Path, directory: bool) -> Result<(), CleanupError> {
    let meta = fs::symlink_metadata(path).map_err(|e| access(path, e))?;
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & REPARSE_POINT != 0 {
            return Err(CleanupError::UnexpectedEntry(path.into()));
        }
    }
    if (directory && meta.is_dir()) || (!directory && meta.is_file()) {
        Ok(())
    } else {
        Err(CleanupError::UnexpectedEntry(path.into()))
    }
}
pub fn select_run(out: &Path, entry: &RunEntry) -> Result<RunSelection, CleanupError> {
    let folder = out.join(folder_name(&entry.started_utc, &entry.run)?);
    if folder != entry.folder {
        return Err(CleanupError::OutsideSelection);
    }
    plain(out, true)?;
    plain(&folder, true)?;
    let path = folder.join(RECORD_FILE);
    plain(&path, false)?;
    let mut lines = Lines::open(path)?;
    let first = lines.next(crate::units::LineUnits::new().table())?;
    if !first.is_some_and(|event| matches!(event.body, EventBody::Header(ref h) if event.n == 0 && h.run == entry.run && h.started_utc == entry.started_utc)) {
        return Err(CleanupError::IdentityChanged(folder));
    }
    Ok(RunSelection {
        entry: entry.clone(),
    })
}
