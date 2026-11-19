//! TOML codec with byte ranges, input files and the input digests (contract 16).
//!
//! The description document is `docs/interfaces/hbs_files.md`. This is the contract skeleton:
//! the three digest functions are real. Reading TOML into a tree, reading an input file and
//! the two path rules answer with the stage error of their error type until the stage-1
//! implementation package fills them.
//!
//! This is the only crate that computes a digest (`docs/architecture/quality-rules.md` RS-8).
//! The pure crates receive `Digest` values and trees.

mod codec;
mod digests;
mod input;

pub use codec::{TomlError, parse_toml};
pub use digests::{digest, registry_digest, run_input_digest};
pub use input::{InputError, InputFile, profile_name_of, read_input, resolve_sibling};
