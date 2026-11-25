//! The readers of `hbs_files` that this host uses, with the words of an exceeded input limit
//! in the console language (FR-ALL-18): the library readers without a language give English.

use std::path::Path;

use hbs_files::{ChainError, ImportRead, InputError, InputFile, InputLimits, ProfileChain};
use hbs_schema::Digest;

pub(crate) fn read_input_limited(
    path: &Path,
    expected: Option<&Digest>,
    limits: InputLimits,
) -> Result<InputFile, InputError> {
    hbs_files::read_input_limited_in(path, expected, limits, crate::presentation::language())
}

pub(crate) fn read_profile_chain(
    leaf: &Path,
    expected: &[Digest],
) -> Result<ProfileChain, ChainError> {
    hbs_files::read_profile_chain_in(leaf, expected, crate::presentation::language())
}

pub(crate) fn read_import(importing_file: &Path, written: &str) -> ImportRead {
    hbs_files::read_import_in(importing_file, written, crate::presentation::language())
}
