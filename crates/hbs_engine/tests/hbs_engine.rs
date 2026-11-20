//! Integration tests of the contract-21 skeleton (engine part): the real functions of the boundary
//! types, the stage stub of the engine, and the agreement of the two hand-made forms of each
//! scenario that the engine is tested against (the record fixtures of contract 19 and the plan
//! fixtures of contract 43, plan 5 rule 8).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_engine tests read the scenarios through the fixtures of the crates below: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod skeleton;
#[cfg(feature = "fixtures")]
mod steps;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
