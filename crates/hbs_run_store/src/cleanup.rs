//! Selection for an explicit deletion. An unvalidated folder path cannot be confirmed.
use crate::{RECORD_FILE, RunEntry, StoreError, read::Lines, store::folder_name};
use hbs_record::EventBody;
use std::io;
use std::path::{Path, PathBuf};
#[cfg(windows)]
mod windows;

pub(crate) const DELETED_FOLDER: &str = ".hbs-removed";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CleanupError {
    Record(Box<StoreError>),
    OutsideSelection,
    UnexpectedEntry(PathBuf),
    IdentityChanged(PathBuf),
    Access {
        path: PathBuf,
        detail: String,
    },
    Pending {
        folder: PathBuf,
        cause: Box<CleanupError>,
    },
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
    #[cfg(windows)]
    selected: windows::Selected,
}
impl RunSelection {
    /// Total bytes of the selected record, its attachments and its artifacts. Shared inputs live
    /// outside it.
    pub fn owned_bytes(&self) -> Result<u64, CleanupError> {
        #[cfg(windows)]
        {
            self.selected.owned_bytes()
        }
        #[cfg(not(windows))]
        {
            Err(CleanupError::Access {
                path: self.entry.folder.clone(),
                detail: "the file identity the record size needs is not available".into(),
            })
        }
    }

    pub fn entry(&self) -> &RunEntry {
        &self.entry
    }
}
pub fn select_run(out: &Path, entry: &RunEntry) -> Result<RunSelection, CleanupError> {
    let folder = out.join(folder_name(&entry.started_utc, &entry.run)?);
    if folder != entry.folder {
        return Err(CleanupError::OutsideSelection);
    }
    #[cfg(windows)]
    let selected = windows::Selected::inspect(out, &folder, entry)?;
    #[cfg(not(windows))]
    check_header(&folder, entry)?;
    Ok(RunSelection {
        entry: entry.clone(),
        #[cfg(windows)]
        selected,
    })
}

/// Confirm the exact selection that was shown. Shared inputs are outside the selected tree.
#[cfg(windows)]
pub fn delete_selected(selection: &RunSelection) -> Result<(), CleanupError> {
    selection.selected.remove()
}

fn check_header(folder: &Path, entry: &RunEntry) -> Result<(), CleanupError> {
    let mut lines = Lines::open(folder.join(RECORD_FILE))?;
    let first =
        lines
            .next(crate::units::LineUnits::new().table())?
            .ok_or(crate::StoreError::Fold {
                error: hbs_record::FoldError::NoHeader,
            })?;
    if !matches!(first.body, EventBody::Header(_)) {
        return Err(crate::StoreError::Fold {
            error: hbs_record::FoldError::NoHeader,
        }
        .into());
    }
    if matches!(first.body,EventBody::Header(ref h) if first.n==0 && h.run==entry.run && h.started_utc==entry.started_utc)
    {
        Ok(())
    } else {
        Err(CleanupError::IdentityChanged(folder.into()))
    }
}
