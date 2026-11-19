//! Input files of a run: the exact bytes with their digest, and the two path rules.

use std::path::{Path, PathBuf};

use hbs_schema::Digest;

/// The exact bytes of one input file and their digest.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputFile {
    pub path: PathBuf,
    pub bytes: Vec<u8>,
    pub digest: Digest,
}

/// Why an input could not be read or a path could not be formed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputError {
    /// The file could not be read. `detail` is the system's message, kept as written.
    Read { path: PathBuf, detail: String },
    /// The bytes read have another digest than the caller expected.
    DigestMismatch {
        path: PathBuf,
        expected: Digest,
        actual: Digest,
    },
    /// A path text that the path rule does not take, as written.
    PathForm { text: String },
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

/// Reads the exact bytes of `path` and computes their digest. When `expected` is given and
/// the digest differs, the read fails with [`InputError::DigestMismatch`].
///
/// The skeleton reads nothing: it answers [`InputError::NotInThisStage`].
pub fn read_input(_path: &Path, _expected: Option<&Digest>) -> Result<InputFile, InputError> {
    Err(InputError::NotInThisStage)
}

/// The path that `relative`, written in the file `base_file`, names: relative to the folder
/// of `base_file`, with `/` between the segments (design 6.3).
///
/// The skeleton forms nothing: it answers [`InputError::NotInThisStage`].
pub fn resolve_sibling(_base_file: &Path, _relative: &str) -> Result<PathBuf, InputError> {
    Err(InputError::NotInThisStage)
}

/// The name a DUT profile must have when it is read from `path`: the last path component
/// without the suffix `.dut.toml` (design 14).
///
/// The skeleton forms nothing: it answers [`InputError::NotInThisStage`].
pub fn profile_name_of(_path: &Path) -> Result<String, InputError> {
    Err(InputError::NotInThisStage)
}
