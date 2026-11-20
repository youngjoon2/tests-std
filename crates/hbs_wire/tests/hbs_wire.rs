//! Integration tests of the contract-18 skeleton: the closed spelling tables and constants
//! that are real at contract time (a pin of the frozen surface), the stage stub of every
//! encoder, decoder, conversion and mask, the byte properties of the reference transcripts
//! and of `variants.lines`, the member tables they are written in, and the agreement of each
//! transcript with the reference record of the same scenario (`hbs_record::fixtures`).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

mod pin;
mod records;
mod shapes;
mod skeleton;
mod support;
mod transcripts;
mod variants;
