//! Integration tests of contract 15: the listed traits, the spelling table of the diagnostic
//! kinds, the byte properties of every corpus file, the reference diagnostics, the
//! hand-built documents, scripts and conditions, and what `parse` and `parse_condition` give
//! for them and for any other text.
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
mod scripts;
#[cfg(feature = "fixtures")]
mod scripts_read;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod test_files;
