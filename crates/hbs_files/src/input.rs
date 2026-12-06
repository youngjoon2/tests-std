//! Input files of a run: the exact bytes with their digest, and the path rules.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use hbs_schema::{Digest, Name};

use crate::InputLimitExceeded;
use crate::digests::digest;

/// The suffix of a DUT profile's file name (design 14).
const PROFILE_SUFFIX: &str = ".dut.toml";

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
    /// A limited read ([`read_input_limited`](crate::read_input_limited), and the chain of
    /// [`read_profile_chain`](crate::read_profile_chain)) refused the file at `path`: it is over
    /// its input limit, `exceeded` (`hbs_files.md` 35). A value, not words: the host says it in
    /// its language ([`InputLimitExceeded::message_in`]). It is not the system's message
    /// (package FU-LIM; before, its English words were the `detail` of [`InputError::Read`]).
    Limit {
        path: PathBuf,
        exceeded: InputLimitExceeded,
    },
    /// The bytes read have another digest than the caller expected.
    DigestMismatch {
        path: PathBuf,
        expected: Digest,
        actual: Digest,
    },
    /// A path text that the path rule does not take, as written.
    PathForm { text: String },
}

/// Reads the exact bytes of `path` and computes their digest. When `expected` is given and
/// the digest differs, the read fails with [`InputError::DigestMismatch`] and no bytes are
/// returned.
///
/// The bytes are not decoded: a byte order mark and the line endings stay as they are. The
/// path is kept as given (no normalization, no letter case change, no link resolution).
pub fn read_input(path: &Path, expected: Option<&Digest>) -> Result<InputFile, InputError> {
    let file = read_exact(path).map_err(|error| InputError::Read {
        path: path.to_path_buf(),
        detail: error.to_string(),
    })?;
    check_digest(file, expected)
}

pub(crate) fn check_digest(
    file: InputFile,
    expected: Option<&Digest>,
) -> Result<InputFile, InputError> {
    if let Some(expected) = expected
        && *expected != file.digest
    {
        return Err(InputError::DigestMismatch {
            path: file.path,
            expected: expected.clone(),
            actual: file.digest,
        });
    }
    Ok(file)
}

/// The exact bytes of `path` with their digest and the path as given: the read of
/// [`read_input`] without the digest check.
pub(crate) fn read_exact(path: &Path) -> io::Result<InputFile> {
    let bytes = fs::read(path)?;
    Ok(InputFile {
        path: path.to_path_buf(),
        digest: digest(&bytes),
        bytes,
    })
}

/// The path that `relative`, written in the file `base_file`, names: relative to the folder
/// of `base_file`, with `/` between the segments (design 6.3).
///
/// The segments are appended as written: `.` and `..` are neither resolved nor removed.
/// When `base_file` has no parent folder the result is relative like `relative`. A text that
/// would leave the base folder or that has no segment to append is refused with
/// [`InputError::PathForm`]: the empty text, a text with `\`, with `:` (a drive or an
/// alternate data stream), one that starts with `/`, and one with an empty segment (`a//b`,
/// a trailing `/`). Nothing else is checked here; whether the path exists is for
/// [`read_input`] to say.
pub fn resolve_sibling(base_file: &Path, relative: &str) -> Result<PathBuf, InputError> {
    let refused = relative.is_empty()
        || relative.contains(['\\', ':'])
        || relative.split('/').any(str::is_empty);
    if refused {
        return Err(InputError::PathForm {
            text: relative.to_owned(),
        });
    }
    let mut path = match base_file.parent() {
        Some(folder) => folder.to_path_buf(),
        None => PathBuf::new(),
    };
    for segment in relative.split('/') {
        path.push(segment);
    }
    Ok(path)
}

/// The file of the DUT profile `name` beside the DUT profile file `profile`: `<name>.dut.toml`
/// in the folder of `profile` (design 14, `hbs_files.md` 32). One rule for the two ways a
/// profile names another: the file an `extends` of `profile` reads ([`read_profile_chain`]),
/// and the file of a profile that a `duts` line lists when `profile` is the run's profile
/// (plan OD-69 (a); the command line and the workspace find a listed profile with it).
///
/// The path is formed, not looked at: whether the file is there is for the read to say. The
/// last component of `profile` is replaced; a `profile` without a folder gives a path without
/// one. [`profile_name_of`] of the result is `name`.
///
/// [`read_profile_chain`]: crate::read_profile_chain
pub fn profile_beside(profile: &Path, name: &Name) -> PathBuf {
    profile.with_file_name(format!("{}{PROFILE_SUFFIX}", name.as_str()))
}

/// The name a DUT profile must have when it is read from `path`: the last path component
/// without the suffix `.dut.toml` (design 14).
///
/// The suffix must match exactly, letter case included, and leave a name in front of it.
/// Otherwise, and when the path has no file name or the file name is not Unicode, the answer
/// is [`InputError::PathForm`] with the path as text (parts that are not Unicode shown as
/// U+FFFD). Whether the result is a name is the decoder's to check.
pub fn profile_name_of(path: &Path) -> Result<String, InputError> {
    let name = path
        .file_name()
        .and_then(|file_name| file_name.to_str())
        .and_then(|file_name| file_name.strip_suffix(PROFILE_SUFFIX))
        .filter(|name| !name.is_empty());
    match name {
        Some(name) => Ok(name.to_owned()),
        None => Err(InputError::PathForm {
            text: path.to_string_lossy().into_owned(),
        }),
    }
}

impl InputError {
    pub fn message_in(&self, lang: hbs_schema::language::Language) -> String {
        self.message_with_paths(lang, |path| path.display().to_string())
    }

    /// Formats structured file locations before composing the diagnostic.
    pub fn message_with_paths(
        &self,
        lang: hbs_schema::language::Language,
        show: impl Fn(&Path) -> String,
    ) -> String {
        match self {
            Self::Read { path, detail } => hbs_schema::human_format!(
                lang,
                "{} · OS message: {detail}",
                "{} · 운영체제 원문: {detail}",
                show(path)
            ),
            // The limit's own words in `lang`, not named the system's message (package FU-LIM).
            Self::Limit { path, exceeded } => {
                format!("{} · {}", show(path), exceeded.message_in(lang))
            }
            Self::DigestMismatch {
                path,
                expected,
                actual,
            } => hbs_schema::human_format!(
                lang,
                "{} · digest mismatch: expected {}, read {}",
                "{} · 다이제스트 불일치: 기대 {}, 읽은 값 {}",
                show(path),
                expected.hex(),
                actual.hex()
            ),
            Self::PathForm { text } => {
                let text = show(Path::new(text));
                hbs_schema::human_format!(lang, "Invalid path · {text}", "잘못된 경로 · {text}")
            }
        }
    }
}
