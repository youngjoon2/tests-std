//! Integration tests of `hbs_view_source` (contract 28, view share; S2-CG plan 1.2, 5.4,
//! 5.5).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`:
//! a second `.rs` file directly under `tests\` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_view_source tests use hbs_view_source::fixtures: run cargo with --all-features"
);
