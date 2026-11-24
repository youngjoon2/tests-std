//! Integration tests of contract 14: the plain data, exact decimals and quantities, the
//! spelling tables, the product unit table and the fixtures.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_schema tests build their values with hbs_schema::fixtures: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod arithmetic;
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
mod pack_units;
#[cfg(feature = "fixtures")]
mod step;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod tolerance;
#[cfg(feature = "fixtures")]
mod tree;
#[cfg(feature = "fixtures")]
mod tree_builder;
#[cfg(feature = "fixtures")]
mod unit;

mod language;
