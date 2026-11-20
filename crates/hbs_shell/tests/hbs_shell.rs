//! Integration tests of contract 46 in `hbs_shell` (S1-CG plan 1.3, 4.3).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`:
//! a second `.rs` file directly under `tests\` would be a second target.
//!
//! - `support`: the windowless harness over the public API, with its own tests.
//! - `surface`: one test per function the contract delivers working.
//! - `fixture`: one test per property of a fixture, and the two key-table tests of plan
//!   G-3 for `KEYMAP`.
//! - `tabs`, `palette`: the document tabs with the unsaved-changes confirmation, and the
//!   command palette. A wave package writes only these two.

// Assertions and harness setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[cfg(not(feature = "fixtures"))]
compile_error!("the hbs_shell tests use hbs_shell::fixtures: run cargo with --all-features");

#[cfg(feature = "fixtures")]
mod fixture;
#[cfg(feature = "fixtures")]
mod palette;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod tabs;
