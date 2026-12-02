//! Integration tests of `hbs_keymap` (`docs/interfaces/hbs_keymap.md`): the fixed words and the
//! real constructors (contract change KEY-C), the hand-written data of `fixtures/s12/keymap/`
//! and its expectations, and the rules of package KEY-N1: the key grammar, the catalog, the
//! judgment of rows, the effective table with its conflicts, the candidate check, the pending
//! keys, and the properties that hold for any input.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

mod cases;
mod catalog;
mod fixtures;
mod grammar;
mod properties;
mod rows;
mod support;
mod table;
mod words;
