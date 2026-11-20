//! Typed shapes of protocol bundle A and of the record lines; the only home of the wire
//! field names (contract 18).
//!
//! The description document is `docs/interfaces/hbs_wire.md`. This is the contract skeleton:
//! the types, the closed spelling tables (methods, open modes, outcomes, error kinds), the
//! error codes, the message classes and [`RawJson`] are real. Every encoder, decoder, value
//! conversion and mask answers with the stage error ([`WireError::NotInThisStage`],
//! [`device::ValueFault::NotInThisStage`]) until the stage-1 implementation package fills it.
//!
//! The crate turns typed bodies into raw JSON and back. It does not depend on `hbs_rpc` or on
//! `hbs_engine`: the hosts hand the raw JSON to `hbs_rpc` and the typed values to the engine.

mod common;
pub mod device;
pub mod record;

pub use common::{Known, PROTOCOL, RawJson, Received, WireError};
