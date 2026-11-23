//! Integration tests of `hbs_view_settings` (contract 49; S2-CG plan 7.3;
//! `docs/interfaces/hbs_view_settings.md`).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`:
//! a second `.rs` file directly under `tests\` would be a second target.
//!
//! - `support`: the windowless harness over the public API (a settings window over scratch
//!   app folders), an event recorder and readers for the specification documents, with its
//!   own tests.
//! - `surface`: one test per thing contract 49 row c1 delivers working: the tables and their
//!   hand-written copies with the evidence tests of plan G-3 (the crate has no fixture
//!   module, plan 8.1: the copies live here, where no wave package writes), the keymap, the
//!   text functions, the constructor.
//! - `settings`: the case list of `hbs_view_settings.md`, written as tests by package S2-G6.
//!
//! A wave package writes only the module `settings`.

// Assertions and harness setup may panic in test code (LN-3).
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod fonts;
mod settings;
mod support;
mod surface;
