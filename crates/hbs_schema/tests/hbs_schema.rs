//! Integration tests of the contract-14 skeleton: the plain data, the functions delivered
//! working, the spelling tables, the product unit table, the fixtures and the stage stubs.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_schema tests build their values with hbs_schema::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod decimal;
#[cfg(feature = "fixtures")]
mod diagnostic;
#[cfg(feature = "fixtures")]
mod fixture;
#[cfg(feature = "fixtures")]
mod label;
#[cfg(feature = "fixtures")]
mod name;
#[cfg(feature = "fixtures")]
mod step;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod tree;
#[cfg(feature = "fixtures")]
mod tree_builder;
#[cfg(feature = "fixtures")]
mod unit;
