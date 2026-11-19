//! TC file IO and GPUI model services. Low-level file functions run in the background;
//! `service::Project` owns foreground entities backed by serialized background editing.
//! A saved file is not an inspection result, execution result, or hardware verdict.

use hbs_doc::{Document, ParseError};
use std::ffi::OsString;
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub mod authoring;
pub mod connection;
pub mod conversation;
pub mod derived;
pub mod fixtures;
pub mod inspection;
pub mod knowledge;
pub mod proposal_review;
pub mod replay;
pub mod results;
pub mod revision;
pub mod rowlink;
pub mod run;
pub mod run_control;
pub mod run_service;
pub mod selection;
pub mod service;
pub mod settings;
pub mod slots;
#[cfg(windows)]
mod windows;
pub mod workspace;

/// T038 decision 9 / plan 5.5: bound IO and parsing memory toward the 10,000-row,
/// 100ms open+parse+plan goal. This is a limit, not a performance claim.
pub const MAX_FILE_BYTES: u64 = 16 * 1024 * 1024;
/// ST-3: at most 4096 visible entries per folder; keep bounded memory even for
/// enormous folders. The full enumeration selects a deterministic sorted prefix.
pub const MAX_DIRECTORY_ENTRIES: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryKind {
    File,
    Directory,
    SymbolicLink,
    Junction,
    ReparsePoint(u32),
    Other,
}

/// Exact Win32 attributes and 100ns ticks since 1601 (not Unix timestamps).
/// These are observations, not proof that no intervening write occurred.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileFacts {
    pub size: u64,
    pub created_ticks: u64,
    pub modified_ticks: u64,
    pub attributes: u32,
}

impl FileFacts {
    pub fn hidden(&self) -> bool {
        self.attributes & 2 != 0
    }

