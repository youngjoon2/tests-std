//! Integration tests of the contract-15 skeleton: the listed traits, the spelling table of
//! the diagnostic kinds, the stage stubs, the byte properties of every corpus file, the
//! reference diagnostics as data, and the hand-built documents, scripts and conditions.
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
mod diag;
#[cfg(feature = "fixtures")]
mod kind;
#[cfg(feature = "fixtures")]
mod lossless;
#[cfg(feature = "fixtures")]
mod scripts;
#[cfg(feature = "fixtures")]
mod skeleton;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod test_files;
