//! Integration tests of contract 43: the spelling table of the binding kinds, `build` on the
//! scenario test files against their plan fixtures, the cases of every kind of finding of
//! section 6 with the nodes that stay, the boundary handover of the later forms (plan W-4),
//! properties of `build` on generated files, the gate
//! `into_runnable`, and the plan fixtures of the scenarios against the hand-built scripts of
//! their test files, the type `supply@1` and the DUT profiles (every node at its line, with
//! its step, source, arguments, observation and the diagnostics of the plan); and the safe
//! declarations of contract 24 this binder does not implement yet.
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
mod cases;
#[cfg(feature = "fixtures")]
mod handover;
#[cfg(feature = "fixtures")]
mod kind;
#[cfg(feature = "fixtures")]
mod nodes;
#[cfg(feature = "fixtures")]
mod properties;
#[cfg(feature = "fixtures")]
mod runnable;
#[cfg(feature = "fixtures")]
mod safe_forms;
#[cfg(feature = "fixtures")]
mod scenarios;
#[cfg(feature = "fixtures")]
mod support;
