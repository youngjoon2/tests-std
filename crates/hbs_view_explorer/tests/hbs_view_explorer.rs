//! Integration tests of `hbs_view_explorer` (contract 49; S2-CG plan 7.2;
//! `hbs_view_explorer.md` 49.12).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`:
//! a second `.rs` file directly under `tests\` would be a second target.
//!
//! - `support`: the windowless harness over the public API, with its own tests.
//! - `surface`: one test per function contract row c1 delivers working, the copy tests of the
//!   fixed strings and their evidence in the contract and in `ux.md` (plan G-3).
//! - `explorer`: the explorer's behaviour, written by package S2-G5.
//!
//! The crate has no `fixtures` feature: its cases are written over the fixtures of contract 27
//! (`hbs_workspace::fixtures`, plan 8.1). A wave package writes only the `explorer` module.

// Assertions and harness setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod explorer;
mod search;
mod support;
mod surface;
