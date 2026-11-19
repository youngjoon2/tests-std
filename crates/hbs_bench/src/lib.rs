//! Bench-side model: DUT profiles, limits and the simulation model (contract 16).
//!
//! The description document is `docs/interfaces/hbs_bench.md`. This is the contract skeleton:
//! the model types, the spelling table of the decode kinds and the limit lookup of a profile
//! are real. The two decoders answer with one diagnostic of the stage kind until the stage-1
//! implementation package fills them.
//!
//! This crate reads typed models from trees that the IO layer built; it reads no file and
//! computes no digest. A role's type is a name here: whether the registry has it is the
//! plan's question.

mod decode;
mod kind;
mod model;
mod profile;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use decode::{decode_dut_profile, decode_sim_model};
pub use kind::BenchKind;
pub use model::{InitialState, Rule, RuleEffect, SimModel};
pub use profile::{DutProfile, LimitBinding, LimitLookup, Rail, Role};
