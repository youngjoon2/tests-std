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

/// Why a chain could not be read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChainError {
    /// A file of the chain could not be read, or its digest is not the expected one.
    Input(InputError),
    /// A file of the chain is not TOML, so its `extends` cannot be read.
    Toml { path: PathBuf, error: TomlError },
    /// A name came twice: the names of the chain in order, the repeated one last.
    Cycle { names: Vec<String> },
    /// The chain is longer than [`PROFILE_CHAIN_MAX`] files.
    TooDeep { limit: usize },
    /// A root `extends` that is not a string holding a name, at `range` of the file at `path`.
    ExtendsForm {
        path: PathBuf,
        range: ByteRange,
        excerpt: Option<Excerpt>,
    },
    /// `expected` gave another number of digests than the chain has files.
    LengthMismatch { expected: usize, read: usize },
    /// Not in this stage's skeleton: nothing was read. The wave package of `hbs_files`
    /// removes it.
    NotInThisStage,
}

/// Reads the chain that starts at the profile file `leaf`: the leaf, then for each file whose
/// root holds `extends = "<name>"` the file `<name>.dut.toml` beside it, until a file without
/// `extends`. Each file is parsed only far enough to read its `extends`. `expected`, when not
/// empty, gives the digest of each file, leaf first (HB-20).
///
/// Stage stub: `Err(ChainError::NotInThisStage)`.
pub fn read_profile_chain(leaf: &Path, expected: &[Digest]) -> Result<ProfileChain, ChainError> {
    let _ = (leaf, expected);
    Err(ChainError::NotInThisStage)
}
