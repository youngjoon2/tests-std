//! Integration tests of contract 46 in `hbs_shell` (S1-CG plan 1.3, 4.3) and of contract 48
//! (S2-CG plan 1.2, 6.4).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`:
//! a second `.rs` file directly under `tests\` would be a second target.
//!
//! - `support`: the windowless harness over the public API, with its own tests.
//! - `surface`: one test per function the contract delivers working (`surface\contract48.rs`
//!   for contract 48, with the probes of S2-CG plan 9, checks 8 and 9).
//! - `fixture`: one test per property of a fixture, and the two key-table tests of plan
//!   G-3 for `KEYMAP` (`fixture\contract48.rs` for the fixtures of contract 48).
//! - `tabs`, `palette`: the document tabs with the unsaved-changes confirmation, and the
//!   command palette (contract 46).
//! - `finder`, `window`, `prompt`: the finder overlay, the window-close confirmation and a
//!   registrant's question (contract 48).
//!
//! A wave package writes only the part modules of its contract.

// Assertions and harness setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[cfg(not(feature = "fixtures"))]
compile_error!("the hbs_shell tests use hbs_shell::fixtures: run cargo with --all-features");

#[cfg(feature = "fixtures")]
mod finder;
#[cfg(feature = "fixtures")]
mod fixture;
#[cfg(feature = "fixtures")]
mod palette;
#[cfg(feature = "fixtures")]
mod prompt;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod tabs;
#[cfg(feature = "fixtures")]
mod window;
