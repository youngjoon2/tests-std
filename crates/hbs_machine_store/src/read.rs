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
    pub fn open(root: StoreRoot) -> Result<Self, StoreError> {
        let reader = Self { root };
        reader.read_trust()?;
        Ok(reader)
    }

    pub fn read_trust(&self) -> Result<TrustRecord, StoreError> {
        match crate::storage::load(&self.root, crate::format::FileKind::Trust)? {
            crate::codec::Data::Trust(record) => Ok(record),
            _ => Err(crate::storage::wrong_kind(
                &self.root,
                crate::format::FileKind::Trust,
            )),
        }
    }
}

/// Computes states for exact loaded pack identities, preserving candidate order. The store
/// rule does not grant Product trust; that comes only from the product's expected digest table.
pub fn pack_states(
    record: &TrustRecord,
    found: &[PackCandidate],
) -> Result<Vec<PackTrustState>, StoreError> {
    pack_states_in_project(record, found, None)
}

pub fn pack_states_in_project(
    record: &TrustRecord,
    found: &[PackCandidate],
    project_place: Option<&std::path::Path>,
) -> Result<Vec<PackTrustState>, StoreError> {
    use hbs_catalog::PackState;
    let mut entries = std::collections::HashMap::new();
    for entry in &record.entries {
        let key = (
            &entry.pack,
            entry.version,
            crate::codec::place_text(entry.place),
        );
        if entries.insert(key, entry).is_some() {
            return Err(StoreError::Format {
                file: PathBuf::from(crate::format::FileKind::Trust.filename()),
                detail: "repeated trust key".to_owned(),
                excerpt: None,
            });
        }
    }
    Ok(found
        .iter()
        .map(|candidate| {
            let key = (
                &candidate.pack,
                candidate.version,
                crate::codec::place_text(candidate.place),
            );
            let state = match entries.get(&key) {
                None => PackState::NotEnabled,
                Some(entry) => match &entry.development_folder {
                    Some(folder)
                        if candidate.place == hbs_catalog::PackPlace::Project
                            && project_place
                                .is_some_and(|p| p.join(candidate.pack.as_str()) == *folder) =>
                    {
                        PackState::Development
                    }
                    Some(_) => PackState::NotEnabled,
                    None if entry.digest == candidate.digest => PackState::Enabled,
                    None => PackState::Changed,
                },
            };
            PackTrustState {
                candidate: candidate.clone(),
                state,
            }
        })
        .collect())
}
