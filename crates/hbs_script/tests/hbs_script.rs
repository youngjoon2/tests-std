//! Integration tests of contracts 15 and 22: the listed traits, the spelling table of the
//! diagnostic kinds, the byte properties of every corpus file, the reference diagnostics, the
//! hand-built documents, scripts and conditions, what `parse` and `parse_condition` give for
//! the stage-1 corpus and for any other text, the contract-22 corpus as data (the `s2_`
//! modules), and the scenario texts of contract 29 and the demo files of contract 30 as data
//! (`s2_scenarios`).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_script tests read the corpus through hbs_script::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod builder;
#[cfg(feature = "fixtures")]
mod condition;
#[cfg(feature = "fixtures")]
mod conditions_read;
#[cfg(feature = "fixtures")]
mod diag;
#[cfg(feature = "fixtures")]
mod kind;
#[cfg(feature = "fixtures")]
mod lossless;
#[cfg(feature = "fixtures")]
mod properties;
#[cfg(feature = "fixtures")]
mod reference;
#[cfg(feature = "fixtures")]
mod rules;
#[cfg(feature = "fixtures")]
mod s2_diag;
#[cfg(feature = "fixtures")]
mod s2_files;
#[cfg(feature = "fixtures")]
mod s2_scenarios;
#[cfg(feature = "fixtures")]
mod s2_scripts;
#[cfg(feature = "fixtures")]
mod s2_surface;
#[cfg(feature = "fixtures")]
mod scripts;
#[cfg(feature = "fixtures")]
mod scripts_read;
#[cfg(feature = "fixtures")]
mod session_forms;
#[cfg(feature = "fixtures")]
mod slot_forms;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod test_files;
#[cfg(feature = "fixtures")]
mod unconverted;
