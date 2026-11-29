//! The reader of `hbs_files` that this host uses with the console language (FR-ALL-18): an
//! import, whose answer carries the words of an exceeded input limit. The other limited reads
//! give the limit as a value (`InputError::Limit`, package FU-LIM) that the texts say in each
//! language (`text::input_in`).

use std::path::Path;

use hbs_files::ImportRead;

pub(crate) fn read_import(importing_file: &Path, written: &str) -> ImportRead {
    hbs_files::read_import_in(importing_file, written, crate::presentation::language())
}
