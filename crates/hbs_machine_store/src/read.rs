//! The app may use only this module (and test fixtures). No value here offers a writer,
//! Deref to one, or a writing trait. Host mutation methods live in `write`.

use std::path::{Path, PathBuf};

use hbs_files::{AppFolderError, AppFolders, SaveFailure};

pub use crate::records::{PackCandidate, PackTrustState, TrustEntry, TrustRecord};

/// A value supplied by the product's one root builder or by a test under target/.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StoreRoot(PathBuf);

impl StoreRoot {
    pub fn new(path: PathBuf) -> Result<Self, StoreError> {
        if path.is_absolute() {
            Ok(Self(path))
        } else {
            Err(StoreError::RootNotAbsolute { path })
        }
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

/// The sole product root rule. No call to Windows, environment read, creation or fallback.
pub fn product_root(
    folders: Result<&AppFolders, &AppFolderError>,
) -> Result<StoreRoot, StoreError> {
    let folders = folders.map_err(|error| StoreError::AppFolders(error.clone()))?;
    StoreRoot::new(folders.local.join("station"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StoreError {
    AppFolders(AppFolderError),
    RootNotAbsolute {
        path: PathBuf,
    },
    Io {
        file: PathBuf,
        operation: &'static str,
        detail: String,
        os_code: Option<i32>,
    },
    Format {
        file: PathBuf,
        detail: String,
        excerpt: Option<hbs_files::Excerpt>,
    },
    VersionUnknown {
        file: PathBuf,
        found: String,
        excerpt: Option<hbs_files::Excerpt>,
    },
    Save {
        file: PathBuf,
        failure: Box<SaveFailure>,
    },
    Conflict {
        file: PathBuf,
        detail: String,
    },
    /// Another writer holds the file transaction; not a device lock and not retried here.
    WriteBusy {
        file: PathBuf,
        detail: String,
    },
    NotInThisStage {
        operation: &'static str,
    },
}

/// The app's trust reader. It cannot return or be converted into a MachineStore.
///
/// ```compile_fail
/// use hbs_machine_store::read::{TrustEntry, TrustReader};
/// fn cannot_write(reader: &TrustReader, entry: TrustEntry) {
///     reader.enable_pack(entry);
/// }
/// ```
/// ```compile_fail
/// use hbs_machine_store::{read::TrustReader, write::MachineStore};
/// fn cannot_borrow_writer(reader: &TrustReader) -> &MachineStore { reader }
/// ```
pub struct TrustReader {
    pub(crate) root: StoreRoot,
}

impl TrustReader {
    pub fn open(_root: StoreRoot) -> Result<Self, StoreError> {
        Err(StoreError::NotInThisStage {
            operation: "open_trust",
        })
    }

    pub fn read_trust(&self) -> Result<TrustRecord, StoreError> {
        let _ = &self.root;
        Err(StoreError::NotInThisStage {
            operation: "read_trust",
        })
    }
}

/// Computes states for exact loaded pack identities, preserving candidate order. The store
/// body and this rule are supplied together by S3-N3, never replaced by an empty record.
pub fn pack_states(
    _record: &TrustRecord,
    _found: &[PackCandidate],
) -> Result<Vec<PackTrustState>, StoreError> {
    Err(StoreError::NotInThisStage {
        operation: "pack_states",
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reader_and_state_rule_keep_their_stage_boundary() {
        let root = StoreRoot::new(PathBuf::from(r"C:\EXAMPLE\store")).unwrap();
        assert!(matches!(
            TrustReader::open(root.clone()),
            Err(StoreError::NotInThisStage {
                operation: "open_trust"
            })
        ));
        let reader = TrustReader { root };
        assert_eq!(
            reader.read_trust(),
            Err(StoreError::NotInThisStage {
                operation: "read_trust"
            })
        );
        assert_eq!(
            pack_states(&TrustRecord { entries: vec![] }, &[]),
            Err(StoreError::NotInThisStage {
                operation: "pack_states"
            })
        );
    }
}
