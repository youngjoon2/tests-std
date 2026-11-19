//! Integration tests of contract 46 in `hbs_ui` (S1-CG plan 1.3, 4.3).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`:
//! a second `.rs` file directly under `tests\` would be a second target.
//!
//! - `support`: the windowless harness over the public API, with its own tests.
//! - `surface`: one test per function the contract delivers working (`surface\editor.rs`
//!   for the editor, `surface\kit.rs` for the other parts).
//! - `fixture`: one test per property of a fixture, and the two key-table tests of plan
//!   G-3 (`fixture\editor.rs`, `fixture\kit.rs`).
//! - one module per part: `editor`, `picker`, `table`, `tree`, `modal`, `tabs`. A wave
//!   package writes only its own part modules.

// Assertions and harness setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

#[cfg(not(feature = "fixtures"))]
compile_error!("the hbs_ui tests use hbs_ui::fixtures: run cargo with --all-features");

#[cfg(feature = "fixtures")]
mod editor;
#[cfg(feature = "fixtures")]
mod fixture;
#[cfg(feature = "fixtures")]
mod modal;
#[cfg(feature = "fixtures")]
mod picker;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod table;
#[cfg(feature = "fixtures")]
mod tabs;
#[cfg(feature = "fixtures")]
mod tree;
