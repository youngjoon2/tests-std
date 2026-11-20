//! What a save found on disk, and how a save may treat it (contract 27; S2-CG plan 4.3 items
//! 1 and 2, OD-13).

use hbs_schema::Digest;

/// The version of a file as a save found it: the digest of all its bytes, or "no file".
///
/// Two versions are equal when they are both "no file" or both the digest of the same bytes.
/// The digest is `hbs_files::digest` (SHA-256): the version never holds the bytes, and a file
/// is never named by its path, size or time here.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DiskVersion(Option<Digest>);

impl DiskVersion {
    /// The version of a file that holds `bytes`.
    pub fn of(bytes: &[u8]) -> DiskVersion {
        DiskVersion(Some(hbs_files::digest(bytes)))
    }

    /// The version "no file is at the path".
    pub fn missing() -> DiskVersion {
        DiskVersion(None)
    }

    /// No file was at the path.
    pub fn is_missing(&self) -> bool {
        self.0.is_none()
    }
}

/// How `Documents::save_with` treats the file at the target.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveMode {
    /// What `save` does: write only when the file still holds the bytes this service last read
    /// from or wrote to it (or no file is there).
    IfUnchanged,
    /// Write only when the file is still the version `seen`, the one the user was asked about
    /// and chose to overwrite (`덮어쓰기`). Any other version is `ChangedOnDisk` with it.
    Overwrite { seen: DiskVersion },
}
