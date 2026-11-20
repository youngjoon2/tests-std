//! TOML codec with byte ranges, input files and the input digests (contract 16).
//!
//! The description document is `docs/interfaces/hbs_files.md`. The crate reads a TOML
//! document into a ranged tree, reads the input files of a run as exact bytes with their
//! digest, applies the two path rules (a path relative to the file it is written in, the name
//! a DUT profile file gives) and computes the digests. It writes no file and reads no
//! environment variable or setting.
//!
//! This is the only crate that computes a digest (`docs/architecture/quality-rules.md` RS-8).
//! The pure crates receive `Digest` values and trees.

mod codec;
mod digests;
mod input;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use codec::{TomlError, parse_toml};
pub use digests::{digest, registry_digest, run_input_digest};
pub use input::{InputError, InputFile, profile_name_of, read_input, resolve_sibling};
