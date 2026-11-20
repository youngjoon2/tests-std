//! Typed shapes of protocol bundle A and of the record lines; the only home of the wire
//! field names (contract 18).
//!
//! The description document is `docs/interfaces/hbs_wire.md`. The crate writes the bodies of
//! bundle A (requests, replies, the JSON-RPC error object) and the record lines as JSON text
//! and reads them back: members in the order of the contract's tables, no white space when
//! writing, every repeated key refused, every unknown spelling kept and every unknown member
//! reported when reading. It checks received values against their declared types (both
//! directions, on the host side and on the simulator side) and masks the members that differ
//! between runs when a line is held against a reference file.
//!
//! The crate turns typed bodies into raw JSON and back. It does not depend on `hbs_rpc` or on
//! `hbs_engine`: the hosts hand the raw JSON to `hbs_rpc` and the typed values to the engine.

mod bodies;
mod common;
pub mod device;
mod json;
mod line_read;
mod line_write;
mod mask;
pub mod record;
mod time;

pub use common::{Known, PROTOCOL, RawJson, Received, WireError};
