//! Integration tests of contract 45: the surface, the fixtures, the documents service, and the
//! means the tests share (`hbs_workspace.md` 8).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_workspace tests use hbs_workspace::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod documents;
#[cfg(feature = "fixtures")]
mod fixture;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
