//! Integration tests of contract 16 (files part): reading TOML into ranged trees, input
//! files, the two path rules and the digests.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

mod digests;
mod fixture_files;
mod input_files;
mod path_rules;
mod refusals;
mod robustness;
mod rules;
mod support;
mod surface;
mod trees;
mod values;
