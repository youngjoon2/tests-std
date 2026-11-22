//! The PC-wide store: trust records, permits, device locks and the energize log (design 11;
//! contract 51). `read` is the app's read-only surface; `write` belongs to the host.
//! No process, device or network is accessed here. File transactions use a short OS file
//! lock, separate from durable device ownership. See `docs/interfaces/hbs_machine_store.md`.

mod codec;
mod records;
mod storage;

pub mod format;
pub mod read;
pub mod write;

#[cfg(feature = "fixtures")]
pub mod fixtures;
