//! The app may use only this module (and test fixtures). No value here offers a writer,
//! Deref to one, or a writing trait. Host mutation methods live in `write`.

use std::path::{Path, PathBuf};

use hbs_files::{AppFolderError, AppFolders, SaveFailure};

pub use crate::records::{ChannelKey, PackCandidate, PackTrustState, TrustEntry, TrustRecord};

/// Names with a durable energize intent at the time of this read.
/// Neither device addresses nor authority to recover an intent leave the store.
pub fn energize_channels(root: &StoreRoot) -> Result<Vec<ChannelKey>, StoreError> {
    use crate::{codec::Data, format::FileKind, records::IntentKind, storage};
    match storage::load(root, FileKind::Energize)? {
        Data::Energize(entries, _) => Ok(entries
            .into_iter()
            .filter(|entry| entry.intent == IntentKind::Energize)
            .map(|entry| entry.channel)
            .collect()),
        _ => Err(storage::wrong_kind(root, FileKind::Energize)),
    }
}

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

impl StoreError {
    /// The error in `lang` for a person to read: the file, then the cause. Paths, the
    /// system's text and the store's own detail are shown as given (ADR 0037 A.5). There is
    /// no `Display`: a store error reaches the screen and the console only through the
    /// language its reader passes (S7-LANG4).
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        match self {
            Self::AppFolders(AppFolderError::Call { code, detail, .. }) => {
                hbs_schema::human_format!(
                    lang,
                    "App folder · {code} · {detail}",
                    "응용 프로그램 폴더 · {code} · {detail}"
                )
            }
            Self::AppFolders(AppFolderError::NoCall { .. }) => lang
                .label(
                    "No app folder lookup",
                    "응용 프로그램 폴더 조회를 쓸 수 없음",
                )
                .into(),
            Self::RootNotAbsolute { path } => hbs_schema::human_format!(
                lang,
                "Path is not absolute · {}",
                "절대 경로가 아님 · {}",
                path.display()
            ),
            Self::Io { file, detail, .. }
            | Self::Format { file, detail, .. }
            | Self::Conflict { file, detail }
            | Self::WriteBusy { file, detail } => format!("{} · {detail}", file.display()),
            Self::VersionUnknown { file, found, .. } => hbs_schema::human_format!(
                lang,
                "{} · Value unknown to this version {found}",
                "{} · 이 버전이 모르는 값 {found}",
                file.display()
            ),
            Self::Save { file, failure } => match &**failure {
                SaveFailure::ChangedOnDisk { .. } => hbs_schema::human_format!(
                    lang,
                    "{} · Changed on disk",
                    "{} · 디스크에서 바뀜",
                    file.display()
                ),
                SaveFailure::Step {
                    failure, leftover, ..
                } => {
                    let mut text = format!("{} · {}", file.display(), failure.detail);
                    if let Some(rest) = leftover {
                        text.push_str(&format!(
                            " · {} · {}",
                            rest.path.display(),
                            rest.failure.detail
                        ));
                    }
                    text
                }
            },
        }
    }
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
            entry.place,
            entry.development_folder.as_deref(),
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
            let folder = project_place.map(|path| path.join(candidate.pack.as_str()));
            let ordinary = (&candidate.pack, candidate.version, candidate.place, None);
            let development = folder.as_deref().and_then(|dir| {
                entries.get(&(
                    &candidate.pack,
                    candidate.version,
                    candidate.place,
                    Some(dir),
                ))
            });
            let state = match (development, entries.get(&ordinary)) {
                (Some(_), _) => PackState::Development,
                (None, None) => PackState::NotEnabled,
                (None, Some(entry)) if entry.digest == candidate.digest => PackState::Enabled,
                (None, Some(_)) => PackState::Changed,
            };
            PackTrustState {
                candidate: candidate.clone(),
                state,
            }
        })
        .collect())
}
