//! Integration tests of contract 16 (bench part): the DUT files of the slice and their digest
//! file, the hand-built trees and models and how they agree, the two decoders (the files of
//! the slice, every kind of finding, arbitrary trees), the limit lookup, the spelling table of
//! the decode kinds and the listed traits; and the builders of the stage-2 contracts.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_bench tests read the DUT files through hbs_bench::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod builders;
#[cfg(feature = "fixtures")]
mod decoded;
#[cfg(feature = "fixtures")]
mod files;
#[cfg(feature = "fixtures")]
mod kind;
#[cfg(feature = "fixtures")]
mod limit;
#[cfg(feature = "fixtures")]
mod model_findings;
#[cfg(feature = "fixtures")]
mod models;
#[cfg(feature = "fixtures")]
mod profile_findings;
#[cfg(feature = "fixtures")]
mod properties;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod trees;
