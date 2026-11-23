//! Integration tests of contract 54 (`docs/interfaces/hbs_debug.md`): the breakpoint set, the
//! spellings, the two tables and the document that writes them, the listed traits and
//! signatures, and the behavior on hand-written plans.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

mod behavior;
mod breakpoints;
mod document;
mod resolution;
mod spelling;
mod support;
mod surface;
mod tables;
