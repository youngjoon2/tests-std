//! Integration tests of contract 44 (pure part): the world of the reference tables of
//! `docs/interfaces/hbs_sim.md` section 13 (the start, the calls of the scenarios, the timing
//! of the rule, the answers that are not `Done`, the worlds that cannot be built and the times
//! that cannot be settled), behaviours on hand-built types and models that the tables do not
//! show, the bound on settling at one instant, the bound on the activation times one advance
//! passes, the property tests of section 14, the listed traits and public fields of the plain
//! types, the list of the error variants, and the facts of the type and model fixtures that
//! the reference tables are written from; and, for contract 24, the new surface of the world
//! (the event types, the stage stub of `opened`, the empty event queue), the next change
//! instant, the twins and models of contract 24 this world does not run yet, and the facts of
//! the std types and the example model that the reference tables of contract 24 are written
//! from; and the answer of a rating refusal (package S2-C3 row j0).
//!
//! The crate has one integration test target. A module here is a folder with a `mod.rs`: a
//! second `.rs` file directly under `tests/` would be a second target.

mod activations;
mod answers;
mod hand_built;
mod next_change;
mod premises;
mod premises_s2;
mod properties;
mod rating_reply;
mod refusals;
mod s2_surface;
mod scenarios;
mod settling;
mod start;
mod support;
mod surface;
mod timing;
mod twin_forms;
