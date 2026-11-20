//! Integration tests of the contract-19 skeleton (pure part): the closed spelling tables, the
//! exit code, the stage stub of the fold, the byte properties of the reference records, of
//! `variants.lines`, of the digest file and of the hashed texts, and the agreement of the
//! hand-written forms of each scenario with each other: the typed events against the test
//! files (steps), against the digests other units own, and against the result fixtures.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_record tests read the reference records through hbs_record::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod exit;
#[cfg(feature = "fixtures")]
mod files;
#[cfg(feature = "fixtures")]
mod results;
#[cfg(feature = "fixtures")]
mod skeleton;
#[cfg(feature = "fixtures")]
mod spelling;
#[cfg(feature = "fixtures")]
mod steps;
#[cfg(feature = "fixtures")]
mod support;
