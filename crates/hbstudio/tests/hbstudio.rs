//! Integration tests of `hbstudio` (contract 49; S2-CG plan 1.2, 7.4).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`:
//! a second `.rs` file directly under `tests\` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!("the hbstudio tests use hbstudio::fixtures: run cargo with --all-features");
