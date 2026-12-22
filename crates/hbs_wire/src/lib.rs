//! Typed ACP and knowledge snapshots, static projections and MCP reply shapes (contracts 41–42).
//! Typed shapes of protocol bundles A and B and of the record lines; the only home of the
//! wire field names (contract 18, widened by contract 29b and contract 29c).
//!
//! The description document is `docs/interfaces/hbs_wire.md`. The crate writes the bodies of
//! bundles A and B (requests, replies, notifications, the JSON-RPC error object) and the
//! record lines as JSON text and reads them back: members in the order of the contract's
//! tables, no white space when writing, every repeated key refused, every unknown spelling kept
//! and every unknown member reported when reading. It checks received values against their
//! declared types (both directions, on the host side and on the simulator side), spells every
//! value in one way in the three places that hold values (the member `as`), reads a record
//! with the unit table of its own header, and masks the members that differ between runs when
//! a line is held against a reference file.
//!
//! The crate turns typed bodies into raw JSON and back. It does not depend on `hbs_rpc` or on
//! `hbs_engine`: the hosts hand the raw JSON to `hbs_rpc` and the typed values to the engine.

pub mod acp;
mod bodies;
pub mod command;
mod common;
pub mod control;
pub mod device;
mod discovery;
mod json;
pub mod knowledge;
mod line_read;
// What stands together on a line of record version 7 (contract change P3-C2).
mod line_rules;
mod line_write;
mod mask;
// The AI operation channel (contract 59, ADR 0045): ticket, channel messages, operation table.
pub mod operate;
// A running Python or CSV test (ADR 0076).
pub mod program;
mod ratings;
pub mod record;
// The masking of secret and sensitive values (contract change P3-C2, ADR 0062).
pub mod secret;
// Protocol bundle E: sessions, an aggregate's basis, artifacts (contract change P3-C2, ADR 0061).
pub mod session;
mod time;
mod value;

pub use common::{Known, PROTOCOL, RawJson, Received, WireError};
