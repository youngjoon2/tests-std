//! Integration tests of contract 16 (bench part): the DUT files of the slice and their digest
//! file, the hand-built trees and models and how they agree, the two decoders (the files of
//! the slice, every kind of finding, arbitrary trees), the limit lookup, the spelling table of
//! the decode kinds and the listed traits; the builders of the stage-2 contracts; and contract
//! 23: the files of the example project and their fixtures, `$dut` values and named limits,
//! versions, wire lists, and the stage stubs; and contract 24: the simulation model of the
//! example project and its fixture; and contract 30: the files of the demo project this crate
//! decodes and their fixtures.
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
mod demo_project;
#[cfg(feature = "fixtures")]
mod dut_values;
#[cfg(feature = "fixtures")]
mod ecu_a_model;
#[cfg(feature = "fixtures")]
mod example;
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
mod skeleton;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod trees;
#[cfg(feature = "fixtures")]
mod versions;
#[cfg(feature = "fixtures")]
mod wire_lists;
