//! Integration tests of the contract-19 store skeleton: the surface keeps its signatures, and
//! every operation answers with the stage error without touching the file system. The
//! implementation package replaces them with the store tests of `hbs_run_store.md` 10.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

mod skeleton;
