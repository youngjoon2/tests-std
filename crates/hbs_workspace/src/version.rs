//! The saved disk version and guarded overwrite mode (contract 27).
pub use hbs_files::SaveVersion as DiskVersion;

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
