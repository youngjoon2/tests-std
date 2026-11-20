//! Bench-side model: DUT profiles, limits and the simulation model (contract 16).
//!
//! The description document is `docs/interfaces/hbs_bench.md`. The two decoders read the
//! stage-1 subset of a DUT profile and of a simulation model from the trees that the IO layer
//! built, report every finding with the range of a key or a value of the file, and give a
//! value only when no finding is an error. A key of the design outside the subset is a finding
//! (`not-supported-yet`): such a file gives no value, the rest of it is not decoded around it.
//! [`DutProfile::limit`] answers which limit a role is bound to.
//!
//! This crate reads no file and computes no digest. A role's type is a name here: whether the
//! registry has it is the plan's question. Whether the roles, states, inputs and readings a
//! model names exist is the twin world's question.

mod decode_model;
mod decode_profile;
mod kind;
mod model;
mod profile;
mod read;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use decode_model::decode_sim_model;
pub use decode_profile::decode_dut_profile;
pub use kind::BenchKind;
pub use model::{InitialState, Rule, RuleEffect, SimModel};
pub use profile::{DutProfile, LimitBinding, LimitLookup, Rail, Role};
