//! The files of a DUT profile that `extends` others: the leaf and its ancestors, read as
//! exact bytes (design 14, contract 23).

use std::path::{Path, PathBuf};

use hbs_schema::Digest;
use hbs_text::ByteRange;

use crate::codec::TomlError;
use crate::excerpt::Excerpt;
use crate::input::{InputError, InputFile};

/// The most files a chain holds: the leaf and seven ancestors (S2-C plan OD-15 (a)).
pub const PROFILE_CHAIN_MAX: usize = 8;

/// The files of one profile chain, the leaf (the file the user gave) first and each next one
/// the profile the one before it extends.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProfileChain {
    pub files: Vec<InputFile>,
}

/// Why a chain could not be read. An error about the content of a file of the chain names
/// that file and carries the excerpt at the place it is about (`hbs_files.md` 16.1): the
/// caller does not hold the bytes of the ancestors.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChainError {
    /// A file of the chain could not be read, or its digest is not the expected one.
    Input(InputError),
    /// A file of the chain is UTF-8 and not TOML, so its `extends` cannot be read. `error` is
    /// [`TomlError::Syntax`] with its own excerpt; a file that is not UTF-8 is
    /// [`ChainError::NotText`].
    Toml { path: PathBuf, error: TomlError },
    /// The bytes of a file of the chain are not UTF-8 from byte `valid_up_to` on (the value of
    /// [`TomlError::InvalidUtf8`]); `excerpt` is the excerpt at that byte.
    NotText {
        path: PathBuf,
        valid_up_to: usize,
        excerpt: Option<Box<Excerpt>>,
    },
    /// A name came twice: `names` are the names of the chain in order, the repeated one last.
    /// `path` is the file whose root `extends`, at `range`, names it again.
    Cycle {
        names: Vec<String>,
        path: PathBuf,
        range: ByteRange,
        excerpt: Option<Box<Excerpt>>,
    },
    /// The chain holds [`PROFILE_CHAIN_MAX`] (`limit`) files and the last of them, at `path`,
    /// names one more with its root `extends` at `range`.
    TooDeep {
        limit: usize,
        path: PathBuf,
        range: ByteRange,
        excerpt: Option<Box<Excerpt>>,
    },
    /// A root `extends` that is not a string holding a name, at `range` of the file at `path`.
    ExtendsForm {
        path: PathBuf,
        range: ByteRange,
        excerpt: Option<Box<Excerpt>>,
    },
    /// `expected` gave another number of digests than the chain has files.
    LengthMismatch { expected: usize, read: usize },
    /// Not in this stage's skeleton: nothing was read. The wave package of `hbs_files`
    /// removes it.
    NotInThisStage,
}

/// Reads the chain that starts at the profile file `leaf`: the leaf, then for each file whose
/// root holds `extends = "<name>"` the file `<name>.dut.toml` beside it, until a file without
/// `extends`. Each file is parsed only far enough to read its `extends`. A name already in the
/// chain is [`ChainError::Cycle`] before the length is looked at ([`ChainError::TooDeep`]).
/// `expected`, when not empty, gives the digest of each file, leaf first (HB-20).
///
/// Stage stub: `Err(ChainError::NotInThisStage)`.
pub fn read_profile_chain(leaf: &Path, expected: &[Digest]) -> Result<ProfileChain, ChainError> {
    let _ = (leaf, expected);
    Err(ChainError::NotInThisStage)
}
