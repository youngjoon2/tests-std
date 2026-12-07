//! Integration tests of the engine (contract 21, engine part): the scenarios of the slice on the
//! twin port and on scripted ports, the process-free cases of the description document (section
//! 11), the inputs the engine does not take, its properties, and the agreement of the two
//! hand-made forms of each scenario (the record fixtures of contract 19 and the plan fixtures of
//! contract 43, plan 5 rule 8).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_engine tests read the scenarios through the fixtures of the crates below: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod compare;
#[cfg(feature = "fixtures")]
mod context;
#[cfg(feature = "fixtures")]
mod debug;
#[cfg(feature = "fixtures")]
mod fitting;
#[cfg(feature = "fixtures")]
mod gate_inputs;
#[cfg(feature = "fixtures")]
mod guard;
#[cfg(feature = "fixtures")]
mod harness;
#[cfg(feature = "fixtures")]
mod inputs;
#[cfg(feature = "fixtures")]
mod lines;
#[cfg(feature = "fixtures")]
mod live;
#[cfg(feature = "fixtures")]
mod lost;
#[cfg(feature = "fixtures")]
mod names;
#[cfg(feature = "fixtures")]
mod properties;
#[cfg(feature = "fixtures")]
mod replay;
#[cfg(feature = "fixtures")]
mod replies;
#[cfg(feature = "fixtures")]
mod resources;
#[cfg(feature = "fixtures")]
mod safing;
#[cfg(feature = "fixtures")]
mod scenarios;
#[cfg(feature = "fixtures")]
mod slots;
#[cfg(feature = "fixtures")]
mod stage_three;
#[cfg(feature = "fixtures")]
mod stage_two;
#[cfg(feature = "fixtures")]
mod steps;
#[cfg(feature = "fixtures")]
mod support;
#[cfg(feature = "fixtures")]
mod surface;
#[cfg(feature = "fixtures")]
mod windows;
