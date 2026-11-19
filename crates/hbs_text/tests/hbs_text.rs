//! Integration tests of the contract-13 skeleton: the fixture builder, the accessors, the
//! functions delivered working, the listed traits and the stage stubs.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_text tests build their documents with hbs_text::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod buffer;
#[cfg(feature = "fixtures")]
mod document;
#[cfg(feature = "fixtures")]
mod fixture;
#[cfg(feature = "fixtures")]
mod surface;
