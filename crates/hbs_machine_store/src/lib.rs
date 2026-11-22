//! The PC-wide store: trust records, permits, device locks and the energize log (design 11;
//! contract 51). `read` is the app's read-only surface; `write` belongs to the host.
//! Storage bodies are explicit stage boundaries until S3-N3. No process, device or network
//! is accessed here. See `docs/interfaces/hbs_machine_store.md`.

mod records;

pub mod format;
pub mod read;
pub mod write;

#[cfg(feature = "fixtures")]
pub mod fixtures;
