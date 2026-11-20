//! Integration tests of the contract-43 skeleton: the spelling table of the binding kinds, the
//! stage stub of `build`, the gate `into_runnable`, and the plan fixtures of the scenarios
//! against the hand-built scripts of their test files, the type `supply@1` and the DUT
//! profiles (every node at its line, with its step, source, arguments, observation and the
//! diagnostics of the plan).
//!
//! The record fixtures of contract 19 are checked against the same scripts by the
//! `hbs_record` tests, so a plan and a record that disagree on a step fail one of the two.
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

#[cfg(not(feature = "fixtures"))]
compile_error!(
    "the hbs_plan tests read the scenario files through the fixture modules: run cargo with --all-features"
);

#[cfg(feature = "fixtures")]
mod kind;
#[cfg(feature = "fixtures")]
mod nodes;
#[cfg(feature = "fixtures")]
mod runnable;
#[cfg(feature = "fixtures")]
mod skeleton;
#[cfg(feature = "fixtures")]
mod support;