    pub fn system(&self) -> bool {
        self.attributes & 4 != 0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectoryEntry {
    /// Lossless, including unpaired UTF-16 on Windows. Do not key by lossy text.
    pub name: OsString,
    pub kind: EntryKind,
    pub facts: FileFacts,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirectoryListing {
    pub path: PathBuf,
    pub entries: Vec<DirectoryEntry>,
    pub truncated: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileIdentity {
    pub volume: u32,
    pub index: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileContents {
    pub bytes: Arc<[u8]>,
    pub facts: FileFacts,
    pub identity: FileIdentity,
    pub hard_links: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiskState {
    Missing,
    /// Links are classified without following them when a kind change is detected.
    Other {
        kind: EntryKind,
        facts: FileFacts,
    },
    File {
        kind: EntryKind,
        contents: FileContents,
    },
}

impl DiskState {
    pub fn kind(&self) -> Option<EntryKind> {
        match self {
            Self::Missing => None,
            Self::Other { kind, .. } | Self::File { kind, .. } => Some(*kind),
        }
    }
}

/// Only IO can create this token. Path and observation cannot be replaced by a
/// caller. Clone it to retain the baseline or the conflict shown to the user.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiskSnapshot {
    path: PathBuf,
    state: DiskState,
}

impl DiskSnapshot {
    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn state(&self) -> &DiskState {
        &self.state
    }
}

#[derive(Debug)]
pub struct OpenedFile {
    pub document: Document,
    pub disk: DiskSnapshot,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileErrorKind {
    Io { code: Option<i32>, message: String },
    InvalidPath,
    Missing,
    NotFile(EntryKind),
    InvalidUtf8(ParseError),
    TooLarge { size: u64, limit: u64 },
    LinkNotWritable,
    ReadOnly,
    MultipleHardLinks(u32),
    NameOccupied,
    TemporaryChanged,
    VerificationMismatch,
    UnsupportedPlatform,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileError {
    pub path: PathBuf,
    pub operation: &'static str,
    pub kind: FileErrorKind,
}

impl fmt::Display for FileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {}: {:?}",
            self.operation,
            self.path.display(),
            self.kind
        )
    }
}

impl std::error::Error for FileError {}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Detection {
    Unchanged(DiskSnapshot),
    Changed(DiskSnapshot),
    Deleted(DiskSnapshot),
    KindChanged(DiskSnapshot),
    Unreadable(FileError),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Saved {
    pub disk: DiskSnapshot,
    /// Save succeeded, but this backup remains. No automatic cleanup retry.
    pub remaining_backup: Option<FileError>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveError {
    Conflict {
        observed: Box<DiskSnapshot>,
        cleanup_errors: Vec<FileError>,
    },
    Failed {
        cause: Box<FileError>,
        /// Original target, or the backup after replacement/Win32 1177.
        original_path: PathBuf,
        /// Any temporary file that could not be removed, with the reason.
        cleanup_errors: Vec<FileError>,
    },
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for SaveError {}

/// Enumerate one folder, never recursively. See the interface document for sorting.
pub fn list_directory(path: &Path) -> Result<DirectoryListing, FileError> {
    #[cfg(windows)]
    {
        windows::list_directory(path, MAX_DIRECTORY_ENTRIES)
    }
    #[cfg(not(windows))]
    {
        Err(unsupported(path))
    }
}

pub fn open_file(path: &Path) -> Result<OpenedFile, FileError> {
    #[cfg(windows)]
    {
        windows::open_file(path)
    }
    #[cfg(not(windows))]
    {
        Err(unsupported(path))
    }
}

/// Compare bytes, not timestamps or file IDs. Does no polling and no writing.
pub fn detect_change(expected: &DiskSnapshot) -> Detection {
    #[cfg(windows)]
    {
        windows::detect_change(expected)
    }
    #[cfg(not(windows))]
    {
        Detection::Unreadable(unsupported(expected.path()))
    }
}

/// Compare the current disk with this exact observation before writing. To accept
/// an external edit, call again with the conflict snapshot after the user's choice.
/// Missing/non-file observations never authorize creation or changing a link.
pub fn save_file(expected: &DiskSnapshot, document: &Document) -> Result<Saved, SaveError> {
    save_bytes(expected, document.as_bytes())
}

/// Observe exact bytes or absence without parsing or following a non-file entry.
pub fn observe_file(path: &Path) -> Result<DiskSnapshot, FileError> {
    #[cfg(windows)]
    {
        windows::observe_file(path)
    }
    #[cfg(not(windows))]
    {
        Err(unsupported(path))
    }
}

/// Exclusively create one file, flush and verify its actual bytes. Never replaces an entry.
pub fn create_file(path: &Path, bytes: &[u8]) -> Result<Saved, SaveError> {
    #[cfg(windows)]
    {
        windows::create_file(path, bytes)
    }
    #[cfg(not(windows))]
    {
        let _ = bytes;
        Err(save_failure(unsupported(path)))
    }
}

pub(crate) fn save_bytes(expected: &DiskSnapshot, bytes: &[u8]) -> Result<Saved, SaveError> {
    #[cfg(windows)]
    {
        windows::save_bytes(expected, bytes)
    }
    #[cfg(not(windows))]
    {
        let _ = bytes;
        Err(SaveError::Failed {
            cause: Box::new(unsupported(expected.path())),
            original_path: expected.path.clone(),
            cleanup_errors: Vec::new(),
        })
    }
}

pub(crate) fn save_failure(cause: FileError) -> SaveError {
    SaveError::Failed {
        original_path: cause.path.clone(),
        cause: Box::new(cause),
        cleanup_errors: Vec::new(),
    }
}

pub(crate) fn check_disk(expected: &DiskSnapshot) -> Result<DiskSnapshot, SaveError> {
    match detect_change(expected) {
        Detection::Unchanged(disk) => Ok(disk),
        Detection::Unreadable(error) => Err(save_failure(error)),
        Detection::Changed(disk) | Detection::Deleted(disk) | Detection::KindChanged(disk) => {
            Err(SaveError::Conflict {
                observed: Box::new(disk),
                cleanup_errors: Vec::new(),
            })
        }
    }
}

#[cfg(not(windows))]
fn unsupported(path: &Path) -> FileError {
    FileError {
        path: path.to_path_buf(),
        operation: "file IO",
        kind: FileErrorKind::UnsupportedPlatform,
    }
}
